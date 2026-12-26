
// evani.shader.shadows_pcss_stable
// Stable soft shadows (evani-render feature `pcss-stable`, ChimpDuty intake
// limit 5). Same shadow map, binding slots, `pcss_params` and penumbra model
// as shadows_pcss.wgsl (which stays as it is); it takes the receiver's normal
// (shadows_one_stable.wgsl and shadows_two_stable.wgsl pass it) and fixes
// the speckle seen under bodies lying on a floor:
//   * Cause 1, self-blocking: the PCSS search compared every tap with the
//     centre's depth, so on a floor at a low sun the floor's own texels a few
//     texels towards the light were "blockers" (a slope the constant bias
//     cannot cover), the blocker distance came out near zero and the filter
//     self-shadowed part of its taps. Here each tap is compared with the
//     receiver plane's own depth at that tap (receiver-plane depth bias,
//     from the normal through the light matrix). The filter blends each
//     tap's four texels by hand, each compared with the plane at its own
//     centre, so the margin is only a fifth of a texel of slope (a margin of
//     a whole texel, as the hardware compare needs, is tens of centimetres
//     of depth at a low sun on a coarse map and lost real shadows).
//   * Cause 2, noise: the taps were spun by a hash per shadow texel, so the
//     part-shadowed taps changed from texel to texel into a blocky speckle.
//     Here the tap pattern is fixed (golden-angle spiral, no hash), so a
//     penumbra is a smooth gradient.
//   * The filter radius is at least 1.5 texels (the slot's minimum when
//     larger), so a contact edge is always filtered, never a raw texel step.
// Taps: 16 on the tiers with a PCF radius (High, Ultra), 8 without.

//@slot pcss_params

// Binding 2 is a non-filtering sampler in this variant. A raw gather leaves
// all four depths available for independent receiver-plane comparisons.
@group(0) @binding(2) var shadow_depth: sampler;

// Advance the fixed spiral by its golden angle without per-tap trig.
const PCSS_TURN = mat2x2<f32>(cos(2.3999632), sin(2.3999632), -sin(2.3999632), cos(2.3999632));

// The receiver plane: light-space depth change per unit of cascade uv on the
// surface of normal `n` (world). The light matrix is an orthographic
// projection of a look-at, so its rows are orthogonal and the normal in
// light clip space is row . n / |row|^2. The slope is capped at `cap`
// (grazing surfaces would otherwise get an unbounded bias).
fn pcss_plane(m: mat4x4<f32>, n: vec3<f32>, cap: f32) -> vec2<f32> {
    if (dot(n, n) < 1e-8) {
        return vec2<f32>(0.0);
    }
    let rx = vec3<f32>(m[0].x, m[1].x, m[2].x);
    let ry = vec3<f32>(m[0].y, m[1].y, m[2].y);
    let rz = vec3<f32>(m[0].z, m[1].z, m[2].z);
    let lx = dot(rx, n) / max(dot(rx, rx), 1e-12);
    let ly = dot(ry, n) / max(dot(ry, ry), 1e-12);
    let lz0 = dot(rz, n) / max(dot(rz, rz), 1e-12);
    let lz = select(-1e-6, lz0, abs(lz0) > 1e-6);
    // Cascade uv = (x * 0.5 + 0.5, 0.5 - y * 0.5): dx = 2 du, dy = -2 dv.
    let g = vec2<f32>(-2.0 * lx / lz, 2.0 * ly / lz);
    let len = length(g);
    return select(g, g * (cap / max(len, 1e-12)), len > cap);
}

struct PcssQuad {
    delta: vec4<f32>,
    weight: vec4<f32>,
};

// One bilinear footprint, row-major. Gather at the exact intersection of
// the four texels, away from sampler rounding boundaries. At the final
// row or column select the last pair with fraction 1, never the next map.
fn pcss_quad(t: vec2<f32>, origin: vec2<f32>, extent: vec2<f32>, atlas: vec2<f32>,
             center: vec2<f32>, gradient: vec2<f32>, depths: vec4<f32>) -> PcssQuad {
    let b = clamp(floor(t), vec2<f32>(0.0), extent);
    let f = clamp(t - b, vec2<f32>(0.0), vec2<f32>(1.0));
    let d = textureGather(shadow_map, shadow_depth, (origin + b) * atlas).wzxy;
    let zr = depths + dot(gradient, b - center);
    let w = vec4<f32>(1.0 - f, f);
    return PcssQuad(zr - d, w.xzxz * w.yyww);
}

fn shadow_filter(m: mat4x4<f32>, s: vec4<f32>, x0: f32, xs: f32, n: vec3<f32>) -> f32 {
    let prm = slot_pcss_params(0u);
    let texel = frame.shadow.z;
    // Work in this square's texels until the gather. Texel centres are
    // integers. The first 2x2 footprint is centred at atlas (left+1, 1).
    let size = f32(textureDimensions(shadow_map).y);
    let center = s.xy * size - 0.5;
    let origin = vec2<f32>(x0 * size + 1.0, 1.0);
    let extent = vec2<f32>(size - 2.0);
    let atlas = vec2<f32>(xs, 1.0) * texel;
    let row_x = vec3<f32>(m[0].x, m[1].x, m[2].x);
    let row_z = vec3<f32>(m[0].z, m[1].z, m[2].z);
    let uv_per_m = 0.5 * length(row_x);
    let z_per_m = length(row_z);
    let m_per_z = 1.0 / max(z_per_m, 1e-6);
    let taps = select(8, 16, frame.shadow.w > 0.5);
    // A slope of at most 16 (about 86 degrees from the light) in z per uv.
    let g = pcss_plane(m, n, 16.0 * z_per_m / max(uv_per_m, 1e-6));
    // Every compare is against the plane at the stored texel's own centre,
    // so the margin only covers rounding: a fifth of a texel of slope.
    let margin = 0.2 * length(g) * texel;
    // Plane depths for the four offsets from a footprint's first texel.
    // Moving the footprint shifts all four by the same amount.
    let gradient = g * texel;
    let depths = (s.z - margin) + vec4<f32>(0.0, gradient.x, gradient.y, gradient.x + gradient.y);
    var blockers = 0.0;
    var count = 0.0;
    var dir = vec2<f32>(1.0, 0.0);
    // Each search tap weighs its four texels bilinearly (procedural realism
    // round 9: a tap read one whole texel, so the blocker average, and with
    // it the filter radius, jumped a texel at a time; near a contact, where
    // the radius is smallest, the shadow showed a staircase of texel steps).
    for (var i = 0; i < taps; i = i + 1) {
        let tap = dir * sqrt((f32(i) + 0.5) / f32(taps));
        let q = pcss_quad(center + tap * prm.y, origin, extent, atlas, center, gradient, depths);
        dir = PCSS_TURN * dir;
        let blocked = select(vec4<f32>(0.0), q.weight, q.delta > vec4<f32>(0.0));
        blockers += dot(blocked, q.delta);
        count += dot(blocked, vec4<f32>(1.0));
    }
    if (count < 0.02) {
        return 1.0;
    }
    let penumbra_m = (blockers / count) * m_per_z * prm.x;
    let radius = clamp(penumbra_m * uv_per_m * size, max(prm.z, 1.5), max(prm.w, 1.5));
    // Filter: each tap blends its four texels by hand (as the hardware
    // compare would), but each texel against the plane at its own centre.
    var sum = 0.0;
    dir = vec2<f32>(cos(1.7), sin(1.7));
    for (var i = 0; i < taps; i = i + 1) {
        let tap = dir * sqrt((f32(i) + 0.5) / f32(taps));
        let q = pcss_quad(center + tap * radius, origin, extent, atlas, center, gradient, depths);
        dir = PCSS_TURN * dir;
        sum += dot(q.weight, select(vec4<f32>(0.0), vec4<f32>(1.0), q.delta <= vec4<f32>(0.0)));
    }
    return sum / f32(taps);
}
