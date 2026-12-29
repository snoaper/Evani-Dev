const {min,max,floor,exp,log,sqrt,abs,pow}=Math
const clamp=(x,a=0,b=1)=>min(b,max(a,x)),mix=(a,b,t)=>a+(b-a)*t,ss=(a,b,x)=>{x=clamp((x-a)/(b-a));return x*x*(3-2*x)}
const sunC=[1.25,1.05,.82],skyC=[.42,.46,.53],earthC=[.17,.16,.13]
const L=(v=>{const n=Math.hypot(...v);return v.map(a=>a/n)})([.62,.6,-.15])
const place=(u,v,k,gx,gy)=>{u=clamp(u,.004,.996);v=clamp(v,.004,.996);return [((k%gx)+u)/gx,(floor(k/gx)+1-v)/gy]}
const stone=[.60,.53,.44],soot=[.082,.075,.069],loam=[.20,.155,.105]
const dust=(k,tint=.5)=>{const t=(1-k)*(.93+.14*tint);return stone.map((a,i)=>a*t+soot[i]*k)}
function make(P){return function({S,k,u,v,px,noise,tap,lod}){
 const s=S.s,gx=S.cols,gy=S.mrows,n=gx*gy,mist=k.mist||0,seed=k.seed??.3
 const qx=u*2-1,qy=v*2-1
 const nu=u*1.3+(((s+.9*seed)%1)+.01)*7.31,nv=v*1.3*gx/gy*(S.mh/S.mw)+(((s+.9*seed)%1)+.01)*3.77
 const g=tap(noise[0],2,nu,nv,true,[0,0])
 const metres=k.size||2.4,cu=(u*metres*2)*.42+seed*5.3,cv=(v*metres*2)*.42+seed*9.7,cr=tap(noise[0],2,cu,cv,true,[0,0])
 const crumb=(s===0?0:1/(1+1.2*mist)),cx=(cr[0]-.5)*crumb,cy=(cr[1]-.5)*crumb
 const texels=px*S.mw/gx*1,blur=max(0,mist*(s===0||s===2?v:1)-Math.log2(max(1,texels))),soft=(s===3?1.25:s===0?0:.7)+.6*blur
 const o=P(s,{g,cx,cy,mist,k,qx,qy,u,v})
 const uu=u+o.fx,vv=v+o.fy,F=k.frame+(k.bank||0),bank=F>=n?1:0
 const [mu,mv]=place(uu,vv,F-bank*n,gx,gy),m=lod(S.mass,2,mu,mv,blur,false,[0,0])
 let d=bank?m[1]:m[0],heat=S.hot?m[1]:0
 d*=d;heat*=heat
 if(s===0||s===2){const q=1-ss(s===0?.62:.8,1,v);d*=q;heat*=q}
 if(k.swell){const q=ss(0,.15,v+.05*qx*qx);d*=q;heat*=q}
 d=o.density?o.density(d):d
 const alpha=1-pow(max(.0002,1-d),(k.gain??1.5)*(s===0?1:(.35+1.3*g[0])*(1+.9*cx)))
 let h=-log(max(.012,1-heat));h=o.heat?o.heat(h):h
 const [lu,lv]=place(u,v,F,S.cols,S.rows),A=lod(S.P,4,lu,lv,soft,false,[0,0,0,0]),B=lod(S.Q,4,lu,lv,soft,false,[0,0,0,0])
 const p2=[0,1,2].map(i=>A[i]*A[i]),q2=[0,1,2].map(i=>B[i]*B[i])
 const sun=[0,1,2].reduce((a,i)=>a+p2[i]*max(L[i],0)**2+q2[i]*max(-L[i],0)**2,0)
 const sky=.46*p2[1]+.16*(p2[0]+q2[0])+.14*p2[2]+.08*q2[2],sh=o.shade??1
 const c=k.c||dust(k.k??.2),t=clamp(.52*h+.0035*(k.heat||0)),pw=(k.heat||0)*(o.curve?o.curve(h):h*sqrt(h))
 const burn=[1*pw,mix(.2,.57,t)*pw,mix(.014,.21,t)*pw]
 return [...[0,1,2].map(i=>c[i]*sh*(sunC[i]*sun+skyC[i]*sky+earthC[i]*q2[1])*alpha+burn[i]*exp(-.55*max(0,(k.gain??1.5)-1)*d)),alpha]
}}
const old=(s,{g,cx,cy})=>({fx:(g[0]-.5)*(s===3?.075:s===0?.018:.045)+cx*.014,fy:(g[1]-.5)*(s===3?.075:s===0?.018:.045)+cy*.014})
// Torn at every size, thin where the noise is thin, and shaded by its own folds.
const torn=(s,{g,cx,cy,mist,k})=>{
 if(s===0)return old(s,{g,cx,cy})
 const w=s===3?.17:.13,er=(k.er??.35)*(1.15*g[1]-.12+.7*cy)
 return {fx:(g[0]-.5)*w+cx*.03,fy:(g[1]-.5)*w+cy*.03,density:d=>max(0,(d-max(0,er))/(1-max(0,er))),shade:.72+.56*g[0]+.5*cx}
}
const A=make(old),B=make(torn)
export const shade=a=>(a.k.new?B:A)(a)
export const W=260,COLS=8
const puff=[4,8,13,20,29],row=(a,n)=>puff.map((f,i)=>({clip:'puff',frame:f,mist:.7+1.5*i/5,gain:[1.6,1.5,1.2,.8,.45][i],k:.1,new:n,seed:.13+.17*i,size:1.2+.4*i,...a}))
const blast=[6,14,24,34,46,58],br=(a,n)=>blast.map((f,i)=>({clip:'blast',frame:f,mist:[0,0,.3,.7,1.2,1.8][i],gain:[2.6,2,1.6,1.4,1.1,.8][i],k:.86,heat:[60,40,24,13,6,2][i],new:n,seed:.2+.11*i,size:2,...a}))
export const cards=[
 ...row({},0),...br({},0).slice(0,3),...row({},1),...br({},1).slice(0,3),
 ...br({},0).slice(3),...br({heat:0,k:1,gain:1},0).slice(2,6),{clip:'puff',bank:32,from:32,frame:14,gain:1.6,c:loam,swell:1,size:3},
 ...br({},1).slice(3),...br({heat:0,k:1,gain:1},1).slice(2,6),{clip:'puff',bank:32,from:32,frame:14,gain:1.6,c:loam,swell:1,size:3,new:1}
]
