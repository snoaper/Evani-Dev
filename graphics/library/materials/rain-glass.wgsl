// Glass coordinates in metres, positive y points down. Time in seconds.
// Add offset to projected background UV before sampling. Composite haze with
// reflected radiance and use sparkle as a small directional light accent.
struct PaneFilm {
    offset: vec2f,
    haze: f32,
    sparkle: f32,
}

fn pane_pattern(cell: vec2f, seed: f32) -> vec3f {
    let q = fract(vec3f(cell.xyx) * vec3f(0.1073, 0.1289, 0.1391) + vec3f(seed));
    let r = q + dot(q, q.yzx + vec3f(24.71));
    return fract((r.xxy + r.yzz) * r.zyx);
}

fn pane_droplet(p: vec2f, speed: f32, phase: f32, seed: f32) -> vec4f {
    let column = floor(p.x);
    let jitter = pane_pattern(vec2f(column, 7.0), seed);
    let t = phase * speed * (0.58 + jitter.y * 0.75);
    let travel = t + 0.075 * sin(t * 5.0 + 6.28 * jitter.z);
    let pos = p - vec2f(0.0, travel + jitter.x);
    let pattern = pane_pattern(floor(pos), seed + 0.37);
    let center = vec2f(0.28 + 0.44 * pattern.x, 0.68);
    let delta = fract(pos) - center;
    let radius = 0.09 + pattern.z * 0.14;
    let v = delta * vec2f(1.0, 1.35) / radius;
    let d2 = dot(v, v);
    let bead = (1.0 - smoothstep(0.75, 1.0, d2)) * smoothstep(0.1, 0.55, pattern.y);
    let tail = smoothstep(-0.67, -0.06, delta.y) * (1.0 - smoothstep(-0.08, 0.0, delta.y));
    let track = tail * exp2(-v.x * v.x * 9.0) * pattern.y;
    let halfSpot = v + vec2f(0.36, 0.42);
    let sparkle = bead * exp2(-28.0 * dot(halfSpot, halfSpot));
    return vec4f(v * bead + vec2f(v.x * track, 0.0), track + bead, sparkle);
}

fn pane_rain(p: vec2f, seconds: f32, wetness: f32, dust: f32, seed: f32) -> PaneFilm {
    let seedOffset = seed * 0.137;
    let big = pane_droplet(p * vec2f(68.0, 37.0), 1.4, seconds, seedOffset);
    let small = pane_droplet(p * vec2f(172.0, 145.0), 0.19, seconds, seedOffset + 0.67);
    let combined = (big + 0.42 * small) * saturate(wetness);
    let grain = pane_pattern(floor(p * 950.0), seedOffset).x;
    let stain = 0.5 + 0.25 * sin(79.0 * p.x + sin(p.y * 11.0)) + 0.25 * grain;
    let haze = stain * saturate(dust) * (1.0 - saturate(combined.z));
    return PaneFilm(combined.xy * 0.0045, haze, saturate(combined.w));
}
