// Parametric shapes for the Evani procedural mesh builder. All constructors
// produce explicit positions, normals and UVs, with material ranges for caps.
import {Vector3 as V} from './math.mjs'
import {BufferGeometry,Float32BufferAttribute as Attribute} from './buffers.mjs'

const {PI,sin,cos,min,max,sqrt,floor,abs,sign}=Math,tau=PI*2
function mesh(g,p,n,uv,indices){
 g.setAttribute('position',new Attribute(p,3))
 if(n)g.setAttribute('normal',new Attribute(n,3))
 if(uv)g.setAttribute('uv',new Attribute(uv,2))
 if(indices)g.setIndex(indices)
 if(!n)g.computeVertexNormals()
}
function sheet(ix,base,n,m){
 for(let j=0;j<m;j++)for(let i=0;i<n;i++){
  const k=base+j*(n+1)+i,b=k+n+1
  ix.push(k,b,k+1,b,b+1,k+1)
 }
}
export class PlaneGeometry extends BufferGeometry{
 constructor(width=1,height=1,widthSegments=1,heightSegments=1){
  super();this.type='PlaneGeometry';this.parameters={width,height,widthSegments,heightSegments}
  const nx=floor(widthSegments),ny=floor(heightSegments),p=[],n=[],st=[],ix=[]
  for(let j=0;j<=ny;j++)for(let i=0;i<=nx;i++){
   p.push(i*width/nx-width/2,height/2-j*height/ny,0);n.push(0,0,1);st.push(i/nx,1-j/ny)
  }
  sheet(ix,0,nx,ny);mesh(this,p,n,st,ix)
 }
}

export class BoxGeometry extends BufferGeometry{
 constructor(width=1,height=1,depth=1,widthSegments=1,heightSegments=1,depthSegments=1){
  super();this.type='BoxGeometry';this.parameters={width,height,depth,widthSegments,heightSegments,depthSegments}
  const p=[],n=[],st=[],ix=[],sizes=[width,height,depth],steps=[widthSegments,heightSegments,depthSegments].map(floor)
  const v=[0,0,0],normal=[0,0,0]
  for(let face=0;face<6;face++){
   const k=face>>1,s=face%2?-1:1,u=k===0?2:0,w=k===1?2:1,nu=steps[u],nv=steps[w]
   const base=p.length/3,first=ix.length
   v[k]=s*sizes[k]*.5;normal[k]=v[k]>0?1:-1
   for(let j=0;j<=nv;j++)for(let i=0;i<=nu;i++){
    v[u]=(i*sizes[u]/nu-sizes[u]*.5)*(k===0?-s:k===1?1:s)
    v[w]=(j*sizes[w]/nv-sizes[w]*.5)*(k===1?s:-1)
    p.push(...v);n.push(...normal);st.push(i/nu,1-j/nv)
   }
   normal[k]=0
   sheet(ix,base,nu,nv);this.addGroup(first,ix.length-first,face)
  }
  mesh(this,p,n,st,ix)
 }
}

export class RoundedBoxGeometry extends BufferGeometry{
 constructor(width=1,height=1,depth=1,segments=2,radius=.1){
  super();this.type='RoundedBoxGeometry';this.parameters={width,height,depth,segments,radius}
  const q=2*segments+1,unit=new BoxGeometry(1,1,1,q,q,q).toNonIndexed(),{position,normal,uv}=unit.attributes
  const rad=min(radius,width*.5,height*.5,depth*.5),h=[width*.5-rad,height*.5-rad,depth*.5-rad]
  const v=new V(),a=new V()
  for(let i=0;i<position.count;i++){
   v.fromBufferAttribute(position,i)
   a.set(sign(v.x)*max(0,abs(v.x)-.5/q),sign(v.y)*max(0,abs(v.y)-.5/q),sign(v.z)*max(0,abs(v.z)-.5/q)).normalize()
   position.setXYZ(i,sign(v.x)*h[0]+a.x*rad,sign(v.y)*h[1]+a.y*rad,sign(v.z)*h[2]+a.z*rad)
   const f=floor(i/(6*q*q)),x=f<2?2:0,y=f===2||f===3?2:1
   // Unroll each curved quarter edge by arc length. Project the normal
   // onto one face axis at a time so corner curvature never distorts trim.
   const tex=(k,s)=>{
    const q=abs(a.getComponent(f>>1)),r=abs(a.getComponent(k))
    const fraction=r<1.e-7?0:Math.atan2(r,q)/(PI*.25)
    const arc=rad*PI*.25,total=h[k]*2+2*arc,edge=arc/total
    const u=v.getComponent(k)>0?(1-fraction)*edge:edge+h[k]*2/total+fraction*edge
    return s<0?u:1-u
   }
   uv.setXY(i,tex(x,f===0||f===5?-1:1),tex(y,f===2?-1:1))
   normal.setXYZ(i,a.x,a.y,a.z)
  }
  this.attributes=unit.attributes;this.groups=unit.groups
 }
}

export class SphereGeometry extends BufferGeometry{
 constructor(radius=1,widthSegments=32,heightSegments=16,phiStart=0,phiLength=tau,thetaStart=0,thetaLength=PI){
  super();this.type='SphereGeometry';this.parameters={radius,widthSegments,heightSegments,phiStart,phiLength,thetaStart,thetaLength}
  const nx=max(3,floor(widthSegments)),ny=max(2,floor(heightSegments)),p=[],n=[],st=[],ix=[]
  for(let y=0;y<=ny;y++){
   const v=y/ny,t=thetaStart+thetaLength*v,top=y===0&&!thetaStart,bottom=y===ny&&thetaStart+thetaLength>=PI
   for(let x=0;x<=nx;x++){
    const u=x/nx,s=phiStart+u*phiLength,w=top||bottom?0:sin(t),a=-cos(s)*w,b=cos(t),c=sin(s)*w
    p.push(radius*a,radius*b,radius*c);n.push(a,b,c);st.push(u+(top?.5:bottom?-.5:0)/nx,1-v)
    if(x&&y){
     const d=y*(nx+1)+x,up=d-nx-1
     if(y!==1||thetaStart>0)ix.push(up,up-1,d)
     if(!bottom)ix.push(up-1,d-1,d)
    }
   }
  }
  mesh(this,p,n,st,ix)
 }
}
export class CylinderGeometry extends BufferGeometry{
 constructor(radiusTop=1,radiusBottom=1,height=1,radialSegments=32,heightSegments=1,openEnded=false,thetaStart=0,thetaLength=tau){
  super();this.type='CylinderGeometry';this.parameters={radiusTop,radiusBottom,height,radialSegments,heightSegments,openEnded,thetaStart,thetaLength}
  const m=floor(radialSegments),l=floor(heightSegments),p=[],n=[],st=[],ix=[]
  const slope=(radiusBottom-radiusTop)/height,k=1/sqrt(1+slope*slope)
  for(let j=0;j<=l;j++){
   const v=j/l,r=radiusTop+(radiusBottom-radiusTop)*v
   for(let i=0;i<=m;i++){
    const u=i/m,t=thetaStart+u*thetaLength,x=sin(t),z=cos(t)
    p.push(r*x,height*(.5-v),r*z);n.push(x*k,slope*k,z*k);st.push(u,1-v)
   }
  }
  for(let i=0;i<m;i++)for(let j=0;j<l;j++){
   const a=j*(m+1)+i,b=a+m+1
   if(j||radiusTop)ix.push(a,b,a+1)
   if(j!==l-1||radiusBottom)ix.push(b,b+1,a+1)
  }
  this.addGroup(0,ix.length,0)
  if(!openEnded)for(const s of [1,-1]){
   const r=s===1?radiusTop:radiusBottom,y=height*.5*s
   if(r<=0)continue
   const base=p.length/3,first=ix.length
   for(let i=0;i<m;i++){p.push(0,y,0);n.push(0,s,0);st.push(.5,.5)}
   for(let i=0;i<=m;i++){
    const a=thetaStart+thetaLength*i/m,x=sin(a),z=cos(a)
    p.push(r*x,y,r*z);n.push(0,s,0);st.push(.5+z*.5,.5+x*.5*s)
    if(i<m){const b=base+i+m;if(s>0)ix.push(b,b+1,base+i);else ix.push(b+1,b,base+i)}
   }
   this.addGroup(first,ix.length-first,s===1?1:2)
  }
  mesh(this,p,n,st,ix)
 }
}
export class ConeGeometry extends CylinderGeometry{
 constructor(radius=1,height=1,radialSegments=32,heightSegments=1,openEnded=false,thetaStart=0,thetaLength=tau){
  super(0,radius,height,radialSegments,heightSegments,openEnded,thetaStart,thetaLength)
  this.type='ConeGeometry';this.parameters={radius,height,radialSegments,heightSegments,openEnded,thetaStart,thetaLength}
 }
}

export class TorusGeometry extends BufferGeometry{
 constructor(radius=1,tube=.4,radialSegments=12,tubularSegments=48,arc=tau){
  super();this.type='TorusGeometry';this.parameters={radius,tube,radialSegments,tubularSegments,arc}
  const m=floor(radialSegments),l=floor(tubularSegments),p=[],n=[],st=[],ix=[]
  for(let j=0;j<=m;j++)for(let i=0;i<=l;i++){
   const u=arc*i/l,v=tau*j/m,r=radius+tube*cos(v)
   p.push(r*cos(u),r*sin(u),tube*sin(v));n.push(cos(v)*cos(u),cos(v)*sin(u),sin(v));st.push(i/l,j/m)
   if(i*j){const a=j*(l+1)+i,b=a-l-1;ix.push(a-1,b-1,a,b-1,b,a)}
  }
  mesh(this,p,n,st,ix)
 }
}

export class RingGeometry extends BufferGeometry{
 constructor(innerRadius=.5,outerRadius=1,thetaSegments=32,phiSegments=1,thetaStart=0,thetaLength=tau){
  super();this.type='RingGeometry';this.parameters={innerRadius,outerRadius,thetaSegments,phiSegments,thetaStart,thetaLength}
  const m=max(3,floor(thetaSegments)),l=max(1,floor(phiSegments)),p=[],n=[],st=[],ix=[]
  for(let j=0;j<=l;j++)for(let i=0;i<=m;i++){
   const t=thetaStart+thetaLength*i/m,r=innerRadius+(outerRadius-innerRadius)*j/l,x=r*cos(t),y=r*sin(t)
   p.push(x,y,0);n.push(0,0,1);st.push(x/(2*outerRadius)+.5,y/(2*outerRadius)+.5)
  }
  sheet(ix,0,m,l);mesh(this,p,n,st,ix)
 }
}
export class CircleGeometry extends BufferGeometry{
 constructor(radius=1,segments=32,thetaStart=0,thetaLength=tau){
  super();this.type='CircleGeometry';this.parameters={radius,segments,thetaStart,thetaLength}
  const m=max(3,floor(segments)),p=[0,0,0],n=[0,0,1],st=[.5,.5],ix=[]
  for(let i=0;i<=m;i++){
   const t=thetaStart+thetaLength*i/m,x=cos(t),y=sin(t)
   p.push(x*radius,y*radius,0);n.push(0,0,1);st.push(x*.5+.5,y*.5+.5)
   if(i)ix.push(i,i+1,0)
  }
  mesh(this,p,n,st,ix)
 }
}

export class LatheGeometry extends BufferGeometry{
 constructor(points=[],segments=12,phiStart=0,phiLength=tau){
  super();this.type='LatheGeometry';this.parameters={points,segments,phiStart,phiLength}
  const m=floor(segments),l=points.length,p=[],n=[],st=[],ix=[],norm=[]
  for(let j=0;j<l;j++){
   const a=points[max(0,j-1)],b=points[min(l-1,j+1)]
   norm.push(new V(b.y-a.y,a.x-b.x,0).normalize())
  }
  for(let i=0;i<=m;i++)for(let j=0;j<l;j++){
   const t=phiStart+phiLength*i/m,x=sin(t),z=cos(t),q=points[j],s=norm[j]
   p.push(x*q.x,q.y,z*q.x);n.push(x*s.x,s.y,z*s.x);st.push(i/m,j/(l-1))
   if(i<m&&j<l-1){const a=i*l+j;ix.push(a,a+l,a+1,a+l+1,a+1,a+l)}
  }
  mesh(this,p,n,st,ix)
 }
}
export class CapsuleGeometry extends LatheGeometry{
 constructor(radius=1,length=1,capSegments=4,radialSegments=8){
  const line=[]
  for(const s of [-1,1])for(let i=0;i<=capSegments;i++){
   const v=PI*.5*(i/capSegments+(s<0?-1:0))
   line.push({x:radius*cos(v),y:s*length*.5+radius*sin(v)})
  }
  super(line,radialSegments)
  this.type='CapsuleGeometry';this.parameters={radius,length,capSegments,radialSegments}
 }
}

// Construct regular polyhedra from the axis orbits and their supporting
// planes. Cache the planar faces, then subdivide radially for each detail.
const hulls=new Map()
function regular(solid){
 if(hulls.has(solid))return hulls.get(solid)
 const seed=[],phi=(1+sqrt(5))/2
 if(solid===12)for(const x of [-1,1])for(const y of [-1,1])for(const z of [-1,1])seed.push(new V(x,y,z))
 for(let i=0;i<3;i++)for(const a of [-1,1]){
  if(solid===8)seed.push(new V().setComponent(i,a))
  else for(const b of [-1,1])seed.push(new V().setComponent((i+1)%3,a*(solid===12?1/phi:1)).setComponent((i+2)%3,b*phi))
 }
 const seen=new Set(),h=[]
 for(let i=0;i<seed.length;i++)for(let j=i+1;j<seed.length;j++)for(let k=j+1;k<seed.length;k++){
  const a=seed[i],n=seed[j].clone().sub(a).cross(seed[k].clone().sub(a)).normalize()
  if(n.dot(a)<0)n.negate()
  const d=n.dot(a)
  if(d<1e-6||seed.some(p=>n.dot(p)>d+1e-6))continue
  const indices=seed.map((p,id)=>n.dot(p)>d-1e-6?id:-1).filter(id=>id>=0)
  const key=indices.join('/')
  if(seen.has(key))continue
  seen.add(key)
  const u=a.clone().addScaledVector(n,-d),w=n.clone().cross(u),face=indices.map(i=>seed[i])
  const phase=p=>Math.atan2(w.dot(p),u.dot(p))
  face.sort((p,q)=>phase(p)-phase(q))
  for(let t=2;t<face.length;t++)h.push([face[0],face[t-1],face[t]])
 }
 hulls.set(solid,h);return h
}
class Radial extends BufferGeometry{
 constructor(faces,radius,detail){
  super();this.parameters={radius,detail}
  const p=[],st=[],n=detail?[]:null,m=detail+1
  function triangle(a,b,c){
   const start=st.length
   for(const v of [a,b,c]){
    p.push(v.x*radius,v.y*radius,v.z*radius);n?.push(v.x,v.y,v.z)
    st.push(.5+Math.atan2(v.z,-v.x)/tau,.5+Math.asin(v.y)/PI)
   }
   if(max(st[start],st[start+2],st[start+4])>.9&&min(st[start],st[start+2],st[start+4])<.1)
    for(let i=start;i<st.length;i+=2)if(st[i]<.25)st[i]++
  }
  for(const [a,b,c] of regular(faces)){
   let row
   for(let j=0;j<=m;j++){
    const next=[]
    for(let i=0;i<=m-j;i++){
     const v=a.clone().multiplyScalar(m-i-j).addScaledVector(b,i).addScaledVector(c,j).normalize()
     next.push(v)
     if(j){triangle(row[i],row[i+1],v);if(i)triangle(next[i-1],row[i],v)}
    }
    row=next
   }
  }
  mesh(this,p,n,st)
 }
}
export class IcosahedronGeometry extends Radial{constructor(radius=1,detail=0){super(20,radius,detail);this.type='IcosahedronGeometry'}}
export class DodecahedronGeometry extends Radial{constructor(radius=1,detail=0){super(12,radius,detail);this.type='DodecahedronGeometry'}}
export class OctahedronGeometry extends Radial{constructor(radius=1,detail=0){super(8,radius,detail);this.type='OctahedronGeometry'}}
