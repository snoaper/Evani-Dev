import {Matrix3,Matrix4,Vector3 as V} from './math.mjs'

const corner=new V(),extent=new V(),tmp=new V(),normalMatrix=new Matrix3()
export class Box3{
 constructor(min=new V(Infinity,Infinity,Infinity),max=new V(-Infinity,-Infinity,-Infinity)){this.min=min;this.max=max}
 copy(b){return this.set(b.min,b.max)}
 clone(){return new Box3().copy(this)}
 set(a,b){this.min.copy(a);this.max.copy(b);return this}
 makeEmpty(){this.min.setScalar(Infinity);this.max.setScalar(-Infinity);return this}
 isEmpty(){const a=this.min,b=this.max;return a.x>b.x||a.y>b.y||a.z>b.z}
 setFromCenterAndSize(c,size){extent.copy(size).multiplyScalar(.5);this.min.subVectors(c,extent);this.max.addVectors(c,extent);return this}
 setFromArray(p){this.makeEmpty();for(let i=0;i<p.length;i+=3)this.expandByPoint(corner.fromArray(p,i));return this}
 setFromPoints(points){this.makeEmpty();for(const p of points)this.expandByPoint(p);return this}
 setFromBufferAttribute(a){this.makeEmpty();for(let i=0;i<a.count;i++)this.expandByPoint(corner.fromBufferAttribute(a,i));return this}
 setFromObject(obj,exact=false){return this.makeEmpty().expandByObject(obj,exact)}
 expandByObject(obj,exact=false){
  obj.updateWorldMatrix(false,false)
  const g=obj.geometry
  if(g){
   if(exact&&g.attributes.position&&!obj.isInstancedMesh){
    const p=g.attributes.position
    for(let i=0;i<p.count;i++)this.expandByPoint(corner.fromBufferAttribute(p,i).applyMatrix4(obj.matrixWorld))
   }else{
    const src=obj.boundingBox===undefined?g:obj
    if(!src.boundingBox)src.computeBoundingBox()
    this.union(worldBox.copy(src.boundingBox).applyMatrix4(obj.matrixWorld))
   }
  }
  for(const child of obj.children)this.expandByObject(child,exact)
  return this
 }
 expandByPoint(p){this.min.min(p);this.max.max(p);return this}
 expandByScalar(s){this.min.addScalar(-s);this.max.addScalar(s);return this}
 expandByVector(v){this.min.sub(v);this.max.add(v);return this}
 union(b){this.min.min(b.min);this.max.max(b.max);return this}
 intersect(b){this.min.max(b.min);this.max.min(b.max);return this.isEmpty()?this.makeEmpty():this}
 containsPoint(p){const a=this.min,b=this.max;return p.x>=a.x&&p.x<=b.x&&p.y>=a.y&&p.y<=b.y&&p.z>=a.z&&p.z<=b.z}
 containsBox(b){return this.containsPoint(b.min)&&this.containsPoint(b.max)}
 intersectsBox(b){const a=this.min,c=this.max;return a.x<=b.max.x&&a.y<=b.max.y&&a.z<=b.max.z&&c.x>=b.min.x&&c.y>=b.min.y&&c.z>=b.min.z}
 intersectsSphere(s){return this.clampPoint(s.center,tmp).distanceToSquared(s.center)<=s.radius*s.radius}
 intersectsTriangle(t){
  if(this.isEmpty())return false
  const c=this.getCenter(new V()),r=this.getSize(new V()).multiplyScalar(.5)
  const a=t.a.clone().sub(c),b=t.b.clone().sub(c),z=t.c.clone().sub(c)
  function gap(x,y,w){
   const d=r.x*Math.abs(x)+r.y*Math.abs(y)+r.z*Math.abs(w)
   const p=x*a.x+y*a.y+w*a.z,q=x*b.x+y*b.y+w*b.z,s=x*z.x+y*z.y+w*z.z
   return Math.min(p,q,s)>d||Math.max(p,q,s)<-d
  }
  if(gap(1,0,0)||gap(0,1,0)||gap(0,0,1))return false
  const ab=b.clone().sub(a),bc=z.clone().sub(b),ca=a.clone().sub(z)
  for(const e of [ab,bc,ca])if(gap(0,-e.z,e.y)||gap(e.z,0,-e.x)||gap(-e.y,e.x,0))return false
  const axis=ab.cross(bc)
  return !gap(axis.x,axis.y,axis.z)
 }
 getCenter(v){return this.isEmpty()?v.setScalar(0):v.addVectors(this.min,this.max).multiplyScalar(.5)}
 getSize(v){return this.isEmpty()?v.setScalar(0):v.subVectors(this.max,this.min)}
 getBoundingSphere(s){if(this.isEmpty())return s.makeEmpty();this.getCenter(s.center);s.radius=this.getSize(extent).length()*.5;return s}
 distanceToPoint(v){return this.clampPoint(v,tmp).distanceTo(v)}
 clampPoint(v,t){return t.copy(v).clamp(this.min,this.max)}
 translate(v){this.min.add(v);this.max.add(v);return this}
 applyMatrix4(m){
  if(this.isEmpty())return this
  const {x,y,z}=this.min,h=this.max.x,k=this.max.y,l=this.max.z
  this.makeEmpty()
  for(let i=0;i<8;i++)this.expandByPoint(corner.set(i&1?h:x,i&2?k:y,i&4?l:z).applyMatrix4(m))
  return this
 }
 equals(b){return this.min.equals(b.min)&&this.max.equals(b.max)}
}
Box3.prototype.isBox3=true
const worldBox=new Box3(),ballPoint=new V()
export class Sphere{
 constructor(center=new V(),radius=-1){this.center=center;this.radius=radius}
 set(c,r){this.center.copy(c);this.radius=r;return this}
 copy(s){return this.set(s.center,s.radius)}
 clone(){return new Sphere().copy(this)}
 equals(s){return this.center.equals(s.center)&&this.radius===s.radius}
 isEmpty(){return this.radius<0}
 makeEmpty(){this.center.setScalar(0);this.radius=-1;return this}
 distanceToPoint(p){return this.center.distanceTo(p)-this.radius}
 containsPoint(p){return this.center.distanceToSquared(p)<=this.radius**2}
 intersectsSphere(s){return this.center.distanceToSquared(s.center)<=(s.radius+this.radius)**2}
 intersectsBox(b){return b.intersectsSphere(this)}
 setFromPoints(points,center){
  if(center)this.center.copy(center);else worldBox.setFromPoints(points).getCenter(this.center)
  let d=0;for(const p of points)d=Math.max(d,p.distanceToSquared(this.center))
  this.radius=Math.sqrt(d);return this
 }
 expandByPoint(p){
  if(this.isEmpty())return this.set(p,0)
  const d=this.center.distanceTo(p)
  if(d>this.radius){const r=(d+this.radius)*.5;this.center.lerp(p,(d-r)/d);this.radius=r}
  return this
 }
 union(s){
  if(s.isEmpty())return this
  if(this.isEmpty())return this.copy(s)
  const d=this.center.distanceTo(s.center)
  if(d+s.radius<=this.radius)return this
  if(d+this.radius<=s.radius)return this.copy(s)
  const next=(this.radius+d+s.radius)*.5
  this.center.lerp(s.center,(next-this.radius)/d);this.radius=next;return this
 }
 translate(v){this.center.add(v);return this}
 applyMatrix4(m){this.center.applyMatrix4(m);this.radius*=m.getMaxScaleOnAxis();return this}
}
Sphere.prototype.isSphere=true

export class Plane{
 constructor(normal=new V(1,0,0),constant=0){this.normal=normal;this.constant=constant}
 copy(p){return this.set(p.normal,p.constant)}
 clone(){return new Plane().copy(this)}
 set(n,c){this.normal.copy(n);this.constant=c;return this}
 setComponents(x,y,z,c){this.normal.set(x,y,z);this.constant=c;return this}
 setFromNormalAndCoplanarPoint(n,p){return this.set(n,-p.dot(n))}
 distanceToPoint(p){return p.dot(this.normal)+this.constant}
 projectPoint(p,out){return out.copy(p).addScaledVector(this.normal,-this.distanceToPoint(p))}
 coplanarPoint(p){return p.copy(this.normal).multiplyScalar(-this.constant)}
 normalize(){const s=1/this.normal.length();this.constant*=s;this.normal.multiplyScalar(s);return this}
 negate(){this.constant*=-1;this.normal.negate();return this}
 applyMatrix4(m,n=normalMatrix.getNormalMatrix(m)){
  this.coplanarPoint(tmp).applyMatrix4(m);this.normal.applyNormalMatrix(n)
  this.constant=-tmp.dot(this.normal);return this
 }
}
const worldBall=new Sphere()
export class Frustum{
 planes=Array.from({length:6},()=>new Plane())
 setFromProjectionMatrix(m){
  const e=m.elements
  for(let i=0;i<6;i++){
   const j=i>>1,s=i&1?1:-1
   this.planes[i].setComponents(e[3]+s*e[j],e[7]+s*e[4+j],e[11]+s*e[8+j],e[15]+s*e[12+j]).normalize()
  }
  return this
 }
 containsPoint(p){for(const plane of this.planes)if(plane.distanceToPoint(p)<0)return false;return true}
 intersectsSphere(s){const c=s.center,k=-s.radius,p=this.planes;for(let i=0;i<6;i++)if(p[i].distanceToPoint(c)<k)return false;return true}
 intersectsObject(node){
  const model=node.boundingSphere===undefined?node.geometry:node
  if(!model.boundingSphere)model.computeBoundingSphere()
  return this.intersectsSphere(worldBall.copy(model.boundingSphere).applyMatrix4(node.matrixWorld))
 }
 intersectsSprite(node){return this.intersectsSphere(worldBall.set(origin,Math.SQRT1_2).applyMatrix4(node.matrixWorld))}
 intersectsBox(b){
  const a=b.min,c=b.max
  for(const plane of this.planes){
   const n=plane.normal
   if(plane.distanceToPoint(corner.set(n.x>=0?c.x:a.x,n.y>=0?c.y:a.y,n.z>=0?c.z:a.z))<0)return false
  }
  return true
 }
}
const origin=new V(),axis=['x','y','z']
const ab=new V(),ac=new V(),ap=new V(),cross=new V(),side=new V()
export class Triangle{
 constructor(a=new V(),b=new V(),c=new V()){this.a=a;this.b=b;this.c=c}
 setFromAttributeAndIndices(p,a,b,c){this.a.fromBufferAttribute(p,a);this.b.fromBufferAttribute(p,b);this.c.fromBufferAttribute(p,c);return this}
 closestPointToPoint(p,out){
  const {a,b,c}=this
  ab.subVectors(b,a);ac.subVectors(c,a);ap.subVectors(p,a)
  const xx=ab.lengthSq(),xy=ab.dot(ac),yy=ac.lengthSq(),u=ap.dot(ab),v=ap.dot(ac)
  const area=xx*yy-xy*xy,i=u*yy-v*xy,j=v*xx-u*xy
  if(i>=0&&j>=0&&i+j<=area&&area>0)return out.copy(a).addScaledVector(ab,i/area).addScaledVector(ac,j/area)
  out.copy(a).addScaledVector(ab,Math.max(0,Math.min(1,u/(xx||1))))
  side.copy(a).addScaledVector(ac,Math.max(0,Math.min(1,v/(yy||1))))
  if(side.distanceToSquared(p)<out.distanceToSquared(p))out.copy(side)
  side.lerpVectors(b,c,Math.max(0,Math.min(1,(v-u+xx-xy)/(xx+yy-2*xy||1))))
  if(side.distanceToSquared(p)<out.distanceToSquared(p))out.copy(side)
  return out
 }
}
export class Ray{
 constructor(origin=new V(),direction=new V(0,0,-1)){this.origin=origin;this.direction=direction}
 copy(r){return this.set(r.origin,r.direction)}
 clone(){return new Ray().copy(this)}
 set(o,d){this.origin.copy(o);this.direction.copy(d);return this}
 at(t,out){return out.copy(this.origin).addScaledVector(this.direction,t)}
 recast(t){this.origin.addScaledVector(this.direction,t);return this}
 applyMatrix4(m){this.origin.applyMatrix4(m);this.direction.transformDirection(m);return this}
 distanceSqToPoint(p){
  tmp.subVectors(p,this.origin)
  const l=Math.max(0,tmp.dot(this.direction));return tmp.addScaledVector(this.direction,-l).lengthSq()
 }
 distanceToPoint(p){return Math.sqrt(this.distanceSqToPoint(p))}
 distanceToPlane(p){const d=p.normal.dot(this.direction),k=p.distanceToPoint(this.origin);return d?(-k/d>=0?-k/d:null):k===0?0:null}
 intersectPlane(p,out){const t=this.distanceToPlane(p);return t===null?null:this.at(t,out)}
 intersectsSphere(s){return this.distanceSqToPoint(s.center)<=s.radius*s.radius}
 intersectSphere(s,out){
  const o=tmp.subVectors(s.center,this.origin),d=o.dot(this.direction),r=s.radius*s.radius-o.lengthSq()+d*d
  if(r<0)return null
  const h=Math.sqrt(r)
  return d+h<0?null:this.at(d>=h?d-h:d+h,out)
 }
 intersectsBox(b){return !!this.intersectBox(b,ballPoint)}
 intersectBox(b,out){
  let near=-Infinity,far=Infinity
  for(let i=0;i<3;i++){
   const k=axis[i],d=this.direction[k],p=this.origin[k]
   if(!d){if(p<b.min[k]||p>b.max[k])return null;continue}
   const l=(b.min[k]-p)/d,h=(b.max[k]-p)/d
   near=Math.max(near,Math.min(l,h));far=Math.min(far,Math.max(l,h))
   if(far<near||far<0)return null
  }
  return this.at(near<0?far:near,out)
 }
 intersectTriangle(a,b,c,oneSided,out){
  ab.subVectors(b,a);ac.subVectors(c,a)
  const d=this.direction
  cross.crossVectors(d,ac)
  const det=ab.dot(cross)
  if(det===0||(oneSided&&det<0))return null
  ap.subVectors(this.origin,a)
  const u=ap.dot(cross)/det
  if(u<0||u>1)return null
  side.crossVectors(ap,ab)
  const v=d.dot(side)/det
  if(v<0||u+v>1)return null
  const t=ac.dot(side)/det
  return t<0?null:this.at(t,out)
 }
}

const local=new Ray(),inv=new Matrix4(),a=new V(),b=new V(),c=new V(),hit=new V()
export class Raycaster{
 constructor(o,d,near=0,far=Infinity){this.ray=new Ray(o,d);this.near=near;this.far=far;this.layers={mask:1}}
 set(o,d){this.ray.set(o,d);return this}
 setFromCamera(p,cam){
  const {origin:o,direction:d}=this.ray
  if(cam.isPerspectiveCamera){o.setFromMatrixPosition(cam.matrixWorld);d.set(p.x,p.y,.5).unproject(cam).sub(o).normalize()}
  else {o.set(p.x,p.y,(cam.near+cam.far)/(cam.near-cam.far)).unproject(cam);d.set(0,0,-1).transformDirection(cam.matrixWorld)}
  this.camera=cam;return this
 }
 intersectObject(obj,recursive=true,out=[]){this.visit(obj,recursive,out);return out.sort(distanceOrder)}
 intersectObjects(objs,recursive=true,out=[]){for(const obj of objs)this.visit(obj,recursive,out);return out.sort(distanceOrder)}
 visit(obj,recursive,out){
  if((this.layers.mask&obj.layers.mask)&&obj.isMesh){
   if(obj.isInstancedMesh){
    for(let i=0;i<obj.count;i++){
     obj.getMatrixAt(i,inst)
     this.surface(obj,inst.premultiply(obj.matrixWorld),out,i)
    }
   }else this.surface(obj,obj.matrixWorld,out)
  }
  if(recursive)for(const child of obj.children)this.visit(child,true,out)
 }
 surface(obj,m,out,instanceId){
  const g=obj.geometry,p=g.attributes.position,ix=g.index?.array
  if(!p)return
  if(!g.boundingSphere)g.computeBoundingSphere()
  if(!this.ray.intersectsSphere(worldBall.copy(g.boundingSphere).applyMatrix4(m)))return
  local.copy(this.ray).applyMatrix4(inv.copy(m).invert())
  if(g.boundingBox&&!local.intersectsBox(g.boundingBox))return
  const start=g.drawRange.start,end=Math.min(ix?ix.length:p.count,start+g.drawRange.count)
  for(let i=start;i+2<end;i+=3){
   const ia=ix?ix[i]:i,ib=ix?ix[i+1]:i+1,ic=ix?ix[i+2]:i+2
   a.fromBufferAttribute(p,ia);b.fromBufferAttribute(p,ib);c.fromBufferAttribute(p,ic)
   const mat=Array.isArray(obj.material)?obj.material[g.groups.find(part=>i>=part.start&&i<part.start+part.count)?.materialIndex]:obj.material
   if(!mat)continue
   const result=mat.side===1?local.intersectTriangle(c,b,a,true,hit):local.intersectTriangle(a,b,c,mat.side!==2,hit)
   if(!result)continue
   hit.applyMatrix4(m);const distance=hit.distanceTo(this.ray.origin)
   if(distance<this.near||distance>this.far)continue
   out.push({object:obj,point:hit.clone(),distance,instanceId,faceIndex:Math.floor(i/3),face:{a:ia,b:ib,c:ic,normal:new V().crossVectors(ab,ac).normalize()}})
  }
 }
}
const distanceOrder=(x,y)=>x.distance-y.distance,inst=new Matrix4()
