/// Sharp sun and sky reflections. The matte recipes retain their diffuse
/// bands, while smooth surfaces catch light across both sides of the scene.
pub const BODY: &str = r#"
    let smoothness = 1.0 - clamp(roughness, 0.0, 1.0);
    let cutoff = mix(0.965, 0.996, smoothness);
    let sun = smoothstep(cutoff - 0.005, cutoff + 0.005, n_dot_h);
    let lit_side = smoothstep(0.01, 0.27, n_dot_l);
    let tint = mix(vec3<f32>(1.0, 0.96, 0.86), base, metalness * 0.65);
    let sky_cutoff = mix(0.968, 0.994, smoothness);
    let sky = 0.22 * smoothstep(sky_cutoff - 0.004, sky_cutoff + 0.004, sky_dot_h)
            + 0.069 * smoothstep(sky_cutoff - 0.060, sky_cutoff - 0.015, sky_dot_h);
    let rim = pow(1.0 - clamp(n_dot_v, 0.0, 1.0), 4.0) * 0.11;
    let satin = 0.16 * pow(max(n_dot_h, 0.0), mix(21.0, 61.0, smoothness));
    let edge_catch = 0.58 * smoothstep(0.92,0.986,n_dot_l) * smoothstep(0.46,0.91,1.0-n_dot_v);
    return tint * (sun * 2.15 + satin + edge_catch) * lit_side * pow(smoothness, 2.4)
         + vec3<f32>(0.61, 0.79, 1.0) * (sky + rim) * pow(smoothness, 4.0);
"#;
