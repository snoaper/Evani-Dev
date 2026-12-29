import {cubeLight} from './cube-lights.mjs'
import {RGFormat} from './surfaces.mjs'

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
// ShaderLib and ShaderChunk are public extension points. Keep the full
// interface for authored layers, including hooks that read built-in locals.
const stockFragments=Object.fromEntries(Object.entries(ShaderLib).map(([k,s])=>[k,s.fragmentShader]))
const stockLocalLights=ShaderChunk.lights_fragment_begin

// Only the very same texture shares its UV channel, transform and sampler.
// Clones can share image data and still need distinct lookups.
export function sharedOrm(m){
 if(!m.roughnessMap||m.roughnessMap!==m.metalnessMap)return 0
 return m.aoMap===m.roughnessMap?2:1
}

// Two channel bits and one transform bit per map. Changes to scale, angle
// and offset update uniforms without baking their values into the key.
function uvBits(t){
 if(!t)return 0
 const n=t.channel
 const transform=!t.matrixAutoUpdate||t.rotation!==0||t.offset?.x!==0||t.offset.y!==0||t.repeat?.x!==1||t.repeat.y!==1
 // Returning to identity drops the matrix uniform. Clear a previous
 // transform before the caller can freeze the matrix for manual use.
 if(!transform){
  const e=t.matrix?.elements
  if(e&&(e[0]!==1||e[1]!==0||e[3]!==0||e[4]!==1||e[6]!==0||e[7]!==0))t.updateMatrix()
 }
 return (n===1||n===2||n===3?n:0)+(transform?4:0)
}
const signedTangent=(m,g)=>m.normalMapType!==1&&!m.flatShading&&g?.attributes?.tangent?.itemSize===4
export function uvKey(m,lit,g){
 // Signed-tangent materials expose both transforms even at identity. Their
 // authored uniforms must stay live across texture and matrix replacements.
 const fixed=lit&&m.normalMap&&signedTangent(m,g)
 const shared=(uvBits(m.map)|(fixed&&m.map?4:0))+8*uvBits(m.alphaMap)
 if(!lit||!m.normalMap&&!m.roughnessMap&&!m.metalnessMap&&!m.aoMap&&!m.emissiveMap)return shared
 const rough=uvBits(m.roughnessMap)
 return shared+64*(uvBits(m.normalMap)|(fixed?4:0))+512*rough+4096*(m.metalnessMap===m.roughnessMap?rough:uvBits(m.metalnessMap))+
  32768*(m.aoMap===m.roughnessMap?rough:uvBits(m.aoMap))+262144*uvBits(m.emissiveMap)
}
const channels=['uv','uv1','uv2','uv3']
const mapSlots=['map','alphaMap','normalMap','roughnessMap','metalnessMap','aoMap','emissiveMap']
function coordinates(m,lit,orm,points,key,tangent){
 const result={inputs:'',vary:'',vertex:'',matrices:{}},inputs=new Set(),outputs=new Set()
 for(let i=0;i<(lit?mapSlots.length:2);i++,key>>=3){
  const name=mapSlots[i]
  if(!m[name]||name==='map'&&points||name==='metalnessMap'&&orm||name==='aoMap'&&orm===2)continue
  const attr=channels[key&3]
  if(attr!=='uv'&&!inputs.has(attr)){
   inputs.add(attr)
   result.inputs+='attribute vec2 '+attr+';\n'
  }
  let expr=attr,vary='evST_'+attr
  if(key&4){
   const fixed=tangent&&(name==='normalMap'||name==='map')
   const matrix=fixed?name+'Transform':'evUV_'+name
   result.inputs+='uniform mat3 '+matrix+';\n'
   if(!fixed)result.matrices[matrix]=name
   expr='('+matrix+'*vec3('+attr+',1.)).xy'
   vary='evST_'+name
  }
  result[name]=vary
  if(outputs.has(vary))continue
  outputs.add(vary)
  result.vary+='varying vec2 '+vary+';\n'
  result.vertex+=vary+'='+expr+';\n'
 }
 return result
}

// Layout in view.mjs. Only one copy of this block is uploaded per view.
// Both cascades sample the same depth atlas. Surface roughness selects the
// preintegrated GGX lobe from the light probe's roughness layers.
export const maxLamps=64
// One primary plus three spare vec3 lanes per additional horizon. Four
// lanes hold the summed affine irradiance for any number of lights.
export const hemiLimit=1+Math.floor((maxLamps-4)/3)
const lightingFields=`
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
`
export const lightBlock=lightingFields+'};\n'
const projectionBlock=lightingFields+' mat4 evReplayProjection;\n};\n'
export const tilesBlock=`layout(set=0,binding=2,std430) readonly buffer TileIndex { uvec2 evMask[]; };`
// Both stock paths visit points before spots. Outside a finite radius the
// smooth cutoff is zero, so skip falloff and shading even without tile masks.
const shadeLamp=`   LocalLight evLamp=evReadLamp(evID);
   vec3 evDelta=evLamp.position-geometryPosition;
   if(evLamp.distance>0.&&dot(evDelta,evDelta)>=evLamp.distance*evLamp.distance)continue;
   if(evID>=evPointCount)getSpotLightInfo(evLamp,geometryPosition,directLight);
   else getPointLightInfo(evLamp,geometryPosition,directLight);
   if(directLight.visible)RE_Direct(directLight,normal,evEye,material,reflectedLight);`
const forwardLights=`
 int evPointCount=int(evLightCounts.x);
 int evLocalCount=evPointCount+int(evLightCounts.y);
 for(int evID=0;evID<evLocalCount;evID++){
${shadeLamp}
 }
`
export const localTiles=`
 uvec2 evTileBits=uvec2(0xffffffffu);
 if(evDimensions.w>.5){
  uvec2 evTile=uvec2(gl_FragCoord.xy)/16u;
  evTileBits=evMask[evTile.x]&evMask[uint(evDimensions.z)+evTile.y];
  if(evDimensions.w>1.&&any(notEqual(evTileBits,uvec2(0u)))){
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
${shadeLamp}
  }
 }
`
const lighting=`
struct LocalLight {vec3 position;float distance;vec3 color;float decay;vec3 axis;float cone;float penumbra;};
struct Incident {vec3 direction;vec3 color;bool visible;};
struct Response {vec3 diffuse;vec3 f0;float rough;float clearcoat;float clearcoatRoughness;};
struct Radiance {vec3 directDiffuse;vec3 directSpecular;vec3 indirectDiffuse;vec3 indirectSpecular;};`
const localLighting=`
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
`
const ggxLighting=`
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
`
const directLighting=`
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
`
const shadowLighting=`
uniform sampler2DShadow evAtlas;
// Clamp each bilinear footprint to this cascade, including at the seam.
// The atlas has one level. Explicit LOD also permits divergent PCF reads.
float evShadowTap(vec2 uv,vec2 span,float z){
 return textureLod(evAtlas,vec3(clamp(uv.x,span.x,span.y),uv.y,z),0.);
}
float evShadowTile(vec3 p,float tile){
 if(p.z<=0.||p.z>=1.||p.x<tile||p.x>tile+evCascade.x||p.y<0.||p.y>1.)return 1.;
 vec2 size=evCascade.yz*evShadow.z;
 float z=p.z+evShadow.x;
 vec2 a=vec2(.293,.927)*size,b=vec2(-.87,.366)*size;
 vec2 span=vec2(tile+.5*evCascade.y,tile+evCascade.x-.5*evCascade.y);
 return .2*(evShadowTap(p.xy,span,z)+evShadowTap(p.xy+a,span,z)+evShadowTap(p.xy-a,span,z)
           +evShadowTap(p.xy+b,span,z)+evShadowTap(p.xy-b,span,z));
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
`
const probeLighting=`
uniform sampler2DArray evProbe;
vec2 evSkyUV(vec3 viewDirection){
 vec3 d=mat3(evEnvironment)*viewDirection;
 return vec2(atan(d.z,d.x)*.159154943+.5,asin(clamp(d.y,-1.,1.))*.318309886+.5);
}
vec3 evSky(vec3 viewDirection,float lod){
 vec2 uv=evSkyUV(viewDirection);
 vec3 a=textureLod(evProbe,vec3(uv,floor(lod)),0.).rgb;
 vec3 b=textureLod(evProbe,vec3(uv,ceil(lod)),0.).rgb;
 return mix(a,b,fract(lod))*(evUpper.w*envMapIntensity);
}
`
const splitSum=`
vec2 evDFG(float r,float nv){
 vec4 a=vec4(1.,.0425,1.04,-.04)+vec4(-1.,-.0275,-.572,.022)*r;
 float b=min(a.x*a.x,exp2(-9.28*nv))*a.x+a.y;
 return vec2(-1.04,1.04)*b+a.zw;
}
`
const ambientSpec=`
vec3 evAmbientSpec(vec3 f,float r,float nv){
 vec2 pair=evDFG(r,nv);
 return f*pair.x+vec3(pair.y);
}
`
// Analytic sky/ground reflection. The squared mean of the two horizon
// distances integrates the GGX transition over the pixel, avoiding a hard
// moving line on polished surfaces. At roughness one it becomes diffuse.
const horizonCoverage=`float footprint=.25*dot(slope,slope),w=2.*a/(1.+a);
 float q=h*h+footprint+(1.-h*h)*w*w;
 float radius2=.5*(q+sqrt(max(0.,q*q-4.*h*h*footprint)));
 float sky=clamp(.5+.5*h*inversesqrt(max(1.e-8,radius2)),0.,1.);`
const singleHorizon=`
vec3 evHorizon(vec3 mirror,vec3 n,float r){
 float a=r*r;
 vec3 lobe=mix(mirror,n,a*a);
 float h=clamp(dot(lobe,evHemiAxis.xyz)*inversesqrt(max(1.e-10,dot(lobe,lobe))),-1.,1.);
 vec2 slope=vec2(dFdx(h),dFdy(h));
 ${horizonCoverage}
 return mix(evLower.rgb,evUpper.rgb,sky)*.318309886;
}
`
const hemiRow=4*(maxLamps-4)+3
const summedDome=`
vec3 evIrradiance(vec3 n){
 return (evLamps[${hemiRow}].yzw+n.x*evLamps[${hemiRow+4}].yzw+
         n.y*evLamps[${hemiRow+8}].yzw+n.z*evLamps[${hemiRow+12}].yzw)*.318309886;
}
`
// Differentiate the normalized lobe once, then project its derivatives
// onto each uniform axis. Above capacity use every light's first moment
// for reflections as well, so insertion order cannot select a subset.
const multiHorizon=`
float evHorizonWeight(vec3 axis,vec3 lobe,vec3 dx,vec3 dy,float a){
 float h=clamp(dot(lobe,axis),-1.,1.);
 vec2 slope=vec2(dot(dx,axis),dot(dy,axis));
 ${horizonCoverage}
 return sky;
}
vec3 evHorizon(vec3 mirror,vec3 n,float r){
 float a=r*r;
 vec3 lobe=mix(mirror,n,a*a);
 lobe*=inversesqrt(max(1.e-10,dot(lobe,lobe)));
 if(evHemiAxis.w>${hemiLimit}.)return evIrradiance(lobe);
 vec3 dx=dFdx(lobe),dy=dFdy(lobe);
 vec3 light=mix(evLower.rgb,evUpper.rgb,evHorizonWeight(evHemiAxis.xyz,lobe,dx,dy,a));
 for(int i=1;i<int(evHemiAxis.w);i++){
  int j=(i-1)*12+3;
  float weight=evHorizonWeight(evLamps[j].yzw,lobe,dx,dy,a);
  light+=mix(evLamps[j+8].yzw,evLamps[j+4].yzw,weight);
 }
 return light*.318309886;
}
`
const hemisphereScatter=`// Fdez-Agüera multiple scattering using the same fitted split sum as
// probe lighting. Summing the remaining bounces is a geometric series.
vec3 evHemiScatter(vec3 color,vec2 pair){
 vec3 f=clamp(color,vec3(0.),vec3(1.));
 vec3 average=(20.*f+1.)/21.;
 vec3 energy=(f*pair.x+pair.y)/(1.-average*(1.-pair.x-pair.y));
 return clamp(energy,vec3(0.),vec3(1.));
}
`
const response=`
 #define EV_PBR_RESPONSE
 vec3 evVariance=max(abs(dFdx(vNormal)),abs(dFdy(vNormal)));
 float geometryRoughness=max(evVariance.x,max(evVariance.y,evVariance.z));
 Response material;
 material.diffuse=diffuseColor.rgb*(1.-metalnessFactor);
 material.f0=mix(evSpecular,diffuseColor.rgb,metalnessFactor);
 material.rough=clamp(max(.0525,roughnessFactor)+geometryRoughness,.0525,1.);
`
const coatResponse='material.clearcoat=evCoat.x;material.clearcoatRoughness=max(.0525,evCoat.y);'
const beforeLights=`
 vec3 evEye=evLower.w>.5?vec3(0.,0.,1.):normalize(vViewPosition);
 vec3 geometryPosition=-vViewPosition;
 Radiance reflectedLight=Radiance(vec3(0.),vec3(0.),vec3(0.),vec3(0.));
 Incident directLight;
`
// The array is available to authored layers. Stock materials can consume
// each light in place and skip PCF when the light is behind the surface.
const unrolledSuns=Array.from({length:4},(_,i)=>`
 if(evLightCounts.z>${i}.){
  directLight=Incident(evDirs[${2*i}].xyz,evDirs[${2*i+1}].xyz,true);
  RE_Direct(directLight,normal,evEye,material,reflectedLight);
 }
`).join('')
const sunLights=shadows=>`
 for(int i=0;i<int(evLightCounts.z);i++){
   vec3 evDir=evDirs[i*2].xyz;
   ${shadows?'if(dot(normal,evDir)<=0.)continue;':''}
   vec3 intensity=evDirs[i*2+1].xyz;
   ${shadows?'if(i==0)intensity*=evVisibility(geometryPosition,normal);':''}
   directLight=Incident(evDir,intensity,true);
   RE_Direct(directLight,normal,evEye,material,reflectedLight);
 }
`
const authoredSuns=`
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
const dome=`
 vec3 evDome=mix(evLower.rgb,evUpper.rgb,clamp(.5+.5*dot(normal,evHemiAxis.xyz),0.,1.))*.318309886;
`
// Jimenez et al. 2016, multi-bounce visibility. Share the scalar
// polynomial across RGB channels and both reflected lobes.
const occlusion=(lookup,pbr)=>pbr?`
 {
  float v=clamp(mix(1.,${lookup},aoMapIntensity),0.,1.);
  float gain=((2.0404*v-4.7951)*v+2.7552)*v;
  float bias=((-.3324*v+.6417)*v+.6903)*v;
  reflectedLight.indirectDiffuse*=clamp(bias+gain*material.diffuse,v,1.);
  reflectedLight.indirectSpecular*=clamp(bias+gain*material.f0,v,1.);
 }
`:'reflectedLight.indirectDiffuse*=mix(1.,'+lookup+',aoMapIntensity);'
const hemisphere=`
 if(evHemiAxis.w>.5){
  float facing=clamp(dot(normal,evEye),0.,1.);
  vec3 mirror=reflect(-evEye,normal);
  vec2 pair=evDFG(material.rough,facing);
  vec3 dielectric=evHemiScatter(evSpecular,pair);
  #ifdef EV_PBR_RESPONSE
  vec3 gloss=mix(dielectric,evHemiScatter(diffuseColor.rgb,pair),metalnessFactor);
  #else
  // A layer providing its own Response may not define metalnessFactor.
  vec3 gloss=evHemiScatter(material.f0,pair);
  #endif
  vec3 skySpec=gloss*evHorizon(mirror,normal,material.rough);
  evDome*=1.-dielectric;
  #ifdef USE_CLEARCOAT
  float base=1.-material.clearcoat*evFresnel(vec3(.04),facing).x;
  evDome*=base;
  skySpec=skySpec*base+material.clearcoat*evHorizon(mirror,normal,material.clearcoatRoughness)*evAmbientSpec(vec3(.04),material.clearcoatRoughness,facing);
  #endif
  reflectedLight.indirectSpecular+=skySpec;
 }
`
// Layer 8 is already diffuse irradiance. Only the specular lobes
// interpolate between the prefiltered roughness layers.
const ambient=(reflection,glossyDome,cube)=>`
 float evNV=clamp(dot(normal,evEye),0.,1.);
 vec3 evDiffuse=${cube?'evSky(normal,8.)':'textureLod(evProbe,vec3(evSkyUV(normal),8.),0.).rgb*(evUpper.w*envMapIntensity)'};
 ${reflection?`
 vec3 evReflection=normalize(mix(reflect(-evEye,normal),normal,material.rough*material.rough));
 vec3 evLobe=evSky(evReflection,material.rough*7.);`:''}
 vec3 evSpec=evAmbientSpec(material.f0,material.rough,evNV);
 float evLoss=clamp(1.-max(evSpec.x,max(evSpec.y,evSpec.z)),0.,1.);
 reflectedLight.indirectDiffuse=(evDome+evDiffuse*evLoss)*material.diffuse;
 #ifndef EV_LAMBERT
 reflectedLight.indirectSpecular${glossyDome?'+=':'='}evLobe*evSpec;
 #ifdef USE_CLEARCOAT
 reflectedLight.indirectSpecular+=material.clearcoat*evSky(reflect(-evEye,normal),material.clearcoatRoughness*7.)*evAmbientSpec(vec3(.04),material.clearcoatRoughness,evNV);
 #endif
 #endif
`
function lightingSources(stock,flags,settings,pbr){
 const multi=settings.multiHemi,sunOnly=stock&&settings.sunOnly&&!multi
 const probe=!stock||settings.environment!==false
 const shadows=!stock||settings.shadows!==false
 // Authored layers retain the reflection locals even on Lambert. Only
 // physical and standard materials receive the glossy hemisphere.
 const glossy=pbr&&(!('EV_LAMBERT' in flags)||flags.EV_LAMBERT===false)
 const glossyDome=glossy&&!sunOnly
 const reflection=!stock||glossy
 const coat=!stock||'USE_CLEARCOAT' in flags
 const header=[
  stock?'':'struct Sun {vec3 direction;vec3 color;};\n',
  lighting,sunOnly?'':localLighting,reflection?ggxLighting:'',directLighting,
  shadows?shadowLighting:'',probe?(settings.cubeProbe?cubeLight(settings.cubeProbe):probeLighting):'',
  probe||glossyDome?splitSum:'',probe||(glossyDome&&coat)?ambientSpec:'',
  multi?summedDome:'',glossyDome?(multi?multiHorizon:singleHorizon)+hemisphereScatter:''
 ].join('')
 // One uniform count covers zero through four suns, including live
 // visibility changes. Probes and the first sun's PCF stay independent.
 const local=sunOnly?'':settings.tiled?localTiles:stock?forwardLights:ShaderChunk.lights_fragment_begin
 const begin=beforeLights+(sunOnly&&!shadows?unrolledSuns:stock?sunLights(shadows):authoredSuns)+local
 const sky=sunOnly?'vec3 evDome=vec3(0.);':multi?'vec3 evDome=evIrradiance(normal);':dome
 const end=sunOnly&&!probe?'':sky+(glossyDome?hemisphere:'')+
  (probe?ambient(reflection,glossyDome,settings.cubeProbe):'reflectedLight.indirectDiffuse=evDome*material.diffuse;')
 return {header,begin,end,physical:response+(coat?coatResponse:'')}
}
const acesCurve=`
vec3 evTone(vec3 rgb){
 // ACES input primaries, fitted film response and display primaries.
 mat3 a=mat3(.59719,.076,.0284,.35458,.90834,.13383,.04823,.01566,.83777);
 mat3 b=mat3(1.60475,-.10208,-.00327,-.53108,1.10813,-.07276,-.07367,-.00605,1.07602);
 vec3 x=a*(rgb*(toneMappingExposure/.6));
 return clamp(b*((x*(x+.0245786)-.000090537)/(x*(.983729*x+.432951)+.238081)),0.,1.);
}
`
const encodeCurve=`
vec3 evEncode(vec3 v){
 return mix(1.055*pow(max(v,vec3(0.)),vec3(1./2.4))-.055,12.92*v,lessThanEqual(v,vec3(.0031308)));
}
`
export const toneCurve=acesCurve+encodeCurve


// Source generation is outside the frame loop. Only the material's declared
// features become shader parameters. Authored layer hooks run once per key.
// The built-in surface and authored libraries use the same vertex layout.
// The compiler supplies uv and tangent. Declare only additional UV streams.
export function normalMapLayout(m,g){
 const channel=t=>{
  const c=t?.channel??0
  if(!Number.isSafeInteger(c)||c<0)throw RangeError('Invalid texture UV channel')
  return c?'uv'+c:'uv'
 }
 const color=channel(m.map),normal=channel(m.normalMap),object=m.normalMapType===1
 let attributes=''
 if(color!=='uv')attributes+='attribute vec2 '+color+';\n'
 if(normal!=='uv'&&normal!==color)attributes+='attribute vec2 '+normal+';\n'
 return {color,normal,attributes,object,packed:!object&&m.normalMap.format===RGFormat,
  tangent:signedTangent(m,g)}
}
function normalMapping(layout,side,uv,dy,explicit){
 const derivativeFrame=layout.tangent||layout.object?'':`
  vec3 evD1=dFdx(-vViewPosition),evD2=${dy}(-vViewPosition);
  vec2 evT1=dFdx(${uv}),evT2=${dy}(${uv});
  vec3 evX=cross(evD2,normal),evY=cross(normal,evD1);
  vec3 evS=evX*evT1.x+evY*evT2.x,evT=evX*evT1.y+evY*evT2.y;
  float evScale=inversesqrt(max(1.e-20,max(dot(evS,evS),dot(evT,evT))));
`
 const sample='vec3 evBump=texture(normalMap,'+uv+').xyz*2.-1.;'
 if(layout.object)return '{'+sample+'normal=normalize(normalMatrix*evBump)'+
  (side===2?'*faceDirection':side===1?'*(-1.)':'')+';}'
 const axes=layout.tangent?'normalize(vTangent)*evBump.x+normalize(vBitangent)*evBump.y':
  'evScale*(evS*evBump.x+evT*evBump.y)'
 // Explicit normalMapTransform layers receive a signed scale from the
 // draw writer. Stock derivative variants apply the side in the shader.
 const scale=explicit?'evBump.xy*=normalScale;'+(side===2?'evBump.xy*=faceDirection;':''):
  `evBump.xy*=${side===1?'-normalScale':side===2?'normalScale*(gl_FrontFacing?1.:-1.)':'normalScale'};`
 return '{'+derivativeFrame+sample+
  (layout.packed?'evBump.z=sqrt(clamp(1.-dot(evBump.xy,evBump.xy),0.,1.));':'')+
  scale+
  'normal=normalize(normal*evBump.z+'+axes+');}'
}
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
// Tangents are directions, not inverse-transformed surface normals. Keep
// the signed bitangent per vertex so mirrored UV seams interpolate correctly.
const viewTangent=`
 #ifdef EV_SKIN
  objectTangent=mat3(evPose)*objectTangent;
 #endif
 #ifdef USE_INSTANCING
  objectTangent=evA*objectTangent;
 #endif
 vTangent=normalize(mat3(modelViewMatrix)*objectTangent);
 vBitangent=normalize(cross(vNormal,vTangent)*tangent.w);
 #ifdef EV_BACK
  vBitangent=-vBitangent;
 #endif
`
const projection=matrix=>`
 vec4 mvPosition=vec4(transformed,1.);
 #ifdef USE_INSTANCING
  mvPosition=instanceMatrix*mvPosition;
 #endif
 mvPosition=modelViewMatrix*mvPosition;
 gl_Position=${matrix}*mvPosition;
`
const project=projection('projectionMatrix'),replayProject=projection('evReplayProjection')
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
// A batch can consume transforms as attributes only if the stock surface
// owns the entire interface. Authored chunks may read arbitrary draw data.
export function stockSurface(m){
 const k=kind(m),s=ShaderLib[k]
 return !!s&&s.vertexShader===vertex&&s.fragmentShader===stockFragments[k]&&ShaderChunk.lights_fragment_begin===stockLocalLights
}
// A kit can retain a library of authored material layers (including its
// deformation and alpha-tested depth variants). The library produces the
// same source pair as the built-in layers: reflection, WGSL translation,
// pipeline compilation and resource lifetimes remain the surface's job.
// Return null to use the standard layers for a material. Source transforms
// apply to both paths, once per variant, before reflection and cache lookup.
export function specialize(m,o,g,settings,renderer){
 const options=renderer?.options
 const source=options?.materialLayers?.(m,o,g,settings,renderer)
  ??standardLayers(m,o,g,settings,renderer)
 const transform=options?.transformShader
 if(!transform)return source
 return {...source,vs:transform(source.vs,'vertex',m),fs:transform(source.fs,'fragment',m)}
}
function standardLayers(m,o,g,settings,renderer){
 const mode=kind(m),pbr=mode==='standard'||mode==='physical',lit=pbr||mode==='lambert',custom=mode==='custom'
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
 const stock=!custom&&s.vertexShader===vertex&&s.fragmentShader===stockFragments[mode]&&ShaderChunk.lights_fragment_begin===stockLocalLights
 const shared=stock&&lit&&settings.sharedProjection
 const lights=lit||!stock?lightingSources(stock,flags,settings,pbr):{}
 const orm=stock&&!s.uniforms.roughnessMap&&!s.uniforms.metalnessMap&&!s.uniforms.aoMap?sharedOrm(m):0
 const mapped=!stock||m.map&&!points||m.alphaMap||lit&&(m.normalMap||m.roughnessMap||m.metalnessMap||m.emissiveMap||m.aoMap)
 const ownUV=stock&&mapped&&!mapSlots.some(name=>s.uniforms[name])
 const frame=lit&&m.normalMap?normalMapLayout(m,g):null
 const uvCode=ownUV&&uvKey(m,lit,g)
 const coords=uvCode?coordinates(m,lit,orm,points,uvCode,frame?.tangent):null
 // One identity UV can feed the entire stock surface. Authored chunks
 // still get independently bound colour and normal UVs.
 const identity=frame&&ownUV?'vNormalMapUv':'vMapUv'
 const uv=name=>coords?.[name]??(frame&&name==='normalMap'?'vNormalMapUv':identity)
 const sample=name=>'texture('+name+','+(points&&name==='map'?'gl_PointCoord':uv(name))+')'
 const colored=!stock||'USE_COLOR' in flags||'USE_INSTANCING_COLOR' in flags
 const tint=stock&&settings.flatTint&&!('USE_COLOR' in flags)
 const normals=!stock||lit||o.isSkinnedMesh
 // WGSL derivatives grow down the framebuffer. Offscreen passes already
 // invert clip Y in compilePair, so only the screen needs a sign change.
 const dy=display?'-dFdy':'dFdy'
 const chunks={
  common:'',
  uv_vertex:coords?coords.vertex:ownUV?identity+'=uv;':mapped?(stock?'':'vUv=uv; ')+
   'vMapUv=(mapTransform*vec3('+(frame?.color??'uv')+',1.)).xy;'+
   (frame?'vNormalMapUv=(normalMapTransform*vec3('+frame.normal+',1.)).xy;':''):'',
  color_vertex:tint?'vColor=instanceColor;':colored?colorVertex:'',
  beginnormal_vertex:normals?'vec3 objectNormal=normal;'+(frame?.tangent?'vec3 objectTangent=tangent.xyz;':''):'',
  view_normal:normals?viewNormal+(frame?.tangent?viewTangent:''):'',
  begin_vertex:'vec3 transformed=position;',
  deform_vertex:(morph&&g.morphTargetsRelative?Array.from({length:morph},(_,i)=>
   'transformed+=evMorph'+i+'*evWeights['+i+'];').join('\n'):'')+(o.isSkinnedMesh?'\ntransformed=(evPose*vec4(transformed,1.)).xyz;':''),
  project_vertex:o.isSprite?sprite:shared?replayProject:project,
  view_vertex:(!stock||lit||settings.clip?'vViewPosition=-mvPosition.xyz;':'')+
   (!stock||points||flags.USE_FOG?'vFogDepth=-mvPosition.z;':'')+
   (points?'gl_PointSize=evPoint.x*mix(1.,evViewport.y*.5/max(.001,vFogDepth),evPoint.y);':''),
  clipping_planes_fragment:settings.clip?'if(dot(vec4(-vViewPosition,1.),evClip)<0.)discard;':'',
  map_fragment:m.map?'diffuseColor*='+sample('map')+';':'',
  color_fragment:tint?'diffuseColor.rgb*=vColor;':colored?'diffuseColor*=vColor;':'',
  alphatest_fragment:(m.alphaMap?'diffuseColor.a*='+sample('alphaMap')+'.g;':'')+(m.alphaTest>0?'if(diffuseColor.a<alphaTest)discard;':''),
  roughnessmap_fragment:orm?'vec3 evORM='+sample('roughnessMap')+'.rgb; float roughnessFactor=roughness*evORM.g;':
   'float roughnessFactor=roughness'+(m.roughnessMap?'*'+sample('roughnessMap')+'.g':'')+';',
  metalnessmap_fragment:'float metalnessFactor=metalness'+(orm?'*evORM.b':m.metalnessMap?'*'+sample('metalnessMap')+'.b':'')+';',
  normal_fragment_begin:
   (!stock||m.side===2?'float faceDirection=gl_FrontFacing?1.:-1.;':'')+'vec3 normal='+
   (m.flatShading?'normalize(cross(dFdx(vViewPosition),'+dy+'(vViewPosition)))':'normalize(vNormal)'+(m.side===2?'*faceDirection':''))+
   (stock?';':'; vec3 nonPerturbedNormal=normal;'),
  // Custom shaders can include this chunk with their own vMapUv and scale.
  normal_fragment_maps:m.normalMap?normalMapping(frame??{},m.side,uv('normalMap'),dy,frame&&(!ownUV||frame.tangent)):'',
  emissivemap_fragment:m.emissiveMap?'totalEmissiveRadiance*='+sample('emissiveMap')+'.rgb;':'',
  lights_physical_fragment:lights.physical,lights_lambert_fragment:lights.physical,
  lights_fragment_begin:lights.begin,lights_fragment_end:lights.end,
  aomap_fragment:m.aoMap?occlusion(orm===2?'evORM.r':sample('aoMap')+'.r',pbr):'',
  opaque_fragment:'gl_FragColor=vec4(outgoingLight,'+(m.transparent?'diffuseColor.a':'1.')+');',
  depth_fragment:settings.depthOnly?'':'gl_FragColor=vec4(vec3(gl_FragCoord.z),1.);',
  tonemapping_fragment:display&&settings.tone&&m.toneMapped?'gl_FragColor.rgb=evTone(gl_FragColor.rgb);':'',
  colorspace_fragment:display?'gl_FragColor.rgb=evEncode(gl_FragColor.rgb);':'',
  fog_fragment:flags.USE_FOG?'gl_FragColor.rgb=mix(gl_FragColor.rgb,fogColor,1.-exp(-fogDensity*fogDensity*vFogDepth*vFogDepth));':''
 }
 const colorVarying=tint?'flat varying vec3 vColor;':'varying vec4 vColor;'
 const vary=custom?'':'varying vec3 vNormal,vViewPosition;varying vec2 vMapUv,vUv;'+colorVarying+'varying float vFogDepth;\n'+(coords?.vary??'')+
  (frame&&!coords?'varying vec2 vNormalMapUv;\n':'')+(frame?.tangent?'varying vec3 vTangent,vBitangent;\n':'')
 const inputs=frame&&!ownUV?frame.attributes+'uniform mat3 normalMapTransform;\n':coords?.inputs??''
 const vs=(shared?projectionBlock:'')+inputs+vary+expand(s.vertexShader,chunks)
 let fs=vary+(lit?lights.header:'')+expand(s.fragmentShader,chunks)
 if(/\bluminance\s*\(/.test(fs)&&!/(?:float|vec[234])\s+luminance\s*\(/.test(fs))
  fs='float luminance(vec3 rgb){return dot(rgb,vec3(.2126,.7152,.0722));}\n'+fs
 for(const name of ['inverseTransformDirection','transformDirectionByInverseViewMatrix']){
  if(fs.includes(name+'('))fs='vec3 '+name+'(vec3 d,mat4 v){return normalize(d*mat3(v));}\n'+fs
 }
 if(display&&/\bevEncode\(/.test(fs))fs=encodeCurve+fs
 if(display&&/\bevTone\(/.test(fs))fs=acesCurve+fs
 return {vs,fs,flags,lit,points,uniforms:s.uniforms,mode,uvMatrices:coords?.matrices}
}
