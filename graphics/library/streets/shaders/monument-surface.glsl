// Dressed stone laid in beds. f: metres on the face of this one part, fs its
  // size, y the height above the street. Returns the tone of the block.
  float ashlar(vec2 f,vec2 fs,float y,bool drums,float seed,float px,out float joint,inout vec2 slope){
    float H=drums?1.12:.47,block=drums?99.:1.12;
    bool beds=fs.y>H*1.6,ends=fs.x>block*1.3;
    float row=beds?floor(y/H):floor(seed*7.),v=beds?fract(y/H):.5;
    float u=f.x/block+.5*mod(row,2.)+.22*(hush(vec2(row,seed))-.5),col=ends?floor(u):0.;
    float dv=(v<.5?v:v-1.)*H,du=(fract(u)<.5?fract(u):fract(u)-1.)*block;
    float bed=beds?strip(dv,.011,px):0.,end=ends?strip(du,.009,px):0.;
    joint=max(bed,end);
    // The arris of each block is worn round, and catches the light.
    float near_=1.-smoothstep(.004,.016,px);
    if(near_>0.){
      if(beds)slope.y-=sign(dv)*smoothstep(.026,.004,abs(dv))*.42*near_;
      if(ends)slope.x-=sign(du)*smoothstep(.024,.004,abs(du))*.42*near_;
    }
    return hush(vec2(col+3.*seed,row));
  }
  // What stands opposite a palace window: gravel, clipped trees and the sky.
  vec3 acrossCourt(vec3 P,vec3 R,float blur,vec3 skylight,vec3 sun,vec3 sunDir,out float open){
    float run=max(length(R.xz),.05),rise=R.y/run,turn=atan(R.x,R.z);
    float crown=texture2D(stoneField,vec2(turn*1.3+P.x*.0021,P.z*.0021)).b*.6+texture2D(stoneField,vec2(turn*5.1,rise*1.4+P.x*.003)).b*.4;
    float line=.09+.42*clamp(crown-.3,0.,.6)-(P.y-2.)*.011;
    open=smoothstep(line-blur-.012,line+blur+.012,rise);
    vec3 leaf=vec3(.042,.060,.024)*(.45+1.1*crown)*(skylight+sun*.42);
    vec3 yard=mix(vec3(.23,.205,.16),vec3(.06,.082,.03),step(.52,crown))*(skylight+sun*max(0.,sunDir.y)*.8);
    return mix(yard,leaf,smoothstep(-.012-blur,.012+blur,rise+max(P.y-1.,0.)*.012))*RECIPROCAL_PI;
  }
  // A tall state room: panelled walls over a dado, a pale ceiling, a parquet.
  vec3 stateRoom(vec2 p,vec2 t,vec2 size,float lot,float lamp,out float shine){
    vec2 r=size*.5+vec2(1.7,.75);float deep=6.2;
    vec2 gap=(r-sign(t)*p)/max(abs(t),vec2(.0008));
    float z=min(deep,min(gap.x,gap.y));
    vec2 q=p+t*z;
    float pickWall=pick(lot,4.);
    vec3 wall=pickWall<1.?vec3(.36,.075,.06):pickWall<2.?vec3(.50,.47,.37):pickWall<3.?vec3(.16,.23,.175):vec3(.44,.38,.28),c;
    if(z>=deep-.001||gap.x<gap.y){
      float s=z>=deep-.001?q.x:z,panel=abs(fract(s/1.7)-.5)*1.7,low=q.y+r.y;
      float fillet=strip(panel-.70,.05,.03)*step(1.15,low)*step(low,2.*r.y-.45)+strip(low-1.05,.09,.03);
      c=mix(low<1.?vec3(.60,.57,.49):wall,vec3(.52,.34,.11),clamp(fillet,0.,1.));
      if(z<deep-.001)c*=.8;
    }else c=t.y>0.?vec3(.66,.62,.54):vec3(.15,.082,.042);
    // A chandelier hangs in the middle of the room.
    vec3 drop=vec3(-p.x,r.y-1.15-p.y,2.9),ray=normalize(vec3(t,1.));
    float miss=length(cross(drop,ray));
    shine=lamp*(exp(-miss*miss*26.)*3.4+exp(-miss*miss*3.)*.32);
    vec3 away_=vec3(q-vec2(0.,r.y-1.15),z-2.9);
    return c*mix(mix(1.,.30,z/deep),1.5/(1.+.16*dot(away_,away_)),lamp);
  }
