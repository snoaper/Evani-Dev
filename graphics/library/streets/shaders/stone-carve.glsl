float hashCut(float n){return fract(sin(n)*43758.5453);}
  vec3 cutStone(vec3 p,vec3 dim,float salt,float flatness){
    // Rods and thin laths are only passing through, leave them whole.
    if(min(dim.x,min(dim.y,dim.z))<.07&&max(dim.x,max(dim.y,dim.z))>.5)return p;
    float lump=(1.-flatness)*(.25+.6*hashCut(salt*91.7));
    vec3 q=mix(p,normalize(p)*.6,lump);
    for(int i=0;i<7;i++){
      float f=float(i)*1.618+salt*61.3;
      vec3 n=vec3(hashCut(f+.1),hashCut(f+3.7),hashCut(f+7.9))*2.-1.;
      n.y*=1.-.86*flatness;
      n=normalize(n+vec3(1e-3));
      float d=(.29+.17*hashCut(f+5.3))*(1.+.42*flatness*(abs(n.x*n.z)*2.));
      q-=n*max(0.,dot(q,n)-d);
    }
    // The torn skin of the break, in metres, equal on both sides of an edge.
    vec3 h=floor(p*16.+.5)*.37+salt*17.;
    vec3 rough=vec3(hashCut(h.x+h.y*7.1+h.z*3.3),hashCut(h.x*5.7+h.y+h.z*9.1),hashCut(h.x*2.9+h.y*4.7+h.z))-.5;
    return q+rough*vec3(.05,.05*(1.-.6*flatness),.05);
  }
