const {min,max,floor,exp,log,sqrt,abs,pow,sin,cos}=Math
const clamp=(x,a=0,b=1)=>min(b,max(a,x)),mix=(a,b,t)=>a+(b-a)*t,ss=(a,b,x)=>{x=clamp((x-a)/(b-a));return x*x*(3-2*x)}
const place=(u,v,k,gx,gy)=>{u=clamp(u,.004,.996);v=clamp(v,.004,.996);return [((k%gx)+u)/gx,(floor(k/gx)+1-v)/gy]}
export function shade({S,k,u,v,px,noise,tap,lod}){
 const s=S.s,gx=S.cols,gy=S.mrows,n=gx*gy,seed=k.seed??.3
 const qx=u*2-1
 const id=((s+.9*seed)%1)+.01
 const g=tap(noise[0],2,u*1.3+id*7.31,v*1.3*gx/gy*(S.mh/S.mw)+id*3.77-.1041667*(k.beat??k.frame),true,[0,0])
 const uu=u+(g[0]-.5)*.05,vv=v+(g[1]-.5)*.05,F=k.frame+(k.bank||0),bank=F>=n?1:0
 const [mu,mv]=place(uu,vv,F-bank*n,gx,gy),m=lod(S.mass,2,mu,mv,0,false,[0,0])
 let d=bank?m[1]:m[0],heat=m[1];d*=d;heat*=heat
 const lid=1-ss(.62,1,v);d*=lid;heat*=lid
 if(k.new){
  // A fire stands on what burns, so its foot is narrower than its belly and never a straight line.
  const foot=1-ss(.62,1.12,abs(qx)/(.42+1.5*v)+(g[0]-.5)*.9),sole=ss(-.02,.1,v-.09*g[1]*(1-qx*qx)-.05*qx*qx)
  d*=foot*sole;heat*=foot*sole
 }
 const alpha=1-pow(max(.0002,1-d),k.gain??1.1)
 let h=-log(max(.012,1-heat))*(k.new?.12+1.75*g[1]*g[1]+.25*g[0]:.35+1.3*g[1])
 const P=k.heat??22,t=clamp(.52*h+.0035*P)
 const pw=k.new?P*h*h/(1+.8*h*h):P*h*h
 const lo=k.new?[1,.17,.012]:[1,.2,.014],hi=k.new?[1,.52,.15]:[1,.57,.21]
 return [...[0,1,2].map(i=>.12*.5*alpha+mix(lo[i],hi[i],t)*pw),alpha]
}
export const W=300,COLS=6
const set=(n,heat,from)=>[2,10,18,26,34,42].map((f,j)=>[0,1,2].map(i=>{const q=.4*6.283+i*2.3,r=(i?.19:.03)*.62,H=.86*(1-.17*i);return {clip:'fire',frame:(f*1+i*17+j)%48,bank:from,root:0,at:[.5+.36*r*cos(q),.08,H*.332*1.25,H*.5],new:n,heat,seed:.13*i+.1*j,flip:(i+j)%2,gain:1.1}}))
export const bg=(u,v)=>v<.08?[.35,.31,.27]:[.75,.68,.55]
export const cards=[...set(0,22,0),...set(1,9,0),...set(0,22,48),...set(1,9,48)]
