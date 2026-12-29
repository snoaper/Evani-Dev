import {PerspectiveCamera,Scene,Mesh,OrthographicCamera} from './nodes.mjs'
import {Vector3} from './math.mjs'
import {PlaneGeometry} from './primitives.mjs'
import {HalfFloatType,RenderTarget,ShaderMaterial} from './surfaces.mjs'

const directions=[[1,0,0],[ -1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]
const aim=new Vector3()
export class CubeTarget extends RenderTarget{
 constructor(size,options={}){
  super(size,size,options)
  this.faces=6;this.texture.isCubeTexture=true
 }
}
export class CubeCamera{
 position=new Vector3()
 constructor(near,far,buffer){
  this.buffer=buffer
  this.views=directions.map((_,i)=>{
   const cam=new PerspectiveCamera(90,1,near,far)
   if(i===2||i===3)cam.up.set(0,0,i===2?1:-1)
   else cam.up.set(0,-1,0)
   return cam
  })
 }
 // Preserve the outer view even when a caller spreads a capture over
 // multiple frames or captures into another cubemap while drawing.
 update(renderer,world,first=0,count=6-first){
  if(!Number.isInteger(first)||!Number.isInteger(count)||first<0||count<0||first+count>6)
   throw RangeError('Cube capture must stay within the six faces')
  const before=renderer.getRenderTarget(),face=renderer.getActiveCubeFace?.()||0,mip=renderer.getActiveMipmapLevel?.()||0
  try{
   for(let i=first;i<first+count;i++){
    const camera=this.views[i]
    camera.position.copy(this.position)
    camera.lookAt(aim.fromArray(directions[i]).add(this.position))
    renderer.setRenderTarget(this.buffer,i);renderer.render(world,camera)
   }
  }finally{renderer.setRenderTarget(before,face,mip)}
 }
}

export function sceneProbe(renderer,world,{resolution=256,near=.05,far=800}={}){
 const cube=new CubeTarget(resolution,{type:HalfFloatType})
 const panorama=new RenderTarget(4*resolution,2*resolution,{type:HalfFloatType,depthBuffer:false})
 const quad=new Mesh(new PlaneGeometry(2,2),new ShaderMaterial({
  uniforms:{faces:{value:cube.texture}},depthWrite:false,depthTest:false,
  vertexShader:'varying vec2 coord;void main(){coord=uv;gl_Position=vec4(position.xy,0.,1.);}',
  fragmentShader:`
    varying vec2 coord;
    uniform samplerCube faces;
    void main(){
     float a=(coord.x-.5)*6.28318530718,h=(coord.y-.5)*3.14159265359;
     gl_FragColor=texture(faces,vec3(cos(a)*cos(h),sin(h),sin(a)*cos(h)));
    }`
 }))
 const before=renderer.getRenderTarget(),face=renderer.getActiveCubeFace?.()||0,mip=renderer.getActiveMipmapLevel?.()||0
 try{
  new CubeCamera(near,far,cube).update(renderer,world)
  renderer.setRenderTarget(panorama)
  renderer.render(new Scene().add(quad),new OrthographicCamera())
  renderer.flush()
 }finally{
  renderer.setRenderTarget(before,face,mip);cube.dispose();quad.geometry.dispose();quad.material.dispose()
 }
 return panorama.texture
}
