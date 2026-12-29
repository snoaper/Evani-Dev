// A sky or local reflection probe, filtered entirely on the owning WebGPU
// device. Only the six captures run the scene shader. A pair of spherical
// Gaussian passes, a six-face reduction, and GGX convolutions use compute.
// Views, tap tables and bindings live across changes to the light.
import {CubeCamera,CubeTarget} from './capture.mjs'
import {CubeReflectionMapping,HalfFloatType,Texture} from './surfaces.mjs'

const format='rgba16float'
const count=6
const usage={read:1,write:2,sample:4,storage:8}
const kernelBytes=16*(1+768)

const shader=`
struct Kernel {
 firstFace:u32,
 count:u32,
 parameter:f32,
 scale:f32,
 taps:array<vec4f,768>,
}
@group(0) @binding(0) var source:texture_cube<f32>;
@group(0) @binding(1) var linear:sampler;
@group(0) @binding(2) var dest:texture_storage_2d_array<rgba16float,write>;
@group(0) @binding(3) var<uniform> k:Kernel;
@group(0) @binding(4) var layer:texture_2d_array<f32>;

// These axes match CubeCamera. A WebGPU cubemap samples row zero
// at +Y on the side faces and at -Z on its upper face.
fn direction(p:vec3u)->vec3f{
 let uv=(vec2f(p.xy)+.5)*2./vec2f(textureDimensions(dest))-1.;
 var d:vec3f;
 switch p.z {
  case 0u:{ d=vec3f(1.,-uv.y,-uv.x); }
  case 1u:{ d=vec3f(-1.,-uv.y,uv.x); }
  case 2u:{ d=vec3f(uv.x,1.,uv.y); }
  case 3u:{ d=vec3f(uv.x,-1.,-uv.y); }
  case 4u:{ d=vec3f(uv.x,-uv.y,1.); }
  default:{ d=vec3f(-uv.x,-uv.y,-1.); }
 }
 return normalize(d);
}

// Both narrow kernels are fixed in the tangent frame. The taps contain
// precomputed unit vectors, with Gaussian weights or GGX input levels.
@compute @workgroup_size(8,8,1) fn lobe(@builtin(global_invocation_id) id:vec3u){
 let p=id+vec3u(0,0,k.firstFace);
 let n=direction(p);
 let axis=select(vec3f(1,0,0),vec3f(0,0,1),abs(n.z)<.999);
 let t=normalize(cross(axis,n));
 let b=cross(n,t);
 var sum=vec3f(0);
 let blur=k.parameter>0.;
 for(var i=0u;i<k.count;i++){
  let ray=k.taps[i];
  let d=t*ray.x+b*ray.y+n*ray.z;
  let lod=select(ray.w,0.,blur);
  let weight=select(ray.z,ray.w,blur);
  sum+=textureSampleLevel(source,linear,d,lod).rgb*weight;
 }
 textureStore(dest,p.xy,p.z,vec4f(sum*k.scale,1.));
}

// Weight every texel on the 16x16 source mip by its solid angle and
// the GGX distribution. Of each opposite pair, one is above the horizon.
@compute @workgroup_size(8,8,1) fn broad(@builtin(global_invocation_id) id:vec3u){
 let p=id+vec3u(0,0,k.firstFace);
 let n=direction(p);
 var sum=vec4f(0);
 for(var i=0u;i<k.count;i++){
  let ray=k.taps[i];
  let cosine=dot(ray.xyz,n);
  let d=select(ray.xyz,-ray.xyz,cosine<0.);
  let c=abs(cosine);
  let denom=1.+k.parameter+(k.parameter-1.)*c;
  let weight=c*ray.w/(denom*denom);
  sum+=vec4f(textureSampleLevel(source,linear,d,k.scale).rgb,1.)*weight;
 }
 textureStore(dest,p.xy,p.z,vec4f(sum.rgb/max(sum.w,.000001),1.));
}

// One bilinear fetch integrates a 2x2 square per face. Every dispatch
// reads a single mip and writes the next mip of the same texture.
@compute @workgroup_size(8,8,1) fn shrink(@builtin(global_invocation_id) p:vec3u){
 let size=textureDimensions(dest);
 if(any(p.xy>=size)){return;}
 let uv=(vec2f(p.xy)+.5)/vec2f(size);
 textureStore(dest,p.xy,p.z,textureSampleLevel(layer,linear,uv,p.z,0.));
}
`

// A fixed 256-ray Hammersley sequence. The lowest roughness level is
// the blurred sky itself and requires no sampling pass.
function narrow(radius,size){
 const taps=[],a=radius*radius,q=a*a
 const bias=Math.log2(size)+.5*Math.log2(6/(256*q))+.5
 let weight=0
 for(let i=0;i<256;i++){
  const x=i/256,inv=1/(1-x+q*x),z=(1-x-q*x)*inv
  if(z<=0)continue
  let inverse=0
  for(let n=i,w=.5;n;n>>=1,w*=.5)inverse+=w*(n&1)
  const angle=inverse*2*Math.PI
  const spread=2*a*Math.sqrt(x*(1-x))*inv
  taps.push(Math.cos(angle)*spread,Math.sin(angle)*spread,z,Math.max(0,Math.log2(q*inv)+bias))
  weight+=z
 }
 return {taps,parameter:0,scale:1/weight}
}

function gaussian(sigma){
 const taps=[],s=Math.min(Math.PI,sigma)/Math.SQRT2
 const extent=Math.min(3,Math.PI/s),truncated=1-Math.exp(-.5*extent*extent)
 let weight=0
 for(let i=0;i<20;i++){
  const theta=s*Math.sqrt(-2*Math.log1p(-(i+.5)/20*truncated))
  const a=i*2.399963229728653,w=Math.sin(theta)/theta
  taps.push(Math.sin(theta)*Math.cos(a),Math.sin(theta)*Math.sin(a),Math.cos(theta),w)
  weight+=w
 }
 return {taps,parameter:1,scale:1/weight}
}

function hemisphere(){
 const taps=[]
 for(let side=0;side<3;side++)for(let y=0;y<16;y++)for(let x=0;x<16;x++){
  const u=(x+.5)/8-1,v=(y+.5)/8-1,r=1/Math.sqrt(1+u*u+v*v)
  if(side===0)taps.push(r,r*u,r*v,r**3)
  else if(side===1)taps.push(r*u,r,r*v,r**3)
  else taps.push(r*u,r*v,r,r**3)
 }
 return taps
}

function pipelines(device){
 const module=device.createShaderModule({label:'Evani cube filtering',code:shader})
 return ['lobe','broad','shrink'].map(entryPoint=>({
  layout:'auto',label:'Evani sky '+entryPoint,compute:{module,entryPoint}
 }))
}

// A single mip, all six faces. Slices select which faces to write using
// firstFace, so no views or uniform data have to change during a frame.
const mip=(texture,baseMipLevel)=>texture.createView({dimension:'2d-array',baseMipLevel,mipLevelCount:1})
function dispatch(encoder,steps){
 const pass=encoder.beginComputePass({label:'Evani cube filter'})
 for(const {pipeline,bindings,width,faces} of steps){
  pass.setPipeline(pipeline)
  pass.setBindGroup(0,bindings)
  pass.dispatchWorkgroups(width,width,faces)
 }
 pass.end()
}

/**
 * Capture a sky or local reflection in linear HDR. For a scene with
 * overlapping geometry set depthBuffer and move camera.position to the
 * sample point. All views share the renderer's device and command stream.
 *
 *   const probe = new CubeFilter(renderer)
 *   await probe.ready(sky)
 *   for (const _ of probe.bake(sky)) {} // first light, before play
 *   scene.environment = probe.texture
 *
 * During play, keep the sky inputs fixed and advance a new bake iterator
 * once per frame. The same texture receives the completed result. Starting
 * another bake replaces any unfinished capture. Call dispose() on teardown.
 */
export class CubeFilter{
 revision=0
 constructor(renderer,{size=256,sigma=.02,near=.1,far=100,depthBuffer=false}={}){
  if(!Number.isInteger(size)||size<64||size>1024||!Number.isInteger(Math.log2(size)))
   throw RangeError('Expected a power of two probe size from 64 to 1024')
  if(!(sigma>=0&&Number.isFinite(sigma)))throw RangeError('Expected a finite nonnegative blur radius')
  this.renderer=renderer;this.size=size;this.sigma=sigma
  this.last=Math.log2(size)-3
  this.capture=new CubeTarget(size,{type:HalfFloatType,depthBuffer})
  this.capture.texture.name='Evani sky capture'
  this.camera=new CubeCamera(near,far,this.capture)
  const faces=Array.from({length:count},()=>({width:size,height:size}))
  const texture=this.texture=new Texture(faces)
  Object.assign(texture,{name:'Evani GGX sky',type:HalfFloatType,mapping:CubeReflectionMapping,
   isCubeTexture:true,isPMREMTexture:true,generateMipmaps:false,flipY:false,
   mipmaps:Array.from({length:this.last+1},(_,i)=>({width:size>>i,height:size>>i}))})
 }

 // Queue compute and the actual capture pipeline during the loading card.
 // Recompile the capture after a lighting tier change, never the filter.
 async ready(world){
  if(this.disposed)throw Error('Disposed cube filter')
  const r=this.renderer,device=r.device
  if(this.device!==device&&this.warming?.device!==device){
   const work=Promise.all(pipelines(device).map(p=>device.createComputePipelineAsync(p))).then(list=>{
    if(!this.disposed&&r.device===device&&this.device!==device)this.allocate(list)
   })
   this.warming={device,work}
  }
  const prev=r.getRenderTarget(),face=r.getActiveCubeFace(),level=r.getActiveMipmapLevel()
  let capture
  try{
   r.setRenderTarget(this.capture)
   capture=r.compileAsync(world,this.camera.views[0])
  }finally{r.setRenderTarget(prev,face,level)}
  await Promise.all([this.warming?.work,capture])
 }

 allocate([lobe,broad,shrink]){
  const r=this.renderer,device=this.device=r.device,size=this.size,last=this.last
  const raw=r.maps.target(this.capture).colors[0].texture
  const sampler=r.maps.sampler(this.texture,format)
  const resources=this.resources=[]
  const cube=(label,mipLevelCount,flags)=>{
   const texture=device.createTexture({label,size:[size,size,count],format,mipLevelCount,usage:flags})
   resources.push(texture)
   return texture
  }
  // Blur in the first mip of the work cube before using its other mips
  // for filtered radiance. Only publish once all faces and levels agree.
  const source=cube('Evani sky mip chain',last+4,usage.sample|usage.storage|usage.read|usage.write)
  const work=cube('Evani sky work',last+1,usage.sample|usage.storage|usage.read)
  const visible=cube('Evani sky radiance',last+1,usage.sample|usage.write|usage.read)
  this.texture.externalGPU=r.maps.wrap(visible,this.texture,'cube')
  const pass=(pipeline,entries,n,faces)=>({
   pipeline,bindings:device.createBindGroup({layout:pipeline.getBindGroupLayout(0),entries}),
   width:Math.ceil(n/8),faces
  })
  const make=(pipeline,input,output,lod,kernel,first=0,faces=6)=>{
   const buffer=device.createBuffer({label:'Evani reflection samples',size:kernelBytes,usage:64,mappedAtCreation:true})
   resources.push(buffer)
   const data=buffer.getMappedRange(),f=new Float32Array(data),u=new Uint32Array(data)
   u[0]=first;u[1]=kernel.taps.length/4;f[2]=kernel.parameter;f[3]=kernel.scale
   f.set(kernel.taps,4)
   buffer.unmap()
   return pass(pipeline,[
    {binding:0,resource:input},{binding:1,resource:sampler},
    {binding:2,resource:mip(output,lod)},{binding:3,resource:{buffer}}
   ],size>>lod,faces)
  }
  const chunks=this.chunks=[]
  const reduction=[]
  if(this.sigma>0){
   const kernel=gaussian(this.sigma)
   chunks.push([make(lobe,raw.createView({dimension:'cube'}),work,0,kernel)])
   reduction.push(make(lobe,work.createView({dimension:'cube',mipLevelCount:1}),source,0,kernel))
  }else{
   this.unblurred={raw,source}
  }
  for(let l=1;l<source.mipLevelCount;l++)reduction.push(pass(shrink,[
   {binding:1,resource:sampler},{binding:2,resource:mip(source,l)},{binding:4,resource:mip(source,l-1)}
  ],size>>l,count))
  chunks.push(reduction)
  const sky=source.createView({dimension:'cube'}),taps=hemisphere()
  for(let level=1;level<=last;level++){
   const radius=1-Math.sqrt(1-level/last),wide=level>last-3
   const kernel=wide?{taps,parameter:radius**4,scale:Math.log2(size/16)}:narrow(radius,size)
   // Divide the two busiest specular bands and the first integration
   // band across frames. No GPU work waits for a CPU readback.
   const pixels=(size>>level)**2,budget=wide?32*32*3:128*128
   const faces=pixels>budget/2?1:pixels>budget/3?2:pixels>budget/6?3:6
   for(let first=0;first<count;first+=faces)
    chunks.push([make(wide?broad:lobe,sky,work,level,kernel,first,faces)])
  }
  this.copies=Array.from({length:last+1},(_,mipLevel)=>[
   {texture:mipLevel?work:source,mipLevel},{texture:visible,mipLevel},[size>>mipLevel,size>>mipLevel,count]
  ])
 }

 // Generators may be abandoned at any yield. The next bake always takes
 // six fresh views and overwrites all working data before publishing.
 *bake(world){
  if(this.disposed)throw Error('Disposed cube filter')
  const r=this.renderer,device=r.device,revision=++this.revision
  if(r.lost)return
  // Manual steppers can request a synchronous first capture without ready().
  if(this.device!==device)this.allocate(pipelines(device).map(p=>device.createComputePipeline(p)))
  for(let face=0;face<count;face+=2){
   if(revision!==this.revision||r.lost||device!==r.device)return
   this.camera.update(r,world,face,2)
   yield
  }
  const chunks=this.chunks
  for(let i=0;i<chunks.length;i++){
   if(revision!==this.revision||r.lost||device!==r.device)return
   const encoder=r.commands()
   if(!i&&this.unblurred){
    const {raw,source}=this.unblurred
    encoder.copyTextureToTexture({texture:raw},{texture:source},[this.size,this.size,count])
   }
   dispatch(encoder,chunks[i])
   if(i===chunks.length-1)
    for(const [from,to,extent] of this.copies)encoder.copyTextureToTexture(from,to,extent)
   yield
  }
 }

 dispose(){
  if(this.disposed)return
  this.disposed=true;this.revision++
  this.capture.dispose()
  for(const gpu of this.resources??[])this.renderer.maps.retire(gpu)
  this.texture.externalGPU=null
  this.texture.dispose()
  this.resources=this.chunks=this.copies=this.unblurred=this.warming=null
 }
}
