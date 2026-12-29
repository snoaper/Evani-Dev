// Dust is emitted by three separate events. The breach throws grit out
// along the wall normal. Falling edges shed powder. The descending mass
// displaces air at the street, then the low cloud settles on its rubble.
const {min,max,sin,cos,hypot,sqrt,exp}=Math
const clamp=(x,lo=0,hi=1)=>min(hi,max(lo,x))
function ramp(x){
 x=clamp(x)
 return x*x*(3-2*x)
}

// Bound the number of sources independently of the triangle count. Each
// strip keeps its first ground contact and the arrival of its heavier load.
export function landingStrips(parts,center,normal,width,whole,at){
 const limit=whole?7:4,half=max(2,width*.5)
 const rows=Array(limit)
 for(const q of parts){
   if(q.mass<.51)continue
   const x=q.target.x,z=q.target.z
   const along=(x-center.x)*normal.z-(z-center.z)*normal.x
   const index=clamp(Math.floor(limit*(.5+.5*along/half)),0,limit-1)
   const r=rows[index]??={first:Infinity,t:0,x:0,z:0,sum:0}
   const t=max(0,q.delay+q.duration-at)
   const mass=min(8,q.mass)*(.72+min(1.7,q.origin.y/12))
   r.first=min(r.first,t);r.x+=x*mass;r.z+=z*mass
   r.t+=t*mass;r.sum+=mass
 }
 const result=[]
 for(const r of rows)if(r)result.push({x:r.x/r.sum,z:r.z/r.sum,first:r.first,peak:r.t/r.sum})
 return result
}

export function masonryClouds(take,settings){
 // Independent sequence, stable across replay, with no simulation RNG use.
 let serial=0
 const next=()=>++serial*.61803398875%1
 function packet(type,x,y,z,delay,life,r,h,vx,vy,vz,density,phase,colour,bed=null,secondary=false){
   const a=take()
   a.mode=type;a.cascade=type==='stream';a.secondary=secondary
   a.x0=a.x=x;a.y0=a.y=y;a.z0=a.z=z
   a.age=-delay;a.life=a.initial=life*(settings.reduced?.67:1)
   a.size=r;a.height=h;a.stretch=.83+.36*phase
   a.rx=a.ry=a.rz=.1
   a.vx=vx;a.vy=vy;a.vz=vz
   a.pigment=a.colour=colour;a.mixX=a.mixY=a.mixZ=0
   a.phase=phase;a.tint=.16+.62*phase
   a.levelAt=bed?.surface??null;a.bed=bed?.y??0;a.wide=!!bed?.whole
   a.density=density*(settings.reduced?.46:1)
   a.strength=0
   rollDust(a,0)
 }
 function impact(p,n,ram=false,scale=1,failed=false){
   const s=scale*(ram?.66:failed?1.12:1),f=next(),skew=sin(31*f+p.x+p.z)
   const life=ram?1.75:3.72+f*.79
   // The pressure pulse breaks through one aperture, then two uneven
   // fingers of powdered plaster curl sideways and rain down the face.
   packet('jet',p.x,p.y,p.z,0,life,(1.64+.65*f)*s,(1.57+.56*f)*s,
     s*(1.71*n.x+.54*n.z*skew),(.51+.57*f+n.y)*s,s*(1.71*n.z-.54*n.x*skew),8.6,f,.36+.17*f)
   const count=settings.reduced?0:settings.tier==='low'?2:4
   for(let j=0;j<count;j++){
     const side=j%2?1:-1,r=next(),outer=j>=2
     const offset=side*(.29+r*.61)*s,wing=side*(outer?2.45:1.41)*s
     const push=(outer?.64:1.68)*s*(.87+.85*r)
     const radius=(outer?.86:1.18)*s*(.81+.69*r)
     packet('jet',p.x+n.z*offset,p.y+s*(outer?-.56:.12+.54*r),p.z-n.x*offset,
       .033+j*.033+.079*r,life*(.63+.48*r),radius,radius*(.61+.56*r),
       n.x*push+n.z*wing,(outer?-.6:.79+r)*s,n.z*push-n.x*wing,outer?2.8:4.15,r,.197+.137*r,null,true)
   }
 }
 function seam(p,n,span,phase,pass,speed=0){
   const size=clamp(.24+.183*span+.42*phase,.32,1.02)*(pass?.86:1)
   const vy=1.03+speed*.79+1.41*phase
   const land=(sqrt(vy*vy+17.6*max(0,p.y))-vy)/8.8
   const spread=.19+.33*phase,cross=(phase-.5)*.49
   packet('stream',p.x,p.y,p.z,0,min(1.84,land+.23),size,size,
     n.x*spread+n.z*cross,vy,n.z*spread-n.x*cross,pass?1.53:2.16,phase,.071+.047*phase,null,true)
 }
 function collapse(p,normal,width=5,height=9,whole=false,delay=0,ring=null,surface=null,strips=null){
   const small=settings.tier==='low'||settings.reduced
   let nx=normal.x,nz=normal.z
   const length=hypot(nx,nz)
   if(length<.001){nx=0;nz=1}else{nx/=length;nz/=length}
   let half=clamp(width*.5,1.95,21),cx=p.x,cz=p.z,depth=whole?half*.56:0
   if(whole&&ring?.length>2){
     let l=Infinity,r=-Infinity,b=Infinity,t=-Infinity
     for(const [x,z] of ring){
       const u=(x-p.x)*nz-(z-p.z)*nx,v=(x-p.x)*nx+(z-p.z)*nz
       l=min(l,u);r=max(r,u);b=min(b,v);t=max(t,v)
     }
     cx+=(l+r)*.5*nz+(b+t)*.5*nx;cz+=-(l+r)*.5*nx+(b+t)*.5*nz
     half=clamp((r-l)*.5,2,23);depth=clamp((t-b)*.5,1.5,18)
   }
   const y=clamp(p.y,0,1.3),bed={surface,y,whole}
   const count=strips?.length||clamp(Math.ceil(half/2.95)+1,2,whole?6:4)
   const scale=clamp(half/count+1.34,2,whole?5.8:3.38)
   const loft=clamp(height*(whole?.33:.217),2.6,whole?9:5.6)
   for(let j=0;j<count;j++){
     const r=next(),s=next(),along=half*(2*(j+.5)/count-1),slot=strips?.[j]
     const x=slot?.x??cx+nz*along,z=slot?.z??cz-nx*along
     const first=delay+(slot?.first??(.17*r)),peak=delay+(slot?.peak??(.58+.26*s))
     const h=loft*(.61+.46*s)
     const f=clamp((x-cx)*nz-(z-cz)*nx,-half,half)/half
     // A shallow leading roll starts at the landing line, not at the top
     // of the wall. It moves fastest immediately after the impact.
     for(const sign of whole?[-1,1]:[1]){
       const q=next(),R=scale*(1.06+.44*q)
       const push=sign*(whole?depth*.69+2.42+q*2.39:2.06+q*1.71)
       const side=f*(2.14+s)
       packet('roll',x,y+.24,z,first+.044*q,21.43+2.45*q,R,.64*R,
         nx*push+nz*side,1.02+.48*q,nz*push-nx*side,6.12+2.31*q,q,.036+.047*s,bed)
       if(!small&&(j%2===0||!whole)){
         const edge=push+sign*1.91
         packet('roll',x,y+.12,z,first+.193+.34*r,5.34+2.93*r,R*.65,R*.31,
           nx*edge+nz*side*1.36,.41+.79*r,nz*edge-nx*side*1.36,3.8,r,.049,bed,true)
       }
     }
     // The body of the fall follows its own floor arrivals. Only then can
     // it turn upwards and spill over the top of the advancing low skirt.
     const push=whole?(s-.5)*depth:1.08+1.48*r
     packet('boil',x,y+.32,z,max(first+.047,peak*.71+first*.29),21.63+2.32*r,
       scale*(1.27+.38*r),h,nx*push+nz*f*1.12,h*(.78+.22*r),nz*push-nx*f*1.12,9.43+r*2.74,r,.033+.053*s,bed)
     if(!small){
       const q=next(),side=1.76*(s-.5)
       packet('crown',x,y+.47,z,peak+.162+.37*q,6.54+3.81*q,scale*(.78+.49*s),h*(.56+.27*q),
         nx*push+nz*side,h*(1.42+.41*q),nz*push-nx*side,4.62+.54*s,q,.043+.032*s,bed,true)
     }
   }
 }
 return {impact,collapse,seam,reset(){serial=0}}
}

export function rollDust(a,wind){
 const t=a.age
 if(t<0){a.strength=0;return}
 const u=clamp(t/a.life),seed=a.phase
 if(a.cascade){
   const fall=t*(a.vy+4.4*t)
   const tail=min(fall*.42,.23+a.size*.47+t*.71)
   const width=a.size*(.26+.78*ramp(t/.74)+.33*u)
   a.rx=width*a.stretch;a.rz=width/a.stretch;a.ry=.09+tail
   a.x=a.x0+a.vx*t+.12*sin(6.28*seed+4*t)*t-wind*t*.32
   a.y=max(.17,a.y0-fall+tail-.045)
   a.z=a.z0+a.vz*t+wind*t*.143
   a.strength=a.density*(1-ramp((u-.21)/.79))*(.84+.16*seed)
   return
 }
 const jet=a.mode==='jet',roll=a.mode==='roll',crown=a.mode==='crown'
 const impulse=1-exp(-(jet?7.34:roll?1.92:crown?.68:1.06)*t)
 const travel=impulse*(1+(jet?.259:.47)*ramp(t/(jet?2.84:5.6)))
 const phi=seed*6.283+t*(.81+.48*seed)
 const curl=(.124+.066*seed)*a.size*impulse
 const sink=jet?ramp((u-.198)/.72):ramp((t-4.1)/(4.21+1.15*seed))
 const age=jet?t:4.38*(1-exp(-t/4.38))
 const drift=wind*age*(jet?.318:roll?.25:.52)*(.63+.57*seed)
 const spread=jet?.216+.75*impulse+.47*sink:.091+.984*impulse+.235*ramp(t/5.4)
 a.rx=a.size*a.stretch*spread
 a.rz=a.size/ a.stretch*spread
 a.x=a.x0+a.vx*travel+curl*sin(phi)-drift
 a.z=a.z0+a.vz*travel+curl*cos(phi*.82)+drift*.43
 if(jet){
   a.ry=a.height*(.21+.83*impulse)*(1-.67*sink)
   const low=min(1.14,max(.26,a.y0))
   const rise=a.y0+a.vy*(1-exp(-3.2*t))+curl*.42*sin(phi)
   a.y=max(.23,rise+(low-rise)*sink)
   a.strength=a.density*(.67+.33*impulse)*(1-ramp((u-.121)/.879))**2
   return
 }
 // A roughly square-root radius after the first pressure impulse. The
 // source stops climbing as mass drops out and the street apron spreads.
 const loft=1-exp(-(roll?1.83:crown?.57:.92)*t)
 a.ry=a.height*(.068+1.03*loft)
 a.y=a.y0+a.vy*loft+curl*.33*sin(phi)
 a.strength=a.density*(.093+.907*ramp(t/(roll?.28:.49)))*(1-ramp((u-.16)/.84))**2
 if(!sink)return
 if(a.levelAt){a.bed=a.levelAt(a.x,a.z,a.size);a.levelAt=null}
 const late=ramp((u-.54)/.46),reach=ramp((t-5.8)/10.7)
 const settled=(.96+.38*seed+.11*sin(phi))*(1-.41*late)
 a.rx*=1+.53*sink+.21*reach
 a.rz*=1+.43*sink+.29*reach
 a.ry+=(settled-a.ry)*sink
 a.y+=(a.bed+.26+.23*settled-a.y)*sink
 if(!a.secondary){
   const mass=a.density*(.116+.042*seed)*(1-late)/(1+.93*reach)
   a.strength+=(mass-a.strength)*sink
 }
}
