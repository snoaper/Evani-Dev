uniform float slice;
 uniform float size;
 uvec3 mixer(uvec3 v){
   v=v*1664525u+1013904223u;
   v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;
   v^=v>>16u;
   v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;
   return v;
 }
 vec3 hash(vec3 p,float seed){return vec3(mixer(uvec3(ivec3(p)+ivec3(int(seed)))))/4294967295.;}
 float cells(vec3 p,float n,float seed){
   p*=n;
   vec3 id=floor(p),f=p-id;
   float d=1.;
   for(int z=-1;z<=1;z++)for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){
     vec3 o=vec3(float(x),float(y),float(z));
     vec3 r=o+hash(mod(id+o,n),seed)-f;
     d=min(d,dot(r,r));
   }
   return 1.-sqrt(d);
 }
 float swell(vec3 p,float n,float seed){
   p*=n;
   vec3 id=floor(p),f=p-id,u=f*f*f*(f*(f*6.-15.)+10.);
   float v[8];
   for(int i=0;i<8;i++){
     vec3 o=vec3(float(i&1),float((i>>1)&1),float(i>>2));
     v[i]=dot(normalize(hash(mod(id+o,n),seed)*2.-1.),f-o);
   }
   return mix(mix(mix(v[0],v[1],u.x),mix(v[2],v[3],u.x),u.y),mix(mix(v[4],v[5],u.x),mix(v[6],v[7],u.x),u.y),u.z);
 }
 float swells(vec3 p,float n,float seed){
   float s=0.,a=1.,w=0.;
   for(int i=0;i<4;i++){s+=a*swell(p,n,seed+float(i)*7.);w+=a;a*=.55;n*=2.;}
   return s/w;
 }
 float foam(vec3 p,float n,float seed){return cells(p,n,seed)*.625+cells(p,n*2.,seed+3.)*.25+cells(p,n*4.,seed+5.)*.125;}
 float body(vec3 p,float n,float seed){
   float wide=.5+.5*clamp(swells(p,n,seed)*2.6,-1.,1.);
   float round=foam(p,n,seed+11.);
   return clamp((wide-(round*-.62+.36))/(1.-(round*-.62+.36)),0.,1.)*.45+.55*clamp(round*1.25-.18+.42*(wide-.5),0.,1.);
 }
 void main(){
   vec3 p=vec3(gl_FragCoord.xy/size,(slice+.5)/size);
   gl_FragColor=vec4(body(p,4.,1.),foam(p,7.,29.),body(p,3.,57.),.5+.5*clamp(swells(p,5.,83.)*2.4,-1.,1.));
 }
