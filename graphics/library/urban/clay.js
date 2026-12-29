// Statues are modelled like clay: rounded limbs and lumps are pressed into one another
// on a grid, and a net is then drawn over the surface. The parts melt together where
// they meet, so a figure has one skin. Nothing in here needs a browser or the engine.
const {min,max,abs,hypot,exp,log,floor,ceil,sin,cos,atan2,PI}=Math
const mix=(a,b,t)=>a+(b-a)*t

// Points on a smooth curve through all of \`points\`, with their widths.
export function curve(points,steps=4){
 const out=[],at=i=>points[max(0,min(points.length-1,i))]
 for(let i=0;i<points.length-1;i++){
   const [a,b,c,d]=[at(i-1),at(i),at(i+1),at(i+2)]
   for(let j=0;j<steps;j++){
     const t=j/steps
     out.push(b.map((_,n)=>.5*(2*b[n]+(c[n]-a[n])*t+(2*a[n]-5*b[n]+4*c[n]-d[n])*t*t+(3*b[n]-a[n]-3*c[n]+d[n])*t*t*t)))
   }
 }
 out.push([...points.at(-1)])
 return out
}
// Every part adds exp(-soft*distance) to the nodes around it, and the skin is
// where the sum is one. \`soft\` is how sharply a part keeps its own shape.
export function model(build,cell=.06){
 const parts=[]
 const add=(lo,hi,soft,d)=>parts.push({lo,hi,soft,d})
 const limb=(a,b,ra,rb=ra,soft=26)=>{
   const u=b.map((v,i)=>v-a[i]),l=max(1e-6,u[0]*u[0]+u[1]*u[1]+u[2]*u[2]),r=max(ra,rb)
   add(a.map((v,i)=>min(v,b[i])-r),a.map((v,i)=>max(v,b[i])+r),soft,(x,y,z)=>{
     const X=x-a[0],Y=y-a[1],Z=z-a[2],h=min(1,max(0,(X*u[0]+Y*u[1]+Z*u[2])/l))
     return hypot(X-u[0]*h,Y-u[1]*h,Z-u[2]*h)-mix(ra,rb,h)
   })
 }
 // An egg about c. \`axis\` is where its first radius points, \`side\` its third.
 const lump=(c,r,axis=[1,0,0],side=[0,0,1],soft=26)=>{
   const n=hypot(...axis),A=axis.map(v=>v/n),k=A[0]*side[0]+A[1]*side[1]+A[2]*side[2]
   let C=side.map((v,i)=>v-A[i]*k);const m=hypot(...C);C=C.map(v=>v/m)
   const B=[C[1]*A[2]-C[2]*A[1],C[2]*A[0]-C[0]*A[2],C[0]*A[1]-C[1]*A[0]]
   const e=[0,1,2].map(i=>hypot(A[i]*r[0],B[i]*r[1],C[i]*r[2]))
   add(c.map((v,i)=>v-e[i]),c.map((v,i)=>v+e[i]),soft,(x,y,z)=>{
     const X=x-c[0],Y=y-c[1],Z=z-c[2]
     const a=(X*A[0]+Y*A[1]+Z*A[2])/r[0],b=(X*B[0]+Y*B[1]+Z*B[2])/r[1],q=(X*C[0]+Y*C[1]+Z*C[2])/r[2]
     const p=hypot(a,b,q),g=hypot(a/r[0],b/r[1],q/r[2])
     return g<1e-6?-min(...r):p*(p-1)/g
   })
 }
 // Rows of [x,y,z,radius] joined by a smooth curve.
 const cord=(rows,soft=30,steps=3)=>{
   const p=curve(rows,steps)
   for(let i=1;i<p.length;i++)limb(p[i-1].slice(0,3),p[i].slice(0,3),max(.004,p[i-1][3]),max(.004,p[i][3]),soft)
 }
 // Hanging cloth from a to b: a cone whose folds deepen toward the hem.
 const cloth=(a,b,ra,rb,{folds=9,deep=.16,flat=1,turn=0,soft=34}={})=>{
   const R=max(ra,rb)*(1+deep),h=b[1]-a[1]
   add([min(a[0],b[0])-R,min(a[1],b[1])-.04,min(a[2],b[2])-R],[max(a[0],b[0])+R,max(a[1],b[1])+.04,max(a[2],b[2])+R],soft,(x,y,z)=>{
     const t=min(1,max(0,(y-a[1])/h)),X=x-mix(a[0],b[0],t),Z=(z-mix(a[2],b[2],t))/flat,w=atan2(X,Z)+turn
     const fold=sin(w*folds+1.4*sin(w*2.)+t*1.3)*.62+sin(w*folds*.53+2.1-t*2.)*.38
     return max((hypot(X,Z)-mix(ra,rb,t**1.25)*(1+deep*t*fold))*.86*min(1,flat+.2),abs(y-(a[1]+b[1])*.5)-abs(h)*.5)
   })
 }
 build({limb,lump,cord,cloth})

 const reach=p=>4.2/p.soft
 const lo=[0,1,2].map(i=>min(...parts.map(p=>p.lo[i]-reach(p)))-cell)
 const n=[0,1,2].map(i=>ceil((max(...parts.map(p=>p.hi[i]+reach(p)))-lo[i])/cell)+2)
 const X=n[0],XY=n[0]*n[1],sum=new Float32Array(XY*n[2])
 for(const p of parts){
   const m=reach(p)
   const from=p.lo.map((v,i)=>max(0,floor((v-m-lo[i])/cell))),to=p.hi.map((v,i)=>min(n[i]-1,ceil((v+m-lo[i])/cell)))
   for(let k=from[2];k<=to[2];k++)for(let j=from[1];j<=to[1];j++)for(let i=from[0];i<=to[0];i++){
     const d=p.d(lo[0]+i*cell,lo[1]+j*cell,lo[2]+k*cell)*p.soft
     if(d<4.2)sum[i+j*X+k*XY]+=exp(-max(d,-9))
   }
 }
 const field=v=>log(v+1e-5)
 const net=new Int32Array(sum.length).fill(-1),pos=[],hollow=[],index=[]
 const corners=[0,1,X,X+1,XY,XY+1,XY+X,XY+X+1]
 const edges=[[0,1],[2,3],[4,5],[6,7],[0,2],[1,3],[4,6],[5,7],[0,4],[1,5],[2,6],[3,7]]
 const bit=(c,axis)=>c>>axis&1
 // How much of the way out of a crease is filled with other clay.
 const probe=(x,y,z)=>{
   const i=(x-lo[0])/cell,j=(y-lo[1])/cell,k=(z-lo[2])/cell,a=floor(i),b=floor(j),c=floor(k)
   if(a<0||b<0||c<0||a>=n[0]-1||b>=n[1]-1||c>=n[2]-1)return 0
   const u=i-a,v=j-b,w=k-c,o=a+b*X+c*XY,s=q=>sum[o+corners[q]]
   return mix(mix(mix(s(0),s(1),u),mix(s(2),s(3),u),v),mix(mix(s(4),s(5),u),mix(s(6),s(7),u),v),w)
 }
 for(let k=0;k<n[2]-1;k++)for(let j=0;j<n[1]-1;j++)for(let i=0;i<n[0]-1;i++){
   const o=i+j*X+k*XY
   let inside=0
   for(const c of corners)if(sum[o+c]>1)inside++
   if(!inside||inside===8)continue
   let x=0,y=0,z=0,hits=0
   for(const [a,b] of edges){
     const s=field(sum[o+corners[a]]),t=field(sum[o+corners[b]])
     if((s>0)===(t>0))continue
     const f=s/(s-t)
     x+=mix(bit(a,0),bit(b,0),f);y+=mix(bit(a,1),bit(b,1),f);z+=mix(bit(a,2),bit(b,2),f);hits++
   }
   net[o]=pos.length/3
   pos.push(lo[0]+(i+x/hits)*cell,lo[1]+(j+y/hits)*cell,lo[2]+(k+z/hits)*cell)
 }
 // One face for every grid edge that goes through the skin.
 for(let k=1;k<n[2]-1;k++)for(let j=1;j<n[1]-1;j++)for(let i=1;i<n[0]-1;i++){
   const o=i+j*X+k*XY,here=sum[o]>1
   for(const [step,u,v] of [[1,X,XY],[X,XY,1],[XY,1,X]]){
     if(sum[o+step]>1===here)continue
     const q=[net[o-u-v],net[o-v],net[o],net[o-u]]
     if(here)index.push(q[0],q[1],q[2],q[0],q[2],q[3]);else index.push(q[0],q[2],q[1],q[0],q[3],q[2])
   }
 }
 // Normals from the faces, weighted by area.
 const nor=new Float32Array(pos.length)
 for(let t=0;t<index.length;t+=3){
   const [a,b,c]=[index[t]*3,index[t+1]*3,index[t+2]*3]
   const ux=pos[b]-pos[a],uy=pos[b+1]-pos[a+1],uz=pos[b+2]-pos[a+2],vx=pos[c]-pos[a],vy=pos[c+1]-pos[a+1],vz=pos[c+2]-pos[a+2]
   const nx=uy*vz-uz*vy,ny=uz*vx-ux*vz,nz=ux*vy-uy*vx
   for(const q of [a,b,c]){nor[q]+=nx;nor[q+1]+=ny;nor[q+2]+=nz}
 }
 for(let i=0;i<pos.length;i+=3){
   const l=hypot(nor[i],nor[i+1],nor[i+2])||1
   nor[i]/=l;nor[i+1]/=l;nor[i+2]/=l
   let shut=0
   for(const h of [1.3,2.6,4.6])shut+=min(1,probe(pos[i]+nor[i]*h*cell,pos[i+1]+nor[i+1]*h*cell,pos[i+2]+nor[i+2]*h*cell)*(.5+h*.35))
   hollow.push(min(1,shut/3))
 }
 return {pos:new Float32Array(pos),nor,index:new Uint32Array(index),hollow:new Float32Array(hollow)}
}
