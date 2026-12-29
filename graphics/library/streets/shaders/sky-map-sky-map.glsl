const float skyLow=-.035,skySpan=1.6057963;
 vec3 skyRay(vec2 uv){
   float a=(uv.x-.5)*6.2831853,e=skyLow+skySpan*uv.y*(.35+.65*uv.y),c=cos(e);
   return vec3(c*cos(a),sin(e),c*sin(a));
 }
 vec2 skyPoint(vec3 d){
   float e=clamp((asin(clamp(d.y,-1.,1.))-skyLow)/skySpan,0.,1.);
   return vec2(atan(d.z,d.x)*.15915494+.5,(sqrt(.1225+2.6*e)-.35)/1.3);
 }
