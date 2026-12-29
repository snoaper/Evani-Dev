import * as T from 'three'
import {pass,paint,sheetTarget} from './screen.js'
import {hazeUniforms} from '../haze.js'

// The last step from light to picture: exposure, glow, a film response with
// a long shoulder, a light grade per weather, sharpening and grain.
const meter=`in vec2 st;
 uniform sampler2D small,held;
 uniform float speed;
 out vec4 o;
 void main(){
   float sum=0.,total=0.;
   for(int y=0;y<6;y++)for(int x=0;x<8;x++){
     vec2 p=(vec2(float(x),float(y))+.5)/vec2(8.,6.);
     // The road and the tank matter more than the sky at the top.
     float w=exp(-3.*dot(p-vec2(.5,.42),p-vec2(.5,.42)))*(p.y>.62?.55:1.);
     vec3 c=textureLod(small,p,0.).rgb;
     sum+=log2(max(.0008,dot(c,vec3(.2126,.7152,.0722))))*w;total+=w;
   }
   float goal=sum/total,last=textureLod(held,vec2(.5),0.).r;
   o=vec4(speed>=1.||isnan(last)?goal:mix(last,goal,speed),0.,0.,1.);
 }`
const print=`in vec2 st;
 uniform sampler2D picture,glow,held;
 uniform float grading,sharpness,seconds,glowing,raw;
 uniform vec2 exposure;
 uniform vec4 weather;
 out vec4 o;
 const vec3 Y=vec3(.2126,.7152,.0722);
 // AgX by Troy Sobotka, curve fitted by Benjamin Wrensch. Bright colours
 // bleach towards white the way film does, instead of clipping to a primary.
 vec3 film(vec3 c){
   c=mat3(.842479062253094,.0423282422610123,.0423756549057051,.0784335999999992,.878468636469772,.0784336,.0792237451477643,.0791661274605434,.879142973793104)*c;
   vec3 x=clamp((log2(max(c,vec3(1.e-8)))+12.47393)/16.5,0.,1.),q=x*x,r=q*q;
   return 15.5*r*q-40.14*r*x+31.96*r-6.868*q*x+.4298*q+.1191*x-.00232;
 }
 vec3 unfilm(vec3 c){
   return mat3(1.19687900512017,-.0528968517574562,-.0529716355144438,-.0980208811401368,1.15190312990417,-.0980434501171241,-.0990297440797205,-.0989611768448433,1.15107367264116)*c;
 }
 float speck(vec2 p){return fract(sin(dot(p,vec2(12.9898,78.233)))*43758.5453);}
 void main(){
   vec2 px=1./vec2(textureSize(picture,0));
   vec3 c=max(textureLod(picture,st,0.).rgb,vec3(0.));
   vec3 n=textureLod(picture,st+vec2(0.,px.y),0.).rgb,s=textureLod(picture,st-vec2(0.,px.y),0.).rgb;
   vec3 e=textureLod(picture,st+vec2(px.x,0.),0.).rgb,w=textureLod(picture,st-vec2(px.x,0.),0.).rgb;
   if(sharpness>0.){
     // Sharpen brightness only, by less where the edge is already strong.
     float l=dot(c,Y),a=dot(n,Y),b=dot(s,Y),d=dot(e,Y),f=dot(w,Y);
     float lo=min(l,min(min(a,b),min(d,f))),hi=max(l,max(max(a,b),max(d,f)));
     float k=sqrt(clamp(min(lo,2.*max(l,.02)-hi+max(l,.02))/max(.0005,hi),0.,1.))*sharpness;
     float t=(l*(1.+4.*k)-k*(a+b+d+f));
     c*=clamp(t/max(.0005,l),.6,1.6);
   }
   if(glowing>0.)c=mix(c,textureLod(glow,st,0.).rgb,glowing);
   if(raw>.5){o=vec4(pow(clamp(c,0.,1.),vec3(1./2.2)),1.);return;}
   float level=exp2(clamp((exposure.x-textureLod(held,vec2(.5),0.).r)*.42,-1.05,.85))*exposure.y;
   vec2 q=(st-.5)*vec2(1.,.82);
   c*=mix(exp2(exposure.x*0.)*exposure.y,level,grading)*(1.-.62*dot(q,q));
   c=film(c);
   // Contrast and colour on the film side of the curve.
   float l=dot(c,Y);
   vec3 cool=vec3(.985,1.,1.02),warm=vec3(1.018,1.002,.978);
   c*=mix(cool,warm,smoothstep(.1,.8,l));
   c=pow(max(c,vec3(0.)),vec3(1.16+.05*weather.x));
   l=dot(c,Y);
   c=l+(1.2-.1*weather.x-.06*weather.z)*(c-l);
   c=unfilm(c);
   c+=(speck(st*811.+fract(seconds)*7.)-.5)*(.012*(1.-.6*clamp(l,0.,1.)));
   c+=(speck(gl_FragCoord.xy+fract(seconds*.37)*91.)-.5)/255.;
   o=vec4(clamp(c,0.,1.),1.);
 }`
export function filmPrint(renderer){
 const flat={minFilter:T.NearestFilter,magFilter:T.NearestFilter}
 const held=[sheetTarget({...flat,type:T.FloatType}),sheetTarget({...flat,type:T.FloatType})]
 const u={small:{value:null},held:{value:null},speed:{value:1},picture:{value:null},glow:{value:null},grading:{value:1},sharpness:{value:.2},
   seconds:{value:0},glowing:{value:0},raw:{value:0},exposure:{value:new T.Vector2(-2.2,1.6)},weather:hazeUniforms.hazeWeather}
 const read=pass('exposure',meter,u),material=pass('film print',print,u)
 let index=0,last=0
 return {uniforms:u,draw(picture,glow,small,options,target=null){
   const now=performance.now()*.001,dt=now-last
   last=now
   u.small.value=small;u.held.value=held[index].texture
   u.speed.value=options.cut||dt>1.5||options.still?1:1-Math.exp(-dt*2.2)
   index=1-index
   paint(renderer,read,held[index])
   u.held.value=held[index].texture
   u.picture.value=picture;u.glow.value=glow
   u.grading.value=options.grade;u.sharpness.value=options.sharp;u.glowing.value=options.glow;u.seconds.value=now%64;u.raw.value=options.raw?1:0
   paint(renderer,material,target)
 }}
}
