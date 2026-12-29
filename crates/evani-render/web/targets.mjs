// Device-local render attachments. The image exposed to a material is always
// single-sampled. Several sequential passes may share their much larger
// coverage/depth samples while retaining independent resolved images.
const render=16,sample=4
const fullChain=(w,h,d)=>1+Math.floor(Math.log2(Math.max(w,h,d)))
const dimAt=(n,mip)=>Math.max(1,n>>mip)
const dimensions=t=>t.faces===6||t.texture?.isCubeTexture?'cube':
 t.texture?.isData3DTexture?'3d':t.texture?.isDataArrayTexture?'2d-array':'2d'

function acquireSamples(maps,t,formats,samples){
 if(samples===1)return null
 if(t.shareSamples){
  if(t===t.shareSamples||t.shareSamples.shareSamples)throw Error('Use the original multisample target when sharing attachments')
  const src=maps.target(t.shareSamples)
  if(src.w!==t.width||src.h!==t.height||src.samples!==samples||!!src.depth!==!!t.depthBuffer||
     src.formats.length!==formats.length||!formats.every((x,i)=>x===src.formats[i]))
   throw Error('Shared multisample attachments require matching extent, sample count, depth and colour formats')
  src.coverage.refs++
  return src.coverage
 }
 const make=(format,usage)=>{
  const texture=maps.device.createTexture({label:'Evani coverage '+format,size:[t.width,t.height],
   format,sampleCount:samples,usage})
  return {texture,format,view:texture.createView()}
 }
 return {refs:1,colors:formats.map(f=>make(f,render)),depth:t.depthBuffer?make('depth32float',render|sample):null}
}

function faceView(color,lod=0,layer=0){
 const desc={dimension:'2d',baseMipLevel:lod,mipLevelCount:1,baseArrayLayer:layer,arrayLayerCount:1}
 if(color.dimension==='3d')desc.dimension='3d'
 return color.texture.createView(desc)
}
function attachmentViews(color,lod){
 const first=color.dimension==='2d'&&color.texture.mipLevelCount===1?color.view:faceView(color,lod)
 const slices=color.dimension==='cube'||color.dimension==='2d-array'
 return {first,sides:slices?[first]:null}
}
function singleDepth(maps,w,h,d){
 const tex=maps.allocate(w,h,1,'depth32float','2d',1,'Scene depth',true)
 return maps.wrap(tex,d||{})
}

export function makeTarget(maps,t,formats){
 const w=t.width,h=t.height,dim=dimensions(t)
 const slices=dim==='cube'?6:dim==='2d'?1:t.depth||t.texture.image.depth
 // WebGPU supports one or four samples. Promote a request for two instead
 // of dropping coverage on browsers migrating from a two-sample renderer.
 const samples=t.samples>1?4:1
 if(samples>1&&dim!=='2d')throw Error('Multisampling requires a 2D render target')
 const coverage=acquireSamples(maps,t,formats,samples)
 const images=[],full=fullChain(w,h,dim==='3d'?slices:1)
 const colors=formats.map((format,i)=>{
  const map=t.textures[i]
  // Volume bakers may turn generation on just before the final slice.
  // Reserve the levels up front so the first slices remain resident.
  const mipFilter=map.minFilter===1004||map.minFilter===1005||map.minFilter===1007||map.minFilter===1008
  const mips=map.generateMipmaps||dim==='3d'&&mipFilter?full:Math.min(full,map.mipmaps?.length||1)
  const texture=maps.allocate(w,h,slices,format,dim,mips,map.name||'Colour '+i,true)
  const obj=maps.wrap(texture,map,dim)
  obj.target=t;obj.version=map.version
  Object.assign(obj,attachmentViews(obj,0))
  maps.images.set(map,obj);images.push(map)
  return obj
 })
 const depth=t.depthBuffer?coverage?.depth??singleDepth(maps,w,h,t.depthTexture):null
 const depthResolve=depth&&coverage&&t.depthTexture?singleDepth(maps,w,h,t.depthTexture):null
 if(depth&&t.depthTexture){
  const image=depthResolve??depth
  image.target=t;image.version=t.depthTexture.version
  maps.images.set(t.depthTexture,image);images.push(t.depthTexture)
 }
 const signature=!colors.length&&depth&&samples===1?'shadow':
  formats.join('.')+(depth?'/depth':'')+(samples>1?'/'+samples:'')
 const out={colors,depth,depthResolve,coverage,w,h,slices,samples,formats,signature,dim,t,lod:0,levels:[]}
 maps.targets.set(t,out)
 maps.observe(t,()=>{
  maps.targets.delete(t)
  for(const c of colors)maps.retire(c.texture)
  for(const image of images){maps.images.delete(image);maps.releaseProbe(image)}
  if(depthResolve)maps.retire(depthResolve.texture)
  if(coverage){
   if(--coverage.refs===0){
    for(const c of coverage.colors)maps.retire(c.texture)
    if(coverage.depth)maps.retire(coverage.depth.texture)
   }
  }else if(depth)maps.retire(depth.texture)
  for(const level of out.levels)if(level?.depth)maps.retire(level.depth.texture)
 })
 return out
}

export function targetLevel(maps,rt,lod){
 if(!lod)return rt
 if(rt.levels[lod])return rt.levels[lod]
 if(!Number.isInteger(lod)||lod<0||rt.samples>1||!rt.colors.length||
    rt.colors.some(c=>lod>=c.texture.mipLevelCount))throw RangeError('Invalid render target mip '+lod)
 const w=dimAt(rt.w,lod),h=dimAt(rt.h,lod)
 const colors=rt.colors.map(c=>({...c,...attachmentViews(c,lod)}))
 return rt.levels[lod]={...rt,w,h,lod,colors,
  slices:rt.dim==='3d'?dimAt(rt.slices,lod):rt.slices,
  depth:rt.depth?singleDepth(maps,w,h):null}
}

export function colorAttachments(rt,face,loadOp,clearValue){
 if(rt.dim==='2d')face=0
 if(!Number.isInteger(face)||face<0||face>=rt.slices)throw RangeError('Invalid render target layer '+face)
 const t=rt.t,resolve=rt.coverage&&t.resolveColorBuffer!==false
 const storeOp=resolve&&t.storeMultisampledColorBuffer===false?'discard':'store'
 return rt.colors.map((c,i)=>{
  const target=c.sides?(c.sides[face]??=faceView(c,rt.lod,face)):c.first
  const a={view:rt.coverage?.colors[i].view??target,loadOp,storeOp,clearValue}
  if(resolve)a.resolveTarget=target
  if(rt.dim==='3d')a.depthSlice=face
  return a
 })
}

// Single-sample consumers include SSAO, refraction and soft particles.
// Resolve the first sample position, matching a nearest depth blit,
// in one GPU pass. Never average surface and sky depth at a silhouette.
const resolveDepth=`
@group(0) @binding(0) var source:texture_depth_multisampled_2d;
@vertex fn corner(@builtin(vertex_index) n:u32)->@builtin(position) vec4f{
 let xy=vec2f(f32((n<<1u)&2u),f32(n&2u))*2.-1.;
 return vec4f(xy,0.,1.);
}
@fragment fn resolve(@builtin(position) p:vec4f)->@builtin(frag_depth) f32{
 return textureLoad(source,vec2i(p.xy),0);
}`

function resolve(maps,enc,rt){
 const d=maps.device
 if(!maps.depthPipeline){
  const module=d.createShaderModule({label:'Evani depth resolve',code:resolveDepth})
  maps.depthPipeline=d.createRenderPipeline({label:'Evani depth resolve',layout:'auto',
   vertex:{module,entryPoint:'corner'},fragment:{module,entryPoint:'resolve',targets:[]},
   depthStencil:{format:'depth32float',depthWriteEnabled:true,depthCompare:'always'}})
 }
 const p=maps.depthPipeline
 rt.depthGroup??=d.createBindGroup({layout:p.getBindGroupLayout(0),entries:[{binding:0,resource:rt.depth.view}]})
 const pass=enc.beginRenderPass({label:'Evani depth resolve',colorAttachments:[],
  depthStencilAttachment:{view:rt.depthResolve.view,depthLoadOp:'clear',depthClearValue:1,depthStoreOp:'store'}})
 // The caller may reserve a full-size canvas but use only part of it.
 // Opt in only when depth outside the active rectangle should clear to 1.
 const vp=rt.t.resolveViewport&&rt.t.viewport
 if(vp&&(vp.x||vp.y||vp.z!==rt.w||vp.w!==rt.h)){
  const x=Math.min(rt.w,Math.max(0,Math.floor(vp.x))),y=Math.min(rt.h,Math.max(0,Math.floor(vp.y)))
  const w=Math.min(rt.w,Math.ceil(vp.x+vp.z))-x,h=Math.min(rt.h,Math.ceil(vp.y+vp.w))-y
  pass.setScissorRect(x,y,Math.max(0,w),Math.max(0,h))
 }
 pass.setPipeline(p);pass.setBindGroup(0,rt.depthGroup);pass.draw(3);pass.end()
}

export function finishTarget(maps,enc,rt,face){
 if(rt.depthResolve&&rt.t.resolveDepthBuffer!==false)resolve(maps,enc,rt)
 if(rt.lod||rt.slices>1&&face!==rt.slices-1||rt.coverage&&rt.t.resolveColorBuffer===false)return
 for(let i=0;i<rt.colors.length;i++){
  const t=rt.t.textures[i]
  if(t.generateMipmaps&&t.mipmapsAutoUpdate!==false)maps.downsample(enc,rt.colors[i])
 }
}

export function copyTarget(maps,enc,a,b,w=a.width,h=a.height){
 const src=maps.target(a),dst=maps.target(b)
 if(a===b||src.samples!==1||dst.samples!==1||src.dim!=='2d'||dst.dim!=='2d'||
    src.signature!==dst.signature||src.w!==dst.w||src.h!==dst.h)
  throw Error('Target copy requires distinct matching single-sample 2D attachments')
 if(!Number.isInteger(w)||!Number.isInteger(h)||w<=0||h<=0||w>src.w||h>src.h)
  throw RangeError('Target copy exceeds the attachment')
 for(let i=0;i<src.colors.length;i++){
  enc.copyTextureToTexture({texture:src.colors[i].texture},{texture:dst.colors[i].texture},[w,h])
 }
 // WebGPU requires the full subresource for depth, even when dynamic
 // resolution uses only a portion of the colour image.
 if(src.depth)enc.copyTextureToTexture({texture:src.depth.texture},{texture:dst.depth.texture},[src.w,src.h])
 finishTarget(maps,enc,dst,0)
}
