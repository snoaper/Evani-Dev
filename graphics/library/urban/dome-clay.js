// Sculpture for the Église du Dôme, modelled in clay.js: the figures in its niches and
// on its parapet, the trophies of arms on the gilded dome and the royal arms in the
// pediment. Nothing in here needs a browser or the engine.
import {model} from './clay.js'

const {sin,cos,min,max,sqrt,atan2,PI}=Math
const X=[1,0,0],Y=[0,1,0],Z=[0,0,1]
const both=make=>{make(1);make(-1)}
const ring=(n,make)=>Array.from({length:n+1},(_,i)=>make(i/n*2*PI))

// ---- figures -------------------------------------------------------------------
// Life size, standing on y=0 and looking along +Z.
function head({limb,lump,cord},{hair=true,beard=0,lean=0}={}){
 const at=(x,y,z)=>[x+lean*(y-1.5),y,z]
 limb(at(0,1.43,0),at(0,1.60,.012),.064,.053,70)
 lump(at(0,1.705,.016),[.079,.113,.098],X,Z,90)
 lump(at(0,1.660,.080),[.054,.066,.036],X,Z,100)
 lump(at(0,1.716,.106),[.060,.015,.020],X,Z,130)
 lump(at(0,1.682,.124),[.015,.036,.021],X,Z,140)
 lump(at(0,1.608,.088),[.036,.027,.029],X,Z,120)
 both(s=>lump(at(s*.041,1.664,.090),[.026,.030,.022],X,Z,120))
 if(hair)both(s=>{
   cord([[...at(s*.045,1.80,.01),.045],[...at(s*.096,1.72,.005),.047],[...at(s*.108,1.61,.0),.050],[...at(s*.128,1.50,.02),.036]],95)
   cord([[...at(s*.02,1.80,-.04),.05],[...at(s*.068,1.69,-.07),.055],[...at(s*.075,1.56,-.075),.055],[...at(s*.09,1.45,-.06),.040]],95)
 })
 if(beard)for(let i=-2;i<=2;i++){
   const x=i*.022
   cord([[...at(x,1.622,.098),.027],[...at(x*1.35,1.622-beard*.5,.128-.006*i*i),.030],[...at(x*.8,1.622-beard*(1-.06*i*i),.118),.010]],120)
 }
}
// A crown: a band and eight fleurons, or closed over the head by two arches.
function crown({limb,lump,cord},closed){
 cord(ring(14,a=>[.095*cos(a),1.795,.012+.112*sin(a),.021]),150,1)
 for(let i=0;i<8;i++){
   const a=(i+.5)*PI/4,c=cos(a),s=sin(a)
   lump([.103*c,1.845,.012+.120*s],[.036,.021,.015],Y,[c,0,s],150)
   lump([.100*c,1.812,.012+.117*s],[.016,.016,.016],X,Z,150)
 }
 if(!closed)return
 both(s=>cord([[s*.095,1.81,.012,.019],[s*.080,1.89,.012,.020],[0,1.925,.012,.022]],140))
 both(s=>cord([[0,1.81,.012+s*.112,.019],[0,1.89,.012+s*.09,.020],[0,1.925,.012,.022]],140))
 limb([0,1.925,.012],[0,2.02,.012],.017,.015,160);limb([-.036,1.985,.012],[.036,1.985,.012],.015,.015,160)
}
const torso=({limb,lump},w=1)=>{
 limb([0,1.04,0],[0,1.34,.005],.140*w,.158*w,56)
 lump([0,1.05,-.005],[.178*w,.130,.130],X,Z,56)
 lump([0,1.335,.010],[.198*w,.150,.125],X,Z,56)
 both(s=>lump([s*.180*w,1.425,-.005],[.080,.068,.078],X,Z,60))
}
// The mantle hangs from both shoulders to the ground behind the figure.
const mantle=({cord,cloth},{fall=.42,turn=0,folds=11}={})=>{
 cloth([0,1.47,-.045],[0,.025,-.10],.185,fall,{folds,deep:.21,flat:.52,turn,soft:62})
 both(s=>cord([[s*.150,1.47,.075,.040],[s*.225,1.27,.105,.046],[s*.262,.86,.120,.050],[s*.300,.42,.135,.055],[s*.325,.05,.150,.060]],72))
}
// Saint Louis: robe, mantle with a fur collar, sceptre and the crown of thorns.
function louis(c){
 const {limb,lump,cord,cloth}=c
 torso(c);head(c,{beard:.07});crown(c,false);mantle(c)
 cloth([0,1.06,.005],[0,.03,.045],.158,.315,{folds:10,deep:.22,flat:.82,turn:.4,soft:64})
 // One knee pushes the robe forward and the folds hang from it.
 limb([.075,1.00,.05],[.105,.58,.190],.100,.080,60);limb([.105,.58,.190],[.110,.10,.170],.080,.060,60)
 for(const [x,z] of [[.02,.22],[.17,.21]])cord([[.085,.62,.215,.020],[x,.34,z+.02,.028],[x*1.1,.05,z+.035,.034]],90)
 both(s=>lump([s*.105,.03,.285],[.10,.034,.050],Z,Y,90))
 cord(ring(12,a=>[.172*cos(a),1.085-.02*sin(a),.128*sin(a),.021]),110,1)
 cord([[0,1.07,.150,.022],[.015,.88,.190,.020],[.008,.66,.205,.024]],110)
 // The collar.
 cord(ring(14,a=>[.150*cos(a),1.452-.055*sin(a),.012+.115*sin(a),.050]),80,1)
 for(let i=0;i<14;i++){const a=i/14*2*PI;lump([.178*cos(a),1.43-.06*sin(a),.012+.142*sin(a)],[.012,.024,.012],Y,Z,150)}
 // Right arm forward with the sceptre, left arm across with the thorns.
 limb([-.190,1.40,0],[-.292,1.150,.045],.072,.062,62);limb([-.292,1.150,.045],[-.300,1.205,.285],.060,.046,62)
 cloth([-.292,1.20,.17],[-.300,.83,.155],.062,.115,{folds:5,deep:.24,flat:.9,soft:80})
 lump([-.302,1.225,.318],[.050,.050,.046],Y,Z,90)
 limb([-.318,.62,.345],[-.292,1.80,.310],.021,.018,210)
 lump([-.290,1.885,.308],[.060,.020,.018],Y,Z,170);both(s=>lump([-.290+s*.036,1.850,.308],[.040,.017,.016],[s*.6,1,0],Z,170))
 limb([.190,1.40,0],[.300,1.150,.050],.072,.062,62);limb([.300,1.150,.050],[.130,1.105,.265],.060,.044,62)
 cloth([.265,1.15,.13],[.285,.74,.150],.070,.135,{folds:5,deep:.25,flat:.8,turn:1,soft:80})
 lump([.112,1.105,.290],[.052,.040,.036],X,Z,90)
 cord(ring(16,a=>[.110+.088*cos(a),1.165+.075*sin(a),.330+.02*sin(a*3),.019]),170,1)
}
// Charlemagne: breastplate, tunic and cloak, a long beard, the sword and the orb.
function charles(c){
 const {limb,lump,cord,cloth}=c
 torso(c,1.06);head(c,{beard:.22});crown(c,true)
 cloth([0,1.46,-.05],[.05,.025,-.12],.195,.43,{folds:9,deep:.24,flat:.50,turn:1.1,soft:62})
 // Muscled breastplate, belt, and the strips of leather under it.
 both(s=>{lump([s*.085,1.350,.100],[.090,.070,.045],X,Z,95);lump([s*.052,1.215,.128],[.046,.036,.026],X,Z,120);lump([s*.050,1.140,.125],[.044,.034,.024],X,Z,120)})
 cord(ring(14,a=>[.192*cos(a),1.060,.145*sin(a),.026]),110,1)
 lump([0,1.060,.158],[.034,.034,.022],X,Z,130)
 for(let i=0;i<15;i++){const a=i/15*2*PI,x=cos(a),z=sin(a);cord([[.190*x,1.03,.145*z,.026],[.222*x,.90,.178*z,.031],[.240*x,.775,.200*z,.020]],120)}
 cloth([0,1.00,0],[0,.62,.015],.170,.245,{folds:12,deep:.17,flat:.86,turn:.3,soft:74})
 // Bare legs with greaves, the left one set forward.
 for(const [s,z] of [[1,.11],[-1,-.01]]){
   limb([s*.085,.92,z*.3],[s*.110,.545,z+.05],.096,.066,66)
   lump([s*.110,.545,z+.075],[.058,.066,.050],X,Z,95)
   limb([s*.112,.52,z+.045],[s*.122,.12,z-.005],.066,.044,72);lump([s*.114,.37,z+.005],[.115,.058,.062],Y,Z,80)
   lump([s*.128,.045,z+.085],[.128,.046,.052],Z,Y,90)
   cord([[s*.05,.505,z+.10,.017],[s*.112,.49,z+.115,.018],[s*.17,.505,z+.08,.017]],130)
 }
 // The cloak is pinned on one shoulder and crosses the chest.
 lump([-.155,1.435,.085],[.036,.036,.024],X,Z,130)
 for(const [d,r] of [[0,.044],[.055,.036],[.110,.030]])cord([[-.150,1.440-d*.4,.090,r],[-.02,1.375-d*1.3,.150,r],[.135,1.235-d*1.6,.130,r],[.225,1.130-d*1.4,.055,r]],86)
 both(s=>cord([[s*.190,1.45,.02,.045],[s*.262,1.22,-.01,.050],[s*.292,.78,.02,.052],[s*.315,.36,.05,.056],[s*(.335-.02*s),.05,.07,.062]],72))
 // Sword down by the right side.
 limb([-.200,1.40,0],[-.332,1.165,.020],.070,.056,64);limb([-.332,1.165,.020],[-.320,1.055,.225],.055,.042,64)
 lump([-.320,1.055,.258],[.048,.046,.042],Y,Z,95)
 limb([-.320,1.140,.262],[-.322,.98,.266],.018,.018,190);lump([-.320,1.165,.260],[.032,.032,.026],X,Z,150)
 limb([-.415,.985,.268],[-.230,.985,.262],.020,.020,190)
 lump([-.330,.53,.292],[.46,.040,.016],[-.02,1,-.05],Z,150)
 // The orb on the left hand.
 limb([.200,1.40,0],[.325,1.185,.030],.070,.056,64);limb([.325,1.185,.030],[.262,1.235,.262],.055,.042,64)
 lump([.258,1.250,.292],[.054,.028,.054],X,Z,95)
 lump([.258,1.358,.296],[.084,.084,.084],X,Z,120);cord(ring(12,a=>[.258+.086*cos(a),1.358,.296+.086*sin(a),.014]),170,1)
 limb([.258,1.44,.296],[.258,1.545,.296],.015,.014,190);limb([.216,1.500,.296],[.300,1.500,.296],.014,.014,190)
}
// Faith: a veiled woman who leans on a tall cross and lifts the chalice.
function faith(c){
 const {limb,lump,cord,cloth}=c
 torso(c,.88);head(c,{hair:false,lean:-.10})
 cloth([0,1.10,.0],[.02,.02,.03],.135,.300,{folds:11,deep:.24,flat:.84,turn:.9,soft:66})
 cloth([.01,1.14,.0],[-.02,.56,.02],.145,.262,{folds:7,deep:.22,flat:.90,turn:2.3,soft:70})
 both(s=>lump([s*.070,1.330,.095],[.060,.060,.048],X,Z,90))
 cord(ring(12,a=>[.140*cos(a),1.190,.118*sin(a),.019]),120,1)
 limb([-.070,1.00,.04],[-.105,.58,.175],.092,.074,62);limb([-.105,.58,.175],[-.085,.08,.140],.074,.055,62)
 both(s=>lump([s*.085-.01,.026,.250],[.090,.030,.044],Z,Y,95))
 // The veil falls from the crown of the head over both shoulders.
 lump([-.022,1.755,-.022],[.105,.098,.118],X,Z,90)
 both(s=>{
   cord([[-.022+s*.088,1.77,.045,.030],[-.018+s*.118,1.64,.040,.036],[s*.150,1.50,.055,.042],[s*.190,1.36,.075,.044],[s*.205,1.14,.060,.040]],92)
   cord([[-.022+s*.060,1.80,-.05,.055],[s*.115,1.60,-.07,.065],[s*.170,1.42,-.07,.070],[s*.205,1.10,-.085,.070],[s*.225,.60,-.10,.075],[s*.235,.08,-.10,.082]],70)
 })
 cord([[0,1.60,-.09,.07],[0,1.20,-.11,.08],[0,.60,-.12,.09],[0,.08,-.12,.10]],62)
 // A length of cloth from the left shoulder round to the right hip.
 for(const [d,r] of [[0,.040],[.060,.034],[.125,.030]])cord([[.170,1.43-d*.3,.055,r],[.075,1.25-d,.135,r],[-.075,1.095-d,.150,r],[-.190,1.02-d,.060,r]],90)
 // The cross.
 limb([.330,.03,.200],[.262,2.06,.075],.029,.027,190);limb([.095,1.830,.085],[.438,1.842,.095],.027,.027,190)
 limb([.168,1.40,0],[.292,1.180,.030],.060,.048,66);limb([.292,1.180,.030],[.262,1.330,.170],.047,.036,66)
 lump([.278,1.360,.155],[.044,.040,.040],Y,Z,100)
 // The chalice.
 limb([-.168,1.40,0],[-.300,1.205,.080],.060,.048,66);limb([-.300,1.205,.080],[-.232,1.390,.272],.047,.036,66)
 lump([-.226,1.415,.292],[.040,.036,.036],Y,Z,100)
 lump([-.224,1.375,.296],[.042,.012,.042],X,Z,150);limb([-.224,1.38,.296],[-.224,1.47,.296],.017,.017,170);lump([-.224,1.515,.296],[.050,.056,.050],X,Z,140)
}
// Strength: helmet and breastplate over a long skirt, a spear and a shield.
function strength(c){
 const {limb,lump,cord,cloth}=c
 torso(c,.92);head(c,{})
 cloth([0,1.08,0],[0,.02,.03],.145,.310,{folds:12,deep:.24,flat:.84,turn:1.7,soft:66})
 cloth([0,1.08,0],[0,.70,.01],.152,.250,{folds:9,deep:.20,flat:.90,turn:.6,soft:74})
 both(s=>lump([s*.075,1.325,.098],[.066,.062,.048],X,Z,95))
 cord(ring(12,a=>[.158*cos(a),1.105,.128*sin(a),.022]),120,1);lump([0,1.235,.135],[.042,.050,.024],X,Z,120)
 limb([.080,1.00,.04],[.115,.58,.185],.094,.074,62);limb([.115,.58,.185],[.095,.08,.150],.074,.055,62)
 both(s=>lump([s*.095,.026,.262],[.092,.030,.046],Z,Y,95))
 mantle(c,{fall:.37,turn:2.2,folds:9})
 // Helmet with a brim and a crest.
 lump([0,1.775,.004],[.096,.082,.118],X,Z,110);cord([[-.10,1.755,.03,.016],[-.06,1.752,.112,.018],[0,1.757,.142,.019],[.06,1.752,.112,.018],[.10,1.755,.03,.016]],140)
 cord([[0,1.84,.10,.022],[0,1.925,.06,.030],[0,1.955,-.02,.034],[0,1.90,-.11,.034],[0,1.76,-.165,.028],[0,1.62,-.170,.016]],110)
 limb([-.176,1.40,0],[-.305,1.190,.060],.062,.050,66);limb([-.305,1.190,.060],[-.300,1.345,.235],.048,.038,66)
 lump([-.300,1.375,.258],[.046,.040,.042],Y,Z,100)
 limb([-.345,.02,.250],[-.280,1.98,.262],.022,.020,210);lump([-.277,2.055,.262],[.078,.030,.014],Y,Z,170)
 // The shield stands on the ground and her hand rests on its rim.
 limb([.176,1.40,0],[.300,1.150,.040],.062,.050,66);limb([.300,1.150,.040],[.330,.945,.170],.048,.036,66);lump([.332,.925,.190],[.052,.030,.044],X,Z,100)
 lump([.330,.480,.205],[.205,.430,.052],X,[.18,0,1],90)
 cord(ring(20,a=>[.330+.196*cos(a),.480+.418*sin(a),.225-.035*cos(a),.021]),140,1)
 lump([.340,.500,.262],[.070,.085,.036],X,[.18,0,1],110);for(let i=0;i<8;i++){const a=i*PI/4;lump([.340+.105*cos(a),.500+.150*sin(a),.252-.02*cos(a)],[.050,.014,.014],[cos(a),1.35*sin(a),0],Z,150)}
}
const people={louis,charles,faith,strength}
export const saint=(name,cell=.026)=>model(people[name],cell)

// ---- reliefs --------------------------------------------------------------------
// Modelled on a flat wall, u across, v up and t out. What lies behind it is dropped.
function relief(build,cell,back=-.02){
 const m=model(build,cell),index=[],t=i=>m.pos[m.index[i]*3+2]
 for(let i=0;i<m.index.length;i+=3)if(max(t(i),t(i+1),t(i+2))>back)index.push(m.index[i],m.index[i+1],m.index[i+2])
 return pack({...m,index})
}
// Leave out the points no face uses any more.
function pack({pos,nor,hollow,index}){
 const to=new Int32Array(hollow.length).fill(-1),out={pos:[],nor:[],hollow:[],index:[]}
 for(const i of index){
   if(to[i]<0){to[i]=out.hollow.length;out.hollow.push(hollow[i]);for(let k=0;k<3;k++){out.pos.push(pos[i*3+k]);out.nor.push(nor[i*3+k])}}
   out.index.push(to[i])
 }
 return out
}
// A fleur-de-lis one metre high round (u,v).
const lis=({lump,cord},u,v,t,h,soft)=>{
 lump([u,v+.16*h,t],[.36*h,.13*h,.10*h],Y,Z,soft)
 both(s=>cord([[u+s*.07*h,v-.18*h,t,.075*h],[u+s*.20*h,v+.12*h,t,.090*h],[u+s*.37*h,v+.20*h,t,.075*h],[u+s*.42*h,v+.02*h,t,.045*h]],soft))
 lump([u,v-.20*h,t+.02*h],[.24*h,.055*h,.07*h],X,Z,soft)
 lump([u,v-.36*h,t],[.17*h,.075*h,.07*h],Y,Z,soft)
}
// The drapery of a flag that hangs from its pole between two of its points.
const flag=({cord},a,b,drop,r,soft)=>{
 for(let i=0;i<4;i++){
   const t=(i+.5)/4,x=a[0]+(b[0]-a[0])*t,y=a[1]+(b[1]-a[1])*t,z=a[2]+.10*r*(i%2),l=drop*(.75+.35*sin(i*2.1+1)),w=Math.sign(b[0]-a[0])||1
   cord([[x,y,z,r*.8],[x+w*r*1.0,y-l*.35,z+r*.5,r],[x+w*r*.3,y-l*.72,z+r*.2,r*1.05],[x+w*r*.9,y-l,z,r*.45]],soft)
 }
}
const pole=({limb,lump},a,b,r,soft)=>{
 limb(a,b,r,r,soft)
 const l=sqrt((b[0]-a[0])**2+(b[1]-a[1])**2),d=[(b[0]-a[0])/l,(b[1]-a[1])/l,0]
 lump(b.map((v,i)=>v+d[i]*r*4),[r*5.5,r*2.1,r*1.1],d,Z,soft)
}
function armour({limb,lump,cord},u,v,k,soft){
 // A breastplate one metre high with a plumed helmet above it.
 const at=(x,y,z)=>[u+x*k,v+y*k,z*k],r=(...n)=>n.map(q=>q*k)
 lump(at(0,.02,.06),r(.46,.50,.26),X,Z,soft);lump(at(0,-.34,.05),r(.36,.22,.22),X,Z,soft)
 both(s=>{
   lump(at(s*.20,.16,.25),r(.20,.16,.10),X,Z,soft*1.4);lump(at(s*.52,.24,.04),r(.17,.20,.17),X,Z,soft)
   for(let i=0;i<3;i++)lump(at(s*(.14+.17*i),-.62,.12-.02*i*i),r(.17,.070,.06),Y,Z,soft*1.6)
 })
 lump(at(0,.86,.13),r(.27,.31,.25),X,Z,soft);lump(at(0,.80,.34),r(.17,.045,.07),X,Z,soft*1.6)
 cord([[...at(-.29,.72,.10),.06*k],[...at(0,.68,.34),.065*k],[...at(.29,.72,.10),.06*k]],soft*1.4)
 for(const [x,y,w] of [[-.42,1.30,.10],[-.16,1.48,.12],[.14,1.50,.12],[.42,1.32,.10]])cord([[...at(x*.2,1.10,.12),.08*k],[...at(x*.6,1.28,.18),w*k],[...at(x,y,.12),w*.95*k],[...at(x*1.45,y-.10,.06),.05*k]],soft*1.3)
}
// One panel of the dome: a swag, crossed guns, shield, armour and colours, the
// frame of the small window and a chain of husks that runs out below the lantern.
function trophy(c){
 const {limb,lump,cord}=c
 for(let i=0;i<=16;i++){
   const t=i/8-1,u=t*3.15,v=1.95-1.25*(1-t*t),r=.15+.12*(1-t*t)
   lump([u,v,.10],[r,r,r],X,Z,22)
   both(s=>lump([u+.12*s,v+s*r*.95,.06],[r*1.15,r*.45,r*.40],[1,1.2*t+s*.8,.2],Z,26))
 }
 both(s=>{
   lump([s*3.15,2.15,.08],[.26,.26,.20],X,Z,22);cord([[s*3.15,2.05,.08,.14],[s*3.32,1.45,.08,.18],[s*3.10,.80,.06,.15],[s*3.30,.30,.05,.08]],22)
   limb([s*.4,3.75,.08],[s*3.05,2.75,.10],.32,.22,22);lump([s*3.10,2.72,.10],[.13,.31,.28],[1,-.4*s,0],Z,24);lump([s*1.7,3.25,.10],[.10,.36,.33],[1,-.4*s,0],Z,24)
   for(const [a,b,d] of [[[s*.7,4.2,-.02],[s*3.15,7.55,0],1.9],[[s*.6,5.0,-.02],[s*2.45,9.25,0],2.0],[[s*.4,6.4,-.02],[s*1.35,10.2,0],1.7]]){pole(c,a,b,.105,24);flag(c,[a[0]+(b[0]-a[0])*.42,a[1]+(b[1]-a[1])*.42,.05],[a[0]+(b[0]-a[0])*.93,a[1]+(b[1]-a[1])*.93,.05],d,.21,20)}
   for(let i=0;i<3;i++)lump([s*(.30+.52*i),2.42-.10*i,.12],[.25,.25,.25],X,Z,24)
 })
 lump([0,4.85,.02],[1.20,1.55,.50],X,Z,15)
 cord(ring(24,a=>[1.12*cos(a),4.85+1.46*sin(a),.26,.15]),22,1)
 lump([0,4.95,.50],[.38,.42,.18],X,Z,24)
 for(let i=0;i<12;i++){const a=i*PI/6;lump([.62*cos(a),4.95+.72*sin(a),.44],[.26,.075,.075],[cos(a),1.15*sin(a),0],Z,30)}
 armour(c,0,7.35,1.42,16)
 // The window. Its dark pane is a part of its own.
 cord([[-.86,12.95,.14,.19],[-.86,14.45,.14,.19],[-.62,15.15,.16,.19],[0,15.45,.18,.20],[.62,15.15,.16,.19],[.86,14.45,.14,.19],[.86,12.95,.14,.19]],24)
 limb([-1.2,12.75,.14],[1.2,12.75,.14],.19,.19,24)
 for(let i=-3;i<=3;i++){const a=i*.36;lump([.62*sin(a)*1.2,15.55+.50*cos(a),.18],[.50,.15,.17],[sin(a),cos(a),0],Z,22)}
 both(s=>{
   cord([[s*1.10,12.95,.10,.19],[s*1.52,13.35,.12,.20],[s*1.18,13.95,.12,.18],[s*1.48,14.60,.10,.16],[s*1.18,14.95,.08,.10]],24)
   cord([[s*1.15,12.60,.10,.13],[s*1.62,11.95,.10,.19],[s*1.42,11.25,.08,.17],[s*1.66,10.70,.05,.08]],22)
 })
 // Husks.
 for(let i=0;i<9;i++){
   const v=17.35+i*.92,k=1-.062*i
   both(s=>lump([s*.40*k,v+.10,.08],[.56*k,.19*k,.12],[s*.75,-1,0],Z,22))
   lump([0,v,.15],[.24*k,.24*k,.20*k],X,Z,22)
 }
 lis(c,0,26.2,.10,1.5,24)
}
// The dome in the kit is 18 m in radius with a rise of 29. The panel is bent round it.
const profile=(()=>{
 const rows=[];let run=0
 for(let i=0;i<=400;i++){
   const t=i/400*1.45,r=18*cos(t)**.86,y=57+29*sin(t),p=rows.at(-1)
   if(p)run+=sqrt((r-p.r)**2+(y-p.y)**2)
   rows.push({r,y,run})
 }
 return rows
})()
export function onDome(v){
 const i=max(1,min(profile.length-1,profile.findIndex(p=>p.run>=v))),a=profile[i-1],b=profile[i],f=min(1,max(0,(v-a.run)/(b.run-a.run))),l=b.run-a.run
 return {r:a.r+(b.r-a.r)*f,y:a.y+(b.y-a.y)*f,dr:(b.r-a.r)/l,dy:(b.y-a.y)/l}
}
export function domeTrophy(cell=.18){
 const m=relief(trophy,cell,.01)
 for(let i=0;i<m.pos.length;i+=3){
   const [u,v,t]=[m.pos[i],m.pos[i+1],m.pos[i+2]],[a,b,n]=[m.nor[i],m.nor[i+1],m.nor[i+2]]
   const {r,y,dr,dy}=onDome(max(0,v)),w=u/r,s=sin(w),q=cos(w),R=r+t*dy
   m.pos[i]=R*s;m.pos[i+1]=y-t*dr;m.pos[i+2]=R*q
   // The frame on the dome: along the parallel, up the rib, and out.
   m.nor[i]=a*q+b*dr*s+n*dy*s;m.nor[i+1]=b*dy-n*dr;m.nor[i+2]=-a*s+b*dr*q+n*dy*q
 }
 return m
}
// The arms of France in the pediment, 27 m wide and 5 high, between colours, guns,
// drums and palm branches that run out into the corners.
function arms(c){
 const {limb,lump,cord}=c
 lump([0,1.72,.04],[1.02,1.28,.40],X,Z,24)
 cord(ring(26,a=>[.98*cos(a),1.72+1.22*sin(a)-.10*(1-Math.abs(cos(a)))*(sin(a)<0?1:0),.24,.115]),34,1)
 for(const [u,v] of [[-.36,2.10],[.36,2.10],[0,1.32]])lis(c,u,v,.42,.66,44)
 // The crown above it.
 cord([[-.62,3.02,.10,.10],[-.32,2.97,.30,.10],[0,2.95,.36,.10],[.32,2.97,.30,.10],[.62,3.02,.10,.10]],36)
 for(const u of [-.60,-.31,0,.31,.60])lis(c,u,3.24,.34-.42*u*u,.42,46)
 both(s=>cord([[s*.62,3.30,.10,.075],[s*.50,3.66,.16,.08],[0,3.92,.22,.09]],36));cord([[0,3.35,.34,.075],[0,3.72,.34,.08],[0,3.92,.22,.09]],36)
 lump([0,4.02,.22],[.10,.12,.10],X,Z,40)
 both(s=>{
   for(const [a,b,d] of [[[s*.8,.7,-.02],[s*2.25,3.38,0],1.10],[[s*.9,.6,-.02],[s*3.55,3.00,0],1.15],[[s*1.0,.5,-.02],[s*4.85,2.52,0],.95]]){pole(c,a,b,.055,40);flag(c,[a[0]+(b[0]-a[0])*.45,a[1]+(b[1]-a[1])*.45,.05],[a[0]+(b[0]-a[0])*.93,a[1]+(b[1]-a[1])*.93,.05],d,.135,30)}
   armour({limb,lump,cord},s*2.55,1.00,1.02,26)
   // Drum.
   lump([s*4.35,.72,.14],[.60,.60,.26],X,Z,34);cord(ring(18,a=>[s*4.35+.58*cos(a),.72+.58*sin(a),.28,.065]),46,1);limb([s*3.9,1.05,.44],[s*4.75,.50,.44],.045,.03,50)
   // Gun on its wheel.
   limb([s*4.7,.62,.22],[s*8.35,1.12,.20],.34,.20,34);lump([s*8.42,1.13,.20],[.11,.27,.25],[1,.14*s,0],Z,40);for(const u of [5.6,6.7,7.6])lump([s*u,.62+(u-4.7)*.137,.22],[.07,.345-.035*(u-4.7),.33],[1,.14*s,0],Z,42)
   cord(ring(20,a=>[s*5.9+.74*cos(a),.80+.74*sin(a),.44,.085]),44,1);lump([s*5.9,.80,.46],[.15,.15,.13],X,Z,44)
   for(let i=0;i<8;i++){const a=i*PI/4+.2;limb([s*5.9,.80,.44],[s*5.9+.70*cos(a),.80+.70*sin(a),.42],.050,.045,46)}
   for(const [u,v] of [[7.15,.26],[7.65,.26],[8.15,.26],[7.40,.66],[7.90,.66]])lump([s*u,v,.30],[.25,.25,.25],X,Z,42)
   // Palm.
   cord([[s*8.5,.28,.16,.09],[s*10.2,.42,.14,.075],[s*12.2,.22,.08,.045]],40)
   for(let i=0;i<11;i++){const u=8.75+i*.30,v=.33+.10*sin((u-8.5)*.85),l=.56-.030*i;for(const f of [-1,1])lump([s*(u+.16),v+f*l*.38,.14],[l,.085,.06],[s,f*(f>0?.62:.34),0],Z,42)}
 })
}
export const pediment=(cell=.10)=>relief(arms,cell)
// A pot of fire as they stand round the drum, 2.6 m high.
export const flames=(cell=.07)=>model(({cord,lump})=>{
 for(let i=0;i<7;i++){const a=i*2*PI/7,r=i?.20:0;cord([[r*cos(a),0,r*sin(a),.17],[r*1.25*cos(a+.35),.30,r*1.25*sin(a+.35),.17],[r*.7*cos(a+.8),.62,r*.7*sin(a+.8),.12],[r*.5*cos(a+1.3),.86+.10*sin(i*2.6),r*.5*sin(a+1.3),.03]],34)}
 lump([0,.02,0],[.36,.10,.36],X,Z,34)
},cell)
