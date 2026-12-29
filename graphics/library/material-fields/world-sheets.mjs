const {sin,cos,abs,min,max,floor,sqrt,exp,PI}=Math,tau=PI*2
const sat=x=>max(0,min(1,x))
const smooth=x=>x*x*(3-2*x)
const mix=(x,y,t)=>x+(y-x)*t
const wrap=x=>x-floor(x+.5)
const ramp=(x,a,b)=>smooth(sat((x-a)/(b-a)))

export function worldSheets(n=256){
 let seed=0x9f55e81
 const rand=()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/4294967296)
 const at=(x,y)=>(x&(n-1))+n*(y&(n-1))
 const count=n*n,data=new Uint8Array(10*4*count)
 const h=new Float32Array(count),tone=h.slice(),mark=h.slice()
 function noise(cols,rows=cols){
   const a=Float32Array.from({length:cols*rows},()=>rand()*2-1)
   const get=(i,j)=>a[(i%cols+cols)%cols+cols*((j%rows+rows)%rows)]
   return (x,y)=>{
     x*=cols;y*=rows
     const i=floor(x),j=floor(y),u=smooth(x-i),v=smooth(y-j)
     return mix(mix(get(i,j),get(i+1,j),u),mix(get(i,j+1),get(i+1,j+1),u),v)
   }
 }
 const [base,cloud,grain,flake,dust]=[4,11,26,62,132].map(q=>noise(q))
 const flow=noise(65,7),strata=noise(8,67),comb=noise(117,11)
 // Jittered cells for exposed aggregate, lifted bark and fine joint cracks.
 function cells(w,d){
   const lattice=Array.from({length:w*d},()=>[.1+rand()*.8,.1+rand()*.8,rand()])
   return (x,y)=>{
     x*=w;y*=d
     const i=floor(x),j=floor(y)
     let a=10,b=10,tint=0
     for(let q=j-1;q<=j+1;q++)for(let p=i-1;p<=i+1;p++){
       const [dx,dy,value]=lattice[(p%w+w)%w+w*((q%d+d)%d)]
       const k=(x-p-dx)**2+(y-q-dy)**2
       if(k<a){b=a;a=k;tint=value}else if(k<b)b=k
     }
     return [sqrt(b)-sqrt(a),tint,sqrt(a)]
   }
 }
 function paint(fn){
   for(let y=0;y<n;y++)for(let x=0;x<n;x++){
     const i=at(x,y),u=x/n,v=y/n
     const [a,b,c]=fn(u,v,base(u,v),cloud(u,v),grain(u,v),flake(u,v),dust(u,v),rand()-.5)
     h[i]=a;tone[i]=b;mark[i]=c
   }
 }
 // The raised lip and the recess get different values, so a change of sun
 // direction actually catches the edges of a pit or a bead.
 function flecks(amount,size,depth,dark,stretch=1){
   for(let k=0;k<amount;k++){
     const x=rand()*n,y=rand()*n,r=.45+(rand()**3)*size,ry=r*stretch
     const strength=.28+.72*rand()
     for(let j=floor(y-1.3*ry);j<=y+1.3*ry;j++)for(let i=floor(x-1.3*r);i<=x+1.3*r;i++){
       const idx=at(i,j),dist=sqrt(((x-i)/r)**2+((y-j)/ry)**2)
       if(dist>1.3)continue
       const core=sat(1-dist*dist)*strength,lip=sat(1-abs(dist-.98)*3)*strength
       h[idx]+=depth*(core-.22*lip);tone[idx]+=dark*(core-.32*lip)
       mark[idx]=max(mark[idx],core)
     }
   }
 }
 function pack(layer,gain){
   const quant=x=>min(255,max(0,4*Math.round(x*64)))
   for(let y=0;y<n;y++)for(let x=0;x<n;x++){
     const i=at(x,y),j=layer*4*count+i
     data[j]=quant(.5+gain*(h[at(x+1,y)]-h[at(x-1,y)]))
     data[j+count]=quant(.5+gain*(h[at(x,y+1)]-h[at(x,y-1)]))
     data[j+count*2]=quant(.5+.5*tone[i])
     data[j+count*3]=quant(mark[i])
   }
 }

 // Lime render. Thin missing islands, a few hairline cracks and pinholes.
 const cracks=cells(6,7)
 paint((x,y,a,b,c,d,e,s)=>{
   const [gap]=cracks(x+.018*b+.007*c+.002*d,y+.009*a+.004*d)
   const fissure=(1-ramp(gap,.002,.033))*ramp(c*.32-b,.06,.52)
   const loss=ramp(.43*a+.5*b+.35*c+.19*d+.18*e+.12*s,.41,.62)
   const sand=c*.12+d*.17+e*.19+s*.17
   return [sand-.45*loss-.43*fissure,sand+.21*a+.12*b-.44*loss-.61*fissure,max(fissure,loss)]
 })
 flecks(1650,1.8,-.52,-.65)
 pack(0,.64)

 // Sedimentary stone. Mineral bands are cut through by shell cavities.
 paint((x,y,a,b,c,d,e,s)=>{
   const bed=y+a*.046+b*.014+.003*c
   const seams=strata(x,bed),vein=ramp(abs(seams+.29*d),.69,.99)
   const lime=.24*seams+.17*c+.15*d+.15*e+.13*s
   return [lime-.17*vein, lime+.28*a+.16*b-.31*vein,vein*.69]
 })
 flecks(3000,2.85,-.61,-.87,.53)
 pack(1,.54)

 // Longitudinal grain bending around a knot in sawn timber.
 paint((x,y,a,b,c,d,e,s)=>{
   const u=wrap(x-.32),v=wrap(y-.56),r=sqrt(u*u*1.7+v*v*.32)
   const knot=exp(-92*r*r),bend=x+.014*a+.006*b+.0014*d+.04*knot
   const rings=sin(tau*(49*bend+.36*flow(x,y)+.23*c+2.6*knot))
   const thread=comb(bend,y),split=ramp(-thread+.16*d,.68,.94)
   const wood=thread*.31+rings*.22+.09*s+.1*e+.11*b-.43*split
   return [wood*.52-.31*split,wood+.15*a-.53*knot,max(knot,split)]
 })
 pack(2,.52)

 // Coated steel and brushed alloys. Clustered scuff marks stop and resume.
 paint((x,y,a,b,c,d,e,s)=>{
   const scale=ramp(a*.29+b*.46+c*.31+d*.28+e*.19+s*.22,.46,.71)
   const tooth=strata(x,y)*.086+e*.057+s*.087
   return [tooth-.34*scale,.19*a+.16*b+.19*c+tooth-scale*.38,scale]
 })
 for(let q=0;q<105;q++){
   const x=rand()*n,y=rand()*n,dir=(q%3?rand()*.27:rand()*PI)-.18
   for(let k=0;k<1+rand()*4;k++){
     const start=rand()*7,sweep=4+rand()**2*56,offset=rand()*6,force=.14+rand()*.63
     for(let j=0;j<sweep;j+=.55){
       const u=(start+j)*cos(dir),v=(start+j)*sin(dir)+offset+.55*sin(.13*j)
       const i=at(floor(x+u),floor(y+v)),f=force*sin(PI*j/sweep)*(.33+.67*rand())
       h[i]-=.38*f;mark[i]=max(mark[i],f);tone[i]+=.65*f
     }
   }
 }
 flecks(750,1.85,-.29,-.48)
 pack(3,.88)

 // Bark scales and vertical furrows.
 const rind=cells(19,5)
 paint((x,y,a,b,c,d,e,s)=>{
   const u=x+.038*a+.014*b+.005*c+.002*e
   const [gap,hue]=rind(u,y+.02*b)
   const strip=flow(u,y),fissure=1-ramp(gap,.005,.22)
   const lift=hue*.52+strip*.32+.27*comb(u,y)+.12*d+.16*e+.14*s-.77*fissure
   return [lift,lift+.22*a,fissure]
 })
 pack(4,.47)

 // Individual chips in a rough road surface. The exposed faces are flatter
 // than the binder and share a mineral tint within each fragment.
 const ballast=cells(38,39)
 paint((x,y,a,b,c,d,e,s)=>{
   const [gap,hue,r]=ballast(x+.003*d,y+.003*e)
   const top=ramp(gap,.019,.29)*ramp(hue,.09,.39)
   const rubble=c*.16+d*.17+e*.2+s*.28
   return [rubble+.43*top-.14*r,.26*a+.13*b+rubble+top*(hue*1.29-.65)-.13,top]
 })
 flecks(2000,1.1,-.28,-.38)
 pack(5,.56)

 // Vertical runoff. The broad bands break up polished surfaces even when
 // dry. Only the wet response uses the small drop normals.
 paint((x,y,a,b,c,d,e,s)=>{
   const u=x+.006*a+.0015*c
   const trail=flow(u,y),thin=comb(u,y)
   const line=ramp(thin+.39*trail+.18*c,.48,.97)
   return [.035*thin+.042*line,.33*a+.33*trail+.19*thin+.47*line+.058*s,line*.2]
 })
 flecks(904,1.67,.88,.18,1.3)
 pack(6,.58)

 // Warp and weft alternate over one another. Keep a little nap in the
 // valleys so textile does not look like polished wire.
 paint((x,y,a,b,c,d,e,s)=>{
   const u=(x+.002*a)*40,v=(y+.002*b)*40
   const high=cos(PI*u)*cos(PI*v)
   const yarn=mix(cos(tau*u),cos(tau*v),smooth(.5+.5*high))
   return [.38*yarn+.09*s,.27*yarn+.13*a+.15*e+.13*s,sat(.5+.49*yarn)]
 })
 pack(7,.71)

 // Fire clay with kiln blush, inclusions and flaking edges.
 paint((x,y,a,b,c,d,e,s)=>{
   const scale=ramp(.54*b+.43*c+.31*d+.19*e+.16*s,.37,.58)
   const clay=.16*strata(x,y+.005*c)+.17*e+.11*d+.16*s
   return [clay-.49*scale,clay+.28*a+.21*b-.24*scale,scale]
 })
 flecks(1550,1.72,-.44,-.58)
 pack(8,.63)

 // Satin wax and fine ridges of the smaller leaf veins.
 paint((x,y,a,b,c,d,e,s)=>{
   const u=abs(wrap(x)),v=y-u*.74+.031*a+.009*b
   const rib=1-ramp(abs(wrap(v*14)),0,.16)
   const mid=1-ramp(u,.001,.019)
   return [.2*rib+.57*mid+.09*e+.13*c,.33*rib+.55*mid+.23*b+.18*c+.2*d+.08*s,max(rib,mid)]
 })
 pack(9,.88)
 return data
}
