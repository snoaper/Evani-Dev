vec3 bentBy(float h,vec3 N,vec3 P){
    vec3 px=dFdx(P),py=dFdy(P),a=cross(py,N),b=cross(N,px);
    float det=dot(px,a);
    vec3 g=sign(det)*(dFdx(h)*a+dFdy(h)*b);
    return normalize(max(1.e-9,abs(det))*N-g);
  }
