#if NUM_SUN_LIGHTS > 0
    vec3 leafSun=sunLights[0].direction;
    float leafPass=clamp(vShelter.x+dot(vShelter.yzw,leafSun),0.,1.),leafClear=1.;
    #if defined(USE_SHADOWMAP)&&NUM_SUN_LIGHT_SHADOWS>0&&defined(SHADOWMAP_TYPE_PCF)
      int leafMap=vSunShadowWorldPosition.w<sunShadowCascade[0].y?0:1;
      if(receiveShadow&&vSunShadowWorldPosition.w<sunShadowCascade[1].y){
        vec3 leafSpot=(sunShadowMatrix[leafMap]*vec4(vSunShadowWorldPosition.xyz+inverseTransformDirection(leafSun,viewMatrix)*5.,1.)).xyz;
        if(all(greaterThan(leafSpot,vec3(0.)))&&all(lessThan(leafSpot,vec3(1.))))leafClear=texture(sunShadowMap[0],leafSpot);
      }
    #endif
    float leafAhead=max(0.,-dot(geometryViewDir,leafSun));
    leafAhead*=leafAhead*leafAhead;
    float leafBack=.12+.88*smoothstep(-.4,.75,-dot(normal,leafSun));
    reflectedLight.directDiffuse+=sunLights[0].color*leafGlow*(RECIPROCAL_PI*leafPass*leafClear*leafBack*(.45+1.5*leafAhead)*mix(.6,1.,leafOpen));
  #endif
