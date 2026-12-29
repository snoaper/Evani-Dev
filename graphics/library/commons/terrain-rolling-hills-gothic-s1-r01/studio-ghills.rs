// evani-block slot: mountain 20200
// evani-block feature: ghills
// The Gothic rolling hills' scene (feature `ghills`, Evani.commons column 202,
// Gothic Hand-Drawn): in the mountains scene's slot (its modules).

//! The rolling hills in Gothic Hand-Drawn, built from their blocks (feature
//! `ghills`, Evani.commons column 202, round 1, 2026-12-04): the procedural
//! library's rolling hills (`terrain-rolling-hills`) generated in art style
//! `WK16` at a walker's scale, as a game gets them from their building blocks
//! (catalog/procedural/blocks.json), under the reference picture's two
//! cameras and its light (a mid-morning sun from one side, a light haze in
//! the distance), with the engine's ink outline on every edge.
//!
//! The land is the asset's own, drawn bare in the Gothic style
//! (`hills_gothic`); everything on it is a linked block in its folded Gothic
//! version, never drawn here:
//!
//! * the Turf mix: the Gothic dark loam dresses the bare land (the
//!   composition's surface link) and the Gothic short grass grows on it,
//!   laid by evani-grass on the hills' own ground (`hills_gothic::lawn`, the
//!   worn scars left bare);
//! * the Stony soil scar mix: the loam left bare on the steeper banks, and
//!   the Medium rocks block scattered there by the composition at its link's
//!   density and slope band;
//! * the hedgerows and oak trees: the assembly says how many of each the
//!   land takes (their links' densities and slope bands); the scene lays the
//!   hedgerows end to end along the fields' edges (winding lines across the
//!   hills, as the reference draws them) and stands the oaks along the
//!   hedges and a group of them on a crest, each on the land and inside its
//!   link's slope band;
//! * the dynamic sky dome (installed with its Gothic recipe) and the
//!   distance fog (its Gothic recipe, its reach set for hills hundreds of
//!   metres across) are the assembly's parts.
//!
//! A block this build lacks is logged as an error, never drawn as a
//! stand-in.
//!
//! `kit.proc_field.ghills_view`: 0 the aerial overview (the reference's left
//! panel), 1 the player's eye (its right panel), 2 the scarred bank close
//! up, 3 a plan from overhead (the layout, the stand marked).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::compose::{Instance, Options};
use evani_procedural::{ProcScene, Registry, Values, noise};
use evani_procedural_lib::evani_grass::Grass;
use evani_procedural_lib::evani_material_proc as mp;
use evani_procedural_lib::terrain::Hills;
use evani_procedural_lib::{hills_gothic, linked, skydome};
use evani_render::{MeshId, MeshInstance, RenderWorld};

const KEY: &str = "terrain-rolling-hills";
const PREFIX: &str = "procedural.terrain.rolling_hills";
const HEDGE: &str = "trees-hedgerows";
const OAK: &str = "trees-oak-trees";
/// The art style every block is drawn in.
const STYLE: &str = hills_gothic::STYLE;
/// The hills at a walker's scale: the square (m), the tallest hill over the
/// lowest ground (m), hilltop to hilltop (m), how rough, how far the land
/// runs on (m) and how much of the steepest ground wears a scar.
const LAND: [(&str, f32); 10] = [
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
/// The distance fog over the hills: four of the fog block's own registered
/// params (the rest is its folded Gothic recipe, whose reach is set for its
/// own staging, tens of metres): clear for the first 120 m, the far hills
/// fading hill behind hill into the slate haze over a few kilometres.
pub const FOG: [(&str, f32); 4] = [
    ("procedural.sky.distance_fog.start", 120.0),
    ("procedural.sky.distance_fog.visibility", 2600.0),
    ("procedural.sky.distance_fog.height", 120.0),
    ("procedural.distance_fog.aloft", 0.03),
];
/// The field edges the hedgerows run along: how far apart the lines are
/// (m), how far they wind (m) and how much of a line is hedged.
const FIELD: f32 = 74.0;
const WIND: f32 = 26.0;
const HEDGED: f32 = 0.62;
/// A hedgerow's length along its line (m: the block's own 8 m, a little
/// overlapped so the line reads unbroken).
const HEDGE_STEP: f32 = 7.4;
/// The scatter's reach round the stand (m) for the rocks.
const REACH: f32 = 220.0;
/// The aerial overview: how far behind the stand and how high over it the
/// camera stands (m) and how far it looks down (degrees).
const AIR_BACK: f32 = 150.0;
const AIR_UP: f32 = 95.0;
const AIR_PITCH: f32 = 29.0;
/// Each panel's field of view: 60 degrees across a square panel.
const FOV: f32 = 60.0;

#[derive(Debug, Clone, Copy)]
pub struct GHills {
    view: F32Param,
    pitch: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    exposure: F32Param,
    ink: F32Param,
    line: F32Param,
    /// Whether the land's params were set.
    set: bool,
    wait: u32,
    placed: bool,
    /// The light the scene was last set up for (NaN: not yet), and frames
    /// left to set it again (a tier change puts the ink back off).
    lit_for: [f32; 7],
    again: u32,
    /// The player's eye and heading (degrees from -z towards +x).
    eye: [f32; 3],
    face: f32,
    /// A crest in the player's view (where the oak group stands).
    crest: [f32; 3],
    grass: bool,
    grass_wait: u32,
}

/// What was laid, per block (for the tests and the log).
#[derive(Debug, Clone, Default)]
pub struct Laid {
    pub counts: Vec<(&'static str, usize)>,
    pub problems: Vec<String>,
    pub covered: bool,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(&format!("kit.proc_field.ghills_{name}"), v).range(lo, hi).describe(what);
    let view = kit.param_f32(p("view", 0.0, 0.0, 3.0, "0 the aerial overview (the reference's left panel), 1 the player's eye (its right panel), 2 the scarred bank close up, 3 a plan from overhead").step(1.0))?;
    let pitch = kit.param_f32(p("pitch", 10.0, -30.0, 60.0, "How far the player looks down (degrees; 10: the horizon about two thirds up the panel)"))?;
    let sun_az = kit.param_f32(p("sun_az", -62.0, -180.0, 180.0, "The sun's bearing from the player's heading (degrees; negative: from the left)"))?;
    let sun_el = kit.param_f32(p("sun_el", 28.0, 5.0, 89.0, "The sun's elevation (degrees; mid-morning)"))?;
    let exposure = kit.param_f32(p("exposure", 2.0, 0.05, 4.0, "The picture's exposure"))?;
    let ink = kit.param_f32(p("ink", 0.7, 0.0, 1.0, "How dark the ink outlines are"))?;
    let line = kit.param_f32(p("line", 1.2, 0.0, 4.0, "The ink outline's width (px)"))?;
    // Its dynamic sky dome block, as a game installs it: the sky alone,
    // started with the dome's folded Gothic recipe.
    let mut pw = mp::ProcWorld::sky_only().map_err(|e| PluginError(format!("ghills: the sky dome: {e}")))?;
    pw.sky = skydome::gothic();
    {
        let mut reg = kit.world.res_mut::<ParamRegistry>();
        pw.register_params(&mut reg).map_err(|e| PluginError(format!("ghills: the sky dome: {e}")))?;
    }
    kit.resource(pw);
    kit.system(mp::system());
    // The procedural module draws the land with its links: the Turf mix's
    // dark loam dresses its bare land.
    kit.resource(evani_procedural_lib::composition());
    kit.resource(Laid::default());
    kit.resource(GHills {
        view,
        pitch,
        sun_az,
        sun_el,
        exposure,
        ink,
        line,
        set: false,
        wait: 0,
        placed: false,
        lit_for: [f32::NAN; 7],
        again: 0,
        eye: [0.0, 20.0, 0.0],
        face: 0.0,
        crest: [0.0, 30.0, -120.0],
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

/// A camera at `eye` looking `pitch` degrees down on heading `yaw` (degrees
/// from -z towards +x), a vertical field of view `fov`.
fn look(eye: [f32; 3], yaw: f32, pitch: f32, fov: f32) -> CameraPose {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    let d = [y.sin() * p.cos(), -p.sin(), -y.cos() * p.cos()];
    CameraPose { eye, target: [eye[0] + d[0] * 100.0, eye[1] + d[1] * 100.0, eye[2] + d[2] * 100.0], up: [0.0, 1.0, 0.0], fov_y_deg: fov }
}

/// The hills as the scene sets them.
fn land_values(world: &World) -> Option<(Values, u64)> {
    let r = world.try_res::<Registry>()?;
    let reg = world.try_res::<ParamRegistry>()?;
    r.values(&reg, KEY)
}

/// The ground's slope at (x, z) in degrees.
fn slope_deg(l: &Hills, x: f32, z: f32) -> f32 {
    let s = l.steep(x, z).clamp(0.0, 1.0);
    (1.0 - s).clamp(0.0, 1.0).acos().to_degrees()
}

/// A player's stand, heading and the crest ahead, as a game picks a spawn:
/// on a gentle slope in the square's middle, the land ahead rising a few
/// degrees over the eye across the middle distance (a hill filling the view
/// under the sky), a worn scar on a bank in view, and a crest ahead.
pub fn find_stand(l: &Hills) -> ([f32; 3], f32, [f32; 3]) {
    let (mut best, mut at) = (f32::MIN, ([0.0, l.ground(0.0, 0.0) + 1.7, 0.0], 0.0, [0.0, 0.0, -100.0]));
    let reach = l.size * 0.22;
    for jz in 0..11 {
        for jx in 0..11 {
            let (x, z) = (-reach + 2.0 * reach * jx as f32 / 10.0, -reach + 2.0 * reach * jz as f32 / 10.0);
            let st = slope_deg(l, x, z);
            if !(2.0..=12.0).contains(&st) {
                continue;
            }
            let eye = l.ground(x, z) + 1.7;
            for k in 0..12 {
                let yaw = k as f32 * 30.0;
                let (mut near, mut mid, mut scars, mut crest) = (f32::MIN, f32::MIN, 0u32, (f32::MIN, [0.0f32; 3]));
                for a in [-20.0f32, -10.0, 0.0, 10.0, 20.0] {
                    let (s, c) = (yaw + a).to_radians().sin_cos();
                    for d in [20.0f32, 35.0, 50.0, 70.0, 90.0, 120.0, 150.0, 180.0, 220.0, 280.0] {
                        let (px, pz) = (x + s * d, z - c * d);
                        let g = l.ground(px, pz);
                        let rise = ((g - eye) / d).atan().to_degrees();
                        if d <= 50.0 {
                            near = near.max(rise);
                        } else {
                            mid = mid.max(rise);
                        }
                        if (40.0..=160.0).contains(&d) && l.scar_at(px, pz) {
                            scars += 1;
                        }
                        if a.abs() <= 10.0 && (90.0..=200.0).contains(&d) && rise > crest.0 && l.on_square(px, pz, 20.0) {
                            crest = (rise, [px, g, pz]);
                        }
                    }
                }
                // The hill ahead rises a little over the eye (the sky above
                // it), nothing close in front blocks the view, scars in view.
                let score = 3.0 - (mid - 2.5).abs() - 2.0 * (near - 1.0).max(0.0) + 0.5 * scars.min(6) as f32;
                if score > best {
                    best = score;
                    at = ([x, eye, z], yaw, crest.1);
                }
            }
        }
    }
    at
}

/// The fields' edges: winding lines across the square, `FIELD` apart each
/// way, each a list of plan points every `HEDGE_STEP` metres; the stretches
/// a field edge is not hedged (gates, open fields) are left out, so a line
/// comes in runs. Deterministic from the land's seed.
pub fn field_edges(size: f32, seed: u32) -> Vec<Vec<[f32; 2]>> {
    let half = size * 0.5 - 6.0;
    let mut runs = Vec::new();
    let lines = (size / FIELD).floor() as i32;
    for axis in 0..2u32 {
        for k in 0..=lines {
            // The lines centred on the square, `FIELD` apart.
            let base = (k as f32 - 0.5 * lines as f32) * FIELD;
            let s = seed ^ (axis * 977 + k as u32 * 131 + 0x4ed6);
            let mut run: Vec<[f32; 2]> = Vec::new();
            let mut t = -half;
            while t <= half {
                // How far the edge winds off its line here, and whether this
                // stretch is hedged.
                let off = WIND * noise::fbm(t / 140.0, k as f32 * 3.7 + axis as f32 * 11.0, s, 3, 2.0, 0.5);
                let on = noise::fbm(t / 90.0, k as f32 * 5.1 + axis as f32 * 7.0, s ^ 0x9e37, 2, 2.0, 0.5) > 0.5 - HEDGED;
                let p = if axis == 0 { [t, base + off] } else { [base + off, t] };
                if on && p[0].abs() < half && p[1].abs() < half {
                    run.push(p);
                } else if run.len() > 1 {
                    runs.push(std::mem::take(&mut run));
                } else {
                    run.clear();
                }
                t += HEDGE_STEP;
            }
            if run.len() > 1 {
                runs.push(run);
            }
        }
    }
    runs
}

/// The hedgerows and oaks along the field edges, as placements (block,
/// position, yaw in radians, scale): each hedge on the land along its line,
/// inside its link's slope band; an oak every few hedges where its band
/// holds; the oak group on the crest. At most `hedges` and `oaks` (the
/// assembly's counts for the land).
fn lay_edges(l: &Hills, seed: u32, crest: [f32; 3], stand: [f32; 3], hedges: usize, oaks: usize, hedge_slope: [f32; 2], oak_slope: [f32; 2]) -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let mut out = Vec::new();
    let (mut nh, mut no) = (0usize, 0usize);
    let near_stand = |x: f32, z: f32| (x - stand[0]).hypot(z - stand[2]) < 14.0;
    // The oak group on the crest ahead: three trees close together.
    for (k, (dx, dz)) in [(0.0f32, 0.0f32), (6.5, 2.0), (-5.5, 3.0)].iter().enumerate() {
        let (x, z) = (crest[0] + dx, crest[2] + dz);
        if no < oaks && slope_deg(l, x, z) <= oak_slope[1] {
            out.push((OAK, [x, l.ground(x, z) - 0.2, z], k as f32 * 1.9, 0.95 + 0.1 * k as f32));
            no += 1;
        }
    }
    for (r, run) in field_edges(l.size, seed).iter().enumerate() {
        for (i, w) in run.windows(2).enumerate() {
            let (a, b) = (w[0], w[1]);
            let m = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            if near_stand(m[0], m[1]) {
                continue;
            }
            let st = slope_deg(l, m[0], m[1]);
            let h = noise::hash2(r as i32, i as i32, seed ^ 0x0a4);
            if nh < hedges && st >= hedge_slope[0] && st <= hedge_slope[1] && !l.scar_at(m[0], m[1]) {
                let yaw = (-(b[1] - a[1])).atan2(b[0] - a[0]);
                out.push((HEDGE, [m[0], l.ground(m[0], m[1]) - 0.15, m[1]], yaw, 0.9 + 0.2 * h));
                nh += 1;
            }
            // An oak standing out of the hedge every so often.
            if no < oaks && h > 0.86 && st <= oak_slope[1] && !l.scar_at(m[0], m[1]) {
                let (dx, dz) = (-(b[1] - a[1]), b[0] - a[0]);
                let len = dx.hypot(dz).max(1e-3);
                let (x, z) = (m[0] + dx / len * 2.5, m[1] + dz / len * 2.5);
                out.push((OAK, [x, l.ground(x, z) - 0.2, z], h * 6.28, 0.8 + 0.4 * (h - 0.86) / 0.14));
                no += 1;
            }
        }
    }
    out
}

/// Place the land, its parts and its copies once every param is set.
fn place(world: &mut World, g: &mut GHills) {
    let mut problems: Vec<String> = Vec::new();
    let mut placements: Vec<(&'static str, [f32; 3], f32, f32)> = Vec::new();
    let mut counts: Vec<(&'static str, usize)> = Vec::new();
    let covered;
    {
        let (Some(r), Some(reg)) = (world.try_res::<Registry>(), world.try_res::<ParamRegistry>()) else { return };
        let Some((v, seed)) = r.values(&reg, KEY) else { return };
        let Some(land_out) = r.generate(&reg, KEY, STYLE) else { return };
        let l = Hills::new(&v, seed);
        let opts = Options { seed: seed as u32, max_instances: 20_000, ..Options::default() };
        let a = linked::assemble_near(&r, &reg, KEY, land_out.output, STYLE, &opts, ([g.eye[0], g.eye[2]], REACH));
        problems.extend(a.missing.iter().filter(|m| !m.starts_with("scatter LOD")).cloned());
        covered = a.covers.iter().any(|c| c.block == "vegetation-short-grass");
        for p in &a.parts {
            placements.push((p, [0.0; 3], 0.0, 1.0));
        }
        // The rocks: the Stony soil scar mix's copies, where its mask holds,
        // on the land as drawn.
        let rocks: Vec<Instance> = a.instances.iter().filter(|i| i.block == "rocks-medium-rocks").copied().collect();
        for i in &rocks {
            placements.push((i.block, [i.position[0], l.ground(i.position[0], i.position[2]) - 0.1, i.position[2]], i.yaw, i.scale));
        }
        counts.push(("rocks-medium-rocks", rocks.len()));
        // The hedgerows and oaks: as many as their links give the square,
        // laid along the fields' edges.
        let area = l.size * l.size;
        let link = |b: &str| evani_procedural_lib::blocks_table::GRAPH.edges(KEY).iter().find(|e| e.block == b).and_then(|e| e.kind.scatter());
        let (hn, hs) = link(HEDGE).map_or((0, [0.0, 20.0]), |s| ((s.density * area).round() as usize, s.slope));
        let (on, os) = link(OAK).map_or((0, [0.0, 30.0]), |s| ((s.density * area).round() as usize, s.slope));
        let edges = lay_edges(&l, seed as u32, g.crest, g.eye, hn, on, hs, os);
        counts.push((HEDGE, edges.iter().filter(|e| e.0 == HEDGE).count()));
        counts.push((OAK, edges.iter().filter(|e| e.0 == OAK).count()));
        placements.extend(edges);
        drop(reg);
        let mut reg = world.res_mut::<ParamRegistry>();
        problems.extend(linked::apply_recipes(&mut reg, &a, STYLE));
        for (n, x) in FOG {
            set(&mut reg, n, ParamValue::F32(x));
        }
    }
    if let Some(mut log) = world.try_res_mut::<evani_core::overlay::ErrorLog>() {
        for line in &problems {
            log.error(format!("Gothic rolling hills' blocks: {line}"));
        }
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>() {
        s.clear();
        s.style = STYLE.to_string();
        s.place(KEY, [0.0; 3]);
        for (f, at, yaw, scale) in &placements {
            let k = s.place(f, *at);
            if let Some(p) = s.placements.get_mut(k) {
                p.yaw = *yaw;
                p.scale = *scale;
            }
        }
    }
    *world.res_mut::<Laid>() = Laid { counts, problems, covered };
    g.placed = true;
}

/// The short grass over the whole square, in 16 tiles (evani-grass's most),
/// each on the hills' own ground with the scars left bare.
fn lay_grass(world: &World) -> bool {
    let Some(gr) = world.try_res::<Grass>() else { return false };
    let Some((v, seed)) = land_values(world) else { return false };
    if !world.res::<Laid>().covered {
        return true;
    }
    gr.clear_patches();
    let size = v.f("size");
    let (tiles, tile) = (4usize, size / 4.0);
    for j in 0..tiles {
        for i in 0..tiles {
            let min = [-size * 0.5 + i as f32 * tile, -size * 0.5 + j as f32 * tile];
            let (patch, n, h) = hills_gothic::lawn(&v, seed, min, [min[0] + tile, min[1] + tile], [0.0; 3], 129);
            let _ = gr.add_patch_on(patch, n, &h);
        }
    }
    true
}

/// Gothic Hand-Drawn's outdoor light: a cold white sun from bearing `az` at
/// elevation `el`, a broad blue-grey fill so the shade is a slate wash, slate
/// shadows, no sky glow, and ink outlines on every edge the depth shows.
fn gothic_light(reg: &mut ParamRegistry, az: f32, el: f32, exposure: f32, ink: f32, line: f32) {
    let (e, a) = (el.to_radians(), az.to_radians());
    set(reg, "aq.enabled", ParamValue::Bool(false));
    set(reg, "render.light.direction", ParamValue::Vec3([e.cos() * a.sin(), e.sin(), -e.cos() * a.cos()]));
    set(reg, "render.light.color", ParamValue::Color([0.94, 0.96, 1.0]));
    set(reg, "render.light.intensity", ParamValue::F32(3.2));
    set(reg, "render.ambient", ParamValue::Color([0.66, 0.69, 0.76]));
    set(reg, "render.shadow_tint", ParamValue::Color([0.66, 0.72, 0.85]));
    set(reg, "render.shadow_tint_strength", ParamValue::F32(0.6));
    set(reg, "render.sky.studio", ParamValue::F32(0.0));
    set(reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
    set(reg, "sky.follow_light", ParamValue::Bool(true));
    set(reg, "render.ibl.strength", ParamValue::F32(0.45));
    set(reg, "render.ibl.specular", ParamValue::F32(0.0));
    set(reg, "render.saturation", ParamValue::F32(0.35));
    set(reg, "render.exposure", ParamValue::F32(exposure));
    set(reg, "render.ao.strength", ParamValue::F32(0.4));
    set(reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.0));
    set(reg, "look.stylizedpbr.spec", ParamValue::F32(0.0));
    set(reg, "look.stylizedpbr.wrap", ParamValue::F32(0.25));
    set(reg, "look.stylizedpbr.fill", ParamValue::F32(0.1));
    set(reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
    // The haze is the fog block's alone: the look's own studio haze far out.
    set(reg, "look.stylizedpbr.haze_near", ParamValue::F32(20_000.0));
    set(reg, "look.stylizedpbr.haze_far", ParamValue::F32(120_000.0));
    set(reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(1.5));
    set(reg, "look.stylizedpbr.pcss_search", ParamValue::F32(6.0));
    set(reg, "render.clear_color", ParamValue::Color([0.36, 0.38, 0.42]));
    set(reg, "fx.outline.enabled", ParamValue::Bool(ink > 0.0));
    set(reg, "fx.outline.thickness", ParamValue::F32(line));
    set(reg, "fx.outline.strength", ParamValue::F32(ink));
    set(reg, "fx.outline.crease", ParamValue::F32(0.4));
    set(reg, "fx.outline.depth_sensitivity", ParamValue::F32(2.0));
    set(reg, "fx.outline.color", ParamValue::Color([0.015, 0.018, 0.026]));
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<GHills>();
    let (view, pitch, sun_az, sun_el, exposure, ink, line) = {
        let reg = world.res::<ParamRegistry>();
        (reg.f32(g.view).round().clamp(0.0, 3.0), reg.f32(g.pitch), reg.f32(g.sun_az), reg.f32(g.sun_el), reg.f32(g.exposure), reg.f32(g.ink), reg.f32(g.line))
    };
    if !g.set {
        {
            let mut reg = world.res_mut::<ParamRegistry>();
            let _ = evani_procedural::studio::apply(&mut reg);
            for (n, v) in LAND {
                set(&mut reg, &format!("{PREFIX}.{n}"), ParamValue::F32(v));
            }
        }
        // Until the library can say where the hills lie, try again next frame.
        let Some((v, seed)) = land_values(world) else { return };
        let l = Hills::new(&v, seed);
        (g.eye, g.face, g.crest) = find_stand(&l);
        if let Some(mut s) = world.try_res_mut::<ProcScene>() {
            s.clear();
            s.style = STYLE.to_string();
        }
        g.set = true;
        g.wait = 3;
    }
    let tier = world.try_res::<Tiers>().map_or(0.0, |t| t.active_index() as f32);
    let lit = [view, g.face + sun_az, sun_el, exposure, ink, line, tier];
    if lit != g.lit_for {
        g.again = 4;
        g.lit_for = lit;
    }
    if g.again > 0 {
        g.again -= 1;
        let mut reg = world.res_mut::<ParamRegistry>();
        gothic_light(&mut reg, g.face + sun_az, sun_el, exposure, ink, line);
        // From the air the whole frame looks down: the sky dome left open
        // below the horizon so the land is not hidden behind its lower half.
        set(&mut reg, "sky.open_below", ParamValue::Bool(view == 0.0 || view == 3.0));
        set(&mut reg, "render.camera.near", ParamValue::F32(if view == 1.0 || view == 2.0 { 0.12 } else { 2.0 }));
        set(&mut reg, "render.camera.far", ParamValue::F32(80_000.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(if view == 1.0 || view == 2.0 { 260.0 } else { 700.0 }));
    }
    if g.wait > 0 {
        g.wait -= 1;
    } else if !g.placed {
        place(world, &mut g);
    }
    if g.placed && !g.grass {
        if lay_grass(world) {
            g.grass = true;
        } else {
            g.grass_wait += 1;
            g.grass = g.grass_wait > 120;
        }
    }
    *world.res_mut::<GHills>() = g;
    let (s, c) = g.face.to_radians().sin_cos();
    let cam = match view as u32 {
        // The player's eye: standing on the slope, the hills ahead.
        1 => look(g.eye, g.face, pitch, FOV),
        // The scarred bank and its rocks, close up from the stand.
        2 => look(g.eye, g.face + 18.0, 14.0, 28.0),
        // A plan from overhead.
        3 => CameraPose { eye: [g.eye[0], g.eye[1] + 700.0, g.eye[2]], target: [g.eye[0], g.eye[1], g.eye[2] - 0.01], up: [0.0, 0.0, -1.0], fov_y_deg: 60.0 },
        // The aerial overview: high behind the stand, looking down along the
        // player's heading over the same hills.
        _ => look([g.eye[0] - s * AIR_BACK, g.eye[1] + AIR_UP, g.eye[2] + c * AIR_BACK], g.face, AIR_PITCH, FOV),
    };
    // The sky dome round the camera, as a game keeps its sky.
    if let Some(mut sc) = world.try_res_mut::<ProcScene>()
        && let Some(p) = sc.placements.iter_mut().find(|p| p.feature == "sky-dynamic-sky-dome")
        && p.position != cam.eye
    {
        p.position = cam.eye;
    }
    let ground = RenderWorld::material(&world.res::<LookData>(), "grass");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // Past the hills' own horizon: a plain under the haze.
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -2.0, 0.0]);
    f.scale = [120_000.0, 1.0, 120_000.0];
    f.material = ground;
    f.color = [0.06, 0.065, 0.075, 1.0];
    rw.draw_mesh(f);
    if view == 3.0 {
        let mut m = MeshInstance::new(MeshId::CUBE, g.eye);
        m.scale = [6.0, 30.0, 6.0];
        m.color = [1.0, 0.0, 0.8, 1.0];
        rw.draw_mesh(m);
        let mut a = MeshInstance::new(MeshId::CUBE, [g.eye[0] + s * 50.0, g.eye[1], g.eye[2] - c * 50.0]);
        a.scale = [4.0, 30.0, 4.0];
        a.color = [0.0, 0.9, 1.0, 1.0];
        rw.draw_mesh(a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn land() -> Hills {
        let mut v = Values::defaults(evani_procedural::ProcAsset::params(&evani_procedural_lib::terrain::RollingHills));
        for (n, x) in LAND {
            v.set(n, evani_procedural::Value::F32(x));
        }
        Hills::new(&v, 1)
    }

    /// The stand is on gentle ground in the square, with a crest ahead and
    /// the hedges laid along the field edges inside their slope band.
    #[test]
    fn the_hills_are_laid_from_their_blocks_counts() {
        let l = land();
        let (eye, face, crest) = find_stand(&l);
        assert!(l.on_square(eye[0], eye[2], 20.0), "{eye:?}");
        assert!(slope_deg(&l, eye[0], eye[2]) <= 12.0);
        let edges = field_edges(l.size, 1);
        assert!(edges.len() >= 6, "{}", edges.len());
        let laid = lay_edges(&l, 1, crest, eye, 320, 320, [0.0, 20.0], [0.0, 30.0]);
        let hedges = laid.iter().filter(|p| p.0 == HEDGE).count();
        let oaks = laid.iter().filter(|p| p.0 == OAK).count();
        println!("stand {eye:?} face {face} crest {crest:?}: {hedges} hedges, {oaks} oaks, {} runs", edges.len());
        assert!(hedges > 40 && oaks >= 3, "{hedges} {oaks}");
        assert!(laid.iter().all(|p| p.1[0].abs() < l.size * 0.5 && p.1[2].abs() < l.size * 0.5));
    }

    /// The square has banks steep enough for the Stony soil scar's link
    /// (slope over 30 degrees), so its rocks have somewhere to lie, while most
    /// of the land stays gentle (rolling hills, not mountains).
    #[test]
    fn some_banks_are_steep_enough_for_the_scars() {
        let l = land();
        let (mut steep, mut gentle, mut all, mut max) = (0u32, 0u32, 0u32, 0.0f32);
        for j in 0..80 {
            for i in 0..80 {
                let (x, z) = (-190.0 + i as f32 * 4.8, -190.0 + j as f32 * 4.8);
                let s = slope_deg(&l, x, z);
                max = max.max(s);
                all += 1;
                steep += u32::from(s >= 30.0);
                gentle += u32::from(s <= 20.0);
            }
        }
        println!("max slope {max:.1}, over 30: {:.3}, under 20: {:.3}", steep as f32 / all as f32, gentle as f32 / all as f32);
        assert!(steep > 0 && gentle as f32 > 0.6 * all as f32);
    }
}
