// Smooth, world-anchored value noise. Four corners share the same hash on
// adjacent cells, including across negative coordinates and mesh seams.
fn pigment(q: vec2<f32>) -> f32 {
    let i = floor(q);
    let f = smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), fract(q));
    var h = vec4<f32>(i.x, i.x + 1.0, i.x, i.x + 1.0);
    var v = vec4<f32>(i.y, i.y, i.y + 1.0, i.y + 1.0);
    h = fract(h * 0.1031);
    v = fract(v * 0.11369);
    let b = h * (v + 19.19) + v * (h + 33.33);
    let corners = fract((h + b) * (v + b));
    return mix(mix(corners.x, corners.y, f.x), mix(corners.z, corners.w, f.x), f.y);
}

fn kit_material(local_position: vec3<f32>, n: vec3<f32>, material: u32) -> vec4<f32> {
    var p=local_position;
    if arrayLength(&kit_data)>0u && material!=13u {
        let shift=kit_data[0].xy;
        p+=vec3<f32>(shift.x,0.0,shift.y);
    }

    if (material == 13u && length(p) > 180.0) {
        let dir = normalize(n);
        let q = dir.xy * vec2<f32>(5.0, 9.0) + dir.z;
        let cloud = pigment(q) + 0.41 * pigment(q * 3.1) + 0.21 * pigment(q * 14.0);
        let tooth = pigment(q * 76.0);
        let sky = mix(vec3<f32>(0.30, 0.58, 0.65), vec3<f32>(1.12, 1.01, 0.92),
                      smoothstep(0.33, 0.83, cloud));
        let blush = mix(sky, vec3<f32>(1.07, 0.63, 0.61), smoothstep(0.88, 1.31, cloud));
        let edge = 1.0 - smoothstep(0.01, 0.065, abs(cloud - 0.92));
        return vec4<f32>(blush * (0.86 + 0.27 * tooth - 0.12 * edge), 1.0);
    }

    var uv = vec2<f32>(p.x + p.z * 0.35, p.y + p.z * 0.86 - p.x * 0.16);
    if (material == 6u) {
        // Long wet strokes in the road. Keep fine dry-brush flecks across them.
        let stain = pigment(p.xz*0.39);
        uv = p.xz*vec2<f32>(0.62,2.1)+vec2<f32>(stain*0.71,stain*0.87);
    }
    let broad = pigment(uv * 1.32);
    let brush = pigment(uv * 5.4 + broad);
    let fleck = pigment(uv * 19.7);
    let tooth = pigment(uv * 71.0);
    let wash = broad * 0.56 + brush * 0.28 + fleck * 0.12 + tooth * 0.04;
    // At a drying front pigment pools into the paper. Each glaze has its
    // own contour. The cooler underpainting shows in the darks.
    let pool = 1.0 - smoothstep(0.003, 0.043, min(abs(wash - 0.39), abs(wash - 0.64)));
    let grain = 0.72 + 0.36 * tooth + 0.20 * fleck;
    let glaze = mix(vec3<f32>(0.49, 0.67, 0.80), vec3<f32>(1.50, 1.26, 1.11),
                    smoothstep(0.21, 0.78, wash));
    var paint = glaze * grain * (1.0 - 0.25 * pool);

    if (material == 1u || material == 10u) {
        // Carve gaps in the canopy and lighten the dabs around the edges.
        // Leave the far mountain strips and low flowerbeds intact.
        let leaf = 0.64 * pigment(uv * 8.5) + 0.36 * fleck;
        if (p.y > 1.35 && length(p.xz) < 44.0 && leaf < 0.30 - 0.065 * abs(n.y)) {
            return vec4<f32>(0.0);
        }
        paint *= 0.75 + 0.59 * smoothstep(0.23, 0.73, leaf);
    } else if (material == 11u || material == 6u) {
        let water = material == 11u;
        let coord = select(uv * vec2<f32>(5.5, 1.6), vec2<f32>(p.x * 2.8, p.z * 31.0 + p.y), water);
        let streak = pigment(coord + 1.1 * brush);
        paint *= 0.84 + streak * 0.28;
        paint += vec3<f32>(1.23, 0.82, 0.60) * smoothstep(0.72, 0.96, streak) * (0.25 + fleck);
    } else if (material == 0u || material == 12u) {
        let stain = pigment(uv * 0.68 + brush * 0.29);
        paint *= mix(vec3<f32>(0.54, 0.90, 1.21), vec3<f32>(1.25, 0.89, 0.85),
                     smoothstep(0.30, 0.74, stain));
    }
    if (material == 3u || material == 12u) && n.y>0.83 {
        let q = p.xz*vec2<f32>(1.5,2.25)+vec2<f32>(0.073*brush,0.087*fleck);
        let cell = vec2<f32>(q.x+0.5*(floor(q.y)%2.0),q.y);
        let f=abs(fract(cell)-0.5);
        let line = smoothstep(0.395,0.49,max(f.x,f.y)+0.24*max(0.0,f.x+f.y-0.67));
        paint *= mix(vec3<f32>(1.12,1.09,1.06),vec3<f32>(0.58,0.68,0.79),line*brush);
    }
    if material==6u {
        let dilute= pigment(p.xz*vec2<f32>(0.16,1.1)+wash*0.37);
        paint *= mix(vec3<f32>(0.61,0.84,0.95),vec3<f32>(1.82,1.31,1.26),smoothstep(0.34,0.79,dilute));
    }
    return vec4<f32>(paint, 1.0);
}
