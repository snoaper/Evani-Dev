import * as T from 'three'
import {pass,paint,sheetTarget} from './screen.js'

// Light spreading inside the lens. The picture is halved six times with a
// wide filter and added back from the smallest up, so a lamp gets a tight
// core and a faint wide veil, and nothing flickers as it moves.
const down=`in vec2 st;
 uniform sampler2D source;
 out vec4 o;
 vec3 tap(vec2 p){return min(textureLod(source,p,0.).rgb,vec3(400.));}
 #ifdef FIRST
   // Weigh each block by its own brightness. One hot pixel cannot sparkle.
   vec4 block(vec3 a,vec3 b,vec3 c,vec3 d){
     vec3 m=(a+b+c+d)*.25;
     return vec4(m,1.)/(1.+max(m.r,max(m.g,m.b))*.35);
   }
 #else
   vec4 block(vec3 a,vec3 b,vec3 c,vec3 d){return vec4((a+b+c+d)*.25,1.);}
 #endif
 void main(){
   vec2 p=1./vec2(textureSize(source,0));
   vec3 a=tap(st+p*vec2(-2.,2.)),b=tap(st+p*vec2(0.,2.)),c=tap(st+p*vec2(2.,2.));
   vec3 d=tap(st+p*vec2(-2.,0.)),e=tap(st),f=tap(st+p*vec2(2.,0.));
   vec3 g=tap(st+p*vec2(-2.,-2.)),h=tap(st+p*vec2(0.,-2.)),i=tap(st+p*vec2(2.,-2.));
   vec3 j=tap(st+p*vec2(-1.,1.)),k=tap(st+p*vec2(1.,1.)),l=tap(st+p*vec2(-1.,-1.)),m=tap(st+p*vec2(1.,-1.));
   vec4 s=block(j,k,l,m)*.5+(block(a,b,d,e)+block(b,c,e,f)+block(d,e,g,h)+block(e,f,h,i))*.125;
   s.rgb/=s.a;
   o=vec4(any(isnan(s.rgb))||any(isinf(s.rgb))?vec3(0.):s.rgb,1.);
 }`
const up=`in vec2 st;
 uniform sampler2D source,wide;
 uniform float mixing;
 out vec4 o;
 void main(){
   vec2 p=1./vec2(textureSize(wide,0));
   vec3 s=textureLod(wide,st,0.).rgb*4.;
   s+=(textureLod(wide,st+p*vec2(-1.,0.),0.).rgb+textureLod(wide,st+p*vec2(1.,0.),0.).rgb+textureLod(wide,st+p*vec2(0.,1.),0.).rgb+textureLod(wide,st+p*vec2(0.,-1.),0.).rgb)*2.;
   s+=textureLod(wide,st+p,0.).rgb+textureLod(wide,st-p,0.).rgb+textureLod(wide,st+p*vec2(-1.,1.),0.).rgb+textureLod(wide,st+p*vec2(1.,-1.),0.).rgb;
   o=vec4(mix(textureLod(source,st,0.).rgb,s/16.,mixing),1.);
 }`
export function lensGlow(renderer){
 const levels=6,small=Array.from({length:levels},()=>sheetTarget()),large=Array.from({length:levels-1},()=>sheetTarget())
 const u={source:{value:null},wide:{value:null},mixing:{value:.6}}
 const first=pass('glow first',down,u,{FIRST:1}),halve=pass('glow down',down,u),raise=pass('glow up',up,u)
 return {small,draw(texture,width,height){
   let w=width,h=height,source=texture
   for(let i=0;i<levels;i++){
     w=Math.max(1,w>>1);h=Math.max(1,h>>1)
     small[i].setSize(w,h)
     if(i<levels-1)large[i].setSize(w,h)
     u.source.value=source
     paint(renderer,i?halve:first,small[i]);source=small[i].texture
   }
   let wide=small[levels-1].texture
   for(let i=levels-2;i>=0;i--){
     u.source.value=small[i].texture;u.wide.value=wide
     u.mixing.value=.62
     paint(renderer,raise,large[i]);wide=large[i].texture
   }
   return wide
 }}
}
