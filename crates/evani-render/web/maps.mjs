import {FloatType,HalfFloatType,RedFormat,RedIntegerFormat,RGFormat,RGIntegerFormat,UnsignedIntType,
 NearestFilter,LinearMipmapLinearFilter,RepeatWrapping} from './surfaces.mjs'
import {downsample,storageVolume} from './mip-filter.mjs'
import {makeTarget,targetLevel,colorAttachments,finishTarget,copyTarget} from './targets.mjs'

const linear='linear',nearest='nearest'
const levels=(w,h,d=1)=>1+Math.floor(Math.log2(Math.max(w,h,d)))
const mirrorRepeat=1002,nearestMip=1004,nearestMipLinear=1005
const address=['clamp-to-edge','repeat','mirror-repeat']
const wrapKey=v=>v===RepeatWrapping?1:v===mirrorRepeat?2:0
function channels(t){return t.format===RedFormat||t.format===RedIntegerFormat?1:t.format===RGFormat||t.format===RGIntegerFormat?2:4}
const float32=['','r32float','rg32float','','rgba32float'],float16=['','r16float','rg16float','','rgba16float']
const uint32=['','r32uint','rg32uint','','rgba32uint'],unorm8=['','r8unorm','rg8unorm','','rgba8unorm']
export function gpuFormat(t){
 if(t.isDepthTexture)return 'depth32float'
 const k=channels(t)
 if(t.type===FloatType)return float32[k]
 if(t.type===HalfFloatType)return float16[k]
 if(t.type===UnsignedIntType)return uint32[k]
 if(t.format===RedIntegerFormat)return 'r8uint'
 if(t.format===RGIntegerFormat)return 'rg8uint'
 return t.colorSpace==='srgb'&&k===4?'rgba8unorm-srgb':unorm8[k]
}

function flipped(data,line,h,d=1){
 if(h===1)return data
 const out=new data.constructor(line*h*d)
 for(let z=0;z<d;z++)for(let y=0;y<h;y++){
  const i=(z*h+y)*line;out.set(data.subarray(i,i+line),(z*h+h-y-1)*line)
 }
 return out
}

// Importance-sampled GGX prefilter. The last layer is cosine-weighted diffuse
// irradiance. Keep the highest band sharp for polished trim and glazing.
const environment=`
const PI=3.14159265359;
@group(0) @binding(0) var sky:texture_2d<f32>;
@group(0) @binding(1) var linear:sampler;
@group(0) @binding(2) var radiance:texture_storage_2d_array<rgba16float,write>;
fn ll(n:vec3f)->vec2f{return vec2f(atan2(n.z,n.x)*.159154943+.5,asin(clamp(n.y,-1.,1.))*.318309886+.5);}
var<workgroup> directions:array<vec4f,256>;
@compute @workgroup_size(8,8,1) fn bake(@builtin(global_invocation_id) p:vec3u,
 @builtin(workgroup_id) tile:vec3u,@builtin(local_invocation_index) lane:u32){
 let band=tile.z;
 let alpha=pow(f32(band)/7.,4.);
 let samples=select(64u,256u,band>4u);
 // For reflected GGX directions dot(l,n)=2*cosine^2-1. Beyond this
 // cutoff every subsequent direction has zero weight. Keep the original
 // Hammersley positions and every sample in the diffuse band.
 let taps=select(u32(ceil(f32(samples)/(1.+alpha)-.5)),samples,band==8u);
 if(band!=0u){
  // The 64 pixels share a roughness band. Even lanes outside the image
  // help build its table before the bounds check on the last tile.
  for(var i=lane;i<taps;i+=64u){
   let x=(f32(i)+.5)/f32(samples);
   let phi=6.28318530718*(f32(reverseBits(i))*2.3283064365386963e-10);
   let cosine=select(sqrt((1.-x)/(1.+(alpha-1.)*x)),sqrt(1.-x),band==8u);
   directions[i]=vec4f(cosine,sqrt(max(0.,1.-cosine*cosine)),cos(phi),sin(phi));
  }
  workgroupBarrier();
 }
 let dims=textureDimensions(radiance);
 if(any(p.xy>=dims)){return;}
 let uv=(vec2f(p.xy)+.5)/vec2f(dims);
 if(band==0u){textureStore(radiance,p.xy,p.z,textureSampleLevel(sky,linear,uv,0));return;}
 let a=(uv.x-.5)*2.*PI;
 let h=(uv.y-.5)*PI;
 let n=vec3f(cos(a)*cos(h),sin(h),sin(a)*cos(h));
 let t=vec3f(-sin(a),0,cos(a));
 let b=cross(n,t);
 var light=vec3f(0);var weight=0.;
 for(var i=0u;i<taps;i++){
   let d=directions[i];
   let axis=d.x*n+d.y*(t*d.z+b*d.w);
   let l=select(reflect(-n,axis),axis,band==8u);
   let k=select(max(0.,dot(l,n)),1.,band==8u);
   light+=textureSampleLevel(sky,linear,ll(l),0).rgb*k;
   weight+=k;
 }
 textureStore(radiance,p.xy,p.z,vec4f(light/max(.001,weight),1.));
}`

const usage={sample:4,upload:2,copy:1,target:16,storage:8}
export class Maps{
 images=new WeakMap();targets=new WeakMap();samplers=new Map();filters=new Map()
 probes=new WeakMap();empty=new Map();next=0;listeners=new Set()
 // Recurring RGBA fields can reduce all levels in one compute pass. Set
 // false before allocation to compare against the per-level render path.
 computeMips=true
 constructor(device,retire){
  this.device=device;this.retire=retire
  this.filterSampler=this.sampler({},'rgba8unorm')
  this.comparison=device.createSampler({compare:'less-equal',minFilter:linear,magFilter:linear})
 }
 // A reusable image may outlive a surface (or a lost GPU device). Detach
 // callbacks on teardown without keeping abandoned images alive ourselves.
 observe(owner,release){
  const dispose=()=>{
   if(!this.listeners.delete(ref))return
   owner.removeEventListener('dispose',dispose)
   release()
  }
  const ref=new WeakRef(dispose)
  this.listeners.add(ref)
  owner.addEventListener('dispose',dispose)
 }
 dispose(){
  for(const ref of this.listeners)ref.deref()?.()
  this.listeners.clear()
  for(const r of this.empty.values())this.retire(r.texture)
  this.empty.clear();this.filters.clear();this.samplers.clear()
  this.probeModule=this.depthPipeline=null
 }
 sampler(t,format){
  const point=format.endsWith('int')||format==='depth32float'||(format.endsWith('32float')&&!this.device.features.has('float32-filterable'))
  const mag=!point&&t.magFilter!==NearestFilter
  const min=!point&&t.minFilter!==NearestFilter&&t.minFilter!==nearestMip&&t.minFilter!==nearestMipLinear
  const mip=!point&&(t.minFilter===LinearMipmapLinearFilter||t.minFilter===nearestMipLinear)
  const maxAnisotropy=mag&&min&&mip?Math.min(16,Math.max(1,Math.floor(t.anisotropy||1))):1
  // Two bits per address mode keep mirrored repeat distinct on all axes.
  const u=wrapKey(t.wrapS),v=wrapKey(t.wrapT),w=wrapKey(t.wrapR)
  const key=u|(v<<2)|(w<<4)|(mag<<6)|(min<<7)|(mip<<8)|(maxAnisotropy<<9)
  let sampler=this.samplers.get(key)
  if(!sampler){
   sampler=this.device.createSampler({addressModeU:address[u],addressModeV:address[v],addressModeW:address[w],
    magFilter:mag?linear:nearest,minFilter:min?linear:nearest,mipmapFilter:mip?linear:nearest,maxAnisotropy})
   this.samplers.set(key,sampler)
  }
  return sampler
 }
 refreshSampler(t,r){
  const sampler=this.sampler(t,r.format)
  // Programs cache bind groups by record identity. A new sampler invalidates
  // that identity while keeping the texture, view and mip chain resident.
  if(sampler!==r.sampler){
   r={...r,id:++this.next,sampler}
   this.images.set(t,r)
  }
  return r
 }
 wrap(texture,descriptor={},dimension='2d'){
  const format=texture.format,id=++this.next
  return {texture,format,id,dimension,view:texture.createView({dimension}),sampler:this.sampler(descriptor,format),version:-1}
 }
 allocate(w,h,d,format,dim,mips,label,target=false,external=false){
  const volume=dim==='3d'
  const compute=mips>1&&(volume?storageVolume(format):
   this.computeMips&&target&&dim==='2d'&&(format==='rgba16float'||format==='rgba8unorm'))
  // Renderable fields still need their attachment usage when the smaller
  // levels are generated by compute. DOM transfers also require that usage.
  const attach=target||external||mips>1&&!compute
  const flags=usage.sample|usage.upload|usage.copy|(attach?usage.target:0)|(compute?usage.storage:0)
  return this.device.createTexture({label,size:[w,h,d],dimension:volume?'3d':'2d',format,mipLevelCount:mips,usage:flags})
 }
 placeholder(dim='2d',type='float'){
  const key=dim+'-'+type
  if(!this.empty.has(key)){
   const format=type==='depth'?'depth32float':type==='uint'?'rgba8uint':type==='sint'?'rgba8sint':'rgba8unorm'
   const tex=this.allocate(1,1,dim==='cube'?6:1,format,dim,1,'Empty '+key)
   const options=type==='unfilterable-float'?{minFilter:NearestFilter,magFilter:NearestFilter}:{}
   this.empty.set(key,this.wrap(tex,options,dim))
  }
  return this.empty.get(key)
 }
 target(t,lod=0){
  const rt=this.targets.get(t)??makeTarget(this,t,t.depthOnly?[]:t.textures.map(gpuFormat))
  return lod?targetLevel(this,rt,lod):rt
 }
 attachments(rt,face,loadOp,clearValue){return colorAttachments(rt,face,loadOp,clearValue)}
 finish(enc,rt,face=0){finishTarget(this,enc,rt,face)}
 copyTarget(enc,a,b,w,h){copyTarget(this,enc,a,b,w,h)}
 record(t){
  if(t.externalGPU&&(!t.target||t.isPMREMTexture))return t.externalGPU
  const r=this.images.get(t)
  if(r&&r.version===t.version)return r
  return this.updateImage(t,r)
 }
 updateImage(t,r){
  if(r?.target){
   r=this.refreshSampler(t,r);r.version=t.version
   return r
  }
  const target=t.target??t.renderTarget
  if(target){
   this.target(target)
   r=this.images.get(t)
   if(r)return r
  }
  // An imported cube or volume descriptor may expose no parent reference
  // until the first draw. Never treat its empty backing image as a DOM source.
  if(t.isRenderTargetTexture||t.isDepthTexture){
   const dim=t.isCubeTexture?'cube':t.isData3DTexture?'3d':t.isDataArrayTexture?'2d-array':'2d'
   return this.placeholder(dim,t.isDepthTexture?'depth':'float')
  }
  const im=t.image
  if(!im?.width||!im?.height)return this.placeholder()
  const w=im.width,h=im.height,d=im.depth||1,format=gpuFormat(t)
  const dim=t.isData3DTexture?'3d':t.isDataArrayTexture?'2d-array':'2d'
  const mip=t.generateMipmaps?levels(w,h,dim==='3d'?d:1):1
  if(!r||r.texture.width!==w||r.texture.height!==h||r.texture.depthOrArrayLayers!==d||r.dimension!==dim||r.format!==format||r.texture.mipLevelCount!==mip){
   if(r)this.retire(r.texture)
   else this.observe(t,()=>{
    const old=this.images.get(t)
    if(old)this.retire(old.texture)
    this.images.delete(t)
    this.releaseProbe(t)
   })
   // copyExternalImageToTexture needs RENDER_ATTACHMENT. Typed data without
   // generated mips only needs the binding and transfer usages.
   const tex=this.allocate(w,h,d,format,dim,mip,t.name||'Surface image',false,!t.isDataTexture)
   r=this.wrap(tex,t,dim);this.images.set(t,r)
  }else r=this.refreshSampler(t,r)
  let layers,dirty
  if(im.data){
   if(t.partialMipmaps&&d===1&&t.updateRanges?.length&&r.chain?.canPatch(0))
    dirty={left:0,right:w,top:h,bottom:0}
   layers=this.upload(t,r,dirty)
  }
  else if(!t.isDataTexture)this.device.queue.copyExternalImageToTexture({source:im,flipY:!!t.flipY},{texture:r.texture,premultipliedAlpha:!!t.premultiplyAlpha},[w,h])
  r.version=t.version
  if(mip>1&&(im.data||!t.isDataTexture))this.updateMips(r,layers,dirty&&dirty.top<dirty.bottom?dirty:undefined)
  t.onUpdate?.(t)
  return r
 }
 updateMips(r,layers,dirty){
  const enc=this.device.createCommandEncoder()
  this.downsample(enc,r,layers,dirty)
  this.device.queue.submit([enc.finish()])
 }
 upload(t,r,dirty){
  const {texture}=r,{data,width:w,height:h,depth:d=1}=t.image
  const q=this.device.queue,k=channels(t),line=w*k,bytes=line*data.BYTES_PER_ELEMENT
  const layout={bytesPerRow:bytes,rowsPerImage:h}
  let indices
  if(r.version>=0&&t.layerUpdates?.size){
   // Pass only the bytes read by the transfer. Consecutive array layers
   // use a single upload and retain the original row and image strides.
   indices=[...t.layerUpdates].sort((a,b)=>a-b)
   const plane=h*line
   for(let i=0;i<indices.length;){
    const from=indices[i++]
    let end=from+1
    while(i<indices.length&&indices[i]===end){i++;end++}
    if(!Number.isInteger(from)||from<0||end>d)throw RangeError('Invalid texture layer')
    const slice=data.subarray(from*plane,end*plane)
    q.writeTexture({texture,origin:[0,0,from]},t.flipY?flipped(slice,line,h,end-from):slice,layout,[w,h,end-from])
   }
  }else if(r.version>=0&&t.updateRanges?.length&&d===1){
   const ranges=t.updateRanges.sort((a,b)=>a.start-b.start)
   let first=-1,last=-1
   const send=()=>{
    if(first>=last||first<0)return
    const rows=data.subarray(first*line,last*line)
    q.writeTexture({texture,origin:[0,t.flipY?h-last:first]},t.flipY?flipped(rows,line,last-first):rows,layout,[w,last-first])
    // Keep one draw per level even for scattered edits. The transfer
    // still skips untouched rows. Wide gaps will trigger a full pass.
    if(dirty){
     dirty.top=Math.min(dirty.top,t.flipY?h-last:first)
     dirty.bottom=Math.max(dirty.bottom,t.flipY?h-first:last)
    }
   }
   for(const {start,count} of ranges){
    const from=Math.floor(start/line),to=Math.min(h,Math.ceil((start+count)/line))
    if(from>last){send();first=from}
    last=Math.max(last,to)
   }
   send()
  }else q.writeTexture({texture},t.flipY?flipped(data,line,h,d):data,layout,[w,h,d])
  t.clearLayerUpdates?.();t.clearUpdateRanges()
  return indices
 }
 copy(a,b,p){
  const {data,width,height}=a.image,dst=this.record(b),x=p?.x||0,y=p?.y||0,z=p?.z??0
  if(!Number.isInteger(z)||z<0||z>=dst.texture.depthOrArrayLayers)throw RangeError('Invalid texture layer')
  this.device.queue.writeTexture({texture:dst.texture,origin:[x,y,z]},data,{bytesPerRow:width*channels(a)*data.BYTES_PER_ELEMENT},[width,height])
  if(dst.texture.mipLevelCount>1){
   // Render targets and external images can change outside our uploads.
   const dirty=b.partialMipmaps&&!b.target&&!b.externalGPU&&dst.chain?.canPatch(z)?
    {left:x,right:x+width,top:y,bottom:y+height}:undefined
   this.updateMips(dst,dst.dimension==='3d'?undefined:[z],dirty)
  }
  this.releaseProbe(b)
 }
 // Apply a group of ordered CPU patches to one layer before generating
 // its mips once. No intermediate pixels are visible to a draw.
 copyPatches(patches,target,z=0){
  if(!patches.length)return
  if(!target.isDataTexture||target.isData3DTexture||target.target||target.externalGPU)
   throw TypeError('Expected an owned 2D data texture or array')
  const {width:w,height:h,depth=1}=target.image
  if(!Number.isInteger(z)||z<0||z>=depth)throw RangeError('Invalid texture layer')
  const k=channels(target)
  const bytes=target.type===HalfFloatType?2:target.type===FloatType||target.type===UnsignedIntType?4:1
  let left=w,top=h,right=0,bottom=0
  // Validate the entire batch before writing any of it.
  for(const {source,x=0,y=0} of patches){
   const {data,width,height}=source.image
   if(!source.isDataTexture||source.isData3DTexture||source.isDataArrayTexture||
      source.type!==target.type||source.format!==target.format||!ArrayBuffer.isView(data)||data.BYTES_PER_ELEMENT!==bytes)
    throw TypeError('Expected compatible 2D texture data')
   if(!Number.isInteger(x)||!Number.isInteger(y)||!Number.isInteger(width)||!Number.isInteger(height)||
      x<0||y<0||width<1||height<1||x+width>w||y+height>h||data.length<width*height*k)
    throw RangeError('Invalid texture patch')
   left=Math.min(left,x);top=Math.min(top,y)
   right=Math.max(right,x+width);bottom=Math.max(bottom,y+height)
  }
  const dst=this.record(target)
  for(const {source,x=0,y=0} of patches){
   const {data,width,height}=source.image
   this.device.queue.writeTexture({texture:dst.texture,origin:[x,y,z]},data,
    {bytesPerRow:width*k*data.BYTES_PER_ELEMENT},[width,height])
  }
  if(dst.texture.mipLevelCount>1){
   const dirty=target.partialMipmaps&&dst.chain?.canPatch(z)?{left,right,top,bottom}:undefined
   this.updateMips(dst,[z],dirty)
  }
  this.releaseProbe(target)
 }
 downsample(enc,r,layers,dirty){downsample(this,enc,r,layers,dirty)}
 releaseProbe(t){
  const probe=this.probes.get(t)
  if(probe){this.retire(probe.record.texture);this.probes.delete(t)}
 }
 environment(t){
  if(t?.isPMREMTexture&&t.isCubeTexture)return this.record(t)
  if(!t?.image?.width||!t.image.height)return this.placeholder('2d-array')
  const old=this.probes.get(t)
  if(old&&old.version===t.version)return old.record
  const src=this.record(t),device=this.device
  const point=src.format.endsWith('32float')&&!device.features.has('float32-filterable')
  const key=point?'probe-point':'probe'
  let bake=this.filters.get(key)
  if(!bake){
   const module=this.probeModule??=device.createShaderModule({code:environment,label:'Evani environment lighting'})
   // The automatic layout assumes filterable inputs. On a core-only
   // adapter, pair a float32 panorama with its non-filtering sampler.
   const layout=!point?'auto':device.createPipelineLayout({bindGroupLayouts:[device.createBindGroupLayout({entries:[
    {binding:0,visibility:4,texture:{sampleType:'unfilterable-float'}},
    {binding:1,visibility:4,sampler:{type:'non-filtering'}},
    {binding:2,visibility:4,storageTexture:{format:'rgba16float',viewDimension:'2d-array'}}
   ]})]})
   const pipeline=device.createComputePipeline({layout,compute:{module,entryPoint:'bake'}})
   bake={pipeline,layout:pipeline.getBindGroupLayout(0)}
   this.filters.set(key,bake)
  }
  const w=Math.min(t.image.width,512),h=Math.max(1,w>>1)
  const out=device.createTexture({label:'GGX illumination',size:[w,h,9],format:'rgba16float',usage:usage.storage|usage.sample})
  const group=device.createBindGroup({layout:bake.layout,entries:[
   {binding:0,resource:src.view},{binding:1,resource:src.sampler},{binding:2,resource:out.createView({dimension:'2d-array'})}]})
  const enc=device.createCommandEncoder(),pass=enc.beginComputePass()
  pass.setPipeline(bake.pipeline);pass.setBindGroup(0,group)
  pass.dispatchWorkgroups(Math.ceil(w/8),Math.ceil(h/8),9);pass.end()
  device.queue.submit([enc.finish()])
  const record=this.wrap(out,{wrapS:RepeatWrapping},'2d-array')
  if(old)this.retire(old.record.texture)
  this.probes.set(t,{record,version:t.version})
  return record
 }
}
