import {Frustum} from './spatial.mjs'
import {Matrix4} from './math.mjs'

// Visibility and compaction for opaque indexed scenery pages. Keep the
// editable source indices intact. One indirect draw consumes the full view,
// and a second consumes a depth prefix for close occluders, without readback.
export const pageWGSL=/* wgsl */`
struct View {
 planes:array<vec4f,6>, depth:vec4f, limit:u32, perspective:u32, packed:u32, near:f32
}
struct Page { sphere:vec4f, first:u32, count:u32, enabled:u32, reserved:u32 }
struct Run { key:f32, count:u32, offset:u32, near:u32 }
struct Draw { count:atomic<u32>, instances:u32, first:u32, base:i32, instance:u32 }
@group(0) @binding(0) var<uniform> camera:View;
@group(0) @binding(1) var<storage,read> pages:array<Page>;
@group(0) @binding(2) var<storage,read_write> runs:array<Run>;
@group(0) @binding(3) var<storage,read_write> args:array<Draw>;
@group(0) @binding(4) var<storage,read> original:array<u32>;
@group(0) @binding(5) var<storage,read_write> indices:array<u32>;
@group(0) @binding(6) var<storage,read> chunks:array<vec2u>;

@compute @workgroup_size(64)
fn selectPages(@builtin(global_invocation_id) id:vec3u){
 let i=id.x;
 if(i>=camera.limit){return;}
 let p=pages[i];
 var visible=p.enabled!=0u;
 let center=vec4f(p.sphere.xyz,1.);
 for(var j=0u;j<6u;j++){
  let h=camera.planes[j];
  let margin=.001+.000002*dot(abs(h),abs(center));
  visible=visible&&dot(h,center)>=-p.sphere.w-margin;
 }
 let d=dot(camera.depth,center);
 runs[i].key=select(f32(i),d,camera.perspective!=0u);
 runs[i].count=select(0u,p.count,visible);
 runs[i].near=select(0u,1u,d<=camera.near+p.sphere.w);
}

// Up to a few hundred pages per bank. Each invocation sums strictly earlier
// pages. Break ties by source order so the same projection is repeatable.
@compute @workgroup_size(64)
fn rankPages(@builtin(global_invocation_id) id:vec3u){
 let i=id.x;
 if(i>=camera.limit||runs[i].count==0u){return;}
 var prefix=0u;
 let z=runs[i].key;
 for(var j=0u;j<camera.limit;j++){
  let depth=runs[j].key;
  if(depth<z||(depth==z&&j<i)){prefix+=runs[j].count;}
 }
 runs[i].offset=prefix;
 let end=prefix+runs[i].count;
 atomicMax(&args[0].count,end);
 if(runs[i].near!=0u){atomicMax(&args[1].count,end);}
}
@compute @workgroup_size(128)
fn copyIndices(@builtin(local_invocation_index) lane:u32,@builtin(workgroup_id) group:vec3u){
 let chunk=chunks[group.x];
 let run=runs[chunk.x];
 let first=pages[chunk.x].first;
 for(var j=chunk.y+lane;j<min(run.count,chunk.y+1024u);j+=128u){
  let index=first+j;
  if(camera.packed!=0u){
   indices[run.offset+j]=(original[index>>1u]>>((index&1u)*16u))&65535u;
  }else{
   indices[run.offset+j]=original[index];
  }
 }
}
`

export function pageTable(pages){
 const bytes=new ArrayBuffer(pages.length*32)
 const bounds=new Float32Array(bytes),values=new Uint32Array(bytes),chunks=[]
 for(let i=0;i<pages.length;i++){
  const p=pages[i],k=i*8
  p.sphere.center.toArray(bounds,k);bounds[k+3]=p.sphere.radius
  values[k+4]=p.start;values[k+5]=p.limit;values[k+6]=+p.visible
  for(let j=0;j<p.limit;j+=1024)chunks.push(i,j)
 }
 return {values,chunks:new Uint32Array(chunks)}
}
const local=new Matrix4(),pv=new Matrix4(),frustum=new Frustum()
export function encodeCamera(object,camera,slot){
 local.multiplyMatrices(camera.matrixWorldInverse,object.matrixWorld)
 const e=local.elements
 const {planes}=frustum.setFromProjectionMatrix(pv.multiplyMatrices(camera.projectionMatrix,local))
 const {floats:f,ints:u}=slot
 for(let i=0;i<6;i++){
  planes[i].normal.toArray(f,i*4);f[i*4+3]=planes[i].constant
 }
 f[24]=-e[2];f[25]=-e[6];f[26]=-e[10];f[27]=-e[14]
 u[28]=object.pages.length;u[29]=+!!camera.isPerspectiveCamera
 u[30]=+(object.geometry.index.array.BYTES_PER_ELEMENT===2);f[31]=object.depthPrefix
}
export class PagePass{
 banks=new WeakMap()
 constructor(renderer){this.renderer=renderer;this.device=renderer.device}
 init(){
  const d=this.device
  const module=d.createShaderModule({label:'Indexed page selection',code:pageWGSL})
  this.layout=d.createBindGroupLayout({entries:['uniform','read-only-storage','storage','storage','read-only-storage','storage','read-only-storage']
   .map((type,binding)=>({binding,visibility:4,buffer:{type}}))})
  const layout=d.createPipelineLayout({bindGroupLayouts:[this.layout]})
  this.pipelines=['selectPages','rankPages','copyIndices'].map(entryPoint=>d.createComputePipeline({layout,compute:{module,entryPoint}}))
 }
 allocate(size,usage,data){
  const b=this.device.createBuffer({size,usage:usage|8})
  if(data)this.device.queue.writeBuffer(b,0,data)
  return b
 }
 prepare(o,camera){
  const r=this.renderer,ix=o.geometry.index
  if(!o.gpuPages||o.pages.length<8||o.pages.length>1024||o.geometry.drawRange.count<=3||!ix||
     ix.count*4>this.device.limits.maxStorageBufferBindingSize)return null
  if(!this.layout)this.init()
  let bank=this.banks.get(o)
  if(!bank){
   const {values,chunks}=pageTable(o.pages)
   const source=this.allocate(values.byteLength,128,values),blocks=this.allocate(chunks.byteLength,128,chunks)
   bank={values,source,blocks,revision:o.revision,n:chunks.length/2,views:new WeakMap()}
   this.banks.set(o,bank)
  }
  let view=bank.views.get(camera)
  if(view?.sequence===r.streams.sequence)return null
  if(bank.revision!==o.revision){
   for(let i=0;i<o.pages.length;i++)bank.values[i*8+6]=+o.pages[i].visible
   this.device.queue.writeBuffer(bank.source,0,bank.values)
   bank.revision=o.revision
  }
  if(!view){
   const input=this.allocate(128,64),runs=this.allocate(o.pages.length*16,128)
   const args=this.allocate(40,128|256,new Uint32Array([0,1,0,0,0,0,1,0,0,0]))
   const indices=this.allocate(ix.count*4,128|16),bytes=new ArrayBuffer(128)
   view={input,runs,args,indices,floats:new Float32Array(bytes),ints:new Uint32Array(bytes)}
   bank.views.set(camera,view)
  }
  view.sequence=r.streams.sequence
  const index=r.streams.get(ix,16)
  if(view.original!==index){
   view.original=index
   const buffers=[view.input,bank.source,view.runs,view.args,index,view.indices,bank.blocks]
   view.group=this.device.createBindGroup({layout:this.layout,entries:buffers.map((buffer,binding)=>({binding,resource:{buffer}}))})
  }
  encodeCamera(o,camera,view)
  this.device.queue.writeBuffer(view.input,0,view.floats)
  const enc=r.commands()
  enc.clearBuffer(view.args,0,4);enc.clearBuffer(view.args,20,4)
  const pass=enc.beginComputePass({label:'Opaque page visibility'})
  const size=Math.ceil(o.pages.length/64)
  pass.setBindGroup(0,view.group)
  for(let j=0;j<3;j++){
   pass.setPipeline(this.pipelines[j])
   pass.dispatchWorkgroups(j===2?bank.n:size)
  }
  pass.end()
  return view
 }
}
