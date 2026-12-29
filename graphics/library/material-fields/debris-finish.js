// The glass faces and their bevel share one closed mesh. The first UV
// measures distance from the fracture, allowing a thin glint at any zoom.
function pane(shader){
 shader.vertexShader='varying float paneRim;\n'+shader.vertexShader.replace('#include <begin_vertex>',`#include <begin_vertex>
    paneRim=uv.y;`)
 shader.fragmentShader='varying float paneRim;\n'+shader.fragmentShader.replace('#include <opaque_fragment>',`
   float grazing=1.-clamp(dot(normal,normalize(vViewPosition)),0.,1.);
   float rim=1.-smoothstep(.0,max(.055,fwidth(paneRim)*.84),paneRim);
   float sheen=grazing*grazing*grazing;
   float light=min(1.,.11+dot(outgoingLight,vec3(.5,1.3,.28)));
   outgoingLight+=light*(vec3(.35,.68,.59)*rim+vec3(.29,.42,.49)*sheen);
   diffuseColor.a*=min(.94,.248+.586*rim+.44*sheen);
   #include <opaque_fragment>`)
}

// Local coordinates and face normals live on the fragment. As it tumbles
// or transfers into a street batch the mortar and grain stay in place.
export function fragmentFinish(material,type,photos,settled=false){
 if(type==='glass'){
   material.transparent=true
   material.depthWrite=false
   material.customProgramCacheKey=()=> 'fractured glass'
   material.onBeforeCompile=pane
   return
 }
 const kind=type==='timber'?2:type==='brick'?1:type==='plaster'||type==='slab'?3:0
 material.customProgramCacheKey=()=> 'fracture surfaces'
 material.onBeforeCompile=shader=>{
   shader.uniforms.aggregate={value:photos.rubble_Diffuse}
   shader.uniforms.pitting={value:photos.skyline_stucco_Diffuse}
   shader.uniforms.fragmentType={value:kind}
   shader.uniforms.fragmentRest={value:+settled}
   shader.vertexShader='varying vec3 fragLocal,fragSide;varying float fragSeed;\n'+shader.vertexShader.replace('#include <begin_vertex>',`#include <begin_vertex>
     vec3 dimensions=vec3(length(instanceMatrix[0].xyz),length(instanceMatrix[1].xyz),length(instanceMatrix[2].xyz));
     fragLocal=position*dimensions;
     fragSide=abs(normal);
     fragSeed=fract(dot(instanceColor,vec3(19.73,37.18,49.29))+dot(dimensions,vec3(3.1,7.19,1.87)));`)
   shader.fragmentShader='varying vec3 fragLocal,fragSide;varying float fragSeed;uniform sampler2D aggregate,pitting;uniform float fragmentType,fragmentRest;\n'+shader.fragmentShader.replace('#include <map_fragment>',`
     vec3 facet=fragSide;
     vec2 cut=facet.y>max(facet.x,facet.z)?fragLocal.xz:facet.x>facet.z?fragLocal.zy:fragLocal.xy;
     vec2 local=cut+vec2(fragSeed,fract(fragSeed*21.78))*1.41;
     float dust=texture2D(pitting,local*3.51).r;
     vec3 gravel=texture2D(aggregate,local*1.17).rgb;
     float contrast=dot(gravel,vec3(.26,.64,.10));
     vec3 scan=texture2D(map,local*(fragmentType==2.?vec2(.71,2.77):vec2(.92))).rgb;
     float lightness=dot(scan,vec3(.26,.64,.10));
     vec3 shade=vec3(1.);
     if(fragmentType==2.){
       // Long growth lines follow the joist. A broken end exposes paler
       // fibres with a different scale and absorption across the grain.
       float line=local.y*379.+lightness*17.+dust*6.+1.2*sin(local.x*23.);
       float grain=(.095*sin(line)+.041*sin(line*2.83))*(1.-smoothstep(.48,2.7,fwidth(line)));
       float end=smoothstep(.42,.89,facet.x);
       vec3 timber=mix(vec3(.21,.124,.069),vec3(.66,.421,.238),end*.81+lightness*.17);
       timber*=.66+1.6*lightness+.37*dust+grain;
       shade=timber*mix(vec3(1.),vec3(3.4,4.36,5.19),fragmentRest);
     }else if(fragmentType==1.){
       // Uneven bedding mortar remains attached to some of the long faces.
       float bed=smoothstep(.809,.94,facet.y)*smoothstep(.09,.43,.68*dust+contrast-fragSeed*.37);
       float fracture=1.-smoothstep(.66,.962,max(facet.x,max(facet.y,facet.z)));
       vec3 clay=mix(vec3(.242,.094,.053),vec3(.392,.204,.132),fracture);
       shade=mix(clay,vec3(.453,.502,.536),bed*.84)*(.617+.77*dust+.76*contrast+.496*lightness);
       shade*=mix(vec3(1.),vec3(1.58,2.83,3.8),fragmentRest);
     }else{
       vec3 limestone=vec3(.278,.244,.203)*(.491+.875*dust+.68*contrast)+gravel*.31;
       float skim=fragmentType==3.?.51+.31*facet.y:smoothstep(.743,.969,facet.y)*smoothstep(.14,.46,dust+.23*fragSeed);
       shade=mix(limestone,vec3(.522,.482,.398)*(.68+.57*lightness+.47*dust),skim);
       shade=mix(shade,vec3(.53+.81*contrast+.47*dust+.23*lightness),fragmentRest);
     }
     float top=(vNormal*mat3(viewMatrix)).y;
     diffuseColor.rgb*=shade*(.673+.35*smoothstep(-.46,.86,top));`)
 }
}
