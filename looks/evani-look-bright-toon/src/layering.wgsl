fn bt_shade_texel(i: u32) -> f32 {
    return kit_data[9u + (i >> 2u)][i & 3u];
}

fn bt_ground_shade(p: vec3<f32>) -> f32 {
    if arrayLength(&kit_data) < 10u || kit_data[8].x < 2.0 { return 0.0; }
    let bounds = kit_data[7];
    let uv = (p.xz - bounds.xy) / bounds.zw;
    if any(uv < vec2<f32>(0.0)) || any(uv >= vec2<f32>(1.0)) { return 0.0; }
    let stride = u32(kit_data[8].x);
    let coord = uv * f32(stride - 1u);
    let cell = vec2<u32>(floor(coord));
    let idx = cell.y * stride + cell.x;
    let weight = fract(coord);
    let a = mix(bt_shade_texel(idx),bt_shade_texel(idx+1u),weight.x);
    let b = mix(bt_shade_texel(idx+stride),bt_shade_texel(idx+stride+1u),weight.x);
    return mix(a,b,weight.y);
}

fn bt_layer(p: vec3<f32>, n: vec3<f32>, material: u32, tune: vec4<f32>) -> vec3<f32> {
    // Falling away from the top of a turf mesh exposes the dark grass lip.
    if (material == 4u) {
        let top = smoothstep(-0.12, 0.82, n.y);
        let contact = 1.0 - bt_ground_shade(p) * vec3<f32>(0.92,0.83,0.50);
        return contact * mix(vec3<f32>(1.0) - tune.w * vec3<f32>(0.90, 0.37, 0.83), vec3<f32>(1.0), top);
    }
    if (material == 9u || material == 14u) {
        let wave = 0.04 * sin(p.x * 3.8) * sin(p.z * 4.7);
        let dry = smoothstep(tune.x - tune.y, tune.x + tune.y, p.y + wave);
        return mix(vec3<f32>(1.0) - tune.z * vec3<f32>(0.54, 0.39, 0.12), vec3<f32>(1.0), dry);
    }
    return vec3<f32>(1.0);
}

fn bt_paving(p: vec3<f32>, n: vec3<f32>, material: u32, surface: vec3<f32>, edge: vec4<f32>, normal: vec2<f32>) -> vec3<f32> {
    if (material == 9u && n.y > 0.45 && edge.w > 0.5) {
        let d = dot(p.xz - edge.xy, normal);
        let irregularity = sin(p.x*3.25 + p.z*4.28) * 0.13;
        let dirt = smoothstep(-edge.z, edge.z, d + irregularity);
        return mix(surface, vec3<f32>(1.38, 1.03, 0.63), dirt);
    }
    return surface;
}
