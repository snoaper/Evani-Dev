// Sky direction and cloud centre are unit vectors. Time in seconds from strike.
// Scene-linear radiance for both the sky and reflection probes.
fn stormFlash(ray: vec3f, centre: vec3f, elapsed: f32, cloudDepth: f32, intensity: f32) -> vec3f {
    let age = max(0.0,elapsed);
    let gate = smoothstep(0.0,0.008,age);
    let first = exp(-19.0*age);
    let echoAge = max(0.0,age-0.137);
    let echo = smoothstep(0.0,0.006,echoAge) * exp(-31.0*echoAge);
    let d = max(0.0,1.0-dot(ray,centre));
    let spread = exp(-d*19.0) + 0.28*exp(-d*2.8);
    let scatter = 1.0-exp(-max(0.0,cloudDepth));
    return vec3f(0.67,0.80,1.0) * (first + 0.68*echo) * spread * gate * scatter * max(0.0,intensity);
}
