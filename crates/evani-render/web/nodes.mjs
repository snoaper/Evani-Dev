import {Color,Vector2,Vector3 as V,Matrix3,Matrix4,Euler,Quaternion} from './math.mjs'
import {Sphere,Box3,Frustum} from './spatial.mjs'
import {Events,unique,BufferGeometry,BufferAttribute,InstancedBufferAttribute} from './buffers.mjs'
import {MeshBasicMaterial,PointsMaterial,LineBasicMaterial,SpriteMaterial} from './surfaces.mjs'
import {PlaneGeometry} from './primitives.mjs'

let nodeNumber=0
export class Layers{
 mask=1
 set(n){this.mask=1<<n} enable(n){this.mask|=1<<n} disable(n){this.mask&=~(1<<n)}
 toggle(n){this.mask^=1<<n} enableAll(){this.mask=-1} disableAll(){this.mask=0}
 test(other){return !!(this.mask&other.mask)} isEnabled(n){return !!(this.mask&(1<<n))}
}
const rotate=new Quaternion(),tmp=new Matrix4(),move=new V(),aim=new V(),size=new V()
const east=new V(1,0,0),up=new V(0,1,0),south=new V(0,0,1)
// A separate root loop lets the JS engine inline common leaf updates.
// Below the root, recurse directly to keep one call frame per level.
// Both loops honor overrides and changes to the child list during a visit.
function updateRootChildren(list,force){
 for(let i=0;i<list.length;i++)list[i].updateMatrixWorld(force)
}
export class Object3D extends Events{
 id=++nodeNumber;uuid=unique();type='Object3D';name='';parent=null;children=[]
 position=new V();scale=new V(1,1,1);up=new V(0,1,0);rotation=new Euler();quaternion=new Quaternion()
 matrix=new Matrix4();matrixWorld=new Matrix4();modelViewMatrix=new Matrix4();normalMatrix=new Matrix3()
 matrixAutoUpdate=true;matrixWorldAutoUpdate=true;matrixWorldNeedsUpdate=false
 visible=true;frustumCulled=true;layers=new Layers();renderOrder=0;castShadow=false;receiveShadow=false
 animations=[];userData={}
 constructor(){
  super()
  const e=this.rotation,q=this.quaternion
  e._onChange(()=>q.setFromEuler(e,false))
  q._onChange(()=>e.setFromQuaternion(q,e.order,false))
 }
 add(...nodes){
  for(const node of nodes){
   if(node===this)throw Error('Cannot parent a node to itself')
   node.removeFromParent();node.parent=this;node.matrixWorldNeedsUpdate=true;this.children.push(node)
   if(node.listeners)node.dispatchEvent({type:'added'})
  }
  return this
 }
 remove(...nodes){
  for(const node of nodes){
   const i=this.children.indexOf(node)
   if(i<0)continue
   this.children.splice(i,1);node.parent=null;node.matrixWorldNeedsUpdate=true
   if(node.listeners)node.dispatchEvent({type:'removed'})
  }
  return this
 }
 removeFromParent(){this.parent?.remove(this);return this}
 clear(){for(const node of this.children){node.parent=null;if(node.listeners)node.dispatchEvent({type:'removed'})}this.children.length=0;return this}
 attach(obj){
  this.updateWorldMatrix(true,false);obj.updateWorldMatrix(true,false)
  tmp.copy(this.matrixWorld).invert().multiply(obj.matrixWorld)
  tmp.decompose(obj.position,obj.quaternion,obj.scale)
  obj.matrix.copy(tmp);this.add(obj);obj.updateWorldMatrix(false,true)
  return this
 }
 getObjectByName(name){return this.getObjectByProperty('name',name)}
 getObjectByProperty(k,v){if(this[k]===v)return this;for(const child of this.children){const found=child.getObjectByProperty(k,v);if(found)return found}}
 traverse(fn){fn(this);for(const node of this.children)node.traverse(fn)}
 traverseVisible(fn){if(!this.visible)return;fn(this);for(const node of this.children)node.traverseVisible(fn)}
 updateMatrix(){
  this.matrix.compose(this.position,this.quaternion,this.scale)
  this.matrixWorldNeedsUpdate=true
  if(this.transformState)this.transformState[0]=NaN
 }
 // Opt-in local cache for callers that own the matrix. Automatic traversal
 // must honor updateMatrix overrides and overwrite direct matrix edits.
 refreshMatrix(){
  const p=this.position,q=this.quaternion,s=this.scale
  let a=this.transformState
  if(a&&a[0]===p.x&&a[1]===p.y&&a[2]===p.z&&a[3]===q.x&&a[4]===q.y&&a[5]===q.z&&a[6]===q.w&&a[7]===s.x&&a[8]===s.y&&a[9]===s.z)return
  a??=this.transformState=new Float64Array(10)
  a[0]=p.x;a[1]=p.y;a[2]=p.z;a[3]=q.x;a[4]=q.y;a[5]=q.z;a[6]=q.w;a[7]=s.x;a[8]=s.y;a[9]=s.z
  this.matrix.compose(p,q,s);this.matrixWorldNeedsUpdate=true
 }
 _place(){if(this.parent)this.matrixWorld.multiplyMatrices(this.parent.matrixWorld,this.matrix);else this.matrixWorld.copy(this.matrix);this.matrixWorldNeedsUpdate=false}
 updateMatrixWorld(force=false){
  if(this.matrixAutoUpdate)this.updateMatrix()
  if(force||this.matrixWorldNeedsUpdate){
   if(this.matrixWorldAutoUpdate)this._place()
   this.matrixWorldNeedsUpdate=false;force=true
  }
  const list=this.children
  if(list.length&&!this.parent)updateRootChildren(list,force)
  else for(let i=0;i<list.length;i++)list[i].updateMatrixWorld(force)
 }
 updateWorldMatrix(parents,children){
  if(parents&&this.parent)this.parent.updateWorldMatrix(true,false)
  if(this.matrixAutoUpdate)this.updateMatrix()
  if(this.matrixWorldAutoUpdate)this._place()
  if(children)for(const obj of this.children)obj.updateWorldMatrix(false,true)
 }
 localToWorld(p){this.updateWorldMatrix(true,false);return p.applyMatrix4(this.matrixWorld)}
 worldToLocal(p){this.updateWorldMatrix(true,false);return p.applyMatrix4(tmp.copy(this.matrixWorld).invert())}
 getWorldPosition(out){this.updateWorldMatrix(true,false);return out.setFromMatrixPosition(this.matrixWorld)}
 getWorldQuaternion(out){this.updateWorldMatrix(true,false);this.matrixWorld.decompose(move,out,size);return out}
 getWorldScale(out){this.updateWorldMatrix(true,false);this.matrixWorld.decompose(move,rotate,out);return out}
 getWorldDirection(out){this.updateWorldMatrix(true,false);return out.setFromMatrixColumn(this.matrixWorld,2).normalize()}
 applyMatrix4(m){
  if(this.matrixAutoUpdate)this.updateMatrix()
  this.matrix.premultiply(m).decompose(this.position,this.quaternion,this.scale)
  this.matrixWorldNeedsUpdate=true;return this
 }
 applyQuaternion(q){this.quaternion.premultiply(q);return this}
 setRotationFromMatrix(m){this.quaternion.setFromRotationMatrix(m);return this}
 setRotationFromAxisAngle(axis,t){this.quaternion.setFromAxisAngle(axis,t);return this}
 rotateOnAxis(axis,r){this.quaternion.multiply(rotate.setFromAxisAngle(axis,r));return this}
 rotateX(t){return this.rotateOnAxis(east,t)}
 rotateY(t){return this.rotateOnAxis(up,t)}
 rotateZ(t){return this.rotateOnAxis(south,t)}
 translateOnAxis(axis,d){this.position.addScaledVector(move.copy(axis).applyQuaternion(this.quaternion),d);return this}
 translateX(d){return this.translateOnAxis(east,d)} translateY(d){return this.translateOnAxis(up,d)} translateZ(d){return this.translateOnAxis(south,d)}
 lookAt(x,y,z){
  if(x?.isVector3)aim.copy(x);else aim.set(x,y,z)
  this.getWorldPosition(move)
  if(this.isCamera||this.isLight)tmp.lookAt(move,aim,this.up);else tmp.lookAt(aim,move,this.up)
  this.quaternion.setFromRotationMatrix(tmp)
  if(this.parent)this.quaternion.premultiply(rotate.setFromRotationMatrix(tmp.extractRotation(this.parent.matrixWorld)).invert())
 }
 onBeforeRender(){} onAfterRender(){} onBeforeShadow(){} onAfterShadow(){}
 intersectsFrustum(f){return f.intersectsObject(this)}
 copy(src,recursive=true){
  if(this.transformState)this.transformState[0]=NaN
  this.name=src.name;this.layers.mask=src.layers.mask;this.animations=src.animations.slice()
  this.userData=Object.keys(src.userData).length?JSON.parse(JSON.stringify(src.userData)):{}
  this.rotation.order=src.rotation.order
  for(const name of ['position','quaternion','scale','up','matrix','matrixWorld'])this[name].copy(src[name])
  for(const name of ['visible','castShadow','receiveShadow','matrixAutoUpdate','matrixWorldAutoUpdate','matrixWorldNeedsUpdate','frustumCulled','renderOrder'])this[name]=src[name]
  if(recursive)for(const child of src.children)this.add(child.clone())
  return this
 }
 clone(recursive=true){return new this.constructor().copy(this,recursive)}
}
Object3D.prototype.isObject3D=true
export class Group extends Object3D{type='Group'}
Group.prototype.isGroup=true
export class Scene extends Object3D{
 type='Scene';background=null;environment=null;environmentRotation=new Euler();environmentIntensity=1
 backgroundRotation=new Euler();backgroundIntensity=1;fog=null;overrideMaterial=null
}
Scene.prototype.isScene=true
export class Camera extends Object3D{
 type='Camera';matrixWorldInverse=new Matrix4();projectionMatrix=new Matrix4();projectionMatrixInverse=new Matrix4();zoom=1;view=null
 updateMatrixWorld(force){super.updateMatrixWorld(force);this.matrixWorldInverse.copy(this.matrixWorld).invert()}
 updateWorldMatrix(a,b){super.updateWorldMatrix(a,b);this.matrixWorldInverse.copy(this.matrixWorld).invert()}
 getWorldDirection(out){return super.getWorldDirection(out).negate()}
 setViewOffset(fullWidth,fullHeight,offsetX,offsetY,width,height){
  this.view={enabled:true,fullWidth,fullHeight,offsetX,offsetY,width,height}
  if(this.isPerspectiveCamera)this.aspect=fullWidth/fullHeight
  this.updateProjectionMatrix()
 }
 clearViewOffset(){if(this.view)this.view.enabled=false;this.updateProjectionMatrix()}
 _project(x,y,w,h){
  const v=this.view
  if(v?.enabled){
   x+=w*v.offsetX/v.fullWidth;y-=h*v.offsetY/v.fullHeight
   w*=v.width/v.fullWidth;h*=v.height/v.fullHeight
  }
  if(this.isPerspectiveCamera)this.projectionMatrix.makePerspective(x,x+w,y,y-h,this.near,this.far)
  else this.projectionMatrix.makeOrthographic(x,x+w,y,y-h,this.near,this.far)
  this.projectionMatrixInverse.copy(this.projectionMatrix).invert()
 }
 copy(cam,recursive){
  super.copy(cam,recursive)
  for(const k of ['zoom','aspect','fov','near','far','left','right','bottom','top','focus','filmGauge','filmOffset'])if(k in cam)this[k]=cam[k]
  for(const k of ['matrixWorldInverse','projectionMatrix','projectionMatrixInverse'])this[k].copy(cam[k])
  this.view=cam.view?{...cam.view}:null;return this
 }
}
Camera.prototype.isCamera=true
export class PerspectiveCamera extends Camera{
 constructor(fov=50,aspect=1,near=.1,far=2000){
  super();this.type='PerspectiveCamera';Object.assign(this,{fov,aspect,near,far,filmOffset:0,filmGauge:35,focus:10})
  this.updateProjectionMatrix()
 }
 updateProjectionMatrix(){
  const y=this.near*Math.tan(this.fov*Math.PI/360)/this.zoom,x=y*this.aspect
  this._project(-x+this.near*this.filmOffset/(this.filmGauge*Math.min(this.aspect,1)),y,x*2,y*2)
 }
}
PerspectiveCamera.prototype.isPerspectiveCamera=true
export class OrthographicCamera extends Camera{
 constructor(left=-1,right=1,top=1,bottom=-1,near=.1,far=2000){
  super();this.type='OrthographicCamera';Object.assign(this,{left,right,top,bottom,near,far});this.updateProjectionMatrix()
 }
 updateProjectionMatrix(){
  const w=(this.right-this.left)/this.zoom,h=(this.top-this.bottom)/this.zoom
  this._project((this.right+this.left-w)/2,(this.top+this.bottom+h)/2,w,h)
 }
}
OrthographicCamera.prototype.isOrthographicCamera=true

class Renderable extends Object3D{
 constructor(geometry,material){super();this.geometry=geometry;this.material=material}
 copy(src,recursive){
  super.copy(src,recursive);this.geometry=src.geometry;this.material=Array.isArray(src.material)?src.material.slice():src.material
  if(src.morphTargetInfluences){this.morphTargetInfluences=src.morphTargetInfluences.slice();this.morphTargetDictionary={...src.morphTargetDictionary}}
  return this
 }
}
export class Points extends Renderable{
 constructor(g=new BufferGeometry(),m=new PointsMaterial()){super(g,m);this.type='Points'}
}
Points.prototype.isPoints=true
export class LineSegments extends Renderable{
 constructor(g=new BufferGeometry(),m=new LineBasicMaterial()){super(g,m);this.type='LineSegments'}
}
LineSegments.prototype.isLineSegments=LineSegments.prototype.isLine=true
export class LineLoop extends LineSegments{type='LineLoop'}
LineLoop.prototype.isLineLoop=true
let square
export class Sprite extends Renderable{
 constructor(m=new SpriteMaterial()){super(square??=new PlaneGeometry(),m);this.type='Sprite';this.center=new Vector2(.5,.5)}
 intersectsFrustum(f){return f.intersectsSprite(this)}
 copy(src,recursive){super.copy(src,recursive);this.center.copy(src.center);return this}
}
Sprite.prototype.isSprite=true
const morphPoint=new V()
export class Mesh extends Renderable{
 constructor(g=new BufferGeometry(),m=new MeshBasicMaterial()){super(g,m);this.type='Mesh';this.updateMorphTargets()}
 updateMorphTargets(){
  const shapes=Object.values(this.geometry.morphAttributes??{})[0]
  if(!shapes)return
  this.morphTargetInfluences=shapes.map(()=>0)
  this.morphTargetDictionary=Object.fromEntries(shapes.map((a,i)=>[a.name||String(i),i]))
 }
 getVertexPosition(i,out){
  const g=this.geometry
  out.fromBufferAttribute(g.attributes.position,i)
  if(this.morphTargetInfluences&&g.morphAttributes.position){
   let total=0
   for(let j=0;j<this.morphTargetInfluences.length;j++){
    const weight=this.morphTargetInfluences[j]
    if(!weight)continue
    out.addScaledVector(morphPoint.fromBufferAttribute(g.morphAttributes.position[j],i),weight);total+=weight
   }
   if(!g.morphTargetsRelative)out.addScaledVector(morphPoint.fromBufferAttribute(g.attributes.position,i),-total)
  }
  return out
 }
 raycast(caster,hits){caster.surface(this,this.matrixWorld,hits)}
}
Mesh.prototype.isMesh=true

const instMat=new Matrix4(),instBox=new Box3(),instBall=new Sphere()
export class InstancedMesh extends Mesh{
 boundingBox=null;boundingSphere=null;instanceColor=null
 constructor(g,m,count=0){
  super(g,m);this.count=count
  this.instanceMatrix=new InstancedBufferAttribute(new Float32Array(count*16),16)
  const data=this.instanceMatrix.array
  for(let i=0;i<data.length;i+=16)data[i]=data[i+5]=data[i+10]=data[i+15]=1
 }
 setMatrixAt(i,m){m.toArray(this.instanceMatrix.array,i*16)}
 getMatrixAt(i,m){m.fromArray(this.instanceMatrix.array,i*16)}
 setColorAt(i,c){
  if(!this.instanceColor)this.instanceColor=new InstancedBufferAttribute(new Float32Array(this.instanceMatrix.count*3).fill(1),3)
  c.toArray(this.instanceColor.array,i*3)
 }
 getColorAt(i,c){c.fromArray(this.instanceColor.array,i*3)}
 computeBoundingBox(){
  const b=this.boundingBox??=new Box3()
  if(!this.geometry.boundingBox)this.geometry.computeBoundingBox()
  b.makeEmpty()
  for(let i=0;i<this.count;i++){
   this.getMatrixAt(i,instMat)
   b.union(instBox.copy(this.geometry.boundingBox).applyMatrix4(instMat))
  }
 }
 computeBoundingSphere(){
  const s=this.boundingSphere??=new Sphere()
  if(!this.geometry.boundingSphere)this.geometry.computeBoundingSphere()
  s.makeEmpty()
  if(this.getMatrixAt===matrixAt&&this.count>0){
   unionInstances(s,this.geometry.boundingSphere,this.instanceMatrix.array,this.count)
   return
  }
  for(let i=0;i<this.count;i++){
   this.getMatrixAt(i,instMat)
   s.union(instBall.copy(this.geometry.boundingSphere).applyMatrix4(instMat))
  }
 }
 copy(src,recursive){
  super.copy(src,recursive);this.count=src.count;this.instanceMatrix=src.instanceMatrix.clone()
  this.instanceColor=src.instanceColor?.clone()??null;this.boundingBox=src.boundingBox?.clone()??null
  this.boundingSphere=src.boundingSphere?.clone()??null;return this
 }
}
InstancedMesh.prototype.isInstancedMesh=true
const matrixAt=InstancedMesh.prototype.getMatrixAt

// Read the columns directly to avoid copying a Matrix4 per instance.
// Match Sphere.applyMatrix4's homogeneous divide and largest axis scale,
// then preserve the ordered unions used for culling and depth sorting.
function unionInstances(s,source,e,count){
 const {center:{x,y,z},radius}=source
 for(let j=0;j<count*16;j+=16){
  const ax=e[j],ay=e[j+1],az=e[j+2]
  const bx=e[j+4],by=e[j+5],bz=e[j+6]
  const cx=e[j+8],cy=e[j+9],cz=e[j+10]
  const k=1/(e[j+3]*x+e[j+7]*y+e[j+11]*z+e[j+15])
  instBall.center.set((ax*x+bx*y+cx*z+e[j+12])*k,(ay*x+by*y+cy*z+e[j+13])*k,(az*x+bz*y+cz*z+e[j+14])*k)
  instBall.radius=radius*Math.sqrt(Math.max(ax*ax+ay*ay+az*az,bx*bx+by*by+bz*bz,cx*cx+cy*cy+cz*cz))
  s.union(instBall)
 }
}
export class LOD extends Object3D{
 type='LOD';levels=[];autoUpdate=true
 addLevel(object,distance=0,hysteresis=0){this.levels.push({object,distance:Math.abs(distance),hysteresis});this.levels.sort((a,b)=>a.distance-b.distance);return this.add(object)}
 update(cam){
  const d=move.setFromMatrixPosition(cam.matrixWorld).distanceTo(aim.setFromMatrixPosition(this.matrixWorld))/cam.zoom
  let k=0
  for(let i=1;i<this.levels.length;i++){
   const l=this.levels[i]
   if(d<l.distance*(l.object.visible?1-l.hysteresis:1))break
   k=i
  }
  for(let i=0;i<this.levels.length;i++)this.levels[i].object.visible=k===i
 }
}
LOD.prototype.isLOD=true

// World-space geometry pages. The original source ranges remain writable
// (fracture, reconstruction, doors). GPU pages can use a compact indirect
// index stream while the collision code keeps stable parcel offsets.
const pv=new Matrix4(),pagesFrustum=new Frustum(),pageLocal=new Matrix4()
export class BatchedMesh extends Mesh{
 pages=[];visiblePages=[];_multiDrawCount=0;revision=0
 constructor(pageLimit,vertexLimit,indexLimit,material){
  super(new BufferGeometry(),material)
  Object.assign(this,{pageLimit,vertexLimit,indexLimit})
  this._multiDrawStarts=new Int32Array(pageLimit);this._multiDrawCounts=new Int32Array(pageLimit)
  this.geometry.setIndex(vertexLimit>65535?new Uint32Array(indexLimit):new Uint16Array(indexLimit))
 }
 addGeometry(g){
  const out=this.geometry,position=g.attributes.position
  const indexStart=this.nextIx||0,vertexStart=this.nextVertex||0,count=g.index?.count??position.count
  if(indexStart+count>this.indexLimit||vertexStart+position.count>this.vertexLimit||this.pages.length>=this.pageLimit)throw RangeError('Geometry page capacity exceeded')
  for(const [name,src] of Object.entries(g.attributes)){
   const size=src.itemSize,attr=out.attributes[name]??=new BufferAttribute(new src.array.constructor(this.vertexLimit*size),size,src.normalized)
   attr.array.set(src.array,vertexStart*size)
  }
  for(let i=0;i<count;i++)out.index.array[indexStart+i]=vertexStart+(g.index?g.index.array[i]:i)
  if(!g.boundingSphere)g.computeBoundingSphere()
  this.nextIx=indexStart+count;this.nextVertex=vertexStart+position.count
  this.pages.push({index:this.pages.length,start:indexStart,indexStart,vertexStart,count,limit:count,visible:true,sphere:g.boundingSphere.clone(),z:0})
  this.revision++
  return this.pages.length-1
 }
 addInstance(index){this.setVisibleAt(index,true);return index}
 getGeometryRangeAt(index){return this.pages[index]}
 setCustomSort(fn){this.customSort=fn;return this}
 setVisibleAt(i,v){const p=this.pages[i];if(p.visible!==v){p.visible=v;this.revision++}}
 getVisibleAt(i){return this.pages[i].visible}
 computeBoundingSphere(){
  const s=this.boundingSphere??=new Sphere()
  s.makeEmpty();for(const p of this.pages)s.union(p.sphere)
 }
 onBeforeRender(renderer,world,camera){
  if(renderer?.current?.pages?.has(this))return
  const list=this.visiblePages;list.length=0
  pageLocal.multiplyMatrices(camera.matrixWorldInverse,this.matrixWorld)
  pagesFrustum.setFromProjectionMatrix(pv.multiplyMatrices(camera.projectionMatrix,pageLocal))
  const e=pageLocal.elements
  for(const p of this.pages){
   if(!p.visible||!pagesFrustum.intersectsSphere(p.sphere))continue
   const c=p.sphere.center
   p.z=-(e[2]*c.x+e[6]*c.y+e[10]*c.z+e[14])
   p.count=p.limit;list.push(p)
  }
  this.customSort?.(list,camera)
  this._multiDrawCount=list.length
  for(let i=0;i<list.length;i++){
   this._multiDrawStarts[i]=list[i].start*this.geometry.index.array.BYTES_PER_ELEMENT
   this._multiDrawCounts[i]=list[i].count
  }
 }
 onBeforeShadow(renderer,obj,eye,cam){this.onBeforeRender(renderer,obj,cam)}
}
BatchedMesh.prototype.isBatchedMesh=true

export class FogExp2{
 constructor(color,density=.00025){this.color=new Color(color);this.density=density;this.isFogExp2=true}
 clone(){return new FogExp2(this.color,this.density)}
}
class Light extends Object3D{
 constructor(color=0xffffff,intensity=1){super();this.color=new Color(color);this.intensity=intensity}
 copy(o,deep){
  super.copy(o,deep);this.color.copy(o.color);this.intensity=o.intensity
  for(const key of ['distance','decay','angle','penumbra'])if(key in o)this[key]=o[key]
  if(o.groundColor)this.groundColor.copy(o.groundColor)
  if(o.target)this.target=o.target.clone()
  return this
 }
}
Light.prototype.isLight=true
class Shadow{
 mapSize=new Vector2(512,512);autoUpdate=true;needsUpdate=false;intensity=1;bias=0;normalBias=0;radius=1;map=null
 constructor(camera=new OrthographicCamera(-5,5,5,-5,.5,500),cascades=1){
  this.camera=camera;this.cameras=[camera];this.matrices=[new Matrix4()]
  if(cascades===2){this.cameras.push(camera.clone());this.matrices.push(new Matrix4())}
  this.matrix=this.matrices[0]
 }
 getCamera(i){return this.cameras[i]}
 getMatrix(i){return this.matrices[i]}
 dispose(){this.map?.dispose();this.map=null}
}
export class DirectionalLight extends Light{
 constructor(color,intensity){super(color,intensity);this.type='DirectionalLight';this.position.y=1;this.target=new Object3D();this.shadow=new Shadow()}
}
DirectionalLight.prototype.isDirectionalLight=true
export class SunLight extends Light{
 constructor(color,intensity){super(color,intensity);this.type='SunLight';this.position.y=1;this.target=new Object3D();this.shadow=new Shadow(new OrthographicCamera(),2)}
}
SunLight.prototype.isSunLight=true
export class AmbientLight extends Light{type='AmbientLight'}
AmbientLight.prototype.isAmbientLight=true
export class HemisphereLight extends Light{
 constructor(sky,ground,intensity){super(sky,intensity);this.groundColor=new Color(ground);this.position.y=1;this.type='HemisphereLight'}
}
HemisphereLight.prototype.isHemisphereLight=true
export class PointLight extends Light{
 constructor(color,intensity,distance=0,decay=2){
  super(color,intensity);this.type='PointLight';this.distance=distance;this.decay=decay
  this.shadow=new Shadow(new PerspectiveCamera(90,1,.5,500))
 }
}
PointLight.prototype.isPointLight=true
export class SpotLight extends Light{
 constructor(color,intensity,distance=0,angle=Math.PI/3,penumbra=0,decay=2){
  super(color,intensity);this.type='SpotLight';Object.assign(this,{distance,angle,penumbra,decay})
  this.position.y=1;this.target=new Object3D();this.shadow=new Shadow(new PerspectiveCamera(50,1,.5,500))
 }
}
SpotLight.prototype.isSpotLight=true
