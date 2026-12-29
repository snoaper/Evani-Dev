varying vec3 vAt;
  void main(){
    float u=abs(vAt.x);
    float bed=1.-smoothstep(.84,1.3,u);
    // The sides of the shoe cut deepest.
    float cut=vAt.y*(1.-smoothstep(.98,1.24,u))*(.62+.38*smoothstep(.45,.95,u));
    gl_FragColor=vec4(bed,cut,0.,vAt.z);
  }
