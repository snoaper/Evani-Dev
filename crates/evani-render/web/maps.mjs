import {FloatType,HalfFloatType,RedFormat,RedIntegerFormat,RGFormat,RGIntegerFormat,UnsignedIntType,
 NearestFilter,LinearMipmapLinearFilter,RepeatWrapping} from './surfaces.mjs'

const linear='linear',nearest='nearest'
const levels=(w,h)=>1+Math.floor(Math.log2(Math.max(w,h)))
const wrap=v=>v===RepeatWrapping?'repeat':'clamp-to-edge'
function channels(t){return t.format===RedFormat||t.format===RedIntegerFormat?1:t.format===RGFormat||t.format===RGIntegerFormat?2:4}
export function gpuFormat(t){
 if(t.isDepthTexture)return 'depth32float'
 const base=['','r','rg','','rgba'][channels(t)]
 if(t.type===FloatType)return base+'32float'
 if(t.type===HalfFloatType)return base+'16float'
 if(t.type===UnsignedIntType)return base+'32uint'
 if(t.format===RedIntegerFormat||t.format===RGIntegerFormat)return base+'8uint'
 return base+'8unorm'+(t.colorSpace==='srgb'&&base==='rgba'?'-srgb':'')
}

const blit=`
@group(0) @binding(0) var source:texture_2d<f32>;
@group(0) @binding(1) var bilinear:sampler;
struct Corner { @builtin(position) clip:vec4f, @location(0) uv:vec2f }
@vertex fn corner(@builtin(vertex_index) k:u32)->Corner{
 let uv=vec2f(f32((k<<1u)&2u),f32(k&2u));
 return Corner(vec4f(uv*vec2f(2,-2)+vec2f(-1,1),0,1),uv);
}
@fragment fn down2d(input:Corner)->@location(0) vec4f{
 return textureSampleLevel(source,bilinear,input.uv,0);
}`

const volumeFilter=`
@group(0) @binding(0) var fromLevel:texture_3d<f32>;
@group(0) @binding(1) var bilinear:sampler;
@group(0) @binding(2) var toLevel:texture_storage_3d<rgba8unorm,write>;
@compute @workgroup_size(4,4,4) fn down(@builtin(global_invocation_id) p:vec3u){
 let dims=textureDimensions(toLevel);
 if(any(p>=dims)){return;}
 let uv=(vec3f(p)+.5)/vec3f(dims);
 textureStore(toLevel,p,textureSampleLevel(fromLevel,bilinear,uv,0));
}`

// Importance-sampled GGX prefilter. The last mip is cosine-weighted diffuse
// irradiance. Keep the highest band sharp for polished trim and glazing.
const environment=`
const PI=3.14159265359;
@group(0) @binding(0) var sky:texture_2d<f32>;
@group(0) @binding(1) var linear:sampler;
@group(0) @binding(2) var radiance:texture_storage_2d_array<rgba16float,write>;
fn ll(n:vec3f)->vec2f{return vec2f(atan2(n.z,n.x)*.159154943+.5,asin(clamp(n.y,-1.,1.))*.318309886+.5);}
@compute @workgroup_size(8,8,1) fn bake(@builtin(global_invocation_id) p:vec3u){
 let dims=textureDimensions(radiance);
 if(any(p.xy>=dims)){return;}
 let uv=(vec2f(p.xy)+.5)/vec2f(dims);
 let a=(uv.x-.5)*2.*PI;
 let h=(uv.y-.5)*PI;
 let n=vec3f(cos(a)*cos(h),sin(h),sin(a)*cos(h));
 let t=vec3f(-sin(a),0,cos(a));
 let b=cross(n,t);
 if(p.z==0u){textureStore(radiance,p.xy,p.z,textureSampleLevel(sky,linear,uv,0));return;}
 var light=vec3f(0);var weight=0.;
 let alpha=pow(f32(p.z)/7.,4.);
 let samples=select(64u,256u,p.z>4u);
 for(var i=0u;i<samples;i++){
   let x=(f32(i)+.5)/f32(samples);
   let phi=6.28318530718*(f32(reverseBits(i))*2.3283064365386963e-10);
   let cosine=select(sqrt((1.-x)/(1.+(alpha-1.)*x)),sqrt(1.-x),p.z==8u);
   let axis=cosine*n+sqrt(max(0.,1.-cosine*cosine))*(t*cos(phi)+b*sin(phi));
   let l=select(reflect(-n,axis),axis,p.z==8u);
   let k=select(max(0.,dot(l,n)),1.,p.z==8u);
   light+=textureSampleLevel(sky,linear,ll(l),0).rgb*k;
   weight+=k;
 }
 textureStore(radiance,p.xy,p.z,vec4f(light/max(.001,weight),1.));
}`

const usage={sample:4,upload:2,copy:1,target:16,storage:8}
export class Maps{
 images=new WeakMap();targets=new WeakMap();samplers=new Map();filters=new Map()
 probes=new WeakMap();empty=new Map();next=0
 constructor(device,retire){
  this.device=device;this.retire=retire
  this.filterSampler=device.createSampler({minFilter:linear,magFilter:linear})
  this.comparison=device.createSampler({compare:'less-equal',minFilter:linear,magFilter:linear})
 }
 sampler(t,format){
  const integer=format.endsWith('uint')||format.endsWith('sint')
  const point=integer||format==='depth32float'||(format.endsWith('32float')&&!this.device.features.has('float32-filterable'))
  const magFilter=point||t.magFilter===NearestFilter?nearest:linear
  const minFilter=point||t.minFilter===NearestFilter?nearest:linear
  const mipmapFilter=!point&&t.minFilter===LinearMipmapLinearFilter?linear:nearest
  const maxAnisotropy=magFilter===linear&&minFilter===linear&&mipmapFilter===linear?Math.min(16,Math.max(1,t.anisotropy||1)):1
  const addressModeU=wrap(t.wrapS),addressModeV=wrap(t.wrapT),addressModeW=wrap(t.wrapR)
  const key=[addressModeU,addressModeV,addressModeW,magFilter,minFilter,mipmapFilter,maxAnisotropy].join('/')
  if(!this.samplers.has(key))this.samplers.set(key,this.device.createSampler({addressModeU,addressModeV,addressModeW,magFilter,minFilter,mipmapFilter,maxAnisotropy}))
  return this.samplers.get(key)
 }
 wrap(texture,descriptor={},dimension='2d'){
  const format=texture.format,id=++this.next
  return {texture,format,id,dimension,view:texture.createView({dimension}),sampler:this.sampler(descriptor,format),version:-1}
 }
 allocate(w,h,d,format,dim,mips,label,target=false){
  const volume=dim==='3d'
  const flags=usage.sample|usage.upload|usage.copy|(!volume&&(!format.endsWith('uint')||target)?usage.target:0)|
   (volume&&mips>1?usage.storage:0)
  return this.device.createTexture({label,size:[w,h,d],dimension:volume?'3d':'2d',format,mipLevelCount:mips,usage:flags})
 }
 placeholder(dim='2d',type='float'){
  const key=dim+'-'+type
  if(!this.empty.has(key)){
   const format=type==='depth'?'depth32float':type==='uint'?'rgba8uint':'rgba8unorm'
   const tex=this.allocate(1,1,dim==='cube'?6:1,format,dim,1,'Empty '+key)
   this.empty.set(key,this.wrap(tex,{},dim))
  }
  return this.empty.get(key)
 }
 target(t){
  let r=this.targets.get(t)
  if(r)return r
  const w=t.width,h=t.height,dim=t.faces===6?'cube':'2d'
  const colors=t.depthOnly?[]:t.textures.map((map,i)=>{
   const tex=this.allocate(w,h,t.faces||1,gpuFormat(map),dim,map.generateMipmaps?levels(w,h):1,map.name||'Colour '+i,true)
   const obj=this.wrap(tex,map,dim);this.images.set(map,obj)
   if(t.faces)obj.sides=Array.from({length:6},(_,z)=>tex.createView({baseArrayLayer:z,arrayLayerCount:1,dimension:'2d',mipLevelCount:1}))
   obj.first=obj.sides?.[0]??tex.createView({mipLevelCount:1});return obj
  })
  let depth
  if(t.depthBuffer){
   const tex=this.allocate(w,h,1,'depth32float',dim,1,'Scene depth',true)
   depth=this.wrap(tex,t.depthTexture||{})
   if(t.depthTexture)this.images.set(t.depthTexture,depth)
  }
  r={colors,depth,w,h,samples:1,formats:colors.map(x=>x.format),signature:colors.map(x=>x.format).join('.')+(depth?'/depth':'')}
  this.targets.set(t,r)
  const dispose=()=>{
   t.removeEventListener('dispose',dispose)
   for(const c of colors)this.retire(c.texture)
   if(depth)this.retire(depth.texture)
   this.targets.delete(t)
   for(const a of t.textures)this.images.delete(a)
   if(t.depthTexture)this.images.delete(t.depthTexture)
  }
  t.addEventListener('dispose',dispose)
  return r
 }
 record(t){
  if(t.target){this.target(t.target);return this.images.get(t)}
  if(t.externalGPU)return t.externalGPU
  let r=this.images.get(t)
  if(r&&r.version===t.version)return r
  const im=t.image
  if(!im?.width||!im?.height)return this.placeholder()
  const w=im.width,h=im.height,d=im.depth||1,format=gpuFormat(t)
  const dim=t.isData3DTexture?'3d':t.isDataArrayTexture?'2d-array':'2d'
  const mip=t.generateMipmaps?levels(w,h):1
  if(!r||r.texture.width!==w||r.texture.height!==h||r.texture.depthOrArrayLayers!==d||r.format!==format||r.texture.mipLevelCount!==mip){
   if(r)this.retire(r.texture)
   else{
    const dispose=()=>{
     t.removeEventListener('dispose',dispose)
     const old=this.images.get(t)
     if(old)this.retire(old.texture)
     this.images.delete(t)
     const probe=this.probes.get(t)
     if(probe){this.retire(probe.record.texture);this.probes.delete(t)}
    }
    t.addEventListener('dispose',dispose)
   }
   const tex=this.allocate(w,h,d,format,dim,mip,t.name||'Surface image')
   r=this.wrap(tex,t,dim);this.images.set(t,r)
  }
  if(im.data)this.upload(t,r)
  else this.device.queue.copyExternalImageToTexture({source:im,flipY:!!t.flipY},{texture:r.texture,premultipliedAlpha:!!t.premultiplyAlpha},[w,h])
  r.version=t.version
  if(mip>1){
   const enc=this.device.createCommandEncoder()
   this.downsample(enc,r)
   this.device.queue.submit([enc.finish()])
  }
  t.onUpdate?.(t)
  return r
 }
 upload(t,r){
  const {texture}=r,{data,width:w,height:h,depth:d=1}=t.image
  const q=this.device.queue,k=channels(t),line=w*k,bytes=line*data.BYTES_PER_ELEMENT
  const layout={bytesPerRow:bytes,rowsPerImage:h}
  if(r.version>=0&&t.layerUpdates?.size){
   // Pass only the bytes read by the transfer. Consecutive array layers
   // use a single upload and retain the original row and image strides.
   const indices=[...t.layerUpdates].sort((a,b)=>a-b)
   const plane=h*line
   for(let i=0;i<indices.length;){
    const from=indices[i++]
    let end=from+1
    while(i<indices.length&&indices[i]===end){i++;end++}
    q.writeTexture({texture,origin:[0,0,from]},data.subarray(from*plane,end*plane),layout,[w,h,end-from])
   }
  }else if(r.version>=0&&t.updateRanges?.length&&!t.flipY&&d===1){
   const ranges=t.updateRanges.sort((a,b)=>a.start-b.start)
   let first=-1,last=-1
   const send=()=>{if(first<last&&first>=0)q.writeTexture({texture,origin:[0,first]},data.subarray(first*line,last*line),layout,[w,last-first])}
   for(const {start,count} of ranges){
    const from=Math.floor(start/line),to=Math.min(h,Math.ceil((start+count)/line))
    if(from>last){send();first=from}
    last=Math.max(last,to)
   }
   send()
  }else if(t.flipY){
   const buf=new data.constructor(data.length)
   for(let z=0;z<d;z++)for(let y=0;y<h;y++){
    const i=(z*h+y)*line;buf.set(data.subarray(i,i+line),(z*h+h-y-1)*line)
   }
   q.writeTexture({texture},buf,layout,[w,h,d])
  }else q.writeTexture({texture},data,layout,[w,h,d])
  t.clearLayerUpdates?.();t.clearUpdateRanges()
 }
 copy(a,b,p){
  const {data,width,height}=a.image,dst=this.record(b)
  this.device.queue.writeTexture({texture:dst.texture,origin:[p?.x||0,p?.y||0]},data,{bytesPerRow:width*channels(a)*data.BYTES_PER_ELEMENT},[width,height])
 }
 downsample(enc,r){
  const t=r.texture,levels=t.mipLevelCount
  if(levels<=1)return
  const volume=t.dimension==='3d'
  if(!r.chain){
   const key=r.format+'-'+volume
   if(!this.filters.has(key)){
    const module=this.device.createShaderModule({code:volume?volumeFilter:blit})
    this.filters.set(key,volume?
     this.device.createComputePipeline({layout:'auto',compute:{module,entryPoint:'down'}}):
     this.device.createRenderPipeline({layout:'auto',vertex:{module,entryPoint:'corner'},fragment:{module,entryPoint:'down2d',targets:[{format:t.format}]}}))
   }
   const pipeline=this.filters.get(key),list=[]
   for(let z=0;z<(volume?1:t.depthOrArrayLayers);z++){
    const level=m=>t.createView({dimension:volume?'3d':'2d',baseMipLevel:m,mipLevelCount:1,baseArrayLayer:z,arrayLayerCount:1})
    let prior=level(0)
    for(let i=1;i<levels;i++){
     const target=level(i)
     const entries=[{binding:0,resource:prior},{binding:1,resource:this.filterSampler}]
     if(volume)entries.push({binding:2,resource:target})
     const group=this.device.createBindGroup({layout:pipeline.getBindGroupLayout(0),entries})
     list.push({target,group,pipeline,i});prior=target
    }
   }
   r.chain=list
  }
  for(const {pipeline,group,target,i} of r.chain){
   const pass=volume?enc.beginComputePass():enc.beginRenderPass({colorAttachments:[{view:target,loadOp:'clear',storeOp:'store'}]})
   pass.setPipeline(pipeline);pass.setBindGroup(0,group)
   if(volume)pass.dispatchWorkgroups(...[t.width,t.height,t.depthOrArrayLayers].map(n=>Math.ceil(Math.max(1,n>>i)/4)))
   else pass.draw(3)
   pass.end()
  }
 }
 environment(t){
  if(!t)return this.placeholder('2d-array')
  const old=this.probes.get(t)
  if(old&&old.version===t.version)return old.record
  const src=this.record(t),device=this.device
  if(!this.bake){
   const module=device.createShaderModule({code:environment,label:'Evani environment lighting'})
   this.bake=device.createComputePipeline({layout:'auto',compute:{module,entryPoint:'bake'}})
  }
  const w=Math.min(t.image.width,512),h=w/2
  const out=device.createTexture({label:'GGX illumination',size:[w,h,9],format:'rgba16float',usage:usage.storage|usage.sample})
  const group=device.createBindGroup({layout:this.bake.getBindGroupLayout(0),entries:[
   {binding:0,resource:src.view},{binding:1,resource:src.sampler},{binding:2,resource:out.createView({dimension:'2d-array'})}]})
  const enc=device.createCommandEncoder(),pass=enc.beginComputePass()
  pass.setPipeline(this.bake);pass.setBindGroup(0,group)
  pass.dispatchWorkgroups(Math.ceil(w/8),Math.ceil(h/8),9);pass.end()
  device.queue.submit([enc.finish()])
  const record=this.wrap(out,{wrapS:RepeatWrapping},'2d-array')
  if(old)this.retire(old.record.texture)
  this.probes.set(t,{record,version:t.version})
  return record
 }
}
