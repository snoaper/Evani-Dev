// 0 intact, 1 shattered, 2 burnt through. This is the lotCode wall seed.
// The street planner, shop glazing and distant wall use the same address.
export function bayDamage(id,wall,bay){
 const seed=(id*37+wall*11)%1024
 const value=(seed*37+bay*53+19)%211
 return value<9?2:value<36?1:0
}

export const fireStains=`
 if(powerAddress<32768.&&mod(floor(powerAddress*.25),2.)<.5&&cell.y<3.){
   float damage=mod(floor(powerAddress*.125)*37.+cell.x*53.+19.,211.);
   if(damage<36.&&cell.y<.5){
     glassEmission=0.;
     diffuseColor.rgb*=1.-pane*(.41+.36*randomCell);
   }
   if(damage<9.){
     // Rising carbon streaks narrow as they reach the floor above.
     float span=abs(bay.x-.5+.105*(weathered-.5)+.07*(runoff-.5));
     float plume=1.-smoothstep(.07,.53,span+.103*masonry.y+.173*(chalk.r-.6));
     plume*=1.-smoothstep(1.03,2.77,masonry.y+.46*(runoff-.5));
     diffuseColor.rgb*=mix(vec3(1.),vec3(.11,.091,.077)*(.61+weathered),clamp(plume*1.28,0.,1.));
     glassEmission*=1.-plume;
   }
 }
`

// A dark view into the shop replaces the reflection in missing glass.
// Individual triangles at the edge catch light from across the street.
export const damagedGlass=`
 if(streetRoom.b<-.5){
   vec2 offset=paneUV-vec2(.31+.39*veilHash(key),.32+.34*veilHash(key+1.));
   float a=atan(offset.y,offset.x)*2.54648;
   float shard=floor(a),t=fract(a);
   float burn=step(1.5,-streetRoom.b);
   float jagged=mix(veilHash(shard+key),veilHash(shard+key+1.),t);
   float edgeDistance=length(offset)-(.211+.205*burn+.213*jagged+.021*(dust.r-.5));
   float px=max(.003,max(footprint.x,footprint.y)*.45);
   float glint=1.-smoothstep(.002,.003+px,abs(edgeDistance));
   float crack=1.-smoothstep(.0,.004+px*.57,min(t,1.-t)*length(offset)*.355);
   crack*=smoothstep(.0,.017,edgeDistance)*(1.-smoothstep(.04,.31,edgeDistance));
   float hole=1.-smoothstep(-px,px,edgeDistance);
   vec3 shell=mix(paneResult,vec3(.012,.012,.013)*(.7+dust.x),burn*.63);
   vec3 interior=mix(back*.023,vec3(.004,.003,.003),burn*.88);
   paneResult=mix(shell,interior,hole)+vec3(.364,.495,.518)*max(glint,crack)*(.28+.63*jagged);
 }
`
