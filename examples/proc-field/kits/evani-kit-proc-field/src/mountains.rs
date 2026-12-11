// evani-block slot: mountain 10
// evani-block feature: mountains
// evani-block run: all(feature = "mountains", not(any(feature = "scree", feature = "hills", feature = "cave", feature = "ranges")))

//! The mountains built from their blocks (feature `mountains`, Evani.commons
//! column 119, round 1, 2026-11-26): the procedural library's mountain massif
//! (`terrain-mountains`, 4.4 km across, its summit 1.2 km up) drawn as a game
//! gets it from its building blocks (catalog/procedural/blocks.json), under
//! its reference picture's two cameras and its light (mid-morning sun from
//! one side, a light haze in the distance).
//!
//! The land is the asset's own (`blocks` 1: rock, the strata's darker beds,
//! humus, stony soil, the valley's gravel and the worn path, in height
//! bands); everything else is a linked block in its folded version, never
//! drawn here:
//!
//! * the snow (`material:ground.snow.fresh`) and the moss
//!   (`vegetation-moss-patches`, inside the alpine meadow mix) are condition
//!   layers laid band by band on the land's parts by their masks, through the
//!   `Composition` the procedural module draws the land with;
//! * the scree slope (`rocks-scree-slopes`) is a part of its own, laid at the
//!   foot of a rock slope in the player's view;
//! * the boulders (`rocks-medium-rocks`), the meadow's shrubs
//!   (`vegetation-shrubs`) and the forest (`trees-dense-forest-clusters`, its
//!   trees the Pine trees block) are the composition's scattered copies, at
//!   each link's density, scale range and bands, laid round the player's
//!   stand ([`linked::assemble_near`]) out to each link's impostor distance:
//!   the procedural module has no LOD or impostor path yet, so past it none
//!   are drawn (reported). A forest cluster is laid as its own scattered pine
//!   groups (its assembly), each on the mountain's ground where the land's
//!   own forest grows; overlapping clusters share their ground (one pine
//!   group to a cell of the cluster's own spacing). The clusters' needle
//!   floors are level discs 72 m across that would stand metres out of the
//!   massif's slopes, so they are left out (reported);
//! * the short grass (`vegetation-short-grass`, inside the alpine meadow mix)
//!   is a cover evani-grass lays round the player where the mix's mask holds;
//! * the dynamic sky dome and the distance fog are parts, each with its
//!   folded recipe, the fog's reach set for kilometres.
//!
//! A block this build lacks is logged as an error, never drawn as a
//! stand-in.
//!
//! `kit.proc_field.mountains_view`: 0 the aerial overview (the reference's
//! left panel), 1 the player's eye (the right panel: 1.7 m over the foothills
//! at the mountain's foot, the summit ahead), 2 a close-up of the upper
//! slopes, 3 the meadow at the player's feet.

use std::collections::HashSet;

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{PluginContext, PluginError};
use evani_procedural::compose::{Instance, Mask, Options, Term};
use evani_procedural::{Output, ProcScene, Registry, Values};
use evani_procedural_lib::evani_grass::Grass;
use evani_procedural_lib::evani_material_proc as mp;
use evani_procedural_lib::mountain::{GOTHIC, Land};
use evani_procedural_lib::{linked, skydome};
use evani_render::RenderWorld;

const KEY: &str = "terrain-mountains";
const PREFIX: &str = "procedural.terrain.mountains";
const FOREST: &str = "trees-dense-forest-clusters";
const SCREE: &str = "rocks-scree-slopes";
/// How far round the massif the asset draws its own land (its `horizon`, m
/// from the middle) and how far round the player's stand it refines the
/// ground (its `focus_radius`, m).
const HORIZON: f32 = 26_000.0;
const FOCUS_RADIUS: f32 = 260.0;
/// The distance fog over kilometres of land: four of the fog block's own
/// registered params (the rest is its folded recipe; its staging's reach,
/// 74 m, would hide the massif from its foot). A light haze, the
/// reference's: an 8 km reach along the ground (clear for the first 300 m)
/// in a ground layer 300 m deep on the valley floor (the fog's placement),
/// with a hundredth aloft. The massif seen from its foot (2 km) is under a
/// tenth of it and from the air (4 km down the slant) about a fifth, while
/// the far ranges at eye height, 20 km out, all but vanish into it. (The
/// first try, a 2 km reach with 0.06 aloft, laid half the fog over the
/// whole aerial view.)
pub const FOG: [(&str, f32); 4] = [
    ("procedural.sky.distance_fog.start", 300.0),
    ("procedural.sky.distance_fog.visibility", 8000.0),
    ("procedural.sky.distance_fog.height", 300.0),
    ("procedural.distance_fog.aloft", 0.01),
];
/// The stand's clearing ahead: how far (m) and how wide either side of the
/// view-1 camera's heading (degrees) no pine group stands.
const CLEARING: [f32; 2] = [130.0, 36.0];
/// The background from the air (linear): a dark ground tone, so the hair
/// cracks where the land's square meets the land round it never flash the
/// pale horizon colour through the dome left open below the horizon.
const AIR_BACKDROP: [f32; 3] = [0.07, 0.062, 0.05];
/// The side both cameras look from (degrees from +z towards +x).
const YAW: f32 = 0.0;
/// The film look's own studio haze (m: where it starts, where it is
/// whole): out past the far ranges, so the fog block alone hazes the land.
const LOOK_HAZE: [f32; 2] = [20_000.0, 120_000.0];
/// The aerial overview: pitch (degrees down), its distance out from the
/// summit and height over it (m), as the column 19 scene solved them.
const AERIAL_PITCH: f32 = 30.0;
const AERIAL_OUT: f32 = 3500.0;
const AERIAL_OVER: f32 = 550.0;
/// The scatter's reach round the stand (m): the farthest any link's copies
/// are laid (each link's own impostor distance caps its copies within it).
const REACH: f32 = 420.0;
/// The most pine groups laid (nearest the stand first): the GPU's share for
/// the forest at full detail.
const TREES: usize = 1500;
/// Cluster assemblies to vary the stands (each its own seed).
const STANDS: u32 = 3;

#[derive(Debug, Clone, Copy)]
pub struct Mountains {
    gothic: bool,
    view: F32Param,
    yaw: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    exposure: F32Param,
    trees: F32Param,
    /// Whether the land's params were set.
    set: bool,
    /// Frames to wait before placing, so the library makes the land once
    /// with every param set.
    wait: u32,
    placed: bool,
    /// The view and light the scene was last set up for (NaN: not yet).
    lit_for: [f32; 4],
    /// The summit and the player's eye.
    summit: [f32; 3],
    stand: [f32; 3],
    /// The scree's toe (where the player's view finds it).
    scree: [f32; 3],
    grass: bool,
    grass_wait: u32,
}

/// What was laid: per block, how many copies (for the tests and the log).
#[derive(Debug, Clone, Default)]
pub struct Laid {
    pub counts: Vec<(&'static str, usize)>,
    pub notes: Vec<String>,
    /// The short grass cover's mask (the alpine meadow's terms) and slope
    /// band, and the land's height span (lowest, span) it reads.
    pub cover: Option<(Vec<Term>, [f32; 2])>,
    pub span: [f32; 2],
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    build_styled(kit, false)
}

pub(crate) fn build_styled(kit: &mut PluginContext, gothic: bool) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(&format!("kit.proc_field.mountains_{name}"), v).range(lo, hi).describe(what);
    let view = kit.param_f32(p("view", 0.0, 0.0, 3.0, "0 the aerial overview (the reference's left panel), 1 the player's eye at the mountain's foot (the right panel), 2 the upper slopes, 3 the meadow at the player's feet").step(1.0))?;
    // Round 1: the near side (0), the valley's gravel bed running down
    // towards the aerial camera as the reference's. The far side (180) gave
    // a level stand with more of the summit in sight by the probe
    // (probe_stands_by_bearing), but its player's view looked into a nearer
    // rise with no massif in frame.
    let yaw = kit.param_f32(p("yaw", YAW, -180.0, 180.0, "The side the cameras look from (degrees from +z towards +x)"))?;
    let sun_az = kit.param_f32(p("sun_az", if gothic { -52.0 } else { -78.0 }, -180.0, 180.0, "The sun's bearing from the camera's heading (degrees; negative: from the camera's left)"))?;
    let sun_el = kit.param_f32(p("sun_el", 36.0, 5.0, 89.0, "The sun's elevation (degrees; mid-morning)"))?;
    let exposure = kit.param_f32(p("exposure", if gothic { 0.85 } else { 0.62 }, 0.05, 4.0, "The picture's exposure"))?;
    let trees = kit.param_f32(p("trees", if gothic { 300.0 } else { TREES as f32 }, 0.0, 6000.0, "The most pine groups the forest lays round the player (nearest first)").step(1.0))?;
    // Its dynamic sky dome block, as a game installs it: the sky alone,
    // started with the dome's folded photoreal recipe.
    let mut pw = mp::ProcWorld::sky_only().map_err(|e| PluginError(format!("mountains: the sky dome: {e}")))?;
    pw.sky = if gothic { skydome::gothic() } else { skydome::photoreal() };
    if gothic {
        // The dome is depth-tested. Keep it behind the massif from either camera.
        pw.sky_radius = 65_000.0;
    }
    {
        let mut reg = kit.world.res_mut::<ParamRegistry>();
        pw.register_params(&mut reg).map_err(|e| PluginError(format!("mountains: the sky dome: {e}")))?;
    }
    kit.resource(pw);
    kit.system(mp::system());
    // The procedural module draws the land with its links: the snow and the
    // moss laid on its parts by their masks; the pines in their bark and
    // needles.
    kit.resource(evani_procedural_lib::composition());
    kit.resource(Laid::default());
    kit.resource(Mountains {
        gothic,
        view,
        yaw,
        sun_az,
        sun_el,
        exposure,
        trees,
        set: false,
        wait: 0,
        placed: false,
        lit_for: [f32::NAN; 4],
        summit: [0.0, 1200.0, 0.0],
        stand: [0.0, 100.0, 2000.0],
        scree: [0.0; 3],
        grass: false,
        grass_wait: 0,
    });
    Ok(())
}

fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(v) = reg.value(id).and_then(|like| evani_procedural::studio::coerce(like, v))
    {
        let _ = reg.set(id, v);
    }
}

/// A camera at `eye` looking `pitch` degrees down (negative: up) on heading
/// `yaw` (degrees from -z towards +x), a vertical field of view `fov`.
fn look(eye: [f32; 3], yaw: f32, pitch: f32, fov: f32) -> CameraPose {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    let d = [y.sin() * p.cos(), -p.sin(), -y.cos() * p.cos()];
    CameraPose { eye, target: [eye[0] + d[0] * 100.0, eye[1] + d[1] * 100.0, eye[2] + d[2] * 100.0], up: [0.0, 1.0, 0.0], fov_y_deg: fov }
}

/// The land's values as the scene sets them.
fn land_values(world: &World) -> Option<(Values, u64)> {
    let r = world.try_res::<Registry>()?;
    let reg = world.try_res::<ParamRegistry>()?;
    r.values(&reg, KEY)
}

/// The steepest slope (degrees) the snow block's link on the mountain lays
/// snow on: its mask's slope term.
pub fn snow_slope() -> Option<f32> {
    evani_procedural_lib::blocks_table::GRAPH.edges(KEY).iter().find_map(|e| match e.kind {
        evani_procedural::compose::Kind::Layer(l) if l.condition == Some("snow") => l.mask.iter().find(|t| t.by == Mask::Slope).and_then(|t| t.max),
        _ => None,
    })
}

fn slope_deg(n: [f32; 3]) -> f32 {
    n[1].clamp(-1.0, 1.0).acos().to_degrees()
}

/// Whether a point holds every term of a mask at their middles (the
/// composition keeps a copy where the mask's weight passes a half): height
/// as a share of the land's span, slope in degrees; other terms hold.
pub fn holds(mask: &[Term], hf: f32, slope: f32) -> bool {
    mask.iter().all(|t| {
        let v = match t.by {
            Mask::Height => hf,
            Mask::Slope => slope,
            Mask::Curvature | Mask::Noise => return true,
        };
        t.min.is_none_or(|m| v >= m) && t.max.is_none_or(|m| v <= m)
    })
}

/// The summit and an open stand on the foothills at the massif's foot, 0.9
/// to 2.4 km out on the cameras' side (`yaw`), as the reference's player: in
/// a meadow (inside the alpine meadow's mask `meadow`, on the land's height
/// span `lo`, `span`, low in its band: the foothills), gentle, open where
/// the player stands with the forest close by, the summit in sight ahead
/// over lower ground (round 1: the first stand, high in the band and 1.5 km
/// out, looked into a nearer ridge that hid the summit).
pub fn find_stand(land: &Land, v: &Values, yaw: f32, meadow: &[Term], lo: f32, span: f32) -> ([f32; 3], [f32; 3]) {
    find_stand_for(land, v, yaw, meadow, [lo, span], false)
}

fn find_stand_for(land: &Land, v: &Values, yaw: f32, meadow: &[Term], [lo, span]: [f32; 2], gothic: bool) -> ([f32; 3], [f32; 3]) {
    let s = land.summit();
    let half = land.size * 0.5 - 60.0;
    // Where in the band the stand is best (m): low in it, on the foothills.
    let band = meadow.iter().find(|t| t.by == Mask::Height).map_or([0.15, 0.6], |t| [t.min.unwrap_or(0.0), t.max.unwrap_or(1.0)]);
    let mid = lo + span * (0.85 * band[0] + 0.15 * band[1]);
    let width = (span * (band[1] - band[0]) * 0.5).max(1.0);
    let (mut best, mut at) = (f32::MAX, [s[0] + yaw.to_radians().sin() * 1800.0, 0.0, s[2] + yaw.to_radians().cos() * 1800.0]);
    let rows = if gothic { 48 } else { 39 };
    for k in 0..(rows * 26) {
        let dist = 900.0 + 40.0 * (k / 26) as f32;
        let off = (k % 26) as f32 * 4.0 - 50.0;
        let b = (yaw + off).to_radians();
        let (x, z) = (s[0] + b.sin() * dist, s[2] + b.cos() * dist);
        if x.abs() > half || z.abs() > half {
            continue;
        }
        let y = land.height(x, z);
        let n = land.normal(x, z);
        if !holds(meadow, (y - lo) / span, slope_deg(n)) {
            continue;
        }
        let ring = |r: f32| (0..8).map(|i| {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            land.forest_at(v, x + r * a.cos(), z + r * a.sin())
        }).sum::<f32>() / 8.0;
        let river = if land.river(x, z) < 70.0 { 2.0 } else { 0.0 };
        // The summit and the upper face below it in sight over lower ground.
        let hidden = (1.0 - summit_seen(land, [x, y + 1.7, z])) * if gothic { 36.0 } else { 8.0 };
        let distance_cost = if gothic { (dist - 2450.0).abs() / 190.0 } else { (dist - 1900.0).abs() / 600.0 };
        let rise = if gothic {
            let a = (s[0] - x).atan2(z - s[2]);
            (land.height(x + 75.0 * a.sin(), z - 75.0 * a.cos()) - y).max(0.0) / 10.0
        } else {
            0.0
        };
        let score = river
            + hidden
            + rise
            + land.forest_at(v, x, z) * 3.0
            + ring(16.0) * 2.0
            + (1.0 - ring(60.0))
            // Gentle ground: a 15 degree side slope costs as much as the
            // summit half hidden (round 1's first stands stood on 20 to 27
            // degree slopes, looking along the hillside).
            + (1.0 - n[1]) * 40.0
            + (y - mid).abs() / width * 1.5
            + off.abs() / 40.0
            + distance_cost;
        if score < best {
            best = score;
            at = [x, y, z];
        }
    }
    (s, at)
}

/// How much of the summit and its upper face (points on the land 0 to 600 m
/// down from the summit towards `eye`) is in sight from `eye`: the share of
/// them whose line from the eye clears the land between (0 to 1).
pub fn summit_seen(land: &Land, eye: [f32; 3]) -> f32 {
    let s = land.summit();
    let (dx, dz) = (eye[0] - s[0], eye[2] - s[2]);
    let l = dx.hypot(dz).max(1.0);
    let (ux, uz) = (dx / l, dz / l);
    let marks = 6;
    let seen = (0..marks)
        .filter(|&k| {
            let d = (k as f32 * 120.0).min(l * 0.5);
            let (px, pz) = (s[0] + ux * d, s[2] + uz * d);
            let p = [px, land.height(px, pz) + 3.0, pz];
            (1..58).all(|i| {
                let t = i as f32 / 60.0;
                let (qx, qy, qz) = (eye[0] + (p[0] - eye[0]) * t, eye[1] + (p[1] - eye[1]) * t, eye[2] + (p[2] - eye[2]) * t);
                land.height(qx, qz) < qy - 1.0
            })
        })
        .count();
    seen as f32 / marks as f32
}

/// Lay the forest clusters: each cluster copy is laid as its own pine groups
/// (`stands`: its assembly's copies, round its middle, in its own frame; a
/// cluster takes stand `k % stands.len()`), turned and scaled with the copy,
/// each pine group standing on the mountain's ground (`ground`) where the
/// land's own forest grows (`forest`) on a slope within its link's band
/// (`slope_ok`). Overlapping clusters share their ground: one pine group to
/// a `cell` m square. The nearest `budget` to `near` are kept.
pub fn lay_forest(clusters: &[Instance], stands: &[Vec<Instance>], cell: f32, near: [f32; 2], budget: usize, ground: &dyn Fn(f32, f32) -> f32, forest: &dyn Fn(f32, f32) -> bool, slope_ok: &dyn Fn(f32, f32) -> bool) -> Vec<Instance> {
    if stands.is_empty() || stands.iter().all(Vec::is_empty) {
        return Vec::new();
    }
    let mut order: Vec<&Instance> = clusters.iter().collect();
    let d2 = |p: [f32; 3]| (p[0] - near[0]).powi(2) + (p[2] - near[1]).powi(2);
    order.sort_by(|a, b| d2(a.position).total_cmp(&d2(b.position)));
    let mut taken: HashSet<(i32, i32)> = HashSet::new();
    let mut out: Vec<Instance> = Vec::new();
    for (k, c) in order.iter().enumerate() {
        let Some(stand) = stands.get(k % stands.len()) else { continue };
        let (s, co) = c.yaw.sin_cos();
        for q in stand {
            let (lx, lz) = (q.position[0] * c.scale, q.position[2] * c.scale);
            // A turn about +y by the copy's yaw (as the procedural module
            // turns a placement).
            let (x, z) = (c.position[0] + lx * co + lz * s, c.position[2] - lx * s + lz * co);
            let key = ((x / cell).floor() as i32, (z / cell).floor() as i32);
            if taken.contains(&key) || !forest(x, z) || !slope_ok(x, z) {
                continue;
            }
            taken.insert(key);
            out.push(Instance { block: q.block, position: [x, ground(x, z), z], yaw: q.yaw + c.yaw, scale: q.scale * c.scale, lod: q.lod, impostor: q.impostor });
        }
    }
    out.sort_by(|a, b| d2(a.position).total_cmp(&d2(b.position)));
    out.truncate(budget);
    out
}

/// Where the scree slope lies: the foot of the steepest rock slope within
/// reach ahead of the player (`face`: the heading to the summit), its toe on
/// the land and its fall line downhill. (toe, yaw).
fn scree_spot(land: &Land, stand: [f32; 3], face: f32) -> ([f32; 3], f32) {
    let (mut best, mut at) = (f32::MIN, ([stand[0], stand[1], stand[2]], 0.0));
    for k in 0..120 {
        let dist = 250.0 + 25.0 * (k / 12) as f32;
        let a = (face + (k % 12) as f32 * 6.0 - 33.0).to_radians();
        let (x, z) = (stand[0] + a.sin() * dist, stand[2] - a.cos() * dist);
        let n = land.normal(x, z);
        let st = slope_deg(n);
        if !(28.0..=45.0).contains(&st) {
            continue;
        }
        let score = st - 0.01 * dist;
        if score > best {
            best = score;
            // The slope falls towards local +x: turn +x onto the downhill.
            let d = (n[0].hypot(n[2])).max(1e-4);
            let yaw = (-n[2] / d).atan2(n[0] / d);
            at = ([x, land.height(x, z), z], yaw);
        }
    }
    at.0[1] -= 1.0;
    let _ = best;
    (at.0, at.1)
}

/// Place the land, its parts and its copies once every param is set.
fn place(world: &mut World, g: &mut Mountains) {
    let style = world.try_res::<ProcScene>().map(|s| s.style.clone()).unwrap_or_default();
    let mut problems: Vec<String> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut placements: Vec<(&'static str, [f32; 3], f32, f32)> = Vec::new();
    let mut counts: Vec<(&'static str, usize)> = Vec::new();
    let cover;
    let span;
    {
        let (Some(r), Some(reg)) = (world.try_res::<Registry>(), world.try_res::<ParamRegistry>()) else { return };
        let Some((v, seed)) = r.values(&reg, KEY) else { return };
        let Some(land_out) = r.generate(&reg, KEY, &style) else { return };
        let land = Land::new_styled(&v, seed as u32, &style);
        let (lo, hi) = land_out.output.bounds().map_or((0.0, 1.0), |(a, b)| (a[1], b[1]));
        span = [lo, (hi - lo).max(1.0)];
        let opts = Options { seed: seed as u32, max_instances: 60_000, ..Options::default() };
        let a = linked::assemble_near(&r, &reg, KEY, land_out.output, &style, &opts, ([g.stand[0], g.stand[2]], REACH));
        for m in &a.missing {
            if m.starts_with("scatter LOD") {
                notes.push(m.clone());
            } else {
                problems.push(m.clone());
            }
        }
        cover = a.covers.iter().find(|c| c.block == "vegetation-short-grass").map(|c| (c.mask.clone(), c.scatter.slope));
        // The parts: the sky dome and the fog round the origin; the scree
        // at the foot of a rock slope in the player's view.
        let face = (g.summit[0] - g.stand[0]).atan2(-(g.summit[2] - g.stand[2])).to_degrees();
        for p in &a.parts {
            if *p == SCREE {
                let (toe, yaw) = scree_spot(&land, g.stand, face);
                // The slope's own frame: its toe 44 m down the fall line
                // from its origin.
                let (s, c) = yaw.sin_cos();
                let at = [toe[0] - 44.0 * c, toe[1], toe[2] + 44.0 * s];
                g.scree = toe;
                placements.push((p, at, yaw, 1.0));
            } else {
                placements.push((p, [0.0; 3], 0.0, 1.0));
            }
        }
        // Each link's copies out to its own detail distance (`lod`): past it
        // a copy would be drawn at lower detail or as an impostor, and the
        // procedural module has neither yet, so none are laid there.
        let d = |i: &Instance| (i.position[0] - g.stand[0]).hypot(i.position[2] - g.stand[2]);
        let within = |i: &&Instance| d(i) <= if i.lod > 0.0 { i.lod } else { REACH }.min(REACH);
        notes.push("each scattered block is laid out to its link's detail distance (lod) round the player; past it the engine has no lower-detail or impostor path, so no copies are laid there".to_string());
        let clusters: Vec<Instance> = a.instances.iter().filter(|i| i.block == FOREST).filter(within).copied().collect();
        let rest: Vec<Instance> = a.instances.iter()
            .filter(|i| i.block != FOREST)
            .filter(within)
            .filter(|i| !g.gothic || d(i) > 20.0)
            .copied()
            .collect();
        for i in &rest {
            placements.push((i.block, i.position, i.yaw, i.scale));
        }
        if g.gothic {
            // Foreground blocks frame the clearing on both sides. Large
            // shrub meshes are left to the scatter beyond the player's stand.
            let (sin, cos) = face.to_radians().sin_cos();
            let foreground = [
                ("rocks-medium-rocks", -4.7, 8.0, 1.55),
                ("rocks-medium-rocks", 4.8, 14.0, 1.3),
                ("vegetation-moss-patches", -5.0, 10.0, 0.65),
                ("vegetation-moss-patches", 5.5, 17.0, 0.75),
            ];
            for (block, side, ahead, scale) in foreground {
                if r.get(block).is_some() {
                    let x = g.stand[0] + cos * side + sin * ahead;
                    let z = g.stand[2] + sin * side - cos * ahead;
                    placements.push((block, [x, land.ground_at(&v, x, z) - 0.035, z], 0.0, scale));
                }
            }
        }
        for b in ["rocks-medium-rocks", "vegetation-shrubs"] {
            counts.push((b, rest.iter().filter(|i| i.block == b).count()));
        }
        counts.push((FOREST, clusters.len()));
        // The forest: each cluster as its own pine groups on the land.
        if !clusters.is_empty() {
            let floor = r.generate(&reg, FOREST, &style);
            let mut stands: Vec<Vec<Instance>> = Vec::new();
            let mut spacing = 4.5f32;
            if let Some(f) = floor {
                for k in 0..STANDS {
                    let fa = linked::assemble(&r, &reg, FOREST, f.output.clone(), &style, &Options { seed: 1 + k * 7919, ..Options::default() });
                    if k == 0 {
                        problems.extend(fa.missing.iter().filter(|m| !m.starts_with("scatter LOD")).map(|m| format!("{FOREST}: {m}")));
                    }
                    stands.push(fa.instances);
                }
                if let Some(s) = evani_procedural_lib::blocks_table::GRAPH.edges(FOREST).iter().find_map(|e| e.kind.scatter()) {
                    spacing = (1.0 / s.density.max(1e-3)).sqrt();
                }
                let across = r.values(&reg, FOREST).map_or(72.0, |(fv, _)| 2.0 * fv.f("radius"));
                notes.push(format!("{FOREST}: its needle floors (level discs {across:.0} m across) are left out on the massif's slopes; its pine groups stand on the land"));
            }
            let budget = reg.f32(g.trees).max(0.0) as usize;
            let pine_slope = evani_procedural_lib::blocks_table::GRAPH.edges(FOREST).iter().find_map(|e| e.kind.scatter()).map_or([0.0, 35.0], |s| s.slope);
            let pines = lay_forest(
                &clusters,
                &stands,
                spacing,
                [g.stand[0], g.stand[2]],
                budget,
                &|x, z| land.ground_at(&v, x, z),
                &|x, z| {
                    // The stand's clearing: open 14 m round the player, and
                    // open ahead towards the summit (the view-1 camera's
                    // heading) out to [`CLEARING`], so the forest frames the
                    // view instead of filling it, as the reference's meadow.
                    let (dx, dz) = (x - g.stand[0], z - g.stand[2]);
                    let d = dx.hypot(dz);
                    let off = ((dx.atan2(-dz) - (face - 6.0).to_radians() + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI).abs();
                    let (near, ahead) = if g.gothic { (24.0, 165.0) } else { (14.0, CLEARING[0]) };
                    land.forest_at(&v, x, z) > 0.45 && d > near && !(d < ahead && off < CLEARING[1].to_radians())
                },
                &|x, z| {
                    let s = slope_deg(land.normal(x, z));
                    s >= pine_slope[0] && s <= pine_slope[1]
                },
            );
            counts.push(("trees-pine-trees", pines.len()));
            for i in &pines {
                placements.push((i.block, i.position, i.yaw, i.scale));
            }
        }
        drop(reg);
        let mut reg = world.res_mut::<ParamRegistry>();
        problems.extend(linked::apply_recipes(&mut reg, &a, &style));
        for (n, x) in FOG {
            set(&mut reg, n, ParamValue::F32(x));
        }
        if g.gothic {
            set(&mut reg, "procedural.sky.distance_fog.height", ParamValue::F32(38.0));
            set(&mut reg, "procedural.distance_fog.aloft", ParamValue::F32(0.002));
            set(&mut reg, "procedural.distance_fog.ink_width", ParamValue::F32(1.25));
            set(&mut reg, "procedural.distance_fog.hatch", ParamValue::F32(0.17));
        }
    }
    if let Some(mut log) = world.try_res_mut::<evani_core::overlay::ErrorLog>() {
        for line in &problems {
            log.error(format!("mountains' blocks: {line}"));
        }
        for line in &notes {
            log.note(format!("mountains' blocks: {line}"));
        }
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>() {
        s.clear();
        s.place(KEY, [0.0; 3]);
        for (f, at, yaw, scale) in &placements {
            let k = s.place(f, *at);
            if let Some(p) = s.placements.get_mut(k) {
                p.yaw = *yaw;
                p.scale = *scale;
            }
        }
    }
    *world.res_mut::<Laid>() = Laid { counts, notes, cover, span };
    g.placed = true;
}

/// The short grass round the stand, where the alpine meadow's mask and the
/// grass's slope band hold, on the land as the asset draws it.
fn lay_grass(world: &World, g: &Mountains) -> bool {
    let Some(gr) = world.try_res::<Grass>() else { return false };
    let Some((v, seed)) = land_values(world) else { return false };
    let laid = world.res::<Laid>();
    let Some((mask, band)) = laid.cover.clone() else { return true };
    let [lo, span] = laid.span;
    let style = if g.gothic { GOTHIC } else { evani_procedural::REALISM };
    let land = Land::new_styled(&v, seed as u32, style);
    gr.clear_patches();
    // Tiles 32 m a side, 4 by 4 round the stand.
    let (tile, tiles) = (32.0f32, 4usize);
    let c = [g.stand[0] - tile * tiles as f32 * 0.5, g.stand[2] - tile * tiles as f32 * 0.5];
    for j in 0..tiles {
        for i in 0..tiles {
            let min = [c[0] + i as f32 * tile, c[1] + j as f32 * tile];
            let grows = |p: [f32; 3], n: [f32; 3]| {
                let s = slope_deg(n);
                holds(&mask, (p[1] - lo) / span, s) && s >= band[0] && s <= band[1]
            };
            let (patch, n, h) = evani_procedural_lib::mountain::lawn_patch(&land, &v, min, [min[0] + tile, min[1] + tile], [0.0; 3], 129, &grows);
            let _ = gr.add_patch_on(patch, n, &h);
        }
    }
    true
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<Mountains>();
    let style = if g.gothic { GOTHIC } else { evani_procedural::REALISM };
    let (view, yaw, sun_az, sun_el, exposure) = {
        let reg = world.res::<ParamRegistry>();
        (reg.f32(g.view).round().clamp(0.0, 3.0), reg.f32(g.yaw), reg.f32(g.sun_az), reg.f32(g.sun_el), reg.f32(g.exposure))
    };
    if !g.set {
        {
            let mut reg = world.res_mut::<ParamRegistry>();
            let _ = evani_procedural::studio::apply(&mut reg);
            set(&mut reg, &format!("{PREFIX}.horizon"), ParamValue::F32(HORIZON));
        }
        let ok = match (world.try_res::<Registry>(), world.try_res_mut::<ParamRegistry>()) {
            (Some(r), Some(mut reg)) => linked::draw_from_blocks(&r, &mut reg, KEY),
            _ => false,
        };
        if !ok && let Some(mut log) = world.try_res_mut::<evani_core::overlay::ErrorLog>() {
            log.error(format!("{KEY}: it can't be told to draw from its blocks"));
        }
        // The player's stand, inside the alpine meadow's mask on the land's
        // height span (the land's own bounds: its square and its horizon).
        if let Some((v, seed)) = land_values(world) {
            let land = Land::new_styled(&v, seed as u32, style);
            let meadow: Vec<Term> = evani_procedural_lib::blocks_table::GRAPH
                .edges(KEY)
                .iter()
                .find(|e| e.block == "planned:alpine-meadow")
                .and_then(|e| match e.kind {
                    evani_procedural::compose::Kind::Layer(l) => Some(l.mask.to_vec()),
                    _ => None,
                })
                .unwrap_or_default();
            let (lo, hi) = land.span();
            let (s, at) = find_stand_for(&land, &v, yaw, &meadow, [lo, (hi - lo).max(1.0)], g.gothic);
            g.summit = s;
            g.stand = [at[0], land.ground_at(&v, at[0], at[2]) + 1.7, at[2]];
            let mut reg = world.res_mut::<ParamRegistry>();
            set(&mut reg, &format!("{PREFIX}.focus_x"), ParamValue::F32(at[0]));
            set(&mut reg, &format!("{PREFIX}.focus_z"), ParamValue::F32(at[2]));
            set(&mut reg, &format!("{PREFIX}.focus_radius"), ParamValue::F32(FOCUS_RADIUS));
            drop(reg);
            // The eye on the ground as refined round it.
            if let Some((v2, seed2)) = land_values(world) {
                let l2 = Land::new_styled(&v2, seed2 as u32, style);
                g.stand[1] = l2.ground_at(&v2, at[0], at[2]) + 1.7;
            }
        }
        if let Some(mut s) = world.try_res_mut::<ProcScene>() {
            s.clear();
            if g.gothic {
                s.style = GOTHIC.to_owned();
            }
        }
        g.set = true;
        g.wait = 3;
    }
    let lit = [yaw + sun_az, sun_el, exposure, view];
    if lit != g.lit_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // Outdoors, mid-morning: the sun from the camera's left a little
        // behind it, warm white; the sky's blue as the ambient and in the
        // shadows (no studio panels). The sky is the dome block's (its sun
        // follows the light); the haze is the fog block's.
        let (e, az) = (sun_el.to_radians(), (yaw + sun_az).to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), e.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 0.95, 0.88]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(3.2));
        // Round 1: a weaker sky fill than column 19's, so the sunlit and
        // shaded faces of the bare rock part as the reference's do.
        set(&mut reg, "render.ambient", ParamValue::Color([0.36, 0.44, 0.62]));
        set(&mut reg, "render.shadow_tint", ParamValue::Color([0.55, 0.66, 1.0]));
        // The snow block's link holds snow on slopes up to its own mask's
        // steepest (35 degrees): the condition shader's slope cut is set to
        // it, so the steep rock faces stay bare as the reference's.
        if let Some(deg) = snow_slope() {
            set(&mut reg, "material.cond.snow.angle", ParamValue::F32(deg));
        }
        // From the air the whole frame looks down: the sky dome is left open
        // below the horizon, so the land kilometres away is not hidden
        // behind the dome's lower half (500 m round the eye).
        set(&mut reg, "sky.open_below", ParamValue::Bool(view == 0.0 && !g.gothic));
        if view == 0.0 {
            set(&mut reg, "render.clear_color", ParamValue::Color(AIR_BACKDROP));
        }
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        set(&mut reg, "sky.follow_light", ParamValue::Bool(true));
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.3));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.55));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.25));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.1));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.4));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        if g.gothic {
            set(&mut reg, "render.light.color", ParamValue::Color([0.95, 0.97, 1.0]));
            set(&mut reg, "render.light.intensity", ParamValue::F32(2.45));
            set(&mut reg, "render.ambient", ParamValue::Color([0.56, 0.62, 0.74]));
            set(&mut reg, "render.ibl.strength", ParamValue::F32(0.14));
            set(&mut reg, "fx.outline.enabled", ParamValue::Bool(true));
            set(&mut reg, "fx.outline.thickness", ParamValue::F32(1.0));
            set(&mut reg, "fx.outline.strength", ParamValue::F32(0.22));
            set(&mut reg, "fx.outline.crease", ParamValue::F32(0.8));
            set(&mut reg, "fx.outline.depth_sensitivity", ParamValue::F32(4.0));
            set(&mut reg, "fx.outline.color", ParamValue::Color([0.01, 0.013, 0.02]));
        }
        // The haze is the fog block's alone. At 0 the film look lays its own
        // light haze (a third of the backdrop's beige past a kilometre, set
        // for scenes a few hundred metres across) over every slope of the
        // massif; its studio haze is set out past the far ranges instead,
        // the same for every view (a change rebuilds the pipelines).
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(LOOK_HAZE[0]));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(LOOK_HAZE[1]));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(0.6));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(4.0));
        let ground = view == 1.0 || view == 3.0;
        set(&mut reg, "render.camera.near", ParamValue::F32(if ground { 0.2 } else { 5.0 }));
        set(&mut reg, "render.camera.far", ParamValue::F32(80_000.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(if ground { 1500.0 } else { 7000.0 }));
        // The meadow's short grass: no carpet of its own (the land is the
        // ground under it).
        set(&mut reg, "material.grass.ground", ParamValue::Bool(false));
        drop(reg);
        g.lit_for = lit;
    }
    if g.wait > 0 {
        g.wait -= 1;
    } else if !g.placed {
        place(world, &mut g);
    }
    if g.placed && !g.grass {
        if lay_grass(world, &g) {
            g.grass = true;
        } else {
            g.grass_wait += 1;
            g.grass = g.grass_wait > 120;
        }
    }
    *world.res_mut::<Mountains>() = g;
    let (s, at) = (g.summit, g.stand);
    let face = (s[0] - at[0]).atan2(-(s[2] - at[2])).to_degrees();
    let cam = match view as u32 {
        // Level at eye height, the summit a little right of the middle, the
        // horizon low: tilted up 12.5 degrees, a 60 degree view.
        1 if g.gothic => look(at, face - 14.0, -5.0, 42.0),
        1 => look(at, face - 6.0, -12.5, 60.0),
        // The upper slopes: a long lens from the stand.
        2 => look(at, face, -24.0, 18.0),
        // The meadow at the player's feet.
        3 => look(at, face + 25.0, 32.0, 60.0),
        // The aerial overview: high oblique, the whole massif in frame, the
        // foothills and the valley below it, the far ranges along the top.
        _ => {
            let (sy, cy) = yaw.to_radians().sin_cos();
            if g.gothic {
                let eye = [s[0] + sy * 3850.0, s[1] + 150.0, s[2] + cy * 3850.0];
                look(eye, -yaw - 9.0, 23.0, 51.0)
            } else {
                let eye = [s[0] + sy * AERIAL_OUT, s[1] + AERIAL_OVER, s[2] + cy * AERIAL_OUT];
                look(eye, -yaw + 2.0, AERIAL_PITCH, 60.0)
            }
        }
    };
    // The sky dome round the camera, as a game keeps its sky: a dome left at
    // the land's middle is a finite ball the aerial camera, kilometres out,
    // would look at from outside.
    if let Some(mut sc) = world.try_res_mut::<ProcScene>()
        && let Some(p) = sc.placements.iter_mut().find(|p| p.feature == "sky-dynamic-sky-dome")
        && p.position != cam.eye
    {
        p.position = cam.eye;
    }
    world.res_mut::<RenderWorld>().camera = cam;
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_core::App;
    use evani_core::plugin::KitPlugin;

    struct Scene;
    impl KitPlugin for Scene {
        fn name(&self) -> &'static str {
            "proc_field"
        }
        fn build(&self, kit: &mut PluginContext) -> Result<(), PluginError> {
            build(kit)
        }
    }

    /// A probe, run by hand (`--ignored --nocapture`): the stand each camera
    /// bearing finds, its slope and how much of the summit it sees.
    #[test]
    #[ignore]
    fn probe_stands_by_bearing() {
        let mut v = Values::defaults(&evani_procedural_lib::mountain::PARAMS);
        v.set("horizon", evani_procedural::Value::F32(HORIZON));
        // The scene's seed: the registry's default (1).
        let land = Land::new(&v, 1);
        let meadow: Vec<Term> = evani_procedural_lib::blocks_table::GRAPH
            .edges(KEY)
            .iter()
            .find(|e| e.block == "planned:alpine-meadow")
            .and_then(|e| match e.kind {
                evani_procedural::compose::Kind::Layer(l) => Some(l.mask.to_vec()),
                _ => None,
            })
            .unwrap_or_default();
        let (lo, hi) = land.span();
        println!("summit {:?} span {lo} {hi}", land.summit());
        for k in 0..24 {
            let yaw = k as f32 * 15.0 - 180.0;
            let (s, at) = find_stand(&land, &v, yaw, &meadow, lo, (hi - lo).max(1.0));
            let eye = [at[0], at[1] + 1.7, at[2]];
            println!("yaw {yaw:6.0}: stand {:7.0} {:5.0} {:7.0} dist {:5.0} slope {:4.1} seen {:.2} forest {:.2}", at[0], at[1], at[2], (at[0] - s[0]).hypot(at[2] - s[2]), slope_deg(land.normal(at[0], at[2])), summit_seen(&land, eye), land.forest_at(&v, at[0], at[2]));
        }
    }

    /// Overlapping clusters share their ground: two clusters on one spot lay
    /// one pine group to a cell, turned with their copy, on the ground given,
    /// and only where the forest grows.
    #[test]
    fn overlapping_clusters_share_their_ground() {
        let pine = |x: f32, z: f32| Instance { block: "trees-pine-trees", position: [x, 0.0, z], yaw: 0.0, scale: 1.0, lod: 120.0, impostor: 600.0 };
        let stand = vec![pine(1.0, 0.0), pine(6.0, 0.0), pine(0.0, 6.0)];
        let c = |yaw: f32| Instance { block: FOREST, position: [100.0, 0.0, 0.0], yaw, scale: 1.0, lod: 200.0, impostor: 1200.0 };
        let out = lay_forest(&[c(0.0), c(0.0)], &[stand.clone()], 4.5, [0.0, 0.0], 100, &|_, _| 7.0, &|_, _| true, &|_, _| true);
        assert_eq!(out.len(), 3, "{out:?}");
        assert!(out.iter().all(|i| (i.position[1] - 7.0).abs() < 1e-6));
        // A quarter turn about +y takes local +x onto -z.
        let turned = lay_forest(&[c(std::f32::consts::FRAC_PI_2)], &[stand.clone()], 4.5, [0.0, 0.0], 100, &|_, _| 0.0, &|_, _| true, &|_, _| true);
        assert!(turned.iter().any(|i| (i.position[0] - 100.0).abs() < 1e-3 && (i.position[2] + 6.0).abs() < 1e-3), "{turned:?}");
        // No forest: no trees; a budget keeps the nearest.
        assert!(lay_forest(&[c(0.0)], &[stand.clone()], 4.5, [0.0, 0.0], 100, &|_, _| 0.0, &|_, _| false, &|_, _| true).is_empty());
        let near = lay_forest(&[c(0.0)], &[stand], 4.5, [0.0, 0.0], 1, &|_, _| 0.0, &|_, _| true, &|_, _| true);
        assert_eq!(near.len(), 1);
        assert!((near[0].position[0] - 100.0).abs() < 1e-3 && (near[0].position[2] - 6.0).abs() < 1e-3, "{near:?}");
    }

    /// The scene is made from its blocks: the land, its parts (the scree,
    /// the sky dome, the fog) and the copies of its scattered blocks are
    /// placed, the forest as pine groups, the short grass is a cover, no
    /// block is reported missing, and the land is drawn from its blocks.
    #[test]
    fn the_scene_is_made_from_its_blocks() {
        let mut a = App::new("t").with_module(evani_render::RenderModule::new()).with_module(evani_procedural_lib::module()).with_kit(Scene);
        a.start();
        for _ in 0..8 {
            draw(&mut a.world);
        }
        let placed: Vec<String> = a.world.res::<ProcScene>().placements.iter().map(|p| p.feature.clone()).collect();
        let laid = a.world.res::<Laid>().clone();
        let m = *a.world.res::<Mountains>();
        println!("stand {:?} summit {:?} span {:?}; laid {:?}; {} placements; notes {:?}", m.stand, m.summit, laid.span, laid.counts, placed.len(), laid.notes);
        {
            // What the GPU draws: each placed copy at its asset's triangles.
            let r = a.world.res::<Registry>();
            let reg = a.world.res::<ParamRegistry>();
            let style = a.world.res::<ProcScene>().style.clone();
            let mut each: Vec<(String, u64, usize)> = Vec::new();
            for f in &placed {
                if let Some(e) = each.iter_mut().find(|e| e.0 == *f) {
                    e.2 += 1;
                } else {
                    each.push((f.clone(), r.generate(&reg, f, &style).map_or(0, |g| u64::from(g.output.triangles())), 1));
                }
            }
            let total: u64 = each.iter().map(|e| e.1 * e.2 as u64).sum();
            println!("triangles drawn {total}: {each:?}");
        }
        for f in [KEY, SCREE, "sky-dynamic-sky-dome", "sky-distance-fog", "rocks-medium-rocks", "vegetation-shrubs", "trees-pine-trees"] {
            assert!(placed.iter().any(|p| p == f), "{f} placed: {:?}", placed.iter().take(12).collect::<Vec<_>>());
        }
        assert!(!placed.iter().any(|p| p == FOREST), "the clusters are laid as their pine groups");
        assert!(laid.cover.is_some(), "the alpine meadow's short grass is a cover");
        {
            let reg = a.world.res::<ParamRegistry>();
            assert_eq!(reg.id(&format!("{PREFIX}.blocks")).and_then(|id| reg.value(id)), Some(ParamValue::F32(1.0)), "drawn from its blocks");
            for (n, v) in FOG {
                assert_eq!(reg.id(n).and_then(|id| reg.value(id)), Some(ParamValue::F32(v)), "{n}");
            }
        }
        if let Some(log) = a.world.try_res::<evani_core::overlay::ErrorLog>() {
            assert_eq!(log.error_count(), 0, "{:?}", log.entries().collect::<Vec<_>>());
        }
        let trees = laid.counts.iter().find(|c| c.0 == "trees-pine-trees").map_or(0, |c| c.1);
        assert!(trees > 0 && trees <= TREES, "{trees} pine groups");
        // The stand is open: no pine group within 14 m.
        let near = a.world.res::<ProcScene>().placements.iter().filter(|p| p.feature == "trees-pine-trees").map(|p| (p.position[0] - m.stand[0]).hypot(p.position[2] - m.stand[2])).fold(f32::MAX, f32::min);
        assert!(near > 14.0, "nearest pine group {near} m");
    }
}
