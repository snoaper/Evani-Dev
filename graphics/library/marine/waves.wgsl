// Bind the Float32Array from swell() as a read-only storage buffer.
// Sample in the vertex or compute stage, Z up. Supply time in seconds.
struct SeaMode {
  wave: vec4f,
  motion: vec4f,
}
struct SeaSample {
  offset: vec3f,
  normal: vec3f,
  velocity: f32,
  jacobian: f32,
}
@group(0) @binding(0) var<storage, read> seaModes: array<SeaMode>;

fn seaSample(at: vec2f, time: f32) -> SeaSample {
  var offset = vec3f(0.);
  var slope = vec2f(0.);
  var velocity = 0.;
  var gradient = vec3f(1., 1., 0.);
  for (var i=0u; i<arrayLength(&seaModes); i++) {
    let mode=seaModes[i];
    let k=mode.wave.xy;
    let a=mode.wave.w;
    let omega=mode.wave.z;
    let phase=dot(k,at)-omega*time+mode.motion.x;
    let s=sin(phase);
    let c=cos(phase);
    let drift=mode.motion.yz;
    offset+=vec3f(-s*drift,a*c);
    velocity+=omega*a*s;
    slope-=a*s*k;
    gradient-=c*vec3f(drift*k, drift.x*k.y);
  }
  let det=gradient.x*gradient.y-gradient.z*gradient.z;
  let normal=normalize(vec3f(gradient.z*slope.yx-gradient.yx*slope, det));
  return SeaSample(offset,normal,velocity,det);
}

// Radiance in linear RGB. Light and view point away from the surface.
fn seaColour(w: SeaSample, view: vec3f, light: vec3f, reflectedSky: vec3f,
             sun: vec3f, depth: f32, whitecaps: f32) -> vec3f {
  let n=w.normal;
  let facing=clamp(dot(view,n),0.,1.);
  let fresnel=0.0204+0.9796*pow(1.-facing,5.);
  let transmittance=exp(-vec3f(1.37,0.185,0.126)*max(0.,depth));
  let water=mix(vec3f(0.003,0.031,0.052),vec3f(0.042,0.26,0.23),transmittance);
  let diffuse=max(0.,dot(n,light));
  let highlight=pow(max(0.,dot(reflect(-light,n),view)),240.)*diffuse;
  let foam=clamp(whitecaps*(1.-smoothstep(0.69,0.91,w.jacobian)),0.,1.);
  let lit=mix(water*(0.23+0.77*diffuse),reflectedSky+sun*highlight,fresnel);
  return mix(lit,vec3f(0.82,0.90,0.95)*(0.32+0.68*diffuse),foam);
}
