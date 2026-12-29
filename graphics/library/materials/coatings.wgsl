// Procedural coatings. Coordinates are in metres, colors are linear.
// Use the object's stable two-dimensional surface projection and an instance seed.
struct CoatingSurface {
    color: vec3f,
    roughness: f32,
    metallic: f32,
    clearcoat: f32,
}

fn coating_rand(cell: vec2f, seed: u32) -> f32 {
    var n = bitcast<u32>(i32(cell.x)) * 214013u + bitcast<u32>(i32(cell.y)) * 2531011u + seed;
    n = (n ^ (n >> 15u)) * 2246822519u;
    n = (n ^ (n >> 13u)) * 3266489917u;
    return f32(n >> 8u) / 16777216.0;
}

fn coating_noise(p: vec2f, seed: u32) -> f32 {
    let k = floor(p);
    let t = smoothstep(vec2f(0.0), vec2f(1.0), fract(p));
    let a = mix(coating_rand(k, seed), coating_rand(k + vec2f(1,0), seed), t.x);
    let b = mix(coating_rand(k + vec2f(0,1), seed), coating_rand(k + vec2f(1,1), seed), t.x);
    return mix(a, b, t.y);
}

// Two-layer vehicle enamel with aluminum flakes. angle is dot(normal, halfVector).
// Set footprint to the pixel size in metres to suppress distant glitter.
fn coating_enamel(p: vec2f, pigment: vec3f, angle: f32, footprint: f32, wear: f32, seed: u32) -> CoatingSurface {
    let grain = coating_rand(floor(p * 1100.0), seed);
    let proximity = 1.0 - smoothstep(0.0002, 0.0018, footprint);
    let scatter = smoothstep(0.82, 0.995, grain) * proximity;
    let glint = scatter * pow(saturate(angle), 42.0);
    let orangePeel = coating_noise(p * 145.0, seed + 1u);
    let damage = 0.65 * coating_noise(p * 7.0, seed + 2u) + 0.35 * orangePeel;
    let chip = smoothstep(0.96, 1.05, damage + 0.76 * saturate(wear)) * saturate(5.0 * wear);
    let paint = mix(pigment * (0.93 + 0.09 * orangePeel), vec3f(0.91), glint);
    let primer = vec3f(0.19, 0.17, 0.15) * (0.6 + 0.4 * grain);
    return CoatingSurface(mix(paint, primer, chip), mix(0.19 + 0.07 * orangePeel, 0.73, chip),
                          mix(0.26 + 0.36 * scatter, 0.0, chip), 1.0 - chip);
}

// Return linear RGB and straight alpha. Lateral offset is measured from the
// stripe center. Set gap to zero for an unbroken line.
fn coating_stripe(p: vec2f, width: f32, dash: f32, gap: f32, pigment: vec3f, wear: f32, footprint: f32, seed: u32) -> vec4f {
    let period = max(0.001, dash + gap);
    let longitudinal = abs(fract(p.y / period + 0.5) - 0.5) * period - dash * 0.5;
    let grain = coating_noise(p * 195.0, seed);
    let erosion = coating_noise(p * 20.0, seed + 1u);
    let aa = max(0.0005, footprint * 0.55);
    let rim = abs(p.x) - 0.5 * width + (erosion - 0.5) * 0.009;
    let border = select(rim, max(rim, longitudinal), gap > 0.0);
    let ink = 1.0 - smoothstep(-aa, aa, border);
    let grit = 0.67 * erosion + 0.33 * grain;
    let loss = smoothstep(0.87, 1.05, grit + 0.71 * saturate(wear)) * saturate(wear * 4.0);
    return vec4f(pigment * (0.79 + 0.21 * grain), ink * (1.0 - loss));
}
