float streetMask(vec3 d,float salt){
  float a=atan(d.z,d.x),e=d.y/(length(d.xz)+.001);
  float roofs=.29+.08*sin(a*5.+salt*9.)+.05*sin(a*13.+1.3)+.035*sign(sin(a*23.));
  float wall=.2+.07*sin(a*31.)*sin(e*26.);
  return e<0.?.17:mix(wall,1.,smoothstep(roofs-.03,roofs+.05,e));
}
