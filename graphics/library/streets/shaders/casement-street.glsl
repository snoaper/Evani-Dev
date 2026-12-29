// What a pane mirrors. A plane stands where the far side of the street
  // would, so neighbouring windows see the same houses from their own place.
  vec3 acrossStreet(vec3 P,vec3 R,vec3 N,vec3 U,float house,float blur,vec3 skylight,vec3 sun,vec3 sunDir,out float open){
    float gap=16.+13.*pick(house*19.+5.,17.)*.0625;
    float away=min(gap/max(.02,dot(R,N)),260.);
    float y=P.y+R.y*away,s=dot(P,U)+dot(R,U)*away;
    float soft=blur*away+.12;
    float plot=floor(s/15.),top=16.+7.5*hush(vec2(plot,pick(house,64.)));
    open=smoothstep(-soft-.2,soft+.2,y-top);
    vec2 g=vec2(s/3.1,y/3.25),a=abs(fract(g)-.5),w=vec2(soft)/vec2(3.1,3.25)+.02;
    float holes=(1.-smoothstep(.2-w.x,.2+w.x,a.x))*(1.-smoothstep(.32-w.y,.32+w.y,a.y));
    vec3 face=mix(vec3(.50,.42,.31),vec3(.60,.54,.43),hush(vec2(plot,3.)));
    face=mix(face,vec3(.055,.06,.066),holes*.86);
    face*=1.-.3*(1.-smoothstep(0.,.09+w.y,fract(g.y)));
    face=mix(face,vec3(.20,.215,.23),smoothstep(-3.4-soft,-3.+soft,y-top));
    face=mix(face,vec3(.11,.1,.095),1.-smoothstep(3.,3.5+soft,y));
    // The crowns of the street trees stand in front of the lower floors.
    float crown=texture2D(stoneField,vec2(s,y)*.031+house*.17).b*.62+texture2D(stoneField,vec2(s,y)*.12).b*.38;
    float leaf=smoothstep(.5,.6,crown-.045*abs(y-8.)+.1)*step(pick(house,3.),.5);
    face=mix(face,vec3(.055,.082,.026),leaf);
    vec3 result=face*(skylight+sun*(max(0.,-dot(N,sunDir))*.72+.12*leaf));
    float drop=P.y/max(.001,-R.y);
    if(R.y<0.&&drop<away){result=vec3(.115,.112,.108)*(skylight+sun*max(0.,sunDir.y)*.45);open=0.;}
    return result*.318309886;
  }
  // The sky as the dome draws it, not at the strength it lights the street.
  vec3 skyGlow(vec3 light){
    float lent=evUpper.w*envMapIntensity;
    vec3 s=lent>.001?min(light/lent,vec3(2.6)):vec3(.4);
    s*=mix(vec3(.80,.79,.78),vec3(.075,.112,.205),parisNight);
    return mix(s,parisHaze*1.12,clamp(parisAir.x+parisAir.y+parisAir.z,0.,1.));
  }
