#include <normal_fragment_maps>
  vec2 tilt=micro*(1.-.97*pool);
  if(pool>.02){
    vec2 breeze=(TURF_READ(world*.9+vec2(.031,-.047)*seasonTime).ba-.502)*.05;
    vec3 rings=vec3(0.);
    float patter=rainFall*(1.-smoothstep(.006,.03,span));
    if(patter>.02)rings=dropRing(world*2.1,seasonTime*1.13)+dropRing(mat2(.8,-.6,.6,.8)*world*3.1+.75,seasonTime*1.41)*.8
      +dropRing(mat2(.28,-.96,.96,.28)*world*4.3+2.1,seasonTime*1.7)*.6;
    tilt+=(breeze+rings.xy*patter*.26)*pool;
  }
  normal=normalize(mat3(viewMatrix)*vec3(tilt.x,1.,tilt.y));
