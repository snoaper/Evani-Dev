// Statues carved from one block. In stone limbs, cloth and hair run into each
// other, which balls and cylinders side by side never do. A figure here is a field
// of soft forms, and its surface is taken from the field once, while the map loads.
import * as T from 'three'
const {abs,atan2,ceil,cos,exp,floor,hypot,max,min,sin,sqrt,PI}=Math
export const ease=(x,a,b)=>{const t=min(1,max(0,(x-a)/(b-a)));return t*t*(3-2*t)}

/** @param {number} cell edge of a cell in metres, the finest thing the chisel can do
 * @param {(tool:any)=>void} draw places the forms @param {(x:number,y:number,z:number)=>number} [relief] raises the surface: folds, locks, ribs */
export function carve(cell,draw,relief){
 const forms=[],lo=[1e9,1e9,1e9],hi=[-1e9,-1e9,-1e9]
 function keep(f,p,r){for(let i=0;i<3;i++){lo[i]=min(lo[i],p[i]-r);hi[i]=max(hi[i],p[i]+r)}forms.push(f);return f}
 // soft: how far a form melts into what is there already. Negative cuts it away.
 const limb=(a,b,r,s=r,soft=.1)=>{
   const x=b[0]-a[0],y=b[1]-a[1],z=b[2]-a[2],m=[(a[0]+b[0])/2,(a[1]+b[1])/2,(a[2]+b[2])/2]
   keep({kind:0,a,x,y,z,l:1/max(1e-9,x*x+y*y+z*z),r,s,soft,m,reach:hypot(x,y,z)/2+max(r,s)},m,hypot(x,y,z)/2+max(r,s))
 }
 const lump=(c,r,soft=.1,roll=0,yaw=0)=>keep({kind:1,a:c,r,soft,C:cos(roll),S:sin(roll),c:cos(yaw),s:sin(yaw),m:c,reach:max(...r)},c,max(...r))
 const cut=(c,r,soft=.03,roll=0,yaw=0)=>forms.push({kind:2,a:c,r,soft,C:cos(roll),S:sin(roll),c:cos(yaw),s:sin(yaw),m:c,reach:max(...r)})
 // A run of limbs through points [x,y,z,radius].
 const chain=(points,soft=.08)=>{for(let i=1;i<points.length;i++)limb(points[i-1],points[i],points[i-1][3],points[i][3],soft)}
 draw({limb,lump,cut,chain,both:f=>{f(-1);f(1)}})
 function field(x,y,z){
   let d=1e3
   for(const f of forms){
     const p=x-f.m[0],q=y-f.m[1],w=z-f.m[2],away=sqrt(p*p+q*q+w*w)-f.reach
     if(f.kind===2){if(away>f.soft)continue}else if(away>d+f.soft)continue
     let e
     if(f.kind===0){
       const u=x-f.a[0],v=y-f.a[1],n=z-f.a[2],t=min(1,max(0,(u*f.x+v*f.y+n*f.z)*f.l)),i=u-t*f.x,j=v-t*f.y,k=n-t*f.z
       e=sqrt(i*i+j*j+k*k)-f.r-(f.s-f.r)*t
     }else{
       const X=p*f.c-w*f.s,Z=p*f.s+w*f.c,u=X*f.C+q*f.S,v=q*f.C-X*f.S,[a,b,c]=f.r
       const i=u/a,j=v/b,k=Z/c,l=sqrt(i*i+j*j+k*k),g=sqrt(i*i/(a*a)+j*j/(b*b)+k*k/(c*c))
       e=g>1e-6?l*(l-1)/g:-min(a,b,c)
     }
     const k=max(1e-4,f.soft)
     if(f.kind===2){const h=max(0,k-abs(d+e))/k;d=max(d,-e)+h*h*k*.25}
     else{const h=max(0,k-abs(d-e))/k;d=min(d,e)-h*h*k*.25}
   }
   return relief&&abs(d)<.3?d-relief(x,y,z):d
 }
 const pad=.12,O=lo.map(v=>v-pad),N=hi.map((v,i)=>ceil((v+pad-O[i])/cell)+1),[nx,ny,nz]=N,at=(i,j,k)=>(k*ny+j)*nx+i
 const value=new Float32Array(nx*ny*nz).fill(1),B=4
 // Most of the block is far from the surface. One look per small cube tells.
 for(let k=0;k<nz;k+=B)for(let j=0;j<ny;j+=B)for(let i=0;i<nx;i+=B){
   const d=field(O[0]+(i+B/2-.5)*cell,O[1]+(j+B/2-.5)*cell,O[2]+(k+B/2-.5)*cell),far=abs(d)>B*cell*1.25+.08
   for(let c=k;c<min(nz,k+B);c++)for(let b=j;b<min(ny,j+B);b++)for(let a=i;a<min(nx,i+B);a++)
     value[at(a,b,c)]=far?d:field(O[0]+a*cell,O[1]+b*cell,O[2]+c*cell)
 }
 // One point in every cell the surface passes, one square across every edge it cuts.
 const id=new Int32Array(nx*ny*nz).fill(-1),pos=[],index=[]
 const corner=[[0,0,0],[1,0,0],[0,1,0],[1,1,0],[0,0,1],[1,0,1],[0,1,1],[1,1,1]],edge=[[0,1],[2,3],[4,5],[6,7],[0,2],[1,3],[4,6],[5,7],[0,4],[1,5],[2,6],[3,7]]
 for(let k=0;k<nz-1;k++)for(let j=0;j<ny-1;j++)for(let i=0;i<nx-1;i++){
   const v=corner.map(([a,b,c])=>value[at(i+a,j+b,k+c)]),inside=v.reduce((n,d)=>n+(d<0?1:0),0)
   if(!inside||inside===8)continue
   let x=0,y=0,z=0,n=0
   for(const [a,b] of edge){
     if(v[a]<0===v[b]<0)continue
     const t=v[a]/(v[a]-v[b]),A=corner[a],C=corner[b]
     x+=A[0]+t*(C[0]-A[0]);y+=A[1]+t*(C[1]-A[1]);z+=A[2]+t*(C[2]-A[2]);n++
   }
   id[at(i,j,k)]=pos.length/3
   pos.push(O[0]+(i+x/n)*cell,O[1]+(j+y/n)*cell,O[2]+(k+z/n)*cell)
 }
 const quad=(a,b,c,d,flip)=>{if(min(a,b,c,d)<0)return;flip?index.push(a,c,b,a,d,c):index.push(a,b,c,a,c,d)}
 for(let k=1;k<nz-1;k++)for(let j=1;j<ny-1;j++)for(let i=1;i<nx-1;i++){
   const v=value[at(i,j,k)]<0,o=(a,b,c)=>id[at(i-a,j-b,k-c)]
   if(v!==value[at(i+1,j,k)]<0)quad(o(0,1,1),o(0,0,1),o(0,0,0),o(0,1,0),!v)
   if(v!==value[at(i,j+1,k)]<0)quad(o(1,0,1),o(1,0,0),o(0,0,0),o(0,0,1),!v)
   if(v!==value[at(i,j,k+1)]<0)quad(o(1,1,0),o(0,1,0),o(0,0,0),o(1,0,0),!v)
 }
 // Slide every point onto the true surface. Dust stays where the chisel went deep.
 const count=pos.length/3,normal=new Float32Array(count*3),colour=new Float32Array(count*3),e=cell*.6
 for(let i=0;i<count;i++){
   let x=pos[3*i],y=pos[3*i+1],z=pos[3*i+2],gx=0,gy=1,gz=0
   for(let n=0;n<2;n++){
     gx=field(x+e,y,z)-field(x-e,y,z);gy=field(x,y+e,z)-field(x,y-e,z);gz=field(x,y,z+e)-field(x,y,z-e)
     const l=max(1e-9,hypot(gx,gy,gz));gx/=l;gy/=l;gz/=l
     if(n)break
     const d=max(-cell,min(cell,field(x,y,z)*min(1.4,2*e/l)));x-=gx*d;y-=gy*d;z-=gz*d
   }
   pos[3*i]=x;pos[3*i+1]=y;pos[3*i+2]=z;normal.set([gx,gy,gz],3*i)
   let shut=0
   for(const [t,w] of [[2.2*cell,.55],[5.5*cell,.45]])shut+=w*min(1,max(0,1-field(x+gx*t,y+gy*t,z+gz*t)/t))
   const shade=1-.42*shut
   colour.set([shade,shade*(1-.03*shut),shade*(1-.1*shut)],3*i)
 }
 const g=new T.BufferGeometry()
 for(const [name,list] of [['position',Float32Array.from(pos)],['normal',normal],['color',colour]])g.setAttribute(name,new T.BufferAttribute(list,3))
 g.setIndex(index);g.computeBoundingBox();g.computeBoundingSphere()
 return g
}
// Locks of hair like those of a carved mane: rows of tongues, each lying over the
// next. u runs across the hair, v along it, both in metres.
export function locks(u,v,wide,long,seed=0){
 const row=floor(v/long),w=v/long-row,shift=.5*(row&1)+.31*sin(row*7.3+seed),k=u/wide+shift+.22*sin(v*3.1/long+u*1.7),c=abs(k-floor(k)-.5)*2
 return max(0,1-c*c)*(1-.72*w)
}

// A pacing lion, two metres to the brow, looking down -x, standing on y=0.
export const lion=()=>carve(.036,({limb,lump,cut,chain,both})=>{
 limb([-.6,1.27,0],[.25,1.23,0],.46,.385,.12);limb([.2,1.25,0],[.92,1.3,0],.38,.4,.14)
 lump([-.84,1.2,0],[.42,.54,.42],.14)
 both(s=>{
   lump([-.64,1.24,.29*s],[.3,.46,.2],.12);lump([.86,1.17,.27*s],[.42,.5,.23],.14)
 })
 // Two legs carry, two are on their way.
 chain([[-.64,1.05,.32,.21],[-.63,.84,.35,.17],[-.69,.42,.35,.122],[-.74,.17,.35,.118]]);lump([-.87,.1,.35],[.25,.125,.17],.06)
 chain([[-.7,1.05,-.32,.21],[-.84,.88,-.35,.165],[-1.14,.6,-.35,.12],[-1.2,.31,-.35,.112]]);lump([-1.34,.22,-.35],[.24,.12,.165],.06,.24)
 chain([[.86,1.1,.32,.3],[.6,.8,.37,.185],[1.05,.47,.37,.108],[.99,.17,.37,.104]]);lump([.86,.1,.37],[.24,.12,.16],.06)
 chain([[.92,1.1,-.32,.3],[.8,.77,-.37,.18],[1.33,.52,-.37,.106],[1.36,.17,-.37,.102]]);lump([1.23,.1,-.37],[.24,.12,.16],.06)
 for(const [x,y,z] of [[-1.03,.09,.35],[-1.5,.17,-.35],[.7,.09,.37],[1.07,.09,-.37]])for(const d of [-.105,-.035,.035,.105])lump([x-.02,y,z+d],[.07,.075,.04],.025)
 chain([[1.22,1.5,0,.1],[1.55,1.36,.05,.075],[1.76,.95,.1,.062],[1.72,.5,.13,.055]]);lump([1.68,.3,.13],[.11,.22,.11],.05)
 // Neck and mane, down over the chest.
 limb([-.7,1.5,0],[-1.2,1.95,0],.47,.38,.16)
 lump([-1.1,1.82,0],[.52,.64,.55],.16);lump([-1.16,1.3,0],[.32,.52,.34],.16);lump([-.72,1.9,0],[.44,.32,.36],.16)
 lump([-1.62,2.1,0],[.34,.3,.27],.07)
 both(s=>{
   lump([-1.8,2.225,.115*s],[.13,.06,.1],.05,-.12);lump([-1.66,1.99,.19*s],[.19,.18,.11],.06)
   lump([-2.05,1.95,.078*s],[.12,.09,.092],.035)
   lump([-1.44,2.38,.25*s],[.075,.13,.095],.03);cut([-1.52,2.4,.27*s],[.05,.085,.055],.02)
   cut([-1.92,2.13,.15*s],[.06,.036,.05],.02);lump([-1.875,2.128,.135*s],[.042,.036,.036],.006)
 })
 limb([-1.72,2.02,0],[-2,1.97,0],.2,.155,.06);limb([-1.68,2.22,0],[-2.07,2.08,0],.1,.075,.05)
 lump([-2.15,2.045,0],[.055,.046,.082],.02);limb([-1.62,1.84,0],[-1.98,1.8,0],.16,.092,.05)
 cut([-2.1,1.875,0],[.17,.024,.14],.02)
},(x,y,z)=>{
 // Hair from the brow backwards, thinning out over shoulder and chest.
 const hx=x+1.12,hy=y-1.78,face=exp(-((x+1.86)**2+(y-2.03)**2*1.3+z*z*1.6)/.13),mane=ease(-x,.5,.86)*ease(y,.82,1.05)*(1-min(1,1.5*face))
 const ribs=.012*sin(x*15)*ease(abs(z),.2,.4)*ease(x,-.4,-.1)*(1-ease(x,.2,.5))*ease(y,1,1.2)
 const tail=ease(x,1.55,1.62)*(1-ease(y,.4,.52))*.02*sin(atan2(z-.13,x-1.68)*7)
 return mane*.075*locks(atan2(z,hy+.25)*.55,hx*.9-hy*.35+1.5,.17,.27)+ribs+tail
})

// The goddess on her chariot, in the frame of the fountain: she looks down -x and
// her feet rest at y=2.9.
export const goddess=()=>carve(.044,({limb,lump,cut,chain,both})=>{
 lump([1.05,4.72,0],[.56,.42,.64],.16);limb([1.1,4.85,0],[1.16,5.4,0],.45,.355,.14);lump([1.17,5.84,0],[.36,.48,.52],.16)
 limb([1.2,6.13,-.46],[1.2,6.13,.46],.19,.19,.15);limb([1.17,6.2,0],[1.09,6.6,0],.175,.145,.07)
 lump([1.05,6.95,0],[.29,.37,.255],.05);lump([.92,6.77,0],[.19,.18,.17],.06)
 limb([.775,7,0],[.725,6.875,0],.026,.045,.03);lump([.83,7.045,0],[.1,.045,.17],.03)
 lump([.765,6.75,0],[.05,.03,.072],.02);lump([.79,6.665,0],[.06,.05,.07],.03)
 // Knees and shins show through the skirt, cloth hangs between them.
 limb([.6,4.5,0],[-.1,4.36,0],.42,.34,.24);limb([-.32,4.42,0],[-.42,3.22,0],.3,.44,.22);lump([-.46,3.1,0],[.52,.21,.78],.12)
 both(s=>{
   lump([.86,5.8,.2*s],[.19,.19,.19],.09)
   cut([.775,6.965,.1*s],[.05,.036,.062],.025);lump([.805,6.965,.1*s],[.04,.032,.045],.006);lump([.87,6.83,.13*s],[.11,.11,.08],.06)
   chain([[.86,7.17,.1*s,.1],[.95,7.02,.24*s,.105],[1.18,6.85,.27*s,.11],[1.34,6.62,.2*s,.1],[1.2,6.2,.3*s,.075]],.05)
   limb([1,4.62,.31*s],[-.28,4.68,.42*s],.38,.285,.16);limb([-.29,4.62,.42*s],[-.4,3.3,.37*s],.265,.2,.14)
   lump([.45,4.12,.52*s],[.8,.66,.17],.16);lump([-.82,3.0,.27*s],[.25,.095,.115],.05)
 })
 lump([1.4,6.88,0],[.21,.21,.23],.06)
 // One hand on the sceptre, the other with the key in her lap.
 chain([[1.2,6.06,.58,.2],[.74,5.34,1,.15],[-.5,5.5,.96,.09]]);lump([-.62,5.5,.95],[.13,.11,.12],.05)
 chain([[1.2,6.06,-.58,.2],[1.02,5.2,-.97,.155],[.16,5,-.62,.09]]);lump([.05,4.99,-.58],[.14,.08,.1],.05)
 chain([[.08,5.06,-.5,.03],[-.3,5.02,-.3,.03]],.02);lump([-.36,5.02,-.27],[.1,.035,.09],.02)
 // Sleeves, belt and the mantle across the breast.
 both(s=>chain([[1.2,6.1,.6*s,.235],[1.02,5.72,.8*s,.225],[1.06,5.42,.9*s,.16]],.06))
 chain([[1.2,6.27,-.4,.11],[.86,5.98,-.12,.095],[.82,5.6,.24,.1],[1.1,5.22,.46,.12]],.05)
 chain([[1.45,6.15,-.4,.18],[1.5,5.4,-.3,.2],[1.45,4.8,0,.3]],.12)
},(x,y,z)=>{
 // Cloth falls straight from the knees, sags between them and gathers at the belt.
 const hang=(1-ease(y,4.25,4.62))*(1-ease(x,-.12,.3))*ease(y,2.98,3.12),lap=ease(y,4.45,4.7)*(1-ease(y,4.95,5.15))*(1-ease(x,.55,.85))*ease(x,-.5,-.25)
 const side=ease(abs(z),.46,.62)*(1-ease(y,4.5,4.75))*ease(x,-.15,.1),torso=ease(y,4.95,5.1)*(1-ease(y,6.05,6.2))*(1-ease(abs(z),.5,.62))
 const pleat=(q,w)=>{const s=sin(q);return w*(s>0?s**1.4:-.45*abs(s))}
 return hang*pleat(z*19+1.5*sin(y*2.3)+.8*sin(y*5+z*4),.05*(1+.5*(4.3-y)))
   +lap*pleat(x*15+5*z*z+1.2*sin(z*6),.032)+side*pleat(x*16+y*5.5+sin(y*4),.045)
   +torso*(pleat(atan2(z,1.17-x)*11+1.4*sin(y*4),.018)-.03*exp(-((y-5.32)**2)/.0016))
   +(y>6.6?.012*sin(hypot(x-1.05,z)*60+y*24)*ease(hypot(x-.72,z*.8),.24,.32):0)
})

// Horse and rider in bronze. The horse is about 1.9 to the withers and looks down -x.
export const horseman=()=>carve(.03,({limb,lump,cut,chain,both})=>{
 limb([-.46,1.38,0],[.5,1.36,0],.345,.34,.1);lump([-.66,1.42,0],[.3,.42,.29],.12);lump([.68,1.43,0],[.37,.4,.32],.12)
 chain([[-.68,1.58,0,.31],[-.95,1.92,0,.22],[-1.1,2.24,0,.165]],.12);chain([[-.55,1.84,0,.1],[-.86,2.18,0,.085],[-1.08,2.4,0,.07]],.06)
 limb([-1.12,2.26,0],[-1.4,1.94,0],.15,.098,.06);lump([-1.44,1.88,0],[.105,.1,.083],.04);lump([-1.17,2.1,0],[.13,.15,.095],.05)
 both(s=>{
   limb([-1.07,2.37,.065*s],[-1.07,2.54,.085*s],.045,.012,.03);cut([-1.25,2.27,.115*s],[.035,.026,.03],.012);lump([-1.24,2.268,.108*s],[.026,.022,.02],.004);cut([-1.52,1.9,.05*s],[.03,.02,.022],.012)
   lump([-.6,1.22,.2*s],[.2,.34,.13],.08);lump([.62,1.2,.2*s],[.27,.38,.16],.1)
   // The rider's leg, boot and stirrup.
   chain([[0,1.84,.17*s,.15],[-.34,1.54,.39*s,.115],[-.2,1.1,.43*s,.078]],.06);limb([-.19,1.06,.43*s],[-.4,1.01,.44*s],.062,.05,.03);lump([-.28,1.36,.42*s],[.1,.05,.1],.03)
 })
 chain([[-.6,1.06,.18,.15],[-.58,.62,.18,.083],[-.6,.2,.18,.06]],.05);limb([-.62,.13,.18],[-.65,.02,.18],.07,.1,.02)
 chain([[-.66,1.08,-.18,.15],[-1.02,.9,-.18,.082],[-.93,.5,-.18,.058]],.05);limb([-.91,.44,-.18],[-.86,.32,-.18],.066,.09,.02)
 chain([[.56,1.06,.2,.2],[.88,.66,.2,.09],[.79,.22,.2,.064]],.06);limb([.77,.14,.2],[.72,.02,.2],.072,.1,.02)
 chain([[.68,1.06,-.2,.2],[1.06,.68,-.2,.088],[1.09,.22,-.2,.062]],.06);limb([1.08,.14,-.2],[1.03,.02,-.2],.072,.1,.02)
 chain([[1,1.62,0,.08],[1.17,1.46,0,.1],[1.24,.98,0,.125],[1.16,.44,0,.05]],.06)
 lump([.03,1.66,0],[.38,.12,.35],.05)
 lump([.02,1.86,0],[.21,.2,.23],.06);limb([.01,1.96,0],[-.01,2.38,0],.19,.215,.08);limb([0,2.5,-.2],[0,2.5,.2],.11,.11,.08)
 limb([-.01,2.55,0],[-.02,2.7,0],.08,.075,.04);lump([-.03,2.85,0],[.115,.155,.105],.03);lump([-.02,2.665,0],[.17,.05,.175],.02)
 lump([-.15,2.83,0],[.03,.035,.02],.02);lump([-.1,2.74,0],[.055,.06,.05],.03);lump([.02,2.92,0],[.13,.11,.125],.03)
 chain([[0,2.47,.27,.095],[-.02,2.14,.38,.075],[-.42,2.28,.4,.05]],.05);limb([-.44,2.22,.4],[-.74,2.52,.42],.024,.02,.02);lump([-.45,2.27,.4],[.06,.055,.05],.02)
 chain([[0,2.47,-.27,.095],[.05,2.12,-.36,.075],[-.36,2.02,-.16,.05]],.05)
 // The cloak lies over the croup.
 chain([[.12,2.46,0,.17],[.3,2.12,0,.2],[.5,1.82,0,.24],[.82,1.7,0,.2]],.12);both(s=>limb([.2,2.36,.15*s],[.5,1.72,.26*s],.09,.13,.08))
},(x,y,z)=>{
 const mane=ease(-x,.5,.62)*ease(y,1.8+(-x-.55)*.95,1.94+(-x-.55)*.95)*(1-ease(-x,1.12,1.2)),tail=ease(x,1.06,1.14)*(1-ease(y,1.45,1.55)),cloak=ease(x,.16,.26)*ease(y,1.68,1.78)
 return mane*.03*sin(x*34+y*14)+tail*.022*sin(atan2(z,x-1.2)*6+y*3)+cloak*.022*sin(atan2(z,.6)*13+y*2)
})

// Neptune with his trident, 4.4 m tall, looking down +z, standing on y=0.
export const seaGod=()=>carve(.042,({limb,lump,cut,chain,both})=>{
 lump([0,2.42,0],[.42,.34,.33],.12);limb([0,2.5,0],[.03,2.95,.02],.36,.36,.14);lump([.04,3.3,.03],[.52,.42,.34],.14)
 both(s=>{lump([.04+.21*s,3.4,.24],[.22,.16,.12],.07);lump([.04+.42*s,3.42,-.06],[.2,.28,.18],.1)})
 limb([-.46,3.6,0],[.54,3.6,0],.19,.19,.14);limb([.04,3.6,.02],[.04,3.9,.06],.17,.155,.07)
 lump([.04,4.12,.08],[.2,.27,.24],.05);lump([.04,3.98,.17],[.15,.15,.14],.05);limb([.04,4.16,.32],[.04,4.06,.35],.026,.042,.03);lump([.04,4.2,.28],[.14,.036,.07],.025)
 both(s=>{cut([.04+.075*s,4.13,.31],[.045,.03,.04],.02);chain([[.04+.05*s,4.4,.12,.11],[.04+.2*s,4.2,.02,.1],[.04+.2*s,3.9,-.04,.1]],.05)})
 // The beard of a river god.
 chain([[.04,3.93,.25,.12],[.02,3.72,.3,.12],[.05,3.54,.3,.05]],.05)
 chain([[-.2,2.35,0,.27],[-.27,1.28,.06,.18],[-.28,1.12,.06,.17],[-.3,.3,-.02,.1]],.08);lump([-.3,.09,.12],[.12,.1,.28],.05)
 chain([[.22,2.35,.02,.27],[.42,1.32,.26,.18],[.44,1.16,.27,.165],[.5,.32,.06,.1]],.08);lump([.55,.09,.22],[.12,.1,.28],.05)
 chain([[.6,3.55,0,.19],[1.02,3,.06,.145],[1.18,3.62,.32,.1]],.07);lump([1.2,3.72,.36],[.11,.12,.11],.04);limb([1.2,.2,.36],[1.2,5.1,.36],.045,.04,.01)
 for(const d of [-.26,0,.26])limb([1.2+d,5.08,.36],[1.2+d,5.68,.36],.036,.016,.015)
 limb([.94,5.06,.36],[1.46,5.06,.36],.04,.04,.02)
 chain([[-.52,3.55,0,.19],[-.92,2.95,-.06,.145],[-.72,2.45,.34,.095]],.07);lump([-.66,2.4,.42],[.12,.1,.12],.04)
 // Cloth over hip and forearm, and the stump every standing marble leans on.
 chain([[-.7,2.55,.28,.13],[-.2,2.5,.36,.13],[.42,2.42,.18,.15],[.5,1.9,-.18,.2],[.36,.3,-.42,.34]],.12);limb([-.78,2.5,.24],[-.8,1.5,.16],.13,.09,.08);lump([.1,.12,-.2],[.85,.17,.75],.1)
},(x,y,z)=>{
 const hair=y>3.5?.02*sin(atan2(x-.04,z-.05)*9+y*22)*(1-ease(z,.2,.3)*ease(y,3.98,4.04)):0
 const cloth=ease(-z,.1,.25)*(1-ease(y,2.4,2.6)),belly=(1-ease(abs(x-.03),.2,.3))*ease(z,.15,.3)*ease(y,2.55,2.65)*(1-ease(y,3.1,3.2))
 return hair+cloth*.035*sin(x*17+y*3)+belly*.012*(cos(y*28)-1.5*exp(-((x-.03)**2)/.0009))
})

// Weathered rock for a fountain, about one metre across.
export function boulder(){
 const g=new T.IcosahedronGeometry(.57,5),p=g.attributes.position,n=(x,y,z)=>sin(x*3.1+1.3*sin(y*2.7+z))*cos(z*3.4+y*2.2+1.1*sin(x*2.3))
 for(let i=0;i<p.count;i++){
   const x=p.getX(i)*2,y=p.getY(i)*2,z=p.getZ(i)*2
   // Beds and cracks: rock breaks in shelves, not in waves.
   const bed=y*5+1.6*n(x,y,z),shelf=bed-floor(bed),k=1+.2*n(x*1.1,y*1.1,z*1.1)+.09*n(x*2.6+4,y*2.6,z*2.6)+.035*n(x*7,y*7,z*7)-.07*(1-ease(shelf,0,.22))
   p.setXYZ(i,x*k*.5,y*k*.46,z*k*.5)
 }
 g.computeVertexNormals();g.computeBoundingBox();g.computeBoundingSphere()
 return g
}
