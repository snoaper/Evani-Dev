#include <shadowmap_pars_fragment>
  #if defined(USE_SHADOWMAP)&&NUM_SUN_LIGHT_SHADOWS>0&&defined(SHADOWMAP_TYPE_PCF)
    float leafShade(sampler2DShadow shadowMap,SunLightShadow light,int index){
      float away=vSunShadowWorldPosition.w,turn=interleavedGradientNoise(gl_FragCoord.xy);
      int k=index*SUN_LIGHT_CASCADES;
      vec4 reach=sunShadowCascade[k];
      bool last=away>=mix(reach.z,reach.y,turn);
      if(last)reach=sunShadowCascade[++k];
      if(away>=reach.y)return 1.;
      vec3 at=(sunShadowMatrix[k]*vec4(vSunShadowWorldPosition.xyz+vSunShadowWorldNormal*light.shadowNormalBias,1.)).xyz;
      #ifdef USE_REVERSED_DEPTH_BUFFER
        at.z-=light.shadowBias;
      #else
        at.z+=light.shadowBias;
      #endif
      if(any(lessThan(at.xy,vec2(0.)))||any(greaterThan(at,vec3(1.))))return 1.;
      vec2 arm=vec2(cos(turn*PI2),sin(turn*PI2))*.7*light.shadowRadius/light.shadowMapSize;
      float lit=.5*(texture(shadowMap,vec3(at.xy+arm,at.z))+texture(shadowMap,vec3(at.xy-arm,at.z)));
      if(last)lit=mix(lit,1.,smoothstep(reach.z,reach.y,away));
      return mix(1.,lit,light.shadowIntensity);
    }
    #define getSunShadow leafShade
  #endif
