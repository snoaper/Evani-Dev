import {Matrix4,Matrix3,Vector3 as V} from './math.mjs'
import {Sphere,Box3} from './spatial.mjs'

let seq=0
export function unique(){return 'evani-'+(++seq).toString(36)}
export class Events{
 addEventListener(name,fn){const t=this.listeners??=new Map();if(!t.has(name))t.set(name,new Set());t.get(name).add(fn)}
 removeEventListener(name,fn){this.listeners?.get(name)?.delete(fn)}
 hasEventListener(name,fn){return !!this.listeners?.get(name)?.has(fn)}
 dispatchEvent(event){
  const handlers=this.listeners?.get(event.type)
  if(handlers?.size){event.target=this;for(const fn of [...handlers])fn.call(this,event);event.target=null}
 }
 dispose(){this.dispatchEvent({type:'dispose'})}
}
export const StaticDrawUsage=35044,DynamicDrawUsage=35048
function magnitude(a){return a instanceof Uint8Array?255:a instanceof Int8Array?127:a instanceof Uint16Array?65535:a instanceof Int16Array?32767:a instanceof Uint32Array?4294967295:1}
class Stream extends Events{
 version=0;updateRanges=[];usage=StaticDrawUsage
 set needsUpdate(value){if(value)this.version++}
 setUsage(mode){this.usage=mode;return this}
 addUpdateRange(start,count){this.updateRanges.push({start,count})}
 clearUpdateRanges(){this.updateRanges.length=0}
 set(data,start=0){this.array.set(data,start);return this}
 onUpload(fn){this.onUploadCallback=fn;return this}
}
const pos=new V()
class Channels extends Stream{
 init(size,normalized,a){this.itemSize=size;this.normalized=!!normalized;this._scale=normalized?magnitude(a):1;this.name=''}
 getComponent(i,j){
  const x=this.array[i*this.stride+this.offset+j]
  return this.normalized?Math.max(-1,x/this._scale):x
 }
 getX(i){return this.getComponent(i,0)}
 getY(i){return this.getComponent(i,1)}
 getZ(i){return this.getComponent(i,2)}
 getW(i){return this.getComponent(i,3)}
 setComponent(i,j,x){
  this.array[i*this.stride+this.offset+j]=this.normalized?Math.round(x*this._scale):x
  return this
 }
 setX(i,x){return this.setComponent(i,0,x)}
 setY(i,x){return this.setComponent(i,1,x)}
 setZ(i,x){return this.setComponent(i,2,x)}
 setW(i,x){return this.setComponent(i,3,x)}
 setXY(i,x,y){return this.setX(i,x).setY(i,y)}
 setXYZ(i,x,y,z){return this.setXY(i,x,y).setZ(i,z)}
 setXYZW(i,x,y,z,w){return this.setXYZ(i,x,y,z).setW(i,w)}
 copyAt(i,a,j){for(let k=0;k<this.itemSize;k++)this.setComponent(i,k,a.getComponent(j,k));return this}
 copyArray(a){this.array.set(a);return this}
 transform(m,method){
  for(let i=0;i<this.count;i++){
   pos.fromBufferAttribute(this,i)[method](m);this.setXYZ(i,pos.x,pos.y,pos.z)
  }
  return this
 }
 applyMatrix4(m){return this.transform(m,'applyMatrix4')}
 applyNormalMatrix(m){return this.transform(m,'applyNormalMatrix')}
 transformDirection(m){return this.transform(m,'transformDirection')}
}
export class BufferAttribute extends Channels{
 constructor(data,size,normalized=false){
  super()
  this.init(size,normalized,data);this.array=data;this.count=data.length/size;this.offset=0;this.stride=size
 }
 clone(){
  const out=new this.constructor(this.array.slice(),this.itemSize,this.normalized)
  out.name=this.name;out.usage=this.usage;out.gpuType=this.gpuType
  if(this.meshPerAttribute)out.meshPerAttribute=this.meshPerAttribute
  return out
 }
}
BufferAttribute.prototype.isBufferAttribute=true
const typed=C=>class extends BufferAttribute{constructor(a,n,k){super(new C(a),n,k)}}
export class Float32BufferAttribute extends typed(Float32Array){}
export class Uint16BufferAttribute extends typed(Uint16Array){}
export class Uint32BufferAttribute extends typed(Uint32Array){}
export class Uint8BufferAttribute extends typed(Uint8Array){}
export class Int8BufferAttribute extends typed(Int8Array){}
export class Int16BufferAttribute extends typed(Int16Array){}
export class InstancedBufferAttribute extends BufferAttribute{
 constructor(a,n,k=false,repeat=1){super(a,n,k);this.meshPerAttribute=repeat}
}
InstancedBufferAttribute.prototype.isInstancedBufferAttribute=true
export class InterleavedBuffer extends Stream{
 constructor(a,stride){super();this.uuid=unique();this.array=a;this.stride=stride;this.count=a.length/stride}
 clone(){return new this.constructor(this.array.slice(),this.stride,this.meshPerAttribute).setUsage(this.usage)}
}
InterleavedBuffer.prototype.isInterleavedBuffer=true
export class InstancedInterleavedBuffer extends InterleavedBuffer{
 constructor(a,stride,repeat=1){super(a,stride);this.meshPerAttribute=repeat}
}
InstancedInterleavedBuffer.prototype.isInstancedInterleavedBuffer=true
export class InterleavedBufferAttribute extends Channels{
 constructor(buffer,size,offset,normalized=false){
  super();this.init(size,normalized,buffer.array);this.data=buffer;this.offset=offset
 }
 get count(){return this.data.count} get array(){return this.data.array} get stride(){return this.data.stride}
 set needsUpdate(v){this.data.needsUpdate=v}
 clone(streams){
  if(!streams)return flatten(this)
  if(!streams.has(this.data))streams.set(this.data,this.data.clone())
  return new InterleavedBufferAttribute(streams.get(this.data),this.itemSize,this.offset,this.normalized)
 }
}
InterleavedBufferAttribute.prototype.isInterleavedBufferAttribute=true
function flatten(a,indices){
 const n=a.itemSize,count=indices?indices.length:a.count,src=a.array
 const array=new src.constructor(count*n)
 for(let i=0;i<count;i++){
  const start=(indices?indices[i]:i)*a.stride+a.offset
  for(let j=0;j<n;j++)array[i*n+j]=src[start+j]
 }
 return new BufferAttribute(array,n,a.normalized)
}

const local=new Matrix4(),normal=new Matrix3(),box=new Box3(),center=new V()
const x=new V(),y=new V(),z=new V(),acc=new V()
let geometryNumber=0
function indexFor(indices){
 if(!indices||indices.isBufferAttribute)return indices
 const a=ArrayBuffer.isView(indices)?indices:indices.some(v=>v>=65535)?new Uint32Array(indices):new Uint16Array(indices)
 return new BufferAttribute(a,1)
}
export class BufferGeometry extends Events{
 id=++geometryNumber;uuid=unique();type='BufferGeometry';name=''
 layoutVersion=0
 attributes={};index=null;groups=[];morphAttributes={};morphTargetsRelative=false
 drawRange={start:0,count:Infinity};boundingBox=null;boundingSphere=null;userData={}
 getIndex(){return this.index}
 setIndex(a){this.index=indexFor(a);return this}
 getAttribute(name){return this.attributes[name]}
 hasAttribute(name){return this.attributes[name]!==undefined}
 setAttribute(name,a){if(this.attributes[name]!==a)this.layoutVersion++;this.attributes[name]=a;return this}
 deleteAttribute(name){if(name in this.attributes)this.layoutVersion++;delete this.attributes[name];return this}
 addGroup(start,count,materialIndex=0){this.groups.push({start,count,materialIndex});return this}
 clearGroups(){this.groups.length=0;return this}
 setDrawRange(start,count){this.drawRange.start=start;this.drawRange.count=count;return this}
 setFromPoints(points){
  const a=new Float32Array(points.length*3)
  for(let i=0;i<points.length;i++){a[i*3]=points[i].x;a[i*3+1]=points[i].y;a[i*3+2]=points[i].z??0}
  return this.setAttribute('position',new BufferAttribute(a,3))
 }
 copy(g){
  this.layoutVersion++
  this.name=g.name;this.index=g.index?.clone()??null;this.attributes={}
  const streams=new Map()
  for(const [name,a] of Object.entries(g.attributes))this.attributes[name]=a.clone(streams)
  this.morphAttributes={}
  for(const [name,list] of Object.entries(g.morphAttributes))this.morphAttributes[name]=list.map(a=>a.clone(streams))
  this.morphTargetsRelative=g.morphTargetsRelative
  this.groups=g.groups.map(x=>({...x}));this.drawRange={...g.drawRange}
  this.userData=g.userData
  this.boundingBox=g.boundingBox?.clone()??null;this.boundingSphere=g.boundingSphere?.clone()??null
  if(g.isInstancedBufferGeometry)this.instanceCount=g.instanceCount
  if(g.parameters)this.parameters={...g.parameters}
  return this
 }
 clone(){
  const out=this.isInstancedBufferGeometry?new InstancedBufferGeometry():new BufferGeometry()
  Object.setPrototypeOf(out,Object.getPrototypeOf(this));out.type=this.type
  return out.copy(this)
 }
 toNonIndexed(){
  if(!this.index)return this
  const out=new BufferGeometry()
  for(const [k,a] of Object.entries(this.attributes))out.setAttribute(k,flatten(a,this.index.array))
  out.groups=this.groups.map(x=>({...x}));return out
 }
 computeBoundingBox(){
  const b=this.boundingBox??=new Box3()
  if(this.attributes.position)b.setFromBufferAttribute(this.attributes.position);else b.makeEmpty()
 }
 computeBoundingSphere(){
  const b=this.boundingSphere??=new Sphere(),p=this.attributes.position
  if(!p){b.makeEmpty();return}
  box.setFromBufferAttribute(p).getCenter(b.center)
  let d=0
  for(let i=0;i<p.count;i++)d=Math.max(d,pos.fromBufferAttribute(p,i).distanceToSquared(b.center))
  b.radius=Math.sqrt(d)
 }
 applyMatrix4(m){
  const {position:p,normal:n,tangent:t}=this.attributes
  if(p){p.applyMatrix4(m);p.needsUpdate=true}
  if(n){n.applyNormalMatrix(normal.getNormalMatrix(m));n.needsUpdate=true}
  if(t){t.transformDirection(m);t.needsUpdate=true}
  if(this.boundingBox)this.computeBoundingBox()
  if(this.boundingSphere)this.computeBoundingSphere()
  return this
 }
 applyQuaternion(q){return this.applyMatrix4(local.makeRotationFromQuaternion(q))}
 translate(x,y,z){return this.applyMatrix4(local.makeTranslation(x,y,z))}
 scale(x,y,z){return this.applyMatrix4(local.makeScale(x,y,z))}
 rotateX(t){return this.applyMatrix4(local.makeRotationX(t))}
 rotateY(t){return this.applyMatrix4(local.makeRotationY(t))}
 rotateZ(t){return this.applyMatrix4(local.makeRotationZ(t))}
 center(){this.computeBoundingBox();this.boundingBox.getCenter(center);return this.translate(-center.x,-center.y,-center.z)}
 normalizeNormals(){
  const n=this.attributes.normal
  for(let i=0;i<n.count;i++){
   acc.fromBufferAttribute(n,i).normalize();n.setXYZ(i,acc.x,acc.y,acc.z)
  }
 }
 computeVertexNormals(){
  const p=this.attributes.position,ix=this.index?.array
  if(!p)return
  const n=this.attributes.normal??=new BufferAttribute(new Float32Array(p.count*3),3)
  if(n.isInterleavedBufferAttribute){for(let i=0;i<n.count;i++)n.setXYZ(i,0,0,0)}
  else n.array.fill(0)
  const length=ix?ix.length:p.count
  for(let i=0;i+2<length;i+=3){
   x.fromBufferAttribute(p,ix?ix[i]:i);y.fromBufferAttribute(p,ix?ix[i+1]:i+1);z.fromBufferAttribute(p,ix?ix[i+2]:i+2)
   z.sub(y).cross(x.sub(y))
   for(let j=i;j<i+3;j++){
    const k=ix?ix[j]:j
    if(ix){acc.fromBufferAttribute(n,k).add(z);n.setXYZ(k,acc.x,acc.y,acc.z)}
    else n.setXYZ(k,z.x,z.y,z.z)
   }
  }
  this.normalizeNormals();n.needsUpdate=true
 }
 computeTangents(){
  const {position:p,normal:n,uv:t}=this.attributes,ix=this.index?.array
  if(!p||!t||!n||!ix)return
  const dirs=new Float32Array(6*p.count),a=this.attributes.tangent??=new BufferAttribute(new Float32Array(p.count*4),4)
  for(let i=0;i<ix.length;i+=3){
   const u=ix[i],v=ix[i+1],w=ix[i+2]
   const s=t.getX(v)-t.getX(u),r=t.getX(w)-t.getX(u),b=t.getY(v)-t.getY(u),d=t.getY(w)-t.getY(u),det=s*d-r*b
   if(!det)continue
   x.fromBufferAttribute(p,u);y.fromBufferAttribute(p,v).sub(x);z.fromBufferAttribute(p,w).sub(x)
   for(let j=i;j<i+3;j++)for(let k=0;k<3;k++){
    const id=ix[j]*6+k
    dirs[id]+=(y.getComponent(k)*d-z.getComponent(k)*b)/det
    dirs[id+3]+=(z.getComponent(k)*s-y.getComponent(k)*r)/det
   }
  }
  for(let i=0;i<p.count;i++){
   x.fromBufferAttribute(n,i);y.fromArray(dirs,i*6).projectOnPlane(x).normalize();z.fromArray(dirs,i*6+3)
   a.setXYZW(i,y.x,y.y,y.z,x.cross(y).dot(z)<0?-1:1)
  }
  a.needsUpdate=true
 }
}
BufferGeometry.prototype.isBufferGeometry=true
export class InstancedBufferGeometry extends BufferGeometry{type='InstancedBufferGeometry';instanceCount=Infinity}
InstancedBufferGeometry.prototype.isInstancedBufferGeometry=true

export function mergeGeometries(list,groups=false){
 if(!list.length)return null
 const first=list[0],names=Object.keys(first.attributes),counts=list.map(g=>g.attributes.position.count)
 if(list.some(g=>!!g.index!==!!first.index||Object.keys(g.attributes).length!==names.length))return null
 const vertices=counts.reduce((s,n)=>s+n,0),out=new BufferGeometry()
 for(const name of names){
  const a=first.attributes[name],size=a.itemSize
  const buf=new a.array.constructor(vertices*size)
  let start=0
  for(const g of list){
   const src=g.attributes[name]
   if(!src||a.itemSize!==src.itemSize||a.normalized!==src.normalized||a.array.constructor!==src.array.constructor)return null
   const values=src.isInterleavedBufferAttribute?flatten(src).array:src.array
   buf.set(values,start);start+=values.length
  }
  out.setAttribute(name,new BufferAttribute(buf,size,a.normalized))
 }
 let start=0,base=0
 const idx=first.index?new (vertices>65535?Uint32Array:Uint16Array)(list.reduce((v,g)=>v+g.index.count,0)):null
 for(let i=0;i<list.length;i++){
  const n=idx?list[i].index.count:counts[i]
  if(groups)out.addGroup(start,n,i)
  if(idx){const a=list[i].index.array;for(let j=0;j<n;j++)idx[start+j]=base+a[j]}
  start+=n;base+=counts[i]
 }
 return out.setIndex(idx)
}
export function mergeVertices(g,tolerance=.0001){
 const keys=new Map(),vertices=[],indices=[],attrs=Object.values(g.attributes),ix=g.index?.array
 const n=ix?ix.length:g.attributes.position.count,scale=1/Math.max(Number.EPSILON,tolerance)
 for(let i=0;i<n;i++){
  const p=ix?ix[i]:i
  let k=''
  for(const a of attrs)for(let j=0;j<a.itemSize;j++)k+=Math.trunc(a.getComponent(p,j)*scale+.5)+','
  if(!keys.has(k)){keys.set(k,vertices.length);vertices.push(p)}
  indices.push(keys.get(k))
 }
 const result=g.clone().setIndex(indices)
 for(const [k,a] of Object.entries(g.attributes))result.setAttribute(k,flatten(a,vertices))
 return result
}
