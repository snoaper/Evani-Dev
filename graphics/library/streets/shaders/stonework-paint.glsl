void paintwork(inout vec3 paint,inout vec2 slope,inout float rough,vec2 q,float a,float y,float up,float close){
    vec4 cloud=texture2D(stoneField,q*.55+.2);
    float wipe=texture2D(stoneField,vec2(a*1.1,y*.09)).b;
    paint*=.84+.24*cloud.b+.14*(wipe-.5);
    float foot=1.-smoothstep(.02,.62,y+.24*cloud.b);
    paint=mix(paint,vec3(.13,.115,.092),foot*.46+.18*up*step(.02,y));
    float chip=smoothstep(.30,.16,texture2D(stoneField,q*1.9).a)*close;
    paint=mix(paint,paint*.45+vec3(.10,.09,.072),chip*.7);
    rough=clamp(.36+.30*(cloud.b-.3)+.24*foot+.24*chip-.14*parisWet,.16,.9);
    slope+=(cloud.rg-.502)*.10*close;
  }
