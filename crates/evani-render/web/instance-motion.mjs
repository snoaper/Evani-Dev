// Display poses for stable instance indices. The simulation owns both samples.
// All views, including shadow casters, use the same vertex buffer for a frame.
export const instanceMotionShader=`
@group(0) @binding(0) var<uniform> frame:vec2f; // fraction, squared jump limit
@group(0) @binding(1) var<uniform> counts:vec2u; // live, common to both samples
@group(0) @binding(2) var<storage,read> prior:array<mat4x4f>;
@group(0) @binding(3) var<storage,read> live:array<mat4x4f>;
@group(0) @binding(4) var<storage,read_write> poses:array<mat4x4f>;

// Preserve local Z (forward) and the sign of the basis. Remove the small
// roundoff in authored axes before applying the same rotation to all three.
fn basis(m:mat3x3f,h:f32)->mat3x3f{
 let x=normalize(cross(m[1],m[2]))*h;
 return mat3x3f(x,cross(m[2],x)*h,m[2]);
}
fn rotate(v:vec3f,q:vec4f)->vec3f{
 let d=cross(q.xyz,v);
 return v+2.*(d*q.w+cross(q.xyz,d));
}
fn pose(a:mat4x4f,b:mat4x4f,t:f32)->mat4x4f{
 if(t<=0.){return a;}
 let step=b[3].xyz-a[3].xyz;
 if(dot(step,step)>frame.y){return b;}
 let sa=vec3f(length(a[0].xyz),length(a[1].xyz),length(a[2].xyz));
 let sb=vec3f(length(b[0].xyz),length(b[1].xyz),length(b[2].xyz));
 // Zero-size slots often mark a hidden or recycled entity. Never normalize
 // their axes or let one drift in from a holding position.
 if(any(min(sa,sb)<=vec3f(1e-6))){return b;}
 let p=mix(a[3],b[3],t);
 if(all(a[0]==b[0])&&all(a[1]==b[1])&&all(a[2]==b[2])){
  return mat4x4f(b[0],b[1],b[2],p);
 }
 let u=mat3x3f(a[0].xyz/sa.x,a[1].xyz/sa.y,a[2].xyz/sa.z);
 let v=mat3x3f(b[0].xyz/sb.x,b[1].xyz/sb.y,b[2].xyz/sb.z);
 let da=determinant(u);
 let db=determinant(v);
 // Shear and changes of handedness have no unambiguous TRS path.
 if(da*db<.999){return b;}
 let x=basis(u,sign(da));
 let y=basis(v,sign(db));
 // Quaternion of the relative rotation y*transpose(x), in parent space.
 // A turn of 150 degrees or more per tick is a discontinuity.
 let w=1.+dot(x[0],y[0])+dot(x[1],y[1])+dot(x[2],y[2]);
 if(w<=.2679492){return b;}
 let axis=cross(x[0],y[0])+cross(x[1],y[1])+cross(x[2],y[2]);
 var q:vec4f;
 if(w>3.99){
  // Normalized linear interpolation is accurate for small tick angles,
  // and handles a stationary orientation without normalizing a zero axis.
  q=normalize(mix(vec4f(0.,0.,0.,1.),normalize(vec4f(axis,w)),t));
 }else{
  let angle=atan2(length(axis),w)*t;
  q=vec4f(normalize(axis)*sin(angle),cos(angle));
 }
 let s=mix(sa,sb,t);
 return mat4x4f(vec4f(rotate(x[0],q)*s.x,0.),vec4f(rotate(x[1],q)*s.y,0.),
                vec4f(rotate(x[2],q)*s.z,0.),p);
}

@compute @workgroup_size(64)
fn samplePose(@builtin(global_invocation_id) id:vec3u){
 let i=id.x;
 if(i>=counts.x){return;}
 let b=live[i];
 if(frame.x>=1.||i>=counts.y){poses[i]=b;return;}
 poses[i]=pose(prior[i],b,frame.x);
}
`

// A per-surface ceiling of 48 MiB for three full matrix streams. Beyond
// either limit the caller can still render the ordinary authored vertices.
const maxBanks=128,maxMatrices=262144
const storage=128,uniform=64,vertex=32,upload=8,readback=4

function retire(surface,device,buffer){
 // Encoded work may still refer to the old allocation until Surface.flush().
 if(surface.encoder&&surface.device===device&&!surface.disposed&&!surface.lost)surface.garbage.push(buffer)
 else buffer.destroy()
}

export class InstanceMotion{
 banks=new Map();capacity=0;frame=0;params=new Float32Array(2)
 constructor(surface){
  this.surface=surface
  this.device=surface.device
  const limits=this.device?.limits
  this.limit=Math.min(maxMatrices,(limits?.maxComputeWorkgroupsPerDimension??65535)*64,
   Math.floor((limits?.maxStorageBufferBindingSize??134217728)/64),
   Math.floor((limits?.maxBufferSize??268435456)/64))
 }
 get active(){
  const s=this.surface
  return !this.disposed&&!s.disposed&&!s.lost&&this.device===s.device
 }
 get available(){return this.active&&!!this.pipeline}
 ready(){
  if(!this.active||!this.device?.createComputePipelineAsync)return Promise.resolve(false)
  return this.warming??=this.compile()
 }
 async compile(){
  const device=this.device,label='Interpolate instance poses'
  try{
   const module=device.createShaderModule({label,code:instanceMotionShader})
   const pipeline=await device.createComputePipelineAsync({label,layout:'auto',compute:{module,entryPoint:'samplePose'}})
   if(!this.active)return false
   this.layout=pipeline.getBindGroupLayout(0)
   this.input=device.createBuffer({label,size:8,usage:uniform|upload})
   this.pipeline=pipeline
   return true
  }catch(error){
   if(this.active)this.surface.reportShader?.(label,instanceMotionShader,[error])
   return false
  }
 }
 // Optional during loading, once ready() succeeds. No source data is needed.
 warm(owner,capacity){
  if(!this.available||!owner||!Number.isSafeInteger(capacity)||capacity<=0||capacity>this.limit)return false
  const old=this.banks.get(owner)
  if(old?.capacity>=capacity)return true
  if((!old&&this.banks.size>=maxBanks)||this.capacity+capacity-(old?.capacity??0)>maxMatrices)return false
  const owned=[]
  const make=(size,usage)=>{
   const buffer=this.device.createBuffer({size,usage})
   owned.push(buffer)
   return buffer
  }
  let next
  try{
   const bounds=make(8,uniform|upload),size=capacity*64
   const a=make(size,storage|upload),b=make(size,storage|upload)
   const output=make(size,storage|vertex|(this.surface.debugReadback?readback:0))
   const group=(prev,curr)=>this.device.createBindGroup({layout:this.layout,
    entries:[this.input,bounds,prev,curr,output].map((buffer,binding)=>({binding,resource:{buffer}}))})
   next={capacity,owned,output,bounds,counts:new Uint32Array(2),inputs:[a,b],
    groups:[group(a,b),group(b,a)],side:0,version:null}
  }catch(error){
   for(const buffer of owned)buffer.destroy()
   this.surface.reportShader?.('Instance motion buffers',instanceMotionShader,[error])
   return false
  }
  if(old)this.release(owner)
  this.banks.set(owner,next)
  this.capacity+=capacity
  return true
 }
 // Once per presentation, before opening any render pass. Use try/finally
 // with end(). No commands or uploads are needed for an empty presentation.
 begin(alpha,maxDelta=5){
  if(!this.available)return false
  if(this.open)throw Error('Instance motion pass already open')
  if(!Number.isFinite(alpha)||!Number.isFinite(maxDelta)||maxDelta<0)throw RangeError('Invalid motion interval')
  const t=Math.fround(Math.min(1,Math.max(0,alpha))),limit=Math.fround(maxDelta*maxDelta)
  if(this.params[0]!==t||this.params[1]!==limit||!this.frame){
   this.params[0]=t;this.params[1]=limit;this.upload=true
  }
  this.frame++;this.open=true
  return true
 }
 // One call per owner. A consecutive version promises that previous is
 // the last current pose. Skip a serial after a cut, reset or source change.
 // Newly active indices have no history and always use the current matrix.
 mix(owner,previous,current,version,count,previousCount=count){
  if(!this.open||!this.available||!Number.isSafeInteger(version)||!Number.isSafeInteger(count)||count<=0||
     !Number.isSafeInteger(previousCount)||previousCount<0||!(current instanceof Float32Array)||count*16>current.length)return null
  const shared=Math.min(count,previousCount)
  if(shared&&(!(previous instanceof Float32Array)||shared*16>previous.length))return null
  let bank=this.banks.get(owner)
  if(bank?.frame===this.frame)throw Error('Instance owner sampled twice in one presentation')
  if(!bank||bank.capacity<count){
   if(!this.warm(owner,count))return null
   bank=this.banks.get(owner)
  }
  const queue=this.device.queue,bounds=bank.counts
  const resized=bounds[0]!==count||bounds[1]!==shared
  if(resized||version!==bank.version){
   const reuse=bank.version!==null&&version===bank.version+1&&shared<=bounds[0]
   if(reuse)bank.side^=1
   else if(shared)queue.writeBuffer(bank.inputs[bank.side],0,previous,0,shared*16)
   queue.writeBuffer(bank.inputs[1-bank.side],0,current,0,count*16)
   if(resized){
    bounds[0]=count;bounds[1]=shared
    queue.writeBuffer(bank.bounds,0,bounds)
   }
   bank.version=version
  }
  if(!this.pass){
   if(this.upload){queue.writeBuffer(this.input,0,this.params);this.upload=false}
   this.pass=this.surface.commands().beginComputePass({label:'Interpolate instance poses'})
   this.pass.setPipeline(this.pipeline)
  }
  this.pass.setBindGroup(0,bank.groups[bank.side])
  this.pass.dispatchWorkgroups(Math.ceil(count/64))
  bank.frame=this.frame
  return bank.output
 }
 end(){
  this.pass?.end()
  this.pass=null;this.open=false
 }
 release(owner){
  const bank=this.banks.get(owner)
  if(!bank)return
  this.banks.delete(owner);this.capacity-=bank.capacity
  for(const buffer of bank.owned)retire(this.surface,this.device,buffer)
 }
 dispose(){
  if(this.disposed)return
  this.end()
  for(const owner of this.banks.keys())this.release(owner)
  if(this.input)retire(this.surface,this.device,this.input)
  this.input=this.layout=this.pipeline=this.warming=null;this.disposed=true
 }
}
