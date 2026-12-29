in vec2 st;
 uniform vec4 lens;
 uniform vec2 clipZ;
 uniform highp sampler2D sceneDepth;
 float viewZ(float d){return clipZ.x*clipZ.y/mix(clipZ.y,clipZ.x,d);}
 vec3 eyePoint(vec2 uv,float z){return vec3((2.*uv-1.+lens.zw)*lens.xy,-1.)*z;}
 vec3 unfold(vec2 e){
   vec3 n=vec3(e,1.-abs(e.x)-abs(e.y));
   float t=max(-n.z,0.);
   n.xy-=vec2(n.x>=0.?t:-t,n.y>=0.?t:-t);
   return normalize(n);
 }
 float glint(vec2 cell,float turn){return fract(52.9829189*fract(dot(cell,vec2(.06711056,.00583715)))+turn);}
