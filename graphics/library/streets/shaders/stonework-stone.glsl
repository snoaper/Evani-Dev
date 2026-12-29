// q: metres on the face. shelter: 0 open to the rain, 1 under a ledge.
  // age: how long since the last cleaning. px: metres under one pixel.
  void weatherStone(inout vec3 albedo,inout vec2 slope,inout float rough,vec2 q,float seed,float age,float shelter,float px){
    vec2 o=vec2(seed*.3731,seed*.1173);
    vec4 cloud=texture2D(stoneField,q*.137+o),grain=texture2D(stoneField,q*.71-o.yx);
    float run=texture2D(stoneField,vec2(q.x*.79+o.y,q.y*.043+o.x)).b-.5;
    float close=1.-smoothstep(.005,.028,px);
    albedo*=1.+.26*(cloud.b-.5)+.22*(grain.b-.5)-.34*close*clamp((.54-grain.a)*2.4,0.,1.);
    // Iron in the stone rusts to ochre where water moves through it.
    albedo*=mix(vec3(1.),vec3(1.07,.965,.80),smoothstep(.5,.85,cloud.b+.4*run)*.6);
    // Soot stays wherever rain cannot reach. Running water takes it off in
    // tongues, and leaves the edges of each tongue darker.
    float soot=smoothstep(.36,.94,shelter*(.70+.7*cloud.b)+age*.40+run*(.75+.5*shelter)+(grain.b-.5)*.34-.06);
    albedo=mix(albedo,vec3(.070,.064,.056)+albedo*.17,soot*(.34+.52*age));
    albedo*=1.+.13*(1.-shelter)*smoothstep(.1,.34,-run)*(1.-soot);
    slope+=(grain.rg-.502)*(.62*close+.1)+(cloud.rg-.502)*.16;
    if(close>.01)slope+=(texture2D(stoneGrit,q*.93+o).rg*2.-1.)*.34*close;
    rough=clamp(.87+.09*(grain.b-.5)-.04*soot,.5,.98);
    float damp=parisWet*clamp(.42+.7*run+.3*(cloud.b-.5)-.35*shelter,0.,1.);
    albedo*=1.-.30*damp;rough-=.24*damp;
  }
