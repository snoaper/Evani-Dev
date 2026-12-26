import {RegionPass} from './regions.mjs'
import {Frustum} from './spatial.mjs'
import {Matrix4} from './math.mjs'

// Per-view compute filter for instanced opaque props with arbitrary
// nonuniform scaling. Keep the matrix, colour and an optional packed
// per-instance payload (e.g. joint damage, heat and weather) coherent.
// Input order is preserved within and across each 128-instance window.
export const instanceShader=`
struct Request {
 planes:array<vec4f,6>,sphere:vec4f,
 count:u32,words:u32,triangles:u32,colours:u32
}
struct Draw { count:u32,instances:u32,first:u32,base:i32,start:u32 }
@group(0) @binding(0) var<uniform> view:Request;
@group(0) @binding(1) var<storage,read> poses:array<mat4x4f>;
@group(0) @binding(2) var<storage,read> rgb:array<f32>;
@group(0) @binding(3) var<storage,read_write> output:array<vec4f>;
@group(0) @binding(4) var<storage,read_write> tint:array<f32>;
@group(0) @binding(5) var<storage,read_write> draw:Draw;
@group(0) @binding(6) var<storage,read> source:array<u32>;
@group(0) @binding(7) var<storage,read_write> payload:array<u32>;

var<workgroup> mask:array<atomic<u32>,4>;

fn inside(m:mat4x4f)->bool{
 let c=m*vec4f(view.sphere.xyz,1.);
 for(var j=0u;j<6u;j++){
  let h=view.planes[j];
  let d=dot(c,h);
  // Project the sphere on the transformed plane rather than stretching
  // all three axes by the largest scale. This also handles shear.
  let t=vec3f(dot(m[0].xyz,h.xyz),dot(m[1].xyz,h.xyz),dot(m[2].xyz,h.xyz));
  let slack=.002+dot(abs(c),abs(h))*.000003;
  if(d < -(view.sphere.w*length(t)+slack)){return false;}
 }
 return true;
}
@compute @workgroup_size(128)
fn visible(@builtin(local_invocation_index) lane:u32){
 let word=lane>>5u;
 let bit=1u<<(lane&31u);
 var first=0u;
 for(var base=0u;base<view.count;base+=128u){
  if(lane<4u){atomicStore(&mask[lane],0u);}
  let i=base+lane;
  var m:mat4x4f;
  var keep=false;
  if(i<view.count){m=poses[i];keep=inside(m);}
  workgroupBarrier();
  if(keep){atomicOr(&mask[word],bit);}
  workgroupBarrier();
  // Rank by source lane, independent of subgroup size or execution order.
  let bits=vec4u(atomicLoad(&mask[0]),atomicLoad(&mask[1]),atomicLoad(&mask[2]),atomicLoad(&mask[3]));
  let counts=countOneBits(bits);
  if(keep){
   var dest=first+countOneBits(bits[word]&(bit-1u));
   for(var k=0u;k<word;k++){dest+=counts[k];}
   output[dest*4u]=m[0];output[dest*4u+1u]=m[1];
   output[dest*4u+2u]=m[2];output[dest*4u+3u]=m[3];
   if(view.colours!=0u){for(var k=0u;k<3u;k++){tint[dest*3u+k]=rgb[i*3u+k];}}
   for(var k=0u;k<view.words;k++){
    payload[dest*view.words+k]=source[i*view.words+k];
   }
  }
  first+=counts.x+counts.y+counts.z+counts.w;
  workgroupBarrier();
 }
 if(lane==0u){draw=Draw(view.triangles,first,0u,0i,0u);}
}
`

const identity=new Matrix4(),pv=new Matrix4(),volume=new Frustum()
const storage=128,upload=8,indirect=256,uniform=64,vertex=32

export function instanceRequest(object,camera,slot){
 const {geometry:g}=object
 if(!g.boundingSphere)g.computeBoundingSphere()
 const {center,radius}=g.boundingSphere
 const {f,u}=slot
 const frustum=volume.setFromProjectionMatrix(pv.multiplyMatrices(camera.projectionMatrix,camera.matrixWorldInverse))
 for(let i=0;i<6;i++){
  const p=frustum.planes[i]
  p.normal.toArray(f,i*4);f[i*4+3]=p.constant+(object.worldMargin||0)
 }
 center.toArray(f,24);f[27]=radius+(object.cullMargin||0)
 u[28]=object.count;u[29]=slot.words;u[30]=g.index.count;u[31]=+!!object.instanceColor
}

export function instancePayload(o){
 const g=o.geometry
 if(!o.gpuInstances||!o.isInstancedMesh||o.count<24||o.count>8192||!g.index||
    g.drawRange.start!==0||g.drawRange.count<g.index.count||g.index.count*o.count<60000||
    o.material.transparent||Array.isArray(o.material)||!o.matrixWorld.equals(identity)||
    o.instanceMatrix.meshPerAttribute!==1||o.instanceColor&&(o.instanceColor.itemSize!==3||
    o.instanceColor.meshPerAttribute!==1||!(o.instanceColor.array instanceof Float32Array)||o.instanceColor.count<o.count))return false
 let payload=null
 for(const key in g.attributes){
  const a=g.attributes[key]
  if(!a.isInstancedBufferAttribute&&!a.data?.isInstancedInterleavedBuffer)continue
  const stream=a.data??a,n=stream.stride
  if(payload&&payload!==stream||stream.meshPerAttribute!==1||!(stream.array instanceof Float32Array)||
     stream.count<o.count||!Number.isInteger(n)||n<1||n>32)return false
  payload=stream
 }
 return payload
}
export class InstancePass{
 objects=new WeakMap();dispatches=0
 constructor(r){this.r=r;this.device=r.device;this.regions=new RegionPass(r)}
 initialize(){
  const d=this.device
  const module=d.createShaderModule({label:'Instance stream compaction',code:instanceShader})
  this.kernel=d.createComputePipeline({layout:'auto',compute:{module,entryPoint:'visible'}})
  this.blank=d.createBuffer({size:16,usage:storage})
 }
 request(o,camera,payload){
  const d=this.device,r=this.r
  let views=this.objects.get(o)
  if(!views){views=new WeakMap();this.objects.set(o,views)}
  let result=views.get(camera)
  if(result?.frame===r.streams.sequence)return null
  const capacity=o.instanceMatrix.count
  if(capacity>32768)return null
  const words=payload?.stride??0
  const color=o.instanceColor,coloured=!!color
  if(!result||capacity>result.capacity||words!==result.words||coloured!==result.coloured){
   if(result)for(const b of result.owned)r.garbage.push(b)
   const owned=[]
   const make=(size,usage)=>{
    const b=d.createBuffer({size,usage:this.r.debugReadback?usage|4:usage});owned.push(b);return b
   }
   const data=new ArrayBuffer(128)
   result={capacity,words,payload:make(Math.max(4,4*words*capacity),storage|vertex),f:new Float32Array(data),u:new Uint32Array(data),owned,input:make(128,uniform|upload),
    output:make(64*capacity,storage|vertex),coloured,tint:make(coloured?12*capacity:4,storage|vertex),args:make(20,storage|indirect)}
   views.set(camera,result)
  }
  result.frame=r.streams.sequence
  const pose=r.streams.get(o.instanceMatrix,vertex)
  const rgb=color?r.streams.get(color,vertex):this.blank
  const input=payload?r.streams.get(payload,vertex):this.blank
  if(pose!==result.pose||rgb!==result.rgb||input!==result.source){
   result.pose=pose;result.rgb=rgb;result.source=input
   result.group=d.createBindGroup({layout:this.kernel.getBindGroupLayout(0),
    entries:[result.input,pose,rgb,result.output,result.tint,result.args,input,result.payload].map((buffer,binding)=>({binding,resource:{buffer}}))})
  }
  instanceRequest(o,camera,result)
  // An upload callback can add or replace the tint stream after allocation.
  if(o.instanceColor!==color)return null
  d.queue.writeBuffer(result.input,0,result.f)
  return result
 }
 select(list,camera,casters=false){
  if(!this.r.options.gpuInstances)return null
  let pass=null,items,grouped
  for(const entry of list){
   const o=casters?entry:entry.object
   if(o.gpuRegions){(grouped??=[]).push(entry);continue}
   const payload=instancePayload(o)
   if(payload===false||items?.has(o))continue
   if(casters&&o.frustumCulled&&!o.intersectsFrustum(camera.casterVolume))continue
   if(!this.kernel)this.initialize()
   const result=this.request(o,camera,payload)
   if(!result)continue
   if(!pass){
    pass=this.r.commands().beginComputePass({label:'Cull prop instances'})
    pass.setPipeline(this.kernel);items=new Map()
   }
   pass.setBindGroup(0,result.group);pass.dispatchWorkgroups(1)
   items.set(o,result);this.dispatches++
  }
  pass?.end()
  return grouped?this.regions.select(grouped,camera,items,casters):items
 }
 dispose(){this.blank?.destroy();this.regions.dispose()}
}
