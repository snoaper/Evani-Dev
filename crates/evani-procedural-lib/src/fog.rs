//! Distance fog (`sky-distance-fog`, Asset Studio column 77): the air's own
//! fog, worked out for every pixel from how far away and how high the thing
//! behind it is. One full-screen game pass after the opaque 3D; no meshes.
//!
//! What it does, in the order the picture shows it:
//! - **A thin veil round the eye.** The fog's density rises smoothly from
//!   nothing at `near` of `start` (the asset's own: at the eye) to full well past
//!   `start`, so what stands a few metres away stays crisp and dark under a
//!   faint veil ([`reach`]); that thin veil is bluer than the thick fog
//!   (`cool`), as thin air is.
//! - **Thickens with distance.** Past that it is an exponential fog whose
//!   density along the ground loses 95% of a thing at `visibility`
//!   ([`density`]), with a long faint tail (`tail`, `reach`): the far things
//!   never snap out, the last stay as faint shapes.
//! - **Thicker near the ground.** The density is a ground layer `height`
//!   metres deep (it falls by e every `height`) over a share that stays at
//!   every height (`aloft`), taken as the mean along the ray, so the foot of
//!   a far pillar is more lost than its top ([`layer_mean`]).
//! - **The sky is the fog.** A pixel with nothing behind it looks through
//!   the whole layer and the air aloft: with any `aloft` the sky is the
//!   fog's colour (`sky` lets some of the scene's own sky through).
//! - **Its colour.** `color` is the fog high up; it darkens steadily down
//!   to the horizon, where the eye looks through the dense ground layer
//!   (`horizon`, `rise`). Along the horizon it stays that pale for a narrow
//!   band (`band`: the far ground and the feet of far things dissolve in
//!   it), and under the band it is darker, as fog over dark ground is
//!   (`ground`, `dip`): the ground meets the fog in a short ramp. That
//!   darkening stays close over the ground (`hug`), so a thing standing in
//!   the fog keeps the paler fog in front of it, from its foot up. A fine
//!   `grain` keeps its smooth gradients from showing as bands.
//! - **It is not even.** Soft wisps, layers of slow drifting noise at six
//!   depths between the eye and the visibility, each with its own size,
//!   make the fog a few percent thicker and brighter here and thinner there
//!   (`wisps`, `glow`, `wisp_size`, `drift`), so the air never reads as a
//!   clean gradient. Nearer things hide the layers behind them.
//! - **It softens what it covers.** The light of a far thing is scattered
//!   on its way, so its edges blur a little into what lies beside and behind
//!   it, more the more fog there is (`soft`); only things far enough to be
//!   well in the fog (past 0.6 of the visibility), and never into nearer
//!   things, which stay sharp in front.
//! - **In a drawn world it takes the pen first.** A hand-drawn style tells
//!   distance by line weight: what stands near keeps its ink outlines and the
//!   short hatching in its corners, and the fog takes those lines well before
//!   it takes the tones (`ink`, `ink_width`, `ink_fade`, `ink_color`, `hatch`,
//!   `hatch_size`; off in the other styles). The pass draws the lines itself,
//!   under its fog, from the scene's depth ([`pen_left`]): an outline drawn
//!   after the fog would stay black on a pillar the fog has all but taken.
//!
//! [`DistanceFog`] is hosted by the procedural module whenever the asset is
//! compiled in (as the volumetric clouds' volume is), so a game that lists
//! the asset and places it once gets the fog; the placement's height is the
//! fog's floor. The generator's CPU mesh ([`bank`]) is only the fog's
//! bounds, for tests and a host without the pass.
//!
//! Written fresh; the ideas are the usual ones for height fog in games (an
//! exponential density integrated in closed form along the view ray).

use evani_core::ecs::World;
use evani_core::params::{ParamId, ParamRegistry};
use evani_core::plugin::{EngineModule, PluginContext, PluginError};
use evani_procedural::geo::{self, Mesh};
use evani_procedural::{ProcScene, Registry};
use evani_render::game_pass::{self, GamePass, GamePasses, PassParam, Stage};

/// The asset's feature.
pub const FEATURE: &str = "sky-distance-fog";
/// The fog pass; its live params are `procedural.distance_fog.*`.
pub const PASS: &str = "procedural.distance_fog";

/// The asset's own defaults (crate::sky registers them; the staging's look).
/// Fitted in column 77 round 4 to the locked reference (e64908f3) on its own
/// staging: a faint veil from the eye that is about 7% at the near cubes
/// (8.5 m), about half the middle pair (31 m) and 0.8 of the first far
/// pillar (61 m), then a steeper fade (the far mist, `lie`) until the last
/// pillars, 140 to 250 m out, are only faint shapes. Every probe of the
/// picture (sky rows, ground rows, each block) within about 2 levels of grey
/// on average.
pub const VISIBILITY: f32 = 74.0;
pub const START: f32 = 6.7;
pub const HEIGHT: f32 = 4.0;
pub const COLOR: [f32; 3] = [0.643, 0.665, 0.727];
/// The pass's defaults.
pub const ALOFT: f32 = 0.4;
/// A short faint tail: the reference's pillars past 90 m are nearly gone.
pub const TAIL: f32 = 0.04;
pub const REACH: f32 = 8.0;
/// The veil begins at the eye, so the near ground already pales a little
/// from the feet out, as the reference's does (117 at 5 m to 128 at 11 m).
pub const NEAR: f32 = 0.0;
pub const HORIZON: f32 = 0.112;
pub const RISE: f32 = 0.30;
/// The fog looking down at the ground is only a little darker, and close
/// under the horizon: the reference's ground brightens evenly into the fog.
pub const BAND: f32 = 0.02;
pub const GROUND: f32 = 0.15;
pub const DIP: f32 = 0.03;
pub const HUG: f32 = 0.5;
/// The thin veil only a little bluer: the reference's near cubes are neutral.
pub const COOL: f32 = 0.2;
pub const WISPS: f32 = 0.10;
pub const GLOW: f32 = 0.02;
pub const DRIFT: f32 = 0.25;

/// The far mist: from 60 m (whole at 120 m) the fog thickens by half again
/// in the lowest few metres, so the far pillars fade faster than the middle
/// pair (the reference: 0.8 of the first at 61 m, nearly all of the third
/// at 91 m). `LIE_HEIGHT` is the param's range top (5 m).
pub const LIE: f32 = 0.5;
pub const LIE_HEIGHT: f32 = 5.0;
pub const LIE_START: f32 = 60.0;

pub const SKY: f32 = 1.0;
pub const WISP_SIZE: f32 = 1.0;
pub const SOFT: f32 = 0.003;
pub const GRAIN: f32 = 0.009;
/// The pen under the fog: none outside the drawn styles (the pass's
/// defaults; [`gothic`] turns it on).
pub const INK: f32 = 0.0;
pub const INK_WIDTH: f32 = 2.0;
pub const INK_FADE: f32 = 3.0;
pub const INK_COLOR: [f32; 3] = [0.004, 0.005, 0.010];
pub const HATCH: f32 = 0.0;
pub const HATCH_SIZE: f32 = 28.0;

/// The Voxel art style's id (kits/evani-kit-material-view/data/styles.json).
pub const VOXEL: &str = "WK08";
/// The Gothic Hand-Drawn art style's id.
pub const GOTHIC: &str = "WK16";
/// The art styles the fog has a recipe for: Cinematic Realism (the asset's
/// own defaults, column 77), Voxel (`WK08`, [`voxel`], column 86) and Gothic
/// Hand-Drawn (`WK16`, [`gothic`], Evani.commons column 180).
pub const STYLES: &[&str] = &[evani_procedural::style::REALISM, VOXEL, GOTHIC];

/// The asset's live params (`procedural.sky.distance_fog.*`).
const ASSET_P: &str = "procedural.sky.distance_fog";

/// The fog in Cinematic Realism (column 77): the asset's and the pass's own
/// defaults, every name the Voxel recipe sets, so a game switches styles by
/// setting the other list.
pub fn realism() -> Vec<(String, evani_core::params::ParamValue)> {
    use evani_core::params::ParamValue::{Color, F32};
    let a = |n: &str| format!("{ASSET_P}.{n}");
    let p = |n: &str| format!("{PASS}.{n}");
    vec![
        (a("visibility"), F32(VISIBILITY)),
        (a("start"), F32(START)),
        (a("height"), F32(HEIGHT)),
        (a("color"), Color(COLOR)),
        (p("aloft"), F32(ALOFT)),
        (p("tail"), F32(TAIL)),
        (p("reach"), F32(REACH)),
        (p("sky"), F32(SKY)),
        (p("horizon"), F32(HORIZON)),
        (p("rise"), F32(RISE)),
        (p("band"), F32(BAND)),
        (p("ground"), F32(GROUND)),
        (p("dip"), F32(DIP)),
        (p("hug"), F32(HUG)),
        (p("lie"), F32(LIE)),
        (p("lie_height"), F32(LIE_HEIGHT)),
        (p("lie_start"), F32(LIE_START)),
        (p("near"), F32(NEAR)),
        (p("cool"), F32(COOL)),
        (p("wisps"), F32(WISPS)),
        (p("glow"), F32(GLOW)),
        (p("wisp_size"), F32(WISP_SIZE)),
        (p("drift"), F32(DRIFT)),
        (p("soft"), F32(SOFT)),
        (p("grain"), F32(GRAIN)),
        (p("ink"), F32(INK)),
        (p("ink_width"), F32(INK_WIDTH)),
        (p("ink_fade"), F32(INK_FADE)),
        (p("ink_color"), Color(INK_COLOR)),
        (p("hatch"), F32(HATCH)),
        (p("hatch_size"), F32(HATCH_SIZE)),
    ]
}

/// The fog in the Gothic Hand-Drawn art style (`WK16`, Evani.commons column
/// 180): the cold, still fog of an ink-and-wash drawing. One pale blue-grey
/// (no warm light anywhere, the sky the same wash, a breath paler along the
/// horizon), lying in a low layer: it is thick along the ground, which runs
/// into it within ~50 m, and thin a few metres up, so a far pillar stands
/// with its head clear and darker over a foot the fog has taken. The near
/// blocks stay dark and crisp under a faint veil, the middle pair at ~20 m is
/// about half lost, and the far pillars step back pale from 45 m on a long
/// faint tail until the last, hundreds of metres out, are only faint shapes.
/// And the fog takes the pen first: the near blocks keep their ink outlines
/// and corner hatching, the middle pair a thin faint line, the far pillars
/// none ([`pen_left`]).
pub fn gothic() -> Vec<(String, evani_core::params::ParamValue)> {
    use evani_core::params::ParamValue::{Color, F32};
    let a = |n: &str| format!("{ASSET_P}.{n}");
    let p = |n: &str| format!("{PASS}.{n}");
    let set: Vec<(String, evani_core::params::ParamValue)> = vec![
        (a("visibility"), F32(GOTHIC_VISIBILITY)),
        (a("start"), F32(GOTHIC_START)),
        (a("height"), F32(GOTHIC_HEIGHT)),
        (a("color"), Color(GOTHIC_COLOR)),
        (p("aloft"), F32(GOTHIC_ALOFT)),
        (p("tail"), F32(GOTHIC_TAIL)),
        (p("reach"), F32(GOTHIC_REACH)),
        (p("horizon"), F32(GOTHIC_HORIZON)),
        (p("rise"), F32(GOTHIC_RISE)),
        (p("band"), F32(0.0)),
        (p("ground"), F32(GOTHIC_GROUND)),
        (p("dip"), F32(GOTHIC_DIP)),
        (p("hug"), F32(GOTHIC_HUG)),
        (p("lie"), F32(GOTHIC_LIE)),
        (p("lie_height"), F32(GOTHIC_LIE_HEIGHT)),
        (p("lie_start"), F32(GOTHIC_LIE_START)),
        (p("near"), F32(GOTHIC_NEAR)),
        (p("cool"), F32(0.0)),
        (p("wisps"), F32(GOTHIC_WISPS)),
        (p("glow"), F32(GOTHIC_GLOW)),
        (p("soft"), F32(GOTHIC_SOFT)),
        (p("ink"), F32(GOTHIC_INK)),
        (p("ink_width"), F32(GOTHIC_INK_WIDTH)),
        (p("ink_fade"), F32(GOTHIC_INK_FADE)),
        (p("ink_color"), Color(GOTHIC_INK_COLOR)),
        (p("hatch"), F32(GOTHIC_HATCH)),
        (p("hatch_size"), F32(GOTHIC_HATCH_SIZE)),
    ];
    realism().into_iter().map(|(n, v)| match set.iter().find(|(m, _)| *m == n) {
        Some((_, w)) => (n, *w),
        None => (n, v),
    }).collect()
}

/// The Gothic recipe's values (see [`gothic`]), fitted to its locked
/// reference (c0650208) on its own staging: about 31 probes (sky rows,
/// ground rows, each block's faces) within about 5 levels of grey on
/// average; the sky, the ground and the near cubes within about 2.
pub const GOTHIC_VISIBILITY: f32 = 40.0;
pub const GOTHIC_START: f32 = 7.0;
/// A low layer: the fog thins by e every 2 m up.
pub const GOTHIC_HEIGHT: f32 = 2.0;
/// Pale, cold blue-grey (the reference's fog sky is about 184, 189, 203).
pub const GOTHIC_COLOR: [f32; 3] = [0.612, 0.648, 0.760];
/// Little of it is left high up: enough to make the whole sky the fog.
pub const GOTHIC_ALOFT: f32 = 0.05;
/// A long faint tail: pillars hundreds of metres out are still faint shapes.
pub const GOTHIC_TAIL: f32 = 0.15;
pub const GOTHIC_REACH: f32 = 9.0;
/// A breath paler along the horizon than high up (the picture's sky is
/// about 1.5% lighter there).
pub const GOTHIC_HORIZON: f32 = -0.015;
pub const GOTHIC_RISE: f32 = 0.30;
/// The wash a little darker close over the ground (only there: what stands
/// in the fog keeps the pale wash in front of it), so the ground can lie in
/// the low layer without going paler than the blocks standing on it.
pub const GOTHIC_GROUND: f32 = 0.08;
pub const GOTHIC_DIP: f32 = 0.07;
pub const GOTHIC_HUG: f32 = 0.3;
pub const GOTHIC_LIE: f32 = 0.0;
pub const GOTHIC_LIE_HEIGHT: f32 = 0.6;
pub const GOTHIC_LIE_START: f32 = 20.0;
pub const GOTHIC_NEAR: f32 = 0.0;
/// A still air: the wash is nearly even.
pub const GOTHIC_WISPS: f32 = 0.04;
pub const GOTHIC_GLOW: f32 = 0.01;
pub const GOTHIC_SOFT: f32 = 0.002;
/// The pen: near-black blue ink, lines about 4 px wide on a 941 px picture,
/// lost well before the tones (a middle block half lost keeps about a
/// fifth of its line); short hatching in the corners of what stands near.
pub const GOTHIC_INK: f32 = 1.0;
pub const GOTHIC_INK_WIDTH: f32 = 4.6;
pub const GOTHIC_INK_FADE: f32 = 2.4;
pub const GOTHIC_INK_COLOR: [f32; 3] = [0.004, 0.005, 0.010];
pub const GOTHIC_HATCH: f32 = 0.75;
pub const GOTHIC_HATCH_SIZE: f32 = 28.0;

/// The fog in the Voxel art style (`WK08`, Asset Studio column 86): the
/// clean, even fog of a block world. One pale grey-white with a faint cool
/// cast (no blue veil, no wisps): the sky is that same flat colour, a shade
/// darker just over the horizon. The near blocks stay crisp and dark under a
/// faint veil, the middle pair at ~28 m is softened about halfway, and past
/// ~50 m a deep low mist thickens the fog (`lie`) so the far pillars go pale
/// fast between 50 and 90 m and then fade on a long faint tail until the
/// last, at ~200 m, are only faint shapes. The fog is only a little thicker
/// near the ground: a far pillar reads nearly even from foot to top.
/// Fitted to its reference's rows (round 3): every block within about 2
/// levels of grey there.
pub fn voxel() -> Vec<(String, evani_core::params::ParamValue)> {
    use evani_core::params::ParamValue::{Color, F32};
    let a = |n: &str| format!("{ASSET_P}.{n}");
    let p = |n: &str| format!("{PASS}.{n}");
    let set: Vec<(String, evani_core::params::ParamValue)> = vec![
        (a("visibility"), F32(VOXEL_VISIBILITY)),
        (a("start"), F32(VOXEL_START)),
        (a("height"), F32(VOXEL_HEIGHT)),
        (a("color"), Color(VOXEL_COLOR)),
        (p("aloft"), F32(VOXEL_ALOFT)),
        (p("tail"), F32(VOXEL_TAIL)),
        (p("reach"), F32(VOXEL_REACH)),
        (p("horizon"), F32(VOXEL_HORIZON)),
        (p("rise"), F32(VOXEL_RISE)),
        (p("band"), F32(VOXEL_BAND)),
        (p("ground"), F32(VOXEL_GROUND)),
        (p("dip"), F32(VOXEL_DIP)),
        (p("lie"), F32(VOXEL_LIE)),
        (p("lie_height"), F32(VOXEL_LIE_HEIGHT)),
        (p("lie_start"), F32(VOXEL_LIE_START)),
        (p("near"), F32(VOXEL_NEAR)),
        (p("cool"), F32(0.0)),
        (p("wisps"), F32(0.0)),
        (p("glow"), F32(0.0)),
        (p("soft"), F32(VOXEL_SOFT)),
    ];
    realism().into_iter().map(|(n, v)| match set.iter().find(|(m, _)| *m == n) {
        Some((_, w)) => (n, *w),
        None => (n, v),
    }).collect()
}

/// The Voxel recipe's values (see [`voxel`]).
pub const VOXEL_VISIBILITY: f32 = 95.0;
pub const VOXEL_START: f32 = 10.0;
pub const VOXEL_HEIGHT: f32 = 6.0;
/// Pale grey-white with a faint cool cast (round 3: the reference's fog sky
/// is about 207, 206, 212).
pub const VOXEL_COLOR: [f32; 3] = [0.779, 0.777, 0.828];
pub const VOXEL_ALOFT: f32 = 0.8;
pub const VOXEL_TAIL: f32 = 0.10;
pub const VOXEL_REACH: f32 = 8.0;
/// The low mist past ~50 m (round 2's, made deep in round 3): the fog
/// thickens there, so the far pillars go pale fast from 50 to 90 m, their
/// feet a little more than their tops.
pub const VOXEL_LIE: f32 = 1.0;
pub const VOXEL_LIE_HEIGHT: f32 = 12.0;
pub const VOXEL_LIE_START: f32 = 50.0;
/// The fog a shade darker just over the horizon (its picture's sky is about
/// 2% darker in its last degree than higher up).
pub const VOXEL_HORIZON: f32 = 0.025;
pub const VOXEL_RISE: f32 = 0.03;
pub const VOXEL_BAND: f32 = 0.0;
pub const VOXEL_GROUND: f32 = 0.10;
pub const VOXEL_DIP: f32 = 0.02;
pub const VOXEL_NEAR: f32 = 0.5;
pub const VOXEL_SOFT: f32 = 0.002;

/// The fog's recipe for art style `style`: Voxel's ([`VOXEL`]), Gothic
/// Hand-Drawn's ([`GOTHIC`]) or else Realism's (the asset's own defaults,
/// and the fallback for every other style).
pub fn recipe(style: &str) -> Vec<(String, evani_core::params::ParamValue)> {
    match style {
        VOXEL => voxel(),
        GOTHIC => gothic(),
        _ => realism(),
    }
}

/// How much of a pen line is left under a fog that covers `cover` of the
/// thing it is drawn on: the fog takes a thin line `fade` times sooner than
/// a tone (the pass's own sum, for tests and kits).
pub fn pen_left(cover: f32, fade: f32) -> f32 {
    (1.0 - cover.clamp(0.0, 1.0)).powf(fade.max(0.0))
}

/// A plain asset that lists more than one native art style (the fog: its
/// look per style is a param recipe, [`recipe`]; its CPU output is the same).
pub struct Styled(pub evani_procedural::FnAsset, pub &'static [&'static str]);

impl evani_procedural::ProcAsset for Styled {
    fn info(&self) -> &evani_procedural::AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[evani_procedural::ParamSpec] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        self.1
    }

    fn generate(&self, values: &evani_procedural::Values, seed: u64, style: &str) -> evani_procedural::Output {
        self.0.generate(values, seed, style)
    }
}

/// The data records the pass reads (colour and switch; density, start,
/// layer height and floor; visibility).
const HEADER: usize = 4;

/// The fog's density along the ground (1/m): 95% of a thing is lost at
/// `visibility`, counted from where the fog starts.
pub fn density(visibility: f32, start: f32) -> f32 {
    3.0 / (visibility - start).max(1.0)
}

/// The metres of fog along `l` metres of ray from the eye: the density
/// rises smoothly (a smoothstep) from 0 at `near * start` to full as far
/// past `start` again, so it is `l - start` far away (`near` 1: a hard
/// start; 0: the thinnest veil begins at the eye).
pub fn reach(l: f32, start: f32, near: f32) -> f32 {
    let rise = 2.0 * (1.0 - near.clamp(0.0, 1.0)) * start;
    if rise < 0.01 {
        return (l - start.max(0.0)).max(0.0);
    }
    let from = start - 0.5 * rise;
    let t = ((l - from) / rise).clamp(0.0, 1.0);
    rise * (t * t * t - 0.5 * t * t * t * t) + (l - from - rise).max(0.0)
}

/// The ground layer's mean density (as a share of its value at the floor)
/// along a ray between two heights: 1 under the floor, falling by e every
/// `height` above it.
pub fn layer_mean(ya: f32, yb: f32, floor: f32, height: f32) -> f32 {
    let lo = ya.min(yb) - floor;
    let hi = ya.max(yb) - floor;
    let span = hi - lo;
    let (a, b) = (lo.max(0.0), hi.max(0.0));
    if span < 0.01 {
        return (-a / height).exp();
    }
    let below = (-lo).clamp(0.0, span);
    (below + height * ((-a / height).exp() - (-b / height).exp())) / span
}

/// How much of a thing is left through an optical depth: the fog proper and
/// its long faint tail (`tail` of it thins `tail_reach` times slower).
pub fn left(tau: f32, tail: f32, tail_reach: f32) -> f32 {
    (1.0 - tail) * (-tau).exp() + tail * (-tau / tail_reach.max(1.0)).exp()
}

/// How much of a thing `l` metres away at height `y` the fog covers, seen
/// from `eye` (its height), with the pass's default `aloft`, `tail`, `reach`,
/// `near` and far mist (`lie`) and no wisps: the pass's own sum, for tests
/// and for kits that want the number.
pub fn cover(l: f32, eye: f32, y: f32, floor: f32, visibility: f32, start: f32, height: f32) -> f32 {
    let mean = ALOFT + (1.0 - ALOFT) * layer_mean(eye, y, floor, height.max(0.05));
    // The far mist, as the pass adds it (a smoothstep from LIE_START to twice it).
    let s = ((l - LIE_START) / LIE_START).clamp(0.0, 1.0);
    let lie = LIE * (-(y - floor).max(0.0) / LIE_HEIGHT).exp() * s * s * (3.0 - 2.0 * s);
    1.0 - left(density(visibility, start) * (reach(l, start, NEAR) * mean + l * lie), TAIL, REACH)
}

/// The generator's CPU mesh: the fog bank's bounds, a low ring from where
/// the fog starts out to its visibility, as deep as its ground layer.
pub fn bank(visibility: f32, start: f32, height: f32) -> Mesh {
    let inner = start.min(0.9 * visibility).max(0.0);
    geo::lathe(&[[inner, 0.0], [visibility, 0.0], [visibility, height], [inner, height], [inner, 0.0]], 48)
}

const FOG_WGSL: &str = "
// Above this the sky ray's length through the air aloft is cut off (m).
const FOG_SKY_FAR: f32 = 20000.0;

// The metres of fog along `l` metres of ray: a thin veil from `near` of `s`,
// the density rising smoothly to full as far past `s` again.
fn fog_reach(l: f32, s: f32, near: f32) -> f32 {
    let rise = 2.0 * (1.0 - clamp(near, 0.0, 1.0)) * s;
    if (rise < 0.01) { return max(l - max(s, 0.0), 0.0); }
    let first = s - 0.5 * rise;
    let t = clamp((l - first) / rise, 0.0, 1.0);
    return rise * (t * t * t - 0.5 * t * t * t * t) + max(l - first - rise, 0.0);
}

// The ground layer's mean density between two heights (1 under the floor,
// falling by e every `h` above it).
fn fog_layer_mean(ya: f32, yb: f32, base: f32, h: f32) -> f32 {
    let lo = min(ya, yb) - base;
    let hi = max(ya, yb) - base;
    let span = hi - lo;
    let a = max(lo, 0.0);
    let b = max(hi, 0.0);
    if (span < 0.01) { return exp(-a / h); }
    let below = clamp(-lo, 0.0, span);
    return (below + h * (exp(-a / h) - exp(-b / h))) / span;
}

// White noise per pixel, 0 to 1.
fn fog_noise(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.5453);
}

// A lattice point's value, 0 to 1 (whole-number hashing: the same on every
// card, however far from the origin).
fn fog_cell(q: vec3<i32>) -> f32 {
    let u = bitcast<vec3<u32>>(q);
    var h = u.x * 0x8da6b343u + u.y * 0xd8163841u + u.z * 0xcb1ab31fu;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = h ^ (h >> 12u);
    return f32(h >> 8u) * (1.0 / 16777216.0);
}

// Smooth value noise in space, -1 to 1.
fn fog_puff(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (3.0 - 2.0 * f);
    let q = vec3<i32>(i);
    let a = mix(fog_cell(q), fog_cell(q + vec3<i32>(1, 0, 0)), u.x);
    let b = mix(fog_cell(q + vec3<i32>(0, 1, 0)), fog_cell(q + vec3<i32>(1, 1, 0)), u.x);
    let c = mix(fog_cell(q + vec3<i32>(0, 0, 1)), fog_cell(q + vec3<i32>(1, 0, 1)), u.x);
    let d = mix(fog_cell(q + vec3<i32>(0, 1, 1)), fog_cell(q + vec3<i32>(1, 1, 1)), u.x);
    return mix(mix(a, b, u.y), mix(c, d, u.y), u.z) * 2.0 - 1.0;
}

// The wisps along a ray `l` metres long (about -1 to 1): six layers of
// drifting noise, from one and a half visibilities out down to a tenth, each
// with wisps half the size (seen from the eye) of the layer behind it. A
// layer shows only in front of what the ray ends on, and fades out where its
// wisps would be smaller than about two pixels (`pix`: a pixel's angle).
fn fog_wisps(ro: vec3<f32>, rd: vec3<f32>, l: f32, vis: f32, pix: f32) -> f32 {
    let size = max(param_wisp_size(), 0.05);
    // The clock: the held moment when the host holds one (data[2].y on,
    // data[2].z its seconds; crate::clock), else the frame's time.
    let t = select(frame.camera.w, data[2].z, data[2].y > 0.5);
    let wind = vec3<f32>(0.94, 0.0, 0.34) * (param_drift() * t);
    var s = 0.0;
    var d = vis * 1.45;
    var ang = 0.175 * size;
    for (var i = 0; i < 6; i++) {
        let on = smoothstep(0.6 * d, 1.2 * d, l) * smoothstep(1.5 * pix, 3.0 * pix, ang);
        if (on > 0.0) {
            s += on * fog_puff((ro + rd * d + wind) / (d * ang) + vec3<f32>(f32(i) * 17.31));
        }
        d *= 0.6;
        ang *= 0.5;
    }
    return s * 0.408;
}

// One over the view depth (1/m) at pixel `p` (0: the sky). Across a flat
// face this is a straight line on the screen, whichever way the face lies,
// so along a row or a column it bends only at an outline or a crease.
fn fog_w(p: vec2<i32>, ro: vec3<f32>, fwd: vec3<f32>) -> f32 {
    let q = clamp(p, vec2<i32>(0), vec2<i32>(frame.size.xy) - vec2<i32>(1));
    let dz = textureLoad(depth, q, 0);
    if (dz <= 0.0) { return 0.0; }
    return 1.0 / max(dot(world_at((vec2<f32>(q) + vec2<f32>(0.5)) * frame.size.zw, dz) - ro, fwd), 1e-3);
}

// Whether pixel `q` is on the picture.
fn fog_on(q: vec2<i32>) -> bool {
    return all(q >= vec2<i32>(0)) && all(q < vec2<i32>(frame.size.xy));
}

// How far (as a share of the depth here) the thing `o` pixels away leaves
// this pixel's own face, were the face to carry on there (`wc` here, sloping
// by `g` a pixel): about 0 on the same face, more where the face ends or
// folds, either way. Off the picture: 0 (no edge is made up at the border).
fn fog_past(p: vec2<i32>, o: vec2<i32>, wc: f32, g: vec2<f32>, ro: vec3<f32>, fwd: vec3<f32>) -> f32 {
    if (!fog_on(p + o)) { return 0.0; }
    return abs(wc + dot(g, vec2<f32>(o)) - fog_w(p + o, ro, fwd)) / wc;
}

// How far (a share of `reach`, found in fifths; 1.2: none within it) the
// nearest edge or fold of this pixel's face lies along `d`.
fn fog_edge(p: vec2<i32>, d: vec2<i32>, reach: f32, wc: f32, g: vec2<f32>, ro: vec3<f32>, fwd: vec3<f32>) -> f32 {
    for (var k = 1; k <= 5; k++) {
        let o = d * max(i32(round(reach * f32(k) * 0.2)), 1);
        if (!fog_on(p + o)) { return 1.2; }
        if (fog_past(p, o, wc, g, ro, fwd) > 0.004) { return f32(k) * 0.2 - 0.1; }
    }
    return 1.2;
}

// The pen under the fog, for a pixel with something behind it (`wc`: one
// over its view depth; `pix`: a pixel's angle; `creases`: how much of the
// crease lines this far out). x: the ink line (0 to 1): the near side of an
// outline, dark at the edge and feathered over its width, and every crease
// between two faces, where it folds toward the eye and where it folds away
// (a thing's foot on the ground). y: the hatching: short strokes that
// radiate from the corners of an upright face and run in along its edges.
fn fog_pen(px: vec2<f32>, wc: f32, ro: vec3<f32>, fwd: vec3<f32>, pix: f32, creases: f32) -> vec2<f32> {
    let p = vec2<i32>(px);
    // The pen's pressure: the line's width wanders by a quarter along it.
    let width = max(param_ink_width() * (1.0 + 0.25 * fog_puff(vec3<f32>(px * 0.019, 3.7))), 0.0);
    let r = max(width, 1.0);
    let h = max(i32(round(r)), 1);
    // Clear of the picture's border (a neighbour off it would read as an edge).
    let m = i32(ceil(r)) + 1;
    if (any(p < vec2<i32>(m)) || any(p >= vec2<i32>(frame.size.xy) - vec2<i32>(m))) { return vec2<f32>(0.0); }
    // Outlines: along four axes, at four reaches out to the width, how many
    // see the near side of a step in depth (what lies both ways well farther,
    // as a share of the depth here, so the same step inks the same at any
    // range; a plane seen at a slant never does). Nearer the edge more of
    // them do, so the line is dark at the edge and feathers off over its width.
    var seen = 0.0;
    for (var a = 0; a < 4; a++) {
        var dir = vec2<f32>(1.0, 0.0);
        if (a == 1) { dir = vec2<f32>(0.0, 1.0); }
        if (a == 2) { dir = vec2<f32>(0.7071, 0.7071); }
        if (a == 3) { dir = vec2<f32>(0.7071, -0.7071); }
        var n = 0.0;
        for (var k = 1; k <= 4; k++) {
            let o = vec2<i32>(round(dir * (r * f32(k) * 0.25)));
            if (all(o == vec2<i32>(0))) { continue; }
            let d2 = (2.0 * wc - fog_w(p + o, ro, fwd) - fog_w(p - o, ro, fwd)) / wc;
            n += smoothstep(0.03, 0.09, d2);
        }
        seen = max(seen, n * 0.25);
    }
    var line = smoothstep(0.0, 0.55, seen);
    let wl = fog_w(p - vec2<i32>(h, 0), ro, fwd);
    let wr = fog_w(p + vec2<i32>(h, 0), ro, fwd);
    let wu = fog_w(p - vec2<i32>(0, h), ro, fwd);
    let wd = fog_w(p + vec2<i32>(0, h), ro, fwd);
    // Creases: the bend over half the width, as an angle: about 1 or more
    // where two faces meet square, far less between the facets of a round
    // thing.
    let c = max(i32(round(r * 0.5)), 1);
    let bx = (2.0 * wc - fog_w(p - vec2<i32>(c, 0), ro, fwd) - fog_w(p + vec2<i32>(c, 0), ro, fwd)) / wc;
    let by = (2.0 * wc - fog_w(p - vec2<i32>(0, c), ro, fwd) - fog_w(p + vec2<i32>(0, c), ro, fwd)) / wc;
    let turn = f32(c) * max(pix, 1e-6);
    let fold = max(bx, by);
    // A fold away from the eye is a crease only while it is no step in depth
    // (the far side of an outline is left clean).
    let back = max(-bx, -by);
    let crease = max(smoothstep(0.5, 1.1, fold / turn), smoothstep(0.5, 1.1, back / turn) * (1.0 - smoothstep(0.02, 0.04, back)));
    line = max(line, crease * creases) * min(width, 1.0);
    // Hatching: only inside an upright face (never on its lines, the ground
    // or a top: those slope up the picture), near its edges and corners.
    var hatch = 0.0;
    let reach = param_hatch_size();
    if (param_hatch() > 0.0 && reach > 2.0 && line < 0.5) {
        // The face's slope each way, from the side that stays on it.
        let g = vec2<f32>(
            select(wc - wl, wr - wc, abs(wr - wc) < abs(wc - wl)),
            select(wc - wu, wd - wc, abs(wd - wc) < abs(wc - wu)),
        ) / f32(h);
        if (abs(g.y) / wc < 0.0015) {
            let el = fog_edge(p, vec2<i32>(-1, 0), reach, wc, g, ro, fwd);
            let er = fog_edge(p, vec2<i32>(1, 0), reach, wc, g, ro, fwd);
            let eu = fog_edge(p, vec2<i32>(0, -1), reach, wc, g, ro, fwd);
            let ed = fog_edge(p, vec2<i32>(0, 1), reach, wc, g, ro, fwd);
            let dx = min(el, er);
            let dy = min(eu, ed);
            let edge = min(dx, dy);
            if (edge < 1.0) {
                // Strokes radiate from the nearest corner: falling to the
                // right from a top-left or bottom-right one, rising from the
                // other two.
                let slant = select(1.0, -1.0, (el <= er) == (eu <= ed));
                let gap = max(0.2 * reach, 3.0);
                let s = (px.x + slant * px.y) * 0.7071 / gap;
                // Each stroke its own length: long into a corner, shorter and
                // sparser along an edge, and one in seven not drawn.
                let own = fog_cell(vec3<i32>(i32(floor(s)), i32(slant), 7));
                let len = select(0.5 * own, 0.35 + 0.65 * own, dx < 1.0 && dy < 1.0);
                if (own > 0.14 && edge < len) {
                    let body = 1.0 - smoothstep(0.35, 1.1, abs(fract(s) - 0.5) * gap);
                    hatch = body * pow(1.0 - edge / len, 0.6);
                }
            }
        }
    }
    return vec2<f32>(line, hatch);
}

fn pass_main(uv: vec2<f32>, px: vec2<f32>) -> vec4<f32> {
    let here = textureSampleLevel(scene, samp, uv, 0.0);
    let head = data[0];
    if (head.w < 0.5) { return here; }
    // density along the ground (1/m), start (m), layer height (m), floor (m)
    let k = data[1];
    let vis = data[2].x;
    let ro = frame.camera.xyz;
    let rd = view_ray(uv);
    let dz = textureLoad(depth, vec2<i32>(px), 0);
    let aloft = param_aloft();
    var tau = 0.0;
    var most = 1.0;
    var l = FOG_SKY_FAR;
    // how high over the fog's floor the ray ends (m; the sky: on it)
    var over = 0.0;
    if (dz > 0.0) {
        let p = world_at(uv, dz);
        l = length(p - ro);
        over = max(p.y - k.w, 0.0);
        let mean = aloft + (1.0 - aloft) * fog_layer_mean(ro.y, p.y, k.w, k.z);
        tau = k.x * fog_reach(l, k.y, param_near()) * mean;
        // A low mist lying on the ground far out: the far ground goes into
        // the fog sooner than the things standing on it, whose feet stay.
        let lie = param_lie() * exp(-over / max(param_lie_height(), 0.01));
        tau += k.x * l * lie * smoothstep(param_lie_start(), 2.0 * param_lie_start(), l);
    } else {
        // The sky: through the whole ground layer and the air aloft.
        let e = ro.y - k.w;
        let through = (max(-e, 0.0) + exp(-max(e, 0.0) / k.z) * k.z) / max(rd.y, 1e-4);
        tau = k.x * (aloft * FOG_SKY_FAR + (1.0 - aloft) * min(through, FOG_SKY_FAR));
        most = param_sky();
    }
    // Soft wisps: the fog a little thicker and brighter here, thinner there.
    var wisp = 0.0;
    if (param_wisps() > 0.0 || param_glow() > 0.0) {
        let pix = length(view_ray(uv + vec2<f32>(frame.size.z, 0.0)) - rd);
        wisp = fog_wisps(ro, rd, l, vis, pix);
    }
    tau *= max(1.0 + param_wisps() * wisp, 0.0);
    let tail = param_tail();
    let left = (1.0 - tail) * exp(-tau) + tail * exp(-tau / max(param_reach(), 1.0));
    let cover = clamp((1.0 - left) * most, 0.0, 1.0);
    // Its colour: darkening steadily from high up down to the horizon; as
    // pale as the horizon for a narrow band under it, then darker, as fog
    // over dark ground is, but only close over the ground: a thing standing
    // in the fog keeps the paler fog in front of it.
    let low = pow(clamp(1.0 - rd.y / max(param_rise(), 0.001), 0.0, 1.0), 2.4);
    let band = param_band();
    let down = smoothstep(band, band + max(param_dip(), 0.001), -rd.y) * exp(-over / max(param_hug(), 0.01));
    // The thinnest veil is bluer than the thick fog (thin air scatters blue
    // most), so the few percent of it over a near dark thing read as cool.
    let thin = (1.0 - cover) * (1.0 - cover);
    let cool = mix(vec3<f32>(1.0), vec3<f32>(0.40, 0.85, 1.80), param_cool() * thin * thin);
    // A fine grain (two noises: a triangular spread) so the smooth
    // gradients never show as bands on an 8-bit screen.
    let grain = (fog_noise(px) + fog_noise(px + vec2<f32>(17.3, 5.7)) - 1.0) * param_grain();
    let lit = (1.0 - param_horizon() * low) * (1.0 - param_ground() * down) * (1.0 + param_glow() * wisp);
    let col = max(head.rgb * cool * lit + vec3<f32>(grain), vec3<f32>(0.0));
    // The fog also softens what it covers: the light of a far thing is
    // scattered on its way, so its edges blur into what lies beside and
    // behind it. Only things well in the fog (none nearer than 0.6 of the
    // visibility, whole from 0.95), wider the more fog there is: twelve taps on a turned
    // spiral, each counted by its depth (whole beside or behind, fading out
    // as it comes nearer: never a nearer thing's colour).
    var seen = here.rgb;
    let r = param_soft() * cover * cover * smoothstep(0.6 * vis, 0.95 * vis, l);
    if (dz > 0.0 && r * frame.size.y > 0.25) {
        var sum = here.rgb;
        var n = 1.0;
        let turn = fog_noise(px + vec2<f32>(3.1, 9.2)) * 6.2831853;
        let last = vec2<i32>(frame.size.xy) - vec2<i32>(1);
        for (var i = 0; i < 12; i++) {
            let a = turn + f32(i) * 2.3999632;
            let d = r * sqrt((f32(i) + 0.5) / 12.0);
            let q = uv + vec2<f32>(cos(a) * d * frame.size.y * frame.size.z, sin(a) * d);
            let dn = textureLoad(depth, clamp(vec2<i32>(q * frame.size.xy), vec2<i32>(0), last), 0);
            let w = 1.0 - smoothstep(1.0, 1.06, dn / dz);
            sum += textureSampleLevel(scene, samp, q, 0.0).rgb * w;
            n += w;
        }
        seen = sum / n;
    }
    // The pen under the fog (a drawn style): outlines, creases and corner
    // hatching on what the ray ends on, drawn before the fog covers it and
    // lost sooner than its tones (a thin line needs all its contrast).
    if (dz > 0.0 && (param_ink() > 0.0 || param_hatch() > 0.0)) {
        let lift = pow(1.0 - cover, max(param_ink_fade(), 0.0));
        if (lift > 0.004) {
            let fwd = view_ray(vec2<f32>(0.5));
            let angle = length(view_ray(uv + vec2<f32>(frame.size.z, 0.0)) - rd);
            let pen = fog_pen(px, fog_w(vec2<i32>(px), ro, fwd), ro, fwd, angle, 1.0 - smoothstep(0.5 * vis, vis, l));
            let k = max(pen.x * param_ink(), pen.y * param_hatch()) * lift;
            seen = mix(seen, param_ink_color(), clamp(k, 0.0, 1.0));
        }
    }
    return vec4<f32>(mix(seen, col, cover), here.a);
}
";

/// Draws the placed fog (hosted by the procedural module).
#[derive(Debug, Default)]
pub struct DistanceFog {
    /// Whether the pass is in (a build or app without the render module has
    /// none, and nothing is drawn).
    ready: bool,
    /// The param revision, the placed fog's floor and the held clock
    /// (crate::clock) the data was made for.
    made_at: Option<(u64, Option<f32>, Option<f64>)>,
    /// The asset's own params (only their changes remake the data).
    ids: Vec<ParamId>,
}

impl DistanceFog {
    pub fn new() -> Self {
        Self::default()
    }

    /// The pass's data for a fog placed with its floor at `floor` (none
    /// placed, or switched off: the pass draws nothing), its wisps held at
    /// `held` seconds when the host holds the clock (crate::clock).
    fn data(world: &World, floor: Option<f32>, held: Option<f64>) -> Vec<[f32; 4]> {
        let mut d = vec![[0.0; 4]; HEADER];
        if let (Some(floor), Some(registry), Some(reg)) = (floor, world.try_res::<Registry>(), world.try_res::<ParamRegistry>())
            && registry.is_on(&reg, FEATURE)
            && let Some((v, _)) = registry.values(&reg, FEATURE)
        {
            let c = v.color("color");
            let (vis, start) = (v.f("visibility"), v.f("start"));
            d[0] = [c[0], c[1], c[2], 1.0];
            d[1] = [density(vis, start), start.max(0.0), v.f("height").max(0.05), floor];
            d[2] = [vis.max(1.0), if held.is_some() { 1.0 } else { 0.0 }, held.unwrap_or(0.0) as f32, 0.0];
        }
        d
    }
}

impl EngineModule for DistanceFog {
    fn id(&self) -> &'static str {
        "evani.module.procedural.fog"
    }

    fn label(&self) -> &'static str {
        "procedural-fog"
    }

    fn build(&mut self, ctx: &mut PluginContext) -> Result<(), PluginError> {
        if ctx.world.try_res::<GamePasses>().is_none() {
            return Ok(());
        }
        game_pass::add(
            ctx,
            GamePass::fullscreen(PASS, FOG_WGSL)
                .at(Stage::AfterOpaque)
                .reads("scene", "hdr")
                .reads_depth("depth")
                .param(PassParam::f32("aloft", ALOFT, 0.0, 1.0).describe("How much of the ground's fog is left high up (1: the same at every height, 0: a layer with clear sky over it)"))
                .param(PassParam::f32("tail", TAIL, 0.0, 0.5).describe("The share of far things that stays faintly visible (the long soft tail)"))
                .param(PassParam::f32("reach", REACH, 1.0, 30.0).describe("How many times farther the faint tail carries"))
                .param(PassParam::f32("sky", SKY, 0.0, 1.0).describe("How much of the sky the fog covers"))
                .param(PassParam::f32("horizon", HORIZON, -0.2, 0.8).describe("How much darker the fog is along the horizon than high up (below 0: paler there)"))
                .param(PassParam::f32("rise", RISE, 0.02, 1.0).describe("How high (the sine of the angle up) the fog reaches its full brightness"))
                .param(PassParam::f32("band", BAND, 0.0, 0.3).describe("How far under the horizon (the sine of the angle down) the fog stays as pale as on it: the band the far ground and the feet of far things dissolve in"))
                .param(PassParam::f32("ground", GROUND, 0.0, 0.8).describe("How much darker again the fog is looking down at the ground, under that band"))
                .param(PassParam::f32("dip", DIP, 0.005, 0.5).describe("How far under the band (the sine of the angle) that darkening is complete: the ramp where the ground meets the fog"))
                .param(PassParam::f32("hug", HUG, 0.05, 50.0).describe("How close over the ground that darkening stays (m: it fades by e every this much above the fog's floor), so things standing in the fog keep the paler fog in front of them"))
                .param(PassParam::f32("lie", LIE, 0.0, 4.0).describe("A low mist lying on the far ground: how much fog it adds there (a share of the fog's density; 0: none), so the far ground fades before the feet of things standing on it"))
                .param(PassParam::f32("lie_height", LIE_HEIGHT, 0.05, 5.0).describe("How close over the ground that mist lies (m: it thins by e every this much above the fog's floor)"))
                .param(PassParam::f32("lie_start", LIE_START, 1.0, 500.0).describe("How far out that mist begins (m); it is whole at twice this"))
                .param(PassParam::f32("near", NEAR, 0.0, 1.0).describe("Where the thinnest veil begins, as a share of the start distance (1: a hard start; 0: at the eye); the fog is whole as far past the start again"))
                .param(PassParam::f32("cool", COOL, 0.0, 1.0).describe("How much bluer the thinnest veil is than the thick fog (0: the same colour)"))
                .param(PassParam::f32("wisps", WISPS, 0.0, 0.5).describe("Soft wisps: how much thicker and thinner the fog is from place to place (a share of its density; 0: even)"))
                .param(PassParam::f32("glow", GLOW, 0.0, 0.2).describe("How much brighter a thicker wisp is than the fog round it (a share of its light; 0: wisps change only what they cover)"))
                .param(PassParam::f32("wisp_size", WISP_SIZE, 0.25, 4.0).describe("The wisps' size (1: from an eighth of the view across down to a few pixels)"))
                .param(PassParam::f32("drift", DRIFT, 0.0, 5.0).describe("How fast the wisps drift on the wind (m/s; 0: still)"))
                .param(PassParam::f32("soft", SOFT, 0.0, 0.02).describe("How far the fog blurs the edges of things well inside it (a share of the picture's height at full fog; 0: none)"))
                .param(PassParam::f32("grain", GRAIN, 0.0, 0.05).describe("A fine grain that keeps the fog's smooth gradients from showing as bands (0: none)"))
                .param(PassParam::f32("ink", INK, 0.0, 1.0).describe("A drawn style's pen under the fog: how dark the outlines and creases of things are drawn before the fog covers them (0: none; the fog then takes the lines of far things, which an outline drawn after it would keep black)"))
                .param(PassParam::f32("ink_width", INK_WIDTH, 0.0, 6.0).describe("The pen line's width (px; it wanders by a third along the line; below 1 the line fades out)"))
                .param(PassParam::f32("ink_fade", INK_FADE, 0.0, 8.0).describe("How much sooner the fog takes a pen line than a tone (1: together; 3: a thing half lost has an eighth of its lines left)"))
                .param(PassParam::color("ink_color", INK_COLOR).describe("The ink's colour (linear)"))
                .param(PassParam::f32("hatch", HATCH, 0.0, 1.0).describe("How dark the short pen strokes are that cut the corners of a near thing's faces (0: none); lost in the fog as the lines are"))
                .param(PassParam::f32("hatch_size", HATCH_SIZE, 2.0, 80.0).describe("How far from a corner the hatching reaches (px); its strokes are about a quarter of this apart")),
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

    const EYE: f32 = 1.7;

    fn at(l: f32, y: f32) -> f32 {
        cover(l, EYE, y, 0.0, VISIBILITY, START, HEIGHT)
    }

    /// Each style's recipe sets the same names (so a game switches by
    /// setting the other list); Realism is the asset's own defaults and the
    /// fallback for every other style; Voxel is neutral, even and clean.
    #[test]
    fn the_styles_recipes_set_the_same_names() {
        use evani_core::params::ParamValue::{Color, F32};
        let (r, v) = (recipe(evani_procedural::style::REALISM), recipe(VOXEL));
        assert_eq!(r.iter().map(|(n, _)| n).collect::<Vec<_>>(), v.iter().map(|(n, _)| n).collect::<Vec<_>>());
        assert_eq!(recipe("WK01"), r);
        assert_eq!(r, realism());
        assert!(r.iter().all(|(n, _)| n.starts_with(PASS) || n.starts_with(ASSET_P)));
        assert_ne!(r, v);
        let get = |n: &str| v.iter().find(|(m, _)| m.ends_with(n)).map(|(_, x)| *x);
        for flat in [".cool", ".wisps", ".glow"] {
            assert_eq!(get(flat), Some(F32(0.0)), "{flat}: the voxel fog is one even, neutral colour");
        }
        // Only a shade darker over the horizon.
        assert!(matches!(get(".horizon"), Some(F32(x)) if (0.0..0.05).contains(&x)));
        // Both have a far mist: the voxel fog's deep one from 50 m, the
        // asset's own (column 77 round 4) a milder one from 60 m.
        let rget = |n: &str| r.iter().find(|(m, _)| m.ends_with(n)).map(|(_, x)| *x);
        assert!(matches!(rget(".lie"), Some(F32(x)) if x > 0.0 && x < 1.0));
        assert!(matches!(rget(".lie_start"), Some(F32(x)) if x >= 50.0));
        assert!(matches!(get(".lie"), Some(F32(x)) if x > 0.0));
        let Some(Color(c)) = get(".color") else { panic!("colour") };
        // Pale grey-white with at most a faint cool cast (about 6 levels, as
        // the Voxel reference's fog sky).
        assert!(c[0] > 0.7 && c[2] - c[0] < 0.06 && (c[0] - c[1]).abs() < 0.01, "pale grey-white: {c:?}");
        assert_eq!(STYLES, &[evani_procedural::style::REALISM, VOXEL, GOTHIC]);
        // The pen is a drawn style's: Realism and Voxel draw none.
        for none in [".ink", ".hatch"] {
            assert_eq!((rget(none), get(none)), (Some(F32(0.0)), Some(F32(0.0))), "{none}");
        }
    }

    /// The Gothic Hand-Drawn recipe (`WK16`, column 180) sets the same names
    /// as the others and is its own: one cold blue-grey wash with no warm
    /// light and no blue veil, a low layer under a nearly clear head height,
    /// a long faint tail, and the pen on.
    #[test]
    fn the_gothic_recipe_is_a_cold_wash_with_the_pen_on() {
        use evani_core::params::ParamValue::{Color, F32};
        let (r, g) = (recipe(evani_procedural::style::REALISM), recipe(GOTHIC));
        assert_eq!(g, gothic());
        assert_eq!(r.iter().map(|(n, _)| n).collect::<Vec<_>>(), g.iter().map(|(n, _)| n).collect::<Vec<_>>());
        assert!(g != r && g != recipe(VOXEL));
        let get = |n: &str| g.iter().find(|(m, _)| m.ends_with(n)).map(|(_, x)| *x);
        let Some(Color(c)) = get("distance_fog.color") else { panic!("colour") };
        assert!(c[2] > c[1] + 0.05 && c[1] > c[0] && c[0] > 0.45, "pale, cold blue-grey: {c:?}");
        assert_eq!(get(".cool"), Some(F32(0.0)), "one wash: no bluer veil");
        assert!(matches!(get(".horizon"), Some(F32(x)) if (-0.05..=0.0).contains(&x)), "a breath paler along the horizon");
        assert!(matches!(get(".aloft"), Some(F32(x)) if x > 0.0 && x < 0.2), "a low layer, yet the sky is all fog");
        assert!(matches!(get(".tail"), Some(F32(x)) if x >= 0.1));
        assert!(matches!(get(".ink"), Some(F32(x)) if x > 0.5));
        assert!(matches!(get(".hatch"), Some(F32(x)) if x > 0.0));
        assert!(matches!(get(".ink_fade"), Some(F32(x)) if x >= 2.0));
        let Some(Color(ink)) = get(".ink_color") else { panic!("ink") };
        assert!(ink.iter().all(|v| *v < 0.03) && ink[2] >= ink[0], "near-black, never warm: {ink:?}");
    }

    /// The Gothic recipe on its staging's rows, at its locked reference's
    /// distances (column 180): the near cubes (7 m) keep nearly all their
    /// shade, the middle pair (20 m) about half, the far pillars' heads go
    /// from about half lost at 46 m to faint shapes hundreds of metres out,
    /// never snapping out; the ground runs into the fog within ~50 m; and a
    /// far pillar's foot is far more lost than its head (the low layer).
    #[test]
    fn the_gothic_fog_lies_low_and_fades_its_rows_as_its_picture() {
        let k = density(GOTHIC_VISIBILITY, GOTHIC_START);
        // The pass's sum with the Gothic recipe (no wisps).
        let left_at = |l: f32, y: f32| {
            let mean = GOTHIC_ALOFT + (1.0 - GOTHIC_ALOFT) * layer_mean(EYE, y, 0.0, GOTHIC_HEIGHT);
            let s = ((l - GOTHIC_LIE_START) / GOTHIC_LIE_START).clamp(0.0, 1.0);
            let lie = GOTHIC_LIE * (-y / GOTHIC_LIE_HEIGHT).exp() * s * s * (3.0 - 2.0 * s);
            left(k * (reach(l, GOTHIC_START, GOTHIC_NEAR) * mean + l * lie), GOTHIC_TAIL, GOTHIC_REACH)
        };
        assert!(left_at(7.2, 0.5) > 0.9, "the near cubes stay dark and crisp: {}", left_at(7.2, 0.5));
        assert!((0.35..0.7).contains(&left_at(20.6, 0.6)), "the middle pair about half lost: {}", left_at(20.6, 0.6));
        let heads: Vec<f32> = [45.6, 70.4, 101.2, 194.6, 461.0, 800.0].iter().map(|&l| left_at(l, 5.5)).collect();
        assert!(heads.windows(2).all(|w| w[1] < w[0]), "{heads:?}");
        assert!((0.3..0.65).contains(&heads[0]) && (0.004..0.06).contains(&heads[5]), "{heads:?}");
        assert!(left_at(50.0, 0.0) < 0.2, "the ground runs into the fog: {}", left_at(50.0, 0.0));
        let (foot, head) = (left_at(45.6, 0.3), left_at(45.6, 5.5));
        assert!(foot < head - 0.15, "the foot far more lost than the head: {foot} {head}");
        let mut last = 1.0;
        for i in 0..9000 {
            let v = left_at(i as f32 * 0.1, 0.0);
            assert!(v <= last + 1e-6 && last - v < 0.01, "at {} m: {last} -> {v}", i as f32 * 0.1);
            last = v;
        }
    }

    /// The fog takes the pen first: a line on a thing half lost is all but
    /// gone; with no fog it is whole, and a fade of 1 loses it with the tone.
    #[test]
    fn the_fog_takes_the_pen_before_the_tone() {
        assert_eq!(pen_left(0.0, GOTHIC_INK_FADE), 1.0);
        assert_eq!(pen_left(1.0, GOTHIC_INK_FADE), 0.0);
        assert!((pen_left(0.5, 1.0) - 0.5).abs() < 1e-6);
        assert!(pen_left(0.07, GOTHIC_INK_FADE) > 0.75, "the near cubes keep their lines");
        assert!(pen_left(0.5, GOTHIC_INK_FADE) < 0.2, "the middle pair a faint line");
        assert!(pen_left(0.8, GOTHIC_INK_FADE) < 0.03, "the far pillars all but none");
        // The pass draws the pen under the fog, with the same sum, and the
        // other styles' defaults draw none.
        assert!(FOG_WGSL.contains("pow(1.0 - cover, max(param_ink_fade(), 0.0))"));
        const { assert!(INK == 0.0 && HATCH == 0.0) };
    }

    /// The Voxel recipe on its staging's rows (column 86 round 3, fitted to
    /// its reference): the near cubes keep nearly all their shade, the middle
    /// pair at 28 m about half, and the far pillars go from about a third left
    /// at 50 m to faint shapes by 200 m (the low mist from 50 m makes the
    /// drop between 50 and 90 m the steepest), never snapping out; their feet
    /// a little more lost than their tops.
    #[test]
    fn the_voxel_fog_fades_its_rows_as_its_picture() {
        let k = density(VOXEL_VISIBILITY, VOXEL_START);
        // The pass's sum with the Voxel recipe (no wisps).
        let left_at = |l: f32, y: f32| {
            let mean = VOXEL_ALOFT + (1.0 - VOXEL_ALOFT) * layer_mean(EYE, y, 0.0, VOXEL_HEIGHT);
            let s = ((l - VOXEL_LIE_START) / VOXEL_LIE_START).clamp(0.0, 1.0);
            let lie = VOXEL_LIE * (-y / VOXEL_LIE_HEIGHT).exp() * s * s * (3.0 - 2.0 * s);
            left(k * (reach(l, VOXEL_START, VOXEL_NEAR) * mean + l * lie), VOXEL_TAIL, VOXEL_REACH)
        };
        assert!(left_at(3.0, 0.4) > 0.9999, "clear a few steps away");
        assert!(left_at(8.0, 0.4) > 0.97, "the near cubes stay crisp: {}", left_at(8.0, 0.4));
        assert!((0.5..0.66).contains(&left_at(28.0, 0.7)), "the middle pair half lost: {}", left_at(28.0, 0.7));
        let far: Vec<f32> = [50.7, 67.7, 89.6, 116.0, 152.7, 208.4].iter().map(|&l| left_at(l, 3.0)).collect();
        assert!(far.windows(2).all(|w| w[1] < w[0]), "{far:?}");
        assert!((0.28..0.42).contains(&far[0]) && (0.01..0.03).contains(&far[5]), "{far:?}");
        assert!(far[0] - far[2] > 2.0 * (far[2] - far[4]), "steepest from 50 to 90 m: {far:?}");
        let (foot, top) = (left_at(60.0, 0.2), left_at(60.0, 5.5));
        assert!(foot < top - 0.01 && foot > top - 0.08, "a little thicker near the ground: {foot} {top}");
        let mut last = 1.0;
        for i in 0..4000 {
            let v = left_at(i as f32 * 0.1, 0.0);
            assert!(v <= last + 1e-6 && last - v < 0.01, "at {} m: {last} -> {v}", i as f32 * 0.1);
            last = v;
        }
    }

    /// Near things stay crisp, middle ones are half lost, far ones fade to
    /// faint shapes without ever snapping out: the staging's three rows, at
    /// the locked reference's distances (column 77 round 4: near cubes 8.5 m,
    /// the middle pair 31 m, far pillars 61 to 252 m; the picture's own
    /// shares, measured against its fog, about 0.07, 0.54, then 0.82, 0.90
    /// and 0.96 for the first three far pillars).
    #[test]
    fn the_fog_thickens_from_near_to_far_with_a_long_tail() {
        assert_eq!(at(NEAR * START, 0.5), 0.0, "clear at the feet");
        assert!(at(3.0, 0.5) < 0.01, "only a faint veil a step away: {}", at(3.0, 0.5));
        assert!((0.05..0.12).contains(&at(8.5, 0.45)), "the near cubes stay crisp under a faint veil: {}", at(8.5, 0.45));
        assert!((0.45..0.65).contains(&at(31.0, 0.6)), "the middle pair is about half lost: {}", at(31.0, 0.6));
        let far: Vec<f32> = [60.9, 75.4, 90.6, 105.9, 139.2, 169.6, 203.0, 225.0, 252.0].iter().map(|&l| at(l, 2.5)).collect();
        assert!(far.windows(2).all(|w| w[1] > w[0]), "{far:?}");
        assert!((0.75..0.88).contains(&far[0]) && far[2] > 0.92, "the far pillars go pale fast: {far:?}");
        assert!(far.last().is_some_and(|f| (0.97..0.999).contains(f)), "the last are faint shapes, never snapped out: {far:?}");
        // No kink where the fog starts, and never less with distance.
        let mut last = 0.0;
        for i in 0..4000 {
            let f = at(i as f32 * 0.1, 0.0);
            assert!(f >= last - 1e-6 && f - last < 0.01, "at {} m: {last} -> {f}", i as f32 * 0.1);
            last = f;
        }
        assert!(at(5000.0, 0.0) > 0.999, "the ground runs into the fog");
    }

    #[test]
    fn the_fog_is_thicker_near_the_ground() {
        // The foot of a far pillar is more lost than its top.
        assert!(at(70.0, 0.3) > at(70.0, 5.0) + 0.01);
        let low = layer_mean(1.7, 0.0, 0.0, HEIGHT);
        let high = layer_mean(1.7, 6.0, 0.0, HEIGHT);
        assert!(low > high && high > 0.3 && low < 1.0, "{low} {high}");
        // Under its floor the layer is whole; level rays take the height's own value.
        assert!((layer_mean(-3.0, -1.0, 0.0, HEIGHT) - 1.0).abs() < 1e-6);
        assert!((layer_mean(6.0, 6.0, 0.0, 6.0) - (-1.0f32).exp()).abs() < 1e-5);
        // A deeper layer thins less over the same climb.
        assert!(layer_mean(1.7, 6.0, 0.0, 30.0) > high);
    }

    #[test]
    fn the_start_and_the_visibility_mean_what_they_say() {
        for near in [0.0, NEAR, 0.5, 1.0] {
            assert!((reach(100.0, 8.0, near) - 92.0).abs() < 1e-3, "{near}");
            assert_eq!(reach(near * 8.0, 8.0, near), 0.0, "{near}");
            assert_eq!(reach(50.0, 0.0, near), 50.0, "{near}");
        }
        // The veil begins sooner with a smaller `near`, and a hard start has none.
        assert!(reach(6.0, 8.0, 0.25) > reach(6.0, 8.0, 0.5) && reach(6.0, 8.0, 0.5) > 0.0);
        assert_eq!(reach(7.9, 8.0, 1.0), 0.0);
        // 95% of the fog proper at the visibility, along the ground.
        let tau = density(60.0, 8.0) * reach(60.0, 8.0, NEAR);
        assert!((tau - 3.0).abs() < 1e-4, "{tau}");
        assert!(left(3.0, 0.0, 8.0) < 0.05 && left(3.0, TAIL, REACH) > left(3.0, 0.0, REACH));
        // A longer visibility is a thinner fog.
        assert!(cover(30.0, EYE, 1.0, 0.0, 200.0, START, HEIGHT) < at(30.0, 1.0));
    }

    #[test]
    fn the_bank_is_the_fogs_bounds() {
        let m = bank(VISIBILITY, START, HEIGHT);
        let (lo, hi) = geo::bounds(&m);
        assert!(lo[1].abs() < 1e-5 && (hi[1] - HEIGHT).abs() < 1e-5);
        assert!((hi[0] - VISIBILITY).abs() < 0.01 && m.triangles() < 1000);
        assert_ne!(m, bank(VISIBILITY, 0.0, HEIGHT));
    }

    /// The gate for game passes: the fog pass is accepted and its whole WGSL
    /// module compiles.
    #[test]
    fn the_fog_pass_checks_clean() {
        let mut a = evani_core::App::new("t").with_module(evani_render::RenderModule::new()).with_module(crate::module());
        a.start();
        let n = game_pass::check(&a.world);
        assert!(matches!(n, Ok(k) if k >= 1), "{n:?}");
        assert!(a.world.res::<GamePasses>().pass(PASS).is_some());
    }

    /// Placed and on, the pass gets the fog's numbers; not placed, nothing.
    #[test]
    fn the_pass_draws_only_a_placed_fog() {
        let mut a = evani_core::App::new("t").with_module(evani_render::RenderModule::new()).with_module(crate::module());
        a.start();
        assert!(DistanceFog::data(&a.world, None, None).iter().all(|r| *r == [0.0; 4]));
        let d = DistanceFog::data(&a.world, Some(2.0), None);
        assert_eq!(d[0], [COLOR[0], COLOR[1], COLOR[2], 1.0]);
        assert_eq!(d[1], [density(VISIBILITY, START), START, HEIGHT, 2.0]);
        assert_eq!(d[2], [VISIBILITY, 0.0, 0.0, 0.0], "a game's fog drifts with the frame's time");
    }

    /// A held clock (crate::clock) reaches the pass and stands the wisps
    /// there, so a render service's picture never depends on how long the
    /// page ran (2026-11-14: 41% of the pixels differed between two shots of
    /// the same view); the shader reads it.
    #[test]
    fn a_held_clock_stands_the_wisps_still() {
        let mut a = evani_core::App::new("t").with_module(evani_render::RenderModule::new()).with_module(crate::module());
        a.start();
        assert_eq!(DistanceFog::data(&a.world, Some(2.0), Some(24.0))[2], [VISIBILITY, 1.0, 24.0, 0.0]);
        assert!(FOG_WGSL.contains("select(frame.camera.w, data[2].z, data[2].y > 0.5)"));
        assert!(!FOG_WGSL.contains("param_drift() * frame.camera.w"), "the wisps' drift must go through the held clock");
        crate::clock::hold(&mut a.world, Some(24.0));
        assert_eq!(crate::clock::held(&a.world), Some(24.0));
    }
}
