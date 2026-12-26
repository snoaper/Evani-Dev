// evani.shader.lamp_shadows
// The lamps' shadow lookup (evani-render feature `lamp-shadows`), appended
// after lamps.wgsl. One depth layer per map face: a spot or torch has one,
// seen along its axis; a round lamp has six, the sides of a cube. The faces
// are the ones `face_axes` in src/lamp/shadow.rs draws, with conventional
// depth (1 = far), like the sun's map.

@group(3) @binding(3) var lamp_map: texture_depth_2d_array;
@group(3) @binding(4) var lamp_cmp: sampler_comparison;

fn lamp_tap(layer: i32, uv: vec2<f32>, depth: f32) -> f32 {
    return textureSampleCompareLevel(lamp_map, lamp_cmp, uv, layer, depth);
}

// A tent filter that stays still as the light moves: the texels round `uv`
// weighted by how near they are, read four at a time by the comparison
// sampler (after Ignacio Castano's filter in The Witness). Three rows of
// three reads, or two of two on the narrow setting.
fn lamp_soft(layer: i32, uv: vec2<f32>, depth: f32) -> f32 {
    let texel = lamps.info.x * lamps.info.y;
    let at = uv / texel + 0.5;
    let base = floor(at);
    let f = at - base;
    let corner = (base - 0.5) * texel;
    if (lamps.more.x < 0.5) {
        let w0 = 3.0 - 2.0 * f;
        let w1 = 1.0 + 2.0 * f;
        let a = corner + ((2.0 - f) / w0 - 1.0) * texel;
        let b = corner + (f / w1 + 1.0) * texel;
        return (w0.x * w0.y * lamp_tap(layer, a, depth) + w1.x * w0.y * lamp_tap(layer, vec2<f32>(b.x, a.y), depth)
            + w0.x * w1.y * lamp_tap(layer, vec2<f32>(a.x, b.y), depth) + w1.x * w1.y * lamp_tap(layer, b, depth)) / 16.0;
    }
    let w0 = 4.0 - 3.0 * f;
    let w2 = 1.0 + 3.0 * f;
    let a = corner + ((3.0 - 2.0 * f) / w0 - 2.0) * texel;
    let b = corner + (3.0 + f) / 7.0 * texel;
    let c = corner + (f / w2 + 2.0) * texel;
    let top = w0.x * lamp_tap(layer, a, depth) + 7.0 * lamp_tap(layer, vec2<f32>(b.x, a.y), depth) + w2.x * lamp_tap(layer, vec2<f32>(c.x, a.y), depth);
    let mid = w0.x * lamp_tap(layer, vec2<f32>(a.x, b.y), depth) + 7.0 * lamp_tap(layer, b, depth) + w2.x * lamp_tap(layer, vec2<f32>(c.x, b.y), depth);
    let low = w0.x * lamp_tap(layer, vec2<f32>(a.x, c.y), depth) + 7.0 * lamp_tap(layer, vec2<f32>(b.x, c.y), depth) + w2.x * lamp_tap(layer, c, depth);
    return (w0.y * top + 7.0 * mid + w2.y * low) / 144.0;
}

// How much of lamp `i` arrives at a surface that faces `g`: 1 all of it,
// 0 none. Reuse the fragment's lamp-to-surface vector and inverse distance.
fn lamp_vis(i: u32, ray: vec3<f32>, inv_dist: f32, far: f32, g: vec3<f32>) -> f32 {
    let shade = lamps.list[i].shade;
    if (shade.x <= 0.0) {
        return 1.0;
    }
    var v = ray;
    var fwd = lamps.list[i].dir.xyz;
    var up = lamps.list[i].up.xyz;
    var face = 0u;
    if (shade.z > 1.5) {
        // A round lamp: the side of the cube the point lies behind.
        let a = abs(v);
        if (a.x >= a.y && a.x >= a.z) {
            fwd = vec3<f32>(select(-1.0, 1.0, v.x > 0.0), 0.0, 0.0);
            up = vec3<f32>(0.0, 1.0, 0.0);
            face = select(1u, 0u, v.x > 0.0);
        } else if (a.y >= a.z) {
            fwd = vec3<f32>(0.0, select(-1.0, 1.0, v.y > 0.0), 0.0);
            up = vec3<f32>(0.0, 0.0, 1.0);
            face = select(3u, 2u, v.y > 0.0);
        } else {
            fwd = vec3<f32>(0.0, 0.0, select(-1.0, 1.0, v.z > 0.0));
            up = vec3<f32>(0.0, 1.0, 0.0);
            face = select(5u, 4u, v.z > 0.0);
        }
    }
    let layer = i32(lamps.list[i].layers[face / 4u][face % 4u]);
    if (layer < 0) {
        return 1.0;
    }
    let zoom = lamps.list[i].up.w;
    // Step off the surface by about the filter's reach there, more the
    // flatter the light falls, so a surface does not shade itself.
    let texel = 2.0 * lamps.info.x * max(dot(v, fwd), 0.0) / zoom;
    let c = dot(g, v) * inv_dist;
    v += g * (texel * lamps.info.w * sqrt(max(1.0 - c * c, 0.0)));
    let z = dot(v, fwd);
    let near = shade.y;
    let to = z - lamps.info.z;
    if (to <= near) {
        return 1.0;
    }
    let ndc = vec2<f32>(dot(v, cross(fwd, up)), dot(v, up)) * (zoom / z);
    let uv = vec2<f32>(0.5 + 0.5 * ndc.x, 0.5 - 0.5 * ndc.y);
    let depth = far / (far - near) * (1.0 - near / to);
    return mix(1.0, lamp_soft(layer, uv, depth), shade.x);
}
