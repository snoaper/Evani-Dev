in vec2 st;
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
 }
