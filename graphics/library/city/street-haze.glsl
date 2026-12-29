// GLSL ES 3 fragment helper. Pass linear RGB and view-space XYZ.
// Bind a repeating mipmapped noise texture with cloud intensity in red.
uniform mat4 hazeCamera; // camera-to-world transform
uniform vec3 hazeLight, hazeColor; // unit vector towards sun, air colour
uniform vec4 hazeAir; // density, glow, wind phase, far plane
uniform vec4 hazeWeather; // storm, snow, fog, blue hour
uniform sampler2D hazeField;

vec3 aerialPerspective(vec3 beautyColor, vec3 eyePoint) {
  float depth = -eyePoint.z;
  if (depth < 3. || depth >= hazeAir.w*.995) return beautyColor;
  vec3 ray = mat3(hazeCamera)*eyePoint;
  vec3 origin = hazeCamera[3].xyz;
  vec3 mid = origin + ray*.56;
  float distanceToEye = length(ray);
  vec3 dir = ray / max(.001,distanceToEye);
  float daylight = max(0.,1.-dot(hazeWeather,vec4(1.)));
  if(daylight>.005 && depth<152. && hazeLight.y>.001) {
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
  vec2 flow = vec2(.0038,-.0012)*hazeAir.z;
  float billow = textureLod(hazeField,mid.xz*.009 + flow,1.35).r - .5;
  float fog = hazeWeather.z;
  float ground = exp2(-max(0.,mid.y + 3.5*billow)*(.21+.127*fog));
  float storm = hazeWeather.x;
  float dusk = hazeWeather.w;
  float strength = .065 + ground*(.34+.82*fog+.12*storm);
  strength *= max(.26,1.+billow*(1.55+1.6*fog));
  float path = distanceToEye*hazeAir.x;
  float sun = max(0.,dot(dir,hazeLight));
  float scatter = hazeAir.y*(.17*pow(sun,4.)+.36*pow(sun,23.));
  float tau = path*path*strength + path*(.038+scatter+.07*fog);
  float veil = (1.-exp(-tau))*smoothstep(3.,16.,depth);
  vec3 tint = hazeColor * mix(vec3(.90,.96,1.06),vec3(1.05,1.,.96),ground);
  tint*=mix(vec3(1.),vec3(1.105,1.,.908),ground*fog);
  tint += vec3(1.,.64,.29)*scatter*.88;
  tint += vec3(.046,.018,.006)*ground*dusk;
  return mix(beautyColor,tint,veil);
}
