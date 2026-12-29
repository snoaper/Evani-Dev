import {passFor,finishPass} from './device.mjs'

// Draw a single clip-space ShaderMaterial into the surface's current target.
// The caller owns its uniforms and geometry. No scene traversal, culling,
// matrix updates, lighting, callbacks or shadow passes are needed here.
// Use surface.render() when a material needs any of those facilities.
const views=new WeakMap()
export function fullscreen(r,mesh,world,eye){
 draw(r,mesh,world,eye,null)
}

// For a target's beforeScenePass callback. Seed colour and/or depth inside the
// already cleared render pass so the GPU can keep multisample data on the tile.
// The scene owns this pass, its resolution and the lifetime of its attachments.
export function fullscreenInPass(r,mesh,world,eye){
 const source=r.current
 if(!source?.pass||source.bound||source.replay||source.depthOnly)
  throw Error('Expected the start of an active scene colour pass')
 draw(r,mesh,world,eye,source)
}

function draw(r,mesh,world,eye,source){
 if(r.lost||r.disposed)return
 const material=mesh.material
 if(!material?.isShaderMaterial||material.lights)
  throw new TypeError('Expected an unlit clip-space shader')
 const prior=r.current
 if(!source&&prior?.pass)throw Error('End the active scene pass before drawing a fullscreen shader')
 let v=views.get(r)
 if(!v){
  v={clip:false,depthOnly:false,lightOffset:0,lightPage:null}
  views.set(r,v)
 }
 if(v===prior)throw Error('Cannot nest fullscreen draws')
 v.target=source?source.target:r.target
 v.screen=!v.target
 v.world=world
 v.eye=eye
 r.current=v
 try{
  v.destination=source?source.destination:v.target?r.maps.target(v.target,r.mip||0):r.screen()
  v.width=v.destination.w
  v.height=v.destination.h
  if(source){
   v.pass=source.pass
   v.streams=source.streams
   v.drawNumber=source.drawNumber
  }else{
   if(r.info.autoReset)r.info.reset()
   v.drawNumber=++r.info.render.frame
   passFor(r,v,r.autoClear,r.autoClear)
  }
  r.renderBufferDirect(eye,world,mesh.geometry,material,mesh,null)
  if(!source){
   const pass=v.pass
   v.pass=null
   pass.end()
   finishPass(r,v)
   r.evani.stats.passes++
  }
  r.evani.stats.visibleDraws++
 }catch(error){
  if(!source){
   v.pass?.end()
   r.abort()
  }
  throw error
 }finally{
  r.current=prior
  v.pass=v.world=v.eye=v.destination=v.target=v.group=v.bound=v.streams=null
 }
}
