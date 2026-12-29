uniform highp sampler2DArray sfField;
uniform float sfTier,sfRain,sfIce,sfBase;
varying vec3 sfPoint;

vec4 sfRead(vec2 uv,vec2 dx,vec2 dy,float layer){
  return textureGrad(sfField,vec3(uv,layer),dx,dy);
}

// Screen-space surface gradient. Use the same projection for position and
// both derivatives, so a change of dominant face cannot throw off the mip.
void sfFinish(inout vec3 colour,inout vec3 N,inout float rough,inout float metallic,
              vec3 P,vec3 objectPos,float id,float gain,float seat,float exposure){
  vec3 dx=dFdx(objectPos),dy=dFdy(objectPos),a=abs(cross(dx,dy));
  vec3 vx=dFdx(P),vy=dFdy(P);
  bool top=a.y>max(a.x,a.z),side=a.x>a.z;
  vec2 p=top?objectPos.xz:(side?objectPos.zy:objectPos.xy);
  vec2 u=top?dx.xz:(side?dx.zy:dx.xy);
  vec2 v=top?dy.xz:(side?dy.zy:dy.xy);
  float span=max(length(u),length(v));
  float reach=(1.-smoothstep(42.,152.,-P.z))*(1.-smoothstep(.067,.37,span))*gain;
  if(reach<.002)return;
  bool mineral=id<1.5||id==8.;
  bool grain=id==2.||id==4.;
  bool glazing=id==6.;
  bool alloy=id==3.||id==10.||id==11.||id==17.||id==20.;
  bool road=id==5.||id==16.||id==22.;
  bool fabric=id==7.||id==18.||id==21.;
  bool fluid=id==15.;
  bool living=id==14.||id==19.;
  float layer=id;
  if(alloy)layer=3.;
  else if(road||id==13.)layer=5.;
  else if(id==12.)layer=1.;
  else if(id==21.||living)layer=0.;
  else if(id==18.)layer=7.;
  else if(fluid)layer=6.;
  float freq=glazing?.94:grain?1.18:alloy?1.6:fabric?4.7:living?3.7:
             road?1.44:id==9.?3.45:id==13.?3.8:id==12.?.74:.81;
  vec4 detail=sfRead(p*freq,u*freq,v*freq,layer);
  float fine=1.-smoothstep(.008,.066,span*freq);
  float air=clamp(dot(N,normalize(-P)),0.,1.);
  float up=max(0.,(N*mat3(viewMatrix)).y);
  float wet=sfRain*exposure;
  float frost=sfIce*exposure;
  float speck=detail.b*2.-1.,scar=detail.a;
  vec2 slope=(detail.rg-128./255.)*2.;
  float smoke=speck*.36,drip=0.,bleach=0.;
  // The larger sample is off-axis to the detail. It breaks up repetition
  // from floor to floor without rotating vertical leaks off the parapets.
  if(sfTier>.5){
    mat2 b=mat2(.177,-.078,.078,.177);
    vec4 broad=sfRead(b*p+vec2(.271,.453),b*u,b*v,layer);
    smoke=(broad.b-.5)*2.;
    bleach=broad.a;
    vec2 scale=top?vec2(.362,.31):vec2(.52,.175);
    vec4 lines=sfRead(p*scale+vec2(.673,.143),u*scale,v*scale,6.);
    drip=lines.b*2.-1.;
    if(mineral||road||grain||id==12.)slope+=.56*(broad.rg-128./255.);
  }
  float sheltered=clamp(seat+.36*max(drip,0.)+.19*bleach,0.,1.);
  float catchment=clamp(wet*(.27+.54*up+.33*drip+.27*sheltered),0.,1.);
  vec3 tint=colour;
  float r=rough,m=metallic,bump=.23;
  if(mineral){
    // Cool shell pockets, warm exposed aggregate and darker recessed beds.
    float split=max(0.,scar-.18*bleach);
    float chalk=smoothstep(.22,.74,smoke+.21*speck);
    tint*=1.+.39*speck+.29*smoke-.24*split-.16*bleach-.14*drip;
    tint*=1.-sheltered*vec3(.32,.33,.36);
    tint=mix(tint,tint*vec3(1.09,1.055,.964)+vec3(.038,.031,.023),chalk*.55);
    tint*=1.-catchment*.17;
    r+=.117*speck+.14*scar-.22*catchment-.064*chalk;
    bump=id==0.?.39:id==8.?.36:.32;
  }else if(grain){
    float silver=smoothstep(.16,.76,smoke+.23*drip);
    tint*=1.+.58*speck+.3*smoke-.29*scar-.18*sheltered;
    tint=mix(tint,vec3(.15,.128,.097)+.37*tint,silver*(id==4.?.22:.41));
    tint*=1.-.24*catchment;
    r+=.12*scar-.22*catchment-.092*speck;
    bump=id==4.?.52:.32;
  }else if(alloy){
    float enamel=id==10.?1.:0.,copper=id==11.?1.:0.;
    float oxidized=smoothstep(.19,.62,smoke+.32*drip+.21*seat+.23*bleach);
    float tool=smoothstep(.12,.77,scar)*fine;
    float burnt=smoothstep(.17,.53,bleach+.24*scar+.13*drip);
    tint*=1.+.26*speck+.33*smoke-.14*drip-.19*sheltered;
    vec3 scale=copper>.5?vec3(.039,.162,.137):id==17.?vec3(.26,.281,.286):
               id==20.?vec3(.235,.105,.032):vec3(.178,.065,.028);
    float oxide=(.45*oxidized+.46*burnt)*(id==20.?.34:1.);
    tint=mix(tint,scale,oxide);
    tint=mix(tint,vec3(.345,.339,.312),tool*(.39+.32*enamel));
    r+=.14*smoke+.32*oxide-.23*tool-.18*catchment-.054;
    m=mix(m,max(m,.68),tool);m*=1.-.74*oxide;
    bump=.24;
  }else if(glazing){
    // Keep room emission and the existing street reflection. A shallow sky
    // tint is strongest at grazing incidence. The droplet lobes need rain.
    float rim=1.-air;
    float film=clamp(.19+.45*drip+.32*speck+.45*seat,0.,1.);
    tint*=vec3(.923,.989,1.064)*(1.-.18*film);
    tint+=vec3(.039,.067,.083)*rim*rim*(.7+.3*smoke);
    r=mix(min(r,.255),.34,film*.57)-.054*wet+.028*speck;
    m=max(m,.095+.14*rim);
    bump=.021+wet*.23;
  }else if(road){
    float grainLight=scar-.31;
    float slick=smoothstep(.034,.65,drip+.48*smoke+.12);
    tint*=1.+.39*speck+.37*smoke+.17*grainLight-.17*bleach-.15*drip;
    tint=mix(tint,tint*vec3(1.11,1.025,.91)+vec3(.013,.009,.006),slick*.64);
    tint*=1.-.21*catchment;
    r+=.11*speck-.104*grainLight-.205*catchment*slick;
    bump=id==16.?.27:.43;
  }else if(id==12.){
    float crystal=smoothstep(.13,.74,smoke+.45*speck+.23*bleach);
    tint*=1.+vec3(.36,.274,.224)*speck+vec3(.29,.215,.154)*smoke-.17*scar;
    tint=mix(tint,vec3(.825,.881,.913),.18*crystal*up);
    r=mix(r,.263,crystal*.53)+.133*speck-.17*catchment;
    bump=.26;
  }else if(id==9.){
    tint*=1.+vec3(.42,.34,.28)*speck+.33*smoke+.094*scar;
    tint*=vec3(1.05,1.04,.979);
    r+=.104*speck-.089*scar-.15-.19*catchment;
    bump=.22;
  }else if(fabric){
    tint*=1.+speck*.32+.29*smoke-.13*drip-.09*seat;
    tint+=vec3(.019,.017,.014)*pow(1.-air,3.)*max(0.,.61+.28*speck);
    r+=.08*speck-.13*catchment;
    bump=id==18.?.072:.204;
  }else if(fluid){
    // Retain the animated swell and the reflection shader underneath.
    r+=smoke*.051+speck*.033;
    tint*=1.+.16*smoke+.085*speck;
    bump=.09+.071*wet;
  }else if(living){
    float sheen=id==19.?.18:.046;
    tint*=1.+vec3(.14,.211,.234)*speck+.137*smoke;
    r+=.063*speck-sheen*max(0.,.67+smoke);
    bump=id==19.?.22:.086;
  }else{
    tint*=1.+.28*speck+.24*smoke;
    tint+=vec3(.017,.014,.011)*max(0.,drip);
    r+=.12*smoke-.143*catchment;
    bump=.185;
  }
  float cap=frost*smoothstep(.52,.95,up+.16*smoke+.11*drip);
  if(!fluid&&!living)tint=mix(tint,vec3(.741,.794,.842),cap*.18);
  colour=mix(colour,max(tint,vec3(0.)),reach);
  rough=mix(rough,clamp(r,.078,.996),reach);
  metallic=mix(metallic,clamp(m,0.,1.),reach);
  vec3 x=cross(vy,N),y=cross(N,vx);
  float det=dot(vx,x);
  vec3 g=dot(slope,u)*x+dot(slope,v)*y;
  float strength=reach*bump*(.31+.69*fine)*smoothstep(0.,.27,air);
  N=normalize(max(1.e-10,abs(det))*N-sign(det)*strength*g);
}
