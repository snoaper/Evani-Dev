#include <map_fragment>
  vec2 world=surveyBounds.xy+vec2(vMapUv.x,1.-vMapUv.y)*surveyBounds.zw;
  if(boreCut>.00001&&dot(world,world)<57.76)discard;
  if(texture2D(holes,vec2(vMapUv.x,1.-vMapUv.y)).r>.5)discard;
  vec2 gx=dFdx(world),gy=dFdy(world),px=dFdx(vMapUv),py=dFdy(vMapUv);
  float viewDist=length(vViewPosition);
  float close=1.-smoothstep(56.,150.,viewDist);
  float span=max(length(gx),length(gy));
  float aa=max(.007,min(.142,span));
  vec3 eye=normalize(cameraPosition-vec3(world.x,0.,world.y));
  vec2 slide=eye.xz/max(.17,eye.y);
  // Four octaves of the shared noise, from streets down to stones.
  vec4 turf=turfState(world);
  float n1=TURF_READ(world*.047+vec2(.21,.43)).g;
  float n2=TURF_READ(world*.21+vec2(.61,.07)).r;
  vec4 n3=TURF_READ(world*.83+vec2(.17,.91));
  vec3 ink=diffuseColor.rgb;
  vec4 way=streetAt(world);
  float known=way.a>.01?windowFade(world):0.;
  float inside=way.a>.01?way.r+.14*(n3.r-.5):-9.;
  vec2 along=vec2(.8,.6);
  if(known>0.){
    float theta=.5*atan(way.b,way.g);
    along=vec2(cos(theta),sin(theta));
    // A painted edge is two thirds of a metre wide. Close to one, read the
    // survey a step to the side, and the edge is as sharp as the map.
    if(abs(inside)<.9){
      vec2 rise=vec2(streetAt(world+vec2(.3,0.)).r,streetAt(world+vec2(0.,.3)).r)-way.r;
      vec2 p=world+rise*((inside<0.?-1.:1.)*(.95-abs(inside))/max(.0001,length(rise)));
      ink=mix(ink,textureGrad(map,planUV(p),px,py).rgb,known);
    }
  }
  vec2 across=vec2(-along.y,along.x);
  vec2 local=vec2(dot(world,across),dot(world,along));
  vec2 lx=vec2(dot(gx,across),dot(gx,along)),ly=vec2(dot(gy,across),dot(gy,along));
  vec2 lslide=vec2(dot(slide,across),dot(slide,along));
  // Hue ratios survive the painted tree shade. Absolute levels do not.
  float green=lawnInk(ink),hue=ink.b/max(ink.r,.002);
  float asphalt=(1.-green)*smoothstep(.86,1.,hue);
  float gravel=(1.-green)*(1.-smoothstep(.57,.67,hue));
  float paved=max(0.,1.-green-asphalt-gravel);
  // Lane paint in the survey has the colour of stone, but lies on asphalt.
  float lane=known*smoothstep(.9,1.1,inside)*paved*step(2.4,way.a);
  asphalt+=lane;paved-=lane;
  float fringe=gravel*smoothstep(.87,.96,ink.g/max(ink.r,.002));
  float contact=clamp(ink.r/max(.04,asphalt*.117+paved*.5+gravel*mix(.694,.235,fringe)+green*.168),.3,1.);
  float verge=known*(1.-smoothstep(.05,1.25,abs(inside)));
  // Named variations that the paving designs of the single cities build on.
  float joint=.29+.55*(n3.g-.5),salt=.3+.55*(n1-.5),basin=.295+.5*(turf.w-.5);
  vec3 roadOxide=vec3(.26,.25,.24)+.5*(n2-.5),road=vec3(.23),paving=vec3(.3),lawn=vec3(.2),grit=vec3(.42,.335,.225);
  vec2 noise=(TURF_READ(world*.55+vec2(.4,.7)).ba-.502)*.62;
  float overcast=clamp(rain*1.1-.12,0.,1.);
  vec2 micro=vec2(0.);
  float rough=0.,top=.5,print=0.;
  vec3 substrate=vec3(0.);
  vec4 pressed=imprintAt(world);
  float soft=max(green,gravel);
  vec2 rut=vec2(0.);
  if(soft>.01&&viewDist<64.){
    rut=(vec2(imprintAt(world+vec2(.13,0.)).r,imprintAt(world+vec2(0.,.13)).r)-pressed.r)*soft*.5;
  }
  float churn=clamp(pressed.g*1.25,0.,1.)*soft;
  bool nearby=fineness>.5&&viewDist<(fineness>1.5?34.:17.);

  if(green>.003){
    vec2 uv=world*.61;
    vec4 t=surfaceLayer(uv,5.,gx*.61,gy*.61),tn=surfaceLayer(uv,11.,gx*.61,gy*.61);
    lawn=scannedRGB(t);
    float shade=dot(lawn,vec3(.3,.6,.1))/GRASS_MEAN;
    vec3 sward=turfTint(.36+.28*turf.w,.05+.42*turf.x)*(.42+.58*shade);
    // Between the stems lies shaded thatch. Farther out the blades close up
    // and the soil takes their average, where they hand over to it.
    float below=bladed*(1.-smoothstep(4.,44.,viewDist));
    vec3 cover=mix(sward*.86,mix(sward*.5,vec3(.052,.041,.022)*(.35+.65*shade),.55),below);
    vec2 slope=(tn.rg-.5)*2.;
    float bare=max(turf.z*.8,churn);
    if(bare>.02){
      mat2 R=mat2(.6,.8,-.8,.6);
      vec2 mv=R*world*.74;
      vec4 m=surfaceLayer(mv,3.,R*gx*.74,R*gy*.74),mn=surfaceLayer(mv,9.,R*gx*.74,R*gy*.74);
      float open=smoothstep(.18,.62,bare+.34*(m.a-.5)+.22*(n3.r-.5));
      cover=mix(cover,scannedRGB(m)*vec3(.92,.86,.78)*(.55+.45*mn.b),open);
      slope=mix(slope,((mn.rg-.5)*2.)*R*1.15,open);
      top=mix(top,m.a,open*green);
    }
    substrate+=cover*green;micro+=slope*green;rough+=.94*green;
  }
  if(gravel>.003){
    mat2 R=mat2(.8,.6,-.6,.8);
    vec2 uv=world*.54,vv=R*world*.29+.4;
    vec4 a=surfaceLayer(uv,0.,gx*.54,gy*.54),an=surfaceLayer(uv,6.,gx*.54,gy*.54);
    vec4 b=surfaceLayer(vv,0.,R*gx*.29,R*gy*.29),bn=surfaceLayer(vv,6.,R*gx*.29,R*gy*.29);
    float pick=smoothstep(-.1,.1,(a.a-b.a)*.2+(n2-.5)*.9);
    vec3 dirt=mix(scannedRGB(b)*.96,scannedRGB(a),pick);
    vec2 slope=mix(((bn.rg-.5)*2.)*R,(an.rg-.5)*2.,pick);
    float grains=mix(b.a,a.a,pick),hollow=mix(bn.b,an.b,pick);
    // The trodden middle is fine and pale. Soil, loose stones and leaves
    // gather along the edges, where nobody walks.
    float edge=max(max(fringe,known*(1.-smoothstep(.12,1.1+.9*n2,inside))),0.);
    dirt*=(.74+.52*n1)*mix(vec3(1.),vec3(.5,.44,.36),edge*(.3+.7*smoothstep(.36,.6,n3.g+.12*edge)));
    dirt*=mix(1.,.62+.38*hollow,.8);
    if(span<.022){
      vec3 step1=shoePrint(local,.42*(1.-edge)),step2=shoePrint(mat2(.94,.34,-.34,.94)*local*1.07+7.7,.3*(1.-edge));
      print=max(step1.z,step2.z);
      float crisp=1.-smoothstep(.008,.022,span);
      slope=slope*(1.-.55*print*crisp)+(step1.x*across+step1.y*along+step2.x*across+step2.y*along)*crisp;
      dirt*=1.-.17*print*crisp;
    }
    // Barrows and bicycles leave two shallow lines a little off the middle.
    float rail=abs(abs(way.a-inside-.12-.5*(n1-.5))-.36);
    float groove=known*(1.-smoothstep(.02,.07+aa,rail))*smoothstep(.4,.6,n2);
    dirt*=1.-.13*groove;
    // Tracks grind it to wet grey paste.
    dirt=mix(dirt,dirt*vec3(.62,.6,.57),max(pressed.r*.55,churn));
    slope*=1.-.45*pressed.r;
    grit=dirt;top=mix(top,grains*.8-.2*print-.3*pressed.r,gravel);
    substrate+=dirt*gravel;micro+=slope*gravel;rough+=.93*gravel;
  }
  if(asphalt>.003){
    mat2 R=mat2(.6,.8,-.8,.6);
    vec2 uv=local*.36,vv=R*local*.23+.3;
    vec4 a=surfaceLayer(uv,2.,lx*.36,ly*.36),an=surfaceLayer(uv,8.,lx*.36,ly*.36);
    vec4 b=surfaceLayer(vv,2.,R*lx*.23,R*ly*.23),bn=surfaceLayer(vv,8.,R*lx*.23,R*ly*.23);
    float pick=smoothstep(.44,.56,n1+(a.a-.5)*.05);
    vec3 tar=mix(scannedRGB(b),scannedRGB(a),pick)*(.66+.62*turf.w);
    vec2 slope=mix(((bn.rg-.5)*2.)*R,(an.rg-.5)*2.,pick);
    float grains=mix(b.a,a.a,pick),matt=.9;
    road=tar*2.3;
    // Old cuts for pipes, filled darker or paler, with a sealed rim.
    vec3 repair=resurfaced(local,noise*.7,aa);
    float filled=repair.x*close;
    tar=mix(tar,tar*mix(vec3(.45,.47,.5),vec3(1.26,1.23,1.16),step(.62,repair.z)),filled*.9);
    // Long cracks that were poured shut with bitumen.
    vec4 f=TURF_READ(local*vec2(.033,.021)+.37);
    vec2 run=(f.ba-.502)*32.*vec2(.033,.021);
    float seal=(1.-smoothstep(.024,.024+aa*1.4,abs(f.r-.5)/max(length(run),.014)))*smoothstep(.49,.56,n2*.4+n1*.6)*close;
    seal=max(seal,repair.y*close*.8);
    tar=mix(tar,vec3(.013,.013,.014),seal*.86);
    slope*=1.-.7*seal;matt=mix(matt,.4,seal);
    // Tyres polish two strips per lane. Engines drip between them.
    float lanes=max(2.,floor(way.a*.645+.5)),wide=way.a*2./lanes;
    float mid=abs(fract((way.a-inside)/wide+.5*mod(lanes,2.))-.5)*wide;
    float driven=known*step(2.4,way.a);
    float wheel=driven*exp(-pow((mid-.84)/.31,2.));
    float drip=driven*exp(-mid*mid*5.)*smoothstep(.5,.7,TURF_READ(local*vec2(.62,.13)+.2).r*.6+n3.r*.4);
    tar*=1.-.16*wheel*(.5+n2);slope*=1.-.45*wheel;matt-=.17*wheel;
    tar=mix(tar,vec3(.016,.015,.014),drip*.62);matt-=.3*drip;
    // Grit, soil and soot drift to the kerb and stay there.
    float drift=known*(1.-smoothstep(.1,1.55,inside))*smoothstep(.28,.62,n2*.5+n3.g*.5+.12*(1.-smoothstep(.1,.5,inside)));
    tar=mix(tar,vec3(.142,.117,.083)*(.55+.9*grains),drift*.62);matt=mix(matt,.96,drift);
    tar*=1.-.55*known*(1.-smoothstep(.02,.22,inside));
    tar=mix(tar,tar*1.35+vec3(.012,.009,.006),pressed.g*.4);
    #ifdef SAMPIETRINI
      float basalt=smoothstep(1.22,1.5,ink.b/max(ink.g,.002));
      if(basalt>.003){
        vec2 sv=local*SETT;
        if(nearby)sv=groundRelief(sv,lx*SETT,ly*SETT,1.,lslide*SETT*.024*(1.-smoothstep(10.,34.,viewDist)));
        vec4 s=surfaceLayer(sv,1.,lx*SETT,ly*SETT),sn=surfaceLayer(sv,7.,lx*SETT,ly*SETT);
        float stoneTop=smoothstep(.22,.5,s.a);
        vec3 cube=scannedRGB(s)*mix(vec3(.62,.6,.6),vec3(.98,.95,.95),stoneTop)*(.7+.6*n1)*(.45+.55*sn.b);
        cube*=1.-.14*wheel;
        cube=mix(cube,vec3(.12,.098,.07)*(.5+.8*s.a),drift*.4*(1.-.5*stoneTop));
        tar=mix(tar,cube,basalt);slope=mix(slope,(sn.rg-.5)*1.9,basalt);
        matt=mix(matt,.8-.16*stoneTop-.1*wheel,basalt);grains=mix(grains,s.a*1.6-.3,basalt);
      }
    #endif
    substrate+=tar*asphalt;micro+=(slope.x*across+slope.y*along)*asphalt;rough+=matt*asphalt;top=mix(top,grains,asphalt);
  }
  if(paved>.003){
    vec2 uv=local/2.62;
    if(nearby)uv=groundRelief(uv,lx/2.62,ly/2.62,4.,lslide*.0042*(1.-smoothstep(8.,30.,viewDist)));
    vec4 s=surfaceLayer(uv,4.,lx/2.62,ly/2.62),sn=surfaceLayer(uv,10.,lx/2.62,ly/2.62);
    vec3 flag=scannedRGB(s);
    float cellTone=roadSeed(floor(uv*6.)+.5);
    flag=mix(vec3(dot(flag,vec3(.3,.6,.1))),flag,.72)*vec3(1.02,1.,.965)*(.8+.4*cellTone)*(.72+.56*n1);
    flag*=(.5+.5*sn.b)*(1.-.24*smoothstep(.5,.72,n2*.55+n3.r*.45));
    // Chewing gum, drips and shoe grease.
    flag=mix(flag,vec3(.035,.033,.031),.5*smoothstep(.735,.77,TURF_READ(world*1.9).g)*close);
    paving=flag;
    substrate+=flag*paved;micro+=((sn.r-.5)*across+(sn.g-.5)*along)*1.7*paved;rough+=(.82-.1*cellTone)*paved;top=mix(top,s.a,paved);
  }
  // Leaves lie where wind leaves them: under trees, along edges, in gutters.
  if(span<.05&&asphalt+gravel+paved>.02){
    vec2 curl,curl2;
    float under=smoothstep(.12,.62,1.-contact);
    float chance=(.012+.36*under+.2*verge*smoothstep(.4,.6,n2))*(1.-smoothstep(.02,.05,span))*(1.-.85*pressed.r);
    vec4 l1=leafLitter(world*3.3,chance,clamp(span*2.4,.004,.12),curl);
    vec4 l2=leafLitter(mat2(.8,.6,-.6,.8)*world*4.1+3.3,chance*.8,clamp(span*3.,.004,.12),curl2);
    vec4 l=l1.a>l2.a?l1:l2;
    float lay=l.a*(1.-green);
    substrate=mix(substrate,l.rgb*(.7+.6*n2),lay);
    micro=mix(micro,l1.a>l2.a?curl:curl2,lay);rough=mix(rough,.72,lay);top+=.5*lay;
  }
  micro+=rut;
  // Water finds the low ground: hollows, gutters, wheel tracks and prints.
  float low=n1*.42+n2*.2+.38*TURF_READ(world*.0171+vec2(.83,.29)).r;
  low+=.034*asphalt*known*(1.-smoothstep(.1,1.3,inside))+soft*pressed.r*.036+.02*gravel*print-.075*green*(1.-churn)-.03*paved;
  float deep=low-(.548+.15*(1.-overcast))-(top-.45)*.0115;
  float pool=smoothstep(0.,.004+span*.012,deep)*step(.02,overcast);
  float damp=smoothstep(-.055,-.003,deep)*overcast;
  float film=max(pool,.44*damp),film0=film;
  diffuseColor.rgb=substrate*mix(.46,1.,contact);
  vec2 offset=world-mothership.xz;
  vec2 lobe=vec2(dot(offset,vec2(.656,-.755)),dot(offset,vec2(.755,.656)));
  lobe.y-=97.*pow(min(1.,abs(lobe.x)/343.),2.5);
  float shade=1.-smoothstep(.72,1.1+mothership.y*.001,length(lobe/vec2(342.,98.)));
  diffuseColor.rgb*=mix(vec3(1.),vec3(.39,.48,.61),shade*(1.-smoothstep(165.,495.,mothership.y)));
  float stain=smoothstep(0.,16.,front-length(world)+road.r*6.);
  diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.008,.04,.027)+lawn*.145,stain*(.64+.13*sin(world.x*.67+sin(world.y*.97))));
  diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.72),snow*(.26+.35*green));
