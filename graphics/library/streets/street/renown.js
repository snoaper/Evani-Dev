// The gilded groups on the pylons of the Pont Alexandre III: Fame with her trumpet
// holds a rearing Pegasus by the bridle. +X is where the horse looks, +Z the side she
// stands on. Modelled in the horse's own metres and cast half as large again.
import {model,curve} from '../../urban/clay.js'

const {sin,cos,sqrt,min,max,PI}=Math
const mix=(a,b,t)=>a+(b-a)*t
const mixed=(a,b,t)=>a.map((v,i)=>mix(v,b[i],t))
const unit=v=>{const l=sqrt(v[0]*v[0]+v[1]*v[1]+v[2]*v[2]);return v.map(q=>q/l)}
const cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
const both=make=>{make(1);make(-1)}
const SCALE=1.52
// Where Fame stands, and the hand that holds the bridle.
const X=.70,Z=.62,HAND=[X+.20,2.17,Z-.45]
// Shoulder, elbow, wrist and tip of a raised wing.
const wingBones=s=>[[.06,1.97,s*.17],[-.21,2.40,s*.43],[.04,2.90,s*.72],[-.05,3.24,s*.87]]

function figures({limb,lump,cord,cloth}){
 const rise=[.70,.72,0]
 // Barrel, ribs, chest and croup along a spine that climbs at 45 degrees.
 lump([-.17,1.49,0],[.58,.315,.265],rise)
 lump([.03,1.69,0],[.43,.355,.285],rise)
 lump([.24,1.86,0],[.31,.33,.25],rise)
 lump([-.49,1.23,0],[.34,.31,.265],rise)
 both(s=>{
   // Haunch, stifle fold, shoulder blade, upper arm and breast.
   lump([-.57,1.13,s*.145],[.285,.25,.165],[.35,.94,0])
   lump([-.36,1.07,s*.165],[.22,.16,.12],[.7,-.7,0])
   lump([.24,1.90,s*.185],[.27,.13,.10],[.35,.94,0])
   lump([.37,1.70,s*.195],[.20,.145,.105],[-.55,.83,0])
   lump([.50,1.80,s*.092],[.17,.135,.105],[.12,.99,0])
   lump([-.02,1.42,s*.20],[.30,.13,.09],rise)
 })
 // Hind legs, one set further under the body than the other.
 for(const [s,f] of [[1,0],[-1,.15]]){
   const z=s*.17,stifle=[-.21+f*.5,.86,s*.19],hock=[-.68+f,.53,z],heel=[-.56+f,.17,z]
   limb([-.50,1.13,s*.16],stifle,.20,.105)
   lump([stifle[0]+.02,stifle[1]+.02,stifle[2]],[.105,.10,.082])
   limb([-.32+f*.5,.86,s*.185],hock,.125,.050)
   limb([-.50+f*.7,.83,s*.18],[hock[0]-.045,hock[1]+.055,z],.066,.022,60)
   lump([hock[0]-.012,hock[1],z],[.078,.054,.046],[.4,.9,0],[0,0,1],60)
   lump([hock[0]-.05,hock[1]+.05,z],[.034,.03,.028],[1,0,0],[0,0,1],70)
   limb(hock,heel,.041,.034,60)
   limb([hock[0]-.03,hock[1]-.04,z],[heel[0]-.028,heel[1]+.03,z],.022,.020,70)
   lump(heel,[.052,.047,.045],[1,0,0],[0,0,1],60)
   limb(heel,[heel[0]+.065,.08,z],.038,.046,60)
   limb([heel[0]+.075,.085,z],[heel[0]+.10,.02,z],.056,.080,70)
 }
 // The forelegs strike out, one high and one folded.
 for(const [s,knee,fetlock,toe] of [[1,[.84,1.80,.20],[.93,1.47,.20],[.87,1.35,.20]],[-1,[.74,1.47,-.19],[.55,1.21,-.19],[.43,1.24,-.19]]]){
   const elbow=[.40,1.57,s*.185]
   limb([.34,1.70,s*.18],elbow,.155,.115)
   limb(elbow,knee,.112,.050)
   limb([.44,1.64,s*.20],mixed(elbow,knee,.62),.075,.050)
   lump(knee,[.064,.062,.052],[1,0,0],[0,0,1],64)
   limb(knee,fetlock,.039,.032,64)
   lump(fetlock,[.049,.045,.043],[1,0,0],[0,0,1],64)
   limb(fetlock,mixed(fetlock,toe,.55),.035,.042,64)
   limb(mixed(fetlock,toe,.6),toe,.052,.073,72)
 }
 // Neck: a crest, a throat and the muscle between them.
 cord([[.08,2.02,0,.15],[.23,2.31,0,.115],[.40,2.56,0,.088],[.60,2.70,0,.070]],34)
 cord([[.40,1.96,0,.155],[.52,2.20,0,.115],[.61,2.41,0,.090],[.70,2.55,0,.078]],34)
 both(s=>cord([[.27,1.98,s*.09,.145],[.39,2.26,s*.052,.112],[.55,2.50,s*.034,.082]],34))
 // Head, held in by the bridle.
 lump([.735,2.655,0],[.135,.092,.080],[.62,-.55,0],[0,0,1],56)
 limb([.78,2.635,0],[1.005,2.31,0],.074,.048,56)
 limb([.80,2.52,0],[.955,2.265,0],.050,.032,60)
 lump([1.018,2.292,0],[.066,.058,.054],[.5,-.8,0],[0,0,1],64)
 lump([.965,2.235,0],[.036,.028,.034],[.6,-.8,0],[0,0,1],70)
 both(s=>{
   lump([.785,2.545,s*.048],[.112,.085,.036],[.55,-.7,0],[0,0,1],64)
   lump([.815,2.665,s*.068],[.040,.026,.020],[.6,-.7,0],[0,0,1],90)
   lump([1.045,2.335,s*.040],[.026,.018,.016],[.4,-.9,0],[0,0,1],90)
   limb([.655,2.74,s*.056],[.665,2.80,s*.068],.026,.034,80)
   limb([.665,2.80,s*.068],[.675,2.905,s*.074],.034,.006,80)
 })
 // The mane flies back in locks, and the tail streams behind.
 for(let i=0;i<11;i++){
   const t=i/10,x=mix(.62,.06,t),y=mix(2.775,2.12,t**1.12),s=i%2?1:-1,l=.31+.10*sin(i*2.3)
   cord([[x+.04,y-.03,s*.02,.036],[x-l*.34,y+.07,s*.055,.040],[x-l*.74,y+.05*sin(i*3.1),s*.105,.030],[x-l*1.18,y-.06+.10*sin(i*1.7),s*.14,.005]],72)
 }
 for(let i=0;i<4;i++)cord([[.67,2.76,(i-1.5)*.03,.026],[.78,2.79-.012*i,(i-1.5)*.045,.024],[.88,2.69-.015*i,(i-1.5)*.05,.006]],80)
 for(let i=0;i<9;i++){
   const a=(i-4)/4,b=.07*sin(i*2.6)
   cord([[-.70,1.33,a*.03,.052],[-.93,1.36+.03*sin(i*1.9),a*.075,.050],[-1.19+b,1.16+b,a*.15,.044],[-1.33+b*1.3,.80,a*.20+b*.6,.034],[-1.25+b*2.4,.42+.10*sin(i*4.1),a*.17+b,.005]],62)
 }
 // The rock and the wave of cloud that carry the horse's weight.
 for(let i=0;i<22;i++){
   const a=i*2.39996,r=.95*sqrt((i+.5)/22),x=.03+r*cos(a)*.98,z=.10+r*sin(a)*.78,h=.20+.07*sin(i*5.3)
   lump([x,-.02,z],[.27+.05*sin(i*3.7),h*(1.15-.55*r),.21],[cos(i*1.9),.25*sin(i*2.7),sin(i*1.9)],[0,1,0],46)
 }
 for(const [x,y,z,r] of [[-.02,.24,-.05,.23],[.12,.42,.05,.20],[.02,.62,-.04,.19],[.08,.80,.03,.17],[-.02,.98,-.02,.17],[.04,1.12,.02,.16]]){
   lump([x,y,z],[r,r*.72,r*.82],[1,.45,.3],[0,0,1],46)
   lump([x+r*.7,y+r*.35,z+r*.45],[r*.5,r*.36,r*.42],[1,.6,.2],[0,0,1],56)
   lump([x-r*.7,y+r*.25,z-r*.4],[r*.52,r*.36,r*.42],[1,-.5,.2],[0,0,1],56)
 }
 // Fame. The cloth is blown back against her and out behind.
 cloth([X,1.14,Z],[X-.12,.10,Z+.03],.148,.39,{folds:9,deep:.24,flat:.86,turn:.7,soft:52})
 cloth([X-.02,1.20,Z],[X-.10,.72,Z+.02],.150,.285,{folds:7,deep:.20,flat:.92,turn:2.1,soft:56})
 lump([X,1.12,Z],[.160,.145,.130],[0,0,1],[1,0,0],50)
 limb([X,1.13,Z],[X+.02,1.44,Z],.118,.122,50)
 lump([X+.02,1.49,Z],[.180,.130,.105],[0,0,1],[1,0,0],50)
 both(s=>lump([X+.108,1.475,Z+s*.074],[.066,.060,.060],[1,0,0],[0,0,1],70))
 // A girdle, and one knee that pushes the cloth forward.
 cord([[X+.13,1.23,Z,.018],[X,1.235,Z+.135,.018],[X-.13,1.23,Z,.018],[X,1.235,Z-.135,.018],[X+.13,1.23,Z,.018]],80)
 limb([X+.05,1.06,Z+.07],[X+.19,.66,Z+.08],.112,.078,50)
 limb([X+.19,.66,Z+.08],[X+.05,.20,Z+.09],.078,.046,50)
 limb([X+.02,1.58,Z],[X+.045,1.72,Z],.050,.044,60)
 lump([X+.068,1.815,Z],[.112,.083,.070],[.12,1,0],[0,0,1],64)
 lump([X+.150,1.800,Z],[.030,.018,.014],[.25,1,0],[0,0,1],90)
 lump([X+.112,1.735,Z],[.030,.024,.024],[1,0,0],[0,0,1],80)
 lump([X+.018,1.852,Z],[.108,.100,.093],[1,.5,0],[0,0,1],60)
 lump([X-.095,1.825,Z],[.062,.052,.050],[1,.2,0],[0,0,1],64)
 for(let i=0;i<12;i++){const a=i/6*PI;lump([X+.045+.106*cos(a),1.888+.030*cos(a),Z+.100*sin(a)],[.034,.015,.018],[-sin(a),.6,cos(a)],[0,1,0],90)}
 // The bridle arm goes up to the horse, the other lifts the trumpet.
 limb([X+.01,1.56,Z-.165],[X+.13,1.83,Z-.30],.056,.041,62)
 limb([X+.13,1.83,Z-.30],HAND,.041,.027,62)
 lump(HAND,[.046,.034,.030],[.3,.9,-.3],[0,0,1],70)
 limb([X+.01,1.56,Z+.165],[X+.19,1.53,Z+.35],.056,.042,62)
 limb([X+.19,1.53,Z+.35],[X+.375,1.80,Z+.23],.042,.027,62)
 lump([X+.39,1.83,Z+.215],[.046,.034,.030],[.4,.9,0],[0,0,1],70)
 // The mantle: swags from the shoulder that stream past the horse.
 for(const [y,z,r] of [[0,.05,1],[-.12,.13,.85],[.10,.11,.75],[-.05,.20,.7]])
   cord([[X-.06,1.55+y*.3,Z+.12,.046*r],[X-.30,1.62+y,Z+.20+z,.062*r],[X-.62,1.45+y,Z+.22+z,.066*r],[X-.96,1.50+y*1.4,Z+.16+z,.046*r],[X-1.28,1.36+y*2.2,Z+.20+z,.006]],52)
 // The arms of both wings, with the shoulder's small feathers as a soft swelling.
 both(s=>{
   const w=wingBones(s)
   limb(w[0],w[1],.115,.082,40);limb(w[1],w[2],.082,.056,44);limb(w[2],w[3],.056,.020,50)
   for(const [t,a,b,r] of [[.5,0,1,.25],[.1,0,1,.22],[.35,1,2,.23],[.85,1,2,.18]]){
     const p=mixed(w[a],w[b],t),way=unit([-.80,.50,s*.12])
     lump(p.map((v,i)=>v+way[i]*r*.45),[r,.115,.045],way,[0,-.26,s],44)
   }
 })
}

// Flat shaded pieces are added to the skin as they are.
function face(out,p,dark){
 const n=unit(cross(p[1].map((v,k)=>v-p[0][k]),p[3].map((v,k)=>v-p[0][k]))),o=out.pos.length/3
 p.forEach((v,i)=>{out.pos.push(...v);out.nor.push(...n);out.hollow.push(dark[i])})
 out.index.push(o,o+1,o+2,o,o+2,o+3)
}
// One feather: a blade with a quill down the middle, bent back a little to its tip.
function blade(out,root,way,flat,len,width,bend,thick=.013,n=4){
 const side=cross(way,flat),rows=[]
 for(let i=0;i<=n;i++){
   const t=i/n,w=width*(i===n?.12:min(1,.6+1.5*t)*(1-.6*t**3.2))*.5,c=[0,1,2].map(k=>root[k]+way[k]*len*t+(side[k]*bend[0]+flat[k]*bend[1])*len*t*t)
   const at=(a,b)=>c.map((v,k)=>v+side[k]*a+flat[k]*b),h=thick*(1-.6*t)
   rows.push([at(-w,-h*.6),at(0,h),at(w,-h*.6),at(0,-h)])
 }
 for(let j=0;j<4;j++)for(let i=0;i<n;i++)face(out,[rows[i][j],rows[i][(j+1)%4],rows[i+1][(j+1)%4],rows[i+1][j]],i?[.1,.1,.05,.05]:[.65,.65,.1,.1])
}
function wing(out,s){
 const w=wingBones(s),arm=t=>t<.34?mixed(w[0],w[1],t/.34):t<.74?mixed(w[1],w[2],(t-.34)/.40):mixed(w[2],w[3],(t-.74)/.26)
 // Flight feathers from the tip down to the body, then two rows of coverts.
 const row=(n,from,to,long,width,lift,turn)=>{
   for(let i=0;i<n;i++){
     const q=i/(n-1),t=mix(from,to,q),a=mix(1.36,-.16,q**.86)+turn,out_=mix(.30,.10,q)
     const way=unit([-cos(a),sin(a),s*(out_+.08*sin(a))]),f=[0,-.26,s],k=way[1]*f[1]+way[2]*f[2],flat=unit(f.map((v,j)=>v-way[j]*k)),r=arm(t)
     blade(out,r.map((v,j)=>v+flat[j]*lift-way[j]*.03),way,flat,long(q),width*(1-.14*q),[-.12*s*(1-q),.10-.20*(1-q)])
   }
 }
 row(20,1,.08,q=>mix(1.06,.60,q**.8)*(q<.12?.86+q:1),.150,0,0)
 for(const f of [1,-1]){
   row(15,.96,.08,q=>mix(.60,.40,q),.130,f*.030,.06)
   row(13,.92,.10,q=>mix(.34,.27,q),.115,f*.054,.12)
 }
}
// A round bar along a curve of [x,y,z,radius]: the reins and the trumpet.
function tube(out,rows,sides=6,steps=4){
 const p=curve(rows,steps),n=p.length,o=out.pos.length/3
 let u=[0,1,0]
 for(let i=0;i<n;i++){
   const a=p[max(0,i-1)],b=p[min(n-1,i+1)],way=unit([b[0]-a[0],b[1]-a[1],b[2]-a[2]]),v=unit(cross(way,u))
   u=cross(v,way)
   for(let j=0;j<sides;j++){
     const c=cos(j/sides*2*PI),s=sin(j/sides*2*PI),m=v.map((q,k)=>q*c+u[k]*s)
     out.pos.push(...m.map((q,k)=>p[i][k]+q*p[i][3]));out.nor.push(...m);out.hollow.push(.1)
   }
 }
 for(let i=0;i<n-1;i++)for(let j=0;j<sides;j++){
   const a=o+i*sides+j,b=o+i*sides+(j+1)%sides
   out.index.push(a,b,b+sides,a,b+sides,a+sides)
 }
}
function harness(out){
 both(s=>{
   tube(out,[[.985,2.325,s*.060,.010],[.88,2.44,s*.094,.010],[.76,2.62,s*.094,.010],[.70,2.755,s*.05,.010]],5,3)
   tube(out,[[1.03,2.40,s*.02,.009],[.965,2.40,s*.066,.009],[.88,2.40,s*.062,.009],[.86,2.42,0,.009]],5,2)
 })
 tube(out,[[.985,2.325,.06,.012],[.96,2.25,.12,.012],HAND.concat(.012),[X+.10,2.02,Z-.38,.012],[X-.16,2.13,Z-.40,.012],[.24,2.24,.15,.012]],5,3)
 tube(out,[[.985,2.325,-.06,.012],[.78,2.20,-.17,.012],[.40,2.18,-.20,.012],[.16,2.24,-.12,.012]],5,3)
 // Collar round the shoulders.
 tube(out,[[.06,2.17,0,.022],[.14,2.08,.21,.022],[.36,1.98,.275,.022],[.60,1.86,.17,.022],[.665,1.83,0,.022],[.60,1.86,-.17,.022],[.36,1.98,-.275,.022],[.14,2.08,-.21,.022],[.06,2.17,0,.022]],5,3)
 // The trumpet at her lips, with a bell at its end.
 const a=[X+.158,1.775,Z+.01],b=[X+1.10,2.16,Z+.50],at=t=>mixed(a,b,t)
 tube(out,[[...at(0),.016],[...at(.03),.012],[...at(.5),.015],[...at(.52),.026],[...at(.54),.015],[...at(.78),.022],[...at(.90),.042],[...at(.97),.085],[...at(1),.125]],10,2)
 tube(out,[[...at(1),.125],[...at(.985),.10],[...at(.93),.03],[...at(.92),.004]],10,1)
}
// The whole group as plain arrays. `mirror` puts Fame on the other side.
export function renown(mirror=false,cell=.045){
 const clay=model(figures,cell),out={pos:Array.from(clay.pos),nor:Array.from(clay.nor),index:Array.from(clay.index),hollow:Array.from(clay.hollow)}
 wing(out,1);wing(out,-1);harness(out)
 const f=mirror?-1:1
 for(let i=0;i<out.pos.length;i+=3){
   out.pos[i]*=SCALE;out.pos[i+1]*=SCALE;out.pos[i+2]*=SCALE*f;out.nor[i+2]*=f
 }
 if(mirror)for(let i=0;i<out.index.length;i+=3){const b=out.index[i+1];out.index[i+1]=out.index[i+2];out.index[i+2]=b}
 return out
}
