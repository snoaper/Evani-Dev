
// evani.shader.shadows_sample
// The one-map and cascade variants share this projection and PCF kernel.
// shaders.rs replaces shadow_vis for cascades and the filter too for PCSS.
@group(0) @binding(1) var shadow_map: texture_depth_2d;

// Cascade UV, biased depth and distance to the box edge (2 outside in Z).
fn shadow_pos(m: mat4x4<f32>, world: vec3<f32>, n: vec3<f32>) -> vec4<f32> {
    let p = m * vec4<f32>(world + n * frame.blob_info.z, 1.0);
    let edge = select(max(abs(p.x), abs(p.y)), 2.0, p.z <= 0.0 || p.z >= 1.0);
    return vec4<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5, p.z - frame.blob_info.w, edge);
}

@group(0) @binding(2) var shadow_cmp: sampler_comparison;

// Keep both texels of a bilinear comparison inside this map. In an atlas
// xs = 0.5 and x0 = 0 for the far square or 1 for the near square.
fn shadow_uv(uv: vec2<f32>, x0: f32, xs: f32) -> vec2<f32> {
    let h = 0.5 * frame.shadow.z;
    let c = clamp(uv, vec2<f32>(h), vec2<f32>(1.0 - h));
    return vec2<f32>((x0 + c.x) * xs, c.y);
}

fn shadow_filter(m: mat4x4<f32>, s: vec4<f32>, x0: f32, xs: f32) -> f32 {
    let r = clamp(floor(frame.shadow.w), 0.0, 2.0);
    if (r == 0.0) {
        return shadow_tap(shadow_uv(s.xy, x0, xs), s.z);
    }
    // A row of 2r+1 bilinear comparisons at phase f has texel weights
    // [1-f, 1, ..., 1, f]. Pair adjacent weights into hardware comparisons
    // (Castaño's separable PCF), preserving the box even at clamped edges.
    let texel = frame.shadow.z;
    let p = s.xy / texel - 0.5;
    let base = floor(p);
    let f = p - base;
    let wa = 2.0 - f;
    let wb = 1.0 + f;
    let a = shadow_uv((base + (0.5 - r) + 1.0 / wa) * texel, x0, xs);
    let b = shadow_uv((base + (0.5 + r) + f / wb) * texel, x0, xs);
    let corners =
        wa.x * wa.y * shadow_tap(a, s.z) +
        wb.x * wa.y * shadow_tap(vec2<f32>(b.x, a.y), s.z) +
        wa.x * wb.y * shadow_tap(vec2<f32>(a.x, b.y), s.z) +
        wb.x * wb.y * shadow_tap(b, s.z);
    if (r == 1.0) {
        return corners / 9.0;
    }
    // Radius two has one extra pair [1, 1] in the middle of each axis.
    let c = shadow_uv((base + 1.0) * texel, x0, xs);
    let cross_sum =
        wa.x * shadow_tap(vec2<f32>(a.x, c.y), s.z) +
        wb.x * shadow_tap(vec2<f32>(b.x, c.y), s.z) +
        wa.y * shadow_tap(vec2<f32>(c.x, a.y), s.z) +
        wb.y * shadow_tap(vec2<f32>(c.x, b.y), s.z) +
        2.0 * shadow_tap(c, s.z);
    return (corners + 2.0 * cross_sum) / 25.0;
}

fn shadow_tap(uv: vec2<f32>, depth: f32) -> f32 {
    return textureSampleCompareLevel(shadow_map, shadow_cmp, uv, depth);
}

fn shadow_vis(world: vec3<f32>, n: vec3<f32>) -> f32 {
    if (frame.shadow.x < 0.5 || frame.shadow.y <= 0.0) {
        return 1.0;
    }
    let s = shadow_pos(frame.light_vp, world, n);
    if (s.w >= 1.0) {
        return 1.0;
    }
    let v = mix(1.0, shadow_filter(frame.light_vp, s, 0.0, 1.0), clamp(frame.shadow.y, 0.0, 1.0));
    return mix(v, 1.0, smoothstep(0.85, 1.0, s.w));
}
