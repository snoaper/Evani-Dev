in vec2 st;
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
 }
