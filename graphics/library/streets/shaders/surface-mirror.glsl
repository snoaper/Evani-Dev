#include <lights_fragment_end>
  float sheen=max(pool,.5*soak*(asphalt+.6*paved)*(1.-.6*stain));
  if(wetParis>.5&&sheen>.02&&viewDist<196.){
    vec4 mirrorPoint=mirrorMatrix*vec4(world.x,0.,world.y,1.);
    vec2 st=mirrorPoint.xy/max(.01,mirrorPoint.w);
    vec2 margin=min(st,1.-st);
    float valid=smoothstep(.0,.05,min(margin.x,margin.y))*(1.-smoothstep(120.,190.,viewDist));
    vec2 bend=(mat3(viewMatrix)*vec3(tilt.x,0.,tilt.y)).xy*vec2(.16,.24);
    vec3 seen=min(textureLod(mirrorMap,clamp(st+bend,vec2(.002),vec2(.998)),mix(3.6,.35,pool)).rgb,vec3(6.));
    float facing=clamp(dot(normal,geometryViewDir),0.,1.);
    float fresnel=.02+.98*pow(1.-facing,5.);
    vec3 wetLight=seen*fresnel*mix(.5,1.,pool);
    reflectedLight.indirectSpecular=mix(reflectedLight.indirectSpecular,wetLight,valid*mix(.75*sheen,1.,pool));
    float kept=1.-fresnel*pool;
    reflectedLight.directDiffuse*=kept;reflectedLight.indirectDiffuse*=kept;
  }
