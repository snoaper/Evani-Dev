// evani-block slot: mountain 20
// evani-block feature: ranges
// evani-block run: all(feature = "ranges", not(any(feature = "scree", feature = "hills", feature = "cave")))
// Mountain ranges built from their blocks (feature `ranges`, Evani.commons
// column 120): in the mountains scene's slot (it turns `mountains` on for
// its modules), the range's land with the massif merged in.

//! Mountain ranges built from their blocks (feature `ranges`, Evani.commons
//! column 120, round 1, 2026-11-26): the procedural library's mountain
//! range (`terrain-mountain-ranges`) drawn as a game gets it from its
//! building blocks (catalog/procedural/blocks.json), under its reference
//! picture's two cameras and its light (mid-morning sun from one side, a
//! light haze in the distance).
//!
//! The range's own land is the asset's (its crest of peaks and passes
//! behind the massif, the upland, the gorge, the plains). Its blocks, each
//! in its folded version, are never drawn here:
//!
//! * the Mountains massif (`terrain-mountains`, at its defaults) is merged
//!   into the range's land at its middle by the composition the procedural
//!   module draws with, and brings its own blocks along: its snow and moss
//!   are condition layers laid band by band on the range's parts and its
//!   own by their masks; its scree slope is a part laid at the foot of a
//!   rock slope in the player's view; its boulders, the meadow's shrubs and
//!   its forest (the dense forest clusters' pine groups) are scattered
//!   copies round the player's stand; its short grass is a cover;
//! * the dynamic sky dome and the distance fog are the range's parts (the
//!   massif links them too: one draw each), each with its folded recipe, the
//!   fog's reach set for a range tens of kilometres across.
//!
//! A block this build lacks is logged as an error, never drawn as a
//! stand-in.
//!
//! `kit.proc_field.ranges_view`: 0 the aerial overview (the reference's
//! left panel), 1 the player's eye (the right panel: 1.7 m over the upland
//! in front of the range, the massif and the crest's peaks ahead), 2 the
//! peaks through a long lens, 3 the meadow at the player's feet.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{PluginContext, PluginError};
use evani_procedural::compose::{Instance, Options, Term};
use evani_procedural::{ProcScene, Registry, Values};
use evani_procedural_lib::evani_grass::Grass;
use evani_procedural_lib::evani_material_proc as mp;
use evani_procedural_lib::mountain::Land;
use evani_procedural_lib::ranges::{GOTHIC, Range};
use evani_procedural_lib::{linked, skydome};
use evani_render::RenderWorld;

use crate::mountains::{holds, lay_forest};

const KEY: &str = "terrain-mountain-ranges";
const MASSIF: &str = "terrain-mountains";
const FOREST: &str = "trees-dense-forest-clusters";
const SCREE: &str = "rocks-scree-slopes";
/// The distance fog over a range tens of kilometres across: four of the fog
/// block's own registered params at their farthest (the rest is its folded
/// recipe): a 2 km reach in a 200 m ground layer, which lies under the land
/// ([`FOG_FLOOR`]), and a hundredth of it aloft: the reference's light
/// haze, so the massif from the upland (6 km) keeps its rock and snow while
/// the plains tens of kilometres out fade into it, from the air as from the
/// ground, and the sky dome ([`SKY_RADIUS`] out, fogged as a thing that far)
/// stays blue. (Larger values are out of the block's ranges and clamped.)
pub const FOG: [(&str, f32); 4] = [
    ("procedural.sky.distance_fog.start", 200.0),
    ("procedural.sky.distance_fog.visibility", 2_000.0),
    ("procedural.sky.distance_fog.height", 200.0),
    ("procedural.distance_fog.aloft", 0.01),
];
/// The sky dome's radius round the eye (m). The dome is drawn into the
/// depth, so at its own 500 m it hid every peak past 500 m from the
/// player's eye (only the land under the horizon showed, through the dome
/// left open below): out past the crest's farthest peaks in sight (about
/// 12 km), inside the camera's far plane.
const SKY_RADIUS: f32 = 15_000.0;
/// The Gothic dome's radius (m): past the plains' edge (45 km), inside the
/// camera's far plane (100 km), so it never hides land from either camera.
const GOTHIC_SKY_RADIUS: f32 = 65_000.0;
/// The fog's floor (m), its placement's height: its ground layer (200 m
/// deep, its block's deepest) and ground mist lie under the land, so only
/// its share aloft hazes a range kilometres across (at its floor, its
/// farthest reach, 2 km, hid the massif 6 km off).
const FOG_FLOOR: f32 = -600.0;
/// The stand's clearing ahead: how far (m) and how wide either side of the
/// view-1 camera's heading (degrees) no pine group stands.
const CLEARING: [f32; 2] = [160.0, 34.0];
/// The background from the air (linear): a dark ground tone under the dome
/// left open below the horizon.
const AIR_BACKDROP: [f32; 3] = [0.07, 0.062, 0.05];
/// The film look's own studio haze (m): out past the plains, so the fog
/// block alone hazes the land.
const LOOK_HAZE: [f32; 2] = [60_000.0, 200_000.0];
/// The scatter's reach round the stand (m).
const REACH: f32 = 420.0;
/// The most pine groups laid (nearest the stand first).
const TREES: usize = 1500;
/// Cluster assemblies to vary the stands (each its own seed).
const STANDS: u32 = 3;
/// The panels' shape (the reference's halves, 1086 x 724): a 60 degree
/// horizontal view is this vertical one.
const FOV_Y: f32 = 42.1;

#[derive(Debug, Clone, Copy)]
pub struct Ranges {
    /// Drawn in the Gothic style (column 212: `granges`).
    gothic: bool,
    view: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    exposure: F32Param,
    trees: F32Param,
    air_pitch: F32Param,
    air_dist: F32Param,
    air_yaw: F32Param,
    eye_pitch: F32Param,
    eye_turn: F32Param,
    set: bool,
    wait: u32,
    placed: bool,
    lit_for: [f32; 4],
    /// The massif's summit and the player's eye.
    summit: [f32; 3],
    stand: [f32; 3],
    grass: bool,
    grass_wait: u32,
}

/// What was laid: per block, how many copies (for the tests and the log).
#[derive(Debug, Clone, Default)]
pub struct RangesLaid {
    pub counts: Vec<(&'static str, usize)>,
    pub notes: Vec<String>,
    /// The short grass cover's mask and slope band, and the merged land's
    /// height span (lowest, span) it reads.
    pub cover: Option<(Vec<Term>, [f32; 2])>,
    pub span: [f32; 2],
    pub parts: Vec<&'static str>,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    build_styled(kit, false)
}

/// The scene in a style: `gothic` (column 212) draws the range, its merged
/// massif and their blocks in the Gothic Hand-Drawn style (WK16), its sky
/// the dome's folded Gothic recipe, under cool light with ink outlines.
pub(crate) fn build_styled(kit: &mut PluginContext, gothic: bool) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(&format!("kit.proc_field.ranges_{name}"), v).range(lo, hi).describe(what);
    let g = |photoreal: f32, gothic_v: f32| if gothic { gothic_v } else { photoreal };
    let view = kit.param_f32(p("view", 0.0, 0.0, 3.0, "0 the aerial overview (the reference's left panel), 1 the player's eye on the upland in front of the range (the right panel), 2 the peaks through a long lens, 3 the meadow at the player's feet").step(1.0))?;
    let sun_az = kit.param_f32(p("sun_az", g(-105.0, -70.0), -180.0, 180.0, "The sun's bearing from the player's heading (degrees; negative: from the left, past 90 a little behind)"))?;
    let sun_el = kit.param_f32(p("sun_el", 34.0, 5.0, 89.0, "The sun's elevation (degrees; mid-morning)"))?;
    let exposure = kit.param_f32(p("exposure", g(0.62, 0.85), 0.05, 4.0, "The picture's exposure"))?;
    let trees = kit.param_f32(p("trees", g(TREES as f32, 600.0), 0.0, 6000.0, "The most pine groups the forest lays round the player (nearest first)").step(1.0))?;
    let air_pitch = kit.param_f32(p("air_pitch", g(33.0, 27.0), 5.0, 89.0, "The aerial camera's look down (degrees)"))?;
    let air_dist = kit.param_f32(p("air_dist", g(12_000.0, 8_500.0), 2_000.0, 60_000.0, "The aerial camera's distance from the massif's summit along its view (m)"))?;
    let air_yaw = kit.param_f32(p("air_yaw", 14.0, -180.0, 180.0, "The aerial camera's bearing from the south (degrees towards +x)"))?;
    let eye_pitch = kit.param_f32(p("eye_pitch", g(-3.0, -11.0), -40.0, 40.0, "The player's camera: degrees down (negative: up)"))?;
    let eye_turn = kit.param_f32(p("eye_turn", g(-4.0, -10.0), -60.0, 60.0, "The player's camera: degrees right of the massif's summit"))?;
    // Its dynamic sky dome block, as a game installs it: the sky alone,
    // started with the dome's folded recipe in the scene's style.
    let mut pw = mp::ProcWorld::sky_only().map_err(|e| PluginError(format!("ranges: the sky dome: {e}")))?;
    pw.sky = if gothic { skydome::gothic() } else { skydome::photoreal() };
    // The dome is depth-tested: in the Gothic drawing it is kept closed
    // below the horizon (its own look), so it stands out past the plains.
    pw.sky_radius = if gothic { GOTHIC_SKY_RADIUS } else { SKY_RADIUS };
    {
        let mut reg = kit.world.res_mut::<ParamRegistry>();
        pw.register_params(&mut reg).map_err(|e| PluginError(format!("ranges: the sky dome: {e}")))?;
    }
    kit.resource(pw);
    kit.system(mp::system());
    // The procedural module draws the range with its links: the massif
    // merged in with its own snow and moss laid on every part.
    kit.resource(evani_procedural_lib::composition());
    kit.resource(RangesLaid::default());
    kit.resource(Ranges {
        gothic,
        view,
        sun_az,
        sun_el,
        exposure,
        trees,
        air_pitch,
        air_dist,
        air_yaw,
        eye_pitch,
        eye_turn,
        set: false,
        wait: 0,
        placed: false,
        lit_for: [f32::NAN; 4],
        summit: [0.0, 1200.0, 0.0],
        stand: [0.0, 300.0, 6000.0],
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

fn slope_deg(n: [f32; 3]) -> f32 {
    n[1].clamp(-1.0, 1.0).acos().to_degrees()
}

/// The merged land, as the module draws it: the range's own, and the
/// massif's inside its square.
pub struct Ground {
    pub range: Range,
    pub massif: Option<(Land, Values)>,
}

impl Ground {
    /// The land at the scene's registry values (the massif at its own).
    pub fn of(world: &World) -> Option<Self> {
        let r = world.try_res::<Registry>()?;
        let reg = world.try_res::<ParamRegistry>()?;
        let (v, seed) = r.values(&reg, KEY)?;
        // The scene's style: the Gothic range and massif are shaped as
        // their Gothic drawings (taller, sharper), the land as drawn.
        let style = if world.try_res::<Ranges>().is_some_and(|s| s.gothic) { GOTHIC } else { evani_procedural::REALISM };
        let massif = r.values(&reg, MASSIF).map(|(mv, ms)| (Land::new_styled(&mv, ms as u32, style), mv));
        Some(Self { range: Range::new_styled(&v, seed as u32, style), massif })
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        match &self.massif {
            Some((l, v)) if self.range.in_massif(x, z) => l.ground_at(v, x, z),
            _ => self.range.ground_at(x, z),
        }
    }

    pub fn normal(&self, x: f32, z: f32) -> [f32; 3] {
        match &self.massif {
            Some((l, _)) if self.range.in_massif(x, z) => l.normal(x, z),
            _ => self.range.normal(x, z),
        }
    }

    pub fn forest(&self, x: f32, z: f32) -> f32 {
        match &self.massif {
            Some((l, v)) if self.range.in_massif(x, z) => l.forest_at(v, x, z),
            _ => self.range.forest_at(x, z),
        }
    }

    /// The massif's summit (its square's middle when it isn't compiled in).
    pub fn summit(&self) -> [f32; 3] {
        self.massif.as_ref().map_or([0.0, 1200.0, 0.0], |(l, _)| l.summit())
    }

    /// The merged land's height span (lowest, highest): the range's base
    /// and the higher of its peaks and the massif's summit.
    pub fn span(&self) -> (f32, f32) {
        let top = self.massif.as_ref().map_or(0.0, |(l, _)| l.span().1);
        (0.0, self.range.top().max(top))
    }

    /// How much of the points `marks` (on the land) is in sight from `eye`
    /// (0 to 1).
    pub fn seen(&self, eye: [f32; 3], marks: &[[f32; 3]]) -> f32 {
        if marks.is_empty() {
            return 0.0;
        }
        let ok = marks
            .iter()
            .filter(|p| {
                (1..80).all(|i| {
                    let t = i as f32 / 80.0;
                    let q = [eye[0] + (p[0] - eye[0]) * t, eye[1] + (p[1] + 5.0 - eye[1]) * t, eye[2] + (p[2] - eye[2]) * t];
                    self.height(q[0], q[2]) < q[1] - 1.0
                })
            })
            .count();
        ok as f32 / marks.len() as f32
    }
}

/// The crest's high points in plan (x, z) and height: the land's highest
/// ground in each 1.5 km along the crest.
fn crest_marks(g: &Ground) -> Vec<[f32; 3]> {
    let r = &g.range;
    (-8..=8)
        .filter_map(|k| {
            let x0 = k as f32 * 1500.0;
            let mut best: Option<[f32; 3]> = None;
            for i in 0..6 {
                let x = x0 + i as f32 * 250.0;
                for d in -6..=6 {
                    let z = r.crest_z(x) + d as f32 * 200.0;
                    if r.in_massif(x, z) {
                        continue;
                    }
                    let y = r.ground_at(x, z);
                    if best.is_none_or(|b| y > b[1]) {
                        best = Some([x, y, z]);
                    }
                }
            }
            best.filter(|b| b[1] > 650.0)
        })
        .collect()
}

/// The player's stand: on the upland in front of the range (+z), inside the
/// alpine meadow's mask (its height band on the merged land's span, its
/// slope), gentle, open where the player stands with the forest close by,
/// away from the gorge, the massif's summit and as many of the crest's
/// peaks as can be in sight ahead, about 5 to 7 km from the summit.
pub fn find_stand(g: &Ground, meadow: &[Term], turn: f32) -> ([f32; 3], [f32; 3]) {
    find_stand_at(g, meadow, turn, 5000.0)
}

/// [`find_stand`] about `want` m from the massif's summit (the Gothic
/// drawing stands nearer, 3.6 km, so the peaks fill the upper half).
fn find_stand_at(g: &Ground, meadow: &[Term], turn: f32, want: f32) -> ([f32; 3], [f32; 3]) {
    let s = g.summit();
    let (lo, hi) = g.span();
    let span = (hi - lo).max(1.0);
    let crest = crest_marks(g);
    let summit_marks: Vec<[f32; 3]> = (0..5).map(|k| {
        let (x, z) = (s[0], s[2] + k as f32 * 120.0);
        [x, g.height(x, z), z]
    }).collect();
    let r = &g.range;
    let (mut best, mut at) = (f32::MAX, [s[0], 0.0, s[2] + 5500.0]);
    for k in 0..(48 * 26) {
        let x = -6000.0 + 250.0 * (k % 48) as f32;
        let z = 3600.0 + 220.0 * (k / 48) as f32;
        if r.in_massif(x, z) || r.outside(x, z) < 1200.0 || r.gorge_dist(x, z) < 1300.0 {
            continue;
        }
        let y = g.height(x, z);
        let n = g.normal(x, z);
        let sl = slope_deg(n);
        if sl > 9.0 || !holds(meadow, (y - lo) / span, sl) {
            continue;
        }
        let eye = [x, y + 1.7, z];
        let face = (s[0] - x).atan2(-(s[2] - z)).to_degrees() + turn;
        let ahead: Vec<[f32; 3]> = crest
            .iter()
            .filter(|c| {
                let a = (c[0] - x).atan2(-(c[2] - z)).to_degrees();
                ((a - face + 540.0).rem_euclid(360.0) - 180.0).abs() < 27.0
            })
            .copied()
            .collect();
        let ring = |rad: f32| (0..8).map(|i| {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            g.forest(x + rad * a.cos(), z + rad * a.sin())
        }).sum::<f32>() / 8.0;
        let dist = (s[0] - x).hypot(s[2] - z);
        let score = (1.0 - g.seen(eye, &summit_marks)) * 8.0
            + (1.0 - g.seen(eye, &ahead)) * 3.0
            - ahead.len() as f32 * 0.35
            + g.forest(x, z) * 3.0
            + (1.0 - ring(90.0)) * 1.5
            + sl * 0.25
            + (dist - want).abs() / 900.0;
        if score < best {
            best = score;
            at = [x, y, z];
        }
    }
    (s, at)
}

/// Where the scree slope lies: the foot of the steepest rock slope 300 m to
/// 4 km ahead of the player (`face`: the camera's heading), on the range's
/// own land or the massif's, its fall line downhill. (toe, yaw).
fn scree_spot(g: &Ground, stand: [f32; 3], face: f32) -> ([f32; 3], f32) {
    let (mut best, mut at) = (f32::MIN, ([stand[0], stand[1], stand[2] - 400.0], 0.0));
    for k in 0..(40 * 9) {
        let dist = 300.0 + 95.0 * (k / 9) as f32;
        let a = (face + (k % 9) as f32 * 4.0 - 16.0).to_radians();
        let (x, z) = (stand[0] + a.sin() * dist, stand[2] - a.cos() * dist);
        let n = g.normal(x, z);
        let st = slope_deg(n);
        if !(26.0..=45.0).contains(&st) {
            continue;
        }
        let score = st - 0.004 * dist;
        if score > best {
            best = score;
            let d = (n[0].hypot(n[2])).max(1e-4);
            let yaw = (-n[2] / d).atan2(n[0] / d);
            at = ([x, g.height(x, z), z], yaw);
        }
    }
    at.0[1] -= 1.0;
    at
}

/// Place the range, its parts and the massif's copies once every param is
/// set.
fn place(world: &mut World, st: &mut Ranges) {
    let style = world.try_res::<ProcScene>().map(|s| s.style.clone()).unwrap_or_default();
    let mut problems: Vec<String> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut placements: Vec<(&'static str, [f32; 3], f32, f32)> = Vec::new();
    let mut counts: Vec<(&'static str, usize)> = Vec::new();
    let Some(g) = Ground::of(world) else { return };
    let cover;
    let span;
    let parts;
    {
        let (Some(r), Some(reg)) = (world.try_res::<Registry>(), world.try_res::<ParamRegistry>()) else { return };
        let Some((_, seed)) = r.values(&reg, KEY) else { return };
        let Some(land_out) = r.generate(&reg, KEY, &style) else { return };
        let opts = Options { seed: seed as u32, max_instances: 60_000, ..Options::default() };
        let a = linked::assemble_near(&r, &reg, KEY, land_out.output, &style, &opts, ([st.stand[0], st.stand[2]], REACH));
        for m in &a.missing {
            if m.starts_with("scatter LOD") {
                notes.push(m.clone());
            } else {
                problems.push(m.clone());
            }
        }
        if !a.output.meshes().iter().any(|m| m.vertices.iter().any(|v| g.range.in_massif(v[0], v[2]))) {
            problems.push(format!("{MASSIF}: not merged into the range's land"));
        }
        let (lo, hi) = a.output.bounds().map_or((0.0, 1.0), |(l, h)| (l[1], h[1]));
        span = [lo, (hi - lo).max(1.0)];
        cover = a.covers.iter().find(|c| c.block == "vegetation-short-grass").map(|c| (c.mask.clone(), c.scatter.slope));
        parts = a.parts.clone();
        let face = (st.summit[0] - st.stand[0]).atan2(-(st.summit[2] - st.stand[2])).to_degrees();
        for p in &a.parts {
            if *p == SCREE {
                let (toe, yaw) = scree_spot(&g, st.stand, face);
                // The slope's own frame: its toe 44 m down the fall line
                // from its origin.
                let (s, c) = yaw.sin_cos();
                placements.push((p, [toe[0] - 44.0 * c, toe[1], toe[2] + 44.0 * s], yaw, 1.0));
            } else if *p == "sky-distance-fog" {
                // The fog's floor (its placement's height) under the lowest
                // ground: its ground mist lies a few metres deep at the
                // floor, and at y = 0 it whitened the massif's settled
                // border and the gorge as a pale ring.
                placements.push((p, [0.0, FOG_FLOOR, 0.0], 0.0, 1.0));
            } else {
                placements.push((p, [0.0; 3], 0.0, 1.0));
            }
        }
        // Each link's copies out to its own detail distance round the stand.
        let d = |i: &Instance| (i.position[0] - st.stand[0]).hypot(i.position[2] - st.stand[2]);
        let within = |i: &&Instance| d(i) <= if i.lod > 0.0 { i.lod } else { REACH }.min(REACH);
        notes.push("each scattered block is laid out to its link's detail distance (lod) round the player; past it the engine has no lower-detail or impostor path, so no copies are laid there".to_string());
        let clusters: Vec<Instance> = a.instances.iter().filter(|i| i.block == FOREST).filter(within).copied().collect();
        // The meadow's shrubs stand head high: none in the view's clearing
        // ahead, as the forest (the player looks out at the range).
        let turn = reg.f32(st.eye_turn);
        let clear = |i: &&Instance| {
            let (dx, dz) = (i.position[0] - st.stand[0], i.position[2] - st.stand[2]);
            let off = ((dx.atan2(-dz) - (face + turn).to_radians() + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI).abs();
            i.block != "vegetation-shrubs" || !(dx.hypot(dz) < CLEARING[0] && off < CLEARING[1].to_radians())
        };
        let rest: Vec<Instance> = a.instances.iter().filter(|i| i.block != FOREST).filter(within).filter(clear).copied().collect();
        for i in &rest {
            // On the drawn ground (the composition reads the merged mesh).
            placements.push((i.block, [i.position[0], g.height(i.position[0], i.position[2]), i.position[2]], i.yaw, i.scale));
        }
        for b in ["rocks-medium-rocks", "vegetation-shrubs"] {
            counts.push((b, rest.iter().filter(|i| i.block == b).count()));
        }
        counts.push((FOREST, clusters.len()));
        if !clusters.is_empty() {
            let mut stands: Vec<Vec<Instance>> = Vec::new();
            let mut spacing = 4.5f32;
            if let Some(f) = r.generate(&reg, FOREST, &style) {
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
                notes.push(format!("{FOREST}: its needle floors (level discs {across:.0} m across) are left out on the range's slopes; its pine groups stand on the land"));
            }
            let budget = reg.f32(st.trees).max(0.0) as usize;
            let pine_slope = evani_procedural_lib::blocks_table::GRAPH.edges(FOREST).iter().find_map(|e| e.kind.scatter()).map_or([0.0, 35.0], |s| s.slope);
            let pines = lay_forest(
                &clusters,
                &stands,
                spacing,
                [st.stand[0], st.stand[2]],
                budget,
                &|x, z| g.height(x, z),
                &|x, z| {
                    // Open round the player and ahead (the view-1 heading),
                    // so the forest frames the view instead of filling it.
                    let (dx, dz) = (x - st.stand[0], z - st.stand[2]);
                    let dd = dx.hypot(dz);
                    let off = ((dx.atan2(-dz) - (face + turn).to_radians() + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI).abs();
                    g.forest(x, z) > 0.45 && dd > 14.0 && !(dd < CLEARING[0] && off < CLEARING[1].to_radians())
                },
                &|x, z| {
                    let s = slope_deg(g.normal(x, z));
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
        if st.gothic {
            // The Gothic fog block's own ink haze, light aloft (the
            // reference's light haze in the distance), as the Gothic
            // Mountains scene sets it.
            set(&mut reg, "procedural.distance_fog.aloft", ParamValue::F32(0.004));
            set(&mut reg, "procedural.distance_fog.ink_width", ParamValue::F32(1.25));
            set(&mut reg, "procedural.distance_fog.hatch", ParamValue::F32(0.17));
        }
    }
    if let Some(mut log) = world.try_res_mut::<evani_core::overlay::ErrorLog>() {
        for line in &problems {
            log.error(format!("mountain ranges' blocks: {line}"));
        }
        for line in &notes {
            log.note(format!("mountain ranges' blocks: {line}"));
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
    *world.res_mut::<RangesLaid>() = RangesLaid { counts, notes, cover, span, parts };
    st.placed = true;
}

/// The short grass round the stand, where the alpine meadow's mask and the
/// grass's slope band hold, on the land as drawn.
fn lay_grass(world: &World, st: &Ranges) -> bool {
    let Some(gr) = world.try_res::<Grass>() else { return false };
    let Some(g) = Ground::of(world) else { return false };
    let laid = world.res::<RangesLaid>();
    let Some((mask, band)) = laid.cover.clone() else { return true };
    let [lo, span] = laid.span;
    gr.clear_patches();
    let (tile, tiles) = (32.0f32, 4usize);
    let c = [st.stand[0] - tile * tiles as f32 * 0.5, st.stand[2] - tile * tiles as f32 * 0.5];
    for j in 0..tiles {
        for i in 0..tiles {
            let min = [c[0] + i as f32 * tile, c[1] + j as f32 * tile];
            let grows = |p: [f32; 3], n: [f32; 3]| {
                let s = slope_deg(n);
                holds(&mask, (p[1] - lo) / span, s) && s >= band[0] && s <= band[1]
            };
            let (patch, n, h) = evani_procedural_lib::ranges::lawn_patch(&g.range, min, [min[0] + tile, min[1] + tile], [0.0; 3], 129, &grows);
            let _ = gr.add_patch_on(patch, n, &h);
        }
    }
    true
}

pub fn draw(world: &mut World) {
    let mut st = *world.res::<Ranges>();
    let (view, sun_az, sun_el, exposure, air_pitch, air_dist, air_yaw, eye_pitch, eye_turn) = {
        let reg = world.res::<ParamRegistry>();
        (reg.f32(st.view).round().clamp(0.0, 3.0), reg.f32(st.sun_az), reg.f32(st.sun_el), reg.f32(st.exposure), reg.f32(st.air_pitch), reg.f32(st.air_dist), reg.f32(st.air_yaw), reg.f32(st.eye_pitch), reg.f32(st.eye_turn))
    };
    if !st.set {
        {
            let mut reg = world.res_mut::<ParamRegistry>();
            let _ = evani_procedural::studio::apply(&mut reg);
        }
        if let Some(g) = Ground::of(world) {
            let meadow: Vec<Term> = evani_procedural_lib::blocks_table::GRAPH
                .edges(MASSIF)
                .iter()
                .find(|e| e.block == "planned:alpine-meadow")
                .and_then(|e| match e.kind {
                    evani_procedural::compose::Kind::Layer(l) => Some(l.mask.to_vec()),
                    _ => None,
                })
                .unwrap_or_default();
            let (s, at) = find_stand_at(&g, &meadow, eye_turn, if st.gothic { 3600.0 } else { 5000.0 });
            st.summit = s;
            st.stand = [at[0], g.height(at[0], at[2]) + 1.7, at[2]];
        }
        if let Some(mut s) = world.try_res_mut::<ProcScene>() {
            s.clear();
            if st.gothic {
                s.style = GOTHIC.to_owned();
            }
        }
        st.set = true;
        st.wait = 3;
    }
    let face = (st.summit[0] - st.stand[0]).atan2(-(st.summit[2] - st.stand[2])).to_degrees();
    let lit = [sun_az, sun_el, exposure, view];
    if lit != st.lit_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // Outdoors, mid-morning: the sun from the player's left a little
        // ahead, warm white; the sky's blue as the ambient and in the
        // shadows. The sky is the dome block's (its sun follows the light);
        // the haze is the fog block's.
        let (e, az) = (sun_el.to_radians(), (face + sun_az).to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), -e.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 0.95, 0.88]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(3.2));
        set(&mut reg, "render.ambient", ParamValue::Color([0.36, 0.44, 0.62]));
        set(&mut reg, "render.shadow_tint", ParamValue::Color([0.55, 0.66, 1.0]));
        // The snow block's link holds snow on slopes up to its mask's
        // steepest (35 degrees): the condition shader's slope cut is set to
        // it, so the steep rock faces stay bare.
        if let Some(deg) = crate::mountains::snow_slope() {
            set(&mut reg, "material.cond.snow.angle", ParamValue::F32(deg));
        }
        // The dome left open below the horizon in every view: its lower
        // half, 500 m round the eye, would stand in front of the whole range.
        set(&mut reg, "sky.open_below", ParamValue::Bool(!st.gothic));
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
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(LOOK_HAZE[0]));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(LOOK_HAZE[1]));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(0.6));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(4.0));
        let ground = view == 1.0 || view == 3.0;
        set(&mut reg, "render.camera.near", ParamValue::F32(if ground { 0.2 } else { 8.0 }));
        // The renderer's farthest (100 km): past it the setting is refused.
        set(&mut reg, "render.camera.far", ParamValue::F32(100_000.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(if ground { 2000.0 } else { 16_000.0 }));
        set(&mut reg, "material.grass.ground", ParamValue::Bool(false));
        if st.gothic {
            // The Gothic Hand-Drawn light (WK16, as the Gothic Mountains
            // scene sets it): cool white sun, blue-grey ambient, ink outlines
            // on silhouettes and creases.
            set(&mut reg, "render.light.color", ParamValue::Color([0.95, 0.97, 1.0]));
            set(&mut reg, "render.light.intensity", ParamValue::F32(2.45));
            set(&mut reg, "render.ambient", ParamValue::Color([0.56, 0.62, 0.74]));
            set(&mut reg, "render.ibl.strength", ParamValue::F32(0.14));
            set(&mut reg, "fx.outline.enabled", ParamValue::Bool(true));
            set(&mut reg, "fx.outline.thickness", ParamValue::F32(1.0));
            set(&mut reg, "fx.outline.strength", ParamValue::F32(0.3));
            set(&mut reg, "fx.outline.crease", ParamValue::F32(0.8));
            set(&mut reg, "fx.outline.depth_sensitivity", ParamValue::F32(4.0));
            set(&mut reg, "fx.outline.color", ParamValue::Color([0.01, 0.013, 0.02]));
        }
        drop(reg);
        st.lit_for = lit;
    }
    if st.wait > 0 {
        st.wait -= 1;
    } else if !st.placed {
        place(world, &mut st);
    }
    if st.placed && !st.grass {
        if lay_grass(world, &st) {
            st.grass = true;
        } else {
            st.grass_wait += 1;
            st.grass = st.grass_wait > 120;
        }
    }
    *world.res_mut::<Ranges>() = st;
    let (s, at) = (st.summit, st.stand);
    let cam = match view as u32 {
        // Level at eye height, the massif and the crest ahead, the horizon
        // near the middle as the reference's (its meadow fills the foot).
        1 => look(at, face + eye_turn, eye_pitch, FOV_Y),
        // The peaks through a long lens.
        2 => look(at, face + eye_turn, -6.0, 14.0),
        // The meadow at the player's feet.
        3 => look(at, face + eye_turn + 25.0, 32.0, FOV_Y),
        // The aerial overview: high oblique from the front, the massif in
        // the middle, the crest's line of peaks across the frame, the
        // upland, valleys and plains round it.
        _ => {
            let (sy, cy) = air_yaw.to_radians().sin_cos();
            let (sp, cp) = air_pitch.to_radians().sin_cos();
            let aim = [s[0], 400.0, s[2] - 1200.0];
            let eye = [aim[0] + sy * cp * air_dist, aim[1] + sp * air_dist, aim[2] + cy * cp * air_dist];
            look(eye, -air_yaw, air_pitch, FOV_Y)
        }
    };
    // The sky dome round the camera, as a game keeps its sky.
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

    /// The scene is made from its blocks: the range with the massif merged
    /// in, the massif's parts (the scree) and the range's (the sky dome, the
    /// fog: one each), the massif's scattered blocks round the player, the
    /// forest as pine groups, the short grass a cover, nothing reported
    /// missing; the player stands on the upland in front with the massif in
    /// sight.
    #[test]
    fn the_range_is_made_from_its_blocks() {
        let mut a = App::new("t").with_module(evani_render::RenderModule::new()).with_module(evani_procedural_lib::module()).with_kit(Scene);
        a.start();
        for _ in 0..8 {
            draw(&mut a.world);
        }
        let placed: Vec<String> = a.world.res::<ProcScene>().placements.iter().map(|p| p.feature.clone()).collect();
        let laid = a.world.res::<RangesLaid>().clone();
        let st = *a.world.res::<Ranges>();
        println!("stand {:?} summit {:?} span {:?}; laid {:?}; parts {:?}; {} placements; notes {:?}", st.stand, st.summit, laid.span, laid.counts, laid.parts, placed.len(), laid.notes);
        for f in [KEY, SCREE, "sky-dynamic-sky-dome", "sky-distance-fog", "rocks-medium-rocks", "trees-pine-trees"] {
            assert!(placed.iter().any(|p| p == f), "{f} placed: {:?}", placed.iter().take(12).collect::<Vec<_>>());
        }
        assert!(!placed.iter().any(|p| p == MASSIF), "the massif is merged into the range, not placed on its own");
        for f in ["sky-dynamic-sky-dome", "sky-distance-fog"] {
            assert_eq!(placed.iter().filter(|p| *p == f).count(), 1, "{f} drawn once");
        }
        assert!(laid.cover.is_some(), "the alpine meadow's short grass is a cover");
        {
            let reg = a.world.res::<ParamRegistry>();
            for (n, v) in FOG {
                assert_eq!(reg.id(n).and_then(|id| reg.value(id)), Some(ParamValue::F32(v)), "{n}");
            }
        }
        if let Some(log) = a.world.try_res::<evani_core::overlay::ErrorLog>() {
            assert_eq!(log.error_count(), 0, "{:?}", log.entries().collect::<Vec<_>>());
        }
        let Some(g) = Ground::of(&a.world) else { panic!("the land") };
        assert!(!g.range.in_massif(st.stand[0], st.stand[2]) && st.stand[2] > 2200.0, "on the upland in front: {:?}", st.stand);
        let d = (st.stand[0] - st.summit[0]).hypot(st.stand[2] - st.summit[2]);
        assert!((3500.0..9000.0).contains(&d), "{d} m from the summit");
        let near = a.world.res::<ProcScene>().placements.iter().filter(|p| p.feature == "trees-pine-trees").map(|p| (p.position[0] - st.stand[0]).hypot(p.position[2] - st.stand[2])).fold(f32::MAX, f32::min);
        assert!(near > 14.0, "nearest pine group {near} m");
    }
}
