import {noise,smooth,pi,tau,shell,vein,bone,plum,soot,cold,violet} from './palette.js'
import {bloom,gland,horn,lumen,sinew,spine,sweep} from './growth.js'
import * as T from 'three'

// The works that carry the water off: the siphon over the lake of the Retiro and the cold
// channel along the Prado. Both are grown. A body of sinews carries a membrane, the light
// runs in the water behind it, and what holds the whole thing up has roots.
const {sin,cos,min,max,abs,exp}=Math
const cordTone=new T.Color(),cordOther=new T.Color()

// An icicle: the channel is cold enough to freeze what drips from it.
export function icicle(k,x,y,z,r,l,seed){
 const path=spine([[x,y,z],[x+.04*(noise(seed)-.5),y-l*.5,z],[x+.07*(noise(seed+1)-.5),y-l,z]],l/6,5)
 cordTone.set(0xbfe9ee);const rgb=[cordTone.r,cordTone.g,cordTone.b]
 sweep(k.gel,path,6,(q,j)=>[max(.002,r*(1-q.t)**.8*(1+.18*sin(q.l/r*1.9+seed))),tau*j/6,.55*(1-q.t)],{kind:1,size:r*1.4,paint:()=>rgb})
}

export function siphon(k){
 const at=a=>[-13-29*cos(a),8+25*sin(a),-34.5+7.5*cos(a)],line=[[-42.4,1.5,-26.8]]
 for(let j=0;j<=16;j++)line.push(at(j*pi/16))
 line.push([16.4,1.5,-42.2])
 const teeth=Array.from({length:11},(_,i)=>(2*i+1)*pi/22),share=a=>.075+.85*a/pi
 // The arch itself, two runners that wind round it, and under it the vessel that glows.
 const body=sinew(k,shell,line,t=>1.22-.3*t,{cords:7,twist:.55,seed:4,knots:teeth.map(share),swell:.13,ember:.5,step:.5,flare:.5})
 for(const [turns,from,r] of [[4.2,.6,.26],[-3.4,2.8,.2]]){
   const wind=[]
   for(let i=2;i<body.length-1;i+=3){const q=body[i],a=from+turns*tau*q.t,w=(1.3-.3*q.t)*(1+.12*sin(q.t*31+from));wind.push([q.p.x+(q.s.x*cos(a)+q.u.x*sin(a))*w,q.p.y+(q.s.y*cos(a)+q.u.y*sin(a))*w,q.p.z+(q.s.z*cos(a)+q.u.z*sin(a))*w])}
   sinew(k,plum,wind,r,{cords:3,seed:from,detail:.6*k.fine,step:1.5})
 }
 lumen(k,line.slice(1,-1).map(([x,y,z])=>[x,y-.62,z+.66]),t=>.74-.16*t,{strength:t=>.9*smooth(0,.06,t)*smooth(0,.06,1-t),sides:12,step:.7})
 // Fangs under the arch, each in its own gum, with threads of slime from one to the next.
 let last=null
 teeth.forEach((a,i)=>{
   const [x,y,z]=at(a),c=cos(a),size=.86+.3*noise(i+5),end=[x+.95*c+.7*c,y-5.64*size,z+2.7]
   sinew(k,vein,[[x,y-.3,z+.2],[x+.12*c,y-1.25,z+.72],[x+.3*c,y-2.1,z+1.22]],t=>.86-.3*t,{cords:5,twist:1.4,seed:i,detail:.7*k.fine,close:true,second:shell})
   horn(k,[[x+.2*c,y-1.5,z+.95],[x+.42*c,y-2.9,z+1.72],[x+.72*c,y-4.3*size,z+2.3],end],.5,{seed:i,sides:12})
   for(const s of [-1,1])horn(k,[[x+s*.55,y-1.1,z+.5],[x+s*.8,y-1.9,z+.95],[x+s*.72,y-2.6,z+1.2]],.16,{seed:i+s,sides:7,detail:.7})
   const hold=[x+.42*c,y-2.7,z+1.66]
   if(last&&k.fine>.6)for(const [sag,rise] of [[1.5,0],[.8,1.1]]){
     const p=[last[0],last[1]+rise,last[2]-rise*.5],q=[hold[0],hold[1]+rise*.8,hold[2]-rise*.4]
     lumen(k,[p,[(p[0]*2+q[0])/3,(p[1]*2+q[1])/3-sag*.86,(p[2]*2+q[2])/3],[(p[0]+q[0]*2)/3,(p[1]+q[1]*2)/3-sag,(p[2]+q[2]*2)/3],q],t=>.022+.05*exp(-((t-.55)**2)*30)+.05*(1-smooth(0,.12,min(t,1-t))),{sides:5,step:9,strength:.5,size:.2})
   }
   last=hold
 })
 k.flow(line.slice(1,-1).map(([x,y,z])=>[x,y-1.42,z+1.29]),38,.83,.056)
}

// The channel follows the museum front high over the entrance. path: its axis, in the frame
// of the place. The frame of a spine along +X has its first axis towards the street and its
// second one down, so the angle 0 looks at the driver and a quarter turn hangs below.
export function channel(k,path,stands){
 const way=spine(path,k.fine>.6?.62:1.3),len=way.reach,bay=x=>.5+.5*cos(tau*(x+91)/9.1)
 const R=q=>1.86*(1+.13*(1-bay(q.p.x))*(.8+.4*noise(Math.floor((q.p.x+91)/9.1)))+.04*sin(q.l*.9))
 // The belly: nine sinews side by side from lip to lip.
 const cords=9,per=k.fine>.6?5:3,offs=per===5?[-.5,-.32,-.1,.12,.32]:[-.5,-.16,.16],m=cords*per+1
 const strand=Array.from({length:cords},(_,c)=>({fat:.8+.4*noise(c*1.7+9),phase:noise(c*5.3)*tau,share:c%2?.6*noise(c+4):.1}))
 const edge=[.05,3.62]
 sweep(k.flesh,way,m,(q,j)=>{
   const c=strand[min(cords-1,Math.floor(j/per))],o=j===m-1?-.5:offs[j%per],lobe=Math.sqrt(1-3.24*o*o),pos=(j===m-1?cords:Math.floor(j/per)+.5+o)/cords
   const a=edge[0]+(edge[1]-edge[0])*(pos+.028*sin(q.l*.31+pos*7)*sin(pi*pos)),deep=smooth(.43,.86,lobe)
   const fat=c.fat*(1+.2*sin(q.l*.47+c.phase))
   return [R(q)*(.86+.2*lobe*fat+.012*sin(q.l*2.3+j)),a,.34+.66*deep,.35*(1-deep)*bay(q.p.x)]
 },{wrap:false,paint:(q,j,shade)=>{cordTone.set(plum).lerp(cordOther.set(vein),strand[min(cords-1,Math.floor(j/per))].share);return [cordTone.r*shade,cordTone.g*shade,cordTone.b*shade]}})
 // The membrane over it bulges between its hoops. Behind it runs the light.
 const hoop=2.05,skin=q=>R(q)*(.9+.045*abs(sin(pi*q.l/hoop)))
 cordTone.set(cold);const rgb=[cordTone.r,cordTone.g,cordTone.b]
 const sides=k.fine>.6?20:11
 sweep(k.gel,way,sides,(q,j)=>[skin(q),.14-3.0*j/(sides-1),.62+.38*sin(q.l*.13)**2],{kind:0,size:1.7,wrap:false,paint:()=>rgb})
 const on=(q,a,r)=>[q.p.x+(q.s.x*cos(a)+q.u.x*sin(a))*r,q.p.y+(q.s.y*cos(a)+q.u.y*sin(a))*r,q.p.z+(q.s.z*cos(a)+q.u.z*sin(a))*r]
 const near=l=>way[min(way.length-1,max(0,Math.round(l/len*(way.length-1))))]
 for(let i=1;i*hoop<len-1;i++){
   const q=near(i*hoop),r=R(q)*.93,slant=.3*(noise(i)-.5)
   const p=near(min(len,i*hoop+slant+.5))
   sinew(k,i%3?plum:vein,[on(q,.2,r*1.03),on(q,-.65,r*1.03),on(p,-1.5,r*1.04),on(p,-2.4,r*1.03),on(p,-3.05,r*1.02)],t=>.13-.05*sin(pi*t),{cords:3,detail:.5*k.fine,step:2.4,seed:i})
 }
 // Two lips where hide and membrane meet, the front one swollen.
 const lip=(a,r,seed)=>{
   const pts=[];for(let i=0;i<way.length;i+=k.fine>.6?3:2)pts.push(on(way[i],a+.05*sin(i*.7+seed),R(way[i])*(1.0+.02*sin(i*1.3))))
   sinew(k,shell,pts,t=>r*(1+.16*sin(t*97+seed)),{cords:4,twist:.45,seed,detail:.8*k.fine,step:1.6,ember:.8})
 }
 lip(.09,.27,3);lip(-2.98,.24,8)
 // Ribs grip it from below, rise over both sides and end as horns.
 stands.forEach(({x,h,z,j},i)=>{
   const depth=3.34+noise(j)*2.87
   for(const s of [-1,1]){
     const o=.25*(noise(j+s)-.5)
     sinew(k,j%4?shell:vein,[[x-.25,h-1.98,z+s*.25],[x-.1,h-1.5,z+s*1.45],[x+.05+o,h-.1,z+s*2.2],[x+.45+o,h+1.35,z+s*2.3],[x+.95+o,h+2.3,z+s*1.98]],t=>.47-.2*t,{cords:4,seed:j+s,detail:.75*k.fine,knots:[.45],swell:.3,step:.8,close:true})
     horn(k,[[x+.7+o,h+1.9,z+s*2.12],[x+1.2+o,h+2.75,z+s*1.8],[x+1.75+o,h+depth*.86,z+s*1.36],[x+2.31+o,h+depth+.83,z+s*.91]],.27,{seed:j+s,sides:9,detail:.8})
   }
   if(j%3===0||i%3===1){
     // An eye that watches the flow: a cup of hide with a gland in it.
     const c=[x-1.28,h+1.75,z+.5]
     sinew(k,plum,[[c[0],c[1]-.6,c[2]-.2],[c[0],c[1]+.35,c[2]+.12],[c[0],c[1]+.8,c[2]+.42]],t=>.5+.34*sin(pi*min(1,t*1.15)),{cords:5,detail:.7*k.fine,seed:j,step:.6})
     gland(k,c[0],c[1]+.62,c[2]+.32,.56,{long:1.12,dir:[0,.9,.44],sides:k.fine>.6?14:8,strength:.9})
   }
 })
 // Legs: knees, and a foot that has taken hold of the ground.
 for(const {x,h,z,j} of stands)if(abs(x)>19)for(const s of [-1,1]){
   const u=x+s*.88,v=z+s*2.15,b=noise(j*3+s),c=noise(j*5+s)
   sinew(k,j%4?soot_:plum,[[u-.1,-.3,v+s*.12],[u+.12*b,h*.13,v+s*.08],[u+.62*(b-.3),h*.33,v+s*(.62+.3*c)],[u+.36,h*.53,v+s*(.36*c)],[x+.5*(c-.5),h*.8,z+s*1.98],[x,h-1.15,z+s*1.2]],t=>.44+.17*(1-smooth(0,.12,t))+.2*smooth(.8,1,t),{cords:5,seed:j+s*2,knots:[.38],swell:.34,detail:.8*k.fine,step:.95,flare:.5,twist:.7})
   const toes=k.fine>.6?6:3
   for(let i=0;i<toes;i++){
     const a=i*tau/toes+b*2,far=1.35+1.1*noise(j+i*3+s)
     sinew(k,i%2?plum:soot_,[[u+cos(a)*.15,1.05,v+sin(a)*.15],[u+cos(a)*.62,.42,v+sin(a)*.62],[u+cos(a+.2)*far*.72,.12,v+sin(a+.2)*far*.72],[u+cos(a+.5*(c-.5))*far,-.1,v+sin(a+.5*(c-.5))*far]],t=>.3-.23*t,{cords:3,seed:i+j,detail:.55*k.fine,step:1.1})
   }
 }
 // Ice hangs where it leaks.
 if(k.fine>.6)for(let i=0;i<74;i++){
   const q=near(len*(.04+.92*noise(i*1.9))),a=1.05+1.1*noise(i*3.3),p=on(q,a,R(q)*.97),l=.35+1.75*noise(i*7.1)**2.2
   icicle(k,p[0],p[1]+.1,p[2],.05+.05*l,l,i)
 }
}
const soot_=0x33253a
