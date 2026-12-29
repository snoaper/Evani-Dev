attribute vec4 run;
  attribute vec2 load;
  uniform vec4 frame;
  varying vec3 vAt;
  varying vec4 vRun;
  void main(){
    vec2 d=run.zw-run.xy;
    float len=max(.001,length(d));
    d/=len;
    #ifdef STREETS
      float grow=load.x+5.;
      vec2 p=mix(run.xy-d*grow,run.zw+d*grow,position.y)+vec2(d.y,-d.x)*position.x*grow;
      vAt=vec3(p,load.x);vRun=run;
    #else
      vec2 p=mix(run.xy,run.zw,position.y)+vec2(d.y,-d.x)*position.x*(load.x+.17);
      vAt=vec3(position.x*(load.x+.17)/load.x,load.y,fract(atan(d.y,d.x)/3.14159265+1.));
    #endif
    gl_Position=vec4((p-frame.xy)*frame.z*2.-1.,0.,1.);
  }
