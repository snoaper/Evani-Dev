uniform sampler2D imprintMap,streetMap;
  uniform vec4 groundFrame;
  vec4 imprintAt(vec2 p){
    vec2 q=(p-groundFrame.xy)*groundFrame.z,e=min(q,1.-q);
    return groundFrame.w<.5||min(e.x,e.y)<=.002?vec4(0.):textureLod(imprintMap,q,0.);
  }
  vec4 streetAt(vec2 p){
    vec2 q=(p-groundFrame.xy)*groundFrame.z,e=min(q,1.-q);
    vec4 s=groundFrame.w<.5||min(e.x,e.y)<=.002?vec4(0.):textureLod(streetMap,q,0.);
    s.r-=9.;
    return s;
  }
  float windowFade(vec2 p){
    vec2 q=(p-groundFrame.xy)*groundFrame.z,e=min(q,1.-q);
    return groundFrame.w<.5?0.:smoothstep(.004,.07,min(e.x,e.y));
  }
