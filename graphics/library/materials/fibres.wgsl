// A woven surface in linear light. Coordinates are measured in yarn spacings.
// Supply footprint = max(length(dpdx(p)), length(dpdy(p))) in fragment shaders.
// Albedo and roughness are ready for a PBR material. Transform normal by TBN.
struct FibreSurface {
    albedo: vec3f,
    roughness: f32,
    normal: vec3f,
}

fn fibre_weave(p: vec2f, warp: vec3f, weft: vec3f, footprint: f32) -> FibreSurface {
    let pi = 3.14159265;
    let phase = p * pi;
    let local = fract(p) - vec2f(0.5);
    let parity = 1.0 - 2.0 * fract(dot(floor(p), vec2f(0.5)));
    let over = select(-1.0, 1.0, parity > 0.5);
    let crown = cos(local * pi);
    let width = 0.025 + min(abs(footprint), 0.5);
    let coverage = 1.0 - smoothstep(vec2f(0.44 - width), vec2f(0.44 + width), abs(local));
    let top = select(1.0 - coverage.y, coverage.x, over > 0.0);
    let side = mix(crown.y, crown.x, top);
    let strands = cos(phase * 14.0 + sin(phase.yx * 2.0));
    let detail = (1.0 - smoothstep(0.01, 0.09, footprint)) * mix(strands.y, strands.x, top);
    let visible = 1.0 - smoothstep(0.22, 1.25, footprint);
    let occlusion = 0.4 + 0.6 * max(coverage.x, coverage.y);
    let shade = (0.64 + 0.36 * side + 0.05 * detail) * occlusion;
    let rgb = mix(0.42 * (warp + weft), mix(weft, warp, top) * shade, visible);
    let normal = normalize(vec3f(visible * sin(local * pi) * vec2f(top, 1.0 - top) * 0.6, 1.0));
    return FibreSurface(rgb, 0.76 - 0.11 * detail, normal);
}

// Distribution of strand directions on groomed fur or brushed fabric.
// Vectors point away from the surface. Combing direction is in world space.
fn fibre_sheen(n: vec3f, v: vec3f, l: vec3f, comb: vec3f, gloss: f32) -> f32 {
    let axis = comb - n * dot(comb, n);
    let tangent = axis * inverseSqrt(max(dot(axis, axis), 1e-6));
    let halfSum = v + l;
    let h = halfSum * inverseSqrt(max(dot(halfSum, halfSum), 1e-6));
    let tilt = dot(tangent, h) - 0.12;
    let lobe = exp2(-tilt * tilt * mix(6.0, 134.0, saturate(gloss)));
    let edge = pow(1.0 - saturate(dot(n, v)), 3.0);
    return lobe * (0.08 + 0.92 * edge) * saturate(dot(n, l)) * dot(tangent, tangent);
}
