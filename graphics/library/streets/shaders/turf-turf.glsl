uniform sampler2D turfField;
  #ifndef TURF_READ
    #define TURF_READ(q) texture2D(turfField,q)
  #endif
  // x dryness, y vigour, z worn bare, w broad tone.
  vec4 turfState(vec2 p){
    float broad=TURF_READ(p*.0061+vec2(.13,.57)).r;
    float mid=TURF_READ(p*.0243+vec2(.71,.19)).g;
    float fine=TURF_READ(p*.104+vec2(.37,.83)).r;
    float dry=smoothstep(.43,.71,broad*.4+mid*.36+fine*.24);
    float vigour=smoothstep(.34,.64,(1.-broad)*.22+mid*.38+fine*.4);
    float worn=smoothstep(.585,.68,(1.-mid)*.56+(1.-fine)*.44);
    return vec4(dry,vigour,worn,broad);
  }
  // Leaf reflectance, linear. Age turns one blade to straw.
  vec3 turfTint(float seed,float age){
    vec3 fresh=mix(vec3(.040,.076,.014),vec3(.082,.121,.026),seed);
    vec3 straw=mix(vec3(.158,.129,.056),vec3(.262,.214,.104),seed);
    return mix(fresh,straw,age);
  }
  // The painted survey keeps its hue ratios under tree shade and block
  // outlines, where absolute levels do not. Water is greener than it is red
  // too, but it is also blue.
  float lawnInk(vec3 ink){
    return smoothstep(1.03,1.2,ink.g/max(ink.r,.002))*(1.-smoothstep(.62,.8,ink.b/max(ink.g,.002)));
  }
