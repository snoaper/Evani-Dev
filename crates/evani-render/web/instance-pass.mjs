import {RegionPass,uploadRequest,visibleCaster} from './regions.mjs'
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
  let n=countOneBits(bits);
  let offset=vec4u(0u,n.x,n.x+n.y,n.x+n.y+n.z);
  if(keep){
   let dest=first+offset[word]+countOneBits(bits[word]&(bit-1u));
   output[dest*4u]=m[0];output[dest*4u+1u]=m[1];
   output[dest*4u+2u]=m[2];output[dest*4u+3u]=m[3];
   if(view.colours!=0u){for(var k=0u;k<3u;k++){tint[dest*3u+k]=rgb[i*3u+k];}}
   for(var k=0u;k<view.words;k++){
    payload[dest*view.words+k]=source[i*view.words+k];
   }
  }
  first+=offset.w+n.w;
  workgroupBarrier();
 }
 if(lane==0u){draw=Draw(view.triangles,first,0u,0i,0u);}
}
`

const pv=new Matrix4(),volume=new Frustum()
const storage=128,upload=8,indirect=256,uniform=64,vertex=32

function cameraVolume(camera){
 return volume.setFromProjectionMatrix(pv.multiplyMatrices(camera.projectionMatrix,camera.matrixWorldInverse))
}

// A bank wholly inside the view has nothing to compact. Use the existing
// aggregate bounds only as a hint to take the ordinary full draw. A stale
// bound on a moving bank can never make a visible instance disappear.
function enclosed(o,frustum){
 const b=o.boundingSphere
 if(!b||b.radius<0)return false
 const m=o.matrixWorld.elements,c=b.center
 const x=m[0]*c.x+m[4]*c.y+m[8]*c.z+m[12]
 const y=m[1]*c.x+m[5]*c.y+m[9]*c.z+m[13]
 const z=m[2]*c.x+m[6]*c.y+m[10]*c.z+m[14]
 const r2=b.radius*b.radius
 for(const p of frustum.planes){
  const n=p.normal,d=n.x*x+n.y*y+n.z*z+p.constant
  if(d<0)return false
  const a=n.x*m[0]+n.y*m[1]+n.z*m[2],t=n.x*m[4]+n.y*m[5]+n.z*m[6],s=n.x*m[8]+n.y*m[9]+n.z*m[10]
  if(d*d<r2*(a*a+t*t+s*s))return false
 }
 return true
}

export function instanceRequest(object,camera,slot,frustum=cameraVolume(camera)){
 const {geometry:g}=object
 if(!g.boundingSphere)g.computeBoundingSphere()
 const {center,radius}=g.boundingSphere
 const {f,u}=slot,m=object.matrixWorld.elements
 for(let i=0;i<6;i++){
  // Express the camera half-spaces in the local coordinates used by
  // this bank. Transpose multiplication preserves the signed world
  // distance, even for nested transforms with shear or unequal scale.
  const p=frustum.planes[i],{x,y,z}=p.normal,k=i*4
  f[k]=x*m[0]+y*m[1]+z*m[2]
  f[k+1]=x*m[4]+y*m[5]+z*m[6]
  f[k+2]=x*m[8]+y*m[9]+z*m[10]
  f[k+3]=x*m[12]+y*m[13]+z*m[14]+p.constant+(object.worldMargin||0)
 }
 center.toArray(f,24);f[27]=radius+(object.cullMargin||0)
 u[28]=object.count;u[29]=slot.words;u[30]=g.index.count;u[31]=+!!object.instanceColor
}

export function instancePayload(o){
 const g=o.geometry
 if(!o.gpuInstances||!o.isInstancedMesh||o.firstInstance||o.morphTexture||o.count<24||o.count>8192||!g.index||
    g.drawRange.start!==0||g.drawRange.count<g.index.count||g.index.count*o.count<(o.gpuMinIndices??60000)||
    o.material.transparent||Array.isArray(o.material)||o.instanceMatrix.count<o.count||
    !(o.instanceMatrix.array instanceof Float32Array)||o.instanceMatrix.itemSize!==16||
    o.instanceMatrix.meshPerAttribute!==1||o.instanceColor&&(o.instanceColor.itemSize!==3||
    o.instanceColor.meshPerAttribute!==1||!(o.instanceColor.array instanceof Float32Array)||o.instanceColor.count<o.count))return false
 let payload=o.gpuInstanceIdStream??null
 if(payload&&(payload.count<o.count||payload.itemSize!==1||payload.meshPerAttribute!==1||
   !payload.isInstancedBufferAttribute||!(payload.array instanceof Float32Array)))return false
 for(const key in g.attributes){
  const a=g.attributes[key]
  if(!a.isInstancedBufferAttribute&&!a.data?.isInstancedInterleavedBuffer)continue
  const stream=a.data??a,n=stream.stride??stream.itemSize
  if(payload&&payload!==stream||stream.meshPerAttribute!==1||!(stream.array instanceof Float32Array)||
     stream.count<o.count||!Number.isInteger(n)||n<1||n>32)return false
  payload=stream
 }
 return payload
}

// Streams.get treats a replaced array as a new input even at equal version.
// Check the same snapshot after upload callbacks and again after draw hooks.
function unchanged(stream,version,array){
 return stream?.version===version&&(!array||stream.array===array)
}
function sameInputs(o,b){
 return o.instanceMatrix===b.matrix&&unchanged(b.matrix,b.matrixVersion,b.matrixArray)&&
  o.instanceColor===b.color&&unchanged(b.color,b.colorVersion,b.colorArray)&&
  unchanged(b.extra,b.extraVersion,b.extraArray)
}

export class InstancePass{
 objects=new WeakMap();dispatches=0
 constructor(r){this.r=r;this.device=r.device;this.regions=new RegionPass(r)}
 active(){return !this.disposed&&!this.r.lost&&!this.r.disposed&&this.r.device===this.device}
 descriptor(){
  const module=this.device.createShaderModule({label:'Instance stream compaction',code:instanceShader})
  return {layout:'auto',compute:{module,entryPoint:'visible'}}
 }
 initialize(kernel=this.device.createComputePipeline(this.descriptor())){
  this.blank=this.device.createBuffer({size:16,usage:storage})
  this.kernel=kernel
 }
 // Start on a loading screen if a level uses compacted draws. While the
 // driver is compiling, the ordinary vertex streams remain drawable.
 warm(){
  if(!this.active()||!this.r.options.gpuInstances)return
  if(!this.kernel)this.warming??=this.compile()
  return this.warming
 }
 async compile(){
  try{
   const kernel=await this.device.createComputePipelineAsync(this.descriptor())
   if(this.active())this.initialize(kernel)
  }catch(error){
   // A lost surface receives a fresh InstancePass during restoration.
   // Leave the old pass inert even if the driver settles the job later.
   if(this.active())this.r.reportShader?.('Instance stream compaction',instanceShader,[error])
  }
 }
 request(o,camera,payload,frustum){
  const d=this.device,r=this.r
  let views=this.objects.get(o)
  if(!views){views=new WeakMap();this.objects.set(o,views)}
  let result=views.get(camera)
  if(result?.frame===r.streams.sequence)return null
  const matrix=o.instanceMatrix,capacity=matrix.count
  if(capacity>32768)return null
  const words=payload?.stride??payload?.itemSize??0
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
  const count=o.count
  result.matrix=matrix;result.matrixVersion=matrix.version;result.matrixArray=matrix.array
  result.color=color;result.colorVersion=color?.version;result.colorArray=color?.array
  result.extra=payload;result.extraVersion=payload?.version;result.extraArray=payload?.array
  result.index=o.geometry.index
  const pose=r.streams.get(matrix,vertex)
  const rgb=color?r.streams.get(color,vertex):this.blank
  const input=payload?r.streams.get(payload,vertex):this.blank
  // Upload callbacks may change the live streams or the active range.
  // A tint added now, for example, has only a four-byte output buffer.
  if(o.count!==count||result.index!==o.geometry.index||!sameInputs(o,result))return null
  if(pose!==result.pose||rgb!==result.rgb||input!==result.source){
   result.pose=pose;result.rgb=rgb;result.source=input
   result.group=d.createBindGroup({layout:this.kernel.getBindGroupLayout(0),
    entries:[result.input,pose,rgb,result.output,result.tint,result.args,input,result.payload].map((buffer,binding)=>({binding,resource:{buffer}}))})
  }
  instanceRequest(o,camera,result,frustum)
  uploadRequest(d.queue,result)
  return result
 }
 // Draw hooks can switch the mesh to a cheaper index list for the
 // shadow view, or update animation data after visibility ran. In
 // that case draw directly from the live streams for this pass.
 matches(batch,o,range,layout){
  return !layout.packedInstances&&!layout.objectStride&&!o.firstInstance&&range.start===0&&batch.u[30]===range.count&&
   batch.u[28]===range.instances&&batch.index===o.geometry.index&&
   sameInputs(o,batch)&&(!layout.payload||layout.payload===batch.extra)
 }
 select(list,camera,casters=false){
  if(!this.r.options.gpuInstances||!this.active())return null
  let pass=null,items,grouped,frustum
  for(const entry of list){
   const o=casters?entry:entry.object
   if(o.gpuRegions){(grouped??=[]).push(entry);continue}
   if(!o.gpuInstances||this.warming&&!this.kernel)continue
   const payload=instancePayload(o)
   if(payload===false||items?.has(o))continue
   if(casters&&!visibleCaster(o,camera))continue
   frustum??=cameraVolume(camera)
   if(enclosed(o,frustum))continue
   if(!this.kernel)this.initialize()
   const result=this.request(o,camera,payload,frustum)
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
 dispose(){
  if(this.disposed)return
  this.disposed=true
  this.blank?.destroy();this.regions.dispose()
  this.kernel=this.blank=null
  this.objects=new WeakMap()
 }
}
