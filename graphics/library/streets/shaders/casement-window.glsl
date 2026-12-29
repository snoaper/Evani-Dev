struct Pane{vec3 albedo,n,cloth;vec2 q;float rough,glass,sun,sky,cover;};
  // p: metres from the middle of the sill. t: sideways travel per metre of
  // depth. L: the sun in the frame of the wall. level: 0 an ordinary floor
  // with a guard rail, 1 a balcony floor, 2 the pavement. leaves: the state of
  // the shutters, or -1 where there are none.
  Pane openWindow(vec2 p,vec2 size,vec2 t,vec3 L,float lot,float house,float level,float leaves,vec3 leafPaint,vec3 stone,vec2 px){
    Pane o;
    o.glass=0.;o.cover=0.;o.cloth=vec3(0.);
    float deep=.235+.13*pick(house*37.+11.,101.)*.0099;
    float oval=step(4.5,pick(house*53.+7.,11.)),low=level==1.?1.:0.;
    float iron=level<.5?guardIron(p,size.x,oval,px):0.;
    vec2 gap=vec2(size.x-sign(t.x)*p.x,t.y>0.?size.y-p.y:p.y)/max(abs(t),vec2(.0001));
    float side=min(gap.x,gap.y);
    // Louvred leaves close just inside the face, in front of the sash.
    float shut=leaves==2.?1.:leaves==1.?step(0.,p.x+t.x*.07):0.;
    float back=shut>.5?.07:deep;
    float z=min(side,back);
    vec2 q=p+t*z;
    o.q=q;
    // Trace this point back to where its sunlight came through the wall.
    vec2 entry=q+L.xy/max(L.z,.03)*z;
    float soft=.008+.035*z+px.x;
    o.sun=L.z<=0.?0.:smoothstep(-soft,soft,size.x-abs(entry.x))*smoothstep(-soft,soft,size.y-entry.y)*smoothstep(-soft,soft,entry.y);
    if(level<.5)o.sun*=1.-.92*guardIron(entry,size.x,oval,px+vec2(.055*z));
    float nook=min(size.x-abs(q.x),min(size.y-q.y,q.y+.03));
    o.sky=mix(.94,.46,clamp(z/deep,0.,1.))*mix(.5,1.,smoothstep(0.,.17,nook+.12*(1.-z/deep)));
    if(side<back){
      bool jamb=gap.x<gap.y;
      o.n=jamb?vec3(-sign(t.x),0.,0.):vec3(0.,-sign(t.y),0.);
      // The head never sees rain. The sill is dressed in zinc and holds dust.
      o.albedo=jamb?stone*mix(1.02,.84,z/deep):t.y>0.?stone*.7:mix(vec3(.265,.28,.285),stone,.25);
      o.rough=!jamb&&t.y<0.?.56:.88;
    }else if(shut>.5){
      float w=size.x*.5,x=abs(q.x)-w;
      float rail=1.-slot(x,-w+.052,w-.052,px.x)*slot(q.y,.075,size.y-.06,px.y)*(1.-strip(q.y-size.y*.42,.07,px.y));
      // Each slat leans out at the foot and hides a dark gap under the next.
      float pitch=.052,u=fract(q.y/pitch),fade=1.-smoothstep(.35,.95,px.y/pitch);
      float lip=mix(.6,smoothstep(.02,.32,u)*(1.-.45*smoothstep(.8,1.,u)),fade);
      o.albedo=leafPaint*mix(lip,1.,rail)*(1.-.75*strip(q.x,.012,px.x));
      o.n=normalize(vec3(0.,mix(.5*fade,0.,rail),1.));
      o.rough=.52;
      o.sky*=mix(.45+.55*lip,1.,rail);
    }else{
      float bars=pick(lot,3.)<.5?(low>.5?4.:3.):pick(house*29.+3.,5.)<2.5?4.:2.;
      vec3 c=casement(q,size,bars,low,px);
      // White lead gone to cream, thinner at the foot where the rain sits.
      float wear=hush(vec2(lot,house));
      vec3 paint=mix(vec3(.70,.685,.63),vec3(.61,.585,.52),wear)*mix(.8,1.,smoothstep(0.,.5,q.y));
      float edge=min(abs(abs(q.x)-.05),abs(abs(q.x)-size.x+.105));
      paint*=1.-.42*strip(abs(q.x)-.052,.012,px.x)-.3*strip(edge,.01,px.x);
      vec2 which=vec2(step(0.,q.x),c.z);
      vec2 lean=vec2(hush(which+lot*.37),hush(which.yx+lot*.71))-.5;
      // Drawn glass: each sheet sits a little out of true and ripples.
      vec2 wave=.0055*vec2(sin(q.x*19.+q.y*7.+lean.x*40.),cos(q.y*23.-q.x*5.+lean.y*40.));
      o.glass=c.x;
      o.n=normalize(vec3((lean*.034+wave)*c.x,1.));
      o.albedo=mix(paint,vec3(.006),c.x);
      o.rough=mix(.46,.055,c.x);
      // Voile, drapes or a blind a hand's width behind the glass.
      vec2 k=q+t*.13;
      float kind=pick(lot,7.),x=abs(k.x)/size.x,h=k.y/size.y,fold=1.-smoothstep(.012,.05,px.x);
      float pleat=.5+.5*sin(k.x*(kind<2.?74.:58.)+2.2*sin(k.x*11.+lot))*fold;
      if(kind<2.){
        o.cover=(.74+.16*pleat)*smoothstep(-.004,.02,abs(k.x)-.03*hush(vec2(lot,3.))*(1.4-h));
        o.cloth=vec3(.72,.705,.655)*(.66+.34*pleat);
      }else if(kind<4.5){
        float drawn=.42+.24*hush(vec2(lot,5.))+.2*h*h*h;
        o.cover=smoothstep(drawn-.015,drawn+.015,x+.02*sin(k.y*4.));
        o.cloth=mix(vec3(.50,.45,.37),mix(vec3(.30,.16,.12),vec3(.22,.26,.24),step(.5,hush(vec2(lot,9.)))),step(.55,hush(vec2(lot,7.))))*(.4+.6*pleat);
      }else if(kind<5.5){
        float drop=.25+.6*hush(vec2(lot,11.));
        o.cover=.97*smoothstep(1.-drop-.008,1.-drop+.008,h);
        o.cloth=vec3(.60,.56,.47)*(.82+.18*sin(k.y*3.));
      }
    }
    if(iron>0.){
      o.albedo=mix(o.albedo,vec3(.021,.022,.024),iron);o.n=normalize(mix(o.n,vec3(0.,.12,1.),iron));
      o.glass*=1.-iron;o.rough=mix(o.rough,.47,iron);o.sun=mix(o.sun,1.,iron);o.sky=mix(o.sky,.95,iron);
    }
    return o;
  }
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
    return result*RECIPROCAL_PI;
  }
  // The sky as the dome draws it, not at the strength it lights the street.
  vec3 skyGlow(vec3 light){
    #ifdef USE_ENVMAP
      vec3 s=min(light/max(.001,envMapIntensity),vec3(2.6));
    #else
      vec3 s=vec3(.4);
    #endif
    s*=mix(vec3(.80,.79,.78),vec3(.075,.112,.205),parisNight);
    return mix(s,parisHaze*1.12,clamp(parisAir.x+parisAir.y+parisAir.z,0.,1.));
  }
  // Lamps left on in an evacuated flat: tungsten, or a set still running.
  vec3 lampGlow(float duty,float dusk,float k){
    return (duty>1.5?vec3(.16,.34,.72):mix(vec3(1.,.55,.24),vec3(1.,.72,.42),k))*step(.5,duty)*(.10+.78*dusk);
  }
