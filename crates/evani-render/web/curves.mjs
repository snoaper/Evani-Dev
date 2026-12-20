import earcut from 'earcut'
import {Vector2,Vector3 as V,MathUtils} from './math.mjs'
import {BufferGeometry,Float32BufferAttribute as Attribute} from './buffers.mjs'

const {min,max,sin,cos,PI}=Math
const ahead=new V(),behind=new V()
class Curve{
 arcLengthDivisions=200
 getPoints(n=5){return Array.from({length:n+1},(_,i)=>this.getPoint(i/n))}
 getLengths(){
  const n=this.arcLengthDivisions
  if(!this.needsUpdate&&this.distances?.length===n+1)return this.distances
  const d=[0],a=this.getPoint(0),b=new V()
  for(let i=1;i<=n;i++){this.getPoint(i/n,b);d.push(d[i-1]+a.distanceTo(b));a.copy(b)}
  this.needsUpdate=false;return this.distances=d
 }
 getLength(){return this.getLengths().at(-1)}
 getUtoTmapping(u){
  const ds=this.getLengths(),n=ds.length-1,d=u*ds[n]
  if(d<=0)return 0
  if(d>=ds[n])return 1
  let l=0,r=n
  while(l+1<r){const i=(l+r)>>1;if(ds[i]<=d)l=i;else r=i}
  return (l+(d-ds[l])/(ds[r]-ds[l]||1))/n
 }
 getPointAt(u,out){return this.getPoint(this.getUtoTmapping(u),out)}
 getTangent(t,out=new V()){
  this.getPoint(min(t+.0001,1),ahead);this.getPoint(max(t-.0001,0),behind)
  return out.subVectors(ahead,behind).normalize()
 }
 getTangentAt(u,out){return this.getTangent(this.getUtoTmapping(u),out)}
 computeFrenetFrames(n,closed=false){
  const tangents=Array.from({length:n+1},(_,i)=>this.getTangentAt(i/n))
  const t=tangents[0],components=[Math.abs(t.x),Math.abs(t.y),Math.abs(t.z)]
  const axis=new V().setComponent(components.lastIndexOf(min(...components)),1)
  const normals=[axis.clone().projectOnPlane(t).normalize().negate()]
  for(let i=1;i<=n;i++){
   const a=tangents[i-1],b=tangents[i],v=normals[i-1].clone()
   axis.crossVectors(a,b)
   if(axis.lengthSq()>1e-30)v.applyAxisAngle(axis.normalize(),Math.acos(MathUtils.clamp(a.dot(b),-1,1)))
   normals.push(v)
  }
  if(closed){
   let twist=normals[0].angleTo(normals[n])/n
   if(axis.crossVectors(normals[0],normals[n]).dot(t)>0)twist=-twist
   for(let i=1;i<=n;i++)normals[i].applyAxisAngle(tangents[i],twist*i)
  }
  return {tangents,normals,binormals:normals.map((v,i)=>new V().crossVectors(tangents[i],v))}
 }
}
export class QuadraticBezierCurve3 extends Curve{
 constructor(v0=new V(),v1=new V(),v2=new V()){super();Object.assign(this,{v0,v1,v2})}
 getPoint(t,out=new V()){return out.copy(this.v0).multiplyScalar((1-t)**2).addScaledVector(this.v1,2*(1-t)*t).addScaledVector(this.v2,t*t)}
}
const ext0=new V(),ext1=new V(),v0=new V(),v1=new V()
export class CatmullRomCurve3 extends Curve{
 constructor(points=[],closed=false,curveType='centripetal',tension=.5){super();Object.assign(this,{points,closed,curveType,tension})}
 getPoint(t,out=new V()){
  const p=this.points,n=p.length,l=this.closed?n:n-1,x=t*l
  if(n<2)return n?out.copy(p[0]):out.setScalar(0)
  const j=min(l-1,Math.floor(x)),s=x-j,b=p[(n+j)%n],c=p[(n+j+1)%n]
  const a=j>0||this.closed?p[(n+j-1)%n]:ext0.lerpVectors(b,c,-1)
  const d=j+2<n||this.closed?p[(j+2)%n]:ext1.lerpVectors(c,b,-1)
  if(this.curveType==='catmullrom'){
   v0.subVectors(c,a).multiplyScalar(this.tension);v1.subVectors(d,b).multiplyScalar(this.tension)
  }else{
   const k=this.curveType==='chordal'?.5:.25
   let u=a.distanceToSquared(b)**k,v=b.distanceToSquared(c)**k,w=c.distanceToSquared(d)**k
   if(v<1e-4)v=1
   if(u<1e-4)u=v
   if(w<1e-4)w=v
   for(let i=0;i<3;i++){
    const A=a.getComponent(i),B=b.getComponent(i),C=c.getComponent(i),D=d.getComponent(i)
    v0.setComponent(i,((B-A)/u-(C-A)/(u+v)+(C-B)/v)*v)
    v1.setComponent(i,((C-B)/v-(D-B)/(v+w)+(D-C)/w)*v)
   }
  }
  const sq=s*s,cube=sq*s
  for(let i=0;i<3;i++){
   const start=b.getComponent(i),end=c.getComponent(i),left=v0.getComponent(i),right=v1.getComponent(i)
   const qa=-3*start+3*end-2*left-right,qb=2*start-2*end+left+right
   out.setComponent(i,start+left*s+qa*sq+qb*cube)
  }
  return out
 }
}

export class TubeGeometry extends BufferGeometry{
 constructor(path,tubularSegments=64,radius=1,radialSegments=8,closed=false){
  super();this.type='TubeGeometry';this.parameters={path,tubularSegments,radius,radialSegments,closed}
  const n=tubularSegments,m=radialSegments,points=[],normals=[],uv=[],ix=[],v=new V()
  Object.assign(this,path.computeFrenetFrames(n,closed))
  for(let i=0;i<=n;i++){
   const k=closed&&i===n?0:i,center=path.getPointAt(k/n)
   for(let j=0;j<=m;j++){
    const a=PI*2*j/m
    v.copy(this.normals[k]).multiplyScalar(-cos(a)).addScaledVector(this.binormals[k],sin(a)).normalize()
    normals.push(v.x,v.y,v.z);uv.push(i/n,j/m)
    v.multiplyScalar(radius).add(center);points.push(v.x,v.y,v.z)
    if(i&&j){const t=i*(m+1)+j,b=t-m-1;ix.push(b-1,t-1,b,t-1,t,b)}
   }
  }
  this.setAttribute('position',new Attribute(points,3)).setAttribute('normal',new Attribute(normals,3)).setAttribute('uv',new Attribute(uv,2)).setIndex(ix)
 }
}

function area(points){
 let sum=0
 for(let i=0,j=points.length-1;i<points.length;j=i++)sum+=points[j].x*points[i].y-points[j].y*points[i].x
 return sum*.5
}
function unclose(p){if(p.length>2&&p[0].x===p.at(-1).x&&p[0].y===p.at(-1).y)p.pop();return p}
function faces(loops){
 const xy=[],cuts=[]
 for(const loop of loops){
  if(xy.length)cuts.push(xy.length/2)
  for(const p of unclose(loop))xy.push(p.x,p.y)
 }
 return earcut(xy,cuts,2)
}
export const ShapeUtils={
 area,isClockWise:points=>area(points)<0,
 triangulateShape(outer,holes=[]){const a=faces([outer,...holes]),out=[];for(let i=0;i<a.length;i+=3)out.push([a[i],a[i+1],a[i+2]]);return out}
}
export class Path{
 constructor(points=[]){this.points=points.slice()}
 moveTo(x,y){this.points=[new Vector2(x,y)];return this}
 lineTo(x,y){this.points.push(new Vector2(x,y));return this}
 closePath(){if(this.points.length)this.points.push(this.points[0].clone());return this}
 getPoints(){return this.points.filter((v,i,p)=>!i||v.x!==p[i-1].x||v.y!==p[i-1].y)}
}
export class Shape extends Path{
 holes=[]
 extractPoints(){return {shape:this.getPoints(),holes:this.holes.map(h=>h.getPoints())}}
}
function rings(shape){
 return [shape,...shape.holes].map((path,i)=>{
  const pts=unclose(path.getPoints())
  if((area(pts)<0)!==(i===0))pts.reverse()
  return pts
 })
}
export class ShapeGeometry extends BufferGeometry{
 constructor(shapes,curveSegments=12){
  super();this.type='ShapeGeometry';this.parameters={shapes,curveSegments}
  const p=[],n=[],st=[],ix=[]
  for(const shape of Array.isArray(shapes)?shapes:[shapes]){
   const loops=rings(shape),start=ix.length,base=p.length/3
   for(const j of faces(loops))ix.push(base+j)
   for(const loop of loops)for(const v of loop){p.push(v.x,v.y,0);n.push(0,0,1);st.push(v.x,v.y)}
   if(Array.isArray(shapes))this.addGroup(start,ix.length-start,this.groups.length)
  }
  this.setAttribute('position',new Attribute(p,3)).setAttribute('normal',new Attribute(n,3)).setAttribute('uv',new Attribute(st,2)).setIndex(ix)
 }
}
function offsetDirections(loop){
 return loop.map((p,i)=>{
  const a=p.clone().sub(loop[(i+loop.length-1)%loop.length]).normalize(),b=loop[(i+1)%loop.length].clone().sub(p).normalize()
  const v=new Vector2(-a.y-b.y,a.x+b.x).divideScalar(max(1e-8,1+a.dot(b)))
  return v.lengthSq()>2?v.setLength(Math.SQRT2):v
 })
}
export class ExtrudeGeometry extends BufferGeometry{
 constructor(shapes,options={}){
  super();this.type='ExtrudeGeometry';this.parameters={shapes,options}
  const {depth=1,steps=1,bevelEnabled=true,bevelThickness=.2,bevelSize=bevelThickness-.1,bevelOffset=0,bevelSegments=3}=options
  const segments=bevelEnabled?bevelSegments:0,points=[],st=[]
  for(const shape of Array.isArray(shapes)?shapes:[shapes]){
   const loops=rings(shape),cap=faces(loops),surface=loops.flat(),offset=loops.flatMap(offsetDirections)
   const slices=[]
   function row(z,d){slices.push(surface.map((p,i)=>new V(p.x+offset[i].x*d,p.y+offset[i].y*d,z)))}
   for(let i=0;i<segments;i++){
    const a=i/segments*PI/2
    row(-bevelThickness*cos(a),bevelSize*sin(a)+bevelOffset)
   }
   for(let i=0;i<=steps;i++)row(i*depth/steps,bevelEnabled?bevelSize+bevelOffset:0)
   for(let i=segments-1;i>=0;i--){
    const a=i/segments*PI/2
    row(depth+bevelThickness*cos(a),bevelSize*sin(a)+bevelOffset)
   }
   const push=(p,mode)=>{points.push(p.x,p.y,p.z);if(!mode)st.push(p.x,p.y);else st.push(mode===1?p.x:p.y,1-p.z)}
   let first=points.length/3
   for(let i=0;i<cap.length;i+=3)for(let k=2;k>=0;k--)push(slices[0][cap[i+k]],0)
   for(const i of cap)push(slices.at(-1)[i],0)
   this.addGroup(first,points.length/3-first,0);first=points.length/3
   let base=0
   for(const loop of loops){
    for(let i=loop.length-1;i>=0;i--)for(let j=0;j<slices.length-1;j++){
     const l=base+i,r=base+(i+loop.length-1)%loop.length
     const a=slices[j][l],b=slices[j][r],c=slices[j+1][r],d=slices[j+1][l],mode=Math.abs(a.y-b.y)<Math.abs(a.x-b.x)?1:2
     for(const v of [a,b,d,b,c,d])push(v,mode)
    }
    base+=loop.length
   }
   this.addGroup(first,points.length/3-first,1)
  }
  this.setAttribute('position',new Attribute(points,3)).setAttribute('uv',new Attribute(st,2));this.computeVertexNormals()
 }
}

class Knot extends Curve{
 constructor(radius,p,q){super();this.radius=radius;this.p=p;this.q=q}
 getPoint(t,out=new V()){
  const a=2*PI*t*this.p,b=2*PI*t*this.q,r=this.radius*.5*(2+cos(b))
  return out.set(r*cos(a),r*sin(a),this.radius*.5*sin(b))
 }
}
export class TorusKnotGeometry extends TubeGeometry{
 constructor(radius=1,tube=.4,tubularSegments=64,radialSegments=8,p=2,q=3){
  super(new Knot(radius,p,q),tubularSegments,tube,radialSegments,true)
  this.type='TorusKnotGeometry';this.parameters={radius,tube,tubularSegments,radialSegments,p,q}
 }
}
