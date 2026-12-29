 float sealed=step(utFinish.z,-.5)*(1.-.85*wear);
 vec3 lacquer=rawPaint*(.69+.38*grunge.r+.19*scales.b);
 lacquer+=vec3(.104,.11,.122)*edge*scuff*AO;
 float shellRough=utFinish.x+.094*grunge.g+.13*soil;
 float shellMetal=clamp(.853-.42*oxide-.341*soil+.18*edge-.62*wear,.049,.949);
 vec2 scoreSlope=vec2(0.);
 #ifdef WALKER_FIELD
   // Evaluate derivatives before the material branch. Only coated plates
   // need the texture fetches. The second sample follows the finer grain.
   vec2 panelUV=utUV*.59+utLocal.xz*.052+utLocal.y*vec2(.081,-.037);
   vec2 ddx=dFdx(panelUV),ddy=dFdy(panelUV);
   if(sealed>0.){
     vec4 marks=textureGrad(armourMap,panelUV,ddx,ddy);
     vec4 tooth=textureGrad(armourMap,2.77*panelUV+vec2(.38,.57),2.77*ddx,2.77*ddy);
     float grain=clamp(marks.a+.44*(tooth.a-.5),0.,1.);
     float ceramic=smoothstep(.22,.38,rawPaint.g);
     float bronze=smoothstep(.086,.192,rawPaint.r-rawPaint.b)*(1.-ceramic);
     float convex=clamp(curvature*1.52,0.,1.)*AO;
     float scoring=max(marks.b,.56*tooth.b);
     float abrasionField=scoring+.38*convex+.34*(grain-.5)+.19*wear;
     float bare=smoothstep(.19,.89,abrasionField);
     float dust=clamp(.77*(1.-AO)+.22*soil+.21*(.57-grain),0.,1.);
     float stained=smoothstep(.41,.82,oxide*.61+grain*.29+dust*.42);
     vec3 metalCore=mix(vec3(.167,.185,.204),vec3(.43,.462,.49),convex);
     metalCore=mix(metalCore,vec3(.39,.227,.098),bronze);
     vec3 primer=mix(metalCore,vec3(.061,.052,.059),ceramic);
     lacquer=rawPaint*(.665+.48*grain+.18*grunge.r);
     lacquer*=1.-dust*.57;
     lacquer=mix(lacquer,vec3(.118,.065,.033),stained*(.26+.32*ceramic));
     lacquer=mix(lacquer,primer,bare*(.78-.37*ceramic));
     lacquer+=vec3(.051,.042,.032)*dust*(1.-utWet)*(.24+.54*grain);
     float film=mix(.43,.83,bronze);
     shellMetal=mix(film,.93,bare)*(1.-.89*ceramic)*(1.-.56*dust);
     shellMetal*=1.-.57*wear;
     shellRough=.413+.19*(grain-.5)+.17*dust+.071*stained;
     shellRough+=.041*ceramic-.078*bronze-.095*bare;
     scoreSlope=((marks.rg-.502)+.48*(tooth.rg-.502))*(.55+.33*bare);
   }
 #endif
 alloy=mix(alloy,lacquer,sealed);
