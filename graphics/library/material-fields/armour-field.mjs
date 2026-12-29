const n=512,area=n*n,tau=2*Math.PI
let seed=0x9d8b212c
function random(){
 seed=(Math.imul(seed,1664525)+1013904223)>>>0
 return seed/4294967296
}
const {sin,cos,abs,min,max,sqrt,floor,exp}=Math
const clamp=x=>max(0,min(1,x))
const smooth=x=>x*x*(3-2*x)
const mix=(a,b,t)=>a+(b-a)*t
const at=(x,y)=>(x&(n-1))+n*(y&(n-1))
const surface=new Float32Array(area),weather=new Float32Array(area),loss=new Float32Array(area)
function layer(size){
 const data=Float32Array.from({length:size*size},()=>random()-.5)
 const sample=(x,y)=>data[x%size+(y%size)*size]
 return (x,y)=>{
   const a=x*size/n,b=y*size/n,i=floor(a),j=floor(b),u=smooth(a-i),v=smooth(b-j)
   return mix(mix(sample(i,j),sample(i+1,j),u),mix(sample(i,j+1),sample(i+1,j+1),u),v)
 }
}
const [slow,stain,brush,rust,scale,grain]=[4,11,25,55,119,229].map(layer)
for(let y=0;y<n;y++)for(let x=0;x<n;x++){
 const k=at(x,y),coarse=slow(x,y),medium=stain(x,y),fine=grain(x,y)
 const oxide=coarse*.23+medium*.54+brush(x,y)*.49+rust(x,y)*.35+scale(x,y)*.26+fine*.21
 const etched=smooth(clamp((oxide-.27)*7.5))
 weather[k]=clamp(.5+oxide*.87+.09*etched)
 surface[k]=.13*oxide-.21*etched+fine*.072+(random()-.5)*(.034+etched*.13)
 loss[k]=etched*(.35+.64*random())
}
// Circular dents have a rolled rim. Older patches pit more densely.
for(let j=0;j<3900;j++){
 const x=random()*n,y=random()*n,r=.58+random()**3*2.7
 const deep=.21+.57*random(),limit=Math.ceil(r*1.35)
 if(weather[at(floor(x),floor(y))]<random()*.83)continue
 for(let v=-limit;v<=limit;v++)for(let u=-limit;u<=limit;u++){
   const k=at(floor(x)+u,floor(y)+v)
   const d=sqrt((u-(x%1))**2+(v-(y%1))**2)/r
   const groove=max(0,1-d*d)
   surface[k]+=deep*(.24*exp(-((d-.93)**2)*29)-groove)
   loss[k]=max(loss[k],groove*deep)
 }
}
// A glancing scrape produces a cluster of parallel scores of different
// widths. Follow each curved path in its own local frame and feather both ends.
for(let j=0;j<115;j++){
 const x=random()*n,y=random()*n,theta=random()*tau,count=1+floor(6*random())
 const length=9+random()**2*76,bend=(random()-.5)*.24
 for(let m=0;m<count;m++){
   const a=theta+.066*(random()-.5),c=cos(a),s=sin(a)
   const l=length*(1-.74*random()),w=.52+.82*random()**2
   const offset=(random()-.5)*15,lead=random()*(length-l)
   const pressure=.55+.45*random(),phase=random()*tau
   const bound=Math.ceil(l/2+abs(bend)*l+2)
   const cx=x+c*(lead+l*.5)-s*offset,cy=y+s*(lead+l*.5)+c*offset
   for(let v=-bound;v<=bound;v++)for(let u=-bound;u<=bound;u++){
     const px=floor(cx)+u,py=floor(cy)+v
     const t=((px-cx)*c+(py-cy)*s)/l+.5
     if(t<=0||t>=1)continue
     const curving=bend*l*t*(1-t)+.115*sin(18*t+phase)
     const distance=abs((py-cy)*c-(px-cx)*s-curving)
     if(distance>2*w)continue
     const k=at(px,py)
     const fade=min(1,9*t,6*(1-t))*pressure*(.81+.33*random())
     const groove=1-smooth(clamp(distance/w))
     surface[k]+=fade*(.135*exp(-((distance/w-1.08)**2)*8)-groove*.56)
     loss[k]=max(loss[k],groove**.61*fade)
   }
 }
}
const packed=Buffer.alloc(area*4)
const slope=d=>128+max(-124,min(124,Math.round(d*46)*4))
for(let y=0;y<n;y++)for(let x=0;x<n;x++){
 const k=at(x,y)
 packed[k*4]=slope(surface[at(x+1,y)]-surface[at(x-1,y)])
 packed[k*4+1]=slope(surface[at(x,y+1)]-surface[at(x,y-1)])
 packed[k*4+2]=Math.round(255*clamp(loss[k]))
 packed[k*4+3]=Math.round(255*weather[k])
}
export {packed}
