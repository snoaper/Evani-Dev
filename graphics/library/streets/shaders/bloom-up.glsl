in vec2 st;
 uniform sampler2D source,wide;
 uniform float mixing;
 out vec4 o;
 void main(){
   vec2 p=1./vec2(textureSize(wide,0));
   vec3 s=textureLod(wide,st,0.).rgb*4.;
   s+=(textureLod(wide,st+p*vec2(-1.,0.),0.).rgb+textureLod(wide,st+p*vec2(1.,0.),0.).rgb+textureLod(wide,st+p*vec2(0.,1.),0.).rgb+textureLod(wide,st+p*vec2(0.,-1.),0.).rgb)*2.;
   s+=textureLod(wide,st+p,0.).rgb+textureLod(wide,st-p,0.).rgb+textureLod(wide,st+p*vec2(-1.,1.),0.).rgb+textureLod(wide,st+p*vec2(1.,-1.),0.).rgb;
   o=vec4(mix(textureLod(source,st,0.).rgb,s/16.,mixing),1.);
 }
