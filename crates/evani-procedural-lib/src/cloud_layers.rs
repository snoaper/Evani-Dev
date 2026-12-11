// evani-block mod: feature = "sky-cloud-layers"
// The cloud layers' Gothic Hand-Drawn decks (Evani.commons column 178).
//! Cloud layers in the Gothic Hand-Drawn art style (`sky-cloud-layers`,
//! style `WK16`; Evani.commons column 178): two decks of cloud drawn as an
//! engraving in cold blue-greys, by one full-screen game pass after the
//! opaque 3D. Cinematic Realism keeps the asset's own puffs (sky.rs), drawn
//! as a CPU mesh exactly as before; this pass draws nothing in any other
//! style.
//!
//! What the picture shows, and how each part is made:
//! - **A lower deck of broken rolls** (stratocumulus) on one flat, level
//!   base: a slab `thick` deep over the base height, filled where a warped
//!   noise field rises over a threshold set by the asset's `cover`. Each
//!   view ray is marched through the slab, so a near cloud shows its flat,
//!   darker underside and a far one its rounded, sunlit side and top; the
//!   rolls shrink and crowd together toward the horizon by perspective alone.
//! - **A thin, even, higher veil** (stratus) on its own level `veil` times
//!   higher: streaks of pale lines swirling along the wind over the blue,
//!   seen through the gaps of the deck.
//! - **Drawn with a pen.** The heaps are shaded in a few soft tones (bright
//!   tops, mid-grey sides, dark flat bases) and engraved with lines: contour
//!   lines that curl round each heap, thicker where it is darker; level
//!   strokes along the bases; ink outlines where a heap stands against the
//!   sky or a farther cloud. Every line fades to its mean tone before it gets
//!   finer than a pixel, so the far rows read as fine banding.
//! - **A clearing over the place it is set** (`clear`), so the deck opens
//!   overhead and stands as a band of rolls from mid-sky to the horizon.
//! - **Haze.** Both decks fade into the horizon's colour with distance.
//!
//! [`CloudLayers`] is hosted by the procedural module whenever the asset is
//! compiled in, so a game in the Gothic style that lists the asset and places
//! it once gets the decks; the placement's height plus the asset's `height`
//! times its scale is the deck's base, and every size here is a share of that
//! base (the deck scales with its placement). Its CPU output in this style is
//! [`Output::Module`]: the pass draws it.
//!
//! Written fresh. The ideas are the usual ones: a cloud layer as a slab
//! between two levels found along the view ray, coverage as a thresholded
//! fractal noise, a domain warp for the swirling veil, and line art whose
//! line width carries the tone (hatching and tonal art maps).

use evani_core::ecs::World;
use evani_core::params::{ParamId, ParamRegistry};
use evani_core::plugin::{EngineModule, PluginContext, PluginError};
use evani_procedural::{Output, ProcScene, Registry};
use evani_render::game_pass::{self, GamePass, GamePasses, PassParam, Stage};

/// The asset's feature.
pub const FEATURE: &str = "sky-cloud-layers";
/// The pass; its live params are `procedural.cloud_layers.*`.
pub const PASS: &str = "procedural.cloud_layers";
/// The Gothic Hand-Drawn art style's id (kits/evani-kit-material-view/data/styles.json).
pub const GOTHIC: &str = "WK16";
/// The styles the cloud layers build natively: Cinematic Realism (the puffs,
/// sky.rs) and Gothic Hand-Drawn (this pass).
pub const STYLES: &[&str] = &[evani_procedural::style::REALISM, GOTHIC];

// The pass's defaults: the Gothic decks of the column's locked reference
// (a deck ~1 km up seen from a standing eye, 75 degrees across, tilted up
// about 14 degrees). Sizes are shares of the deck's base height.

/// The deck's depth (share of its base height): how tall the heaps stand.
pub const THICK: f32 = 0.42;
/// The rolls' size (share of the base height).
pub const SIZE: f32 = 0.62;
/// How much the coverage varies over large stretches (0: even).
pub const PATCH: f32 = 0.35;
/// Shifts the cut the cover noise must pass (+: fewer heaps).
pub const BIAS: f32 = -0.03;
/// A heap's rounded flank (in the cover noise's units).
pub const SOFT: f32 = 0.3;
/// How full a heap's dome is (under 1: steep sides, a broad crown).
pub const ROUND: f32 = 0.6;
/// How much each crown is heaped in smaller lobes, and their size (a share
/// of a roll).
pub const LOBES: f32 = 0.45;
pub const LOBE_SIZE: f32 = 0.38;
/// The clearing over the placement (its radius, share of the base height;
/// 0: none).
pub const CLEAR: f32 = 2.3;
/// The veil's height (times the deck's base).
pub const VEIL: f32 = 3.2;
/// How much veil covers the sky (0: none).
pub const VEIL_AMOUNT: f32 = 0.9;
/// The veil's streaks' size (share of the base height).
pub const VEIL_SIZE: f32 = 1.8;
/// How far (share of the base height) the clouds fade into the horizon's
/// colour: they are ~63% gone at this distance.
pub const HAZE: f32 = 16.0;
/// The sunlit tops' brightness (times the asset's `color`).
pub const LIGHT: f32 = 0.8;
/// The heaps' shaded sides (linear).
pub const SHADE: [f32; 3] = [0.30, 0.34, 0.42];
/// The flat bases (linear).
pub const BASE: [f32; 3] = [0.22, 0.25, 0.33];
/// The pen's ink (linear).
pub const INK: [f32; 3] = [0.07, 0.09, 0.14];
/// The veil's streaks (linear).
pub const VEIL_COLOR: [f32; 3] = [0.52, 0.58, 0.68];
/// The colour far clouds fade into (linear): the horizon's.
pub const HORIZON: [f32; 3] = [0.54, 0.60, 0.72];
/// The engraved lines: contour lines across one heap's rise.
pub const HATCH: f32 = 6.0;
/// The lines' width in the darkest tone (share of their spacing); they
/// thin to a fifth of it in the brightest.
pub const HATCH_WIDTH: f32 = 0.4;
/// How dark the engraved lines are (0: none, 1: full ink).
pub const LINES: f32 = 0.6;
/// The outlines' width (pixels) and darkness.
pub const OUTLINE: f32 = 1.4;
pub const OUTLINE_INK: f32 = 0.7;
/// The level strokes under a base: per roll.
pub const BASE_LINES: f32 = 7.0;
/// How much of the veil shows between its lines (0: lines only).
pub const VEIL_FILL: f32 = 0.3;
/// How dark the strokes under the bases are.
pub const BASE_INK: f32 = 0.15;
/// The veil's streak lines, per streak size.
pub const VEIL_LINES: f32 = 12.0;
/// How far the veil swirls (its warp, in its own sizes).
pub const SWIRL: f32 = 3.0;
/// Faint engraved lines across the clear blue (0: none).
pub const SKY_LINES: f32 = 0.05;
/// The wind (m/s at a 1 km base; 0: still).
pub const DRIFT: f32 = 4.0;
/// A fine grain that keeps smooth gradients from banding.
pub const GRAIN: f32 = 0.006;

/// A plain asset that lists Gothic Hand-Drawn too: in that style the pass
/// draws it ([`Output::Module`]); in every other the asset's own puffs.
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

    fn generate(&self, values: &evani_procedural::Values, seed: u64, style: &str) -> Output {
        if style == GOTHIC { Output::Module } else { self.0.generate(values, seed, style) }
    }
}

/// The deck's base height for a placement at height `y` and scale `scale`
/// of the asset's `height` (m).
pub fn base(y: f32, height: f32, scale: f32) -> f32 {
    y + height * scale.max(0.0)
}

/// How far along a ray from `eye_y` going up by `dir_y` per metre the
/// level `level` is (m); `None` when the ray never gets there.
pub fn reach(eye_y: f32, dir_y: f32, level: f32) -> Option<f32> {
    let t = (level - eye_y) / dir_y;
    (dir_y.abs() > 1e-6 && t > 0.0).then_some(t)
}

/// The data records the pass reads.
const HEADER: usize = 4;

const CLOUD_WGSL: &str = "
fn cl_hash(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(0.1031, 0.1030));
    q += dot(q, q.yx + 33.33);
    return fract((q.x + q.y) * q.x);
}
fn cl_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = cl_hash(i);
    let b = cl_hash(i + vec2<f32>(1.0, 0.0));
    let c = cl_hash(i + vec2<f32>(0.0, 1.0));
    let d = cl_hash(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}
fn cl_fbm(p: vec2<f32>, oct: i32) -> f32 {
    var s = 0.0;
    var a = 0.5;
    var n = 0.0;
    var q = p;
    for (var i = 0; i < oct; i++) {
        s += a * cl_noise(q);
        n += a;
        q = mat2x2<f32>(1.6, 1.2, -1.2, 1.6) * q + vec2<f32>(5.3, 1.7);
        a *= 0.5;
    }
    return s / n;
}
// One line every unit of phase: 1 on the line, 0 between; `w` its half
// width (share of the spacing), `d` the phase across one pixel. A line finer
// than a pixel fades to its mean tone.
fn cl_line(phase: f32, w: f32, d: f32) -> f32 {
    let x = abs(fract(phase + 0.5) - 0.5);
    let e = max(d, 1e-4);
    let sharp = 1.0 - smoothstep(w - e, w + e, x);
    return mix(sharp, clamp(2.0 * w, 0.0, 1.0), smoothstep(0.25, 0.6, d));
}
// Where the decks' pattern starts: the placement, carried along x by the
// wind (the frame's clock, or the held one).
fn cl_origin() -> vec2<f32> {
    let tm = select(frame.camera.w, data[3].x, data[2].w > 0.5);
    return data[1].xy + vec2<f32>(param_drift() * data[0].y * 0.001 * tm, 0.0);
}
// The lower deck at a ground point (m): its height share there (0 clear,
// 1 the deck's full depth), rounded into heaps.
fn cl_deck(xz: vec2<f32>, oct: i32) -> f32 {
    let head = data[0];
    let b = head.y;
    let q = (xz - cl_origin()) / max(param_size() * b, 1e-3);
    // Rolls a little longer along the wind (x) than across it.
    let w = q * vec2<f32>(0.8, 1.25);
    let warp = vec2<f32>(cl_fbm(w * 0.45 + vec2<f32>(3.1, 7.2), 2), cl_fbm(w * 0.45 + vec2<f32>(8.3, 1.4), 2)) - 0.5;
    let n = cl_fbm(w + warp * 1.3, min(oct, 3));
    // Broader and thinner stretches of cover.
    let big = cl_noise(q * 0.11 + vec2<f32>(11.0, 4.0)) - 0.5;
    let cover = clamp(head.w + big * param_patch(), 0.02, 1.0);
    // The clearing over the placement (it stays where the deck was set), its
    // edge ragged.
    let clear = param_clear() * b * (0.85 + 0.3 * cl_noise(q * 0.7 + vec2<f32>(2.0, 6.0)));
    var open = 1.0;
    if (clear > 0.0) {
        open = smoothstep(0.7 * clear, 1.2 * clear, length(xz - data[1].xy));
    }
    let thr = mix(0.80, 0.45, cover) + param_bias() + (1.0 - open) * 0.4;
    // Each heap a rounded dome over its footprint...
    let x = clamp((n - thr) / max(param_soft(), 0.01), 0.0, 1.0);
    let dome = pow(x * (2.0 - x), param_round());
    if (dome <= 0.0) { return 0.0; }
    // ...its top heaped in smaller rounded lobes (a cauliflower crown).
    var lobe = 0.5;
    if (oct > 3) {
        let ql = q / max(param_lobe_size(), 0.02);
        lobe = cl_fbm(ql + vec2<f32>(7.7, 3.3), oct - 2);
    }
    let crown = mix(1.0, 0.45 + 1.1 * lobe, param_lobes() * smoothstep(0.0, 0.6, x));
    return clamp(dome * crown, 0.0, 1.0);
}
// The veil at a point of its level (m): its cover and its streaks' phase.
fn cl_veil(xz: vec2<f32>) -> vec2<f32> {
    let q = (xz - mix(data[1].xy, cl_origin(), 0.6)) / max(param_veil_size() * data[0].y, 1e-3);
    let warp = vec2<f32>(cl_fbm(q * 0.5 + vec2<f32>(1.7, 9.2), 3), cl_fbm(q * 0.5 + vec2<f32>(8.3, 2.8), 3)) - 0.5;
    let s = q + warp * param_swirl();
    let cov = smoothstep(0.42, 0.78, cl_fbm(vec2<f32>(s.x * 0.35, s.y * 1.3) + vec2<f32>(4.0, 0.0), 4));
    return vec2<f32>(cov, s.y);
}
fn cl_grain(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.547);
}

fn pass_main(uv: vec2<f32>, px: vec2<f32>) -> vec4<f32> {
    let here = textureSampleLevel(scene, samp, uv, 0.0);
    let head = data[0];
    if (head.x < 0.5) { return here; }
    let ro = frame.camera.xyz;
    let rd = view_ray(uv);
    // One pixel's angle, for the pen's line widths.
    let pix = max(length(view_ray(uv + vec2<f32>(0.0, frame.size.w)) - rd), 1e-6);
    let dz = textureLoad(depth, vec2<i32>(px), 0);
    var lim = 1e12;
    if (dz > 0.0) { lim = length(world_at(uv, dz) - ro); }
    let b = head.y;
    let th = max(param_thick() * b, 1.0);
    let lit = data[2].rgb * param_light();
    let haze = max(param_haze() * b, 1.0);
    let sun = normalize(frame.sun.xyz + vec3<f32>(0.0, 1e-4, 0.0));
    var col = here.rgb;
    // The clear sky's faint engraved lines (only where the sky shows).
    if (dz <= 0.0 && rd.y > 0.0) {
        let sl = cl_line((px.x * 0.35 + px.y) / 3.2, 0.18, 0.2);
        col *= 1.0 - param_sky_lines() * sl;
    }

    // ---- The lower deck: a slab from b to b + th, marched along the ray.
    var hit = false;
    var t_hit = 1e12;
    var deck = vec3<f32>(0.0);
    var gap_px = 1e9;
    var t_gap = 0.0;
    let ta = (b - ro.y) / rd.y;
    let tb = (b + th - ro.y) / rd.y;
    var t0 = max(min(ta, tb), 0.0);
    var t1 = min(max(ta, tb), min(lim, haze * 4.0));
    if (abs(rd.y) < 1e-5) { t0 = 0.0; t1 = select(0.0, min(lim, haze * 4.0), ro.y > b && ro.y < b + th); }
    if (t1 > t0) {
        // Under the base, looking up: the flat underside first.
        let p0 = ro + rd * t0;
        let h0 = cl_deck(p0.xz, 4);
        if (ro.y <= b && h0 > 0.02) {
            hit = true;
            t_hit = t0;
            // Level strokes along the base, and its tone: darkest in the
            // middle, a shade lighter toward its thin edges.
            let q = (p0.xz - cl_origin()) / max(param_size() * b, 1e-3);
            let wob = cl_fbm(q * 1.7, 2) * 2.2;
            let d = param_base_lines() * t0 * pix / max(abs(rd.y), 0.05) / max(param_size() * b, 1e-3);
            let ln = cl_line(q.y * param_base_lines() + wob, mix(0.06, 0.22, smoothstep(0.0, 0.7, h0)), d);
            var c = mix(param_shade(), param_base(), smoothstep(0.05, 0.55, h0));
            c = mix(c, param_ink(), param_base_ink() * ln);
            deck = c;
        } else {
            let n = 56;
            let jit = cl_grain(px + vec2<f32>(3.7, 1.3));
            let dt = (t1 - t0) / f32(n);
            var prev = t0;
            for (var i = 0; i < n; i++) {
                let t = t0 + (f32(i) + jit) * dt;
                let p = ro + rd * t;
                let f = (p.y - b) / th;
                let h = cl_deck(p.xz, 4);
                if (f < h && f >= 0.0) {
                    // Refine where it entered.
                    var lo = prev;
                    var hi = t;
                    for (var k = 0; k < 6; k++) {
                        let m = 0.5 * (lo + hi);
                        let pm = ro + rd * m;
                        if ((pm.y - b) / th < cl_deck(pm.xz, 4)) { hi = m; } else { lo = m; }
                    }
                    t_hit = hi;
                    hit = true;
                    break;
                }
                // How close (pixels) the ray passes over a heap it misses.
                let g = (f - h) * th / max(t * pix, 1e-3);
                if (h > 0.01 && g < gap_px) { gap_px = g; t_gap = t; }
                prev = t;
            }
            if (hit) {
                let p = ro + rd * t_hit;
                let h = max(cl_deck(p.xz, 5), 1e-3);
                let e = 0.07 * param_size() * b;
                let hx = (cl_deck(p.xz + vec2<f32>(e, 0.0), 5) - cl_deck(p.xz - vec2<f32>(e, 0.0), 5)) / (2.0 * e);
                let hz = (cl_deck(p.xz + vec2<f32>(0.0, e), 5) - cl_deck(p.xz - vec2<f32>(0.0, e), 5)) / (2.0 * e);
                let nrm = normalize(vec3<f32>(-hx * th, 1.0, -hz * th));
                let up = clamp((p.y - b) / (th * h), 0.0, 1.0);
                let lam = clamp(dot(nrm, sun) * 0.5 + 0.5, 0.0, 1.0);
                let facing = clamp(dot(nrm, -rd), 0.0, 1.0);
                // Tones: lit where a lobe turns to the sun, the lower part of
                // each heap in shade, its foot as dark as the base.
                let k = clamp(mix(0.3, 1.0, lam * lam) * mix(0.55, 1.0, smoothstep(0.0, 0.7, up)), 0.0, 1.0);
                var c = mix(param_shade(), lit, k);
                c = mix(param_base(), c, smoothstep(0.0, 0.12, up));
                // Engraved strokes running round each lobe, parallel to its
                // outline (lines of equal facing), wider in the shade.
                let lobe_px = max(param_lobe_size() * param_size() * b / max(t_hit * pix, 1e-3), 0.5);
                let d = param_hatch() * 1.5 / lobe_px;
                let ln = cl_line((1.0 - facing) * param_hatch(), param_hatch_width() * mix(1.0, 0.3, k), d);
                c = mix(c, param_ink(), param_lines() * ln);
                // The rim, where the heap turns away from the eye.
                c = mix(c, param_ink(), param_outline_ink() * (1.0 - smoothstep(0.08, 0.3, facing)) * 0.6);
                deck = c;
            }
        }
    }

    // ---- The veil, on its own level.
    let tv_raw = (param_veil() * b - ro.y) / rd.y;
    let has_veil = abs(rd.y) > 1e-5 && tv_raw > 0.0 && tv_raw < lim && param_veil_amount() > 0.0;
    var veil_a = 0.0;
    var veil_c = vec3<f32>(0.0);
    if (has_veil) {
        let pv = ro + rd * tv_raw;
        let v = cl_veil(pv.xz);
        let sz = max(param_veil_size() * b, 1e-3);
        let d = param_veil_lines() * 1.6 * tv_raw * pix / max(abs(rd.y), 0.04) / sz;
        let ln = cl_line(v.y * param_veil_lines(), mix(0.10, 0.32, v.x), d);
        veil_a = param_veil_amount() * v.x * mix(param_veil_fill(), 1.0, ln);
        let fade = 1.0 - exp(-tv_raw / haze);
        veil_c = mix(param_veil_color(), param_horizon(), fade);
        veil_a *= 1.0 - 0.6 * fade;
    }

    // ---- Put together, the nearer over the farther.
    let deck_fade = 1.0 - exp(-t_hit / haze);
    let deck_c = mix(deck, param_horizon(), deck_fade);
    if (hit && t_hit < tv_raw) {
        col = mix(col, veil_c, veil_a);
        col = deck_c;
    } else {
        if (hit) { col = deck_c; }
        col = mix(col, veil_c, veil_a);
    }
    // Ink outlines: a heap passed close by before the ray went on (against
    // the sky, or in front of a farther cloud).
    if (gap_px < param_outline() && (!hit || t_gap < 0.85 * t_hit)) {
        let fade = 1.0 - exp(-t_gap / haze);
        let o = (1.0 - smoothstep(0.3 * param_outline(), param_outline(), gap_px)) * param_outline_ink() * (1.0 - fade);
        col = mix(col, param_ink(), o);
    }
    let gr = (cl_grain(px) + cl_grain(px + vec2<f32>(17.3, 5.7)) - 1.0) * param_grain();
    return vec4<f32>(max(col + vec3<f32>(gr), vec3<f32>(0.0)), here.a);
}
";

/// What the layer's data was made for: the params' revision, the placement,
/// the Gothic flag and the held time.
type MadeAt = (u64, Option<([f32; 3], f32)>, bool, Option<f64>);

/// Draws the placed cloud layers in the Gothic style (hosted by the
/// procedural module).
#[derive(Debug, Default)]
pub struct CloudLayers {
    /// Whether the pass is in (a build or app without the render module has
    /// none, and nothing is drawn).
    ready: bool,
    /// The param revision, the placement and style, and the held clock the
    /// data was made for.
    made_at: Option<MadeAt>,
    /// The asset's own params (only their changes remake the data).
    ids: Vec<ParamId>,
}

impl CloudLayers {
    pub fn new() -> Self {
        Self::default()
    }

    /// The pass's data for decks placed at `at` (its position and scale;
    /// none placed, another style or switched off: the pass draws nothing),
    /// drifting with the frame's clock unless `held` (s).
    fn data(world: &World, at: Option<([f32; 3], f32)>, gothic: bool, held: Option<f64>) -> Vec<[f32; 4]> {
        let mut d = vec![[0.0; 4]; HEADER];
        if let (true, Some((pos, scale)), Some(registry), Some(reg)) = (gothic, at, world.try_res::<Registry>(), world.try_res::<ParamRegistry>())
            && registry.is_on(&reg, FEATURE)
            && let Some((v, _)) = registry.values(&reg, FEATURE)
        {
            let b = base(pos[1], v.f("height"), scale).max(1.0);
            let c = v.color("color");
            d[0] = [1.0, b, 0.0, v.f("cover").clamp(0.0, 1.0)];
            d[1] = [pos[0], pos[2], 0.0, 0.0];
            d[2] = [c[0], c[1], c[2], if held.is_some() { 1.0 } else { 0.0 }];
            d[3] = [held.unwrap_or(0.0) as f32, 0.0, 0.0, 0.0];
        }
        d
    }
}

impl EngineModule for CloudLayers {
    fn id(&self) -> &'static str {
        "evani.module.procedural.cloud_layers"
    }

    fn label(&self) -> &'static str {
        "procedural-cloud-layers"
    }

    fn build(&mut self, ctx: &mut PluginContext) -> Result<(), PluginError> {
        if ctx.world.try_res::<GamePasses>().is_none() {
            return Ok(());
        }
        game_pass::add(
            ctx,
            GamePass::fullscreen(PASS, CLOUD_WGSL)
                .at(Stage::AfterOpaque)
                .reads("scene", "hdr")
                .reads_depth("depth")
                .param(PassParam::f32("thick", THICK, 0.02, 2.0).describe("How deep the lower deck is: how tall its heaps stand (a share of its base height)"))
                .param(PassParam::f32("size", SIZE, 0.05, 5.0).describe("The rolls' size (a share of the deck's base height)"))
                .param(PassParam::f32("patch", PATCH, 0.0, 1.0).describe("How much the cover varies over large stretches (0: even)"))
                .param(PassParam::f32("bias", BIAS, -0.3, 0.3).describe("Raises (+) or lowers (-) the cut the cover noise must pass: fewer or more heaps than the asset's cover gives"))
                .param(PassParam::f32("soft", SOFT, 0.02, 0.6).describe("How wide a heap's rounded flank is (in the cover noise's units): small, steep heaps; large, broad domes"))
                .param(PassParam::f32("round", ROUND, 0.2, 1.5).describe("How full a heap's dome is (under 1: steep sides and a broad crown; over 1: a pointed heap)"))
                .param(PassParam::f32("lobes", LOBES, 0.0, 1.0).describe("How much each heap's crown is heaped in smaller rounded lobes (0: one smooth dome)"))
                .param(PassParam::f32("lobe_size", LOBE_SIZE, 0.05, 1.0).describe("The lobes' size (a share of a roll)"))
                .param(PassParam::f32("clear", CLEAR, 0.0, 20.0).describe("The clearing in the deck over the place it is set: its radius (a share of the base height; 0: none)"))
                .param(PassParam::f32("veil", VEIL, 1.1, 20.0).describe("The thin higher veil's height (times the deck's base)"))
                .param(PassParam::f32("veil_amount", VEIL_AMOUNT, 0.0, 1.0).describe("How much of the sky the veil covers (0: none)"))
                .param(PassParam::f32("veil_size", VEIL_SIZE, 0.1, 20.0).describe("The veil's streaks' size (a share of the deck's base height)"))
                .param(PassParam::f32("haze", HAZE, 1.0, 200.0).describe("How far the decks fade into the horizon's colour (a share of the base height: ~63% gone there)"))
                .param(PassParam::f32("light", LIGHT, 0.0, 3.0).describe("The sunlit tops' brightness (times the asset's colour)"))
                .param(PassParam::color("shade", SHADE).describe("The heaps' shaded sides (linear)"))
                .param(PassParam::color("base", BASE).describe("The flat, level bases (linear)"))
                .param(PassParam::color("ink", INK).describe("The pen's ink (linear)"))
                .param(PassParam::color("veil_color", VEIL_COLOR).describe("The veil's streaks (linear)"))
                .param(PassParam::color("horizon", HORIZON).describe("The colour far clouds fade into (linear)"))
                .param(PassParam::f32("hatch", HATCH, 0.0, 40.0).describe("Engraved contour lines across one heap's rise"))
                .param(PassParam::f32("hatch_width", HATCH_WIDTH, 0.0, 0.5).describe("The lines' half width in the darkest tone (a share of their spacing)"))
                .param(PassParam::f32("lines", LINES, 0.0, 1.0).describe("How dark the engraved lines are (0: none)"))
                .param(PassParam::f32("outline", OUTLINE, 0.0, 6.0).describe("The ink outlines' width (pixels)"))
                .param(PassParam::f32("outline_ink", OUTLINE_INK, 0.0, 1.0).describe("How dark the outlines are"))
                .param(PassParam::f32("base_lines", BASE_LINES, 0.0, 40.0).describe("Level strokes under the bases, per roll"))
                .param(PassParam::f32("base_ink", BASE_INK, 0.0, 1.0).describe("How dark the strokes under the bases are"))
                .param(PassParam::f32("veil_lines", VEIL_LINES, 0.0, 120.0).describe("The veil's streak lines, per streak size"))
                .param(PassParam::f32("veil_fill", VEIL_FILL, 0.0, 1.0).describe("How much of the veil shows between its lines (0: lines only)"))
                .param(PassParam::f32("swirl", SWIRL, 0.0, 5.0).describe("How far the veil's streaks swirl"))
                .param(PassParam::f32("sky_lines", SKY_LINES, 0.0, 0.5).describe("Faint engraved lines across the clear blue (0: none)"))
                .param(PassParam::f32("drift", DRIFT, 0.0, 50.0).describe("The wind (m/s at a 1 km base; 0: still)"))
                .param(PassParam::f32("grain", GRAIN, 0.0, 0.05).describe("A fine grain that keeps smooth gradients from banding (0: none)")),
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
        // A held clock stands the decks still; else they drift with time.
        let held = crate::clock::held(world);
        let (rev, changed, at, gothic) = {
            let Some(scene) = world.try_res::<ProcScene>() else {
                return;
            };
            let reg = world.res::<ParamRegistry>();
            let at = scene.placements.iter().find(|p| p.feature == FEATURE).map(|p| (p.position, p.scale));
            let changed = self.made_at.is_none_or(|(r, _, _, _)| reg.any_changed_since(&self.ids, r));
            (reg.revision(), changed, at, scene.style == GOTHIC)
        };
        if changed || self.made_at.is_none_or(|(_, a, g, h)| a != at || g != gothic || h != held) {
            let data = Self::data(world, at, gothic, held);
            if let Some(mut gp) = world.try_res_mut::<GamePasses>()
                && let Some(d) = gp.data_mut(PASS)
            {
                d.clone_from(&data);
            }
            self.made_at = Some((rev, at, gothic, held));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gate for game passes: the pass is accepted and its whole WGSL
    /// module compiles.
    #[test]
    fn the_cloud_pass_checks_clean() {
        let mut a = evani_core::App::new("t").with_module(evani_render::RenderModule::new()).with_module(crate::module());
        a.start();
        let n = game_pass::check(&a.world);
        assert!(matches!(n, Ok(k) if k >= 1), "{n:?}");
        assert!(a.world.res::<GamePasses>().pass(PASS).is_some());
    }

    /// Realism keeps the puffs exactly; Gothic is drawn by the pass; any
    /// other style falls back to Realism.
    #[test]
    fn each_style_draws_as_it_should() {
        let lib = crate::registry();
        let reg = {
            let mut a = evani_core::App::new("t").with_module(evani_render::RenderModule::new()).with_module(crate::module());
            a.start();
            a
        };
        let p = reg.world.res::<ParamRegistry>();
        let Some(real) = lib.generate(&p, FEATURE, evani_procedural::REALISM) else { panic!("no realism") };
        let Some(goth) = lib.generate(&p, FEATURE, GOTHIC) else { panic!("no gothic") };
        let Some(other) = lib.generate(&p, FEATURE, "WK08") else { panic!("no fallback") };
        assert!(real.output.is_valid() && real.output.triangles() < 100_000 && !real.fallback);
        assert_eq!(goth.output, Output::Module);
        assert!(!goth.fallback && goth.style == GOTHIC);
        assert!(other.fallback && other.output == real.output);
        assert_eq!(STYLES, &[evani_procedural::REALISM, GOTHIC]);
    }

    /// Placed in the Gothic style, the pass gets the deck's numbers; not
    /// placed, or in another style, nothing.
    #[test]
    fn the_pass_draws_only_a_placed_gothic_deck() {
        let mut a = evani_core::App::new("t").with_module(evani_render::RenderModule::new()).with_module(crate::module());
        a.start();
        assert!(CloudLayers::data(&a.world, None, true, None).iter().all(|r| *r == [0.0; 4]));
        assert!(CloudLayers::data(&a.world, Some(([0.0; 3], 125.0)), false, None).iter().all(|r| *r == [0.0; 4]));
        let d = CloudLayers::data(&a.world, Some(([10.0, 0.0, -5.0], 125.0)), true, None);
        assert_eq!(d[0], [1.0, 1000.0, 0.0, 0.6]);
        assert_eq!(d[1], [10.0, -5.0, 0.0, 0.0]);
        assert_eq!(d[2], [0.85, 0.86, 0.88, 0.0], "a game's decks drift with the frame's time");
        // A held clock stands them still (crate::clock).
        let h = CloudLayers::data(&a.world, Some(([0.0; 3], 125.0)), true, Some(24.0));
        assert_eq!((h[2][3], h[3][0]), (1.0, 24.0));
        assert!(CLOUD_WGSL.contains("select(frame.camera.w, data[3].x, data[2].w > 0.5)"));
    }

    /// The deck's base is the placement's height plus the asset's height at
    /// its scale, and a ray finds a level only going toward it.
    #[test]
    fn the_base_and_the_levels() {
        assert_eq!(base(0.0, 8.0, 125.0), 1000.0);
        assert_eq!(base(50.0, 8.0, 1.0), 58.0);
        assert_eq!(reach(1.7, 0.5, 1001.7), Some(2000.0));
        assert_eq!(reach(1.7, -0.5, 1000.0), None);
        assert_eq!(reach(1.7, 0.0, 1000.0), None);
        // Looking down from above the deck finds it too.
        assert_eq!(reach(3000.0, -1.0, 1000.0), Some(2000.0));
        // The veil over the deck, the clearing and the haze wider than a roll.
        const { assert!(VEIL > 1.0 && CLEAR > SIZE && HAZE > CLEAR && THICK < 1.0) };
    }
}
