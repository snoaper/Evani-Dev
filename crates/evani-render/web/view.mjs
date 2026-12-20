import {Matrix4,Matrix3,Vector3 as V,Color} from './math.mjs'
import {Frustum} from './spatial.mjs'
import {DepthTexture,RenderTarget} from './surfaces.mjs'
import {maxLamps} from './shading.mjs'

// A view's lighting is shared by opaque, cutout and transparent passes.
export const lightBytes=4*(48+24+32+maxLamps*16+8)
export class Lights{
 state={shadowsArray:[]};direct=[];points=[];spots=[];hemis=[]
 init(){
  this.direct.length=this.points.length=this.spots.length=this.hemis.length=this.state.shadowsArray.length=0
 }
 pushLight(light){
  if(light.isSunLight||light.isDirectionalLight){
   if(light.castShadow)this.direct.unshift(light);else this.direct.push(light)
  }else if(light.isHemisphereLight)this.hemis.push(light)
  else if(light.intensity>0){
   if(light.isSpotLight)this.spots.push(light)
   else if(light.isPointLight)this.points.push(light)
  }
 }
 pushShadow(light){if(light.isSunLight||light.isDirectionalLight)this.state.shadowsArray.push(light)}
}

const pos=new V(),target=new V(),ray=new V(),eye=new V(),step=new V(),offset=new V()
const tmp=new Matrix4(),pv=new Matrix4(),bias=new Matrix4(),origin=new V(),upper=new Color(0),lower=new Color(0),color=new Color()
const direction=light=>{
 pos.setFromMatrixPosition(light.matrixWorld)
 const end=light.target?target.setFromMatrixPosition(light.target.matrixWorld):origin
 return ray.subVectors(pos,end).normalize()
}

export function prepareShadow(light,camera,limit){
 const s=light.shadow
 const count=s.cameras.length
 const width=Math.min(Math.floor(limit/count),s.mapSize.x),height=Math.min(limit,s.mapSize.y)
 if(!s.map){
  s.map=new RenderTarget(width*count,height,{depthTexture:new DepthTexture(width*count,height)})
  s.map.depthOnly=true
  s.map.depthTexture.compareFunction=3
 }else s.map.setSize(width*count,height)
 const dir=direction(light)
 eye.setFromMatrixPosition(camera.matrixWorld)
 for(let i=0;i<count;i++){
  const cam=s.cameras[i],near=s.camera.near,far=s.camera.far
  if(count>1){
   // Stable camera-relative cascades, snapped to whole texels in light
   // space. Keep the two tile matrices in atlas coordinates.
   cam.layers.mask=s.camera.layers.mask
   const span=i?far:Math.max(14,.31*far)
   const fov=camera.isPerspectiveCamera?1/Math.abs(camera.projectionMatrix.elements[5]):.45
   const radius=span*Math.min(2.4,Math.max(.74,Math.sqrt(.32+fov*fov*(1+(camera.aspect||1)**2))))
   const range=Math.max(280,radius*3.2)
   cam.left=cam.bottom=-radius;cam.right=cam.top=radius
   // Keep the caller's requested reach on shadow.camera. Use the actual
   // caster depth interval only in the projection.
   cam.near=near;cam.far=far
   camera.getWorldDirection(step)
   offset.copy(eye).addScaledVector(step,span*.48)
   tmp.lookAt(dir,origin,cam.up)
   for(let j=0;j<2;j++){
    step.setFromMatrixColumn(tmp,j)
    const v=offset.dot(step),delta=2*radius/(j?height:width)
    offset.addScaledVector(step,Math.round(v/delta)*delta-v)
   }
   cam.position.copy(offset).addScaledVector(dir,range*.55)
   cam.lookAt(offset);cam.updateMatrixWorld(true)
   cam.projectionMatrix.makeOrthographic(-radius,radius,radius,-radius,.1,range)
   cam.projectionMatrixInverse.copy(cam.projectionMatrix).invert()
  }else{
   cam.position.copy(pos);cam.lookAt(target);cam.updateMatrixWorld(true);cam.updateProjectionMatrix()
  }
  pv.multiplyMatrices(cam.projectionMatrix,cam.matrixWorldInverse)
  const view=cam.casterVolume??=new Frustum()
  view.setFromProjectionMatrix(pv)
  bias.set(.5/count,0,0,(i+.5)/count,0,.5,0,.5,0,0,.5,.5,0,0,0,1)
  s.matrices[i].multiplyMatrices(bias,pv)
 }
 return s
}

function lamp(out,index,l,view){
 pos.setFromMatrixPosition(l.matrixWorld).applyMatrix4(view).toArray(out,index)
 out[index+3]=l.distance
 color.copy(l.color).multiplyScalar(l.intensity).toArray(out,index+4)
 out[index+7]=l.decay
 if(l.isSpotLight){
  direction(l).transformDirection(view).toArray(out,index+8)
  out[index+11]=Math.cos(l.angle);out[index+12]=Math.cos(l.angle*(1-l.penumbra))
 }
}
export function writeLights(out,start,lights,cam,scene,shadowEnabled,viewport=null){
 const {direct,points,spots,hemis}=lights,view=cam.matrixWorldInverse,s=direct[0]?.shadow
 const shadow=shadowEnabled&&direct[0]?.castShadow&&s?.map
 if(shadow){
  tmp.multiplyMatrices(s.matrices[0],cam.matrixWorld).toArray(out,start)
  tmp.multiplyMatrices(s.matrices[1]??s.matrices[0],cam.matrixWorld).toArray(out,start+16)
  out[start+48]=s.bias;out[start+49]=s.normalBias
  out[start+50]=s.radius;out[start+51]=s.intensity
  out[start+52]=1/s.cameras.length;out[start+53]=1/Math.max(1,s.map.width);out[start+54]=1/Math.max(1,s.map.height)
 }else out[start+51]=0
 if(scene.environmentRotation)tmp.makeRotationFromEuler(scene.environmentRotation).transpose().multiply(cam.matrixWorld)
 else tmp.copy(cam.matrixWorld)
 tmp.toArray(out,start+32)
 const count=Math.min(maxLamps,points.length),cones=Math.min(maxLamps-count,spots.length),suns=Math.min(4,direct.length)
 out[start+56]=count;out[start+57]=cones;out[start+58]=suns;out[start+59]=+!!direct[0]?.isSunLight
 const k=start+104+maxLamps*16,proj=cam.projectionMatrix.elements
 out[k]=proj[0];out[k+1]=proj[5];out[k+2]=proj[8];out[k+3]=proj[9]
 out[k+4]=viewport?.width||1;out[k+5]=viewport?.height||1
 out[k+6]=Math.ceil(out[k+4]/16);out[k+7]=+!!viewport?.tiled
 upper.setScalar(0);lower.setScalar(0);ray.set(0,1,0)
 for(const h of hemis){
  direction(h)
  upper.add(color.copy(h.color).multiplyScalar(h.intensity))
  lower.add(color.copy(h.groundColor).multiplyScalar(h.intensity))
 }
 ray.transformDirection(view).toArray(out,start+60)
 upper.toArray(out,start+64);lower.toArray(out,start+68)
 out[start+67]=scene.environment?scene.environmentIntensity??1:0
 for(let i=0;i<suns;i++){
  direction(direct[i]).transformDirection(view).toArray(out,start+72+8*i)
  color.copy(direct[i].color).multiplyScalar(direct[i].intensity).toArray(out,start+76+8*i)
 }
 for(let i=0;i<count;i++)lamp(out,start+104+i*16,points[i],view)
 for(let i=0;i<cones;i++)lamp(out,start+104+(count+i)*16,spots[i],view)
}
const eyePos=new V(),noUV=new Matrix3(),identity=new Matrix4(),spec=new Color()
function store(buf,w,v,n){
 if(v==null){buf.fill(0,w,w+n);return}
 if(n===1){buf[w]=Number(v);return}
 if(n===9||n===12){
  const e=v.elements??v
  for(let i=0;i<3;i++){buf[w+4*i]=e[3*i];buf[w+4*i+1]=e[3*i+1];buf[w+4*i+2]=e[3*i+2]}
 }else if(v.toArray)v.toArray(buf,w)
 else if(typeof v.length==='number')for(let i=0;i<n;i++)buf[w+i]=v[i]??0
}
function array(buf,w,v,f){
 if(!v){buf.fill(0,w,w+f.stride*f.count);return}
 const a=f.type==='vec3'?3:f.type==='mat4'?16:f.type.endsWith('4')?4:f.type.endsWith('2')?2:1
 if(typeof v[0]==='number'){
  if(a===f.stride&&v.length===a*f.count){buf.set(v,w);return}
  for(let j=0;j<f.count;j++)for(let i=0;i<a;i++)buf[w+f.stride*j+i]=v[j*a+i]??0
 }else for(let j=0;j<f.count;j++)store(buf,w+j*f.stride,v[j],a)
}
export function writeDraw(arena,address,pack,custom,o,m,v,renderer){
 const frame=arena.floats,cam=v.eye,scene=v.world
 for(let i=0;i<pack.fields.length;i++){
  const f=pack.fields[i],key=f.name,w=address+f.offset
  switch(key){
  case 'modelViewMatrix':o.modelViewMatrix.toArray(frame,w);continue
  case 'modelMatrix':o.matrixWorld.toArray(frame,w);continue
  case 'viewMatrix':cam.matrixWorldInverse.toArray(frame,w);continue
  case 'projectionMatrix':cam.projectionMatrix.toArray(frame,w);continue
  case 'normalMatrix':store(frame,w,o.normalMatrix,12);continue
  case 'cameraPosition':eyePos.setFromMatrixPosition(cam.matrixWorld).toArray(frame,w);continue
  case 'isOrthographic':arena.ints[w]=+!!cam.isOrthographicCamera;continue
  case 'evViewport':frame[w]=v.width;frame[w+1]=v.height;continue
  case 'toneMappingExposure':frame[w]=renderer.toneMappingExposure;continue
  case 'evClip':{
   const clip=v.plane;clip.normal.toArray(frame,w);frame[w+3]=clip.constant;continue
  }
  case 'evPoint':frame[w]=m.size*renderer.pixelRatio;frame[w+1]=+m.sizeAttenuation;continue
  case 'evCenter':o.center.toArray(frame,w);continue
  case 'evRotation':frame[w]=m.rotation;continue
  case 'evBones':{
   const rig=o.skeleton
   if(rig.drawNumber!==v.drawNumber){rig.update();rig.drawNumber=v.drawNumber}
   frame.set(rig.boneMatrices,w);continue
  }
  case 'evWeights':for(let j=0;j<4;j++)frame[w+j]=o.morphTargetInfluences[j]||0;continue
  case 'evBind':(o.bindMatrix??identity).toArray(frame,w);continue
  case 'evBindInv':(o.bindMatrixInverse??identity).toArray(frame,w);continue
  case 'evReceives':frame[w]=+o.receiveShadow;continue
  case 'evCoat':frame[w]=m.clearcoat??0;frame[w+1]=m.clearcoatRoughness??0;continue
  case 'evSpecular':{
   const f0=m.ior?((m.ior-1)/(m.ior+1))**2:.04
   if(m.specularColor)spec.copy(m.specularColor).multiplyScalar(f0*m.specularIntensity)
   else spec.setScalar(f0)
   spec.toArray(frame,w);continue
  }
  case 'mapTransform':{
   const tex=m.map??m.normalMap??m.roughnessMap
   if(tex?.matrixAutoUpdate)tex.updateMatrix()
   store(frame,w,tex?.matrix??noUV,12);continue
  }
  }
  if(!m.isShaderMaterial)switch(key){
   case 'diffuse':(m.color??color.setScalar(1)).toArray(frame,w);continue
   case 'emissive':color.copy(m.emissive??color.setScalar(0)).multiplyScalar(m.emissiveIntensity??0).toArray(frame,w);continue
   case 'fogDensity':frame[w]=scene.fog.density;continue
   case 'fogColor':scene.fog.color.toArray(frame,w);continue
  }
  const buf=f.type==='int'||f.type==='bool'||f.type.startsWith('ivec')?arena.ints:f.type.startsWith('u')?arena.uints:frame
  const val=custom[key]?.value??m[key]
  if(f.count)array(buf,w,val,f)
  else store(buf,w,val,f.stride)
 }
}
