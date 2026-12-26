// ---- kit materials (feature `kit-materials`) --------------------------------
// Takes the place of shaders/kit_surface.wgsl's `kit_spec` in the forward
// module: the same sun highlight and faint sky reflection (Google Filament's
// `brdf.fs`, Apache-2.0, as noted there), with the three values the kit's code
// may set. `kit_metal` gives both the colour of the metal, `kit_sky` is the
// share of the sky the point sees. With 0 and 1 it is the same picture.
fn kit_fifth(x: f32) -> f32 {
    let xx = x * x;
    return xx * xx * x;
}

fn kit_spec(n: vec3<f32>, v: vec3<f32>, rough: f32, vis: f32, base: vec3<f32>) -> vec3<f32> {
    let keep = max(1.0 - smoothstep(0.85, 0.99, rough), kit_metal);
    if (keep <= 0.0) {
        return vec3<f32>(0.0);
    }
    let l = frame.light_dir.xyz;
    // At exact backlight the half vector vanishes.
    let half_dir = l + v;
    let h = half_dir * inverseSqrt(max(dot(half_dir, half_dir), 1e-12));
    let ndl = clamp(dot(n, l), 0.0, 1.0);
    let ndh = clamp(dot(n, h), 0.0, 1.0);
    let ndv = clamp(dot(n, v), 1e-3, 1.0);
    let a = min(max(rough * rough, 0.002) + 0.02, 1.0);
    let a2 = a * a;
    let d = ndh * ndh * (a2 - 1.0) + 1.0;
    let dist = a2 / (3.14159265 * d * d);
    let vis_term = 0.5 / max(mix(2.0 * ndl * ndv, ndl + ndv, a), 1e-4);
    let fh = kit_fifth(1.0 - clamp(dot(l, h), 0.0, 1.0));
    let fs = mix(vec3<f32>(0.04), base, kit_metal);
    let sun = frame.light_color.rgb * min(dist * vis_term * ndl * (fs + (1.0 - fs) * fh), vec3<f32>(64.0)) * vis;
    let r = reflect(-v, n);
    let horizon = frame.fog_color.rgb;
    let sky = mix(horizon * 0.8, horizon * vec3<f32>(0.3, 0.55, 1.0), smoothstep(0.0, 0.55, r.y));
    let env_col = mix(horizon * 0.4, sky, smoothstep(-0.2, 0.1, r.y));
    let f0 = mix(vec3<f32>(0.04 + 0.2 * smoothstep(0.35, 0.05, rough)), base, kit_metal);
    let fv = f0 + (1.0 - f0) * kit_fifth(1.0 - ndv);
    let smooth_k = (1.0 - rough) * (1.0 - rough);
    return (sun + env_col * fv * (smooth_k * kit_sky)) * keep;
}
