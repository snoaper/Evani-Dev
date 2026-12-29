// Input: seconds, metres, metres per second. Y points upwards.
// Position follows ballistic motion with linear drag. W is opacity.
fn sprayArc(origin: vec3f, initial: vec3f, wind: vec3f, drag: f32, age: f32, lifetime: f32, floorY: f32) -> vec4f {
    let t = max(0.0,age);
    let k = max(0.0,drag);
    let g = vec3f(0,-9.81,0);
    var delta = t*initial + (0.5*t*t)*g;
    if (k*t > 0.002) {
        let terminal = wind+g/k;
        delta = t*terminal + (initial-terminal)*((1.0-exp(-k*t))/k);
    }
    let p = origin+delta;
    let frac = t/max(lifetime,0.001);
    let fade = smoothstep(0.0,0.03,frac)*(1.0-smoothstep(0.58,1.0,frac));
    return vec4f(p,fade*smoothstep(0.0,0.015,p.y-floorY));
}
