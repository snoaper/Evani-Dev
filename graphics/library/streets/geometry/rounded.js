import * as T from 'three'

// Lenses, barrels and rings are modelled with eight to sixteen sides. Up close
// their outline shows every corner. This makes one finer list of triangles for
// the first level: each edge gets a middle that bulges the way its two normals
// say, each triangle becomes four. Hard edges stay straight, so nothing opens
// up and no plate turns into a cushion. The model itself, which hits and torn
// pieces are worked out from, keeps its vertices at the front, untouched.
const same=(a,b,c,d,e,f)=>a*d+b*e+c*f>.97
/** @param {T.BufferGeometry} g
 * @returns {{geometry:T.BufferGeometry,list:Uint32Array,error:number}|null} error: how far the outline moved, in metres. */
export function rounded(g){
 const P=g.attributes.position.array,N=g.attributes.normal.array,ix=g.index.array,n=g.attributes.position.count
 const place=new Map(),spot=new Uint32Array(n)
 for(let i=0;i<n;i++){
   const key=Math.round(P[3*i]*2000)+','+Math.round(P[3*i+1]*2000)+','+Math.round(P[3*i+2]*2000)
   let k=place.get(key)
   if(k===undefined)place.set(key,k=place.size)
   spot[i]=k
 }
 // Every edge once, whichever patches meet there. It is hard if they disagree
 // about a normal, and open if only one of them has it.
 const edges=new Map(),size=place.size
 const edgeOf=(i,j)=>{
   if(spot[i]>spot[j]){const k=i;i=j;j=k}
   const key=spot[i]*size+spot[j]
   let e=edges.get(key)
   if(!e)edges.set(key,e={i,j,uses:0,hard:false,x:0,y:0,z:0})
   else if(!same(N[3*i],N[3*i+1],N[3*i+2],N[3*e.i],N[3*e.i+1],N[3*e.i+2])||!same(N[3*j],N[3*j+1],N[3*j+2],N[3*e.j],N[3*e.j+1],N[3*e.j+2]))e.hard=true
   return e
 }
 for(let t=0;t<ix.length;t+=3)for(let k=0;k<3;k++){
   const i=ix[t+k],j=ix[t+(k+1)%3]
   if(spot[i]!==spot[j])edgeOf(i,j).uses++
 }
 let error=0
 for(const e of edges.values()){
   const a=3*e.i,b=3*e.j,x=P[b]-P[a],y=P[b+1]-P[a+1],z=P[b+2]-P[a+2]
   e.x=(P[a]+P[b])/2;e.y=(P[a+1]+P[b+1])/2;e.z=(P[a+2]+P[b+2])/2
   if(e.hard||e.uses<2)continue
   // The middle of the cubic that leaves both ends at right angles to the normal.
   const u=(x*N[a]+y*N[a+1]+z*N[a+2])/8,v=-(x*N[b]+y*N[b+1]+z*N[b+2])/8
   const X=-u*N[a]-v*N[b],Y=-u*N[a+1]-v*N[b+1],Z=-u*N[a+2]-v*N[b+2]
   const move=Math.hypot(X,Y,Z),keep=Math.min(1,.11*Math.hypot(x,y,z)/Math.max(move,1e-9))
   e.x+=X*keep;e.y+=Y*keep;e.z+=Z*keep
   error=Math.max(error,move*keep)
 }
 if(error<.003)return null
 const made=new Map(),pairs=[]
 const middle=(i,j)=>{
   const lo=Math.min(i,j),hi=Math.max(i,j),key=lo*n+hi
   let k=made.get(key)
   if(k===undefined){made.set(key,k=n+pairs.length);pairs.push([lo,hi])}
   return k
 }
 const list=new Uint32Array(ix.length*4)
 for(let t=0,o=0;t<ix.length;t+=3){
   const a=ix[t],b=ix[t+1],c=ix[t+2],ab=middle(a,b),bc=middle(b,c),ca=middle(c,a)
   for(const i of [a,ab,ca,ab,b,bc,ca,bc,c,ab,bc,ca])list[o++]=i
 }
 const geometry=new T.BufferGeometry()
 for(const [key,at] of Object.entries(g.attributes)){
   if(at.isInterleavedBufferAttribute||at.isInstancedBufferAttribute)continue
   const w=at.itemSize,from=at.array,to=new from.constructor((n+pairs.length)*w)
   to.set(from)
   for(let q=0;q<pairs.length;q++){
     const [i,j]=pairs[q],o=(n+q)*w
     for(let k=0;k<w;k++)to[o+k]=(from[i*w+k]+from[j*w+k])/2
     if(key==='position'&&spot[i]!==spot[j]){const e=edgeOf(i,j);to[o]=e.x;to[o+1]=e.y;to[o+2]=e.z}
     if(key==='normal'){const l=Math.hypot(to[o],to[o+1],to[o+2])||1;to[o]/=l;to[o+1]/=l;to[o+2]/=l}
   }
   geometry.setAttribute(key,new T.BufferAttribute(to,w,at.normalized))
 }
 geometry.boundingSphere=g.boundingSphere?.clone()??null
 return {geometry,list,error}
}
