import {Color,Matrix4,SRGBColorSpace} from './math.mjs'
import {Frustum,Plane} from './spatial.mjs'
import {MeshDepthMaterial,PCFShadowMap,DoubleSide,BackSide,FrontSide,CustomBlending} from './surfaces.mjs'
import {setBlendConstant} from './blend-constant.mjs'
import {scenePipeline,viewQueues} from './scene.mjs'
import {Maps} from './maps.mjs'
import {Streams,drawRange,nativePoints} from './streams.mjs'
import {Lights,lightBytes,prepareShadow,beginShadowPass,writeLights,writeDraw} from './view.mjs'
import {Programs,UniformArena,solidPrepass} from './programs.mjs'
import {prime} from './library.mjs'
import {Replay,checkInstanceRange} from './replay.mjs'
import {PagePass} from './pages.mjs'
import {InstancePass} from './instance-pass.mjs'
import {prepareDraw,batchWarmup,sceneLights,viewTarget} from './warm-scene.mjs'
import {LightTiles} from './tile-lights.mjs'
import {autoBatch,batchMinimum,batchEnd,estimatePacked,packObjects,drawShapes,captureBatchStock} from './auto-batch.mjs'

const activeFrame=Symbol()

// Reuse the same completion handlers until device loss. Old completions
// can retire only their own counter, never a replacement device's frames.
function frameCounter(device,report){
 const done=()=>counter.pending--
 const failed=error=>{done();report(error)}
 const counter={pending:0,submitted(){
  counter.pending++
  try{device.queue.onSubmittedWorkDone().then(done,failed)}
  catch(error){failed(error)}
 }}
 return counter
}

// A session owns one hardware adapter and one device for every drawing
// surface on this JS agent, including thumbnails, effects and the main view.
export class Session{
 surfaces=new Set();generation=0
 #limit;#counter;#batch
 constructor(compiler,options={}){
  this.compiler=compiler;this.options=options
  const {maxFramesInFlight=0}=options
  if(!Number.isSafeInteger(maxFramesInFlight)||maxFramesInFlight<0)throw RangeError('maxFramesInFlight must be a nonnegative integer')
  this.#limit=maxFramesInFlight
 }
 #report(error){
  if(this.options.error)this.options.error(error)
  else console.error('Evani WebGPU',error?.message??error)
 }
 get framesInFlight(){return this.#counter?.pending??0}
 // Call once from the host's synchronous draw stage, after simulation.
 // Busy frames do no work and retain no callbacks. A single fence covers
 // every view, explicit flush and direct queue submit in an admitted draw.
 tryFrame(draw,nowMs){
  const device=this.device
  if(!device||this[activeFrame]||this.#limit&&this.framesInFlight>=this.#limit)return false
  const batch=this[activeFrame]=this.#batch??=new Set()
  try{
   const result=draw(nowMs)
   if(typeof result?.then==='function'){
    Promise.resolve(result).catch(error=>this.#report(error))
    throw TypeError('tryFrame requires a synchronous draw callback')
   }
   for(const surface of batch)surface.flush()
   return true
  }catch(error){
   for(const surface of batch)if(surface.encoder)surface.abort()
   throw error
  }finally{
   batch.clear();this[activeFrame]=null
   // A failed callback may already have submitted part of its work.
   if(this.#limit&&this.device===device){
    this.#counter??=frameCounter(device,error=>{if(this.device===device)this.#report(error)})
    this.#counter.submitted()
   }
  }
 }
 async start(){
  if(!navigator.gpu)throw Error('This game requires hardware WebGPU in a secure browser context.')
  const previous=this.generation
  const adapter=await navigator.gpu.requestAdapter({powerPreference:'high-performance'})
  if(previous!==this.generation)return this
  if(!adapter||adapter.info?.isFallbackAdapter)throw Error('No hardware WebGPU adapter available')
  const limits={}
  for(const [name,n] of Object.entries({maxVertexBuffers:16,maxVertexAttributes:32,maxInterStageShaderVariables:32,maxTextureDimension2D:16384,
   maxColorAttachmentBytesPerSample:64,maxSampledTexturesPerShaderStage:24,maxSamplersPerShaderStage:24})){
   if(adapter.limits[name])limits[name]=Math.min(adapter.limits[name],n)
  }
  const features=['float32-filterable','float32-blendable','depth-clip-control','shader-f16']
  if(this.options.timestamps)features.push('timestamp-query')
  const device=await adapter.requestDevice({label:'Evani scene',requiredFeatures:features.filter(n=>adapter.features.has(n)),requiredLimits:limits})
  if(previous!==this.generation){device.destroy();return this}
  this.#counter=null
  this.device=device;this.adapter=adapter;this.format=navigator.gpu.getPreferredCanvasFormat()
  const generation=++this.generation
  device.addEventListener('uncapturederror',event=>{
   if(generation!==this.generation)return
   event.preventDefault()
   this.#report(event.error)
  })
  device.lost.then(async info=>{
   if(generation!==this.generation)return
   this.generation++
   this.device=this.#counter=this.preparing=this.prepared=null
   for(const s of this.surfaces)s.interrupt()
   if(!this.surfaces.size)return
   try{
    await this.start()
    for(const s of this.surfaces)if(s.lost)s.restore()
   }catch(error){console.error('Evani graphics recovery',info.message,error)}
  })
  return this
 }
 prepare(library,options={}){
  if(this.preparing)return this.preparing
  const generation=this.generation
  const owner=this.surfaces.values().next().value
  const programs=owner?.programs??new Programs({device:this.device,info:counter(),options:this.options},this.compiler)
  if(!owner)this.prepared=programs
  this.preparing=prime(programs,library,this.format,{...options,cancelled:()=>generation!==this.generation})
  if(owner)owner.preparing=this.preparing
  return this.preparing
 }
 create(options){if(!this.device)throw Error('Await the Evani GPU session before creating a surface');return new Surface(this,options)}
 close(){
  this.generation++
  this.#counter=null
  for(const r of this.surfaces)r.dispose()
  this.preparing=this.prepared=null
  this.device?.destroy();this.device=null
 }
}
function counter(){
 const render={calls:0,batchedDraws:0,triangles:0,points:0,lines:0,frame:0}
 return {render,programs:[],memory:{geometries:0,textures:0},autoReset:true,
  reset(){render.calls=render.batchedDraws=render.triangles=render.points=render.lines=0}}
}
function properties(images){
 const props=new WeakMap()
 return {get(m){if(!props.has(m))props.set(m,{});return props.get(m)},has(m){return images.has(m)||props.has(m)},remove(m){props.delete(m)}}
}
// Affine world transforms need only the linear part to decide winding.
// Retain the full determinant for user-supplied projective matrices.
function inverted(world){
 const e=world.elements
 if(e[3]!==0||e[7]!==0||e[11]!==0||e[15]!==1)return world.determinant()<0
 return (e[0]*e[5]-e[1]*e[4])*e[10]-(e[0]*e[6]-e[2]*e[4])*e[9]+(e[1]*e[6]-e[2]*e[5])*e[8]<0
}
function releaseBindings(v){
 v.textureSet=v.emptyAtlas=null
 if(v.textureValues)v.textureValues.length=0
}
function tint(c,a){return {r:c.r,g:c.g,b:c.b,a}}
// The display uses the browser's top-left origin. Offscreen passes already
// invert their projection, so render-target rectangles stay in texture space.
function scissor(pass,x,y,w,h,width,height){
 const lo=Math.max(0,Math.min(width,Math.floor(x))),top=Math.max(0,Math.min(height,Math.floor(y)))
 pass.setScissorRect(lo,top,Math.max(0,Math.min(width,Math.ceil(x+w))-lo),Math.max(0,Math.min(height,Math.ceil(y+h))-top))
}
export function passFor(r,v,clearColor,clearDepth){
 const rt=v.destination,w=rt.w,h=rt.h
 const clear=v.world?.background?.isColor?v.world.background:null
 const value=tint(clear??r.clearColor,clear?1:r.clearAlpha)
 const rect=rt.screen&&r.viewport
 const preserve=rt.screen&&r.scissorTest&&r.scissorStarted
 if(rt.screen&&r.scissorTest)r.scissorStarted=true
 const loadOp=!preserve&&(clear||clearColor)?'clear':'load'
 const colors=rt.screen?rt.colors.map(c=>({view:c.view,loadOp,storeOp:'store',clearValue:value})):
  r.maps.attachments(rt,v.face??r.face??0,loadOp,value)
 const desc={label:v.world?.name||v.target?.texture?.name||'Scene pass',colorAttachments:colors}
 if(rt.resolve)colors[0].resolveTarget=rt.resolve
 if(rt.depth){
  const discard=rt.samples>1?!rt.depthResolve&&v.target?.storeMultisampledDepthBuffer===false:v.target?.storeDepthBuffer===false
  desc.depthStencilAttachment={view:rt.depth.view,depthLoadOp:clearDepth?'clear':'load',depthStoreOp:discard?'discard':'store',depthClearValue:1}
 }
 r.meter?.pass(desc,rt.screen)
 const pass=r.commands().beginRenderPass(desc)
 if(rect){
  const [x,y,a,b]=rect
  pass.setViewport(x,h-y-b,a,b,0,1)
  if(r.scissorTest){
   const [left,bottom,width,height]=r.scissor??rect
   scissor(pass,left,h-bottom-height,width,height,w,h)
  }
 }
 const vp=v.target?.viewport
 if(vp&&(vp.x||vp.y||vp.z!==w||vp.w!==h))pass.setViewport(vp.x,vp.y,vp.z,vp.w,0,1)
 if(v.target?.scissorTest){
  const s=v.target.scissor
  scissor(pass,s.x,s.y,s.z,s.w,w,h)
 }
 v.pass=pass;v.streams=[];v.bound=null;v.group=null
 return pass
}

export function finishPass(r,v){
 if(v.target)r.maps.finish(r.commands(),v.destination,v.face??r.face??0)
}
function pipeline(r){
 const device={
  lost:()=>r.lost||r.disposed,
  createView:()=>({frustum:new Frustum(),projection:new Matrix4(),plane:new Plane(),rig:new Lights(),shapes:new Map()}),
  begin(v,world,camera,level){
   if(world.isScene)world.onBeforeRender(r,world,camera,r.target)
   v.active=true;v.prior=r.current
   v.world=world;v.eye=camera;v.target=r.target;v.face=r.face||0
   v.destination=v.target?r.maps.target(v.target,r.mip||0):r.screen()
   v.screen=!v.target;v.depthOnly=false
   v.width=v.destination.w;v.height=v.destination.h
   v.sorted=r.sortObjects
   v.lights=v.rig;v.rig.init()
   v.clipping=r.clippingPlanes.length!==0
   if(v.clipping)v.plane.copy(r.clippingPlanes[0]).applyMatrix4(camera.matrixWorldInverse)
   v.queue=r.renderLists.get(world,level)
   v.geometry=r.geometry
   v.shadows=r.shadowMap.enabled&&(r.shadowMap.autoUpdate||r.shadowMap.needsUpdate)
   v.receivers=false
   v.clip=v.projection.multiplyMatrices(camera.projectionMatrix,camera.matrixWorldInverse).elements
   v.frustum.setFromProjectionMatrix(v.projection)
   r.current=v
   if(r.info.autoReset)r.info.reset()
   v.drawNumber=++r.info.render.frame
  },
  background(v){
   v.clip=v.clipping
   if(r.arena.pages?.length===0&&!r.options.bundles){
    const q=v.queue,draws=q.used+q.casters.length
    if(q.opaque.length>=128&&autoBatch(r.options)&&r.renderBufferDirect===direct&&!v.world.overrideMaterial&&!v.eye.isArrayCamera)
     estimatePacked(r.arena,draws,q.opaque,v.mask,v.world,inverted,v.shapes,r.batchStock)
    else r.arena.estimate(draws)
   }
   v.instances=v.width>8?r.instances.select(v.queue.opaque,v.eye):null
   v.pages=null
   if(r.options.gpuPages)for(const item of v.queue.opaque){
    const node=item.object
    if(!node.isBatchedMesh||!node.gpuPages||v.pages?.has(node)||v.target?.width<=8)continue
    const result=r.pages.prepare(node,v.eye)
    if(result)(v.pages??=new Map()).set(node,result)
   }
  },
  depth(v,world,camera){
   const light=v.lights.state.shadowsArray[0],s=light.shadow
   if(!s.autoUpdate&&!s.needsUpdate&&s.map)return
   const shadow=prepareShadow(light,camera,r.capabilities.maxTextureSize)
   const destination=r.maps.target(shadow.map)
   const view=r.depthView
   view.target=shadow.map;view.destination=destination;view.world=r.emptyWorld
   view.width=shadow.map.width;view.height=shadow.map.height;view.drawNumber=v.drawNumber
   const instances=r.options.gpuInstances&&shadow.cameras.map((cam,i)=>i<(shadow.renderCount??shadow.cameras.length)?r.instances.select(v.queue.casters,cam,true):null)
   const pass=beginShadowPass(r,view,shadow,passFor)
   const count=shadow.cameras.length,width=view.width/count
   r.current=view
   try{
    for(let i=0;i<(shadow.renderCount??count);i++){
     const cam=shadow.cameras[i]
     view.eye=cam
     view.instances=instances?.[i]
     if(cam.evViewport)pass.setViewport(...cam.evViewport,0,1)
     else pass.setViewport(i*width,0,width,view.height,0,1)
     r.replay.begin(view)
     // The light's camera can include shadow-only silhouettes that the
     // street camera must never draw into the colour target.
     r.evani.shadow(cam.casterMask??cam.layers.mask,cam.casterVolume,node=>{
      const g=node.geometry,m=node.material
      node.modelViewMatrix.multiplyMatrices(cam.matrixWorldInverse,node.matrixWorld)
      if(node.customDepthMaterial)node.normalMatrix.getNormalMatrix(node.modelViewMatrix)
      if(Array.isArray(m)){
       for(const part of g.groups){
        const src=m[part.materialIndex]
        if(src?.visible)r.caster(node,camera,cam,g,src,part)
       }
      }else if(m.visible)r.caster(node,camera,cam,g,m,null)
     })
     r.replay.end(view)
    }
   }finally{
    releaseBindings(view)
    view.replay=view.instances=null;pass.end();view.pass=null;r.current=v
   }
   s.needsUpdate=false;r.shadowMap.needsUpdate=false
  },
  light(v){
   v.multiHemi=v.lights.hemis.length>1
   v.sunOnly=v.lights.sunOnly&&!v.world.overrideMaterial
   v.atlas=r.shadowMap.enabled?v.lights.state.shadowsArray[0]?.shadow?.map?.depthTexture:null
   v.environment=null
   v.depthBins=r.options.depthBins!==false
   v.tiled=!!r.tiles&&v.eye.isPerspectiveCamera&&!r.scissorTest&&v.width>8&&v.lights.points.length+v.lights.spots.length>=3
   // Bundles, tiled lights and direct draws can share the same eye's
   // header. Array cameras still begin a separate replay for each eye.
   v.sharedProjection=v.eye.isArrayCamera?null:v.projection.copy(v.eye.projectionMatrix)
   if(!v.eye.isArrayCamera)r.replay.begin(v)
   if(v.replay){
    v.lightPage=v.replay;v.lightOffset=0
   }else{
    const page=r.arena.allocate(lightBytes)
    v.lightPage=page;v.lightOffset=page.at
    writeLights(page.floats,page.at>>2,v.lights,v.eye,v.world,r.shadowMap.enabled,v)
   }
   if(v.tiled)r.tiles.encode(r.commands(),v)
   r.depthView.lightPage=v.lightPage;r.depthView.lightOffset=v.lightOffset
  },
  transmit(){},
  clear(v){
   // A fullscreen initializer can seed HDR colour and depth directly in
   // tile memory before opaque or translucent draws use the same pass.
   const seed=v.target?.beforeScenePass
   const clear=!!seed||r.autoClear
   passFor(r,v,clear,clear)
   if(seed){
    // light() has reserved the eye's uniform header, but the fullscreen
    // initializer must still run directly before any scene bundles.
    const replay=v.replay
    v.replay=null
    try{seed(r,v)}finally{v.replay=replay}
   }
  },
  bind(v,cam){v.eye=cam;if(v.camera.isArrayCamera)r.replay.begin(v)},
  layer(v){v.replay?.finishPrime()},
  unbind(v){r.replay.end(v)},
  batch(rows,i,world,cam,mask){
   if(!autoBatch(r.options)||r.renderBufferDirect!==direct)return i
   const shapes=r.current.shapes
   if(shapes.size)shapes.clear()
   const end=batchEnd(rows,i,mask,world,inverted,shapes,r.batchStock)
   if(end>i){
    const item=rows[i]
    r.renderBufferDirect(cam,world,item.geometry,item.material,item.object,null,rows,i,end)
   }
   return end
  },
  draw(node,world,cam,g,m,group){
   node.onBeforeRender(r,world,cam,g,m,group)
   try{
    node.modelViewMatrix.multiplyMatrices(cam.matrixWorldInverse,node.matrixWorld)
    node.normalMatrix.getNormalMatrix(node.modelViewMatrix)
    m.onBeforeRender(r,world,cam,g,node,group)
    if(m.transparent&&m.side===DoubleSide&&!m.forceSinglePass){
     try{
      m.side=BackSide;r.renderBufferDirect(cam,world,g,m,node,group)
      m.side=FrontSide;r.renderBufferDirect(cam,world,g,m,node,group)
     }finally{m.side=DoubleSide}
    }else r.renderBufferDirect(cam,world,g,m,node,group)
   }finally{node.onAfterRender(r,world,cam,g,group)}
  },
  resolve(v,world,camera){
   v.pass.end();v.pass=null
   finishPass(r,v)
   if(world.isScene)world.onAfterRender(r,world,camera)
  },
  end(v){
   if(v.pass){v.pass.end();v.pass=null}
   r.current=v.prior;v.active=false;v.replay=null
   v.shapes.clear()
   releaseBindings(v)
   v.prior=v.world=v.eye=v.destination=v.target=v.environment=v.atlas=v.group=v.bound=v.pages=v.instances=null
  }
 }
 return scenePipeline(device)
}
export class Surface{
 debug={checkShaderErrors:false}
 info=counter();sortObjects=true;autoClear=true;pixelRatio=1;userData={};toneMapping=0;toneMappingExposure=1;outputColorSpace=SRGBColorSpace
 clippingPlanes=[];shadowMap={enabled:false,type:PCFShadowMap,autoUpdate:true,needsUpdate:false}
 clearColor=new Color(0);clearAlpha=0;target=null;current=null;disposed=false;lost=false
 geometry={update:node=>node.geometry}
 renderLists=viewQueues()
 emptyWorld={};depthView={screen:false,clip:false,depthOnly:true,lightPage:null,lightOffset:0}
 defaultDepth=new MeshDepthMaterial();garbage=[];dynamicOffsets=new Uint32Array(2)
 constructor(session,{canvas,alpha=false,antialias=true,depthUniforms=[],unfilteredUniforms=[],batchStock,...options}={}){
  this.batchStock=captureBatchStock(batchStock)
  this.session=session;this.options={...options,tiled:!!session.options.tiled};this.debugShaders=!!session.options.debugShaders
  this.inspect=session.options.inspect;this.reportShader=session.options.reportShader??((title,_,issues)=>console.error(title,issues.map(x=>x.message).join(' ')))
  this.domElement=canvas??document.createElement('canvas')
  // Headless Chromium with NVIDIA Vulkan can return valid swap-chain pixels
  // while omitting that layer from the compositor. On this host transfer
  // ownership of the final GPU image to its presentation element. Every
  // draw and effect still shares one WebGPU device and one command stream.
  const transfer=session.options.transfer??(
   /HeadlessChrome/.test(navigator.userAgent)&&/Linux/.test(navigator.userAgent))
  this.surface=this.domElement
  if(transfer&&typeof OffscreenCanvas!=='undefined'&&!(this.domElement instanceof OffscreenCanvas)){
   this.presenter=this.domElement.getContext('bitmaprenderer',{alpha})
   if(this.presenter)this.surface=new OffscreenCanvas(this.domElement.width,this.domElement.height)
  }
  this.context=this.surface.getContext('webgpu')
  if(!this.context)throw Error('Missing WebGPU presentation context')
  this.width=this.domElement.width;this.height=this.domElement.height
  this.alpha=alpha;this.antialias=antialias;this.clearAlpha=alpha?0:1
  this.depthUniforms=new Set(depthUniforms);this.unfilteredUniforms=new Set(unfilteredUniforms)
  this.meter=options.meter
  this.resetDevice()
  session.surfaces.add(this)
  if(canvas?.dataset){canvas.dataset.renderer='Evani.dev';canvas.dataset.api='WebGPU'}
  this.evani=pipeline(this)
  this.render=(world,eye,layers,afterShadow)=>{
   if(!this.lost&&!this.disposed){
    try{this.evani.render(world,eye,layers,afterShadow)}
    catch(e){this.abort();throw e}
   }
  }
 }
 renderLayers(world,eye,layers){this.render(world,eye,layers)}
 // Draw a lighting lookup for this view between its shadows and colour.
 // The callback is synchronous. It may change targets and draw secondary
 // views with the same atlas, without scheduling new shadow cascades.
 renderWithLightPass(world,eye,draw){
  if(typeof draw!=='function')throw new TypeError('Expected a lighting pass')
  this.render(world,eye,undefined,()=>{
   const {target,face,mip,autoClear,shadowMap,info}=this
   const {needsUpdate,autoUpdate}=shadowMap,autoReset=info.autoReset
   shadowMap.needsUpdate=shadowMap.autoUpdate=info.autoReset=false
   try{
    const result=draw(this)
    if(result?.then)throw new TypeError('Lighting passes must be synchronous')
   }finally{
    this.setRenderTarget(target,face,mip)
    this.autoClear=autoClear;info.autoReset=autoReset
    shadowMap.needsUpdate=needsUpdate;shadowMap.autoUpdate=autoUpdate
   }
  })
 }
 releaseDevice(){
  this.meter?.dispose()
  this.matrixFrames?.dispose()
  this.canvasTarget?.depth?.texture.destroy();this.canvasTarget?.ms?.destroy()
  this.instances?.dispose()
  this.streams?.dispose()
  this.tiles?.dispose()
  this.arena?.dispose()
  this.maps?.dispose()
  this.renderLists.dispose()
  for(const resource of this.garbage)resource.destroy()
  this.garbage.length=0
 }
 resetDevice(){
  if(this.device)this.releaseDevice()
  // The first shadow pass precedes light() and must not bind a header
  // from the previous device's arena or replay buffer.
  this.depthView.lightPage=null;this.depthView.lightOffset=0
  const {device,format}=this.session
  this.device=device;this.format=format;this.canvasTarget=null
  this.context.configure({device,format,alphaMode:this.alpha?'premultiplied':'opaque',usage:16|1|4})
  this.capabilities={maxTextureSize:device.limits.maxTextureDimension2D,isWebGPU:true}
  this.info.programs.length=0
  const retire=resource=>this.garbage.push(resource)
  this.maps=new Maps(device,retire);this.streams=new Streams(device,retire)
  this.properties=properties(this.maps.images)
  const prepared=this.session.prepared
  if(prepared?.device===device){
   this.programs=prepared
   this.info.programs=prepared.r.info.programs
   this.programs.r=this
   this.preparing=this.session.preparing
   this.session.prepared=null
  }else this.programs=new Programs(this,this.session.compiler)
  this.tiles=this.options.tiled?new LightTiles(device):null
  this.arena=new UniformArena(device,this.programs.drawLayout,this.tiles)
  this.replay=new Replay(this)
  this.pages=new PagePass(this)
  this.instances=new InstancePass(this)
  this.matrixFrames=this.options.createMatrixFrames?.(this)
  this.encoder=null;this.shadowMap.needsUpdate=true
 }
 interrupt(){this.lost=true;this.abort();this.domElement.dispatchEvent(new Event('evanidevicelost'))}
 restore(){this.resetDevice();this.lost=false;this.domElement.dispatchEvent(new Event('evanidevicerestored'))}
 commands(){
  const batch=this.session[activeFrame]
  if(!this.encoder){
   this.encoder=this.device.createCommandEncoder({label:'Evani scene frame'})
   if(!batch)queueMicrotask(()=>this.flush())
  }
  // Keep the normal first-use order across surfaces, including encoders
  // opened just before tryFrame. Avoid scheduling a redundant microtask.
  if(batch)batch.add(this)
  return this.encoder
 }
 abort(){this.encoder=null;this.dirty=false;this.arena.begin();this.replay.flush(false);this.streams.sequence++}
 flush(){
  if(this.encoder){
   const enc=this.encoder;this.encoder=null
   try{
    this.arena.flush();this.replay.flush(true)
    const timing=this.meter?.resolve(enc)
    this.device.queue.submit([enc.finish()])
    if(timing)void this.meter.submitted()
    if(this.presenter&&this.dirty)this.presenter.transferFromImageBitmap(this.surface.transferToImageBitmap())
   }catch(error){this.abort();throw error}
   this.dirty=false
   this.streams.sequence++
  }
  if(this.garbage.length){for(const r of this.garbage)r.destroy();this.garbage.length=0}
 }
 screenTexture(){this.dirty=true;return this.context.getCurrentTexture()}
 // Fuse final full-pixel film work and a linear history side output.
 // Use at the end of a scene that fills the whole canvas. Callers drawing
 // a multisampled overlay subsequently must keep the normal resolve path.
 presentWithHistory(scene,camera,history){
  if(this.redirect||this.target||this.scissorTest)throw Error('History presentation requires the primary display')
  const rt=this.maps.target(history)
  if(rt.colors.length!==1||rt.samples!==1||rt.w!==this.domElement.width||rt.h!==this.domElement.height)
   throw Error('Expected one screen-sized single-sample target')
  const formats=[this.format,rt.formats[0]]
  this.redirect={w:rt.w,h:rt.h,samples:1,screen:true,formats,
   signature:this.format+'/screen/1/history/'+rt.formats[0],
   colors:[{view:this.screenTexture().createView()},rt.colors[0]]}
  try{this.render(scene,camera)}finally{this.redirect=null}
 }
 screen(){
  if(this.redirect)return this.redirect
  const {width:w,height:h}=this.domElement,samples=this.antialias?4:1
  let rt=this.canvasTarget
  if(!rt||rt.w!==w||rt.h!==h){
   if(rt){if(rt.depth)this.garbage.push(rt.depth.texture);if(rt.ms)this.garbage.push(rt.ms)}
   const tex=format=>this.device.createTexture({size:[w,h],sampleCount:samples,format,usage:16})
   const depth=this.options.depth===false?null:tex('depth32float')
   const ms=samples>1?tex(this.format):null
   rt={w,h,screen:true,colors:[{view:ms?.createView()}],formats:[this.format],samples,ms,
    signature:this.format+'/screen/'+samples+(depth?'':'/color'),depth:depth?{texture:depth,view:depth.createView()}:null}
   this.canvasTarget=rt
  }
  const view=this.screenTexture().createView()
  if(samples>1)rt.resolve=view
  else rt.colors[0].view=view
  return rt
 }
 caster(node,eye,cam,g,src,part){
  const m=node.customDepthMaterial??this.defaultDepth
  m.side=src.shadowSide??(src.side===DoubleSide?DoubleSide:src.side===FrontSide?BackSide:FrontSide)
  if(m===this.defaultDepth){
   m.map=src.alphaTest>0?src.map:null;m.alphaMap=src.alphaMap;m.alphaTest=src.alphaTest;m.opacity=src.opacity
  }
  node.onBeforeShadow(this,node,eye,cam,g,m,part)
  try{this.renderBufferDirect(cam,null,g,m,node,part)}
  finally{node.onAfterShadow(this,node,eye,cam,g,m,part)}
 }
 renderBufferDirect(camera,world,g,m,o,group,rows,first,end){
  const view=this.current,pass=view.pass
  const pages=o.isBatchedMesh&&view.pages?.get(o)
  if(!pass||!g.attributes.position||o.isBatchedMesh&&!pages&&!o._multiDrawCount)return
  if(view.depthOnly&&view.replay&&!group&&m===this.defaultDepth&&!view.instances?.has(o)&&
     this.options.fastDepth!==false&&this.replay.depth(view,o,g,m))return
  const mode=rows&&(rows[first+batchMinimum-1].material!==m?'paint':true)
  const prog=this.programs.find(o,m,g,view,mode),layout=this.streams.describe(prog,o,g)
  const range=drawRange(g,o,group)
  if(!range)return
  // The host may have narrowed an instanced draw after GPU visibility
  // ran. Its absolute instance ID is independent of the first batch row.
  const firstInstance=o.isInstancedMesh?o.firstInstance:undefined
  if(firstInstance!==undefined)checkInstanceRange(o,layout,firstInstance,range.instances)
  const flip=inverted(o.matrixWorld)
  const pipeline=this.programs.pipeline(prog,m,o,layout,view.destination,flip,false,
   solidPrepass(o,m,view.clip||view.depthOnly),!rows&&this.options.depthPrime&&!!view.replay&&!view.clip&&!view.depthOnly&&!world?.overrideMaterial)
  const selected=!rows&&!firstInstance&&(o.gpuRegions||o.gpuInstances)&&!group&&g===o.geometry?view.instances?.get(o):null
  let compact=selected&&(o.gpuRegions||this.instances.matches(selected,o,range,layout))?selected:null
  // A draw hook may add, replace or edit the tint after either culling
  // pass. Only the exact input stream can use the compacted colours.
  if(compact&&o.instanceColor){
   const color=o.instanceColor,stream=this.streams.buffers.get(color)
   if(!stream||stream.buffer!==compact.rgb||stream.version!==color.version||stream.src!==color.array)compact=null
  }
  const directRanges=o.gpuRegions&&!compact
  if(m.blending===CustomBlending)setBlendConstant(view,m)
  if(view.replay){
   if(!rows&&!directRanges&&!pages&&!o.isLine&&!o.isPoints&&this.replay.draw(view,o,m,g,prog,layout,pipeline,range,compact,firstInstance))return
   view.replay.send(view)
  }
  if(view.bound!==pipeline){pass.setPipeline(pipeline.pipeline);view.bound=pipeline}
  const header=prog.pack.bytes
  const page=this.arena.allocate(rows?header+layout.objectStride*(end-first):header)
  writeDraw(page,page.at>>2,prog.pack,prog.uniforms,o,m,view,this)
  const offsets=this.dynamicOffsets
  offsets[0]=page.at;offsets[1]=view.lightOffset||0
  pass.setBindGroup(0,this.arena.bind(page,view.lightPage??page),offsets,0,2)
  const group1=this.programs.textures(prog,m,view,o)
  if(view.group!==group1){pass.setBindGroup(1,group1);view.group=group1}
  const stats=this.info.render
  if(rows){
   const slot=layout.slots.length,offset=page.at+header
   packObjects(page.floats,offset>>2,rows,first,end,camera,layout.objectStride)
   if(view.shapes.size)return drawShapes(this,view,rows,first,end,prog,layout,range,pipeline,page,offset,flip)
   pass.setVertexBuffer(slot,page.buffer,offset,layout.objectStride*(end-first))
   view.streams[slot]=null
   stats.batchedDraws+=end-first-1
  }
  this.streams.bind(pass,layout,g,view.streams,compact)
  if(pages){
   pass.setIndexBuffer(pages.indices,'uint32')
   view.streams.index=pages.indices
   pass.drawIndexedIndirect(pages.args,m.colorWrite?0:20)
   stats.calls++
   return
  }
  if(o.isBatchedMesh)return this.streams.drawBatch(pass,o,stats)
  const {count,start}=range,instances=rows?end-first:range.instances
  if(directRanges){
   // A narrow device limit or a repeated eye can use the original ranges
   // directly. Draw every enabled prefix, including the last partial one.
   for(const region of o.gpuRegions.ranges){
    const n=Math.min(region.count,instances-region.start)
    if(n<=0)continue
    if(g.index)pass.drawIndexed(count,n,start,0,region.start)
    else pass.draw(count,n,start,region.start)
    stats.calls++;stats.triangles+=n*count/3
   }
   return
  }
  if(nativePoints(o)){
   if(g.index)pass.drawIndexed(count,instances,start)
   else pass.draw(count,instances,start)
   stats.points+=instances*count
  }else if(o.isPoints){pass.draw(4,count,0,start);stats.points+=count}
  else{
   if(compact)pass.drawIndexedIndirect(compact.args,0)
   else if(g.index)pass.drawIndexed(count,instances,start,0,firstInstance??0)
   else pass.draw(count,instances,start,firstInstance??0)
   if(o.isLine)stats.lines+=instances*count/2
   else stats.triangles+=instances*count/3
  }
  stats.calls++
 }
 compile(root,cam,scene=root){
  const set=new Set(),target=this.target
  const destination=target?this.maps.target(target,this.mip||0):viewTarget(this,null)
  if(root.matrixWorldAutoUpdate)root.updateMatrixWorld()
  const lights=sceneLights(scene,cam)
  const warm=(o,m,batch=false)=>{
   const p=prepareDraw(this,o,m,o.geometry,cam,scene,destination,!!m.isMeshDepthMaterial,inverted(o.matrixWorld),lights,batch)
   if(p){set.add(p);if(p.prime)set.add(p.prime)}
   return p
  }
  // An opaque run can shorten when an object is hidden or gains a draw
  // hook. Keep the direct pipeline warm alongside every batch variant.
  const batches=batchWarmup(this,scene,warm)
  root.traverse(o=>{
   if(!o.geometry?.attributes.position)return
   for(const m of Array.isArray(o.material)?o.material:[o.material]){
    if(!m)continue
    const p=warm(o,m)
    if(p&&!m.isMeshDepthMaterial)batches?.observe(o,m,p)
   }
  })
  batches?.finish()
  return set
 }
 async compileAsync(...args){
  const programs=[...this.compile(...args)]
  await Promise.all(programs.map(p=>p.pending))
  for(const p of programs)if(p.failure)throw p.failure
 }
 getContext(){return this}
 isContextLost(){return this.lost||this.disposed}
 getRenderTarget(){return this.target}
 setRenderTarget(t,face=0,mip=0){this.target=t;this.face=face;this.mip=mip}
 setViewport(...rect){this.viewport=rect[0]?.isVector4?rect[0].toArray():rect}
 setScissor(...rect){this.scissor=rect[0]?.isVector4?rect[0].toArray():rect}
 setScissorTest(on){this.scissorTest=on;this.scissorStarted=false}
 getActiveCubeFace(){return this.face||0}
 getActiveMipmapLevel(){return this.mip||0}
 getCurrentViewport(target){return target.set(0,0,this.current?.width??this.domElement.width,this.current?.height??this.domElement.height)}
 setClearColor(c,alpha=1){this.clearColor.set(c);this.clearAlpha=alpha}
 getClearColor(out){return out.copy(this.clearColor)}
 getClearAlpha(){return this.clearAlpha}
 clear(color=true,depth=true){
  if(this.lost)return
  const destination=this.target?this.maps.target(this.target,this.mip||0):this.screen()
  passFor(this,{target:this.target,destination},color,depth).end()
  if(this.target)this.maps.finish(this.commands(),destination,this.face||0)
 }
 clearDepth(){this.clear(false,true)}
 setPixelRatio(d){this.pixelRatio=d;this.setSize(this.width,this.height,false)}
 setSize(w,h,style=true){
  this.width=w;this.height=h
  const canvas=this.domElement
  const x=Math.max(1,Math.floor(w*this.pixelRatio)),y=Math.max(1,Math.floor(h*this.pixelRatio))
  this.viewport=[0,0,x,y]
  if(canvas.width!==x||canvas.height!==y){
   this.flush();canvas.width=x;canvas.height=y
   if(this.presenter){this.surface.width=x;this.surface.height=y}
  }
  if(style&&canvas.style){canvas.style.width=w+'px';canvas.style.height=h+'px'}
 }
 initTexture(t){if(!this.lost&&t)this.maps.record(t)}
 // Allocate the complete texture before a producer starts issuing stripes.
 // It may defer mip generation until the final write. Never bind or clear
 // the destination as part of allocation.
 initRenderTarget(t){if(!this.lost&&!this.disposed&&t)this.maps.target(t)}
 copyRenderTarget(a,b,w=a.width,h=a.height){if(!this.lost)this.maps.copyTarget(this.commands(),a,b,w,h)}
 copyTextureToTexture(source,target,_,xy){if(!this.lost)this.maps.copy(source,target,xy)}
 copyTexturePatches(patches,target,layer=0){if(!this.lost)this.maps.copyPatches(patches,target,layer)}
 dispose(){
  if(this.disposed)return
  this.flush();this.disposed=true;this.context.unconfigure()
  this.releaseDevice()
  this.session.surfaces.delete(this)
 }
}
const direct=Surface.prototype.renderBufferDirect
