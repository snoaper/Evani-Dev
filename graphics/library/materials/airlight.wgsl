// Distances in metres, density in inverse metres. RGB values in linear light.
// Integrate an exponential layer between camera and surface. Positive y is up.
// Segment clipping below limits exponent growth on downward rays.
fn airlight_fog(scene: vec3f, sky: vec3f, eye: vec3f, hit: vec3f, seaDensity: f32, scaleHeight: f32) -> vec3f {
    let h = max(0.01, scaleHeight);
    let dy = abs(hit.y - eye.y) / h;
    let base = exp(clamp(-min(eye.y, hit.y) / h, -40.0, 30.0));
    let ratio = select((1.0 - exp(-dy)) / max(dy, 1e-6), 1.0 - 0.5 * dy, dy < 0.002);
    let depth = max(0.0, seaDensity) * length(hit - eye) * base * ratio;
    return mix(sky, scene, exp(-depth));
}

// Return normalized scattering per steradian. Use dot(viewRay, directionToSun).
fn airlight_phase(cosine: f32, anisotropy: f32) -> f32 {
    let g = clamp(anisotropy, -0.97, 0.97);
    let d = 1.0 + g * g - 2.0 * g * clamp(cosine, -1.0, 1.0);
    return (1.0 - g * g) * 0.0795774715 / (d * sqrt(d));
}

fn airlight_vortex(p: vec2f, phase: f32) -> f32 {
    var q = p;
    var gain = 0.53;
    var drift = phase;
    var field = 0.0;
    for (var i = 0; i < 5; i++) {
        let curl = sin(q + vec2f(drift, -drift * 0.37));
        field += gain * curl.x * curl.y;
        q = vec2f(1.63 * q.x - 1.21 * q.y, 1.21 * q.x + 1.63 * q.y) + 0.67 * curl.yx;
        drift = drift * 1.22 + 3.19;
        gain *= 0.5;
    }
    return field;
}

// Soft smoke for a unit-square particle billboard, with premultiplied alpha.
// Age spans 0..1. Wind displaces the center in UV units over one lifetime.
fn airlight_smoke(uv: vec2f, age: f32, wind: vec2f, phase: f32, seed: f32, tint: vec3f) -> vec4f {
    let t = saturate(age);
    let delta = uv - vec2f(0.5);
    let p = (delta - wind * t) / mix(0.12, 0.46, sqrt(t));
    let billow = airlight_vortex(4.0 * p + vec2f(seed, seed * 0.39), phase);
    let fade = smoothstep(0.0, 0.1, t) * (1.0 - smoothstep(0.35, 1.0, t));
    let border = 1.0 - smoothstep(0.4, 0.5, max(abs(delta.x), abs(delta.y)));
    let density = saturate(0.83 - dot(p,p) + 0.74 * billow);
    let opacity = border * fade * (1.0 - exp(-density * 1.35));
    return vec4f(tint * (1.0 - 0.29 * density) * opacity, opacity);
}
