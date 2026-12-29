if(monGlass>.5){
    float square=clamp(dot(normal,geometryViewDir),0.,1.),mirror=.10+.90*pow(1.-square,5.),open=1.;
    vec3 back=inverseTransformDirection(reflect(-geometryViewDir,normal),viewMatrix);
    vec3 court=acrossCourt(monWorld,back,.02+.03*parisWet,irradiance+iblIrradiance,sunPower(),sunWay(),open);
    #ifdef USE_ENVMAP
      vec3 dome=min(radiance/max(.001,envMapIntensity),vec3(2.6));
    #else
      vec3 dome=vec3(.4);
    #endif
    dome*=mix(vec3(.80,.79,.78),vec3(.075,.112,.205),parisNight);
    dome=mix(dome,parisHaze*1.12,clamp(parisAir.x+parisAir.y+parisAir.z,0.,1.));
    vec3 seen=mix(court,dome,open),base=max(diffuseColor.rgb,vec3(.0005));
    vec3 fall=reflectedLight.directDiffuse/base,soft=reflectedLight.indirectDiffuse/base;
    float dusk=max(max(parisAir.x,parisNight),.6*parisAir.z);
    vec3 lamp=vec3(1.,.62,.30)*monLamp*(.55+3.4*dusk);
    vec3 inside=mix(monRoom*(soft*.10+fall*.03+lamp)+lamp*monShine,monCloth*(soft*.55+fall*.50+lamp*.42),monCover);
    totalEmissiveRadiance+=seen*mirror+inside*(1.-mirror);
    reflectedLight.indirectSpecular*=0.;
  }
  #include <aomap_fragment>
