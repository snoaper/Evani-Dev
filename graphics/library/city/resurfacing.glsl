// GLSL ES 3 fragment helpers. Use with the streetScans array in asphalt.mjs.
// Call reliefUV with layer 1 or 3 and sample albedo from layer 0 or 2.
uniform highp sampler2DArray streetData;
uniform float enableRelief;
vec4 surfaceLayer(vec2 coord,float layer,vec2 dx,vec2 dy){
  return textureGrad(streetData,vec3(coord,layer),dx,dy);
}
vec3 scannedRGB(vec4 texel){
  return pow(max(texel.rgb,vec3(0.)),vec3(2.2));
}
float roadSeed(vec2 p){
  vec3 h=fract(vec3(p.xyx)*vec3(.1031,.103,.0973));
  h+=dot(h,h.yzx+33.33);
  return fract((h.x+h.y)*h.z);
}
// First intersection of the grazing eye ray and the scanned height.
vec2 reliefUV(vec2 uv,vec2 dx,vec2 dy,float layer,float relief,vec3 eye){
  if(relief<.00005||enableRelief<.5)return uv;
  vec2 shift=eye.xz*(relief/max(.216,abs(eye.y)));
  vec2 p=uv+shift*.52;
  float before=-1.,depth=0.,gap=0.;
  for(int i=0;i<8;i++){
    depth=1.-float(i)*.14285714;
    gap=surfaceLayer(p,layer,dx,dy).a-depth;
    if(gap>=0.)break;
    before=gap;
    p-=shift*.14285714;
  }
  return p+(.14285714*shift)*clamp(gap/max(.0001,gap-before),0.,1.);
}
// Cut repairs follow one lane. Outputs are patch mask, tar seal, variant.
vec3 resurfaced(vec2 meters,vec2 jitter,float aa){
  vec2 uv=meters/vec2(2.9,8.35);
  vec2 lot=floor(uv);
  float h=roadSeed(lot+vec2(.4,1.3));
  vec2 local=(fract(uv)-.5)*vec2(2.9,8.35);
  local+=vec2(.6,2.1)*(vec2(roadSeed(lot),h)-.5);
  float kind=roadSeed(lot+vec2(17.,29.));
  vec2 edge=abs(local+jitter*(kind>.4?.083:.34))-vec2(.34+.68*kind,.57+1.93*fract(h*9.67));
  float roundness=kind>.4?.06:.32;
  float sd=length(max(edge+roundness,0.))+min(max(edge.x,edge.y)+roundness,0.)-roundness;
  float exists=step(.64,h);
  float w=max(.00001,aa);
  return vec3(exists*(1.-smoothstep(-w,w,sd)),exists*(1.-smoothstep(.007,.026+w,abs(sd))),kind);
}
