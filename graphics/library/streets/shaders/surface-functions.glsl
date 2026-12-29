uniform sampler2D holes,rippleNormal,mirrorMap;
  uniform float seasonTime,wetParis,boreCut,rainFall,bladed,fineness;
  uniform mat4 mirrorMatrix;
  uniform vec4 surveyBounds;uniform vec3 mothership;uniform float front,rain,snow;
  vec2 planUV(vec2 p){
    vec2 q=(p-surveyBounds.xy)/surveyBounds.zw;
    return vec2(q.x,1.-q.y);
  }
  // March the eye ray down through the scanned height until it meets a stone.
  // The flat sheet is the top of the relief, so tall kerbs still sit on it.
  vec2 groundRelief(vec2 uv,vec2 dx,vec2 dy,float layer,vec2 slide){
    float n=fineness>1.5?15.:7.,h=1.,before=0.;
    vec2 d=slide/n;
    float s=surfaceLayer(uv,layer,dx,dy).a;
    for(int i=0;i<15;i++){
      if(s>=h||float(i)>=n)break;
      before=h-s;h-=1./n;uv-=d;
      s=surfaceLayer(uv,layer,dx,dy).a;
    }
    float g=max(0.,s-h);
    return uv+d*clamp(g/max(.0001,g+before),0.,1.);
  }
  // One shoe print per cell, either foot, roughly along the path.
  vec3 shoePrint(vec2 p,float chance){
    vec2 size=vec2(.47,.61),g=p/size,id=floor(g);
    float k=roadSeed(id+vec2(9.1,2.3));
    if(roadSeed(id+3.7)>chance)return vec3(0.);
    float a=(fract(k*13.)-.5)*.9+(fract(k*31.)>.5?3.14159:0.),c=cos(a),s=sin(a);
    vec2 q=mat2(c,s,-s,c)*((fract(g)-.5)*size+vec2(k-.5,fract(k*7.)-.5)*vec2(.14,.2));
    vec2 sole=(q-vec2(0.,.054))/vec2(.047,.087),heel=(q+vec2(0.,.092))/vec2(.036,.043);
    float u=length(sole),v=length(heel),e=min(u,v);
    vec2 wall=(u<v?sole/max(u,.01):heel/max(v,.01))*smoothstep(.62,.96,e)*(1.-smoothstep(.98,1.34,e));
    return vec3(-(wall*mat2(c,s,-s,c))*.55,1.-smoothstep(.8,1.12,e));
  }
  // A dry plane leaf per cell: five soft lobes and a midrib.
  vec4 leafLitter(vec2 p,float chance,float soften,out vec2 curl){
    vec2 id=floor(p),q=fract(p)-.5;
    float k=roadSeed(id+vec2(5.3,1.9));
    curl=vec2(0.);
    if(roadSeed(id+.7)>chance)return vec4(0.);
    float a=k*6.28319,c=cos(a),s=sin(a);
    q=mat2(c,s,-s,c)*(q+vec2(k-.5,fract(k*17.)-.5)*.34);
    float r=length(q),edge=(.13+.09*fract(k*5.))*(.6+.4*abs(cos(atan(q.y,q.x)*2.5)));
    vec3 tone=mix(vec3(.18,.088,.028),vec3(.33,.215,.065),fract(k*29.));
    tone*=.76+.4*smoothstep(.003,.018,abs(q.y));
    curl=(q*mat2(c,s,-s,c))*(3.4*fract(k*11.)-1.2);
    return vec4(tone,1.-smoothstep(edge-soften,edge+soften,r));
  }
  vec3 dropRing(vec2 p,float clock){
    vec2 h=fract(floor(p)*vec2(.1031,.11369));
    h+=dot(h,h.yx+19.19);
    vec2 seed=fract(vec2(h.x*h.y,(h.x+h.y)*h.x));
    float age=fract(clock+seed.x*17.53);
    vec2 q=fract(p)-.5+(seed-.5)*.3;
    float r=length(q),w=r-.34*age;
    return vec3(q/max(r,.03)*sin(w*76.)*exp(-abs(w)*24.)*(1.-age)*(1.-age),1.);
  }
