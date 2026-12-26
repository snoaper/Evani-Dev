//! The shader side of lamps: the light code [`splice`] puts into the forward
//! module in place of the plain point-light code of `gpu/lights.rs`, and the
//! binning pass that goes with it ([`bin_wgsl`]). Kept apart from the GPU code
//! so naga checks every variant natively.

/// Lamps the shader's list holds: as many as the light list.
#[cfg(feature = "clustered")]
pub const MAX_LAMPS: usize = 256;
#[cfg(not(feature = "clustered"))]
pub const MAX_LAMPS: usize = crate::light::MAX_LINEAR;

/// The lit surface stages' light line (shaders/model_lit.wgsl and
/// model_lit_layers.wgsl), and what it becomes: the same diffuse term, plus
/// the lamps' highlights. One line stays one line, so compiler messages keep
/// pointing at the right place.
#[cfg(all(feature = "look-surface", not(feature = "relief")))]
const LIT_HOOK: &str = "var c = diff_col * (ambient + lit_points(in.world, n, in.pos) + sun_rgb * direct)";
#[cfg(all(feature = "look-surface", not(feature = "relief")))]
const LIT_HOOKED: &str = "let lamplight = lamp_lights(in.world, n, g, in.pos, LampSurface(v, ndv, base.rgb, rough, metal)); var c = lamplight.shine * direct_occ + diff_col * (ambient + lamplight.diffuse + sun_rgb * direct)";

/// The highlight of one lamp: the look's own sun highlight.
#[cfg(all(feature = "look-surface", not(feature = "relief")))]
const LOBE_WGSL: &str = r"
fn lamp_lobe(ndh: f32, ndl: f32, s: LampSurface) -> vec3<f32> {
    return slot_specular(ndh, ndl, s.ndv, s.rough, s.metal, s.base);
}
fn lamp_lights(p: vec3<f32>, n: vec3<f32>, g: vec3<f32>, frag: vec4<f32>, s: LampSurface) -> LampLight {
    return lamp_sum(p, n, g, frag, s, true);
}
";
/// A module without the lit surface pass has no highlights.
#[cfg(not(feature = "kit-surface"))]
const NO_LOBE_WGSL: &str = r"
fn lamp_lobe(ndh: f32, ndl: f32, s: LampSurface) -> vec3<f32> {
    return vec3<f32>(0.0);
}
";
/// Only the surfaces a kit paints itself have them there: the sun's lobe of
/// shaders/kit_surface.wgsl, whose l.h comes from the other three cosines.
#[cfg(feature = "kit-surface")]
const NO_LOBE_WGSL: &str = r"
fn lamp_lobe(ndh: f32, ndl: f32, s: LampSurface) -> vec3<f32> {
    let a = clamp(s.rough * s.rough, 0.002, 1.0);
    let d = ndh * ndh * (a * a - 1.0) + 1.0;
    let vis = 0.5 / max(mix(2.0 * ndl * s.ndv, ndl + s.ndv, a), 1e-4);
    let f0 = mix(vec3<f32>(0.04), s.base, s.metal);
    let x = 1.0 - clamp(0.5 * (ndl + s.ndv) / max(ndh, 1e-3), 0.0, 1.0);
    let x2 = x * x;
    let fresnel = f0 + (1.0 - f0) * (x2 * x2 * x);
    return min(a * a / (3.14159265 * d * d) * vis * ndl * fresnel, vec3<f32>(64.0));
}
";
/// The lit line of a mesh a kit paints itself, once the lights are in, and
/// what [`kit_lights`] makes of it: one walk over the lights gives the
/// diffuse term and the highlights, by the kit's own normal and roughness
/// (matt surfaces get none, as in the sun), and the shadow steps off the
/// mesh's flat side instead of the bent normal.
#[cfg(feature = "kit-surface")]
const KIT_HOOK: &str = "c = base * (frame.ambient.rgb + point_lights(in.world, n, in.pos)";
#[cfg(feature = "kit-surface")]
const KIT_HOOKED: &str = "let lamplight = lamp_sum(in.world, n, normalize(in.normal), in.pos, LampSurface((frame.eye.xyz - in.world) / max(dist, 1e-4), max(ndv, 1e-3), base, kit_nr.w, 0.0), kit_nr.w < 0.99); c = lamplight.shine * (1.0 - smoothstep(0.85, 0.99, kit_nr.w)) + base * (frame.ambient.rgb + lamplight.diffuse";
#[cfg(not(feature = "lamp-shadows"))]
const VIS_WGSL: &str = r"
fn lamp_vis(i: u32, ray: vec3<f32>, inv_dist: f32, far: f32, g: vec3<f32>) -> f32 {
    return 1.0;
}
";
#[cfg(feature = "lamp-shadows")]
const VIS_WGSL: &str = crate::shaders::LAMP_SHADOWS;

/// The light list and how a pixel finds the lights that reach it: the first
/// eight, or with `clustered` its cluster's own list.
#[cfg(not(feature = "clustered"))]
const PATH_WGSL: &str = r"
const LAMP_MAX: u32 = 8u;
struct Lights { info: vec4<f32>, list: array<PointLight, LAMP_MAX> }
@group(3) @binding(0) var<uniform> lights: Lights;
fn lamp_cluster(p: vec3<f32>, frag: vec4<f32>) -> u32 {
    return 0u;
}
fn lamp_count(at: u32) -> u32 {
    return min(u32(lights.info.x), LAMP_MAX);
}
fn lamp_index(at: u32, k: u32) -> u32 {
    return k - 1u;
}
";
#[cfg(feature = "clustered")]
const PATH_WGSL: &str = r"
const LAMP_MAX: u32 = 256u;
const NO_CLUSTER: u32 = 0xffffffffu;
struct LightView { rect: vec4<f32>, eye: vec4<f32>, right: vec4<f32>, up: vec4<f32>, fwd: vec4<f32> }
struct Lights { info: vec4<f32>, views: array<LightView, 4>, list: array<PointLight, LAMP_MAX> }
@group(3) @binding(0) var<uniform> lights: Lights;
@group(3) @binding(1) var<storage, read> clusters: array<u32>;
fn lamp_cluster(p: vec3<f32>, frag: vec4<f32>) -> u32 {
    let views = min(u32(lights.info.y), 4u);
    for (var i = 0u; i < views; i++) {
        let r = lights.views[i].rect;
        if (all(frag.xy >= r.xy) && all(frag.xy < r.xy + r.zw)) {
            let uv = (frag.xy - r.xy) / max(r.zw, vec2<f32>(1.0));
            let tx = min(u32(max(uv.x, 0.0) * 16.0), 15u);
            let ty = min(u32(max(uv.y, 0.0) * 9.0), 8u);
            let z = max(dot(p - lights.views[i].eye.xyz, lights.views[i].fwd.xyz), 1e-4);
            let tz = u32(clamp(floor(log2(z / lights.info.w) * lights.info.z), 0.0, 15.0));
            return (((i * 16u + tz) * 9u + ty) * 16u + tx) * 8u;
        }
    }
    return NO_CLUSTER;
}
fn lamp_count(at: u32) -> u32 {
    if (at == NO_CLUSTER) {
        return min(u32(lights.info.x), 8u);
    }
    return clusters[at] & 0xffu;
}
fn lamp_index(at: u32, k: u32) -> u32 {
    if (at == NO_CLUSTER) {
        return k - 1u;
    }
    return (clusters[at + k / 4u] >> ((k % 4u) * 8u)) & 0xffu;
}
";

/// Put the lamps into a forward-module source: `hook` is the lit shading term
/// of the engine's own stages and `hooked` what it becomes (`gpu/lights.rs`).
/// Every other shader is left as it was.
pub fn splice(src: &mut String, hook: &str, hooked: &str) {
    if !src.contains(hook) {
        return;
    }
    *src = src.replace(hook, hooked);
    #[cfg(all(feature = "look-surface", not(feature = "relief")))]
    let lit = src.contains("fn slot_specular(");
    #[cfg(not(all(feature = "look-surface", not(feature = "relief"))))]
    let lit = false;
    #[cfg(all(feature = "look-surface", not(feature = "relief")))]
    if lit {
        *src = src.replace(LIT_HOOK, LIT_HOOKED);
        src.push_str(LOBE_WGSL);
    }
    if !lit {
        src.push_str(NO_LOBE_WGSL);
    }
    for part in [crate::shaders::LAMPS, VIS_WGSL, PATH_WGSL] {
        src.push('\n');
        src.push_str(part);
    }
}

/// Give the surfaces a kit paints itself (feature `kit-surface`) the lamps'
/// highlights. Runs after [`splice`] and the kit's own splice; a module
/// without either is left as it was.
#[cfg(feature = "kit-surface")]
pub fn kit_lights(src: &mut String) {
    if src.contains(crate::kit_surface::HOOKED_SURFACE) && src.contains("fn lamp_sum(") {
        *src = src.replacen(KIT_HOOK, KIT_HOOKED, 1);
    }
}

/// The light binning pass with the lamps' own balls: a cluster lists a cone
/// only where its ball reaches, not the whole range round the lamp.
#[cfg(feature = "clustered")]
pub fn bin_wgsl(src: &str) -> String {
    let mut out = src
        .replace("let l = lights.list[i];", "let l = lights.list[i]; let ball = select(l.pos_range, lamps.list[i].bound, l.color.w > 0.5);")
        .replace("l.pos_range.xyz - vw.eye.xyz", "ball.xyz - vw.eye.xyz")
        .replace("l.pos_range.w * l.pos_range.w", "ball.w * ball.w");
    // The records as lamps.wgsl declares them, without its functions.
    let decls = crate::shaders::LAMPS;
    let from = decls.find("struct LampShape").unwrap_or(0);
    let to = decls.find("struct LampSurface").unwrap_or(from);
    out.push_str("\nconst LAMP_MAX: u32 = 256u;\n");
    out.push_str(&decls[from..to].replace("@group(3)", "@group(0)"));
    out
}
