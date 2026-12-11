//! How a flown scene is lit (docs/SCENES.md "Free-fly", 2026-12-08): the
//! owner flies into a scene on its approval page before it goes live, so the
//! flown scene must look like its round: the round's art style, its sun and
//! exposure, its distance fog and the style's outdoor light.
//!
//! Where each comes from, nothing new per scene:
//! - **The style**: the round's own (the load plan's `item.style`), which
//!   `cargo xtask commons fly` writes into the page ([`FlyLook`]).
//! - **The sun, exposure and fog of a landscape with its own Asset Studio
//!   scene** ([`ROUND_LOOKS`]): the numbers that scene shoots its round
//!   pictures with (its `sun_el`, `sun_az` and `exposure` params' defaults
//!   and its `FOG` list). The test `the_table_follows_each_rounds_own_scene`
//!   reads those scenes' sources, so the two never drift apart.
//! - **Any other scene**: the sun of the round's scene set-up (what
//!   Evani.app's server shoots view 0 with: the package's recorded
//!   `staging.setup`, else the item's reference shot in the catalogue), which
//!   `commons fly` writes into the page too, the style's own exposure, and a
//!   fog that sees across the scene ([`fog_for`]).
//! - **The style's outdoor light** ([`OUTDOOR_GOTHIC`], [`OUTDOOR_REALISM`]):
//!   the light the style's landscape scenes share (the Gothic rolling hills'
//!   `gothic_light`, which now sets this list; the mountains' and ranges'
//!   mid-morning realism light).
//!
//! The page carries the look as run lines in `<script type="text/plain"
//! id="evani-fly-look">` (natively the file `EVANI_FLY_LOOK` names):
//! `evani-fly-look/1`, then `key <item>`, `style <WKnn>`, `sun <elevation>
//! <bearing from the start view's heading>` and `source <words>`.

use evani_core::params::ParamValue;

/// The run lines' first line.
pub const RUN_FORMAT: &str = "evani-fly-look/1";

/// The round's look as the page gives it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FlyLook {
    /// The item (the load plan's `item.key`).
    pub key: String,
    /// The round's art style (`WK24` Cinematic Realism, `WK16` Gothic...).
    pub style: String,
    /// The set-up's sun: (elevation, bearing from the start view's heading;
    /// degrees, negative from the left).
    pub sun: Option<(f32, f32)>,
    /// Where the look came from, in a few words (for the load line).
    pub source: String,
}

/// Read the page's look lines. Blank lines and `#` lines are skipped.
pub fn parse(text: &str) -> Result<FlyLook, String> {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    if lines.next() != Some(RUN_FORMAT) {
        return Err(format!("the scene's look lines don't start with {RUN_FORMAT}"));
    }
    let mut out = FlyLook::default();
    for l in lines {
        let (word, rest) = l.split_once(char::is_whitespace).map_or((l, ""), |(w, r)| (w, r.trim()));
        let bad = || format!("`{l}` is not a look line");
        match word {
            "key" if !rest.is_empty() && !rest.contains(char::is_whitespace) => out.key = rest.to_string(),
            "style" if evani_procedural::style::is_style(rest) => out.style = rest.to_string(),
            "sun" => {
                let v: Vec<f32> = rest.split_whitespace().filter_map(|x| x.parse::<f32>().ok()).filter(|x| x.is_finite()).collect();
                let [el, rel] = v[..] else { return Err(bad()) };
                out.sun = Some((el.clamp(1.0, 89.0), rel));
            }
            "source" => out.source = rest.to_string(),
            _ => return Err(bad()),
        }
    }
    Ok(out)
}

/// The look lines for a look ([`parse`]'s inverse).
pub fn lines(l: &FlyLook) -> String {
    let mut s = format!("{RUN_FORMAT}\nkey {}\nstyle {}\n", l.key, l.style);
    if let Some((el, rel)) = l.sun {
        s.push_str(&format!("sun {el} {rel}\n"));
    }
    if !l.source.is_empty() {
        s.push_str(&format!("source {}\n", l.source));
    }
    s
}

/// A landscape round shot in its own Asset Studio scene: the sun, exposure
/// and fog its round pictures were shot with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoundLook {
    pub key: &'static str,
    pub style: &'static str,
    /// The scene's source file (src/), which the test reads.
    pub scene: &'static str,
    /// The sun's elevation and its bearing from the view's heading
    /// (degrees, negative from the left).
    pub sun: (f32, f32),
    pub exposure: f32,
    /// The distance fog's params the scene sets (empty: it draws none).
    pub fog: &'static [(&'static str, f32)],
    /// The landscape asset's params' prefix (`procedural.terrain.<asset>`).
    pub prefix: &'static str,
    /// The land the scene shapes before it places anything (`size`,
    /// `height`, `horizon`... under [`Self::prefix`]; empty: the asset's own).
    pub land: &'static [(&'static str, f32)],
    /// The scene's own light where it is not its style's outdoor light
    /// ([`outdoor`]), set over it (empty: the style's).
    pub light: &'static [(&'static str, ParamValue)],
}

/// The flat terrain's own mid-morning light in Cinematic Realism (flat.rs,
/// round 3): a warm sun from the side over a near-neutral hazy skylight, the
/// sky's blue in the shadows, the frame's saturation at 0.72 so the sward
/// reads olive and straw, no look haze. 2026-12-08: flown under the style's
/// outdoor light (a bluer fill, full saturation, the look's haze) the plain
/// came out darker and greener than its round.
const FLAT_LIGHT: [(&str, ParamValue); 15] = [
    ("render.light.color", ParamValue::Color([1.0, 0.8, 0.58])),
    ("render.light.intensity", ParamValue::F32(3.4)),
    ("render.ambient", ParamValue::Color([0.52, 0.52, 0.5])),
    ("render.saturation", ParamValue::F32(0.72)),
    ("render.shadow_tint", ParamValue::Color([0.55, 0.66, 1.0])),
    ("render.ao.strength", ParamValue::F32(0.4)),
    ("render.shadow_tint_strength", ParamValue::F32(0.5)),
    ("look.stylizedpbr.env_spec", ParamValue::F32(0.2)),
    ("look.stylizedpbr.fill", ParamValue::F32(0.0)),
    ("look.stylizedpbr.wrap", ParamValue::F32(0.1)),
    ("look.stylizedpbr.rim", ParamValue::F32(0.0)),
    ("render.ibl.strength", ParamValue::F32(0.5)),
    ("look.stylizedpbr.haze_near", ParamValue::F32(0.0)),
    ("look.stylizedpbr.pcss_light_deg", ParamValue::F32(0.6)),
    ("look.stylizedpbr.pcss_search", ParamValue::F32(4.0)),
];

const GHILLS_FOG: [(&str, f32); 4] = [
    ("procedural.sky.distance_fog.start", 120.0),
    ("procedural.sky.distance_fog.visibility", 2600.0),
    ("procedural.sky.distance_fog.height", 120.0),
    ("procedural.distance_fog.aloft", 0.03),
];
const FLAT_FOG: [(&str, f32); 3] = [("procedural.sky.distance_fog.start", 40.0), ("procedural.sky.distance_fog.visibility", 1600.0), ("procedural.distance_fog.aloft", 0.2)];
const GFLAT_FOG: [(&str, f32); 3] = [("procedural.sky.distance_fog.start", 40.0), ("procedural.sky.distance_fog.visibility", 2000.0), ("procedural.distance_fog.aloft", 0.0)];
const MOUNTAINS_FOG: [(&str, f32); 4] = [
    ("procedural.sky.distance_fog.start", 300.0),
    ("procedural.sky.distance_fog.visibility", 8000.0),
    ("procedural.sky.distance_fog.height", 300.0),
    ("procedural.distance_fog.aloft", 0.01),
];
const RANGES_FOG: [(&str, f32); 4] = [
    ("procedural.sky.distance_fog.start", 200.0),
    ("procedural.sky.distance_fog.visibility", 2_000.0),
    ("procedural.sky.distance_fog.height", 200.0),
    ("procedural.distance_fog.aloft", 0.01),
];

/// The Gothic rolling hills' land (ghills.rs `LAND`): a walker's scale, the
/// hills running on to the horizon.
const GHILLS_LAND: [(&str, f32); 10] = [
    ("size", 400.0),
    ("height", 44.0),
    ("feature_size", 170.0),
    ("roughness", 0.4),
    ("octaves", 5.0),
    ("resolution", 160.0),
    ("edge", 0.0),
    ("outcrops", 0.0),
    ("horizon", 9000.0),
    ("scars", 0.5),
];
/// The photoreal rolling hills' land (hills.rs `draw`).
const HILLS_LAND: [(&str, f32); 10] = [
    ("size", 400.0),
    ("height", 34.0),
    ("feature_size", 200.0),
    ("roughness", 0.42),
    ("octaves", 5.0),
    ("resolution", 200.0),
    ("edge", 0.0),
    ("outcrops", 1.0),
    ("horizon", 9000.0),
    ("scars", 0.55),
];
/// The plain (flat.rs `draw`): level ground on to the horizon.
const FLAT_LAND: [(&str, f32); 6] = [("size", 80.0), ("bumps", 0.0), ("edge", 0.0), ("horizon", 9000.0), ("lumps", 0.0), ("worn", 0.5)];
const GFLAT_LAND: [(&str, f32); 6] = [("size", 30.0), ("bumps", 0.0), ("edge", 0.0), ("horizon", 1800.0), ("lumps", 0.0), ("worn", 0.65)];
/// The massif's land (mountains.rs `draw`): its own square, the foothills
/// running on into hazy ranges.
const MOUNTAINS_LAND: [(&str, f32); 1] = [("horizon", 26_000.0)];

const HILLS: &str = "procedural.terrain.rolling_hills";
const FLAT: &str = "procedural.terrain.flat_terrain";
const MOUNTAINS: &str = "procedural.terrain.mountains";
const RANGES: &str = "procedural.terrain.mountain_ranges";

/// Every landscape round shot in a scene of its own (kit src/<scene>.rs),
/// in its style.
pub const ROUND_LOOKS: &[RoundLook] = &[
    RoundLook { key: "terrain-rolling-hills", style: "WK16", scene: "ghills.rs", sun: (28.0, -62.0), exposure: 2.0, fog: &GHILLS_FOG, prefix: HILLS, land: &GHILLS_LAND, light: &[] },
    RoundLook { key: "terrain-rolling-hills", style: "WK24", scene: "hills.rs", sun: (26.0, 105.0), exposure: 0.66, fog: &[], prefix: HILLS, land: &HILLS_LAND, light: &[] },
    RoundLook { key: "terrain-flat-terrain", style: "WK24", scene: "flat.rs", sun: (32.0, -75.0), exposure: 0.58, fog: &FLAT_FOG, prefix: FLAT, land: &FLAT_LAND, light: &FLAT_LIGHT },
    RoundLook { key: "terrain-flat-terrain", style: "WK16", scene: "flat.rs", sun: (32.0, 72.0), exposure: 0.9, fog: &GFLAT_FOG, prefix: FLAT, land: &GFLAT_LAND, light: &[] },
    RoundLook { key: "terrain-mountains", style: "WK24", scene: "mountains.rs", sun: (36.0, -78.0), exposure: 0.62, fog: &MOUNTAINS_FOG, prefix: MOUNTAINS, land: &MOUNTAINS_LAND, light: &[] },
    RoundLook { key: "terrain-mountains", style: "WK16", scene: "mountains.rs", sun: (36.0, -52.0), exposure: 0.85, fog: &MOUNTAINS_FOG, prefix: MOUNTAINS, land: &MOUNTAINS_LAND, light: &[] },
    RoundLook { key: "terrain-mountain-ranges", style: "WK24", scene: "ranges.rs", sun: (34.0, -105.0), exposure: 0.62, fog: &RANGES_FOG, prefix: RANGES, land: &[], light: &[] },
    RoundLook { key: "terrain-mountain-ranges", style: "WK16", scene: "ranges.rs", sun: (34.0, -70.0), exposure: 0.85, fog: &RANGES_FOG, prefix: RANGES, land: &[], light: &[] },
];

/// The round look of `key` in `style`, if it has a scene of its own.
pub fn round_look(key: &str, style: &str) -> Option<&'static RoundLook> {
    ROUND_LOOKS.iter().find(|r| r.key == key && r.style == style)
}

/// The square a round stands the player in, when its land runs on past it
/// to a horizon (`size` the asset's square, `horizon` how far the land runs
/// on, as the terrain itself reads them: past half the square, plus a metre).
pub fn square_of(size: Option<f32>, horizon: f32) -> Option<f32> {
    size.filter(|s| s.is_finite() && *s > 0.0 && horizon > *s * 0.5 + 1.0)
}

/// `ground` cut to a `square` round its middle (x and z; its heights kept).
pub fn cut_to_square(ground: Option<([f32; 3], [f32; 3])>, square: Option<f32>) -> Option<([f32; 3], [f32; 3])> {
    let (lo, hi) = ground?;
    let Some(s) = square else { return Some((lo, hi)) };
    let mut out = (lo, hi);
    for i in [0, 2] {
        let c = (lo[i] + hi[i]) * 0.5;
        out.0[i] = lo[i].max(c - s * 0.5);
        out.1[i] = hi[i].min(c + s * 0.5);
    }
    Some(out)
}

/// The triangles of a ground placed at `at` whose middle lies in a `square`
/// round it (all of them without one): the grass is laid on the round's
/// square, never spread thin over kilometres of horizon.
pub fn on_square(tris: &[[[f32; 3]; 3]], at: [f32; 3], square: Option<f32>) -> Vec<[[f32; 3]; 3]> {
    let Some(s) = square else { return tris.to_vec() };
    let h = s * 0.5;
    tris.iter().filter(|t| ((t[0][0] + t[1][0] + t[2][0]) / 3.0 - at[0]).abs() <= h && ((t[0][2] + t[1][2] + t[2][2]) / 3.0 - at[2]).abs() <= h).copied().collect()
}

/// The height of the ground `tris` at `x`, `z` (the highest triangle over
/// that point; `None` off them).
pub fn height_at(tris: &[[[f32; 3]; 3]], x: f32, z: f32) -> Option<f32> {
    let mut best: Option<f32> = None;
    for t in tris {
        let (a, b, c) = (t[0], t[1], t[2]);
        let d = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2]);
        if d.abs() < 1e-9 {
            continue;
        }
        let u = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / d;
        let v = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / d;
        let w = 1.0 - u - v;
        if u < -1e-4 || v < -1e-4 || w < -1e-4 {
            continue;
        }
        let y = u * a[1] + v * b[1] + w * c[1];
        best = Some(best.map_or(y, |h: f32| h.max(y)));
    }
    best
}

/// How far back from the square's middle (a share of its side), how high
/// over the ground there (a share of its side) a flown round starts, and how
/// far ahead it looks down at the ground (a share of its side): low enough
/// that the hedges and trees on the square read as themselves and the land
/// runs on behind into the round's haze (2026-12-08: the box framing started
/// 350 m up, the square a smudge). The grass keeps its round's own reach
/// (its style's recipe): from up here the lawn reads as the round's ground
/// wash, as in the round's own wide view, and its blades show as the flyer
/// comes down to walk (scenefly.rs, the note above `LandSet`).
pub const SQUARE_BACK: f32 = 0.4;
pub const SQUARE_UP: f32 = 0.06;
pub const SQUARE_LOOK: f32 = 0.25;

/// The start view over a round's `square` (side `s`) round `c` (x, z):
/// `(eye, look)`, from heading `yaw_deg` (degrees from +z towards +x, as
/// evani-core `fly::frame`), standing [`SQUARE_BACK`] of the side out and
/// [`SQUARE_UP`] of it over the higher of the ground there and at the middle,
/// looking at the ground [`SQUARE_LOOK`] of the side ahead, towards the
/// middle. `ground` gives the land's height (`floor` off it).
pub fn square_start(c: [f32; 2], s: f32, yaw_deg: f32, ground: impl Fn(f32, f32) -> Option<f32>, floor: f32) -> ([f32; 3], [f32; 3]) {
    let h = yaw_deg.to_radians();
    let (dx, dz) = (h.sin(), h.cos());
    let back = s * SQUARE_BACK;
    let (ex, ez) = (c[0] + dx * back, c[1] + dz * back);
    let mid = ground(c[0], c[1]).unwrap_or(floor);
    let under = ground(ex, ez).unwrap_or(mid);
    let ahead = back - s * SQUARE_LOOK;
    let (lx, lz) = (c[0] + dx * ahead, c[1] + dz * ahead);
    let at = ground(lx, lz).unwrap_or(mid);
    ([ex, under.max(mid) + s * SQUARE_UP, ez], [lx, at, lz])
}

/// A flown Gothic round's grade on the daylight look the fly build adds for
/// its sky dome's material (commons-render): the photoreal grade (its own
/// saturation 0.88 and a warm-highlight split) replaces the film look's
/// tonemap, where the round's `render.saturation` acted, so the hills came
/// out brown and the oaks green. Set to the round's saturation
/// ([`OUTDOOR_GOTHIC`]) with no split, the film look's own (2026-12-08).
pub const GOTHIC_GRADE: [(&str, ParamValue); 2] = [("look.photoreal.grade.saturation", ParamValue::F32(0.35)), ("look.photoreal.grade.split", ParamValue::F32(0.0))];

/// The grade a flown round sets on the daylight look for `style`.
pub fn grade(style: &str) -> &'static [(&'static str, ParamValue)] {
    if style == GOTHIC { &GOTHIC_GRADE } else { &[] }
}

/// Gothic Hand-Drawn's outdoor light (the Gothic rolling hills' scene,
/// ghills.rs `gothic_light`, column 202): a cold white sun, a broad
/// blue-grey fill so the shade is a slate wash, slate shadows, no sky glow,
/// the haze the fog block's alone, ink outlines on every edge the depth
/// shows. The sun's direction and the exposure are the round's.
pub const OUTDOOR_GOTHIC: [(&str, ParamValue); 30] = [
    ("aq.enabled", ParamValue::Bool(false)),
    ("render.light.color", ParamValue::Color([0.94, 0.96, 1.0])),
    ("render.light.intensity", ParamValue::F32(3.2)),
    ("render.ambient", ParamValue::Color([0.66, 0.69, 0.76])),
    ("render.shadow_tint", ParamValue::Color([0.66, 0.72, 0.85])),
    ("render.shadow_tint_strength", ParamValue::F32(0.6)),
    ("render.sky.studio", ParamValue::F32(0.0)),
    ("look.stylizedpbr.studio", ParamValue::F32(0.0)),
    ("sky.follow_light", ParamValue::Bool(true)),
    ("render.ibl.strength", ParamValue::F32(0.45)),
    ("render.ibl.specular", ParamValue::F32(0.0)),
    ("render.saturation", ParamValue::F32(0.35)),
    ("render.ao.strength", ParamValue::F32(0.4)),
    ("look.stylizedpbr.env_spec", ParamValue::F32(0.0)),
    ("look.stylizedpbr.spec", ParamValue::F32(0.0)),
    ("look.stylizedpbr.wrap", ParamValue::F32(0.25)),
    ("look.stylizedpbr.fill", ParamValue::F32(0.1)),
    ("look.stylizedpbr.rim", ParamValue::F32(0.0)),
    ("look.stylizedpbr.haze_near", ParamValue::F32(20_000.0)),
    ("look.stylizedpbr.haze_far", ParamValue::F32(120_000.0)),
    ("look.stylizedpbr.pcss_light_deg", ParamValue::F32(1.5)),
    ("look.stylizedpbr.pcss_search", ParamValue::F32(6.0)),
    ("render.clear_color", ParamValue::Color([0.36, 0.38, 0.42])),
    ("fx.outline.enabled", ParamValue::Bool(true)),
    ("fx.outline.thickness", ParamValue::F32(1.2)),
    ("fx.outline.strength", ParamValue::F32(0.7)),
    ("fx.outline.crease", ParamValue::F32(0.4)),
    ("fx.outline.depth_sensitivity", ParamValue::F32(2.0)),
    ("fx.outline.color", ParamValue::Color([0.015, 0.018, 0.026])),
    ("fx.shadows.distance", ParamValue::F32(700.0)),
];

/// Cinematic Realism's outdoor light (the mountains' and the ranges' scenes,
/// mountains.rs and ranges.rs, mid-morning): a warm white sun, the sky's blue
/// as the ambient and in the shadows, no studio panels; the sky the dome
/// block's and the haze the fog block's.
pub const OUTDOOR_REALISM: [(&str, ParamValue); 18] = [
    ("aq.enabled", ParamValue::Bool(false)),
    ("render.light.color", ParamValue::Color([1.0, 0.95, 0.88])),
    ("render.light.intensity", ParamValue::F32(3.2)),
    ("render.ambient", ParamValue::Color([0.36, 0.44, 0.62])),
    ("render.shadow_tint", ParamValue::Color([0.55, 0.66, 1.0])),
    ("render.sky.studio", ParamValue::F32(0.0)),
    ("look.stylizedpbr.studio", ParamValue::F32(0.0)),
    ("sky.follow_light", ParamValue::Bool(true)),
    ("render.ao.strength", ParamValue::F32(0.3)),
    ("render.shadow_tint_strength", ParamValue::F32(0.55)),
    ("look.stylizedpbr.env_spec", ParamValue::F32(0.25)),
    ("look.stylizedpbr.fill", ParamValue::F32(0.0)),
    ("look.stylizedpbr.wrap", ParamValue::F32(0.1)),
    ("look.stylizedpbr.rim", ParamValue::F32(0.0)),
    ("render.ibl.strength", ParamValue::F32(0.4)),
    ("look.stylizedpbr.haze_near", ParamValue::F32(20_000.0)),
    ("look.stylizedpbr.haze_far", ParamValue::F32(120_000.0)),
    ("fx.shadows.distance", ParamValue::F32(700.0)),
];

/// The style's outdoor light ([`OUTDOOR_GOTHIC`] for Gothic Hand-Drawn,
/// [`OUTDOOR_REALISM`] for every other style).
pub fn outdoor(style: &str) -> &'static [(&'static str, ParamValue)] {
    if style == GOTHIC { &OUTDOOR_GOTHIC } else { &OUTDOOR_REALISM }
}

/// Gothic Hand-Drawn's style id.
pub const GOTHIC: &str = "WK16";

/// A style's own exposure under its outdoor light where a scene gives none
/// (the mountains' and ranges' scenes agree: 0.85 Gothic, 0.62 the rest).
pub fn exposure_of(style: &str) -> f32 {
    if style == GOTHIC { 0.85 } else { 0.62 }
}

/// The sun of a scene with no set-up sun: the server's default for a scene
/// (35 degrees up, 110 degrees round from its camera, so from the camera's
/// left and a little ahead: -70 from the heading).
pub const DEFAULT_SUN: (f32, f32) = (35.0, -70.0);

/// The distance fog of a scene with no round scene of its own: the
/// community scenes' (60 m clear, a light haze aloft), seeing at least
/// across the scene (`span`, its widest metres), so the far side shows.
pub fn fog_for(span: f32) -> Vec<(&'static str, f32)> {
    let vis = if span.is_finite() { span.max(1200.0) } else { 1200.0 };
    vec![("procedural.sky.distance_fog.start", 60.0), ("procedural.sky.distance_fog.visibility", vis), ("procedural.distance_fog.aloft", 0.08)]
}

/// The flown scene's look, resolved: the round's scene where it has one,
/// else the set-up's sun and the style's defaults.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolved {
    pub style: String,
    pub sun: (f32, f32),
    pub exposure: f32,
    pub fog: Vec<(&'static str, f32)>,
    /// The round scene's own light over its style's (`RoundLook::light`).
    pub light: &'static [(&'static str, ParamValue)],
    /// What it came from, for the load line.
    pub from: String,
}

/// Resolve `look` for a scene `span` metres across.
pub fn resolve(look: &FlyLook, span: f32) -> Resolved {
    let style = if look.style.is_empty() { evani_procedural::REALISM.to_string() } else { look.style.clone() };
    match round_look(&look.key, &style) {
        Some(r) => Resolved { style, sun: r.sun, exposure: r.exposure, fog: r.fog.to_vec(), light: r.light, from: format!("the round's own scene ({})", r.scene) },
        None => Resolved {
            sun: look.sun.unwrap_or(DEFAULT_SUN),
            exposure: exposure_of(&style),
            fog: fog_for(span),
            light: &[],
            from: if look.source.is_empty() { "the server's default scene set-up".into() } else { look.source.clone() },
            style,
        },
    }
}

/// The sun's field bearing (degrees from +z towards +x, as
/// `kit.proc_field.sun_yaw_deg` and `render.light.direction`) for a view
/// from `eye` towards `target` with the sun `rel` degrees round from its
/// heading (negative: from the left).
pub fn sun_yaw(eye: [f32; 3], target: [f32; 3], rel: f32) -> f32 {
    let (fx, fz) = (target[0] - eye[0], target[2] - eye[2]);
    let len = (fx * fx + fz * fz).sqrt();
    let (fx, fz) = if len > 1e-4 { (fx / len, fz / len) } else { (0.0, -1.0) };
    // Right of the heading (looking along -z, right is +x).
    let (rx, rz) = (-fz, fx);
    let (s, c) = rel.to_radians().sin_cos();
    let (x, z) = (fx * c + rx * s, fz * c + rz * s);
    x.atan2(z).to_degrees()
}

/// The style's number for `kit.proc_field.style` (`WK16` -> 16; Realism 0).
pub fn style_number(style: &str) -> f32 {
    style.strip_prefix("WK").and_then(|n| n.parse::<u32>().ok()).filter(|n| (1..=23).contains(n)).map_or(0.0, |n| n as f32)
}

#[cfg(test)]
mod square_tests {
    /// A ground of two triangles (a 10 m tile, rising 1 m per metre east).
    const TILE: [[[f32; 3]; 3]; 2] = [[[0.0, 0.0, 0.0], [10.0, 10.0, 0.0], [10.0, 10.0, 10.0]], [[0.0, 0.0, 0.0], [10.0, 10.0, 10.0], [0.0, 0.0, 10.0]]];

    #[test]
    fn the_ground_height_is_read_off_its_triangles() {
        assert!((super::height_at(&TILE, 3.0, 7.0).unwrap_or(-1.0) - 3.0).abs() < 1e-4);
        assert!((super::height_at(&TILE, 8.0, 1.0).unwrap_or(-1.0) - 8.0).abs() < 1e-4);
        assert_eq!(super::height_at(&TILE, 11.0, 5.0), None);
    }

    #[test]
    fn a_square_start_stands_back_and_up_over_the_higher_ground() {
        let (eye, look) = super::square_start([0.0, 0.0], 400.0, 90.0, |x, _| Some(x * 0.1), 0.0);
        // East (heading 90): 160 m out, over ground 16 m up, 24 m higher,
        // looking at the ground 100 m ahead (60 m east, 6 m up).
        assert!((eye[0] - 160.0).abs() < 1e-3 && eye[2].abs() < 1e-3, "{eye:?}");
        assert!((eye[1] - 40.0).abs() < 1e-3, "{eye:?}");
        assert!((look[0] - 60.0).abs() < 1e-3 && (look[1] - 6.0).abs() < 1e-3 && look[2].abs() < 1e-3, "{look:?}");
        // Off the ground: the floor given.
        let (eye, look) = super::square_start([5.0, 5.0], 100.0, 0.0, |_, _| None, 7.0);
        assert!((look[1] - 7.0).abs() < 1e-3 && (look[2] - 20.0).abs() < 1e-3, "{look:?}");
        assert!((eye[1] - 13.0).abs() < 1e-3 && (eye[2] - 45.0).abs() < 1e-3, "{eye:?}");
    }

    /// The Gothic grade on the daylight look is the round's own saturation.
    #[test]
    fn a_gothic_flight_grades_at_its_rounds_saturation() {
        let round = super::OUTDOOR_GOTHIC.iter().find(|(n, _)| *n == "render.saturation").map(|(_, v)| *v);
        let flown = super::grade(super::GOTHIC).iter().find(|(n, _)| *n == "look.photoreal.grade.saturation").map(|(_, v)| *v);
        assert!(round.is_some() && round == flown, "{round:?} {flown:?}");
        assert!(super::grade(evani_procedural::REALISM).is_empty(), "a realism round's own app layers the daylight grade as it is");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn look_lines_read_back() {
        let l = FlyLook { key: "terrain-mountains".into(), style: "WK16".into(), sun: Some((35.0, -70.0)), source: "the catalogue's reference shot".into() };
        assert_eq!(parse(&lines(&l)), Ok(l));
        assert!(parse("evani-fly-look/1\nstyle WK99\n").is_err(), "not a style");
        assert!(parse("evani-fly-look/1\nsun 30\n").is_err());
        assert!(parse("nope\n").is_err());
    }

    /// Each round look holds the numbers its own scene shoots with: its
    /// `sun_el`, `sun_az` and `exposure` params' defaults and its fog list
    /// (read from the scene's source, which the build may leave out).
    #[test]
    fn the_table_follows_each_rounds_own_scene() {
        let src = |f: &str| -> &'static str {
            match f {
                "ghills.rs" => include_str!("ghills.rs"),
                "hills.rs" => include_str!("hills.rs"),
                "flat.rs" => include_str!("flat.rs"),
                "mountains.rs" => include_str!("mountains.rs"),
                "ranges.rs" => include_str!("ranges.rs"),
                _ => "",
            }
        };
        // No whitespace, and no digit separators (`2_000.0`).
        let squash = |s: &str| {
            let t: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
            t.iter().enumerate().filter(|(i, c)| !(**c == '_' && *i > 0 && t[i - 1].is_ascii_digit())).map(|(_, c)| *c).collect::<String>()
        };
        let num = |x: f32| {
            let s = format!("{x:?}");
            if s.contains('.') { s } else { format!("{s}.0") }
        };
        for r in ROUND_LOOKS {
            let s = squash(src(r.scene));
            assert!(!s.is_empty(), "{}", r.scene);
            let gothic = r.style == GOTHIC;
            // A scene shot in two styles picks its value by style.
            let has = |name: &str, v: f32| {
                let v = num(v);
                s.contains(&format!("p(\"{name}\",{v},"))
                    || (gothic && (s.contains(&format!("p(\"{name}\",ifcfg!(feature=\"gflat\"){{{v}}}")) || s.contains(&format!("p(\"{name}\",ifgothic{{{v}}}")) || s.contains(&format!("p(\"{name}\",g(")) && s.contains(&format!(",{v}),"))))
                    || (!gothic && (s.contains(&format!("}}else{{{v}}},")) || s.contains(&format!("p(\"{name}\",g({v},"))))
            };
            assert!(has("sun_el", r.sun.0), "{} {}: sun_el {}", r.key, r.style, r.sun.0);
            assert!(has("sun_az", r.sun.1), "{} {}: sun_az {}", r.key, r.style, r.sun.1);
            assert!(has("exposure", r.exposure), "{} {}: exposure {}", r.key, r.style, r.exposure);
            for (name, v) in r.fog {
                assert!(s.contains(&format!("(\"{name}\",{})", num(*v))), "{} {}: {name} {v} is not in {}", r.key, r.style, r.scene);
            }
            // The land: the scene's own asset, and each value it shapes it
            // with, written out or as a `const` (picked by style where the
            // scene is built in two).
            if !r.land.is_empty() {
                assert!(s.contains(&format!("constPREFIX:&str=\"{}\";", r.prefix)), "{} {}: {} is not {}'s asset", r.key, r.style, r.prefix, r.scene);
            }
            for (name, v) in r.land {
                assert!(sets_land(&s, name, &num(*v), gothic), "{} {}: the land's {name} {v} is not what {} sets", r.key, r.style, r.scene);
            }
        }
        // The Gothic hills' light is this list (ghills.rs sets it).
        assert!(src("ghills.rs").contains("crate::scenelook::OUTDOOR_GOTHIC"));
        // A round's own light is what its scene sets.
        for r in ROUND_LOOKS {
            let s = squash(src(r.scene));
            for (name, v) in r.light {
                let v = match v {
                    ParamValue::F32(x) => format!("ParamValue::F32({})", num(*x)),
                    ParamValue::Color(c) => format!("ParamValue::Color([{},{},{}])", num(c[0]), num(c[1]), num(c[2])),
                    other => format!("{other:?}"),
                };
                assert!(s.contains(&format!("set(&mutreg,\"{name}\",{v});")), "{} {}: {name} {v} is not what {} sets", r.key, r.style, r.scene);
            }
        }
    }

    /// Whether a scene's squashed source sets its land's `name` to `v`:
    /// `("name",v)`, `("name",CONST)` or `{PREFIX}.name"),ParamValue::F32(CONST)`
    /// with `constCONST:f32=v;` (or `=ifcfg!(feature="gflat"){g}else{v};`).
    fn sets_land(s: &str, name: &str, v: &str, gothic: bool) -> bool {
        if s.contains(&format!("(\"{name}\",{v})")) {
            return true;
        }
        let value_of = |ident: &str| -> Option<String> {
            let at = s.find(&format!("const{ident}:f32="))? + ident.len() + 10;
            let rest = &s[at..s[at..].find(';').map_or(s.len(), |e| at + e)];
            match rest.strip_prefix("ifcfg!(feature=\"gflat\"){") {
                Some(r) => {
                    let (g, other) = r.split_once("}else{")?;
                    Some(if gothic { g.to_string() } else { other.trim_end_matches('}').to_string() })
                }
                None => Some(rest.to_string()),
            }
        };
        let ident = |from: usize| -> String { s[from..].chars().take_while(|c| c.is_ascii_uppercase() || *c == '_').collect() };
        for open in [format!("(\"{name}\","), format!("{{PREFIX}}.{name}\"),ParamValue::F32(")] {
            let mut from = 0;
            while let Some(i) = s[from..].find(&open) {
                let at = from + i + open.len();
                let id = ident(at);
                if !id.is_empty() && value_of(&id).as_deref() == Some(v) {
                    return true;
                }
                from = at;
            }
        }
        false
    }

    /// A land running on to a horizon is framed and grassed on its square;
    /// a plot alone keeps its whole ground.
    #[test]
    fn the_start_view_frames_the_rounds_square_not_its_horizon() {
        assert_eq!(square_of(Some(400.0), 9000.0), Some(400.0));
        assert_eq!(square_of(Some(400.0), 0.0), None, "no horizon: the plot alone");
        assert_eq!(square_of(None, 9000.0), None);
        let ground = Some(([-9000.0, -5.0, -9000.0], [9000.0, 60.0, 9000.0]));
        assert_eq!(cut_to_square(ground, Some(400.0)), Some(([-200.0, -5.0, -200.0], [200.0, 60.0, 200.0])));
        assert_eq!(cut_to_square(ground, None), ground);
        let small = Some(([-10.0, 0.0, -10.0], [10.0, 1.0, 10.0]));
        assert_eq!(cut_to_square(small, Some(400.0)), small, "never wider than the ground");
        let t = |x: f32| [[x, 0.0, 0.0], [x + 1.0, 0.0, 0.0], [x, 0.0, 1.0]];
        assert_eq!(on_square(&[t(0.0), t(150.0), t(3000.0)], [0.0; 3], Some(400.0)).len(), 2);
        assert_eq!(on_square(&[t(0.0), t(3000.0)], [0.0; 3], None).len(), 2);
        // Every round that runs its land on to a horizon names its square
        // (the rolling hills' and the plain's `size`).
        for r in ROUND_LOOKS.iter().filter(|r| r.land.iter().any(|(n, _)| *n == "horizon")) {
            let size = r.land.iter().find(|(n, _)| *n == "size").map(|(_, v)| *v);
            let horizon = r.land.iter().find(|(n, _)| *n == "horizon").map_or(0.0, |(_, v)| *v);
            if size.is_some() {
                assert!(square_of(size, horizon).is_some(), "{} {}", r.key, r.style);
            }
        }
    }

    #[test]
    fn a_scene_without_a_round_scene_takes_its_setups_sun() {
        let l = FlyLook { key: "water-lakes".into(), style: "WK24".into(), sun: Some((20.0, 40.0)), source: "the catalogue's reference shot".into() };
        let r = resolve(&l, 3000.0);
        assert_eq!((r.sun, r.exposure), ((20.0, 40.0), 0.62));
        assert!(r.fog.iter().any(|(n, v)| *n == "procedural.sky.distance_fog.visibility" && *v == 3000.0));
        let h = resolve(&FlyLook { key: "terrain-rolling-hills".into(), style: "WK16".into(), sun: Some((20.0, 40.0)), ..FlyLook::default() }, 400.0);
        assert_eq!((h.sun, h.exposure), ((28.0, -62.0), 2.0), "the round's own scene wins");
        assert_eq!(resolve(&FlyLook::default(), 10.0).style, "WK24");
    }

    #[test]
    fn the_sun_turns_with_the_start_view() {
        // Looking along -z: straight ahead is -z (180), from the left -x (-90).
        let e = [0.0, 10.0, 0.0];
        assert!((sun_yaw(e, [0.0, 0.0, -10.0], 0.0).abs() - 180.0).abs() < 1e-3);
        assert!((sun_yaw(e, [0.0, 0.0, -10.0], -90.0) + 90.0).abs() < 1e-3);
        assert!((sun_yaw(e, [0.0, 0.0, -10.0], 90.0) - 90.0).abs() < 1e-3);
        assert_eq!(style_number("WK16"), 16.0);
        assert_eq!(style_number("WK24"), 0.0);
    }
}
