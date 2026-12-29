 varying vec2 v;varying vec4 p;
 float hash(vec2 q){
   vec3 a=fract(vec3(q.xyx)*vec3(.1231,.1177,.0993));
   a+=dot(a,a.yzx+31.7);
   return fract((a.x+a.y)*a.z);
 }
 float noise(vec2 q){
   vec2 i=floor(q),f=fract(q);f=f*f*(3.-2.*f);
   return mix(mix(hash(i),hash(i+vec2(1.,0.)),f.x),mix(hash(i+vec2(0.,1.)),hash(i+1.),f.x),f.y);
 }
 void main(){
   vec2 uv=2.*v-1.;
   #ifdef JET
    float x=v.x-.13;
    float n=noise(vec2(32.*x-p.z,uv.y*5.));
    float y=abs(uv.y+.23*x*(n-.5));
    float extent=1.-smoothstep(.26,.86,x);
    float width=.11+.62*max(0.,x);
    float core=exp(-y*y*4./(width*width))*(1.12-.72*x+.24*sin(x*54.-p.z*.17));
    float plume=exp(-y*y*1.6/(width*width+.027))*(.55+.67*n);
    float glow=exp(-28.*x*x-5.8*y*y);
    vec3 flame=mix(vec3(.065,.55,2.1),vec3(2.,.32,.052),p.x);
    vec3 light=flame*(glow*.52+plume)+vec3(2.31,2.45,2.8)*core*extent;
    gl_FragColor=vec4(light,extent*p.y*smoothstep(-.13,-.008,x)*(1.-smoothstep(.67,1.,y)));
   #elif defined(PARTICLE)
    float n=noise(uv*3.1+p.z)*.62+noise(uv*7.8+p.z)*.38;
    float r=dot(uv,uv);
    float body=1.-smoothstep(.02,.91,r+.41*(n-.5));
    vec3 tint=mix(vec3(.58,.55,.49),vec3(.235,.146,.071),p.x);
    if(p.w>.5){
     body=1.-smoothstep(.55,.71,r+.38*(n-.5));
     tint=mix(vec3(.072,.037,.014),vec3(.124,.139,.043),step(.72,p.z));
    }
    gl_FragColor=vec4(tint*(.61+.69*n),body*p.y);
   #else
    float n=noise(vec2(v.x*12.,v.y*9.)+p.z);
    float y=abs(uv.y+(n-.5)*.24);
    float edge=1.-smoothstep(.39,.91,y+.23*n);
    float cuts=abs(fract(uv.y*2.7+.23*n)-.5);
    float bright=(1.-smoothstep(.052,.15,cuts))*step(.4,n);
    float opacity=mix(.41+.41*bright,.84,p.x);
    vec3 tint=mix(vec3(.044,.045,.04)+vec3(.59)*bright,vec3(.103,.061,.024)*(.5+n),p.x);
    gl_FragColor=vec4(tint,opacity*p.y*edge);
   #endif
   #include <tonemapping_fragment>
   #include <colorspace_fragment>
 }
