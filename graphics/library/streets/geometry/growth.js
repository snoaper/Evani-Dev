import * as T from 'three'
import {noise,smooth,pi,tau,shell,vein,bone,plum,violet,cold} from './palette.js'

const V=T.Vector3,{sin,cos,abs,min,max,sqrt,exp,ceil,floor}=Math
const tone=new T.Color(),other=new T.Color()

/** @param {boolean} [clear] whether light goes through it */
export function lot(clear=false){
 return {pos:[],nor:[],col:[],own:[],axis:[],idx:[],clear}
}
export function weave(l,material,name){
 if(!l.idx.length)return null
 const g=new T.BufferGeometry()
 g.setAttribute('position',new T.Float32BufferAttribute(l.pos,3))
 g.setAttribute('normal',new T.Float32BufferAttribute(l.nor,3))
 g.setAttribute('color',new T.Float32BufferAttribute(l.col,3))
 if(l.clear){
   g.setAttribute('gel',new T.Float32BufferAttribute(l.own,4))
   g.setAttribute('axis',new T.Float32BufferAttribute(l.axis,3))
 }else g.setAttribute('ember',new T.Float32BufferAttribute(l.own,1))
 g.setIndex(l.idx)
 const mesh=new T.Mesh(g,material)
 mesh.name=name
 mesh.castShadow=mesh.receiveShadow=true
 mesh.matrixAutoUpdate=false
 g.computeBoundingSphere()
 return mesh
}

// An even walk along a smooth curve, with a frame that does not spin.
export function spine(points,step,least=5){
 const c=new T.CatmullRomCurve3(points.map(p=>new V(p[0],p[1],p[2])),false,'centripetal')
 c.arcLengthDivisions=max(48,points.length*18)
 const reach=c.getLength(),n=max(least,ceil(reach/step)),at=c.getSpacedPoints(n),out=[]
 const d=new V(),s=new V(0,0,1)
 for(let i=0;i<=n;i++){
   d.subVectors(at[min(n,i+1)],at[max(0,i-1)]).normalize()
   if(!i&&abs(d.z)>.8)s.set(1,0,0)
   s.addScaledVector(d,-s.dot(d)).normalize()
   out.push({p:at[i],d:d.clone(),s:s.clone(),u:new V().crossVectors(d,s),t:i/n,l:reach*i/n})
 }
 return Object.assign(out,{reach})
}

// A skin round a spine. form(ring,j) gives radius, angle, and then for flesh a shade and a
// light, for gel a strength. size: the scale of what is seen inside a gel.
/** @param {any} o @param {any[]} path @param {number} m @param {(q:any,j:number)=>number[]} form @param {any} [look] */
export function sweep(o,path,m,form,{paint,kind=0,size=1,wrap=true}={}){
 const n=path.length,base=o.pos.length/3,P=new Float32Array(n*m*3),data=new Float32Array(n*m*4)
 for(let i=0;i<n;i++)for(let j=0;j<m;j++){
   const {p,s,u}=path[i],[r,a,shade=1,light=0]=form(path[i],j),x=cos(a)*r,y=sin(a)*r,q=(i*m+j)*3
   P[q]=p.x+s.x*x+u.x*y;P[q+1]=p.y+s.y*x+u.y*y;P[q+2]=p.z+s.z*x+u.z*y
   data.set([x,y,shade,light],(i*m+j)*4)
 }
 for(let i=0;i<n;i++)for(let j=0;j<m;j++){
   const q=(i*m+j)*3,k=(i*m+j)*4,a=(min(n-1,i+1)*m+j)*3,b=(max(0,i-1)*m+j)*3
   const c=(i*m+(wrap?(j+1)%m:min(m-1,j+1)))*3,d=(i*m+(wrap?(j+m-1)%m:max(0,j-1)))*3
   const ux=P[a]-P[b],uy=P[a+1]-P[b+1],uz=P[a+2]-P[b+2],vx=P[c]-P[d],vy=P[c+1]-P[d+1],vz=P[c+2]-P[d+2]
   let x=vy*uz-vz*uy,y=vz*ux-vx*uz,z=vx*uy-vy*ux
   const w=sqrt(x*x+y*y+z*z),t=path[i].d,flip=i>n/2?1:-1
   if(w<1e-9){x=t.x*flip;y=t.y*flip;z=t.z*flip}else{x/=w;y/=w;z/=w}
   o.pos.push(P[q],P[q+1],P[q+2]);o.nor.push(x,y,z)
   const [r,g,l]=paint(path[i],j,data[k+2])
   o.col.push(r,g,l)
   if(o.clear){
     o.own.push(path[i].l/size,data[k]/size,data[k+1]/size,kind+.9*min(1,max(0,data[k+2])))
     o.axis.push(t.x,t.y,t.z)
   }else o.own.push(data[k+3])
 }
 for(let i=0;i<n-1;i++)for(let j=0;j<(wrap?m:m-1);j++){
   const a=base+i*m+j,b=base+i*m+(j+1)%m,c=a+m,d=b+m
   o.idx.push(a,b,c,b,d,c)
 }
}
const taper=r=>typeof r==='function'?r:Array.isArray(r)?t=>r[0]+(r[1]-r[0])*t:()=>r
// Two paints of one body, the second one in every other sinew.
const dye=(a,b)=>(q,j,shade,share=0)=>{
 tone.set(a);if(share)tone.lerp(other.set(b),share)
 return [tone.r*shade,tone.g*shade,tone.b*shade]
}

// A limb. r: radius, or [start,end], or a function of the share of the way. knots: where it
// swells. detail 1 is what a tall one needs next to the road.
export function sinew(k,colour,points,r,{cords=5,twist=1,seed=1,knots=[],swell=.2,second=vein,ember=0,detail=1,flare=0,step=.42}={}){
 const size=taper(r),mid=size(.4),path=spine(points,max(.05,mid*step/detail),7)
 const per=detail>.8?6:detail>.5?5:3,m=cords*per,offs=per===6?[-.5,-.36,-.18,0,.18,.36]:per===5?[-.5,-.32,-.1,.1,.32]:[-.5,-.16,.16]
 const strand=Array.from({length:cords},(_,c)=>({fat:.84+.32*noise(seed*3.1+c*1.7),phase:noise(seed+c*5.3)*tau,beat:.5+noise(seed+c*2.9),share:c%2?.55+.3*noise(seed+c):.12*noise(seed*2+c)}))
 const body=offs.map(o=>sqrt(1-3.24*o*o))
 const paint=dye(colour,second)
 sweep(k.flesh,path,m,(q,j)=>{
   const c=strand[floor(j/per)],lobe=body[j%per],l=q.l/mid
   let R=size(q.t)
   for(const at of knots)R*=1+swell*exp(-(((q.t-at)*path.reach/mid)**2)*.16)
   if(flare)R*=1+flare*exp(-l*.55)
   const fat=c.fat*(1+.15*sin(l*c.beat*.55+c.phase)),fibre=.02*sin(l*1.7+j*2.1+c.phase)
   const a=tau*((floor(j/per)+offs[j%per])/cords)+twist*l*.42+.25*sin(l*.21+seed)
   const deep=smooth(.43,.86,lobe)
   return [R*(.73+.31*lobe*fat+fibre),a,.36+.64*deep,ember*(1-deep)]
 },{paint:(q,j,shade)=>paint(q,j,shade,strand[floor(j/per)].share)})
 return path
}

// A horn: ringed near its root, drawn out to a point.
export function horn(k,points,r,{colour=bone,sides=9,detail=1,seed=0}={}){
 const path=spine(points,max(.03,r*.7/detail),6)
 sweep(k.gel,path,sides,(q,j)=>{
   const t=q.t,ring=1+.05*(1-t)*sin(q.l/r*5.2+seed)
   return [max(.0015,r*(1-t)**.72*ring*(1+.05*cos(3*tau*j/sides))),tau*j/sides+t*.7,1-t]
 },{kind:3,size:r,paint:(q,j,s)=>{tone.set(colour).multiplyScalar(.16+.84*s**.8);return [tone.r,tone.g,tone.b]}})
}

// A gland, or any other blister with light in it. dir: its long axis.
export function gland(k,x,y,z,r,{long=1.3,dir=[0,1,0],colour=violet,strength=.8,sides=10}={}){
 const d=new V(dir[0],dir[1],dir[2]).normalize().multiplyScalar(r*long)
 const path=spine([[x-d.x,y-d.y,z-d.z],[x,y,z],[x+d.x,y+d.y,z+d.z]],r*long*2/max(6,sides-2),6)
 tone.set(colour);const rgb=[tone.r,tone.g,tone.b]
 sweep(k.gel,path,sides,(q,j)=>{const v=2*q.t-1;return [max(.001,r*sqrt(max(0,1-v*v))),tau*j/sides,strength]},{kind:2,size:r,paint:()=>rgb})
}

// A membrane or a jet that light runs along. strength: number or function of the share.
export function lumen(k,points,r,{colour=cold,strength=.8,sides=14,step=.8,size=null,arc=null}={}){
 const of=taper(r),bright=taper(strength),path=spine(points,max(.05,of(.4)*step),6)
 tone.set(colour);const rgb=[tone.r,tone.g,tone.b]
 sweep(k.gel,path,sides,(q,j)=>[max(.001,of(q.t)),arc?arc[0]+(arc[1]-arc[0])*j/(sides-1):tau*j/sides,bright(q.t)],{kind:0,size:size??of(.4),paint:()=>rgb,wrap:!arc})
 return path
}

// Five recurved collectors round a pod. y: the ground or the ledge it stands on. wall: the
// local z of the front it climbs, so that its roots find something to hold.
export function bloom(k,x,y,z,h,seed,wall=null){
 const angle=seed*2.39,q=k.fine*min(1,max(.56,h/15)),lean=[.07*h*cos(seed*1.7),.05*h*sin(seed*2.3)]
 const at=(u,v,a)=>[x+cos(a)*u*h+lean[0]*v*v,y+v*h,z+sin(a)*u*h+lean[1]*v*v]
 // The pod: five valves. Low down they are grown together, higher up they part.
 const belly=t=>.185*h*(t<.42?.66+.34*sin(t/.42*pi/2):.17+.83*(1-smooth(.42,1.06,t)))
 const trunk=spine([[...at(0,-.09,0)],[...at(0,.16,0)],[...at(0,.42,0)],[...at(0,.75,0)]],h*(q>.8?.031:.05),8)
 const per=q>.8?8:q>.5?6:4,edge=per===8?[-.5,-.42,-.3,-.15,0,.15,.3,.42]:per===6?[-.5,-.4,-.2,0,.2,.4]:[-.5,-.3,0,.3]
 const flesh=dye(vein,shell)
 sweep(k.flesh,trunk,5*per,(s,j)=>{
   const o=edge[j%per],lobe=floor(j/per),seam=exp(-(((abs(o)-.5)/.085)**2)),open=smooth(.24,.7,s.t)
   const ribs=.025*sin(o*21+lobe)+.03*sin(s.t*17+lobe*2.1+seed)*(1-seam)
   const r=belly(s.t)*(1.02-.1*o*o*4+ribs-seam*(.07+.30*open))
   return [r,angle+tau*(lobe+.5+o)/5+.35*s.t,(.3+.7*(1-seam))*(.55+.45*smooth(0,.25,s.t)),-1.3*seam*open]
 },{paint:(s,j,shade)=>flesh(s,j,shade,.35+.4*abs(edge[j%per]*2)+.2*(1-s.t))})
 const heart=trunk.slice(floor(trunk.length*.2))
 tone.set(violet);const glow=[tone.r,tone.g,tone.b]
 sweep(k.gel,heart,q>.8?18:12,(s,j)=>[max(.002,belly(s.t)*.8*(s.t>.98?.5:1)),tau*j/(q>.8?18:12),.35+.5*s.t],{kind:2,size:.15*h,paint:()=>glow})
 for(let i=0;i<5;i++){
   const a=angle+i*tau/5,top=.57+.39*noise(seed+i),span=.16+.1*noise(i),wave=.5*(noise(seed*3+i)-.5)
   const p=(u,v,b=0)=>at(u*span,v*top,a+b)
   const limb=[p(.78,-.05,wave),p(1.02,.17,wave*.5),p(1.1,.42),p(1.06,.64,-wave*.3),p(.9,.84,-wave*.4),p(.62,.965)]
   sinew(k,i%2?plum:shell,limb,t=>h*(.05-.031*t*t),{cords:4,twist:.8,seed:seed*7+i,knots:[.56],swell:.24,detail:q,flare:.35,second:vein,step:.46})
   horn(k,[p(.78,.905),p(.6,.99),p(.45,1.05),p(.36,1.13)],h*.027,{seed:i,detail:q,sides:q>.7?9:6})
   // Light organs on the palm of the finger, thorns on its back.
   for(let j=0;j<3;j++){
     const v=.66+.085*j,o=p(.93-.15*j,v),c=.017*h*(1-.22*j)
     gland(k,o[0]-cos(a)*h*.026,o[1],o[2]-sin(a)*h*.026,c,{long:1.7,dir:[-.35*cos(a),1,-.35*sin(a)],sides:q>.7?8:6})
     if(q>.5){
       const s=.3+.15*j+.04*noise(i+j),f=p(1.1,s),e=p(1.1+.34*(1-.2*j),s+.075)
       horn(k,[f,[(f[0]+e[0])/2,(f[1]+e[1])/2-.006*h,(f[2]+e[2])/2],e],h*.013,{seed:j,sides:6,detail:.7,colour:0x8d6f8c})
     }
   }
 }
 // Roots over the ground, or over the front of the house.
 const n=k.fine>.6?7:4
 for(let i=0;i<n;i++){
   const a=angle+.4+i*tau/n+.5*(noise(seed+i*3)-.5),far=(.27+.2*noise(seed*2+i))*h,bend=.5*(noise(i+seed*5)-.5)
   const go=(d,up,b=0)=>wall===null?[x+cos(a+b)*d,y+up,z+sin(a+b)*d]:[x+cos(a+b)*d,y+.1*h+sin(a+b)*d*1.15,max(wall-.05,wall+.12*up)]
   const line=wall===null?[go(.1*h,.14*h),go(.18*h,.055*h,bend*.3),go(.62*far+.04*h,.022*h,bend),go(far,-.012*h,bend*1.6)]:[go(.1*h,.5*h),go(.2*h,.14*h,bend*.3),go(.7*far+.06*h,.05*h,bend),go(1.25*far,-.03*h,bend*1.7)]
   sinew(k,i%2?shell:plum,line,t=>h*(.03-.022*t),{cords:3,twist:1.2,seed:seed+i*2.3,detail:q*.8,flare:.5,step:.6})
 }
}

// What is left of a block after straight breaks: planes [nx,ny,nz,distance] cut it down.
export function hew(w,h,d,cuts){
 const X=w/2,Y=h/2,Z=d/2
 let faces=[[[X,-Y,-Z],[X,Y,-Z],[X,Y,Z],[X,-Y,Z]],[[-X,-Y,Z],[-X,Y,Z],[-X,Y,-Z],[-X,-Y,-Z]],[[-X,Y,-Z],[-X,Y,Z],[X,Y,Z],[X,Y,-Z]],
   [[-X,-Y,Z],[-X,-Y,-Z],[X,-Y,-Z],[X,-Y,Z]],[[-X,-Y,Z],[X,-Y,Z],[X,Y,Z],[-X,Y,Z]],[[X,-Y,-Z],[-X,-Y,-Z],[-X,Y,-Z],[X,Y,-Z]]]
 for(const [a,b,c,far] of cuts){
   const next=[],rim=[],over=p=>a*p[0]+b*p[1]+c*p[2]-far
   for(const f of faces){
     const keep=[]
     for(let i=0;i<f.length;i++){
       const p=f[i],q=f[(i+1)%f.length],s=over(p),t=over(q)
       if(s<=0)keep.push(p)
       if(s*t<0){const e=s/(s-t),x=[p[0]+(q[0]-p[0])*e,p[1]+(q[1]-p[1])*e,p[2]+(q[2]-p[2])*e];keep.push(x);rim.push(x)}
     }
     if(keep.length>2)next.push(keep)
   }
   if(rim.length>2){
     const m=rim.reduce((s,p)=>[s[0]+p[0]/rim.length,s[1]+p[1]/rim.length,s[2]+p[2]/rim.length],[0,0,0])
     const n=new V(a,b,c).normalize(),e=new V(rim[0][0]-m[0],rim[0][1]-m[1],rim[0][2]-m[2]).normalize(),f=new V().crossVectors(n,e)
     const turn=p=>Math.atan2((p[0]-m[0])*f.x+(p[1]-m[1])*f.y+(p[2]-m[2])*f.z,(p[0]-m[0])*e.x+(p[1]-m[1])*e.y+(p[2]-m[2])*e.z)
     const ring=rim.map(p=>[turn(p),p]).sort((p,q)=>p[0]-q[0]).filter((p,i,all)=>!i||p[0]-all[i-1][0]>1e-4).map(p=>p[1])
     if(ring.length>2)next.push(ring)
   }
   faces=next
 }
 return faces
}
const place=new T.Matrix4(),turn=new T.Quaternion(),euler=new T.Euler(),spot=new V(),face=new V(),edge=new V(),one=new V(1,1,1)
// Puts flat faces into a mesh. own: what the mesh wants to know besides position and colour.
export function set(o,faces,colour,x,y,z,ry=0,rx=0,rz=0,{own=null,shade=null}={}){
 place.compose(spot.set(x,y,z),turn.setFromEuler(euler.set(rx,ry,rz,'YXZ')),one)
 tone.set(colour)
 for(const f of faces){
   const P=f.map(p=>new V(p[0],p[1],p[2]).applyMatrix4(place)),base=o.pos.length/3
   face.set(0,0,0)
   for(let i=1;i+1<P.length;i++)face.add(edge.subVectors(P[i],P[0]).cross(spot.subVectors(P[i+1],P[0])))
   if(face.lengthSq()<1e-14)continue
   face.normalize()
   P.forEach((p,i)=>{
     const s=shade?shade(p,face):1
     o.pos.push(p.x,p.y,p.z);o.nor.push(face.x,face.y,face.z);o.col.push(tone.r*s,tone.g*s,tone.b*s)
     if(o.clear){const e=own(f[i],face);o.own.push(e[0],e[1],e[2],e[3]);o.axis.push(e[4],e[5],e[6])}else o.own.push(0)
   })
   for(let i=1;i+1<P.length;i++)o.idx.push(base,base+i,base+i+1)
 }
}

// One crystal of clear ice: six unequal sides, a point made of slanting faces, a foot that
// breaks off. dir: which way it grew.
export function crystal(k,x,y,z,r,l,dir,seed){
 const cuts=[]
 for(let i=0;i<6;i++){
   const a=i*tau/6+.16*(noise(seed+i)-.5),far=r*(.78+.3*noise(seed*3+i))
   cuts.push([cos(a),0,sin(a),far])
   const s=.42+.24*noise(seed*5+i),c=sqrt(1-s*s)
   cuts.push([cos(a)*c,s,sin(a)*c,l*s*(.93+.09*noise(seed*7+i))])
 }
 const faces=hew(r*3,l*2,r*3,cuts),d=new V(dir[0],dir[1],dir[2]).normalize()
 turn.setFromUnitVectors(new V(0,1,0),d);euler.setFromQuaternion(turn,'YXZ')
 set(k.gel,faces,0xbfe9ee,x,y,z,euler.y,euler.x,euler.z,{own:p=>[p[1]/r,p[0]/r,p[2]/r,1+.9*min(1,max(0,1-p[1]/l)),d.x,d.y,d.z]})
}
// A tuft of them round one tall one.
export function geode(k,x,y,z,r,l,seed,n=6){
 crystal(k,x,y-.12*l,z,r,l*1.12,[.24*(noise(seed)-.5),1,.24*(noise(seed+2)-.5)],seed)
 for(let i=0;i<n;i++){
   const a=i*tau/n+noise(seed+i)*.9,lean=.35+.5*noise(seed*2+i),s=.34+.42*noise(seed*4+i)
   crystal(k,x+cos(a)*r*.7,y-.1*l,z+sin(a)*r*.7,r*(.3+.34*s),l*s,[cos(a)*lean,1,sin(a)*lean],seed+i*3.7)
 }
}
