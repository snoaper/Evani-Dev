struct Smash{float hole,line;vec2 lean;};
  Smash smashed(vec2 q,vec2 h,float key,float burn,float px){
    Smash o;
    vec2 from=q-(vec2(.33+.34*veilHash(key),.36+.28*veilHash(key+1.))-.5)*2.*h;
    float r=length(from),n=11.+floor(4.*veilHash(key+5.));
    float s=(atan(from.y,from.x+.00001)*.15915494+.5)*n;
    s+=.33*sin(s*2.4+key*9.);
    float i=mod(floor(s),n),f=fract(s),j=mod(i+1.,n),wide=min(h.x,h.y);
    float a=veilHash(i*.37+key),b=veilHash(j*.37+key),tooth=veilHash(i*.71+key*2.);
    // The rim runs straight from crack to crack, and some shards still reach inward.
    float rim=wide*(.24+.34*burn+.52*mix(a*a,b*b,f)-.34*tooth*(1.-abs(2.*f-1.)));
    float e=r-max(rim,.05),reach=wide*(.5+1.5*veilHash(floor(s+.5)*.53+key*3.));
    float ray=min(f,1.-f)*6.2831853/n*r;
    float line=strip(ray,.0035,px)*(1.-smoothstep(reach*.6,reach,e));
    // Here and there a shard is snapped across.
    line=max(line,strip(e-wide*(.12+.42*tooth)-.05*(f-.5),.0030,px)*step(.45,a)*(1.-smoothstep(reach*.5,reach*.8,e)));
    float edge=1.-smoothstep(.003,.010+px,abs(e));
    o.hole=1.-smoothstep(-px*.5,px*.5,e);
    o.line=clamp(max(line*(1.-o.hole),edge*(.35+.65*b)),0.,1.);
    o.lean=(vec2(a,tooth)-.5)*(1.-smoothstep(0.,reach,e));
    return o;
  }
