// Warm a whole camera, including initially hidden actors. WebGPU pipelines
// include the attachment formats, sample count, front face and vertex layout.
// Preparing only the canvas variant does not prepare an HDR world pass.
import {BackSide,FrontSide,DoubleSide} from './surfaces.mjs'
import {solidPrepass} from './programs.mjs'
import {Lights} from './view.mjs'
import {autoBatch,batchMinimum,batchable,palette,stockFor} from './auto-batch.mjs'

const shadowTarget={formats:[],signature:'shadow',depth:true,samples:1,depthOnly:true}
const yieldToPage=()=>new Promise(resolve=>setTimeout(resolve,0))

// No GPU attachment allocation is required for extra views. A real render
// target or a descriptor can be supplied for each additional pass.
export function viewTarget(r,target){
 if(target?.signature)return target
 if(!target){
  const screen=r.screen()
  return screen.screen?screen:{...screen,screen:true}
 }
 const pass=r.maps.target(target)
 // Offline archive recorders can omit the GPU attachment descriptors.
 // A tinted instance still chooses its shader by the real sample count.
 return pass.samples==null&&target.samples>1?{...pass,samples:target.samples}:pass
}

// Warm hidden geometry, but specialize it for the same visible lights as
// the corresponding camera. The light collector also counts dimmed lamps.
export function sceneLights(world,eye){
 const lights=new Lights(),mask=eye?.layers?.mask??-1
 world?.traverseVisible?.(o=>{if(o.isLight&&((o.layers?.mask??-1)&mask))lights.pushLight(o)})
 return lights
}

// Share the command shapes between synchronous compile() and warmScene().
// The ordinary pipeline is the identity for a layout, winding and shader.
// Count each mesh once, even when it has several extra warm variants.
export function batchWarmup(r,scene,warm){
 if(!autoBatch(r.options??{})||scene?.overrideMaterial)return null
 const materials=new Map(),colors=new WeakMap()
 return {
  observe(o,m,p){
   if(!p||!o.isMesh||o.isInstancedMesh||o.isBatchedMesh||o.isSkinnedMesh||
      o.morphTargetInfluences||o.instanceColor||o.material!==m)return
   // Use the surface's trusted object prototypes for both warm-up paths,
   // just as the live queue does before combining a run of stock meshes.
   const stock=stockFor(o,r.batchStock)
   if(!batchable(o.geometry,m,scene,stock))return
   let run=materials.get(m)
   if(!run)materials.set(m,run={count:0,types:new Map()})
   run.count++
   if(!run.types.has(p))run.types.set(p,o)
   if(!palette(m,stock))return
   // Sorting can put interleaved meshes with varied tints next to one
   // another. Only the same geometry can share a painted command.
   let states=colors.get(o.geometry)
   if(!states)colors.set(o.geometry,states=new Map())
   let group=states.get(p)
   if(!group)states.set(p,group={first:m,used:0,varied:false,warm:false})
   group.varied||=group.first!==m
   if(++group.used>=batchMinimum&&group.varied&&!group.warm){
    warm(o,m,'paint')
    group.warm=true
   }
  },
  finish(){
   for(const [m,run] of materials)if(run.count>=batchMinimum)
    for(const o of run.types.values())warm(o,m,true)
  }
 }
}

export function prepareDraw(r,o,m,g,eye,world,destination,depthOnly=false,inverted=o.matrixWorld.determinant()<0,
 lights=null,batch=false){
 lights??=sceneLights(world,eye)
 const v={eye,world:depthOnly?r.emptyWorld:world,clip:!depthOnly&&!!r.clippingPlanes.length,
  screen:!depthOnly&&!!destination.screen,depthOnly,destination:depthOnly?shadowTarget:destination,
  multiHemi:lights.hemis.length>1,sunOnly:lights.sunOnly&&!world?.overrideMaterial,
  sharedProjection:!depthOnly&&eye&&!eye.isArrayCamera?eye.projectionMatrix:null}
 const p=r.programs.find(o,m,g,v,batch)
 if(!depthOnly&&p.outputCount>destination.formats.length)return
 // A utility or post material may also be in the general list of surfaces.
 // The API rejects a fragment depth output on a colour-only render pass.
 // It is prepared when its actual depth-bearing destination is supplied.
 if(!depthOnly&&!destination.depth&&p.frag?.includes('@builtin(frag_depth)'))return
 const inputs=r.streams.describe(p,o,g)
 const pipeline=r.programs.pipeline(p,m,o,inputs,v.destination,inverted,true,
  solidPrepass(o,m,v.clip||depthOnly),!batch&&r.options?.depthPrime&&r.options.bundles&&!v.clip&&!depthOnly&&!world?.overrideMaterial)
 if(r.properties)r.properties.get(m).currentProgram=pipeline
 return pipeline
}

export async function warmScene(r,world,eye,{
 target=null,additional=[],shadow=true,progress,slice=7,maxPending=32
}={}){
 function views(list){
  const views=new Map()
  for(const entry of list){
   const dst=viewTarget(r,entry)
   if(!views.has(dst.signature??dst))views.set(dst.signature??dst,dst)
  }
  return [...views.values()]
 }
 const passes=views([target,...additional]),main=passes[0]
 const nodes=[],jobs=new Set(),pending=new Set()
 world.updateMatrixWorld()
 const lights=sceneLights(world,eye)
 const batches=autoBatch(r.options??{})&&!world.overrideMaterial?new Map():null
 const queued=[]
 world.traverse(o=>{if(o.geometry?.attributes.position&&o.material)nodes.push(o)})
 const depth=r.defaultDepth
 let until=performance.now()+slice
 function remember(p){
  if(!p||jobs.has(p))return
  jobs.add(p)
  if(p.prime)remember(p.prime)
  if(p.pending&&!p.pipeline&&!p.failure)pending.add(p.pending)
 }
 function variant(o,g,m,dst,shadow,batch=false){
  const inverted=o.matrixWorld.determinant()<0
  const p=prepareDraw(r,o,m,g,eye,world,dst,shadow,inverted,lights,batch)
  remember(p)
  // A reflection may change handedness in its draw hook, after traversal.
  // Prepare the opposite front face without calling an actor or changing it.
  if(o.userData?.dynamicWinding)remember(prepareDraw(r,o,m,g,eye,world,dst,shadow,!inverted,lights,batch))
  return p
 }
 function otherDepth(m,draw){
  const saved=m.depthWrite
  try{m.depthWrite=!saved;draw()}
  finally{m.depthWrite=saved}
 }
 function direct(o,g,m,dst){
  const p=variant(o,g,m,dst,false)
  if(!batches||!p)return
  // Separate counters prevent a reflection from doubling the run length.
  const key=dst.signature??dst
  let collector=batches.get(key)
  if(!collector){
   collector=batchWarmup(r,world,(node,mat,batch)=>queued.push({node,mat,dst,batch}))
   batches.set(key,collector)
  }
  collector.observe(o,m,p)
 }
 function prepare(o,g,m){
  // Offscreen-only objects (e.g. skinned lighting caches) never see
  // the main depth/MSAA configuration. Use their real destinations.
  const targets=o.warmTargets?.length?views(o.warmTargets):passes
  for(const dst of targets)direct(o,g,m,dst)
  // Fading actors begin writing depth only after becoming solid enough
  // to hide objects behind them. That bit is part of the render pipeline.
  if(m.userData?.dynamicDepthWrite)otherDepth(m,()=>{
   for(const dst of targets)variant(o,g,m,dst,false)
  })
 }
 async function pause(){
  // Do not block animation of a chapter card or change shared render state
  // while the browser is compiling shaders on its worker pool.
  if(pending.size>=maxPending){await Promise.all(pending);pending.clear()}
  await yieldToPage()
  until=performance.now()+slice
 }
 for(let i=0;i<nodes.length;i++){
  const o=nodes[i],g=o.geometry
  // A draw can select its material from the final camera (for example
  // on either side of a waterline). Prepare each possibility, once, on
  // this very geometry. No duplicate meshes or visibility hooks needed.
  const active=Array.isArray(o.material)?o.material:[o.material]
  const variants=o.warmMaterials
  // An author may seed camera depth inside a draw hook. Such materials
  // use the colour pass attachments, even when they only write to depth.
  // Prepare them with the same vertex layout, without running the hook.
  const mask=o.warmPrepass?.()
  if(mask)variant(o,g,mask,main,false)
  for(const m of variants?.length?new Set([...active,...variants]):active){
   if(!m)continue
   const before=m.warmPrepass?.(o)
   if(before&&before!==mask)variant(o,g,before,main,false)
   if(m.transparent&&m.side===DoubleSide&&!m.forceSinglePass){
    try{
     m.side=BackSide;prepare(o,g,m)
     m.side=FrontSide;prepare(o,g,m)
    }finally{m.side=DoubleSide}
   }else prepare(o,g,m)
   if(shadow&&(o.castShadow||o.customDepthMaterial||o.isMesh&&!m.transparent&&!m.isShaderMaterial)){
    const d=o.customDepthMaterial??depth
    const saved=d.side
    d.side=m.shadowSide??(m.side===DoubleSide?DoubleSide:m.side===FrontSide?BackSide:FrontSide)
    if(d===depth){
     d.map=m.alphaTest>0?m.map:null;d.alphaMap=m.alphaMap;d.alphaTest=m.alphaTest;d.opacity=m.opacity
    }
    try{variant(o,g,d,shadowTarget,true)}
    finally{d.side=saved}
   }
  }
  if(pending.size>=maxPending||performance.now()>=until){
   progress?.((i+1)/nodes.length)
   await pause()
  }
  if(r.lost||r.disposed)throw Error('Graphics device was lost while preparing a view')
 }
 if(batches)for(const collector of batches.values())collector.finish()
 for(const {node,mat,dst,batch} of queued){
  variant(node,node.geometry,mat,dst,false,batch)
  if(mat.userData?.dynamicDepthWrite)otherDepth(mat,()=>variant(node,node.geometry,mat,dst,false,batch))
  if(pending.size>=maxPending||performance.now()>=until)await pause()
  if(r.lost||r.disposed)throw Error('Graphics device was lost while preparing a view')
 }
 await Promise.all(pending)
 for(const p of jobs)if(p.failure)throw p.failure
 progress?.(1)
 return jobs.size
}
