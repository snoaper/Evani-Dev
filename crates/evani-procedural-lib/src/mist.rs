//! Ground mist (`sky-ground-mist`, Evani.commons column 205): a low layer of
//! white mist lying on the ground, worked out for every pixel by marching the
//! view ray through it. One full-screen game pass after the opaque 3D.
//!
//! What it draws, in the order the picture shows it:
//! - **A low layer with a soft top.** The mist is even up to a little under
//!   its top (`top`, metres over the placement's floor) and thins to nothing
//!   over `soft` of that height, so blocks standing in it are veiled at their
//!   feet and their heads rise clear and crisp.
//! - **Thin round the viewer.** Within `clear` metres of the eye the layer is
//!   only `near_top` deep and `edge` as dense: the near ground shows through a
//!   thin, wispy edge and things a few steps away stand half sunk in it.
//!   From `clear` out to four times it the layer rises to its full top.
//! - **A white band at the horizon.** The density is summed along the ray,
//!   so it builds with distance: the far ground and the feet of far pillars are
//!   lost in a dense band along the horizon, while their upper parts stand
//!   over it.
//! - **Uneven.** Slow drifting noise lifts and drops the top (`uneven`) and
//!   makes the mist thicker here and thinner there (`patch`), so it never
//!   reads as a flat sheet.
//! - **Its light.** `color` is the mist's lit top; deeper in the layer it is
//!   darker (`shade`), so looking down into it is greyer than along its top.
//! - **Drawn swirls** (`swirl`, a drawn style's): fine pale lines curling over
//!   the near ground in patches, the wisps a pen draws in thin mist.
//! - **The pen under it** (`ink`, `hatch`, a drawn style's): ink outlines and
//!   creases from the scene's depth, and short hatching strokes on upright
//!   faces, drawn before the mist so the mist covers them as it covers the
//!   thing.
//!
//! The pass is off until the asset's `density` is above 0: the asset's own
//! defaults keep the low flattened puffs it always had (its CPU mesh), and a
//! style's recipe ([`recipe`]; Gothic Hand-Drawn, [`gothic`]) turns the pass
//! on and the puffs off.
//!
//! Written fresh. The ideas are the usual ones: a height-limited density
//! marched along the view ray with drifting value noise for its top and
//! patches, and ink lines from depth discontinuities.

use evani_core::ecs::World;
use evani_core::params::{ParamId, ParamRegistry};
use evani_core::plugin::{EngineModule, PluginContext, PluginError};
use evani_procedural::{ProcScene, Registry};
use evani_render::game_pass::{self, GamePass, GamePasses, PassParam, Stage};

/// The asset's feature.
pub const FEATURE: &str = "sky-ground-mist";
/// The mist pass; its live params are `procedural.ground_mist.*`.
pub const PASS: &str = "procedural.ground_mist";
/// The asset's live params (`procedural.sky.ground_mist.*`).
const ASSET_P: &str = "procedural.sky.ground_mist";

/// The Gothic Hand-Drawn art style's id (kits/evani-kit-material-view/data/styles.json).
pub const GOTHIC: &str = "WK16";
/// The art styles the mist has a recipe for: Cinematic Realism (the asset's
/// own defaults: the puffs) and Gothic Hand-Drawn (`WK16`, column 205).
pub const STYLES: &[&str] = &[evani_procedural::style::REALISM, GOTHIC];

/// The asset's own defaults: the pass off (density 0), the puffs on.
pub const PUFFS: f32 = 40.0;
pub const DENSITY: f32 = 0.0;
pub const TOP: f32 = 1.8;
pub const NEAR_TOP: f32 = 0.6;
pub const CLEAR: f32 = 5.0;
pub const COLOR: [f32; 3] = [0.82, 0.84, 0.86];

/// The pass's defaults.
pub const EDGE: f32 = 0.25;
pub const SOFT: f32 = 0.5;
pub const UNEVEN: f32 = 0.35;
pub const PATCH: f32 = 0.5;
pub const SIZE: f32 = 9.0;
pub const SHADE: f32 = 0.35;
pub const DRIFT: f32 = 0.3;
pub const SWIRL: f32 = 0.0;
pub const SWIRL_SIZE: f32 = 2.2;
pub const SWIRL_FAR: f32 = 22.0;
pub const INK: f32 = 0.0;
pub const INK_FADE: f32 = 70.0;
pub const HATCH: f32 = 0.0;
pub const GRAIN: f32 = 0.006;

/// The Gothic recipe's values (see [`gothic`]): fitted to the locked
/// reference (e29ecdad) on its own staging.
pub const GOTHIC_DENSITY: f32 = 0.07;
pub const GOTHIC_TOP: f32 = 1.6;
pub const GOTHIC_NEAR_TOP: f32 = 0.55;
pub const GOTHIC_CLEAR: f32 = 5.0;
/// A cool white, a breath of blue as the style's washes have.
pub const GOTHIC_COLOR: [f32; 3] = [0.90, 0.95, 1.10];
pub const GOTHIC_EDGE: f32 = 0.3;
pub const GOTHIC_SHADE: f32 = 0.45;
pub const GOTHIC_SWIRL: f32 = 0.42;
pub const GOTHIC_INK: f32 = 0.85;
pub const GOTHIC_HATCH: f32 = 0.18;
/// A more uneven top, and tighter swirls, as the picture draws them.
pub const GOTHIC_UNEVEN: f32 = 0.45;
pub const GOTHIC_SWIRL_SIZE: f32 = 1.15;

/// The mist in Cinematic Realism: the asset's and the pass's own defaults
/// (the puffs, the pass off), every name the Gothic recipe sets, so a game
/// switches styles by setting the other list.
pub fn realism() -> Vec<(String, evani_core::params::ParamValue)> {
    use evani_core::params::ParamValue::{Color, F32};
    let a = |n: &str| format!("{ASSET_P}.{n}");
    let p = |n: &str| format!("{PASS}.{n}");
    vec![
        (a("puffs"), F32(PUFFS)),
        (a("density"), F32(DENSITY)),
        (a("top"), F32(TOP)),
        (a("near_top"), F32(NEAR_TOP)),
        (a("clear"), F32(CLEAR)),
        (a("color"), Color(COLOR)),
        (p("edge"), F32(EDGE)),
        (p("soft"), F32(SOFT)),
        (p("uneven"), F32(UNEVEN)),
        (p("patch"), F32(PATCH)),
        (p("size"), F32(SIZE)),
        (p("shade"), F32(SHADE)),
        (p("drift"), F32(DRIFT)),
        (p("swirl"), F32(SWIRL)),
        (p("swirl_size"), F32(SWIRL_SIZE)),
        (p("swirl_far"), F32(SWIRL_FAR)),
        (p("ink"), F32(INK)),
        (p("ink_fade"), F32(INK_FADE)),
        (p("hatch"), F32(HATCH)),
        (p("grain"), F32(GRAIN)),
    ]
}

/// The mist in Gothic Hand-Drawn (`WK16`, column 205): a cool white layer
/// about knee deep round the viewer and head high from ~25 m out, its top
/// soft and uneven; the near cubes half sunk in its thin wispy edge, a 2 m
/// block 30 m out mostly veiled, and a dense white band along the horizon
/// that hides the feet of the far pillars; fine pale swirls drawn over the
/// near ground, and the style's ink outlines and hatching on the blocks
/// under it. No puffs.
pub fn gothic() -> Vec<(String, evani_core::params::ParamValue)> {
    use evani_core::params::ParamValue::{Color, F32};
    let a = |n: &str| format!("{ASSET_P}.{n}");
    let p = |n: &str| format!("{PASS}.{n}");
    let set: Vec<(String, evani_core::params::ParamValue)> = vec![
        (a("puffs"), F32(0.0)),
        (a("density"), F32(GOTHIC_DENSITY)),
        (a("top"), F32(GOTHIC_TOP)),
        (a("near_top"), F32(GOTHIC_NEAR_TOP)),
        (a("clear"), F32(GOTHIC_CLEAR)),
        (a("color"), Color(GOTHIC_COLOR)),
        (p("edge"), F32(GOTHIC_EDGE)),
        (p("shade"), F32(GOTHIC_SHADE)),
        (p("swirl"), F32(GOTHIC_SWIRL)),
        (p("swirl_size"), F32(GOTHIC_SWIRL_SIZE)),
        (p("uneven"), F32(GOTHIC_UNEVEN)),
        (p("ink"), F32(GOTHIC_INK)),
        (p("hatch"), F32(GOTHIC_HATCH)),
    ];
    realism().into_iter().map(|(n, v)| match set.iter().find(|(m, _)| *m == n) {
        Some((_, w)) => (n, *w),
        None => (n, v),
    }).collect()
}

/// The mist's recipe for art style `style`: Gothic's ([`GOTHIC`]) or else
/// Realism's (the asset's own defaults, and the fallback for every other style).
pub fn recipe(style: &str) -> Vec<(String, evani_core::params::ParamValue)> {
    if style == GOTHIC { gothic() } else { realism() }
}

/// The asset: a plain function asset that lists the mist's styles (its look
/// per style is a param recipe, [`recipe`]; its CPU output is the same).
pub struct Styled(pub evani_procedural::FnAsset);

impl evani_procedural::ProcAsset for Styled {
    fn info(&self) -> &evani_procedural::AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[evani_procedural::ParamSpec] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        STYLES
    }

    fn generate(&self, values: &evani_procedural::Values, seed: u64, style: &str) -> evani_procedural::Output {
        self.0.generate(values, seed, style)
    }
}

/// The layer's shape, as the pass reads it (the asset's `density`, `top`,
/// `near_top` and `clear`, the pass's `edge`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    pub density: f32,
    pub top: f32,
    pub near_top: f32,
    pub clear: f32,
    pub edge: f32,
}

/// The Gothic recipe's layer ([`gothic`]).
pub const GOTHIC_LAYER: Layer = Layer { density: GOTHIC_DENSITY, top: GOTHIC_TOP, near_top: GOTHIC_NEAR_TOP, clear: GOTHIC_CLEAR, edge: GOTHIC_EDGE };

impl Layer {
    /// How much of a ray's light the layer lets through, along the ground at
    /// height `y` from `l0` to `l1` metres out (no noise, no soft top): the
    /// pass's own sum for a level ray, for tests and kits that want the number.
    pub fn left_level(&self, l0: f32, l1: f32, y: f32) -> f32 {
        let steps = 400;
        let mut tau = 0.0;
        for i in 0..steps {
            let r = l0 + (l1 - l0) * (i as f32 + 0.5) / steps as f32;
            tau += self.density_at(r, y) * (l1 - l0) / steps as f32;
        }
        (-tau).exp()
    }

    /// The layer's density (1/m) at `r` metres from the eye and `y` over the
    /// floor, without noise and with a hard top (the pass's shape).
    pub fn density_at(&self, r: f32, y: f32) -> f32 {
        let clear = self.clear.max(0.1);
        let s = smooth((r - clear) / (3.0 * clear));
        let h = self.near_top + (self.top - self.near_top) * s;
        let near = self.edge + (1.0 - self.edge) * smooth((r - 0.5 * clear) / (1.5 * clear));
        if y < h { self.density * near } else { 0.0 }
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The data records the pass reads (colour and switch; density, top, near
/// top, floor; clear, held clock).
const HEADER: usize = 3;

const MIST_WGSL: &str = "
// The farthest the mist is marched (m); past it the ray is all mist or sky.
const GM_FAR: f32 = 3000.0;
const GM_STEPS: i32 = 56;

// A lattice point's value, 0 to 1 (whole-number hashing).
fn gm_cell(q: vec2<i32>) -> f32 {
    let u = bitcast<vec2<u32>>(q);
    var h = u.x * 0x9e3779b1u + u.y * 0x85ebca77u + 0x27d4eb2fu;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    h = h ^ (h >> 15u);
    return f32(h >> 8u) * (1.0 / 16777216.0);
}

// Smooth value noise on the ground plane, 0 to 1.
fn gm_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    let q = vec2<i32>(i);
    let a = mix(gm_cell(q), gm_cell(q + vec2<i32>(1, 0)), u.x);
    let b = mix(gm_cell(q + vec2<i32>(0, 1)), gm_cell(q + vec2<i32>(1, 1)), u.x);
    return mix(a, b, u.y);
}

// Three octaves, each turned, 0 to 1.
fn gm_fbm(p: vec2<f32>) -> f32 {
    var s = 0.0;
    var w = 0.5;
    var q = p;
    for (var i = 0; i < 3; i++) {
        s += w * gm_noise(q);
        q = vec2<f32>(q.x * 1.6 - q.y * 1.2, q.x * 1.2 + q.y * 1.6) + vec2<f32>(5.2, 1.3);
        w *= 0.5;
    }
    return s / 0.875;
}

// White noise per pixel, 0 to 1.
fn gm_white(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.5453);
}

// The clock: the held moment when the host holds one, else the frame's.
fn gm_time() -> f32 {
    return select(frame.camera.w, data[2].z, data[2].y > 0.5);
}

// The mist at a point: its density (1/m) and how high in the layer it is (0
// at the floor, 1 at the top).
fn gm_at(p: vec3<f32>, eye: vec2<f32>, wind: vec2<f32>) -> vec2<f32> {
    let k = data[1];
    let clear = max(data[2].x, 0.1);
    let h = p.y - k.w;
    let r = length(p.xz - eye);
    let n = gm_fbm((p.xz + wind) / max(param_size(), 0.1));
    let grow = smoothstep(clear, 4.0 * clear, r);
    let top = max(mix(k.z, k.y, grow) * (1.0 + param_uneven() * (2.0 * n - 1.0)), 0.05);
    let soft = max(param_soft(), 0.02) * top;
    let body = 1.0 - smoothstep(top - soft, top + 0.5 * soft, h);
    let near = mix(param_edge(), 1.0, smoothstep(0.5 * clear, 2.0 * clear, r));
    let m = gm_fbm((p.xz - 0.6 * wind) / max(0.45 * param_size(), 0.1) + vec2<f32>(17.3, 4.1));
    let thick = max(1.0 + param_patch() * (2.0 * m - 1.0), 0.0);
    return vec2<f32>(k.x * body * near * thick, clamp(h / top, 0.0, 1.0));
}

// The highest the layer's top reaches anywhere (m over the floor).
fn gm_ceiling() -> f32 {
    let k = data[1];
    return max(k.y, k.z) * (1.0 + param_uneven()) * (1.0 + 0.5 * max(param_soft(), 0.02)) + 0.05;
}

// The scene's distance from the eye at pixel `q` (far: the sky).
fn gm_dist(q: vec2<i32>, ro: vec3<f32>) -> f32 {
    let last = vec2<i32>(frame.size.xy) - vec2<i32>(1);
    let c = clamp(q, vec2<i32>(0), last);
    let d = textureLoad(depth, c, 0);
    if (d <= 0.0) { return 1e6; }
    let uv = (vec2<f32>(c) + vec2<f32>(0.5)) * frame.size.zw;
    return length(world_at(uv, d) - ro);
}

// The pen: ink outlines (a jump in distance) and creases (a bend in it) from
// the scene's depth, fading out with distance; 0 to 1.
fn gm_ink(px: vec2<f32>, ro: vec3<f32>) -> f32 {
    let p = vec2<i32>(px);
    let c = gm_dist(p, ro);
    let l = gm_dist(p + vec2<i32>(-1, 0), ro);
    let r = gm_dist(p + vec2<i32>(1, 0), ro);
    let u = gm_dist(p + vec2<i32>(0, -1), ro);
    let d = gm_dist(p + vec2<i32>(0, 1), ro);
    let near = min(min(c, min(l, r)), min(u, d));
    if (near > 1e5) { return 0.0; }
    let jump = max(max(abs(l - c), abs(r - c)), max(abs(u - c), abs(d - c))) / near;
    var e = smoothstep(0.05, 0.12, jump);
    if (c < 1e5 && l < 1e5 && r < 1e5 && u < 1e5 && d < 1e5) {
        let eps = 0.0005 * c;
        let bh = abs((r - c) - (c - l)) / (abs(r - c) + abs(c - l) + eps);
        let bv = abs((d - c) - (c - u)) / (abs(d - c) + abs(c - u) + eps);
        e = max(e, smoothstep(0.35, 0.7, max(bh, bv)));
    }
    return e * (1.0 - smoothstep(0.5 * param_ink_fade(), param_ink_fade(), near));
}

// The pen's hatching on upright faces: short diagonal strokes in broken
// runs, fading with distance; 0 to 1.
fn gm_hatch(uv: vec2<f32>, px: vec2<f32>, dz: f32, ro: vec3<f32>) -> f32 {
    let last = vec2<i32>(frame.size.xy) - vec2<i32>(1);
    let zr = textureLoad(depth, min(vec2<i32>(px) + vec2<i32>(1, 0), last), 0);
    let zd = textureLoad(depth, min(vec2<i32>(px) + vec2<i32>(0, 1), last), 0);
    if (zr <= 0.0 || zd <= 0.0) { return 0.0; }
    let p = world_at(uv, dz);
    let pr = world_at(uv + vec2<f32>(frame.size.z, 0.0), zr);
    let pd = world_at(uv + vec2<f32>(0.0, frame.size.w), zd);
    let n = normalize(cross(pr - p, pd - p) + vec3<f32>(1e-6));
    let upright = 1.0 - smoothstep(0.3, 0.6, abs(n.y));
    let dist = length(p - ro);
    let fade = 1.0 - smoothstep(0.3 * param_ink_fade(), 0.8 * param_ink_fade(), dist);
    let k = (px.x + 0.55 * px.y) / 7.0;
    let s = abs(fract(k) - 0.5);
    let line = 1.0 - smoothstep(0.06, 0.16, s);
    let run = smoothstep(0.45, 0.65, gm_noise(vec2<f32>(floor(k) * 3.7, px.y / 26.0)));
    return line * run * upright * fade;
}

// The drawn swirls over the near ground: fine pale lines along the contours
// of a twisted noise on a plane just over the floor, in patches; 0 to 1.
fn gm_swirl(ro: vec3<f32>, rd: vec3<f32>, l: f32, pix: f32, wind: vec2<f32>) -> f32 {
    let k = data[1];
    if (rd.y > -0.01) { return 0.0; }
    let t = (ro.y - (k.w + 0.12)) / -rd.y;
    if (t > l) { return 0.0; }
    let p = ro + rd * t;
    let r = length(p.xz - ro.xz);
    let clear = max(data[2].x, 0.1);
    let win = smoothstep(1.05 * clear, 1.4 * clear, r) * (1.0 - smoothstep(0.5 * param_swirl_far(), param_swirl_far(), r));
    if (win <= 0.0) { return 0.0; }
    let size = max(param_swirl_size(), 0.1);
    let q = (p.xz + 0.5 * wind) / size;
    let w = vec2<f32>(gm_fbm(0.6 * q + vec2<f32>(3.1, 0.7)), gm_fbm(0.6 * q + vec2<f32>(7.7, 2.9))) - vec2<f32>(0.5);
    let e = 0.02;
    let f = gm_fbm(q + 3.0 * w);
    let fx = gm_fbm(q + vec2<f32>(e, 0.0) + 3.0 * w);
    let fz = gm_fbm(q + vec2<f32>(0.0, e) + 3.0 * w);
    let grad = length(vec2<f32>(fx - f, fz - f)) / (e * size);
    let bands = 4.0;
    let c = fract(f * bands);
    let dw = min(c, 1.0 - c) / (bands * max(grad, 1e-4));
    // A soft stroke about two pixels wide with a faint wash round it, its
    // weight rising and falling along the line (a brush, not a pen).
    let foot = max(t * pix / sqrt(max(-rd.y, 0.02)), 1e-5);
    let x = dw / foot;
    let weight = 0.45 + 0.55 * gm_noise(q * 2.3 + vec2<f32>(1.7, 8.1));
    let line = (exp(-x * x / 1.4) + 0.2 * exp(-x * x / 30.0)) * weight;
    let m = smoothstep(0.45, 0.66, gm_fbm(0.35 * q + vec2<f32>(11.3, 5.9)));
    return line * win * m;
}

fn pass_main(uv: vec2<f32>, px: vec2<f32>) -> vec4<f32> {
    let here = textureSampleLevel(scene, samp, uv, 0.0);
    let head = data[0];
    if (head.w < 0.5) { return here; }
    let k = data[1];
    let ro = frame.camera.xyz;
    let rd = view_ray(uv);
    let dz = textureLoad(depth, vec2<i32>(px), 0);
    var l = GM_FAR;
    if (dz > 0.0) { l = min(length(world_at(uv, dz) - ro), GM_FAR); }
    let t = gm_time();
    let wind = vec2<f32>(0.94, 0.34) * (param_drift() * t);
    // The pen first, under the mist.
    var seen = here.rgb;
    if (param_ink() > 0.0) {
        seen *= 1.0 - param_ink() * gm_ink(px, ro);
    }
    if (param_hatch() > 0.0 && dz > 0.0) {
        seen *= 1.0 - param_hatch() * gm_hatch(uv, px, dz, ro);
    }
    // March the ray through the layer: steps growing with distance, jittered
    // per pixel; a ray climbing over the layer's highest top stops.
    let ceiling = k.w + gm_ceiling();
    let t0 = 0.2;
    let ratio = max(l / t0, 1.0001);
    let jitter = gm_white(px);
    var tr = 1.0;
    var light = vec3<f32>(0.0);
    var prev = 0.0;
    for (var i = 0; i < GM_STEPS; i++) {
        let tt = t0 * pow(ratio, (f32(i) + jitter) / f32(GM_STEPS));
        let dt = tt - prev;
        prev = tt;
        let p = ro + rd * tt;
        if (p.y > ceiling) {
            if (rd.y >= 0.0) { break; }
            continue;
        }
        let m = gm_at(p, ro.xz, wind);
        if (m.x > 0.0) {
            let a = 1.0 - exp(-m.x * dt);
            let lit = mix(1.0 - param_shade(), 1.0, sqrt(m.y));
            light += tr * a * lit * head.rgb;
            tr *= 1.0 - a;
            if (tr < 0.003) { break; }
        }
    }
    // The last stretch to the end of the ray (the step grid ends at l).
    var col = seen * tr + light;
    // The drawn swirls: pale lines in the thin mist over the near ground.
    if (param_swirl() > 0.0) {
        let pix = length(view_ray(uv + vec2<f32>(frame.size.z, 0.0)) - rd);
        let s = gm_swirl(ro, rd, l, pix, wind) * param_swirl();
        col = mix(col, head.rgb * (1.0 - 0.5 * param_shade()), clamp(s, 0.0, 1.0));
    }
    let grain = (gm_white(px + vec2<f32>(3.7, 1.9)) + gm_white(px + vec2<f32>(17.3, 5.7)) - 1.0) * param_grain();
    return vec4<f32>(max(col + vec3<f32>(grain * (1.0 - tr)), vec3<f32>(0.0)), here.a);
}
";

/// Draws the placed mist (hosted by the procedural module).
#[derive(Debug, Default)]
pub struct GroundMist {
    /// Whether the pass is in (a build or app without the render module has
    /// none, and nothing is drawn).
    ready: bool,
    /// The param revision, the placed mist's floor and the held clock the
    /// data was made for.
    made_at: Option<(u64, Option<f32>, Option<f64>)>,
    /// The asset's own params (only their changes remake the data).
    ids: Vec<ParamId>,
}

impl GroundMist {
    pub fn new() -> Self {
        Self::default()
    }

    /// The pass's data for a mist placed with its floor at `floor` (none
    /// placed, switched off or a density of 0: the pass draws nothing), its
    /// drift held at `held` seconds when the host holds the clock.
    fn data(world: &World, floor: Option<f32>, held: Option<f64>) -> Vec<[f32; 4]> {
        let mut d = vec![[0.0; 4]; HEADER];
        if let (Some(floor), Some(registry), Some(reg)) = (floor, world.try_res::<Registry>(), world.try_res::<ParamRegistry>())
            && registry.is_on(&reg, FEATURE)
            && let Some((v, _)) = registry.values(&reg, FEATURE)
            && v.f("density") > 0.0
        {
            let c = v.color("color");
            d[0] = [c[0], c[1], c[2], 1.0];
            d[1] = [v.f("density"), v.f("top").max(0.05), v.f("near_top").max(0.05), floor];
            d[2] = [v.f("clear").max(0.1), if held.is_some() { 1.0 } else { 0.0 }, held.unwrap_or(0.0) as f32, 0.0];
        }
        d
    }
}

impl EngineModule for GroundMist {
    fn id(&self) -> &'static str {
        "evani.module.procedural.mist"
    }

    fn label(&self) -> &'static str {
        "procedural-mist"
    }

    fn build(&mut self, ctx: &mut PluginContext) -> Result<(), PluginError> {
        if ctx.world.try_res::<GamePasses>().is_none() {
            return Ok(());
        }
        game_pass::add(
            ctx,
            GamePass::fullscreen(PASS, MIST_WGSL)
                .at(Stage::AfterOpaque)
                .reads("scene", "hdr")
                .reads_depth("depth")
                .param(PassParam::f32("edge", EDGE, 0.0, 1.0).describe("How dense the mist's thin edge round the viewer is, as a share of its full density"))
                .param(PassParam::f32("soft", SOFT, 0.02, 1.0).describe("How soft the mist's top is: the share of its height over which it thins to clear air"))
                .param(PassParam::f32("uneven", UNEVEN, 0.0, 0.9).describe("How uneven the mist's top is (a share of its height lifted and dropped by slow noise)"))
                .param(PassParam::f32("patch", PATCH, 0.0, 1.0).describe("How patchy the mist is: thicker here, thinner there (0: even)"))
                .param(PassParam::f32("size", SIZE, 0.5, 100.0).describe("The size of the mist's slow swells and patches (m)"))
                .param(PassParam::f32("shade", SHADE, 0.0, 0.9).describe("How much darker the mist is deep in the layer than at its lit top"))
                .param(PassParam::f32("drift", DRIFT, 0.0, 5.0).describe("How fast the mist drifts on the wind (m/s; 0: still)"))
                .param(PassParam::f32("swirl", SWIRL, 0.0, 1.0).describe("Drawn swirls: fine pale lines curling over the near ground in patches (a drawn style's; 0: none)"))
                .param(PassParam::f32("swirl_size", SWIRL_SIZE, 0.2, 20.0).describe("The swirls' size (m)"))
                .param(PassParam::f32("swirl_far", SWIRL_FAR, 2.0, 200.0).describe("How far out the swirls are drawn (m)"))
                .param(PassParam::f32("ink", INK, 0.0, 1.0).describe("The pen's ink outlines and creases on things under the mist (a drawn style's; 0: none)"))
                .param(PassParam::f32("ink_fade", INK_FADE, 5.0, 1000.0).describe("How far out the ink lines and hatching are drawn (m)"))
                .param(PassParam::f32("hatch", HATCH, 0.0, 1.0).describe("The pen's hatching strokes on upright faces (a drawn style's; 0: none)"))
                .param(PassParam::f32("grain", GRAIN, 0.0, 0.05).describe("A fine grain that keeps the mist's gradients from showing as bands (0: none)")),
        )?;
        self.ready = true;
        Ok(())
    }

    fn frame(&mut self, world: &mut World) {
        if !self.ready {
            return;
        }
        if self.ids.is_empty()
            && let (Some(registry), Some(reg)) = (world.try_res::<Registry>(), world.try_res::<ParamRegistry>())
        {
            self.ids = registry.param_names(FEATURE).iter().filter_map(|n| reg.id(n)).collect();
        }
        let held = crate::clock::held(world);
        let (rev, changed, floor) = {
            let Some(scene) = world.try_res::<ProcScene>() else {
                return;
            };
            let reg = world.res::<ParamRegistry>();
            let floor = scene.placements.iter().find(|p| p.feature == FEATURE).map(|p| p.position[1]);
            let changed = self.made_at.is_none_or(|(r, _, _)| reg.any_changed_since(&self.ids, r));
            (reg.revision(), changed, floor)
        };
        if changed || self.made_at.is_none_or(|(_, f, h)| f != floor || h != held) {
            let data = Self::data(world, floor, held);
            if let Some(mut gp) = world.try_res_mut::<GamePasses>()
                && let Some(d) = gp.data_mut(PASS)
            {
                d.clone_from(&data);
            }
            self.made_at = Some((rev, floor, held));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each style's recipe sets the same names; Realism is the asset's own
    /// defaults (the puffs, the pass off) and the fallback for every other
    /// style; Gothic turns the pass on, the puffs off and the pen on.
    #[test]
    fn the_styles_recipes_set_the_same_names() {
        use evani_core::params::ParamValue::{Color, F32};
        let (r, g) = (recipe(evani_procedural::style::REALISM), recipe(GOTHIC));
        assert_eq!(r.iter().map(|(n, _)| n).collect::<Vec<_>>(), g.iter().map(|(n, _)| n).collect::<Vec<_>>());
        assert_eq!(recipe("WK08"), r);
        assert!(r.iter().all(|(n, _)| n.starts_with(PASS) || n.starts_with(ASSET_P)));
        let get = |v: &[(String, evani_core::params::ParamValue)], n: &str| v.iter().find(|(m, _)| m.ends_with(n)).map(|(_, x)| *x);
        assert_eq!(get(&r, ".density"), Some(F32(0.0)), "the asset's own look keeps the pass off");
        assert_eq!(get(&r, ".puffs"), Some(F32(PUFFS)));
        assert_eq!(get(&g, ".puffs"), Some(F32(0.0)));
        assert!(matches!(get(&g, ".density"), Some(F32(x)) if x > 0.0));
        for on in [".swirl", ".ink", ".hatch"] {
            assert!(matches!(get(&g, on), Some(F32(x)) if x > 0.0), "{on}: the Gothic mist is drawn with a pen");
            assert_eq!(get(&r, on), Some(F32(0.0)), "{on}: off in every other style");
        }
        let Some(Color(c)) = get(&g, ".color") else { panic!("colour") };
        assert!(c[0] > 0.8 && c[1] >= c[0] && c[2] > c[1] && c[2] - c[0] < 0.25, "a cool white: {c:?}");
        assert_eq!(STYLES, &[evani_procedural::style::REALISM, GOTHIC]);
    }

    /// The Gothic mist on its staging's rows: knee deep round the viewer,
    /// about head high from ~25 m out; the near cubes' feet only thinly
    /// veiled, a block's foot 30 m out mostly lost, the far ground gone in
    /// the band, and every pillar top over the layer clear.
    #[test]
    fn the_gothic_mist_veils_its_rows_as_its_picture() {
        let at = |l: f32, y: f32| 1.0 - GOTHIC_LAYER.left_level(0.0, l, y);
        assert!(at(7.0, 0.2) < 0.35, "the near cubes stand in its thin edge: {}", at(7.0, 0.2));
        assert!(at(7.0, 0.2) > 0.05, "but they are in it: {}", at(7.0, 0.2));
        assert!(at(30.0, 0.5) > 0.7, "the middle block mostly veiled: {}", at(30.0, 0.5));
        assert!(at(300.0, 0.5) > 0.999, "the band at the horizon");
        assert_eq!(at(30.0, 3.0), 0.0, "the middle pillar's head is clear");
        assert_eq!(at(150.0, 4.0), 0.0, "the far pillars' heads are clear");
        // It grows from knee deep to head high.
        assert!(Layer { density: 1.0, ..GOTHIC_LAYER }.density_at(2.0, 1.0) == 0.0);
        assert!(Layer { density: 1.0, ..GOTHIC_LAYER }.density_at(40.0, 1.5) > 0.99);
    }

    /// The gate for game passes: the mist pass is accepted and its whole WGSL
    /// module compiles.
    #[test]
    fn the_mist_pass_checks_clean() {
        let mut a = evani_core::App::new("t").with_module(evani_render::RenderModule::new()).with_module(crate::module());
        a.start();
        let n = game_pass::check(&a.world);
        assert!(matches!(n, Ok(k) if k >= 1), "{n:?}");
        assert!(a.world.res::<GamePasses>().pass(PASS).is_some());
    }

    /// Not placed, or at the asset's own defaults (density 0), the pass gets
    /// nothing and draws nothing.
    #[test]
    fn the_pass_is_off_by_default() {
        let mut a = evani_core::App::new("t").with_module(evani_render::RenderModule::new()).with_module(crate::module());
        a.start();
        assert!(GroundMist::data(&a.world, None, None).iter().all(|r| *r == [0.0; 4]));
        assert!(GroundMist::data(&a.world, Some(0.0), None).iter().all(|r| *r == [0.0; 4]));
        assert!(MIST_WGSL.contains("select(frame.camera.w, data[2].z, data[2].y > 0.5)"), "the drift goes through the held clock");
    }
}
