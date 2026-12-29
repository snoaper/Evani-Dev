// Optics shared by the rivers, the harbour and the pools. Every function works
// on a slope field the caller already has, so no water needs another texture.
export const waterOptics=`
 // Mean reflectance of a wind-roughened surface (after Bruneton et al. 2010).
 // About two percent looking straight down, never a perfect mirror far away.
 float waterFresnel(float facing,float sigma){
   return .02+.98*pow(1.-clamp(facing,0.,1.),5.*exp(-2.69*sigma))/(1.+22.7*pow(sigma,1.5));
 }
 // Waves smaller than a pixel cannot tilt its normal any more. Return them as
 // slope variation, so distant glitter widens instead of sparkling.
 float waterHidden(float pixel,float calm,float wind){
   return calm+wind*smoothstep(.03,1.7,pixel);
 }
 float waterRoughness(float sigma){return clamp(sqrt(1.414*sigma),.16,.62);}
 // Steep wave faces reflect the darker sky overhead, flat ones the horizon.
 vec3 waterSky(vec3 horizon,vec3 ray){
   return mix(horizon,horizon*vec3(.33,.50,.76),pow(clamp(abs(ray.y),0.,1.),.62));
 }
`
