// Water thrown into the air: fountains and burst mains. Each clump of a jet
// follows the path gravity gives it. It leaves the nozzle as part of a solid
// string, spreads on the way and lands as drops. Plain data without imports,
// like hearths.js. The air renderer draws it with the sparks.
export const springs=new Set()
const G=9.81,CLUMPS=22,{sin,cos,sqrt,floor,max,hypot}=Math
const chance=(a,b=0)=>{const v=sin(a*127.1+b*311.7)*43758.5453;return v-floor(v)}

// x, y, z: the nozzle. pool: the level it falls back to.
// rings: [jets, rise above the nozzle, reach, radius at the nozzle, looseness].
// plume: height of the fine white mist, 0 for none.
export function spring(owner,spec){
 const s={x:0,y:0,z:0,pool:0,rings:[],plume:0,alive:null,phase:0,seen:false,...spec,owner}
 springs.add(s)
 return s
}
export function pour(line,t,eye,wind){
 for(const s of springs){
   if(!s.on)continue
   const away=hypot(eye.x-s.x,eye.y-s.y,eye.z-s.z)
   if(away>130)continue
   const step=away>48?2:1
   let id=0
   for(const [jets,rise,reach,from,loose] of s.rings){
     const up=sqrt(2*G*rise),T=(up+sqrt(up*up+2*G*max(0,s.y-s.pool)))/G,out=(reach-from)/T
     for(let j=0;j<jets;j++){
       id++
       const a=6.2832*(j+.22*chance(id))/jets,c=cos(a),q=sin(a)
       for(let k=0;k<CLUMPS;k+=step){
         const turn=(k+chance(id,3))/CLUMPS+t/T,n=floor(turn),age=(turn-n)*T
         const h=chance(id*7+k,n%97),g=chance(id+k*3,n%89+5)
         const push=out*(1+(h-.5)*.09*loose),lift=up*(1+(g-.5)*.06*loose),slip=(chance(k,id)-.5)*.1*loose
         const at=max(0,age-.034),u=age/T,blow=.16*wind
         const r=from+push*age,R=from+push*at
         line(s.x+r*c-q*slip*age-blow*age*age,s.y+lift*age-4.905*age*age,s.z+r*q+c*slip*age+.38*blow*age*age,
           s.x+R*c-q*slip*at-blow*at*at,s.y+lift*at-4.905*at*at,s.z+R*q+c*slip*at+.38*blow*at*at,
           .009+.017*u*(.4+h),1-.35*u,.62-.3*u)
       }
       // Where it lands the pool jumps up in small crowns.
       if(step>1||loose>2)continue
       for(let k=0;k<4;k++){
         const turn=t*3.1+chance(id,k+11),n=floor(turn),age=(turn-n)*.32,h=chance(id*5+k,n%83),w=6.2832*chance(id+k,n%71)
         const vy=1.1+.9*h,x=s.x+reach*c+cos(w)*(.08+.7*age),z=s.z+reach*q+sin(w)*(.08+.7*age),y=s.pool+.03+vy*age-4.905*age*age
         if(y<s.pool)continue
         line(x,y,z,x-cos(w)*.014,y-(vy-9.81*age)*.022,z-sin(w)*.014,.008+.008*h,.9,.5)
       }
     }
   }
 }
}
