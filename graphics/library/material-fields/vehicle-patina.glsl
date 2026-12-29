uniform sampler2D fleetRelief;
uniform float reliefScale;

vec3 fleetBump(vec3 N,vec3 P,vec2 uv,vec2 slope){
  vec3 dx=dFdx(P),dy=dFdy(P);
  vec3 u=cross(dy,N),v=cross(N,dx);
  float det=dot(dx,u);
  vec3 g=dot(slope,dFdx(uv))*u+dot(slope,dFdy(uv))*v;
  return normalize(max(1.e-10,abs(det))*N-sign(det)*g);
}

// Class numbers follow SURFACE. The carrier also separates the roof
// sight, raised tyre lugs and painted rescue cross from the glass lenses.
void serviceFinish(inout vec3 paint,inout float gloss,inout float metal,inout vec3 N,
    vec3 smoothN,vec3 P,vec3 p,vec2 uv,float edgeDistance,float kind,float height,
    float contact,float wet,float wear,float identity){
  bool rubber=kind==3.||kind==14.;
  bool steel=kind==2.||kind==12.;
  bool cloth=kind==4.||kind==10.;
  bool leather=kind==5.;
  bool optics=kind==6.||kind==13.;
  bool lens=optics||kind==7.||kind==8.||kind==11.;
  float facing=clamp(dot(normalize(-P),smoothN),0.,1.);
  vec3 worldN=smoothN*mat3(viewMatrix);
  float roof=max(worldN.y,0.);
  float wall=1.-abs(worldN.y);
  vec2 chart=uv*reliefScale+vec2(.17,.61);
  vec4 scores=texture2D(fleetRelief,chart);
  vec4 fine=texture2D(fleetRelief,chart*3.13+vec2(.51,.21));
  float width=max(length(dFdx(chart)),length(dFdy(chart)));
  float close=1.-smoothstep(.007,.045,width);
  float grit=clamp(scores.a+.43*(fine.a-.5),0.,1.);
  float scar=max(scores.b,fine.b*.57);
  float cavity=clamp(1.-contact,0.,1.);
  // Dead-flat painted areas still show the fine orange peel of the
  // finish. A chip exposes a dark primer first, then the brighter metal.
  float edge=1.-smoothstep(.001,.013+.029*grit,edgeDistance);
  float rail=1.-smoothstep(.001,.005+.004*grit,edgeDistance);
  float bruise=scar+edge*(.145+.37*grit)+.14*(grit-.5);
  float chipped=smoothstep(.193,.858,bruise)*(.7+.3*contact);
  float bare=smoothstep(.303,.903,bruise)+.24*rail*grit;
  bare=min(1.,bare);
  float pore=smoothstep(.17,.78,fine.a);
  vec2 slope=(scores.rg-.502)+.45*(fine.rg-.502);
  float relief=.61+.37*chipped+.21*roof;

  // Directional run-off follows gravity in the rest pose. Wet dirt
  // adheres under the sponsons. The raised faces of track pads burnish.
  vec2 waterline=vec2(1.11*p.x+.87*p.z,p.y*.097+.022*p.z);
  vec4 runs=texture2D(fleetRelief,waterline*reliefScale);
  float streak=wall*wall*smoothstep(.552,.859,runs.a+.073*(grit-.5));
  float low=1.-smoothstep(.26,1.52,height+.42*(runs.a-.56)+.24*(fine.a-.5));
  float mud=low*smoothstep(.286,.78,.61*grit+.29*runs.a+.173*pore+.35*cavity);
  float dust=clamp(.65*cavity+.23*roof*(1.-grit)+.12*streak+.31*mud,0.,1.);
  float water=wet*clamp(.62+.32*roof+.38*grit-.31*cavity,0.,1.);
  vec3 clean=paint;
  vec3 brightSteel=mix(vec3(.228,.216,.191),vec3(.481,.478,.443),grit);
  float fabric=0.;
  // Keep the belt and fasteners distinct from the soft rubber pads.
  if(rubber){
    float lug=kind==14.?1.:0.;
    paint=clean*(.69+.51*grit+.14*lug)+vec3(.004,.0038,.0032)*pore;
    paint*=1.-.33*cavity;
    gloss=.793-.097*lug+.21*(grit-.5)-.286*water;
    metal=.018;
    relief=.59;
    mud*=.81-.32*lug;
  }else if(cloth||leather||kind==9.){
    fabric=cloth?1.:0.;
    paint=clean*(.73+.39*grit+.21*(fine.a-.5))*(1.-.32*cavity);
    gloss=cloth?.884:leather?.67:.643;
    gloss+=.08*(fine.a-.5)-.111*water;
    metal=kind==9.?.49:.014;
    relief=cloth?.458:.32;
    mud*=.39;
  }else if(steel){
    float track=kind==12.?1.:0.;
    float polish=clamp(.13+.44*edge+.41*chipped+.27*grit-.34*cavity,0.,1.);
    vec3 blued=clean*vec3(.89,.936,.962)*(.62+.67*grit);
    vec3 oxide=vec3(.112,.069,.042);
    paint=mix(blued,oxide,.42*smoothstep(.52,.92,runs.a+cavity*.53+track*.101));
    paint=mix(paint,brightSteel,(.21+.53*edge)*polish+.32*bare);
    gloss=.568+.18*track-.21*polish+.13*cavity-.164*water;
    metal=.783-.34*cavity+.15*polish-.17*track;
    relief=.81+.18*track;
    mud*=.77-.35*polish;
  }else{
    // Keep unit markings legible. Wear sits over the original pigment
    // and stencil rather than introducing a second camouflage pattern.
    float intact=1.-.8*identity;
    vec3 primer=mix(vec3(.065,.049,.036),clean*.55,.36);
    float chalk=roof*(1.-wet)*(.18+.82*(1.-grit));
    paint=clean*(.706+.385*grit+.147*(fine.a-.5)+.095*chalk);
    paint*=1.-.19*cavity;
    paint*=1.-vec3(.106,.182,.235)*streak;
    paint=mix(paint,primer,.73*chipped*intact);
    paint=mix(paint,brightSteel,bare*.875*intact);
    paint+=edge*contact*vec3(.029,.025,.02)*(.44+.56*grit);
    gloss=.511+.194*(grit-.5)+.067*roof+.087*streak-.154*bare+.039*identity;
    gloss-=water*(.215+.05*roof);
    metal=mix(.098,.886,bare*intact);
    relief*=1.-.47*identity;
    mud*=.98-.6*identity;
  }
  float packed=clamp(dust*(.37-.27*wet)+mud*(.684+.112*grit),0.,.76);
  vec3 earth=mix(vec3(.132,.093,.057),vec3(.044,.029,.017),wet);
  paint=mix(paint,earth*(.58+.74*grit+.13*pore),packed);
  paint*=1.-water*(.152+.17*fabric);
  paint*=1.-.44*cavity*cavity;
  gloss=mix(gloss,.836-.33*wet,packed);
  metal*=1.-.88*packed;
  vec3 etched=fleetBump(smoothN,P,uv,slope*(relief+.29*mud));
  N=normalize(mix(etched,N,.175+.083*roof));
  if(lens){
    // Smoked periscopes have a much darker backing than the lamp
    // reflectors. The specular lobe comes from the actual scene lighting.
    float rim=pow(1.-facing,3.);
    vec2 cuts=uv*vec2(192.,87.);
    float ribs=(.5+.5*cos(cuts.x*6.283185))*(1.-smoothstep(.19,.62,fwidth(cuts.x)));
    if(optics){
      vec3 tint=mix(vec3(.013,.031,.042),clean,.294+.38*rim);
      paint=tint+rim*vec3(.042,.126,.159)+vec3(.008,.015,.022)*grit;
      if(kind==13.)paint=mix(paint,clean,.49);
    }else{
      paint=clean*(.637+.32*ribs+.21*rim+.11*grit);
    }
    N=normalize(mix(smoothN,N,.053));
    gloss=(optics?.121:.168)+.08*(grit-.5)-.03*water;
    metal=optics?.224:.212;
  }
  float burn=smoothstep(.545,.946,wear*(.46+.34*wear)+.18*grit+.23*runs.a);
  vec3 ash=mix(vec3(.011,.01,.009),vec3(.057,.048,.042),grit)*(.74+.4*pore);
  paint=mix(paint,ash,burn*.963);
  gloss=clamp(gloss+.189*burn+.075*(1.-close),.101,.963);
  metal=clamp(metal*(1.-burn*.87),.008,.958);
}
