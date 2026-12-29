import * as T from 'three'
import {pass,paint,sheetTarget,eyeSpace,readLens} from './screen.js'

// Temporal antialiasing. The camera shifts by a fraction of a pixel each
// frame and this pass gathers those samples over time. Vehicles carry their
// own motion, so the player's tank stays sharp while the street streams by.
export const movers={list:[],count:0}
const LIMIT=8
/** Follow a moving object. Its half size and centre are in its own space.
 * @param {T.Object3D} object @param {T.Vector3} centre @param {T.Vector3} half */
export function follow(object,centre,half){
 if(movers.count>=LIMIT)return
 const m=movers.list[movers.count++]??=(movers.list[movers.count-1]={})
 m.object=object;m.centre=centre;m.half=half
}
const blend=`${eyeSpace}
 uniform sampler2D now,past;
 uniform mat4 toNow,toPast,moverIn[${LIMIT}],moverPast[${LIMIT}];
 uniform vec3 moverCentre[${LIMIT}],moverHalf[${LIMIT}];
 uniform int moverCount;
 uniform vec2 shift;
 uniform float keep;
 out vec4 o;
 vec3 press(vec3 c){return c/(1.+max(c.r,max(c.g,c.b)));}
 vec3 lift(vec3 c){return c/max(.0002,1.-max(c.r,max(c.g,c.b)));}
 vec3 split(vec3 c){return vec3(dot(c,vec3(.25,.5,.25)),c.r*.5-c.b*.5,-c.r*.25+c.g*.5-c.b*.25);}
 vec3 merge(vec3 y){float t=y.x-y.z;return vec3(t+y.y,y.x+y.z,t-y.y);}
 // Five bilinear reads give a sharp bicubic history.
 vec3 recall(vec2 uv,vec2 size){
   vec2 p=uv*size,c=floor(p-.5)+.5,f=p-c;
   vec2 w0=f*(-.5+f*(1.-.5*f)),w1=1.+f*f*(-2.5+1.5*f),w2=f*(.5+f*(2.-1.5*f)),w3=f*f*(-.5+.5*f);
   vec2 w12=w1+w2,t0=(c-1.)/size,t3=(c+2.)/size,t12=(c+w2/w12)/size;
   vec4 s=vec4(textureLod(past,vec2(t12.x,t0.y),0.).rgb,1.)*w12.x*w0.y
     +vec4(textureLod(past,vec2(t0.x,t12.y),0.).rgb,1.)*w0.x*w12.y
     +vec4(textureLod(past,t12,0.).rgb,1.)*w12.x*w12.y
     +vec4(textureLod(past,vec2(t3.x,t12.y),0.).rgb,1.)*w3.x*w12.y
     +vec4(textureLod(past,vec2(t12.x,t3.y),0.).rgb,1.)*w12.x*w3.y;
   return max(vec3(0.),s.rgb/s.a);
 }
 void main(){
   ivec2 cell=ivec2(gl_FragCoord.xy),edge=textureSize(now,0)-1;
   vec2 size=vec2(edge+1);
   // Move with the nearest surface around the pixel, so outlines travel
   // with the object in front.
   float near=1.;ivec2 lead=cell;
   vec3 sum=vec3(0.),mean=vec3(0.),square=vec3(0.),low=vec3(9.),high=vec3(-9.);
   float total=0.,centreZ=texelFetch(sceneDepth,cell,0).r;
   vec4 middle=vec4(0.);
   for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){
     ivec2 at=clamp(cell+ivec2(x,y),ivec2(0),edge);
     float d=texelFetch(sceneDepth,at,0).r;
     if(d<near){near=d;lead=at;}
     vec4 c=texelFetch(now,at,0);
     if(x==0&&y==0)middle=c;
     vec3 v=split(press(max(c.rgb,vec3(0.))));
     vec2 off=vec2(float(x),float(y))+shift;
     float w=exp(-2.1*dot(off,off));
     sum+=v*w;total+=w;mean+=v;square+=v*v;low=min(low,v);high=max(high,v);
   }
   vec3 fresh=sum/total;
   o=vec4(lift(merge(fresh)),middle.a);
   if(keep<=0.)return;
   vec3 P=eyePoint((vec2(lead)+.5)/size,viewZ(near));
   vec4 a=toNow*vec4(P,1.),b=toPast*vec4(P,1.);
   for(int i=0;i<${LIMIT};i++){
     if(i>=moverCount)break;
     vec3 q=(moverIn[i]*vec4(P,1.)).xyz;
     if(all(lessThan(abs(q-moverCentre[i]),moverHalf[i]))){b=moverPast[i]*vec4(q,1.);break;}
   }
   vec2 motion=(a.xy/a.w-b.xy/max(.0001,b.w))*.5,uv=st-motion;
   if(b.w<=0.||any(lessThan(uv,vec2(0.)))||any(greaterThan(uv,vec2(1.))))return;
   float travel=length(motion*size);
   mean/=9.;
   vec3 spread=sqrt(max(vec3(0.),square/9.-mean*mean));
   float room=mix(1.35,.95,smoothstep(.4,6.,travel));
   vec3 lo=max(low,mean-spread*room),hi=min(high,mean+spread*room);
   vec3 old=split(press(recall(uv,size)));
   vec3 middleBox=(lo+hi)*.5,half_=(hi-lo)*.5+.0005,away=(old-middleBox)/half_;
   float far=max(abs(away.x),max(abs(away.y),abs(away.z)));
   vec3 kept=far>1.?middleBox+(old-middleBox)/far:old;
   // Hold still pictures longest. Let a newly uncovered patch refresh fast.
   float seen=textureLod(past,uv,0.).a,want=b.w;
   float fresh0=near<1.&&seen<clipZ.y*.9?smoothstep(.06,.2,abs(seen-want)/max(1.,want)):0.;
   float rate=mix(.065,.14,smoothstep(.3,9.,travel));
   rate=max(rate,fresh0*.45);
   rate=max(rate,.03+.16*smoothstep(1.,4.,far)*smoothstep(.2,2.,travel));
   vec3 c=mix(kept,fresh,mix(1.,rate,keep));
   vec3 done=lift(merge(c));
   o=vec4(any(isnan(done))?middle.rgb:max(done,vec3(0.)),middle.a);
 }`
export function steadyView(renderer){
 const kept=[sheetTarget(),sheetTarget()]
 const array=make=>Array.from({length:LIMIT},make)
 const u=Object.fromEntries(Object.entries({
   lens:new T.Vector4(),clipZ:new T.Vector2(),sceneDepth:null,now:null,past:null,toNow:new T.Matrix4(),toPast:new T.Matrix4(),
   moverIn:array(()=>new T.Matrix4()),moverPast:array(()=>new T.Matrix4()),moverCentre:array(()=>new T.Vector3()),moverHalf:array(()=>new T.Vector3()),
   moverCount:0,shift:new T.Vector2(),keep:0
 }).map(([k,value])=>[k,{value}]))
 const material=pass('steady picture',blend,u)
 const seen=new WeakMap(),inverse=new T.Matrix4()
 let index=0,serial=0
 return {
   get picture(){return kept[index]},
   /** Hand the current picture over, for a cut that fades. */
   swap(target){const old=kept[index];kept[index]=target;return old},
   draw(picture,depth,camera,view,hold){
     const {width,height}=picture,next=1-index
     if(kept[0].width!==width||kept[0].height!==height){for(const t of kept)t.setSize(width,height);hold=false}
     readLens(u,camera)
     u.now.value=picture.texture;u.past.value=kept[index].texture;u.sceneDepth.value=depth
     u.toNow.value.multiplyMatrices(view.now,camera.matrixWorld)
     u.toPast.value.multiplyMatrices(view.past,camera.matrixWorld)
     u.shift.value.set(view.shift.x*width*.5,view.shift.y*height*.5)
     u.keep.value=hold?1:0
     serial++
     let n=0
     for(let i=0;i<movers.count;i++){
       const m=movers.list[i],o=m.object
       let last=seen.get(o)
       if(!last)seen.set(o,last={matrix:new T.Matrix4(),serial:-9})
       if(last.serial===serial-1){
         inverse.copy(o.matrixWorld).invert()
         u.moverIn.value[n].multiplyMatrices(inverse,camera.matrixWorld)
         u.moverPast.value[n].multiplyMatrices(view.past,last.matrix)
         u.moverCentre.value[n].copy(m.centre);u.moverHalf.value[n].copy(m.half);n++
       }
       last.matrix.copy(o.matrixWorld);last.serial=serial
     }
     u.moverCount.value=n;movers.count=0
     paint(renderer,material,kept[next])
     index=next
     return kept[index]
   }}
}
