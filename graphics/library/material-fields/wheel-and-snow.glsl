 vec3 cleanN=normal;
 float insignia=typeId==15.?1.:typeId==1.?.59:0.;
 serviceFinish(diffuseColor.rgb,roughnessFactor,metalnessFactor,normal,cleanN,P,
     localPlate,coord,edgeDistance,typeId,height,cover,fleetWet,fleetWear,insignia);
 if(assembly==2.){
   float sidewall=step(.343,hub)*(1.-smoothstep(.513,.546,hub));
   float roll=1.-smoothstep(.012,.103,fwidth(hub));
   float rings=sin(496.*hub+1.6*sin(113.*hub))*roll;
   diffuseColor.rgb*=1.+.118*sidewall*rings;
   roughnessFactor-=.09*sidewall*(.5+.5*rings);
 }
 // Snow rests on upward faces, leaving glass, running surfaces and
 // light covers clear. Only the original climate controller drives it.
 float top=clamp((cleanN*mat3(viewMatrix)).y,0.,1.);
 float dust=fleetIce*smoothstep(.47,.99,top)*cover*(1.-fleetWear);
 if(typeId>=6.&&typeId<=13.||assembly==2.)dust*=.091;
 diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.58,.615,.69),dust*.82);
 roughnessFactor=mix(roughnessFactor,.88,dust);
 metalnessFactor*=1.-dust;
