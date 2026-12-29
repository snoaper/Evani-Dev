import {Matrix4,Matrix3,Vector3 as V,Color} from './math.mjs'
import {Frustum} from './spatial.mjs'
import {maxLamps,hemiLimit} from './shading.mjs'
import {ensureShadowTarget,fitShadow} from './shadow-views.mjs'
export {beginShadowPass} from './shadow-views.mjs'

// A view's lighting is shared by opaque, cutout and transparent passes.
// The optional projection fills the last 64 bytes of the aligned header.
export const lightBytes=4*(48+24+32+maxLamps*16+8+16)
export class Lights{
 // Base specialization on light types, even when a local lamp has
 // zero intensity. Dimming a light should only update the uniforms.
 sunOnly=true
 state={shadowsArray:[]};direct=[];points=[];spots=[];hemis=[];ambient=[]
 revision=0;templates=new WeakMap()
 // Compact view values used by materials with their own lighting model.
 // They can address the same sun in a vertex or fragment program.
 sunAxis=new V(0,1,0);sunColor=new Color(0);hemiAxis=new V(0,1,0)
 sky=new Color(0);ground=new Color(0);rotation=new Matrix3();shadow=null
 init(){
  this.sunOnly=true;this.shadow=null
  this.direct.length=this.points.length=this.spots.length=this.hemis.length=this.ambient.length=this.state.shadowsArray.length=0
 }
 pushLight(light){
  if(light.isSunLight||light.isDirectionalLight){
   // The atlas belongs to the first caster in traversal order.
   if(light.castShadow&&!this.direct[0]?.castShadow)this.direct.unshift(light)
   else this.direct.push(light)
  }else{
   this.sunOnly=false
   if(light.isHemisphereLight)this.hemis.push(light)
   else if(light.isAmbientLight)this.ambient.push(light)
   else if(light.intensity>0){
    if(light.isSpotLight)this.spots.push(light)
    else if(light.isPointLight)this.points.push(light)
   }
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
 if(s.getViewportCount&&s.updateMatrices)return fitShadow(light,camera,limit)
 const count=s.cameras.length
 const width=Math.min(Math.floor(limit/count),s.mapSize.x),height=Math.min(limit,s.mapSize.y)
 ensureShadowTarget(s,width*count,height)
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
// A lamp's last vec4 uses only x (spot penumbra). Store additional
// horizons in yzw and reserve the last four triples for exact diffuse
// coefficients. Neither path displaces any of the 64 local lights.
const sky=new Color(),ground=new Color(),delta=new V()
const mean=new V(),alongX=new V(),alongY=new V(),alongZ=new V()
function multipleHemispheres(out,start,lights,view){
 const {hemis}=lights,tail=start+104+13
 // Authored one-horizon shaders keep their combined colour pair. The
 // shared light block below also carries each independently oriented sky.
 lights.sky.copy(upper);lights.ground.copy(lower)
 mean.set(upper.r,upper.g,upper.b)
 alongX.setScalar(0);alongY.setScalar(0);alongZ.setScalar(0)
 let count=0
 for(const h of hemis){
  if(!h.intensity)continue
  sky.copy(h.color).multiplyScalar(h.intensity)
  ground.copy(h.groundColor).multiplyScalar(h.intensity)
  if(!(sky.r||sky.g||sky.b||ground.r||ground.g||ground.b))continue
  lights.sky.add(sky);lights.ground.add(ground)
  const axis=direction(h).transformDirection(view)
  if(!count){
   axis.toArray(out,start+60)
   upper.add(sky);lower.add(ground)
  }else if(count<hemiLimit){
   const i=tail+48*(count-1)
   axis.toArray(out,i);sky.toArray(out,i+16);ground.toArray(out,i+32)
  }
  // mix(ground,sky,.5+.5*dot(axis,n)) is affine in the surface normal.
  mean.x+=.5*(sky.r+ground.r);mean.y+=.5*(sky.g+ground.g);mean.z+=.5*(sky.b+ground.b)
  delta.set(sky.r-ground.r,sky.g-ground.g,sky.b-ground.b).multiplyScalar(.5)
  alongX.addScaledVector(delta,axis.x);alongY.addScaledVector(delta,axis.y);alongZ.addScaledVector(delta,axis.z)
  count++
 }
 if(!count)ray.set(0,1,0).transformDirection(view).toArray(out,start+60)
 const i=tail+16*(maxLamps-4)
 mean.toArray(out,i);alongX.toArray(out,i+16);alongY.toArray(out,i+32);alongZ.toArray(out,i+48)
 return count||+!!(upper.r||upper.g||upper.b)
}
export function writeLights(out,start,lights,cam,scene,shadowEnabled,viewport=null){
 lights.revision++
 const {direct,points,spots,hemis}=lights,view=cam.matrixWorldInverse,s=direct[0]?.shadow
 const shadow=shadowEnabled&&direct[0]?.castShadow&&s?.map
 lights.shadow=shadow?s:null
 if(shadow){
  tmp.multiplyMatrices(s.matrices[0],cam.matrixWorld).toArray(out,start)
  tmp.multiplyMatrices(s.matrices[1]??s.matrices[0],cam.matrixWorld).toArray(out,start+16)
  out[start+48]=s.bias;out[start+49]=s.normalBias
  out[start+50]=s.radius;out[start+51]=s.intensity
  out[start+52]=1/s.cameras.length;out[start+53]=1/Math.max(1,s.map.width);out[start+54]=1/Math.max(1,s.map.height)
 }else out.fill(0,start+48,start+55)
 if(scene.environmentRotation)tmp.makeRotationFromEuler(scene.environmentRotation).transpose()
 else tmp.identity()
 lights.rotation.setFromMatrix4(tmp)
 tmp.multiply(cam.matrixWorld).toArray(out,start+32)
 const count=Math.min(maxLamps,points.length),cones=Math.min(maxLamps-count,spots.length),suns=Math.min(4,direct.length)
 out[start+56]=count;out[start+57]=cones;out[start+58]=suns;out[start+59]=+!!direct[0]?.isSunLight
 const k=start+104+maxLamps*16,proj=cam.projectionMatrix.elements
 out[k]=proj[0];out[k+1]=proj[5];out[k+2]=proj[8];out[k+3]=proj[9]
 out[k+4]=viewport?.width||1;out[k+5]=viewport?.height||1
 out[k+6]=Math.ceil(out[k+4]/16)
 // Zero bypasses masks, one uses XY alone, otherwise store the depth base plus one.
 out[k+7]=viewport?.tiled?(viewport.depthBins?1+out[k+6]+Math.ceil(out[k+5]/16):1):0
 viewport?.sharedProjection?.toArray(out,k+8)
 // A constant environment adds the same irradiance to sky and ground.
 upper.setScalar(0)
 if(lights.ambient?.length)for(const a of lights.ambient)upper.add(color.copy(a.color).multiplyScalar(a.intensity))
 lower.copy(upper)
 if(hemis.length>1)out[start+63]=multipleHemispheres(out,start,lights,view)
 else{
  const h=hemis[0]
  if(h){
   direction(h)
   upper.add(color.copy(h.color).multiplyScalar(h.intensity))
   lower.add(color.copy(h.groundColor).multiplyScalar(h.intensity))
  }else ray.set(0,1,0)
  ray.transformDirection(view).toArray(out,start+60)
  lights.sky.copy(upper);lights.ground.copy(lower)
  out[start+63]=+!!(upper.r||upper.g||upper.b||lower.r||lower.g||lower.b)
 }
 upper.toArray(out,start+64);lower.toArray(out,start+68)
 lights.hemiAxis.copy(ray)
 out[start+67]=scene.environment?scene.environmentIntensity??1:0
 if(!suns){lights.sunAxis.set(0,1,0);lights.sunColor.setScalar(0)}
 out[start+71]=+!!cam.isOrthographicCamera
 for(let i=0;i<suns;i++){
  direction(direct[i]).transformDirection(view).toArray(out,start+72+8*i)
  color.copy(direct[i].color).multiplyScalar(direct[i].intensity).toArray(out,start+76+8*i)
  if(i===0){lights.sunAxis.copy(ray);lights.sunColor.copy(color)}
 }
 for(let i=0;i<count;i++)lamp(out,start+104+i*16,points[i],view)
 for(let i=0;i<cones;i++)lamp(out,start+104+(count+i)*16,spots[i],view)
}
const eyePos=new V(),up=new V(0,1,0),black=new Color(0),noUV=new Matrix3(),identity=new Matrix4(),rotation=new Matrix3()
function store(buf,w,v,n){
 if(v==null){buf.fill(0,w,w+(n===9?12:n));return}
 if(n===1){buf[w]=Number(v);return}
 if(n===9||n===12){
  const e=v.elements??v
  for(let i=0;i<3;i++){buf[w+4*i]=e[3*i];buf[w+4*i+1]=e[3*i+1];buf[w+4*i+2]=e[3*i+2]}
 }else if(v.toArray)v.toArray(buf,w)
 else if(typeof v.length==='number')for(let i=0;i<n;i++)buf[w+i]=v[i]??0
}
function array(buf,w,v,f){
 if(!v){buf.fill(0,w,w+f.stride*f.count);return}
 const a=f.components
 if(typeof v[0]==='number'){
  if(a===f.stride&&v.length===a*f.count){buf.set(v,w);return}
  for(let j=0;j<f.count;j++){
   const base=w+f.stride*j
   for(let i=0;i<a;i++)buf[base+i+(a===9?Math.floor(i/3):0)]=v[j*a+i]??0
  }
 }else if(a===4){
  for(let j=0;j<f.count;j++,w+=f.stride){
   const q=v[j]
   if(q?.isVector4){buf[w]=q.x;buf[w+1]=q.y;buf[w+2]=q.z;buf[w+3]=q.w}
   else store(buf,w,q,4)
  }
 }else if(a===3){
  for(let j=0;j<f.count;j++,w+=f.stride){
   const q=v[j]
   if(q?.isVector3){buf[w]=q.x;buf[w+1]=q.y;buf[w+2]=q.z}
   else store(buf,w,q,3)
  }
 }else for(let j=0;j<f.count;j++)store(buf,w+j*f.stride,v[j],a)
}
// Resolve parameter names and scalar representations once at link time.
// This is data only: no generated JavaScript or dynamic code evaluation.
const op=Object.freeze({
 modelViewMatrix:1, modelMatrix:2, viewMatrix:3, projectionMatrix:4,
 normalMatrix:5, cameraPosition:6, isOrthographic:7, evViewport:8,
 toneMappingExposure:9, evClip:10, evPoint:11, evCenter:12,
 evRotation:13, evBones:14, evWeights:15, evBind:16,
 evBindInv:17, evReceives:18, evCoat:19, evSpecular:20,
 mapTransform:21, diffuse:22, emissive:23, fogDensity:24,
 fogColor:25, bindMatrix:16, bindMatrixInverse:17,
 sunShadowMatrix:26, sunShadowCascade:27, receiveShadow:28,
 evSunDirection:29, evSunColor:30, evHemisphereAxis:31,
 evSkyColor:32, evGroundColor:33, evShadowParams:34,
 envMapRotation:35, alphaMapTransform:37,
 normalMapTransform:38, normalScale:39
})
// Direct property reads for common scalar parameters. An authored array,
// integer or vector using the same name still needs the general writer.
const materialFloat=Object.freeze({
 opacity:40,roughness:41,metalness:42,envMapIntensity:43,aoMapIntensity:44,alphaTest:45
})
const layouts=new WeakMap()
// Shadow and colour draws of one view must use the same pose. Two surfaces
// can share a skeleton and have independent counters. A rig does not own
// its renderer or keep its device alive.
const uploadedPoses=new WeakMap()
function updatePose(rig,renderer,number){
 let seen=uploadedPoses.get(renderer)
 if(!seen)uploadedPoses.set(renderer,seen=new WeakMap())
 if(number!==undefined&&seen.get(rig)===number)return
 rig.update()
 seen.set(rig,number)
}
function drawLayout(pack){
 const fields=pack.fields.map(f=>{
  const t=f.type??''
  const components=t==='mat3'?9:t==='mat4'?16:/vec[234]$/.test(t)?Number(t.at(-1)):1
  const scalar=t==='int'||t==='bool'||t.startsWith('ivec')?1:t.startsWith('u')?2:0
  const kind=f.uvMap?op.mapTransform:op[f.name]||(t==='float'&&!f.count&&materialFloat[f.name])||0
  return {name:f.name,offset:f.offset,stride:f.stride,count:f.count,uvMap:f.uvMap,components,kind,scalar}
 })
 const simple=fields.length===2&&fields[0].kind===op.modelViewMatrix&&fields[1].kind===op.projectionMatrix
 const result={fields,simple,probe:fields.some(f=>f.kind===op.envMapRotation),
  // Only authored layers and the explicit tangent path use this transform.
  // Stock derivative shaders already invert normalScale on the back side.
  signedNormal:fields.some(f=>f.kind===op.normalMapTransform)}
 layouts.set(pack,result)
 return result
}
function mat4(buf,w,m){
 const e=m.elements
 for(let j=0;j<16;j++)buf[w+j]=e[j]
}
function rgb(buf,w,c){
 buf[w]=c.r;buf[w+1]=c.g;buf[w+2]=c.b
}
// Opt-in cells that stay constant for one camera render can be packed
// alongside the light and camera data once for each material layout.
// Verify cell identity on every draw so object-specific overrides remain live.
const viewKinds=new Set([op.viewMatrix,op.projectionMatrix,op.cameraPosition,
 op.isOrthographic,op.evViewport,op.evClip,op.sunShadowMatrix,op.sunShadowCascade,
 op.evSunDirection,op.evSunColor,op.evHemisphereAxis,op.evSkyColor,
 op.evGroundColor,op.evShadowParams])
function viewTemplate(plan,source){
 const common=[],live=[],cells=[]
 for(const f of plan.fields){
  if(viewKinds.has(f.kind))common.push(f)
  else if(!f.kind&&source[f.name]){
   cells.push({name:f.name,ref:source[f.name]})
   common.push(f)
  }else live.push(f)
 }
 if(!cells.length&&!common.some(f=>f.kind===op.sunShadowMatrix))return {source}
 // A palette can occupy several KiB between the shared camera data and
 // scalar uniforms. Skip it so only the live pose writes those bytes.
 const bones=live.find(f=>f.kind===op.evBones)
 const split=bones?.offset??Infinity,gap=bones?bones.stride*bones.count:0
 let words=0
 for(let i=0;i<common.length;i++){
  let f=common[i]
  if(f.offset>=split){f={...f,offset:f.offset-gap};common[i]=f}
  words=Math.max(words,f.offset+f.stride*(f.count||1))
 }
 const floats=new Float32Array(words),data=floats.buffer
 const tail=words>split?floats.subarray(split):null,head=tail?floats.subarray(0,split):floats
 return {source,common,live,cells,head,tail,after:split+gap,revision:-1,floats,ints:new Int32Array(data),uints:new Uint32Array(data)}
}
function matches(cells,custom){
 for(let i=0;i<cells.length;i++)if(custom[cells[i].name]!==cells[i].ref)return false
 return true
}
function radiance(buf,w,c,intensity){
 buf[w]=c.r*intensity;buf[w+1]=c.g*intensity;buf[w+2]=c.b*intensity
}
export function writeDraw(arena,address,pack,custom,o,m,v,renderer){
 const frame=arena.floats,cam=v.eye,lights=v.lights
 const plan=layouts.get(pack)??drawLayout(pack),fields=plan.fields
 if(plan.simple){
  mat4(frame,address+fields[0].offset,o.modelViewMatrix)
  mat4(frame,address+fields[1].offset,cam.projectionMatrix)
  return
 }
 const source=renderer?.options?.viewUniforms
 // Array-camera eyes can share one light revision but use independent
 // projections and camera positions.
 if(source&&lights?.templates&&!v.camera?.isArrayCamera){
  let row=lights.templates.get(pack)
  if(row?.source!==source)lights.templates.set(pack,row=viewTemplate(plan,source))
  if(row.cells&&matches(row.cells,custom)){
   if(row.revision!==lights.revision){
    writeFields(row,0,row.common,plan,custom,o,m,v,renderer)
    row.revision=lights.revision
   }
   frame.set(row.head,address)
   if(row.tail)frame.set(row.tail,address+row.after)
   return writeFields(arena,address,row.live,plan,custom,o,m,v,renderer)
  }
 }
 writeFields(arena,address,fields,plan,custom,o,m,v,renderer)
}
function writeFields(arena,address,fields,plan,custom,o,m,v,renderer){
 const frame=arena.floats,cam=v.eye,scene=v.world,lights=v.lights
 for(let i=0;i<fields.length;i++){
  const f=fields[i],w=address+f.offset
  switch(f.kind){
  case op.modelViewMatrix:mat4(frame,w,o.modelViewMatrix);continue
  case op.modelMatrix:mat4(frame,w,o.matrixWorld);continue
  case op.viewMatrix:mat4(frame,w,cam.matrixWorldInverse);continue
  case op.projectionMatrix:mat4(frame,w,cam.projectionMatrix);continue
  case op.normalMatrix:store(frame,w,o.normalMatrix,12);continue
  case op.cameraPosition:eyePos.setFromMatrixPosition(cam.matrixWorld).toArray(frame,w);continue
  case op.isOrthographic:arena.ints[w]=+!!cam.isOrthographicCamera;continue
  case op.evViewport:frame[w]=v.width;frame[w+1]=v.height;continue
  case op.toneMappingExposure:frame[w]=renderer.toneMappingExposure;continue
  case op.evClip:{
   const clip=v.plane;clip.normal.toArray(frame,w);frame[w+3]=clip.constant;continue
  }
  case op.evPoint:frame[w]=m.size*renderer.pixelRatio;frame[w+1]=+m.sizeAttenuation;continue
  case op.evCenter:o.center.toArray(frame,w);continue
  case op.evRotation:frame[w]=m.rotation;continue
  case op.evBones:{
   const rig=o.skeleton
   updatePose(rig,renderer,v.drawNumber)
   // A texture-backed palette can include extra texels after the last
   // joint. Never let those overwrite the following draw parameters.
   const data=rig.boneMatrices,words=f.count*16
   if(data.length<=words){
    frame.set(data,w)
    if(data.length<words)frame.fill(0,w+data.length,w+words)
   }else{
    if((rig.bones?.length||data.length/16)>f.count)throw RangeError('Skeleton exceeds its shader palette')
    for(let i=0;i<words;i++)frame[w+i]=data[i]
   }
   continue
  }
  case op.evWeights:for(let j=0;j<4;j++)frame[w+j]=o.morphTargetInfluences[j]||0;continue
  case op.evBind:(o.bindMatrix??identity).toArray(frame,w);continue
  case op.evBindInv:(o.bindMatrixInverse??identity).toArray(frame,w);continue
  case op.evReceives:frame[w]=+o.receiveShadow;continue
  case op.receiveShadow:arena.ints[w]=+!!o.receiveShadow;continue
  case op.sunShadowMatrix:array(frame,w,lights?.shadow?.matrices,f);continue
  case op.sunShadowCascade:array(frame,w,lights?.shadow?.cascadeData??lights?.shadow?._cascadeData,f);continue
  case op.evSunDirection:(lights?.sunAxis??up).toArray(frame,w);continue
  case op.evSunColor:rgb(frame,w,lights?.sunColor??black);continue
  case op.evHemisphereAxis:(lights?.hemiAxis??up).toArray(frame,w);continue
  case op.evSkyColor:rgb(frame,w,lights?.sky??black);continue
  case op.evGroundColor:rgb(frame,w,lights?.ground??black);continue
  case op.evShadowParams:{
   const s=lights?.shadow
   if(s){frame[w]=s.bias;frame[w+1]=s.normalBias;frame[w+2]=s.radius;frame[w+3]=s.intensity}
   else frame.fill(0,w,w+4)
   continue
  }
  case op.envMapRotation:{
   const rot=m.envMap&&m.envMapRotation?rotation.setFromMatrix4(tmp.makeRotationFromEuler(m.envMapRotation)).transpose():lights?.rotation
   store(frame,w,rot??noUV,12);continue
  }
  case materialFloat.envMapIntensity:
   // A world-space probe already supplies its entire intensity, including
   // authored shaders. The built-in view-space shader multiplies two factors.
   if(plan.probe&&!m.envMap){frame[w]=scene?.environment?scene.environmentIntensity??1:0;continue}
   if(m.isShaderMaterial)break
   frame[w]=Number(custom.envMapIntensity?.value??m.envMapIntensity??0);continue
  case op.evCoat:frame[w]=m.clearcoat??0;frame[w+1]=m.clearcoatRoughness??0;continue
  case op.evSpecular:{
   const f0=m.ior?((m.ior-1)/(m.ior+1))**2:.04
   if(m.specularColor)radiance(frame,w,m.specularColor,f0*m.specularIntensity)
   else frame[w]=frame[w+1]=frame[w+2]=f0
   continue
  }
  case op.normalScale:
   // The back-side vertex stage has reversed the normal and kept the
   // authored tangent axes. Reverse both perturbations without mutating
   // the material shared by front and back draws.
   if(!plan.signedNormal||m.side!==1||!m.normalMap||m.isShaderMaterial||custom.normalScale)break
   store(frame,w,m.normalScale,2)
   frame[w]=-frame[w];frame[w+1]=-frame[w+1];continue
  case op.normalMapTransform:
   if(!m.normalMap||m.isShaderMaterial||custom.normalMapTransform)break
   if(m.normalMap.matrixAutoUpdate)m.normalMap.updateMatrix()
   store(frame,w,m.normalMap.matrix??noUV,12);continue
  case op.alphaMapTransform:
  case op.mapTransform:{
   const tex=f.uvMap?m[f.uvMap]:f.kind===op.alphaMapTransform?m.alphaMap:m.map??m.normalMap??m.roughnessMap
   if(tex?.matrixAutoUpdate)tex.updateMatrix()
   store(frame,w,tex?.matrix??noUV,12);continue
  }
  }
  if(!m.isShaderMaterial)switch(f.kind){
   case materialFloat.opacity:frame[w]=Number(custom.opacity?.value??m.opacity??0);continue
   case materialFloat.roughness:frame[w]=Number(custom.roughness?.value??m.roughness??0);continue
   case materialFloat.metalness:frame[w]=Number(custom.metalness?.value??m.metalness??0);continue
   case materialFloat.aoMapIntensity:frame[w]=Number(custom.aoMapIntensity?.value??m.aoMapIntensity??0);continue
   case materialFloat.alphaTest:frame[w]=Number(custom.alphaTest?.value??m.alphaTest??0);continue
   case op.diffuse:rgb(frame,w,m.color??color.setScalar(1));continue
   case op.emissive:radiance(frame,w,m.emissive??color.setScalar(0),m.emissiveIntensity??0);continue
   case op.fogDensity:frame[w]=scene.fog.density;continue
   case op.fogColor:rgb(frame,w,scene.fog.color);continue
  }
  const buf=f.scalar===1?arena.ints:f.scalar===2?arena.uints:frame
  const val=custom[f.name]?.value??m[f.name]
  if(f.count)array(buf,w,val,f)
  else if(f.stride===1)buf[w]=Number(val??0)
  else store(buf,w,val,f.stride)
 }
}
