import * as T from 'three'

// One shared colour for distant air. It is the colour of the painted sky at
// the horizon in the same direction, so far roofs end in the sky behind them:
// cool on the shaded side, bright and warm toward the sun.
class Shared extends T.Vector4{
  // Built-in materials copy their uniforms. These stay one object for all.
  clone(){return this}
}
const airSun=new Shared(0,1,0,0),airGlow=new Shared(0,0,0,0)

// Shared by the atmosphere and the existing depth pass. The base scene fog
// also runs in reflections, while this thinner layer hugs the street.
export const hazeUniforms = {
  hazeCamera: {value:new T.Matrix4()},
  hazeLight: {value:new T.Vector3(1,.38,-.24).normalize()},
  hazeColor: {value:new T.Color()},
  hazeGlow: {value:airGlow},              // air toward the sun, and how much of it
  hazeAir: {value:new T.Vector4(0,0,0,0)}, // density, glow, wind phase, far plane
  hazeWeather: {value:new T.Vector4()},   // storm, snow, fog, blue hour
  hazeField: {value:null}
}
/** Keep the sun direction of the fog in every material in step. */
export function aimAir(light){airSun.set(light.x,light.y,light.z,1)}

const share='(pow(.5+.5*mu,7.)*.82+.18*pow(max(mu,0.),40.))'
export const airGLSL=`
  vec3 airToward(vec3 dir){
    float mu=dot(dir,hazeLight);
    return mix(hazeColor,hazeGlow.rgb,${share}*hazeGlow.w);
  }
`
// The fog inside every built-in material gets the same direction. A custom
// shader that brings no fogSun reads zero and keeps its plain fog.
{
  const c=T.ShaderChunk
  c.fog_pars_vertex=`
#ifdef USE_FOG
  varying vec3 vFogRay;
  #define vFogDepth (-vFogRay.z)
#endif`
  c.fog_vertex=`
#ifdef USE_FOG
  vFogRay=mvPosition.xyz;
#endif`
  c.fog_pars_fragment=`
#ifdef USE_FOG
  uniform vec3 fogColor;
  uniform vec4 fogSun,fogGlow;
  varying vec3 vFogRay;
  #define vFogDepth (-vFogRay.z)
  #ifdef FOG_EXP2
    uniform float fogDensity;
  #else
    uniform float fogNear;
    uniform float fogFar;
  #endif
  vec3 fogToward(){
    float mu=dot(normalize(vFogRay),(viewMatrix*vec4(fogSun.xyz,0.)).xyz);
    return mix(fogColor,fogGlow.rgb,${share}*fogGlow.w*fogSun.w);
  }
#endif`
  c.fog_fragment=c.fog_fragment.replace('fogColor, fogFactor','fogToward(), fogFactor')
  if(!c.fog_fragment.includes('fogToward()'))throw Error('The fog chunk changed. Review haze.js.')
  for(const lib of Object.values(T.ShaderLib))if(lib.uniforms?.fogColor)Object.assign(lib.uniforms,{fogSun:{value:airSun},fogGlow:{value:airGlow}})
}

export const hazeGLSL = `
  uniform mat4 hazeCamera;
  uniform vec3 hazeLight, hazeColor;
  uniform vec4 hazeAir, hazeWeather, hazeGlow;
  uniform sampler2D hazeField;
  ${airGLSL}
  vec3 aerialPerspective(vec3 beautyColor, vec3 eyePoint) {
    float depth = -eyePoint.z;
    if (depth < 3. || depth >= hazeAir.w*.995) return beautyColor;
    vec3 ray = mat3(hazeCamera)*eyePoint;
    vec3 origin = hazeCamera[3].xyz;
    vec3 mid = origin + ray*.56;
    float distanceToEye = length(ray);
    vec3 dir = ray / max(.001,distanceToEye);
    // Shadows of the drifting clouds pass over street, tree and roof. Keep
    // lights and deep shadows out of the subtle shift from sun to shade.
    float daylight = max(0.,1.-dot(hazeWeather,vec4(1.)));
    if(daylight>.005 && depth<152.) {
      vec3 receiver=origin+ray;
      vec2 projected=receiver.xz-hazeLight.xz*(receiver.y/hazeLight.y);
      vec2 cloudUV=hazeLight.xz*.163/(hazeLight.y+.089)+projected*.00092
                  +hazeAir.z*vec2(.00154,-.00059);
      float cover=smoothstep(.43,.64,textureLod(hazeField,cloudUV,1.7).r);
      float luma=dot(beautyColor,vec3(.2126,.7152,.0722));
      float response=smoothstep(.03,.24,luma)*(1.-smoothstep(1.5,4.,luma));
      response*=daylight*smoothstep(3.,15.,depth)*(1.-smoothstep(76.,152.,depth));
      vec3 shade=mix(vec3(1.033,1.023,1.012),vec3(.887,.924,.976),cover);
      beautyColor*=mix(vec3(1.),shade,response);
    }
    // Sample the air column in world space. A stationary camera sees the
    // banks follow the same prevailing wind as the cloud deck and flakes.
    vec2 flow = vec2(.0038,-.0012)*hazeAir.z;
    float billow = textureLod(hazeField,mid.xz*.009 + flow,1.35).r - .5;
    float fog = hazeWeather.z;
    float ground = exp2(-max(0.,mid.y + 3.5*billow)*(.21+.127*fog));
    float storm = hazeWeather.x;
    float strength = .065 + ground*(.34+.82*fog+.12*storm);
    strength *= max(.26,1.+billow*(1.55+1.6*fog));
    float path = distanceToEye*hazeAir.x;
    float sun = max(0.,dot(dir,hazeLight));
    float scatter = hazeAir.y*(.17*pow(sun,4.)+.36*pow(sun,23.));
    float tau = path*path*strength + path*(.038+scatter+.07*fog);
    // Air takes blue away over distance and gives sky light back.
    vec3 veil = (1.-exp(-tau*vec3(.93,1.,1.12)))*smoothstep(3.,16.,depth);
    return mix(beautyColor,airToward(dir),veil);
  }
`
