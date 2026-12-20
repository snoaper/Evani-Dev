// Stable hooks for authored material layers. Each stage is specialized
// before translation to WGSL. The depth stage shares the position hooks.
const vertex=`
#include <common>
void main() {
 #include <uv_vertex>
 #include <color_vertex>
 #include <beginnormal_vertex>
 #include <view_normal>
 #include <begin_vertex>
 #include <deform_vertex>
 #include <project_vertex>
 #include <view_vertex>
}
`

const start=`
#include <common>
void main() {
 #include <clipping_planes_fragment>
 vec4 diffuseColor=vec4(diffuse,opacity);
 vec3 totalEmissiveRadiance=emissive;
 #include <map_fragment>
 #include <color_fragment>
 #include <alphatest_fragment>
`
const finish=`
 #include <opaque_fragment>
 #include <tonemapping_fragment>
 #include <colorspace_fragment>
 #include <fog_fragment>
}
`
const lit=`
 #include <roughnessmap_fragment>
 #include <metalnessmap_fragment>
 #include <normal_fragment_begin>
 #include <normal_fragment_maps>
 #include <emissivemap_fragment>
 #include <lights_physical_fragment>
 #include <lights_fragment_begin>
 #include <lights_fragment_end>
 #include <aomap_fragment>
 vec3 outgoingLight=reflectedLight.directDiffuse+reflectedLight.directSpecular+reflectedLight.indirectDiffuse+reflectedLight.indirectSpecular+totalEmissiveRadiance;
`
const basic=start+'vec3 outgoingLight=diffuseColor.rgb;'+finish
const shader=fragmentShader=>({vertexShader:vertex,fragmentShader})
export const ShaderLib={
 standard:shader(start+lit+finish),physical:shader(start+lit+finish),
 lambert:shader(start+lit.replace('lights_physical_fragment','lights_lambert_fragment')+finish),
 basic:shader(basic),points:shader(basic),sprite:shader(basic),
 depth:shader(start+'\n#include <depth_fragment>\n}\n')
}
export const ShaderChunk={
 lights_fragment_begin:`
 for(int l=0;l<int(evLightCounts.x);l++){
    LocalLight pointLight=evReadLamp(l);
    getPointLightInfo( pointLight, geometryPosition, directLight );
    RE_Direct( directLight, normal, evEye, material, reflectedLight );
 }
 for(int l=0;l<int(evLightCounts.y);l++){
    LocalLight spotLight=evReadLamp(l+int(evLightCounts.x));
    getSpotLightInfo( spotLight, geometryPosition, directLight );
    RE_Direct( directLight, normal, evEye, material, reflectedLight );
 }
 `
}

// Layout in view.mjs. Only one copy of this block is uploaded per view.
// Both cascades sample the same depth atlas. Surface roughness selects the
// preintegrated GGX lobe from the light probe's roughness layers.
export const maxLamps=64
export const lightBlock=`
layout(set=0,binding=1,std140) uniform Lighting{
 mat4 evSun0;
 mat4 evSun1;
 mat4 evEnvironment;
 vec4 evShadow;
 vec4 evCascade;
 vec4 evLightCounts;
 vec4 evHemiAxis;
 vec4 evUpper;
 vec4 evLower;
 vec4 evDirs[8];
 vec4 evLamps[256];
 vec4 evProjection;
 vec4 evDimensions;
};
`
export const tilesBlock=`layout(set=0,binding=2,std430) readonly buffer TileIndex { uvec2 evMask[]; };`
export const localTiles=`
 uvec2 evTileBits=uvec2(0xffffffffu);
 if(evDimensions.w>.5){
  uvec2 evTile=uvec2(gl_FragCoord.xy)/16u;
  evTileBits=evMask[evTile.x+evTile.y*uint(evDimensions.z)];
  if(evDimensions.w>1.){
    uint evSlice=uint(clamp(64.+16.*log2(max(.001,-geometryPosition.z)),0.,255.));
    evTileBits&=evMask[uint(evDimensions.w)-1u+evSlice];
  }
 }
 int evPointCount=int(evLightCounts.x);
 int evLocalCount=evPointCount+int(evLightCounts.y);
 for(int evWord=0;evWord<2;evWord++){
  uint evSet=evTileBits[evWord];
  if(evLocalCount<=evWord*32)break;
  while(evSet!=0u){
   int evID=evWord*32+int(findLSB(evSet));
   evSet&=evSet-1u;
   if(evID>=evLocalCount)break;
   LocalLight evLamp=evReadLamp(evID);
   vec3 evDelta=evLamp.position-geometryPosition;
   if(evLamp.distance>0.&&dot(evDelta,evDelta)>=evLamp.distance*evLamp.distance)continue;
   if(evID>=evPointCount)getSpotLightInfo(evLamp,geometryPosition,directLight);
   else getPointLightInfo(evLamp,geometryPosition,directLight);
   if(directLight.visible)RE_Direct(directLight,normal,evEye,material,reflectedLight);
  }
 }
`
const lighting=`
uniform sampler2DShadow evAtlas;
uniform sampler2DArray evProbe;
struct Sun {vec3 direction;vec3 color;};
struct LocalLight {vec3 position;float distance;vec3 color;float decay;vec3 axis;float cone;float penumbra;};
struct Incident {vec3 direction;vec3 color;bool visible;};
struct Response {vec3 diffuse;vec3 f0;float rough;float clearcoat;float clearcoatRoughness;};
struct Radiance {vec3 directDiffuse;vec3 directSpecular;vec3 indirectDiffuse;vec3 indirectSpecular;};
LocalLight evReadLamp(int i){
 vec4 p=evLamps[4*i],c=evLamps[4*i+1],a=evLamps[4*i+2];
 return LocalLight(p.xyz,p.w,c.xyz,c.w,a.xyz,a.w,evLamps[4*i+3].x);
}
void getPointLightInfo(LocalLight lamp,vec3 p,out Incident ray){
 vec3 l=lamp.position-p;
 float d2=max(dot(l,l),.000001);
 float fall=1./max(pow(d2,.5*lamp.decay),.01);
 if(lamp.distance>0.){
   float edge=d2/(lamp.distance*lamp.distance);
   float cutoff=clamp(1.-edge*edge,0.,1.);
   fall*=cutoff*cutoff;
 }
 ray.direction=l*inversesqrt(d2);ray.color=lamp.color*fall;ray.visible=fall>0.;
}
void getSpotLightInfo(LocalLight lamp,vec3 p,out Incident ray){
 getPointLightInfo(lamp,p,ray);
 float attenuation=smoothstep(lamp.cone,max(lamp.penumbra,lamp.cone+.00001),dot(lamp.axis,ray.direction));
 ray.color*=attenuation;ray.visible=attenuation>0.&&ray.visible;
}
vec3 evFresnel(vec3 r,float angle){
 float q=1.-clamp(angle,0.,1.);
 return r+(vec3(1.)-r)*(q*q*q*q*q);
}
vec3 evGGX(float rough,vec3 f,vec3 n,vec3 v,vec3 l,float nl){
 vec3 h=normalize(v+l);
 float nv=max(abs(dot(n,v)),.0001),nh=max(dot(n,h),0.);
 float r=rough*rough,a=r*r;
 float d=(nh*nh)*(a-1.)+1.;
 float distribution=a/(3.14159265*d*d);
 float ggxV=nl*sqrt(nv*nv*(1.-a)+a),ggxL=nv*sqrt(nl*nl*(1.-a)+a);
 return evFresnel(f,dot(v,h))*distribution*(.5/max(ggxV+ggxL,.00001));
}
void RE_Direct(Incident light,vec3 n,vec3 eyeDir,Response skin,inout Radiance result){
 float nl=max(0.,dot(n,light.direction));
 if(nl<=0.)return;
 vec3 lx=light.color*nl;
 result.directDiffuse+=lx*skin.diffuse*.318309886;
 #ifndef EV_LAMBERT
 vec3 spec=evGGX(skin.rough,skin.f0,n,eyeDir,light.direction,nl);
 #ifdef USE_CLEARCOAT
 spec+=evGGX(skin.clearcoatRoughness,vec3(.04),n,eyeDir,light.direction,nl)*skin.clearcoat;
 #endif
 result.directSpecular+=spec*lx;
 #endif
}
float evShadowTile(vec3 p,float tile){
 if(p.z<=0.||p.z>=1.||p.x<tile||p.x>tile+evCascade.x||p.y<0.||p.y>1.)return 1.;
 vec2 size=evCascade.yz*evShadow.z;
 float z=p.z+evShadow.x;
 vec2 a=vec2(.293,.927)*size,b=vec2(-.87,.366)*size;
 return .2*(texture(evAtlas,vec3(p.xy,z))+texture(evAtlas,vec3(p.xy+a,z))+texture(evAtlas,vec3(p.xy-a,z))+texture(evAtlas,vec3(p.xy+b,z))+texture(evAtlas,vec3(p.xy-b,z)));
}
float evVisibility(vec3 p,vec3 n){
 if(evShadow.w<=0.||evReceives<.5)return 1.;
 vec4 world=vec4(p+evShadow.y*n,1.);
 vec4 q=evSun0*world;
 vec3 st=q.xyz/q.w;
 float k=evShadowTile(st,0.);
 if(evCascade.x<.75){
  float fade=smoothstep(.86,1.,max(abs(st.x*4.-1.),abs(st.y*2.-1.)));
  if(fade>0.){
   vec4 farUV=evSun1*world;
   k=mix(k,evShadowTile(farUV.xyz/farUV.w,.5),fade);
  }
 }
 return mix(1.,k,evShadow.w);
}
vec3 evSky(vec3 viewDirection,float lod){
 vec3 d=mat3(evEnvironment)*viewDirection;
 vec2 uv=vec2(atan(d.z,d.x)*.159154943+.5,asin(clamp(d.y,-1.,1.))*.318309886+.5);
 vec3 a=textureLod(evProbe,vec3(uv,floor(lod)),0.).rgb;
 vec3 b=textureLod(evProbe,vec3(uv,ceil(lod)),0.).rgb;
 return mix(a,b,fract(lod))*(evUpper.w*envMapIntensity);
}
vec3 evAmbientSpec(vec3 f,float r,float nv){
 vec4 a=vec4(1.,.0425,1.04,-.04)+vec4(-1.,-.0275,-.572,.022)*r;
 float b=min(a.x*a.x,exp2(-9.28*nv))*a.x+a.y;
 vec2 pair=vec2(-1.04,1.04)*b+a.zw;
 return f*pair.x+vec3(pair.y);
}
`
const response=`
 vec3 evVariance=max(abs(dFdx(vNormal)),abs(dFdy(vNormal)));
 float geometryRoughness=max(evVariance.x,max(evVariance.y,evVariance.z));
 Response material;
 material.diffuse=diffuseColor.rgb*(1.-metalnessFactor);
 material.f0=mix(evSpecular,diffuseColor.rgb,metalnessFactor);
 material.rough=clamp(max(.0525,roughnessFactor)+geometryRoughness,.0525,1.);
 material.clearcoat=evCoat.x;material.clearcoatRoughness=max(.0525,evCoat.y);
`
const beforeLights=`
 vec3 evEye=normalize(vViewPosition);
 vec3 geometryPosition=-vViewPosition;
 Radiance reflectedLight=Radiance(vec3(0.),vec3(0.),vec3(0.),vec3(0.));
 Incident directLight;
 Sun directionalLights[4];
 for(int i=0;i<4;i++){
   directionalLights[i]=Sun(evDirs[i*2].xyz,evDirs[i*2+1].xyz);
   if(i>=int(evLightCounts.z))break;
   vec3 intensity=directionalLights[i].color;
   if(i==0)intensity*=evVisibility(geometryPosition,normal);
   directLight=Incident(directionalLights[i].direction,intensity,true);
   RE_Direct(directLight,normal,evEye,material,reflectedLight);
 }
 if(evLightCounts.w>.5&&evLightCounts.z>1.)directionalLights[0]=directionalLights[1];
`
const ambient=`
 float evNV=clamp(dot(normal,evEye),0.,1.);
 vec3 evDome=mix(evLower.rgb,evUpper.rgb,clamp(.5+.5*dot(normal,evHemiAxis.xyz),0.,1.))*.318309886;
 vec3 evDiffuse=evSky(normal,8.);
 vec3 evReflection=normalize(mix(reflect(-evEye,normal),normal,material.rough*material.rough));
 vec3 evLobe=evSky(evReflection,material.rough*7.);
 vec3 evSpec=evAmbientSpec(material.f0,material.rough,evNV);
 float evLoss=clamp(1.-max(evSpec.x,max(evSpec.y,evSpec.z)),0.,1.);
 reflectedLight.indirectDiffuse=(evDome+evDiffuse*evLoss)*material.diffuse;
 #ifndef EV_LAMBERT
 reflectedLight.indirectSpecular=evLobe*evSpec;
 #ifdef USE_CLEARCOAT
 reflectedLight.indirectSpecular+=material.clearcoat*evSky(reflect(-evEye,normal),material.clearcoatRoughness*7.)*evAmbientSpec(vec3(.04),material.clearcoatRoughness,evNV);
 #endif
 #endif
`
export const toneCurve=`
vec3 evTone(vec3 rgb){
 // ACES input primaries, fitted film response and display primaries.
 mat3 a=mat3(.59719,.076,.0284,.35458,.90834,.13383,.04823,.01566,.83777);
 mat3 b=mat3(1.60475,-.10208,-.00327,-.53108,1.10813,-.07276,-.07367,-.00605,1.07602);
 vec3 x=a*(rgb*(toneMappingExposure/.6));
 return clamp(b*((x*(x+.0245786)-.000090537)/(x*(.983729*x+.432951)+.238081)),0.,1.);
}
vec3 evEncode(vec3 v){
 return mix(1.055*pow(max(v,vec3(0.)),vec3(1./2.4))-.055,12.92*v,lessThanEqual(v,vec3(.0031308)));
}
`


// Source generation is outside the frame loop. Only the material's declared
// features become shader parameters. Authored layer hooks run once per key.
const normalMapping=`
 {
  vec3 evD1=dFdx(-vViewPosition),evD2=dFdy(-vViewPosition);
  vec2 evT1=dFdx(vMapUv),evT2=dFdy(vMapUv);
  vec3 evX=cross(evD2,normal),evY=cross(normal,evD1);
  vec3 evS=evX*evT1.x+evY*evT2.x,evT=evX*evT1.y+evY*evT2.y;
  float evScale=inversesqrt(max(1.e-20,max(dot(evS,evS),dot(evT,evT))));
  vec3 evBump=texture(normalMap,vMapUv).xyz*2.-1.;
  evBump.xy*=normalScale;
  normal=normalize(normal*evBump.z+evScale*(evS*evBump.x+evT*evBump.y));
 }
`
const viewNormal=`
 vec3 transformedNormal=objectNormal;
 #ifdef EV_SKIN
  mat4 evPose=evBindInv*(evBones[int(skinIndex.x)]*skinWeight.x+evBones[int(skinIndex.y)]*skinWeight.y+evBones[int(skinIndex.z)]*skinWeight.z+evBones[int(skinIndex.w)]*skinWeight.w)*evBind;
  transformedNormal=mat3(evPose)*transformedNormal;
 #endif
 #ifdef USE_INSTANCING
  mat3 evA=mat3(instanceMatrix);
  vec3 evLen=vec3(dot(evA[0],evA[0]),dot(evA[1],evA[1]),dot(evA[2],evA[2]));
  transformedNormal=evA*(transformedNormal/max(evLen,vec3(1.e-18)));
 #endif
 transformedNormal=normalMatrix*transformedNormal;
 #ifdef EV_BACK
  transformedNormal=-transformedNormal;
 #endif
 vNormal=normalize(transformedNormal);
`
const project=`
 vec4 mvPosition=vec4(transformed,1.);
 #ifdef USE_INSTANCING
  mvPosition=instanceMatrix*mvPosition;
 #endif
 mvPosition=modelViewMatrix*mvPosition;
 gl_Position=projectionMatrix*mvPosition;
`
const sprite=`
 vec4 mvPosition=modelViewMatrix[3];
 vec2 evSize=vec2(length(modelMatrix[0].xyz),length(modelMatrix[1].xyz));
 vec2 evXY=evSize*(position.xy+vec2(.5)-evCenter);
 float evC=cos(evRotation),evS=sin(evRotation);
 mvPosition.xy+=mat2(evC,evS,-evS,evC)*evXY;
 gl_Position=projectionMatrix*mvPosition;
`
const colorVertex=`
 vColor=vec4(1.);
 #ifdef USE_COLOR
  vColor*=color;
 #endif
 #ifdef USE_INSTANCING_COLOR
  vColor.rgb*=instanceColor;
 #endif
`
function expand(s,chunks){
 return s.replace(/#include\s*<([a-z0-9_]+)>/gi,(_,key)=>{
  if(!(key in chunks))throw Error('Missing material layer '+key)
  return '\n'+chunks[key]+'\n'
 })
}
function kind(m){
 return m.isShaderMaterial?'custom':m.isMeshDepthMaterial?'depth':m.isMeshPhysicalMaterial?'physical':
  m.isMeshStandardMaterial?'standard':m.isMeshLambertMaterial?'lambert':m.isSpriteMaterial?'sprite':m.isPointsMaterial?'points':'basic'
}
export function specialize(m,o,g,settings,renderer){
 const mode=kind(m),lit=['standard','physical','lambert'].includes(mode),custom=mode==='custom'
 const s={...(custom?m:ShaderLib[mode]),uniforms:custom?m.uniforms:{},defines:{...m.defines}}
 m.onBeforeCompile(s,renderer)
 const flags=s.defines
 // Plain opaque depth needs no colour, normal, UV, or surface bindings.
 // Keep authored deformation, alpha and skeletal paths in the full stage.
 if(settings.depthOnly&&mode==='depth'&&!m.alphaTest&&!m.alphaMap&&!o.isSkinnedMesh&&!o.morphTargetInfluences&&
   s.vertexShader===ShaderLib.depth.vertexShader&&s.fragmentShader===ShaderLib.depth.fragmentShader){
  const vertex='void main(){gl_Position=projectionMatrix*(modelViewMatrix*('+
   (o.isInstancedMesh?'instanceMatrix*':'')+'vec4(position,1.)));}'
  return {vs:vertex,fs:'void main(){}',flags,lit:false,points:false,uniforms:s.uniforms,mode}
 }
 if(o.isInstancedMesh)flags.USE_INSTANCING=1
 if(o.instanceColor)flags.USE_INSTANCING_COLOR=1
 if(m.vertexColors&&g.attributes.color)flags.USE_COLOR=1
 if(o.isSkinnedMesh)flags.EV_SKIN=1
 const morph=Math.min(4,g.morphAttributes?.position?.length||0,o.morphTargetInfluences?.length||0)
 if(morph&&!g.morphTargetsRelative)flags.EV_ABSOLUTE_POSES=morph
 if(settings.back)flags.EV_BACK=1
 if(settings.fog&&m.fog)flags.USE_FOG=1
 if(m.clearcoat>0)flags.USE_CLEARCOAT=1
 if(mode==='lambert')flags.EV_LAMBERT=1
 flags.NUM_DIR_LIGHTS=lit?4:0
 if(lit&&settings.tiled)flags.EV_TILED=1
 const display=settings.screen,points=!!o.isPoints
 const chunks={
  common:'',
  uv_vertex:'vUv=uv; vMapUv=(mapTransform*vec3(uv,1.)).xy;',
  color_vertex:colorVertex,
  beginnormal_vertex:'vec3 objectNormal=normal;',
  view_normal:viewNormal,
  begin_vertex:'vec3 transformed=position;',
  deform_vertex:(morph&&g.morphTargetsRelative?Array.from({length:morph},(_,i)=>
   'transformed+=evMorph'+i+'*evWeights['+i+'];').join('\n'):'')+(o.isSkinnedMesh?'\ntransformed=(evPose*vec4(transformed,1.)).xyz;':''),
  project_vertex:o.isSprite?sprite:project,
  view_vertex:'vViewPosition=-mvPosition.xyz; vFogDepth=-mvPosition.z;'+(points?'gl_PointSize=evPoint.x*mix(1.,evViewport.y*.5/max(.001,vFogDepth),evPoint.y);':''),
  clipping_planes_fragment:settings.clip?'if(dot(vec4(-vViewPosition,1.),evClip)<0.)discard;':'',
  map_fragment:m.map?'diffuseColor*=texture(map,'+(points?'gl_PointCoord':'vMapUv')+');':'',
  color_fragment:'diffuseColor*=vColor;',
  alphatest_fragment:(m.alphaMap?'diffuseColor.a*=texture(alphaMap,vMapUv).g;':'')+(m.alphaTest>0?'if(diffuseColor.a<alphaTest)discard;':''),
  roughnessmap_fragment:'float roughnessFactor=roughness'+(m.roughnessMap?'*texture(roughnessMap,vMapUv).g':'')+';',
  metalnessmap_fragment:'float metalnessFactor=metalness'+(m.metalnessMap?'*texture(metalnessMap,vMapUv).b':'')+';',
  normal_fragment_begin:
   'float faceDirection=gl_FrontFacing?1.:-1.;vec3 normal='+
   (m.flatShading?'normalize(cross(dFdx(vViewPosition),dFdy(vViewPosition)))':'normalize(vNormal)'+(m.side===2?'*faceDirection':''))+'; vec3 nonPerturbedNormal=normal;',
  normal_fragment_maps:m.normalMap?normalMapping:'',
  emissivemap_fragment:m.emissiveMap?'totalEmissiveRadiance*=texture(emissiveMap,vMapUv).rgb;':'',
  lights_physical_fragment:response,lights_lambert_fragment:response,
  lights_fragment_begin:beforeLights+(settings.tiled?localTiles:ShaderChunk.lights_fragment_begin),
  lights_fragment_end:ambient,
  aomap_fragment:m.aoMap?'reflectedLight.indirectDiffuse*=mix(1.,texture(aoMap,vMapUv).r,aoMapIntensity);':'',
  opaque_fragment:'gl_FragColor=vec4(outgoingLight,'+(m.transparent?'diffuseColor.a':'1.')+');',
  depth_fragment:settings.depthOnly?'':'gl_FragColor=vec4(vec3(gl_FragCoord.z),1.);',
  tonemapping_fragment:display&&settings.tone&&m.toneMapped?'gl_FragColor.rgb=evTone(gl_FragColor.rgb);':'',
  colorspace_fragment:display?'gl_FragColor.rgb=evEncode(gl_FragColor.rgb);':'',
  fog_fragment:flags.USE_FOG?'gl_FragColor.rgb=mix(gl_FragColor.rgb,fogColor,1.-exp(-fogDensity*fogDensity*vFogDepth*vFogDepth));':''
 }
 const vary=custom?'':'varying vec3 vNormal,vViewPosition;varying vec2 vMapUv,vUv;varying vec4 vColor;varying float vFogDepth;\n'
 const vs=vary+expand(s.vertexShader,chunks)
 let fs=vary+(lit?lighting:'')+expand(s.fragmentShader,chunks)
 if(/\bluminance\s*\(/.test(fs)&&!/(?:float|vec[234])\s+luminance\s*\(/.test(fs))
  fs='float luminance(vec3 rgb){return dot(rgb,vec3(.2126,.7152,.0722));}\n'+fs
 for(const name of ['inverseTransformDirection','transformDirectionByInverseViewMatrix']){
  if(fs.includes(name+'('))fs='vec3 '+name+'(vec3 d,mat4 v){return normalize(d*mat3(v));}\n'+fs
 }
 if(display&&/\bev(Tone|Encode)\(/.test(fs))fs=toneCurve+fs
 return {vs,fs,flags,lit,points,uniforms:s.uniforms,mode}
}
