uniform highp sampler2D visibleDepth;
  uniform vec2 lens;
  varying vec3 ray,flame,power;
  varying float reach,core;
  void main(){
    vec3 dir=normalize(ray);
    float along=dot(flame,dir),off=max(0.,dot(flame,flame)-along*along),share=1.-off/(reach*reach);
    if(share<=0.)discard;
    float z=lens.x*lens.y/mix(lens.y,lens.x,texelFetch(visibleDepth,ivec2(gl_FragCoord.xy),0).r);
    float wall=z/max(.02,-dir.z),h=sqrt(off+core*core);
    float angle=atan((wall-along)/h)+atan(along/h);
    gl_FragColor=vec4(power*(angle/h*share*share),0.);
  }
