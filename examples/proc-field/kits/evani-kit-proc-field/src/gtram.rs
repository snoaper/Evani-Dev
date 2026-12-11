// evani-block slot: mountain 15300
// evani-block feature: gtram
// The Gothic tram tracks' scene (feature `gtram`, Evani.commons column 153,
// Gothic Hand-Drawn): in the mountains scene's slot (its modules).

//! Tram tracks in Gothic Hand-Drawn, built from their blocks (feature
//! `gtram`, Evani.commons column 153, round 1, 2026-12-07): the procedural
//! library's tram tracks (`roads-tram-tracks`: four grooved rails, their
//! seal, covers, fallen leaves and puddles) set into a city street, as the
//! reference shows it from a standing player's eye (1.7 m) between the two
//! tracks, tilted down six degrees through a sixty-degree lens, under an
//! overcast midday.
//!
//! The rails are the asset's own output; the street and everything along it
//! is a linked block in its folded Gothic version
//! (catalog/procedural/blocks.json `needs["roads-tram-tracks"]`), never
//! drawn here, each laid on the tracks' own line
//! ([`tram::Line`]): the cobblestone road and the pavements in straight
//! lengths, each turned a little from the last (their own `width`, `length`
//! and `camber` params set to the street's), the right pavement the same
//! block turned half round; apartment buildings, townhouses and shops along
//! the left; the overhead line's spans across the street; electricity
//! poles, streetlights, bollards, drain grates in the gutters, tree grates
//! and oak trees, a balcony, flower beds and vines by the near front; the
//! fences as the right-hand balustrade and the walls beyond it; the cloud
//! layers, dynamic sky dome, distance fog and rain as parts in their Gothic
//! recipes. A block this build lacks is logged as an error, never drawn as
//! a stand-in.
//!
//! `kit.proc_field.gtram_view`: 0 the reference's view, 1 down onto the
//! nearest rails and setts, 2 low along a rail, 3 the street from above.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::compose::Options;
use evani_procedural::{ProcScene, Registry};
use evani_procedural_lib::evani_material_proc as mp;
use evani_procedural_lib::tram_tracks_gothic as tram;
use evani_procedural_lib::{linked, rain_gothic, skydome};
use evani_render::{MeshId, MeshInstance, RenderWorld};

const KEY: &str = "roads-tram-tracks";
const ROAD: &str = "roads-cobblestone-roads";
const PAVE: &str = "roads-pavements";
const SKY: &str = "sky-dynamic-sky-dome";
const CLOUDS: &str = "sky-cloud-layers";
const STYLE: &str = "WK16";
const SEED: u32 = 1;
/// The reference's frame (1672 x 941) and its camera.
const ASPECT: f32 = 1672.0 / 941.0;
const HFOV: f32 = 60.0;
const PITCH: f32 = 6.0;
/// The street's blocks, set to the tracks' street: the road as wide as the
/// carriageway and a length and a tuck long ([`TUCK`]), in setts between the
/// reference's small ones and the block's own (smaller, the block's worn
/// rims and joints take over the tops), a little cleaner and lighter than
/// the block's open road; the pavements as wide as the street's, in its flagstones,
/// each a length long and lapping the next round the bend.
const BLOCK_SET: [(&str, f32); 12] = [
    ("procedural.roads.cobblestone_roads.width", tram::WIDTH),
    ("procedural.roads.cobblestone_roads.length", ROAD_LEN + 0.06),
    ("procedural.roads.cobblestone_roads.camber", tram::CAMBER),
    ("procedural.roads.cobblestone_roads.cobble", 0.38),
    ("procedural.roads.cobblestone_roads.joint", 0.012),
    ("procedural.roads.cobblestone_roads.tone", 0.9),
    ("procedural.roads.cobblestone_roads.grit", 0.5),
    ("procedural.roads.cobblestone_roads.wear", 0.7),
    ("procedural.roads.pavements.width", tram::PAVEMENT),
    ("procedural.roads.pavements.length", tram::LENGTH + 0.75),
    ("procedural.roads.pavements.slab", 0.6),
    ("procedural.roads.pavements.walk", 1.6),
];
/// The cobblestone road block draws its setts in full at its near end and
/// plainer with distance, down to its painted far ground, as a walker sees
/// one road. So the first block's near end lies just ahead of the player
/// ([`START`] metres along the line) and it runs on straight under the bend's
/// first lengths; round the bend each further length is its own block, with
/// all of its real setts (made to be seen from close by) tucked under the
/// far end of the blocks before it, and only its painted far ground shows:
/// the street reads as one road running away. [`TUCK`] is how much of a block
/// is tucked under (m), [`DROP`] how far under the block above it lies there
/// (the block falls that much over a length towards its near end, and no
/// more adds up) and [`UNDER`] how far the bend's blocks lie under the first.
const START: f32 = 2.9;
const TUCK: f32 = 24.0;
const ROAD_LEN: f32 = tram::LENGTH + TUCK;
const DROP: f32 = 0.022;
const UNDER: f32 = 0.006;
/// How many lengths the pavements are laid for (the far street is in haze).
const PAVED: usize = 15;
/// The distance fog and the overcast deck, set after their Gothic recipes,
/// and the rain: the last thin drizzle of a shower over a damp street (the
/// reference's overcast midday shows no streaks, only the wet's dull sheen).
const AIR: [(&str, f32); 10] = [
    ("procedural.sky.distance_fog.start", 18.0),
    ("procedural.sky.distance_fog.visibility", 500.0),
    ("procedural.sky.distance_fog.height", 120.0),
    ("procedural.sky.cloud_layers.cover", 1.0),
    ("procedural.rain.strength", 0.07),
    ("procedural.rain.far_strength", 0.06),
    ("procedural.rain.veil", 0.1),
    ("procedural.rain.sheen", 0.15),
    ("procedural.rain.darken", 0.0),
    ("procedural.rain.flecks", 0.1),
];
const CLOUD_SCALE: f32 = 75.0;

/// The street's half width and where things stand across it (m from the
/// line; left negative): the kerb line, the pavements' outer edge.
const HALF: f32 = tram::WIDTH * 0.5;
const EDGE: f32 = HALF + tram::PAVEMENT;
/// The pavement slabs' height (the pavement block's own top, raised).
const WALK_Y: f32 = tram::PAVEMENT_UP + 0.1;
/// How far the town's ground runs behind the left-hand fronts (m).
const BEHIND: f32 = 90.0;

/// Where the player stands across the street (m right of its line): between
/// the two tracks, nearer the right-hand one, as the reference's rails show.
const STAND: f32 = 0.25;

/// The copies along the street: block, distance along the line (m), offset
/// across it (m), turn off the line's heading (degrees; 90: its front to the
/// right of the line, -90: to the left), scale and height.
const COPIES: &[(&str, f32, f32, f32, f32, f32)] = &[
    // The fronts along the left pavement, standing on its paving.
    ("buildings-apartment-buildings", 13.0, -(EDGE + 8.1), 90.0, 1.0, WALK_Y - 0.03),
    ("buildings-townhouses", 40.0, -(EDGE + 3.4), 90.0, 1.0, WALK_Y - 0.03),
    ("buildings-townhouses", 52.0, -(EDGE + 3.4), 90.0, 1.0, WALK_Y - 0.03),
    ("buildings-shops", 66.0, -(EDGE + 5.5), 90.0, 1.0, WALK_Y - 0.03),
    ("buildings-apartment-buildings", 94.0, -(EDGE + 8.1), 90.0, 1.0, WALK_Y - 0.03),
    ("buildings-townhouses", 117.0, -(EDGE + 3.4), 90.0, 1.0, WALK_Y - 0.03),
    ("buildings-shops", 131.0, -(EDGE + 5.5), 90.0, 1.0, WALK_Y - 0.03),
    ("buildings-apartment-buildings", 154.0, -(EDGE + 8.1), 90.0, 1.0, WALK_Y - 0.03),
    ("architecture-balconies", 46.0, -(EDGE + 0.5), 90.0, 1.0, WALK_Y),
    // The overhead line: a span across the street every twenty-two metres,
    // its pillars on the two pavements.
    ("city-overhead-line-wires", 12.0, 0.0, 0.0, 0.66, WALK_Y),
    ("city-overhead-line-wires", 34.0, 0.0, 0.0, 0.66, WALK_Y),
    ("city-overhead-line-wires", 56.0, 0.0, 0.0, 0.66, WALK_Y),
    ("city-overhead-line-wires", 78.0, 0.0, 0.0, 0.66, WALK_Y),
    ("city-overhead-line-wires", 100.0, 0.0, 0.0, 0.66, WALK_Y),
    ("city-overhead-line-wires", 122.0, 0.0, 0.0, 0.66, WALK_Y),
    ("city-electricity-poles", 84.0, -(EDGE - 0.6), 90.0, 0.95, WALK_Y),
    ("city-electricity-poles", 141.0, -(EDGE - 0.6), 90.0, 0.95, WALK_Y),
    // Lamps along the balustrade, and one on the left kerb.
    ("city-streetlights", 23.0, EDGE - 0.9, 0.0, 1.0, WALK_Y),
    ("city-streetlights", 45.0, EDGE - 0.9, 0.0, 1.0, WALK_Y),
    ("city-streetlights", 67.0, EDGE - 0.9, 0.0, 1.0, WALK_Y),
    ("city-streetlights", 89.0, EDGE - 0.9, 0.0, 1.0, WALK_Y),
    ("city-streetlights", 111.0, EDGE - 0.9, 0.0, 1.0, WALK_Y),
    ("city-streetlights", 58.5, -(HALF + 0.7), 0.0, 1.0, WALK_Y),
    ("city-bollards", 12.5, -(HALF + 0.45), 90.0, 1.0, WALK_Y),
    ("city-bollards", 24.5, -(HALF + 0.45), 90.0, 1.0, WALK_Y),
    ("city-bollards", 36.0, -(HALF + 0.45), 90.0, 1.0, WALK_Y),
    // Drain grates in both gutters (their tops flush with the setts).
    ("city-drainage-grates", 5.4, -(HALF - 0.42), 90.0, 0.4, GRATE_Y),
    ("city-drainage-grates", 5.1, HALF - 0.42, 90.0, 0.4, GRATE_Y),
    ("city-drainage-grates", 36.0, -(HALF - 0.42), 90.0, 0.4, GRATE_Y),
    ("city-drainage-grates", 39.0, HALF - 0.42, 90.0, 0.4, GRATE_Y),
    // Trees in their grates, in the gaps between the fronts.
    ("city-tree-grates", 30.7, -(EDGE + 2.6), 0.0, 1.0, WALK_Y - 0.11),
    ("trees-oak-trees", 30.7, -(EDGE + 2.6), 40.0, 0.4, WALK_Y - 0.1),
    ("city-tree-grates", 76.0, -(EDGE + 2.6), 0.0, 1.0, WALK_Y - 0.11),
    ("trees-oak-trees", 76.0, -(EDGE + 2.6), 200.0, 0.4, WALK_Y - 0.1),
    // The planters and the ivy by the near front.
    ("vegetation-flower-beds", 6.4, -(EDGE - 0.85), 90.0, 1.0, WALK_Y),
    ("vegetation-flower-beds", 19.6, -(EDGE - 0.85), 90.0, 1.0, WALK_Y),
    ("vegetation-vines", 3.4, -(EDGE - 0.3), 90.0, 1.3, WALK_Y),
    ("vegetation-vines", 9.6, -(EDGE - 0.3), 90.0, 1.3, WALK_Y),
    ("vegetation-vines", 22.6, -(EDGE - 0.3), 90.0, 1.2, WALK_Y),
];
/// A drain grate's height: its top level with the setts in the gutter.
const GRATE_Y: f32 = 0.09;
/// The balustrade: the fences' bays end to end along the right pavement's
/// outer edge (a bay is 6.06 m), and the walls further on.
const FENCE_BAYS: usize = 16;
const FENCE_BAY: f32 = 6.06;
const WALL_BAYS: usize = 7;
const WALL_BAY: f32 = 8.12;

#[derive(Debug, Clone, Copy)]
pub struct GTram {
    view: F32Param,
    pitch: F32Param,
    yaw: F32Param,
    exposure: F32Param,
    light: F32Param,
    ink: F32Param,
    line: F32Param,
    sky: F32Param,
    crease: F32Param,
    depth: F32Param,
    colour: F32Param,
    wait: u32,
    placed: bool,
    lit_for: [f32; 10],
    again: u32,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(&format!("kit.proc_field.gtram_{name}"), v).range(lo, hi).describe(what);
    let view = kit.param_f32(p("view", 0.0, 0.0, 3.0, "0 the reference's view (the player's eye between the tracks), 1 down onto the nearest rails and setts, 2 low along a rail, 3 the street from above").step(1.0))?;
    let pitch = kit.param_f32(p("pitch", PITCH, -30.0, 60.0, "How far the player looks down (degrees; 6: the horizon on the upper third)"))?;
    let yaw = kit.param_f32(p("yaw", -9.0, -60.0, 60.0, "The player's heading off the street's (degrees; positive: to the right)"))?;
    let exposure = kit.param_f32(p("exposure", 1.5, 0.05, 4.0, "The picture's exposure"))?;
    let light = kit.param_f32(p("light", 1.5, 0.0, 6.0, "The sun's strength behind the overcast"))?;
    let ink = kit.param_f32(p("ink", 0.8, 0.0, 1.0, "How dark the ink outlines are"))?;
    let line = kit.param_f32(p("line", 1.2, 0.0, 4.0, "The ink outline's width (px)"))?;
    let sky = kit.param_f32(p("sky", 2.0, 0.0, 4.0, "The overcast sky's even light"))?;
    let crease = kit.param_f32(p("crease", 0.8, 0.0, 3.0, "How readily the ink draws a crease between two faces"))?;
    let depth = kit.param_f32(p("depth", 2.0, 0.0, 20.0, "How readily the ink draws a step in depth"))?;
    let colour = kit.param_f32(p("colour", 0.65, 0.0, 1.5, "How much colour the picture keeps (1: as painted)"))?;
    // The dynamic sky dome block, as a game installs it: the sky alone,
    // started with the dome's folded Gothic recipe.
    let mut pw = mp::ProcWorld::sky_only().map_err(|e| PluginError(format!("gtram: the sky dome: {e}")))?;
    pw.sky = skydome::gothic();
    {
        let mut reg = kit.world.res_mut::<ParamRegistry>();
        pw.register_params(&mut reg).map_err(|e| PluginError(format!("gtram: the sky dome: {e}")))?;
    }
    kit.resource(pw);
    kit.system(mp::system());
    kit.resource(evani_procedural_lib::composition());
    kit.resource(GTram { view, pitch, yaw, exposure, light, ink, line, sky, crease, depth, colour, wait: 3, placed: false, lit_for: [f32::NAN; 10], again: 0 });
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
/// from -z towards +x), `hfov` degrees across the reference's frame.
fn look(eye: [f32; 3], yaw: f32, pitch: f32, hfov: f32) -> CameraPose {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    let d = [y.sin() * p.cos(), -p.sin(), -y.cos() * p.cos()];
    let fov_y = 2.0 * ((hfov.to_radians() * 0.5).tan() / ASPECT).atan();
    CameraPose { eye, target: [eye[0] + d[0] * 100.0, eye[1] + d[1] * 100.0, eye[2] + d[2] * 100.0], up: [0.0, 1.0, 0.0], fov_y_deg: fov_y.to_degrees() }
}

/// The player's eye: between the tracks, a little in from the near end.
fn eye() -> [f32; 3] {
    let (p, _) = tram::Line::standard().at(0.6, STAND);
    [p[0], tram::ground(STAND, HALF, tram::CAMBER) + 1.7, p[1]]
}

/// Every placement of the street: (block, where, yaw, scale, how steeply it
/// rises along its heading).
pub fn layout() -> Vec<(&'static str, [f32; 3], f32, f32, f32)> {
    let line = tram::Line::standard();
    let mut out = Vec::new();
    let (quarter, half_turn) = (std::f32::consts::FRAC_PI_2, std::f32::consts::PI);
    let straight = (tram::STRAIGHT as usize).min(line.headings.len());
    // The first road block, its near end just ahead of the player (the full
    // setts in the picture's foreground), and a second behind it under the
    // player's feet, near end to near end.
    let s0 = START;
    let a = [0.0, tram::LENGTH * 0.5 - (s0 + 0.5 * ROAD_LEN)];
    out.push((ROAD, [a[0], 0.0, a[1]], 0.0, 1.0, 0.0));
    let b = [0.0, tram::LENGTH * 0.5 - (s0 - 0.5 * ROAD_LEN)];
    out.push((ROAD, [b[0], -0.002, b[1]], half_turn, 1.0, 0.0));
    // Round the bend, a block a length: its near end tucked under the block
    // before it, falling `DROP` a length towards that end.
    let grade = DROP / tram::LENGTH;
    for i in straight..line.headings.len() {
        let (Some(j), Some(h)) = (line.joints.get(i), line.headings.get(i)) else { continue };
        let d = 0.5 * (tram::LENGTH - TUCK);
        out.push((ROAD, [j[0] + h.sin() * d, -UNDER - grade * (tram::LENGTH - d), j[1] - h.cos() * d], -h, 1.0, grade));
    }
    for i in 0..line.headings.len().min(PAVED) {
        let Some((c, h)) = line.length_at(i) else { continue };
        let off = HALF + tram::PAVEMENT * 0.5;
        let lift = tram::PAVEMENT_UP - 0.002 * (i % 2) as f32;
        out.push((PAVE, [c[0] - h.cos() * off, lift, c[1] - h.sin() * off], -h, 1.0, 0.0));
        out.push((PAVE, [c[0] + h.cos() * off, lift, c[1] + h.sin() * off], -h + half_turn, 1.0, 0.0));
        // The paving the fronts stand on: a second row behind the left
        // pavement, turned half round (its kerb under the fronts).
        let back = off + tram::PAVEMENT;
        out.push((PAVE, [c[0] - h.cos() * back, lift - 0.004, c[1] - h.sin() * back], -h + half_turn, 1.0, 0.0));
    }
    for &(block, s, across, turn, scale, y) in COPIES {
        let (p, h) = line.at(s, across);
        out.push((block, [p[0], y, p[1]], -h + turn.to_radians(), scale, 0.0));
    }
    for k in 0..FENCE_BAYS {
        let (p, h) = line.at(FENCE_BAY * (k as f32 + 0.5), EDGE - 0.3);
        out.push(("architecture-fences", [p[0], WALK_Y - 0.02, p[1]], -h - quarter, 1.0, 0.0));
    }
    for k in 0..WALL_BAYS {
        let (p, h) = line.at(FENCE_BAY * FENCE_BAYS as f32 + WALL_BAY * (k as f32 + 0.5), EDGE - 0.3);
        out.push(("architecture-walls", [p[0], WALK_Y - 0.02, p[1]], -h - quarter, 1.0, 0.0));
    }
    out
}

fn place(world: &mut World) {
    let mut problems: Vec<String> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let a = {
        let (Some(r), Some(reg)) = (world.try_res::<Registry>(), world.try_res::<ParamRegistry>()) else { return };
        let Some(g) = r.generate(&reg, KEY, STYLE) else { return };
        linked::assemble(&r, &reg, KEY, g.output, STYLE, &Options { seed: SEED, max_instances: 0, ..Options::default() })
    };
    for m in &a.missing {
        // The scene lays the copies itself (COPIES); a link the engine
        // cannot blend yet is said, never stood in for.
        if m.starts_with("scatter LOD") || m.contains("no shader layer draws it yet") || m.starts_with("the condition shader") {
            notes.push(m.clone());
        } else {
            problems.push(m.clone());
        }
    }
    let mut placements = layout();
    {
        let has = |b: &str| world.try_res::<Registry>().is_some_and(|r| r.get(b).is_some());
        for b in placements.iter().map(|p| p.0).collect::<std::collections::BTreeSet<_>>() {
            if !has(b) {
                problems.push(format!("{b}: not compiled into this build, so it isn't laid"));
            }
        }
        placements.retain(|p| has(p.0));
    }
    {
        let mut reg = world.res_mut::<ParamRegistry>();
        problems.extend(linked::apply_recipes(&mut reg, &a, STYLE));
        for (n, x) in AIR {
            set(&mut reg, n, ParamValue::F32(x));
        }
    }
    if let Some(mut log) = world.try_res_mut::<evani_core::overlay::ErrorLog>() {
        for line in &problems {
            log.error(format!("Gothic tram tracks' blocks: {line}"));
        }
        for line in &notes {
            log.note(format!("Gothic tram tracks' blocks: {line}"));
        }
    }
    // The rain falls on the street: no standing water of its own to ring.
    world.insert_resource(rain_gothic::RainWater { sheets: Vec::new() });
    let e = eye();
    if let Some(mut s) = world.try_res_mut::<ProcScene>() {
        s.clear();
        s.style = STYLE.to_string();
        s.place(KEY, [0.0; 3]);
        for p in &a.parts {
            match *p {
                CLOUDS => {
                    let k = s.place(p, [e[0], 0.0, e[2]]);
                    if let Some(c) = s.placements.get_mut(k) {
                        c.scale = CLOUD_SCALE;
                    }
                }
                // Laid along the line below, or (the kerbs) by the pavement block itself.
                ROAD | PAVE | "roads-road-kerbs" | "architecture-fences" | "architecture-walls" | "architecture-balconies" => {}
                _ => {
                    s.place(p, e);
                }
            }
        }
        for (f, at, yaw, scale, grade) in &placements {
            let k = s.place(f, *at);
            if let Some(p) = s.placements.get_mut(k) {
                p.yaw = *yaw;
                p.scale = *scale;
                if *grade != 0.0 {
                    // Rising along its heading (the heading is minus the yaw).
                    let n = [grade * yaw.sin(), 1.0, grade * yaw.cos()];
                    let l = (n[0] * n[0] + 1.0 + n[2] * n[2]).sqrt();
                    p.normal = [n[0] / l, 1.0 / l, n[2] / l];
                }
            }
        }
    }
}

/// Overcast midday in Gothic Hand-Drawn (the Gothic rain scene's light): a
/// weak cold light from high up, a broad even blue-grey fill, slate shadows
/// barely there, ink outlines on every edge the depth shows.
fn overcast(reg: &mut ParamRegistry, [light, exposure, ink, line, sky, crease, depth, colour]: [f32; 8]) {
    let (e, a) = (64.0f32.to_radians(), (-35.0f32).to_radians());
    set(reg, "aq.enabled", ParamValue::Bool(false));
    set(reg, "render.light.direction", ParamValue::Vec3([e.cos() * a.sin(), e.sin(), -e.cos() * a.cos()]));
    set(reg, "render.light.color", ParamValue::Color([0.86, 0.9, 0.98]));
    set(reg, "render.light.intensity", ParamValue::F32(light));
    set(reg, "render.ambient", ParamValue::Color([0.92 * sky, 0.965 * sky, 1.08 * sky]));
    set(reg, "render.shadow_tint", ParamValue::Color([0.7, 0.75, 0.86]));
    set(reg, "render.shadow_tint_strength", ParamValue::F32(0.35));
    set(reg, "render.sky.studio", ParamValue::F32(0.0));
    set(reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
    set(reg, "sky.follow_light", ParamValue::Bool(true));
    set(reg, "sky.open_below", ParamValue::Bool(false));
    set(reg, "render.ibl.strength", ParamValue::F32(0.15));
    set(reg, "render.ibl.specular", ParamValue::F32(0.0));
    set(reg, "render.saturation", ParamValue::F32(colour));
    set(reg, "render.exposure", ParamValue::F32(exposure));
    set(reg, "render.ao.strength", ParamValue::F32(0.45));
    set(reg, "render.ao.radius", ParamValue::F32(0.05));
    set(reg, "fx.shadows.strength", ParamValue::F32(0.45));
    set(reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.0));
    set(reg, "look.stylizedpbr.spec", ParamValue::F32(0.06));
    set(reg, "look.stylizedpbr.wrap", ParamValue::F32(0.35));
    set(reg, "look.stylizedpbr.fill", ParamValue::F32(0.15));
    set(reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
    set(reg, "look.stylizedpbr.haze_near", ParamValue::F32(20_000.0));
    set(reg, "look.stylizedpbr.haze_far", ParamValue::F32(120_000.0));
    set(reg, "render.clear_color", ParamValue::Color([0.3, 0.32, 0.36]));
    set(reg, "render.camera.near", ParamValue::F32(0.1));
    set(reg, "render.camera.far", ParamValue::F32(60_000.0));
    set(reg, "fx.shadows.distance", ParamValue::F32(120.0));
    set(reg, "fx.outline.enabled", ParamValue::Bool(ink > 0.0));
    set(reg, "fx.outline.thickness", ParamValue::F32(line));
    set(reg, "fx.outline.strength", ParamValue::F32(ink));
    set(reg, "fx.outline.crease", ParamValue::F32(crease));
    set(reg, "fx.outline.depth_sensitivity", ParamValue::F32(depth));
    set(reg, "fx.outline.color", ParamValue::Color([0.03, 0.033, 0.046]));
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<GTram>();
    let (view, pitch, yaw, lights) = {
        let reg = world.res::<ParamRegistry>();
        (reg.f32(g.view).round().clamp(0.0, 3.0), reg.f32(g.pitch), reg.f32(g.yaw), [g.light, g.exposure, g.ink, g.line, g.sky, g.crease, g.depth, g.colour].map(|p| reg.f32(p)))
    };
    if !g.placed {
        if g.wait == 3 {
            let mut reg = world.res_mut::<ParamRegistry>();
            let _ = evani_procedural::studio::apply(&mut reg);
            for (n, v) in BLOCK_SET {
                set(&mut reg, n, ParamValue::F32(v));
            }
            drop(reg);
            if let Some(mut s) = world.try_res_mut::<ProcScene>() {
                s.clear();
                s.style = STYLE.to_string();
            }
        }
        if g.wait > 0 {
            g.wait -= 1;
        } else {
            place(world);
            g.placed = true;
        }
    }
    let tier = world.try_res::<Tiers>().map_or(0.0, |t| t.active_index() as f32);
    let lit = [view, tier, lights[0], lights[1], lights[2], lights[3], lights[4], lights[5], lights[6], lights[7]];
    if lit != g.lit_for {
        g.again = 4;
        g.lit_for = lit;
    }
    if g.again > 0 {
        g.again -= 1;
        let mut reg = world.res_mut::<ParamRegistry>();
        overcast(&mut reg, lights);
    }
    *world.res_mut::<GTram>() = g;
    let e = eye();
    let cam = match view as u32 {
        1 => look([e[0] + 0.25, e[1], e[2] - 4.6], 0.0, 52.0, 46.0),
        2 => look([e[0] + 0.1, e[1] - 1.25, e[2] - 3.4], 2.0, 9.0, 40.0),
        3 => look([e[0] - 1.0, e[1] + 13.0, e[2] + 10.0], 4.0, 30.0, 62.0),
        _ => look(e, yaw, pitch, HFOV),
    };
    // The sky dome round the camera, as a game keeps its sky.
    if let Some(mut sc) = world.try_res_mut::<ProcScene>()
        && let Some(p) = sc.placements.iter_mut().find(|p| p.feature == SKY)
        && p.position != cam.eye
    {
        p.position = cam.eye;
    }
    let ground = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // The town's ground behind the left-hand fronts, a strip a length.
    let line = tram::Line::standard();
    for i in 0..line.headings.len() {
        let Some((c, h)) = line.length_at(i) else { continue };
        let off = EDGE + 0.5 * BEHIND;
        let mut t = MeshInstance::new(MeshId::PLANE, [c[0] - h.cos() * off, WALK_Y - 0.07 - 0.002 * (i % 2) as f32, c[1] - h.sin() * off]);
        t.rotation = [0.0, (-0.5 * h).sin(), 0.0, (-0.5 * h).cos()];
        t.scale = [BEHIND, 1.0, tram::LENGTH + 7.0];
        t.material = ground;
        t.color = [0.05, 0.055, 0.065, 1.0];
        rw.draw_mesh(t);
    }
    // Far below the street: the valley's floor under the haze.
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -40.0, 0.0]);
    f.scale = [120_000.0, 1.0, 120_000.0];
    f.material = ground;
    f.color = [0.06, 0.065, 0.075, 1.0];
    rw.draw_mesh(f);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The street is laid from its blocks on the tracks' own line: a road
    /// and two pavements a length, every copy's block one of the tracks'
    /// links, and the player stands between the tracks.
    #[test]
    fn the_street_is_laid_from_the_tracks_blocks() {
        let laid = layout();
        let n = |b: &str| laid.iter().filter(|p| p.0 == b).count();
        assert_eq!(n(ROAD), (tram::LENGTHS - tram::STRAIGHT) as usize + 2);
        assert_eq!(n(PAVE), 3 * PAVED);
        let links: Vec<&str> = evani_procedural_lib::blocks_table::GRAPH.edges(KEY).iter().map(|e| e.block).collect();
        for p in &laid {
            assert!(links.contains(&p.0), "{} is no block of the tram tracks", p.0);
        }
        let e = eye();
        assert!((e[0] - STAND).abs() < 0.01 && e[1] > 1.8 && e[1] < 2.1, "{e:?}");
    }
}
