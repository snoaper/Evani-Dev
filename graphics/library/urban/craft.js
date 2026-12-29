import * as T from 'three'
import {mergeGeometries} from 'three/addons/utils/BufferGeometryUtils.js'

// How a code-built prop is put together. Every part gets
//   grain   where it sits on its surface photo, in metres, u along the length of the part,
//           so a leg, a slat and a rail each show their own piece of timber
//   finish  the surface kind (props/finish.js) plus .9 of how closed-in the vertex is
// The closed-in share comes from marching short rays through a voxel copy of the finished
// prop standing on its ground: slats darken over their bearers, feet darken at the paving.
const {abs,min,max,floor,hypot,PI}=Math
const hash=n=>{const s=Math.sin(n*127.1+11.7)*43758.5453;return s-floor(s)}

// A box whose edges catch the light. soft 0 costs the same 24 vertices as a plain box (a
// chamfer shaded round), soft 1 and 2 are truly rounded, for cushions, sacks and castings.
export function softBox(w,h,d,r=min(.012,w*.22,h*.22,d*.22),soft=0){
 const half=[w/2,h/2,d/2],pos=[],nor=[],uv=[],grain=[],idx=[],long=w>=h&&w>=d?0:h>=d?1:2
 r=min(r,w*.49,h*.49,d*.49)
 const corner=new Map()
 for(let a=0;a<3;a++)for(const s of [-1,1]){
  let b=(a+1)%3,c=(a+2)%3
  if(c===long)[b,c]=[c,b]
  const flip=(c-b+3)%3===2,line=k=>{
   if(!soft)return [-half[k]+r,half[k]-r]
   const e=half[k]-r,arc=Array.from({length:soft+1},(_,i)=>r*Math.tan(i/soft*PI/4))
   return [...arc.map(v=>-e-v).reverse(),...arc.map(v=>e+v)]
  }
  const B=line(b),C=line(c),start=pos.length/3
  for(const v of C)for(const u of B){
   const p=[0,0,0],n=[0,0,0]
   p[a]=s*half[a];p[b]=u;p[c]=v
   if(soft){
    const inner=p.map((q,k)=>max(-half[k]+r,min(half[k]-r,q))),l=hypot(p[0]-inner[0],p[1]-inner[1],p[2]-inner[2])||1
    for(let k=0;k<3;k++){n[k]=(p[k]-inner[k])/l;p[k]=inner[k]+n[k]*r}
   }else{
    n[a]=s
    const key=[0,1,2].map(k=>p[k]>0?1:0).join('')
    if(!corner.has(key))corner.set(key,[])
    corner.get(key)[a]=pos.length/3
   }
   pos.push(...p);nor.push(...n);uv.push(u/(2*half[b])+.5,v/(2*half[c])+.5)
   // The sawn end of a board shows its fibres end on: draw it finer.
   if(a===long)grain.push(u*.45,v*.45);else grain.push(u,v+s*.31+a*.17)
  }
  for(let j=0;j<C.length-1;j++)for(let i=0;i<B.length-1;i++){
   const o=start+j*B.length+i,q=[o,o+1,o+B.length,o+1,o+B.length+1,o+B.length]
   if((s<0)!==flip)[q[1],q[2],q[4],q[5]]=[q[2],q[1],q[5],q[4]]
   idx.push(...q)
  }
 }
 if(!soft){
  const face=(...q)=>{
   const P=q.map(i=>pos.slice(i*3,i*3+3)),mid=[0,1,2].map(k=>P.reduce((t,p)=>t+p[k],0))
   const e=[0,1,2].map(k=>P[1][k]-P[0][k]),f=[0,1,2].map(k=>P[2][k]-P[0][k])
   const out=(e[1]*f[2]-e[2]*f[1])*mid[0]+(e[2]*f[0]-e[0]*f[2])*mid[1]+(e[0]*f[1]-e[1]*f[0])*mid[2]
   idx.push(...(out>0?q:[q[0],q[2],q[1]]))
  }
  for(const [key,v] of corner){
   face(...v)
   for(let k=0;k<3;k++)if(key[k]==='0'){
    const o=corner.get(key.slice(0,k)+'1'+key.slice(k+1)),i=(k+1)%3,j=(k+2)%3
    face(v[i],v[j],o[i]);face(v[j],o[j],o[i])
   }
  }
 }
 const g=new T.BufferGeometry()
 g.setAttribute('position',new T.Float32BufferAttribute(pos,3));g.setAttribute('normal',new T.Float32BufferAttribute(nor,3))
 g.setAttribute('uv',new T.Float32BufferAttribute(uv,2));g.setAttribute('grain',new T.Float32BufferAttribute(grain,2))
 g.setIndex(idx)
 return g
}

// Any other shape brings a 0..1 map. Stretch each separate patch of it to metres, by what
// its triangles measure, and lay u along the part.
export function metric(g){
 if(g.attributes.grain)return g
 const p=g.attributes.position,n=p.count,uv=g.attributes.uv,ix=g.index?.array,m=ix?ix.length:n
 const out=new Float32Array(n*2)
 g.setAttribute('grain',new T.BufferAttribute(out,2))
 if(!uv)return g
 g.computeBoundingBox()
 const size=g.boundingBox.getSize(new T.Vector3()).toArray(),long=size.indexOf(max(...size))
 const root=Int32Array.from({length:n},(_,i)=>i),find=i=>{while(root[i]!==i)i=root[i]=root[root[i]];return i}
 const at=k=>ix?ix[k]:k
 for(let k=0;k<m;k+=3){const a=find(at(k)),b=find(at(k+1)),c=find(at(k+2));root[b]=a;root[find(c)]=a}
 const patch=new Map(),P=p.array,U=uv.array
 for(let k=0;k<m;k+=3){
  const a=at(k),b=at(k+1),c=at(k+2),x=[0,1,2].map(i=>P[b*3+i]-P[a*3+i]),y=[0,1,2].map(i=>P[c*3+i]-P[a*3+i])
  const u1=U[b*2]-U[a*2],v1=U[b*2+1]-U[a*2+1],u2=U[c*2]-U[a*2],v2=U[c*2+1]-U[a*2+1],det=u1*v2-u2*v1
  if(abs(det)<1e-12)continue
  const s=x.map((q,i)=>(q*v2-y[i]*v1)/det),t=x.map((q,i)=>(y[i]*u1-q*u2)/det),w=abs(det)
  const id=find(a),r=patch.get(id)??[0,0,0,0,0];patch.set(id,r)
  const S=hypot(...s),V=hypot(...t)
  r[0]+=S*w;r[1]+=V*w;r[2]+=w;r[3]+=abs(s[long]);r[4]+=abs(t[long])
 }
 for(let i=0;i<n;i++){
  const r=patch.get(find(i));if(!r)continue
  const u=U[i*2]*r[0]/r[2],v=U[i*2+1]*r[1]/r[2]
  if(r[4]>r[3]){out[i*2]=v;out[i*2+1]=-u}else{out[i*2]=u;out[i*2+1]=v}
 }
 return g
}

// Rays over the half sphere, in the frame of a normal: across, across, out.
const rays=[[0,0,1]]
for(const [out,n,turn] of [[.82,5,.3],[.42,7,0],[.12,4,.6]])for(let i=0;i<n;i++){const a=turn+i/n*2*PI,s=Math.sqrt(1-out*out);rays.push([s*Math.cos(a),s*Math.sin(a),out])}
const reach=[1.7,2.7,4,6,9]
// How closed-in every vertex is, 0 open to 1 shut. ground: the height the prop stands on.
export function closed(g,{cells=44,ground=null,finest=.011}={}){
 g.computeBoundingBox()
 const lo=g.boundingBox.min.toArray(),hi=g.boundingBox.max.toArray(),p=g.attributes.position.array,n=g.attributes.position.count
 const cell=max(finest,max(hi[0]-lo[0],hi[1]-lo[1],hi[2]-lo[2])/cells),dim=lo.map((v,k)=>floor((hi[k]-v)/cell)+1)
 const full=new Uint8Array(dim[0]*dim[1]*dim[2]),ix=g.index?.array,m=ix?ix.length:n
 const slot=(x,y,z)=>{
  const i=floor((x-lo[0])/cell),j=floor((y-lo[1])/cell),k=floor((z-lo[2])/cell)
  return i<0||j<0||k<0||i>=dim[0]||j>=dim[1]||k>=dim[2]?-1:i+dim[0]*(j+dim[1]*k)
 }
 for(let t=0;t<m;t+=3){
  const [a,b,c]=[0,1,2].map(i=>3*(ix?ix[t+i]:t+i))
  const e=[0,1,2].map(k=>p[b+k]-p[a+k]),f=[0,1,2].map(k=>p[c+k]-p[a+k])
  const steps=Math.ceil(max(hypot(...e),hypot(...f),hypot(e[0]-f[0],e[1]-f[1],e[2]-f[2]))/cell*1.3)||1
  for(let i=0;i<=steps;i++)for(let j=0;j<=steps-i;j++){
   const u=i/steps,v=j/steps,s=slot(p[a]+e[0]*u+f[0]*v,p[a+1]+e[1]*u+f[1]*v,p[a+2]+e[2]*u+f[2]*v)
   if(s>=0)full[s]=1
  }
 }
 const N=g.attributes.normal.array,out=new Float32Array(n)
 for(let i=0;i<n;i++){
  const x=N[i*3],y=N[i*3+1],z=N[i*3+2],q=abs(y)>.9?[1,0,0]:[0,1,0]
  let ax=q[1]*z-q[2]*y,ay=q[2]*x-q[0]*z,az=q[0]*y-q[1]*x
  const l=hypot(ax,ay,az)||1;ax/=l;ay/=l;az/=l
  const bx=y*az-z*ay,by=z*ax-x*az,bz=x*ay-y*ax
  let sum=0,all=0
  for(const [s,t,o] of rays){
   const dx=ax*s+bx*t+x*o,dy=ay*s+by*t+y*o,dz=az*s+bz*t+z*o,w=.25+o
   all+=w
   for(let k=0;k<reach.length;k++){
    // Grazing rays start further out, so a face does not shade itself.
    const far=reach[k]*cell*(o<.3?1.5:1),Y=p[i*3+1]+dy*far
    if(ground!==null&&Y<ground){sum+=w*(1-k*.13);break}
    const hit=slot(p[i*3]+dx*far+x*cell*.6,Y+y*cell*.6,p[i*3+2]+dz*far+z*cell*.6)
    if(hit>=0&&full[hit]){sum+=w*(1-k*.15);break}
   }
  }
  out[i]=min(1,sum/all*1.25)
 }
 return out
}

// Joins parts [{g,colour,kind,glow}] into one geometry the finish can read. Colours stay
// flat: light and dirt are the shader's business.
export function assemble(parts,{ground=0,cells,lamps=parts.some(p=>p.glow),shade=true}={}){
 const shapes=parts.map(({g,colour,kind=5,glow=0},i)=>{
  metric(g)
  const n=g.attributes.position.count,c=new T.Color(colour),rgb=new Float32Array(n*3),grain=g.attributes.grain.array
  // No two boards are cut from the same place or dried to quite the same tone.
  const tone=.94+.12*hash(i*3.7+n),u=hash(i+.3)*9,v=hash(i*1.7+5)*7
  for(let j=0;j<n;j++){rgb[j*3]=c.r*tone;rgb[j*3+1]=c.g*tone;rgb[j*3+2]=c.b*tone;grain[j*2]+=u;grain[j*2+1]+=v}
  if(!g.index)g.setIndex(Array.from({length:n},(_,j)=>j))
  if(!g.attributes.uv)g.setAttribute('uv',new T.BufferAttribute(new Float32Array(n*2),2))
  for(const name of Object.keys(g.attributes))if(!['position','normal','uv','grain'].includes(name))g.deleteAttribute(name)
  g.setAttribute('color',new T.BufferAttribute(rgb,3))
  g.setAttribute('finish',new T.BufferAttribute(new Float32Array(n).fill(kind),1))
  if(lamps)g.setAttribute('glow',new T.BufferAttribute(new Float32Array(n).fill(glow),1))
  return g
 })
 const geo=mergeGeometries(shapes)
 if(!geo)throw Error('Prop parts do not merge')
 for(const g of shapes)g.dispose()
 if(shade){
  const shut=closed(geo,{ground,cells}),f=geo.attributes.finish.array
  for(let i=0;i<shut.length;i++)f[i]+=.9*shut[i]
 }
 return geo
}
