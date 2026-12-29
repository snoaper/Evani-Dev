import {DepthTexture,RenderTarget} from './surfaces.mjs'
import {Matrix4} from './math.mjs'

// The atlas has no colour attachment, even on mobile.
export function ensureShadowTarget(s,width,height){
 if(!s.map){
  s.map=new RenderTarget(width,height,{depthTexture:new DepthTexture(width,height)})
  s.map.depthOnly=true
  s.map.depthTexture.compareFunction=3
 }else if(s.map.width!==width||s.map.height!==height)s.map.setSize(width,height)
 else return false
 return true
}

// A caller can own the fit, stabilization, filter margin and fade ranges of
// the sun's cameras. Use those exact projections for caster selection and
// rendering, since the material already samples the authored atlas matrix.
export function fitShadow(light,eye,limit){
 const s=light.shadow
 const count=s.getViewportCount()
 const extent=s.getFrameExtents()
 const w=Math.min(Math.floor(limit/extent.x),s.mapSize.x)
 const h=Math.min(Math.floor(limit/extent.y),s.mapSize.y)
 const width=w*extent.x,height=h*extent.y
 const changed=ensureShadowTarget(s,width,height)
 s.mapSize.set(w,h)
 const cameras=s.cameras??=[],matrices=s.matrices??=[]
 const mask=s.camera.layers.mask
 const canReuse=count===2&&extent.x===2&&extent.y===1&&typeof s.refreshFar==='function'
 const refresh=!canReuse||s.refreshFar(eye,changed)!==false||changed
 // Fit both cameras, but keep the exact world-to-atlas transform that
 // produced any retained depth. The external fit mutates these in place.
 if(!refresh)(s.savedFar??=new Matrix4()).copy(s.getMatrix(1))
 s.updateMatrices(light,eye)
 if(!refresh)s.getMatrix(1).copy(s.savedFar)
 for(let i=0;i<count;i++){
  const c=cameras[i]=s.getCamera(i)
  c.casterMask=(mask&~1)?mask:eye.layers.mask
  c.casterVolume=s.getFrustum(i)
  matrices[i]=s.getMatrix?s.getMatrix(i):s.matrix
  const rect=s.getViewport(i),vp=c.evViewport??=[0,0,0,0]
  vp[0]=Math.round(w*rect.x);vp[1]=Math.round(h*rect.y)
  vp[2]=Math.round(w*rect.z);vp[3]=Math.round(h*rect.w)
 }
 cameras.length=matrices.length=count
 s.renderCount=refresh?count:1
 return s
}

// A render-pass clear affects every texel, including the retained tile.
// On partial updates, load the atlas and clear only the near half with a
// depth-only triangle. The following caster draws use their own viewport.
const clears=new WeakMap()
const shader=`
@vertex fn clear(@builtin(vertex_index) n:u32) -> @builtin(position) vec4f {
 let uv=vec2f(f32((n<<1u)&2u),f32(n&2u));
 return vec4f(uv*2.-1.,1.,1.);
}`
function nearClear(device){
 let pipeline=clears.get(device)
 if(pipeline)return pipeline
 const label='Near shadow tile clear'
 pipeline=device.createRenderPipeline({label,layout:'auto',
  vertex:{module:device.createShaderModule({label,code:shader}),entryPoint:'clear'},
  depthStencil:{format:'depth32float',depthWriteEnabled:true,depthCompare:'always'}})
 clears.set(device,pipeline)
 return pipeline
}
export function beginShadowPass(r,view,shadow,passFor){
 const partial=shadow.renderCount<shadow.cameras.length
 const pass=passFor(r,view,false,!partial)
 if(partial){
  pass.setViewport(0,0,view.width/2,view.height,0,1)
  pass.setPipeline(nearClear(r.device))
  pass.draw(3)
 }
 return pass
}
