#include <roughnessmap_fragment>
  // A city's own paving may keep itself drier than the survey would.
  {
    float held=film0>.001?clamp(film/film0,0.,1.):1.;
    pool*=held;damp*=held;
  }
  float soak=clamp(.62*overcast*overcast+damp*.8,0.,1.)*(1.-.85*snow);
  diffuseColor.rgb*=mix(1.,asphalt*.55+paved*.6+gravel*.55+green*.78,soak);
  rough=mix(rough,rough*(asphalt*.47+paved*.52+gravel*.72+green*.88),soak);
  // Clear water over a bed that is darker for being wet.
  diffuseColor.rgb=mix(diffuseColor.rgb,diffuseColor.rgb*.58+vec3(.017,.014,.009)*soft,pool);
  roughnessFactor=mix(rough,.055,pool);
