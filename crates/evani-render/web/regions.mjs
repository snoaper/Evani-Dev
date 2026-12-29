import {Frustum} from './spatial.mjs'
import {Matrix4} from './math.mjs'

// A static atlas of transforms, divided into independent active prefixes.
// Regions preserve the source order and can be shortened or hidden without
// repacking a transform. The front and reflected eyes share the same inputs.
export class InstanceRegions {
 constructor(sizes){
  this.capacity=0;this.length=0;this.version=0
  this.ranges=sizes.map(size=>{
   if(!Number.isSafeInteger(size)||size<=0)throw RangeError('Region size')
   const start=this.capacity
   this.capacity+=size
   return {start,size,count:size}
  })
  if(!this.capacity||this.capacity>0x7fffffff)throw RangeError('Invalid atlas size')
  const n=this.ranges.reduce((a,r)=>a+Math.ceil(r.size/128),0)
  this.blocks=new Uint32Array(2*n)
  this.dirty=true
 }
 set(index,count){
  const r=this.ranges[index]
  if(!r||!Number.isSafeInteger(count)||count<0||count>r.size)throw RangeError('Region prefix')
  if(count!==r.count){r.count=count;this.dirty=true}
 }
 update(){
  if(!this.dirty)return
  let k=0
  for(const {start,count} of this.ranges){
   for(let j=0;j<count;j+=128){
    this.blocks[k++]=start+j
    this.blocks[k++]=Math.min(128,count-j)
   }
  }
  this.length=k/2
  this.dirty=false
  this.version++
 }
}

// Each workgroup classifies one block of 128 transforms. Four words encode
// lane visibility. Scan block counts, then scatter by bit rank. This order
// is deterministic across thread scheduling, including tied coplanar faces.
export const regionShader=/* wgsl */`
struct View {
 planes:array<vec4f,6>,center:vec4f,extent:vec4f,
 blocks:u32,indices:u32,hasTint:u32,firstIndex:u32
}
struct Run {bits:vec4u,base:u32}
struct Draw {count:u32,instances:u32,first:u32,vertex:i32,start:u32}
@group(0) @binding(0) var<uniform> view:View;
@group(0) @binding(1) var<storage,read> blocks:array<vec2u>;
@group(0) @binding(2) var<storage,read> pose:array<mat4x4f>;
@group(0) @binding(3) var<storage,read> tint:array<f32>;
@group(0) @binding(4) var<storage,read_write> runs:array<Run>;
@group(0) @binding(5) var<storage,read_write> draw:Draw;
@group(0) @binding(6) var<storage,read_write> outPose:array<mat4x4f>;
@group(0) @binding(7) var<storage,read_write> outTint:array<f32>;
var<workgroup> words:array<atomic<u32>,4>;
var<workgroup> totals:array<u32,128>;
fn inside(m:mat4x4f)->bool{
 let c=m*view.center;
 for(var j=0u;j<6u;j++){
  let h=view.planes[j];
  let r=dot(view.extent.xyz,abs(vec3f(dot(h.xyz,m[0].xyz),dot(h.xyz,m[1].xyz),dot(h.xyz,m[2].xyz))));
  let slack=.002+dot(abs(c),abs(h))*.000003;
  if(dot(c,h)< -r-slack){return false;}
 }
 return true;
}
@compute @workgroup_size(128)
fn mark(@builtin(workgroup_id) g:vec3u,@builtin(local_invocation_index) i:u32){
 let b=blocks[g.x];
 if(i<4u){atomicStore(&words[i],0u);}
 workgroupBarrier();
 if(i<b.y&&inside(pose[b.x+i])){
  atomicOr(&words[i/32u],1u<<(i%32u));
 }
 workgroupBarrier();
 if(i==0u){
  let bits=vec4u(atomicLoad(&words[0]),atomicLoad(&words[1]),atomicLoad(&words[2]),atomicLoad(&words[3]));
  let n=countOneBits(bits);
  runs[g.x]=Run(bits,n.x+n.y+n.z+n.w);
 }
}
@compute @workgroup_size(128)
fn scan(@builtin(local_invocation_index) i:u32){
 let size=(view.blocks+127u)/128u;
 let lo=size*i;
 let hi=min(lo+size,view.blocks);
 var n=0u;
 for(var j=lo;j<hi;j++){n+=runs[j].base;}
 totals[i]=n;
 workgroupBarrier();
 for(var step=1u;step<128u;step*=2u){
  var delta=0u;
  if(i>=step){delta=totals[i-step];}
  workgroupBarrier();
  totals[i]+=delta;
  workgroupBarrier();
 }
 var prefix=totals[i]-n;
 for(var j=lo;j<hi;j++){
  let k=runs[j].base;runs[j].base=prefix;prefix+=k;
 }
 if(i==127u){draw=Draw(view.indices,totals[i],view.firstIndex,0i,0u);}
}
@compute @workgroup_size(128)
fn compact(@builtin(workgroup_id) g:vec3u,@builtin(local_invocation_index) i:u32){
 let run=runs[g.x];
 let word=i/32u;
 let bit=1u<<(i%32u);
 if((run.bits[word]&bit)==0u){return;}
 var dest=run.base+countOneBits(run.bits[word]&(bit-1u));
 for(var j=0u;j<word;j++){dest+=countOneBits(run.bits[j]);}
 let src=blocks[g.x].x+i;
 outPose[dest]=pose[src];
 if(view.hasTint!=0u){
  for(var j=0u;j<3u;j++){outTint[3u*dest+j]=tint[3u*src+j];}
 }
}`

const clip=new Frustum(),pv=new Matrix4()
const uniform=64,storage=128,indirect=256,vertex=32,upload=8,readback=4
const emptyDraw=new Uint32Array(5)

// Match the shadow draw's layer, material and caster-volume tests before
// allocating a per-eye output or dispatching any instance work.
export function visibleCaster(o,cam){
 return (o.layers.mask&(cam.casterMask??cam.layers.mask))&&o.material.visible&&(!o.frustumCulled||o.intersectsFrustum(cam.casterVolume))
}

// Compare the packed words, including integer fields, so edits to a live
// camera, bounds or count cannot be hidden by an unchanged object identity.
export function uploadRequest(queue,rec){
 const {u,previous}=rec
 if(previous){
  let i=0
  while(i<u.length&&u[i]===previous[i])i++
  if(i===u.length)return
 }
 queue.writeBuffer(rec.input,0,u)
 if(previous)previous.set(u)
 else rec.previous=u.slice()
}

function visibleRequest(o,cam,rec){
 const g=o.geometry,src=o.gpuRegions
 if(!g.boundingBox)g.computeBoundingBox()
 const {min,max}=g.boundingBox
 const {u,f}=rec
 clip.setFromProjectionMatrix(pv.multiplyMatrices(cam.projectionMatrix,cam.matrixWorldInverse).multiply(o.matrixWorld))
 for(let i=0;i<6;i++){
  const p=clip.planes[i]
  p.normal.toArray(f,4*i);f[4*i+3]=p.constant
 }
 f[24]=(min.x+max.x)*.5;f[25]=(min.y+max.y)*.5;f[26]=(min.z+max.z)*.5;f[27]=1
 const margin=o.cullMargin||0
 f[28]=(max.x-min.x)*.5+margin;f[29]=(max.y-min.y)*.5+margin;f[30]=(max.z-min.z)*.5+margin
 u[32]=src.length;u[33]=g.index.count;u[34]=+!!o.instanceColor;u[35]=0
}

export class RegionPass{
 atlases=new WeakMap()
 constructor(renderer){this.r=renderer;this.device=renderer.device}
 init(){
  const d=this.device
  const module=d.createShaderModule({label:'Region visibility',code:regionShader})
  this.layout=d.createBindGroupLayout({entries:Array.from({length:8},(_,binding)=>({
   binding,visibility:4,buffer:{type:!binding?'uniform':binding<4?'read-only-storage':'storage'}
  }))})
  const layout=d.createPipelineLayout({bindGroupLayouts:[this.layout]})
  this.kernels=['mark','scan','compact'].map(entryPoint=>d.createComputePipeline({label:'Region '+entryPoint,layout,compute:{module,entryPoint}}))
  this.blank=d.createBuffer({size:16,usage:storage})
 }
 select(list,cam,items,casters=false){
  if(!this.r.options.gpuInstances)return items
  const active=[]
  for(const row of list){
   const o=casters?row:row.object,regions=o.gpuRegions
   if(!regions||items?.has(o)||casters&&!visibleCaster(o,cam))continue
   const batch=this.record(o,cam)
   if(!batch)continue
   if(batch.u[32])active.push(batch)
   ;(items??=new Map()).set(o,batch)
  }
  if(active.length){
   const pass=this.r.commands().beginComputePass({label:'Compact instance regions'})
   for(let i=0;i<3;i++){
    pass.setPipeline(this.kernels[i])
    for(const item of active){
     pass.setBindGroup(0,item.group)
     pass.dispatchWorkgroups(i===1?1:item.u[32])
    }
   }
   pass.end()
  }
  return items
 }
 record(o,cam){
  const r=this.r,d=this.device,g=o.geometry,src=o.gpuRegions,n=src.capacity
  if(!o.isInstancedMesh||o.material.transparent||Array.isArray(o.material)||!g.index||
    g.drawRange.start||g.drawRange.count<g.index.count||o.count!==n||o.instanceMatrix.count<n||
    o.instanceMatrix.meshPerAttribute!==1||o.instanceColor&&(o.instanceColor.count<n||
    o.instanceColor.itemSize!==3||o.instanceColor.meshPerAttribute!==1||!(o.instanceColor.array instanceof Float32Array))||
    n*64>d.limits.maxStorageBufferBindingSize||src.blocks.length/2>d.limits.maxComputeWorkgroupsPerDimension)return null
  for(const name in g.attributes){
   const a=g.attributes[name]
   if(a.isInstancedBufferAttribute||a.data?.isInstancedInterleavedBuffer)return null
  }
  if(!this.kernels)this.init()
  src.update()
  let atlas=this.atlases.get(src)
  if(!atlas){
   const blocks=d.createBuffer({size:src.blocks.byteLength,usage:storage|upload})
   atlas={blocks,version:-1,views:new WeakMap()}
   this.atlases.set(src,atlas)
  }
  let rec=atlas.views.get(cam)
  // Repeated eyes in one submission can have different clip matrices.
  // Leave their second occurrence to the direct range path.
  if(rec?.frame===r.streams.sequence||atlas.frame===r.streams.sequence&&atlas.version!==src.version)return null
  if(atlas.version!==src.version){
   if(src.length)d.queue.writeBuffer(atlas.blocks,0,src.blocks.buffer,0,src.length*8)
   atlas.version=src.version
  }
  atlas.frame=r.streams.sequence
  const color=o.instanceColor
  if(!rec){
   const make=(size,usage)=>d.createBuffer({size,usage:r.debugReadback?usage|readback:usage})
   const data=new ArrayBuffer(144)
   rec={f:new Float32Array(data),u:new Uint32Array(data),input:make(144,uniform|upload),
    output:make(64*n,storage|vertex),tint:make(color?12*n:4,storage|vertex),coloured:!!color,
    args:make(20,storage|indirect|upload),runs:make(src.blocks.length*16,storage)}
   atlas.views.set(cam,rec)
  }else if(color&&!rec.coloured){
   r.garbage.push(rec.tint)
   rec.tint=d.createBuffer({size:12*n,usage:storage|vertex|(r.debugReadback?readback:0)})
   rec.coloured=true;rec.group=null
  }
  rec.frame=r.streams.sequence
  const transforms=r.streams.get(o.instanceMatrix,vertex)
  const rgb=color?r.streams.get(color,vertex):this.blank
  // An upload callback can add a colour stream after the output was sized.
  if(o.instanceColor!==color)return null
  if(!rec.group||transforms!==rec.transforms||rgb!==rec.rgb){
   rec.transforms=transforms;rec.rgb=rgb
   rec.group=d.createBindGroup({layout:this.layout,
    entries:[rec.input,atlas.blocks,transforms,rgb,rec.runs,rec.args,rec.output,rec.tint].map((buffer,binding)=>({binding,resource:{buffer}}))})
  }
  if(!src.length){
   // Preserve the live indirect address for bundles and clear the previous
   // instance count without a mark, scan or scatter dispatch.
   rec.u[32]=0
   if(rec.emptyCount!==g.index.count){
    emptyDraw[0]=g.index.count
    d.queue.writeBuffer(rec.args,0,emptyDraw)
    rec.emptyCount=g.index.count
   }
  }else{
   rec.emptyCount=null
   visibleRequest(o,cam,rec)
   uploadRequest(d.queue,rec)
  }
  return rec
 }
 dispose(){this.blank?.destroy()}
}
