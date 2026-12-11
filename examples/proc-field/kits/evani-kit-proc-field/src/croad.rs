// evani-block slot: mountain 15000
// evani-block feature: croad
// The concrete road's scene (feature `croad`, Evani.commons column 150,
// Gothic Hand-Drawn): in the mountains scene's slot (its modules).

//! Concrete roads in Gothic Hand-Drawn, built from their blocks (feature
//! `croad`, Evani.commons column 150, round 5, 2026-12-08): the procedural
//! library's concrete road (`roads-concrete-roads`: its slabs, joints,
//! cracks, gutters, puddles, fallen leaves, verge banks and the kerb block's
//! own kerb run) as its reference shows it from a standing player's eye
//! (1.7 m) on the road's middle, tilted down six degrees through a
//! sixty-degree lens, under an overcast midday.
//!
//! The road is the asset's own output; everything that grows or stands
//! beside it and everything beyond it is a linked block in its folded Gothic
//! version (catalog/procedural/blocks.json `needs["roads-concrete-roads"]`),
//! never drawn here, each laid on the road's own line
//! ([`road::Line`], [`road::verge_height`]): the drain grates in the
//! gutters; the long grass on the verges (evani-grass's meadow on the
//! banks' own heights) and the short grass on the hills beyond; bluebells,
//! brambles, ivy and boulders by the kerbs; the big oak over the left bank,
//! the ruined arches, the capped pier and the low wall along it; the shrine
//! and the arched wall on the right; cypresses along the road and out on the
//! hills; the rolling hills as the land the road rides over, the cliffs far
//! to the right with the castle on them, the waterfall under it and the
//! bridges as viaducts across the valley; the ground mist in the valley, the
//! cloud heaps, the cloud layers' overcast deck, the dynamic sky dome, the
//! distance fog and a last thin rain as parts in their Gothic recipes. A
//! block this build lacks is logged as an error, never drawn as a stand-in.
//!
//! `kit.proc_field.croad_view`: 0 the reference's view, 1 down onto the
//! slabs at the player's feet, 2 low along the left gutter, kerb and verge,
//! 3 the far heights through a long lens (the castle on its cliffs, the
//! waterfall under it, the viaducts).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::compose::{Composition, Edge, Graph, Join, Kind as Link, Node, Options};
use evani_procedural::{ProcScene, Registry};
use evani_procedural_lib::cliffs_gothic::Cliff;
use evani_procedural_lib::concrete_road as road;
use evani_procedural_lib::evani_grass::{Grass, Kind, Patch};
use evani_procedural_lib::evani_material_proc as mp;
use evani_procedural_lib::terrain::Hills;
use evani_procedural_lib::{hills_gothic, linked, mist, rain_gothic, skydome};
use evani_render::{MeshId, MeshInstance, RenderWorld};

const KEY: &str = "roads-concrete-roads";
const HILLS: &str = "terrain-rolling-hills";
const CLIFFS: &str = "terrain-cliffs";
const SCREE: &str = "rocks-scree-slopes";
const CASTLE: &str = "buildings-castles";
const FALLS: &str = "water-waterfalls";
const BRIDGE: &str = "roads-bridges";
const SKY: &str = "sky-dynamic-sky-dome";
const DECK: &str = "sky-cloud-layers";
const HEAPS: &str = "sky-volumetric-looking-clouds";
const MIST: &str = "sky-ground-mist";
const WALL: &str = "architecture-walls";
const ARCH: &str = "architecture-ruined-arches";
const PIER: &str = "architecture-columns";
const SHRINE: &str = "architecture-wayside-shrines";
const GRATE: &str = "city-drainage-grates";
const BELLS: &str = "vegetation-wildflowers";
const BRAMBLE: &str = "vegetation-bushes";
const IVY: &str = "vegetation-vines";
const ROCKS: &str = "rocks-large-boulders";
const OAK: &str = "trees-oak-trees";
const CYPRESS: &str = "trees-cypress-trees";
const STYLE: &str = "WK16";
const SEED: u32 = 1;
/// The reference's frame (1672 x 941) and its camera.
const ASPECT: f32 = 1672.0 / 941.0;
const HFOV: f32 = 60.0;
const PITCH: f32 = 6.0;
/// Where the player stands: this far along the road (m) and across it (m to
/// the right of its middle joint).
const STAND: [f32; 2] = [1.4, -0.06];
/// The kerb's back, from the road's middle (m): where the verges begin.
const EDGE: f32 = road::WIDTH * 0.5 + road::GUTTER + road::KERB;
/// How far out the road's own verge land reaches from the kerb's back (m).
const REACH: f32 = 3.0 * road::VERGE;

/// The linked blocks' own params, set to this road's roadside: the low
/// coursed wall and arched parapet (the walls block at its lowest), one
/// capped pier (the columns block's single column, short), the ruined arches
/// a little under their default, boulders a walker's height, the bluebells
/// as low as a verge's, less of them in the ivy and brambles, slim cypresses,
/// long viaducts, and the hills at a walker's scale (the Gothic rolling
/// hills' own scene's values).
const BLOCK_SET: [(&str, f32); 25] = [
    ("procedural.architecture.walls.height", 1.5),
    ("procedural.architecture.walls.length", 8.0),
    ("procedural.architecture.walls.thickness", 0.4),
    ("procedural.architecture.walls.bays", 4.0),
    ("procedural.architecture.columns.count", 1.0),
    ("procedural.architecture.columns.height", 2.6),
    ("procedural.architecture.ruined_arches.height", 3.4),
    ("procedural.architecture.ruined_arches.span", 2.4),
    ("procedural.rocks.large_boulders.size", 1.5),
    ("procedural.rocks.large_boulders.veins", 0.3),
    ("procedural.vegetation.wildflowers.growth", 0.55),
    ("procedural.vegetation.vines.bells", 2.0),
    ("procedural.vegetation.bushes.bells", 3.0),
    ("procedural.vegetation.bushes.height", 1.3),
    ("procedural.trees.cypress_trees.width", 2.6),
    ("procedural.roads.bridges.arches", 7.0),
    ("procedural.terrain.rolling_hills.size", 400.0),
    ("procedural.terrain.rolling_hills.height", 40.0),
    ("procedural.terrain.rolling_hills.feature_size", 160.0),
    ("procedural.terrain.rolling_hills.roughness", 0.4),
    ("procedural.terrain.rolling_hills.octaves", 5.0),
    ("procedural.terrain.rolling_hills.resolution", 160.0),
    ("procedural.terrain.rolling_hills.edge", 0.0),
    ("procedural.terrain.rolling_hills.outcrops", 0.0),
    ("procedural.terrain.rolling_hills.horizon", 9000.0),
];
/// The air, set after the blocks' Gothic recipes: the distance fog clear
/// along the road and closing over the far hills; the overcast deck; the
/// valley's mist as a deep layer under the road's level, no pen of its own;
/// the last thin drizzle of a shower (the reference's overcast midday shows
/// no streaks, only the wet's dull sheen).
const AIR: [(&str, f32); 19] = [
    ("procedural.sky.distance_fog.start", 60.0),
    ("procedural.sky.distance_fog.visibility", 1500.0),
    ("procedural.sky.distance_fog.height", 120.0),
    ("procedural.sky.cloud_layers.cover", 1.0),
    ("procedural.sky.ground_mist.puffs", 0.0),
    ("procedural.sky.ground_mist.density", 0.012),
    ("procedural.sky.ground_mist.top", 14.0),
    ("procedural.sky.ground_mist.near_top", 6.0),
    ("procedural.sky.ground_mist.clear", 60.0),
    ("procedural.ground_mist.swirl", 0.0),
    ("procedural.ground_mist.ink", 0.0),
    ("procedural.ground_mist.hatch", 0.0),
    ("procedural.ground_mist.size", 40.0),
    ("procedural.rain.strength", 0.05),
    ("procedural.rain.far_strength", 0.05),
    ("procedural.rain.veil", 0.08),
    ("procedural.rain.sheen", 0.1),
    ("procedural.rain.darken", 0.0),
    ("procedural.rain.flecks", 0.08),
];
const DECK_SCALE: f32 = 75.0;
/// The kinds of block `kit.proc_field.croad_hide` leaves out, one at a time
/// (1: the first).
const HIDE: [&str; 16] = [CASTLE, FALLS, BRIDGE, HEAPS, DECK, MIST, CYPRESS, OAK, WALL, GRATE, PIER, IVY, BRAMBLE, BELLS, ROCKS, ARCH];
/// How thick the long grass stands on the verges (the meadow's own density
/// is 1): tufts with the bank's ground, the boulders and the flowers showing
/// between them, as the reference's verges.
const GRASS: f32 = 0.45;

/// The copies beside the road: block, distance along the line (m), offset
/// across it (m; negative: left), turn off facing the line's right (degrees:
/// 0 faces the road from the left verge, 180 from the right, -90 back down
/// the road at the player) and scale. Each stands on the verge's own ground
/// there, or on the hills' beyond it.
const COPIES: &[(&str, f32, f32, f32, f32)] = &[
    // The big oak on the left bank, its crown over the road.
    (OAK, 13.5, -8.4, 20.0, 0.62),
    // Boulders by the left kerb and up the bank, ivy and bluebells at their feet.
    // (Each within the reference's sixty-degree frame: a thing 4.5 m to the
    // side shows from 8 m ahead of the player on.)
    (ROCKS, 10.8, -5.4, 40.0, 0.9),
    (ROCKS, 14.9, -5.7, 200.0, 1.0),
    (ROCKS, 19.6, -5.5, 110.0, 0.85),
    (ROCKS, 25.0, -6.8, 160.0, 1.0),
    (IVY, 9.9, -4.5, 10.0, 1.0),
    (IVY, 13.0, -5.5, -20.0, 1.0),
    (IVY, 16.4, -4.6, 15.0, 0.9),
    (BELLS, 8.1, -3.95, 0.0, 0.9),
    (BELLS, 10.3, -3.9, 70.0, 1.0),
    (BELLS, 12.5, -3.95, 140.0, 0.9),
    (BELLS, 15.2, -4.05, 210.0, 1.0),
    (BELLS, 17.9, -4.0, 290.0, 0.9),
    (BELLS, 20.6, -4.1, 30.0, 1.0),
    (BELLS, 23.4, -4.1, 100.0, 0.9),
    (BELLS, 27.5, -4.2, 170.0, 0.9),
    // The pier where the low wall begins, ivy on it; the ruined arches behind.
    (PIER, 22.6, -5.3, 0.0, 1.0),
    (IVY, 21.6, -5.9, -30.0, 1.0),
    (IVY, 27.8, -6.3, 0.0, 1.0),
    (ARCH, 27.6, -10.4, -50.0, 1.0),
    (ARCH, 30.2, -8.3, -50.0, 1.0),
    (ARCH, 32.8, -6.2, -50.0, 1.0),
    (IVY, 29.0, -8.9, -50.0, 1.3),
    (BRAMBLE, 33.5, -4.6, 0.0, 0.8),
    (BRAMBLE, 41.0, -4.7, 60.0, 0.9),
    (BRAMBLE, 25.0, -8.6, 120.0, 1.0),
    (BRAMBLE, 55.0, -4.8, 200.0, 0.9),
    // The right verge: the shrine, boulders, ivy, bluebells, brambles.
    (SHRINE, 12.6, 5.3, 180.0, 1.15),
    (ROCKS, 10.5, 5.5, 250.0, 0.8),
    (ROCKS, 16.0, 5.6, 130.0, 0.9),
    (ROCKS, 21.5, 7.4, 20.0, 1.0),
    (IVY, 9.8, 4.5, 200.0, 0.9),
    (IVY, 14.2, 4.7, 170.0, 1.0),
    (BELLS, 8.0, 3.95, 20.0, 0.9),
    (BELLS, 9.9, 3.9, 90.0, 1.0),
    (BELLS, 11.7, 3.95, 160.0, 0.9),
    (BELLS, 14.9, 4.0, 230.0, 1.0),
    (BELLS, 17.8, 4.0, 300.0, 0.9),
    (BELLS, 21.0, 4.1, 40.0, 0.9),
    (BRAMBLE, 22.5, 7.2, 180.0, 0.8),
    (BRAMBLE, 47.0, 6.6, 240.0, 0.9),
    // Cypresses along the road, both sides.
    (CYPRESS, 23.0, 12.6, 0.0, 1.2),
    (CYPRESS, 36.0, -15.5, 40.0, 0.8),
    (CYPRESS, 44.0, -12.5, 90.0, 0.95),
    (CYPRESS, 50.0, -17.0, 130.0, 1.1),
    (CYPRESS, 58.0, -12.0, 170.0, 0.8),
    (CYPRESS, 66.0, -19.0, 210.0, 1.2),
    (CYPRESS, 74.0, -13.0, 250.0, 1.0),
    (CYPRESS, 84.0, -17.0, 290.0, 1.1),
    (CYPRESS, 52.0, 13.5, 330.0, 0.9),
    (CYPRESS, 64.0, 17.0, 10.0, 1.0),
    (CYPRESS, 78.0, 12.5, 50.0, 1.1),
    (CYPRESS, 88.0, 18.0, 100.0, 0.9),
    // Drain grates in both gutters (their length along the road).
    (GRATE, 8.0, -GRATE_AT, 90.0, GRATE_SCALE),
    (GRATE, 11.7, -GRATE_AT, 90.0, GRATE_SCALE),
    (GRATE, 42.0, -GRATE_AT, 90.0, GRATE_SCALE),
    (GRATE, 14.9, GRATE_AT, 90.0, GRATE_SCALE),
    (GRATE, 47.0, GRATE_AT, 90.0, GRATE_SCALE),
];
/// A drain grate: where it lies across the road (in the gutter's bed), its
/// scale and its foot's height (its top level with the gutter).
const GRATE_AT: f32 = road::WIDTH * 0.5 + 0.23;
const GRATE_SCALE: f32 = 0.42;
const GRATE_Y: f32 = 0.094;
/// The walls: a bay's length as laid (the block's 8 m at [`WALL_SCALE`]),
/// the low wall along the left bank from the pier on, the arched parapet
/// along the right verge from the shrine on.
const WALL_SCALE: f32 = 0.8;
const WALL_BAY: f32 = 8.0 * WALL_SCALE;
const WALL_LEFT: (f32, f32, usize) = (26.2, -5.7, 10);
const WALL_RIGHT: (f32, f32, usize) = (19.0, 5.2, 11);
/// Cypresses out on the hills: metres ahead of the player, to the right,
/// scale.
const FAR_TREES: &[(f32, f32, f32)] = &[
    (104.0, -22.0, 1.1),
    (112.0, -40.0, 1.2),
    (118.0, 16.0, 1.0),
    (128.0, -12.0, 1.3),
    (136.0, -58.0, 1.2),
    (142.0, 34.0, 1.1),
    (150.0, -30.0, 1.3),
    (158.0, 4.0, 1.2),
    (166.0, -74.0, 1.4),
    (176.0, 52.0, 1.3),
    (184.0, -46.0, 1.4),
    (196.0, -8.0, 1.3),
    (208.0, 30.0, 1.4),
    (220.0, -90.0, 1.5),
    (236.0, -34.0, 1.5),
    (250.0, 70.0, 1.5),
];
/// The far blocks: metres ahead of the player, to the right, turn off
/// facing the player (degrees), scale and height over the hills' ground
/// there (m).
const HEIGHTS: (f32, f32, f32, f32, f32) = (330.0, 120.0, -12.0, 1.0, 0.0);
const FALLS_AT: (f32, f32, f32, f32, f32) = (330.0, 62.0, 8.0, 0.4, -1.0);
const VIADUCTS: &[(f32, f32, f32, f32, f32)] = &[(235.0, 18.0, 18.0, 2.0, -2.0), (300.0, 84.0, -20.0, 2.4, -2.0), (270.0, 190.0, 30.0, 2.0, -2.0)];
/// Where the castle stands on the cliffs (the cliffs' own x, z: behind the
/// edge, on the clifftop) and its scale.
const CASTLE_ON: [f32; 2] = [10.0, -34.0];
const CASTLE_SCALE: f32 = 0.85;

#[derive(Debug, Clone, Copy)]
pub struct CRoad {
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
    lens: F32Param,
    hide: F32Param,
    hidden: f32,
    wait: u32,
    placed: bool,
    grass: bool,
    grass_wait: u32,
    lit_for: [f32; 10],
    again: u32,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(&format!("kit.proc_field.croad_{name}"), v).range(lo, hi).describe(what);
    let view = kit.param_f32(p("view", 0.0, 0.0, 3.0, "0 the reference's view (the player's eye on the road), 1 down onto the slabs at the player's feet, 2 low along the left gutter, kerb and verge, 3 the far heights through a long lens").step(1.0))?;
    let pitch = kit.param_f32(p("pitch", PITCH, -30.0, 60.0, "How far the player looks down (degrees; 6: the horizon on the upper third)"))?;
    let yaw = kit.param_f32(p("yaw", 0.0, -60.0, 60.0, "The player's heading off the road's (degrees; positive: to the right)"))?;
    let exposure = kit.param_f32(p("exposure", 1.3, 0.05, 4.0, "The picture's exposure"))?;
    let light = kit.param_f32(p("light", 1.5, 0.0, 6.0, "The sun's strength behind the overcast"))?;
    let ink = kit.param_f32(p("ink", 0.8, 0.0, 1.0, "How dark the ink outlines are"))?;
    let line = kit.param_f32(p("line", 1.2, 0.0, 4.0, "The ink outline's width (px)"))?;
    let sky = kit.param_f32(p("sky", 2.0, 0.0, 4.0, "The overcast sky's even light"))?;
    let crease = kit.param_f32(p("crease", 0.8, 0.0, 3.0, "How readily the ink draws a crease between two faces"))?;
    let depth = kit.param_f32(p("depth", 2.0, 0.0, 20.0, "How readily the ink draws a step in depth"))?;
    let colour = kit.param_f32(p("colour", 0.65, 0.0, 1.5, "How much colour the picture keeps (1: as painted)"))?;
    let lens = kit.param_f32(p("lens", HFOV, 5.0, 100.0, "The player's lens across the frame (degrees; 60: the reference's)"))?;
    let hide = kit.param_f32(p("hide", 0.0, 0.0, HIDE.len() as f32, "Leaves one kind of block out, to see what it draws (0: every block laid)").step(1.0))?;
    // The dynamic sky dome block, as a game installs it: the sky alone,
    // started with the dome's folded Gothic recipe.
    let mut pw = mp::ProcWorld::sky_only().map_err(|e| PluginError(format!("croad: the sky dome: {e}")))?;
    pw.sky = skydome::gothic();
    {
        let mut reg = kit.world.res_mut::<ParamRegistry>();
        pw.register_params(&mut reg).map_err(|e| PluginError(format!("croad: the sky dome: {e}")))?;
    }
    kit.resource(pw);
    kit.system(mp::system());
    kit.resource(scene_links());
    kit.resource(CRoad { view, pitch, yaw, exposure, light, ink, line, sky, crease, depth, colour, lens, hide, hidden: 0.0, wait: 3, placed: false, grass: false, grass_wait: 0, lit_for: [f32::NAN; 10], again: 0 });
    Ok(())
}

/// The blocks' links as this scene draws them: the library's own, but the
/// road's two merged lands (the rolling hills and the cliffs) left to the
/// scene. Merged into the road they lie at the road's own origin, over the
/// slabs and round the player; the scene lays them itself instead, the hills
/// under the road so it rides over them and the cliffs far off under the
/// castle ([`layout`], [`land_place`]). Every other link (each block's
/// paints, parts and layers) is drawn as the library links it.
fn scene_links() -> Composition {
    let lib = evani_procedural_lib::composition();
    let nodes: Vec<Node> = lib
        .graph
        .nodes
        .iter()
        .map(|n| {
            if n.id != KEY {
                return *n;
            }
            let edges: Vec<Edge> = n.edges.iter().filter(|e| !matches!(e.kind, Link::Base(Join::Merge))).copied().collect();
            Node { id: n.id, edges: Box::leak(edges.into_boxed_slice()) }
        })
        .collect();
    Composition { graph: Box::leak(Box::new(Graph { nodes: Box::leak(nodes.into_boxed_slice()) })), surface: lib.surface }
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

/// The player's eye: on the road's middle, a little in from its near end.
fn eye() -> [f32; 3] {
    road::Line::standard().at(STAND[0], STAND[1], road::TOP + 1.7)
}

/// The hills, as this scene sets them ([`BLOCK_SET`]).
pub fn hills_values() -> evani_procedural::Values {
    let mut v = evani_procedural::Values::defaults(evani_procedural::ProcAsset::params(&evani_procedural_lib::terrain::RollingHills));
    for (n, x) in BLOCK_SET {
        if let Some(name) = n.strip_prefix("procedural.terrain.rolling_hills.") {
            v.set(name, evani_procedural::Value::F32(x));
        }
    }
    v
}

/// Whether the road's own land (its slabs, gutters, kerbs and verges) lies
/// at the plan point (x, z), `margin` m round it counted in.
fn on_road_land(line: &road::Line, x: f32, z: f32, margin: f32) -> bool {
    let half = road::LENGTH * 0.5;
    if x < -half - margin || x > half + margin {
        return false;
    }
    let [_, a] = line.locate(x.clamp(-half, half), z);
    a.abs() < EDGE + REACH + margin
}

/// Where the hills block is laid so the road rides over it: the place on
/// the hills where the land under the road and its verges is nearest level
/// and the land ahead rises over it (the road through a dale, the hills
/// beyond it standing over its horizon as the reference's), the hills sunk
/// until their highest ground there lies just under the road's.
pub fn land_place(l: &Hills) -> [f32; 3] {
    let line = road::Line::standard();
    let total = line.total();
    let mut foot: Vec<[f32; 2]> = Vec::new();
    let mut s = 0.0;
    while s <= total {
        for a in [-(EDGE + REACH), -EDGE - 6.0, -EDGE, 0.0, EDGE, EDGE + 6.0, EDGE + REACH] {
            let p = line.at(s, a, 0.0);
            foot.push([p[0], p[2]]);
        }
        s += 3.0;
    }
    let e = eye();
    let ahead: Vec<[f32; 2]> = (0..6).flat_map(|i| (0..5).map(move |j| [e[0] + 110.0 + 35.0 * i as f32, -70.0 + 45.0 * j as f32])).collect();
    let mut best = ([0.0f32; 3], f32::MIN);
    for i in -5..=5 {
        for j in -5..=5 {
            let (ox, oz) = (i as f32 * 28.0, j as f32 * 28.0);
            if !foot.iter().all(|p| l.on_square(p[0] - ox, p[1] - oz, 12.0)) {
                continue;
            }
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for p in &foot {
                let g = l.ground(p[0] - ox, p[1] - oz);
                lo = lo.min(g);
                hi = hi.max(g);
            }
            let far = ahead.iter().map(|p| l.ground(p[0] - ox, p[1] - oz)).sum::<f32>() / ahead.len() as f32;
            let score = (far - hi).clamp(-12.0, 16.0) - 2.5 * (hi - lo);
            if score > best.1 {
                best = ([ox, -hi - 0.15, oz], score);
            }
        }
    }
    best.0
}

/// The ground at a point of the road's line: the verge's own bank within
/// its reach, the hills beyond (`land`: the hills and where they are laid).
fn ground(line: &road::Line, land: Option<(&Hills, [f32; 3])>, s: f32, across: f32) -> f32 {
    let u = across.abs() - EDGE;
    if u <= REACH {
        return road::verge_height(s, u.max(0.0), across.signum(), road::VERGE, SEED);
    }
    let p = line.at(s, across, 0.0);
    land.map_or(0.0, |(l, at)| l.ground(p[0] - at[0], p[2] - at[2]) + at[1])
}

/// A far block's place: `ahead` and `right` of the player's eye (m), turned
/// `turn` degrees off facing the player.
fn far(e: [f32; 3], ahead: f32, right: f32, turn: f32) -> ([f32; 2], f32) {
    let p = [e[0] + ahead, e[2] + right];
    ([p[0], p[1]], (e[0] - p[0]).atan2(e[2] - p[1]) + turn.to_radians())
}

/// A point of a block's own plan (x, z) in the world, the block laid at
/// `at` with `yaw` and `scale`.
fn out_of(at: [f32; 2], yaw: f32, scale: f32, p: [f32; 2]) -> [f32; 2] {
    let (c, s) = (yaw.cos(), yaw.sin());
    [at[0] + scale * (p[0] * c + p[1] * s), at[1] + scale * (-p[0] * s + p[1] * c)]
}

/// Every placement beside and beyond the road: (block, where, yaw, scale).
pub fn layout(land: Option<(&Hills, [f32; 3])>) -> Vec<(&'static str, [f32; 3], f32, f32)> {
    let line = road::Line::standard();
    let mut out = Vec::new();
    let at = |s: f32, across: f32, sink: f32| {
        let mut p = line.at(s, across, 0.0);
        p[1] = ground(&line, land, s, across) - sink;
        p
    };
    for &(block, s, across, turn, scale) in COPIES {
        let mut p = at(s, across, 0.06 * scale);
        if block == GRATE {
            p[1] = GRATE_Y;
        }
        out.push((block, p, -line.heading(s) + turn.to_radians(), scale));
    }
    for (start, across, bays, turn) in [(WALL_LEFT.0, WALL_LEFT.1, WALL_LEFT.2, 0.0f32), (WALL_RIGHT.0, WALL_RIGHT.1, WALL_RIGHT.2, std::f32::consts::PI)] {
        for k in 0..bays {
            let s = start + WALL_BAY * (k as f32 + 0.5);
            if s > line.total() - 1.0 {
                break;
            }
            out.push((WALL, at(s, across, 0.12), -line.heading(s) + turn, WALL_SCALE));
        }
    }
    let e = eye();
    let hill = |p: [f32; 2]| land.map_or(0.0, |(l, at)| l.ground(p[0] - at[0], p[1] - at[2]) + at[1]);
    for &(ahead, right, scale) in FAR_TREES {
        let p = [e[0] + ahead, e[2] + right];
        out.push((CYPRESS, [p[0], hill(p) - 0.3, p[1]], ahead * 0.7, scale));
    }
    // The heights far to the right: the cliffs (their scree with them), the
    // castle on their top, the waterfall under it.
    let (p, yaw) = far(e, HEIGHTS.0, HEIGHTS.1, HEIGHTS.2);
    let y = hill(p) + HEIGHTS.4;
    out.push((CLIFFS, [p[0], y, p[1]], yaw, HEIGHTS.3));
    out.push((SCREE, [p[0], y, p[1]], yaw, HEIGHTS.3));
    let c = out_of(p, yaw, HEIGHTS.3, CASTLE_ON);
    let top = Cliff::new(1.0, SEED).height(CASTLE_ON[0], CASTLE_ON[1]);
    out.push((CASTLE, [c[0], y + HEIGHTS.3 * top - 1.0, c[1]], yaw, CASTLE_SCALE));
    let (p, yaw) = far(e, FALLS_AT.0, FALLS_AT.1, FALLS_AT.2);
    out.push((FALLS, [p[0], hill(p) + FALLS_AT.4, p[1]], yaw, FALLS_AT.3));
    for &(ahead, right, turn, scale, up) in VIADUCTS {
        let (p, yaw) = far(e, ahead, right, turn);
        out.push((BRIDGE, [p[0], hill(p) + up, p[1]], yaw, scale));
    }
    out
}

/// The hills as the registry holds them, and where the scene lays them.
fn land_of(world: &World) -> Option<(Hills, [f32; 3])> {
    let r = world.try_res::<Registry>()?;
    let reg = world.try_res::<ParamRegistry>()?;
    let (v, seed) = r.values(&reg, HILLS)?;
    let l = Hills::new(&v, seed);
    let at = land_place(&l);
    Some((l, at))
}

fn place(world: &mut World, hide: usize) {
    let hidden = hide.checked_sub(1).and_then(|k| HIDE.get(k)).copied().unwrap_or_default();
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
    let land = land_of(world);
    if land.is_none() {
        problems.push(format!("{HILLS}: not compiled into this build, so the road has no land beyond its verges"));
    }
    let mut placements = layout(land.as_ref().map(|(l, at)| (l, *at)));
    {
        let has = |b: &str| world.try_res::<Registry>().is_some_and(|r| r.get(b).is_some());
        for b in placements.iter().map(|p| p.0).collect::<std::collections::BTreeSet<_>>() {
            if !has(b) {
                problems.push(format!("{b}: not compiled into this build, so it isn't laid"));
            }
        }
        placements.retain(|p| has(p.0) && p.0 != hidden);
    }
    {
        let mut reg = world.res_mut::<ParamRegistry>();
        problems.extend(linked::apply_recipes(&mut reg, &a, STYLE));
        // The blocks a module draws: the grasses' Gothic kinds, the mist's
        // and the cloud heaps' Gothic recipes as the dome lays them.
        for b in ["vegetation-short-grass", "vegetation-long-grass"] {
            for (name, v) in linked::recipe(b, STYLE).unwrap_or_default() {
                set(&mut reg, &name, v);
            }
        }
        for (name, v) in mist::recipe(STYLE) {
            set(&mut reg, &name, v);
        }
        for (name, v) in skydome::GOTHIC_CLOUDS {
            set(&mut reg, name, ParamValue::F32(v));
        }
        set(&mut reg, "procedural.sky.volumetric_looking_clouds.field", ParamValue::F32(skydome::GOTHIC_FIELD));
        for (n, x) in BLOCK_SET.iter().chain(AIR.iter()) {
            set(&mut reg, n, ParamValue::F32(*x));
        }
    }
    if let Some(mut log) = world.try_res_mut::<evani_core::overlay::ErrorLog>() {
        for line in &problems {
            log.error(format!("Gothic concrete road's blocks: {line}"));
        }
        for line in &notes {
            log.note(format!("Gothic concrete road's blocks: {line}"));
        }
    }
    // The rain falls on the road: no standing water of its own to ring.
    world.insert_resource(rain_gothic::RainWater { sheets: Vec::new() });
    let e = eye();
    let land_at = land.as_ref().map_or([0.0, -1.0, 0.0], |(_, at)| *at);
    let has = |b: &str| world.try_res::<Registry>().is_some_and(|r| r.get(b).is_some());
    let hills = has(HILLS) && hidden != HILLS;
    if let Some(mut s) = world.try_res_mut::<ProcScene>() {
        s.clear();
        s.style = STYLE.to_string();
        s.place(KEY, [0.0; 3]);
        if hills {
            s.place(HILLS, land_at);
        }
        for p in a.parts.iter().filter(|p| **p != hidden) {
            match *p {
                DECK => {
                    let k = s.place(p, [e[0], 0.0, e[2]]);
                    if let Some(c) = s.placements.get_mut(k) {
                        c.scale = DECK_SCALE;
                    }
                }
                HEAPS => {
                    for (at, scale) in skydome::gothic_heap_places(90.0, e) {
                        let k = s.place(p, at);
                        if let Some(c) = s.placements.get_mut(k) {
                            c.scale = scale;
                        }
                    }
                }
                // The mist lies in the valley: its floor well under the road.
                MIST => {
                    s.place(p, [e[0], land_at[1] - 6.0, e[2]]);
                }
                // Laid beside and beyond the road below.
                WALL | ARCH | PIER | SHRINE | FALLS | SCREE => {}
                _ => {
                    s.place(p, e);
                }
            }
        }
        for (f, at, yaw, scale) in &placements {
            let k = s.place(f, *at);
            if let Some(p) = s.placements.get_mut(k) {
                p.yaw = *yaw;
                p.scale = *scale;
            }
        }
    }
}

/// The grass: the long grass's meadow on the road's own verges (twelve
/// tiles over the road's land, on the banks' own heights, none on the
/// slabs, gutters and kerbs), and the hills' own short grass on the land
/// beyond, in four tiles (none under the road's land).
fn lay_grass(world: &World) -> bool {
    let Some(gr) = world.try_res::<Grass>() else { return false };
    let Some((l, at)) = land_of(world) else { return false };
    let line = road::Line::standard();
    let half = road::LENGTH * 0.5;
    gr.clear_patches();
    // No grass under the boulders, the shrine, the pier and the oak's foot,
    // and a little room round the flowers.
    let stands: Vec<([f32; 2], f32)> = COPIES
        .iter()
        .filter_map(|&(b, s, across, _, scale)| {
            let r = match b {
                ROCKS => 1.35 * scale,
                SHRINE | PIER => 0.9 * scale,
                OAK => 2.2 * scale,
                BELLS => 0.4 * scale,
                _ => return None,
            };
            let p = line.at(s, across, 0.0);
            Some(([p[0], p[2]], r))
        })
        .collect();
    let n = 129usize;
    let (tile, x0, z0) = (25.0f32, -50.0f32, -25.0f32);
    for j in 0..3 {
        for i in 0..4 {
            let min = [x0 + i as f32 * tile, z0 + j as f32 * tile];
            let max = [min[0] + tile, min[1] + tile];
            let mut h = Vec::with_capacity(n * n);
            for jj in 0..n {
                for ii in 0..n {
                    let x = min[0] + tile * ii as f32 / (n - 1) as f32;
                    let z = min[1] + tile * jj as f32 / (n - 1) as f32;
                    let [s, a] = line.locate(x.clamp(-half, half), z);
                    let u = a.abs() - EDGE;
                    let on = x > -half && x < half && u > 0.12 && u < REACH - 0.3 && !stands.iter().any(|(c, r)| (x - c[0]).hypot(z - c[1]) < *r);
                    h.push(if on { road::verge_height(s, u, a.signum(), road::VERGE, SEED) + 0.02 } else { -6.0 });
                }
            }
            let _ = gr.add_patch_on(Patch::new(Kind::Meadow, min, max).feather(0.02).density(GRASS), n, &h);
        }
    }
    let Some(r) = world.try_res::<Registry>() else { return true };
    let Some(reg) = world.try_res::<ParamRegistry>() else { return true };
    let Some((v, seed)) = r.values(&reg, HILLS) else { return true };
    for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        let min = [-at[0] - 200.0 + 200.0 * i as f32, -at[2] - 200.0 + 200.0 * j as f32];
        let (patch, n, mut h) = hills_gothic::lawn(&v, seed, min, [min[0] + 200.0, min[1] + 200.0], at, n);
        for jj in 0..n {
            for ii in 0..n {
                let x = patch.min[0] + 200.0 * ii as f32 / (n - 1) as f32;
                let z = patch.min[1] + 200.0 * jj as f32 / (n - 1) as f32;
                if on_road_land(&line, x, z, 2.5)
                    && let Some(g) = h.get_mut(jj * n + ii)
                {
                    *g = l.ground(x - at[0], z - at[2]) + at[1] - 6.0;
                }
            }
        }
        let _ = gr.add_patch_on(patch, n, &h);
    }
    true
}

/// Overcast midday in Gothic Hand-Drawn (the Gothic rain scene's light): a
/// weak cold light from high up, a broad even blue-grey fill, slate shadows
/// barely there, ink outlines on every edge the depth shows.
fn overcast(reg: &mut ParamRegistry, [light, exposure, ink, line, sky, crease, depth, colour]: [f32; 8]) {
    let (e, a) = (64.0f32.to_radians(), 55.0f32.to_radians());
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
    let mut g = *world.res::<CRoad>();
    let (view, pitch, yaw, lens, hide, lights) = {
        let reg = world.res::<ParamRegistry>();
        (reg.f32(g.view).round().clamp(0.0, 3.0), reg.f32(g.pitch), reg.f32(g.yaw), reg.f32(g.lens), reg.f32(g.hide).round().max(0.0), [g.light, g.exposure, g.ink, g.line, g.sky, g.crease, g.depth, g.colour].map(|p| reg.f32(p)))
    };
    if g.placed && hide != g.hidden {
        g.placed = false;
    }
    g.hidden = hide;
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
            place(world, hide as usize);
            g.placed = true;
        }
    }
    if g.placed && !g.grass {
        if lay_grass(world) {
            g.grass = true;
        } else {
            g.grass_wait += 1;
            g.grass = g.grass_wait > 120;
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
    *world.res_mut::<CRoad>() = g;
    let e = eye();
    let cam = match view as u32 {
        1 => look([e[0] + 1.0, e[1], e[2] - 0.85], 78.0, 30.0, 55.0),
        2 => look([e[0] + 1.0, road::TOP + 0.75, -road::WIDTH * 0.5 + 1.3], 78.0, 9.0, 55.0),
        3 => look(e, 109.0 + yaw, pitch - PITCH - 3.0, 20.0),
        _ => look(e, 90.0 + yaw, pitch, lens),
    };
    // The sky dome round the camera, as a game keeps its sky.
    if let Some(mut sc) = world.try_res_mut::<ProcScene>()
        && let Some(p) = sc.placements.iter_mut().find(|p| p.feature == SKY)
        && p.position != cam.eye
    {
        p.position = cam.eye;
    }
    let below = world.try_res::<ProcScene>().and_then(|s| s.placements.iter().find(|p| p.feature == HILLS).map(|p| p.position[1])).unwrap_or(-1.0);
    let ground = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // Far below the hills: the land's floor under the haze.
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, below - 4.0, 0.0]);
    f.scale = [120_000.0, 1.0, 120_000.0];
    f.material = ground;
    f.color = [0.06, 0.065, 0.075, 1.0];
    rw.draw_mesh(f);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The roadside is laid from the road's blocks on the road's own line:
    /// every copy's block one of the road's links (or the cliffs' own scree,
    /// laid with them), all of the road's links laid, drawn by a module or
    /// cut into the road itself, the hills sunk under the road's land, and
    /// the player stands on the road's middle.
    #[test]
    fn the_roadside_is_laid_from_the_roads_blocks() {
        let l = Hills::new(&hills_values(), u64::from(SEED));
        let at = land_place(&l);
        let laid = layout(Some((&l, at)));
        let links: Vec<&str> = evani_procedural_lib::blocks_table::GRAPH.edges(KEY).iter().map(|e| e.block).collect();
        for p in &laid {
            assert!(links.contains(&p.0) || p.0 == SCREE, "{} is no block of the concrete road", p.0);
            assert!(p.1.iter().all(|x| x.is_finite()), "{p:?}");
        }
        // Laid by `place` from the road's parts, drawn by a module, or the
        // road's own (its paints, and the kerb run cut from the kerb block).
        let elsewhere = [HILLS, SKY, DECK, HEAPS, MIST, "sky-distance-fog", "sky-rain", "vegetation-long-grass", "vegetation-short-grass", "roads-road-kerbs"];
        for b in &links {
            assert!(b.starts_with("material:") || b.starts_with("planned:") || elsewhere.contains(b) || laid.iter().any(|p| p.0 == *b), "{b} is linked and never laid");
        }
        // The hills lie under the road's land everywhere, and not far under.
        let line = road::Line::standard();
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        let mut s = 0.0;
        while s <= line.total() {
            for a in [-(EDGE + REACH), -EDGE, 0.0, EDGE, EDGE + REACH] {
                let p = line.at(s, a, 0.0);
                let g = l.ground(p[0] - at[0], p[2] - at[2]) + at[1];
                lo = lo.min(g);
                hi = hi.max(g);
            }
            s += 1.5;
        }
        println!("hills at {at:?}: under the road's land from {lo:.2} to {hi:.2} m");
        for p in laid.iter().filter(|p| [CLIFFS, CASTLE, FALLS, BRIDGE].contains(&p.0)) {
            println!("{} at {:?} yaw {:.0} scale {}", p.0, p.1, p.2.to_degrees(), p.3);
        }
        assert!(hi < 0.0 && lo > -14.0, "{lo} {hi}");
        let e = eye();
        assert!((e[2] - STAND[1]).abs() < 0.01 && (e[1] - road::TOP - 1.7).abs() < 1e-3, "{e:?}");
        assert!(on_road_land(&line, e[0], e[2], 0.0) && !on_road_land(&line, e[0] + 200.0, e[2], 0.0));
    }
}
