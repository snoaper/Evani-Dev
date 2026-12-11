//! The procedural library proof kit: a floor, a fixed camera, and every
//! compiled-in procedural CPU asset placed in a row (`kit.proc_field.spacing`
//! apart). With no procedural asset listed it draws only the floor.

// The parity scene (feature `wall`), the faceted ball's live scene (feature
// `facet`) and the granite ball scene (feature `granite`) leave the field's
// own drawing out, as do the live oak block (feature `oak`) and the
// concrete cone scene (feature `cone`).
#![cfg_attr(any(feature = "wall", feature = "facet", feature = "granite", feature = "oak", feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"), allow(unused_imports))]

use evani_core::camera::CameraPose;
use evani_core::ecs::{Stage, SystemDesc, World};
use evani_core::params::{F32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{KitPlugin, LookData, PluginContext, PluginError};
use evani_render::{MeshId, MeshInstance, RenderWorld};

// The render service's own views of the plain field (kit feature `commons`,
// only the separate app apps/commons-render turns it on; docs/EVANI_COMMONS.md).
#[cfg(all(feature = "commons", not(any(feature = "wall", feature = "facet", feature = "granite", feature = "oak", feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
mod commons;
// What the field handed to the engine modules (the render app's load report).
#[cfg(all(feature = "commons", not(any(feature = "wall", feature = "facet", feature = "granite", feature = "oak", feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
pub use commons::Handed;
// Its test scenes and measures (Evani.commons' behaviour assets).
#[cfg(all(feature = "commons", not(any(feature = "wall", feature = "facet", feature = "granite", feature = "oak", feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
pub mod scenes;
#[cfg(all(feature = "commons", not(any(feature = "wall", feature = "facet", feature = "granite", feature = "oak", feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
pub mod stand;
#[cfg(all(test, feature = "commons", not(any(feature = "wall", feature = "facet", feature = "granite", feature = "oak", feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
mod scenes_tests;

// A community scene (feature `community`, Evani.App's scene builder): the
// owner's own scene from its run lines, with a free-flying camera.
#[cfg(feature = "community")]
pub mod community;
// Free-fly for every scene the field shows (feature `fly`): the engine's
// free-fly camera, framed on the scene's bounds (docs/SCENES.md "Free-fly").
#[cfg(feature = "fly")]
pub mod scenefly;
// How a flown scene is lit: its round's style, sun, exposure and fog
// (docs/SCENES.md "Free-fly"); the Gothic hills' scene shares its light.
#[cfg(feature = "procedural")]
pub mod scenelook;

#[cfg(feature = "wall")]
pub mod wall;

#[cfg(feature = "oak")]
pub mod oak;

#[cfg(feature = "facet")]
pub mod facet;

// The granite ball scene (feature `granite`, the live granite session).
#[cfg(feature = "granite")]
pub mod granite;

// The concrete cone scene (feature `cone`, the live cone session).
#[cfg(feature = "cone")]
pub mod cone;

// The concrete cube scene (feature `cube`, the Asset Studio cube session;
// it turns on `facet` for its floor pass).
#[cfg(feature = "cube")]
pub mod cube;

// Every block in a scene slot (the oak trees', the pebbles', the shoreline's,
// the office building's and the mountains' scene) is registered by the
// `// evani-block` lines at the top of its own file, never here: build.rs
// writes their module declarations and each slot's `build_slot_<slot>` and
// `draw_slot_<slot>` (docs/ASSET_STUDIO_GUIDE.md "Where a new block is
// registered"), so rounds adding different blocks never edit the same line.
include!(concat!(env!("OUT_DIR"), "/blocks.rs"));
// The guard: lib.rs names no new block, and the round manifests merge.
#[cfg(test)]
mod block_layout_tests;
// The distance fog's neutral staging (feature `fogstage`, the Asset Studio
// distance fog session, column 74): plain grey blocks on flat grey ground at
// near, middle and far distance, in the oak trees scene's slot (it turns on
// `oaktree`). The render app (`commons`) reads its block layouts for the
// open-air staging `kit.proc_field.stage_set` 1 (src/commons.rs).
#[cfg(any(feature = "fogstage", feature = "commons"))]
pub mod fogstage;

// The volumetric clouds' scene (feature `clouds`, the Asset Studio clouds
// session).
#[cfg(feature = "clouds")]
pub mod clouds;

// The canyons' scene (feature `canyon`, the Asset Studio canyons session;
// it turns on `facet` for its floor pass).
#[cfg(feature = "canyon")]
pub mod canyon;

// The dynamic sky dome's scene (feature `skydome`, the Asset Studio sky dome
// session, column 21).
#[cfg(all(feature = "skydome", not(any(feature = "sunmoon", feature = "gskydome"))))]
pub mod skydome;
// The sun and moon discs' scene (feature `sunmoon`, the Asset Studio sun and
// moon session, column 38): in the sky dome scene's slot (it turns on
// `skydome`), golden hour over dark fields.
#[cfg(all(feature = "sunmoon", not(feature = "gskydome")))]
pub mod sunmoon;
// The sky dome in the Gothic Hand-Drawn style (feature `gskydome`,
// Evani.commons column 179): in the sky dome scene's slot (it turns on
// `skydome`), the dome with its linked Gothic discs and clouds.
#[cfg(feature = "gskydome")]
pub mod gskydome;
// The rivers' scene (feature `river`, the Asset Studio rivers session,
// column 20): outdoors under the sky dome, two cameras.
#[cfg(feature = "river")]
pub mod river;
// The NPC body variations' scene (feature `npc`, the Asset Studio full NPC
// body variations session, column 22; it turns on `facet` for its floor
// pass).
#[cfg(feature = "npc")]
pub mod npc;

#[derive(Debug, Clone, Copy)]
#[cfg_attr(any(feature = "wall", feature = "facet", feature = "granite", feature = "oak", feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"), allow(dead_code))]
struct Params {
    spacing: F32Param,
}

/// The proof kit.
#[derive(Debug, Default, Clone, Copy)]
pub struct ProcFieldKit;

impl KitPlugin for ProcFieldKit {
    fn name(&self) -> &'static str {
        "proc_field"
    }

    fn build(&self, kit: &mut PluginContext) -> Result<(), PluginError> {
        let spacing = kit.param_f32(ParamDef::f32("kit.proc_field.spacing", 30.0).range(1.0, 200.0).unit("m").describe("Distance between the placed assets"))?;
        kit.resource(Params { spacing });
        #[cfg(all(feature = "commons", not(any(feature = "wall", feature = "facet", feature = "granite", feature = "oak", feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
        commons::build(kit)?;
        #[cfg(feature = "community")]
        community::build(kit)?;
        // Every scene the field shows flies free (scenefly.rs).
        #[cfg(all(feature = "fly", not(any(feature = "wall", feature = "facet", feature = "granite", feature = "oak", feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
        scenefly::build(kit)?;
        #[cfg(feature = "wall")]
        wall::build(kit)?;
        #[cfg(feature = "facet")]
        facet::build(kit)?;
        #[cfg(feature = "granite")]
        granite::build(kit)?;
        #[cfg(all(feature = "oak", not(any(feature = "wall", feature = "facet", feature = "granite", feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
        oak::build(kit)?;
        #[cfg(feature = "cone")]
        cone::build(kit)?;
        #[cfg(feature = "cube")]
        cube::build(kit)?;
        build_slot_oaktree(kit)?;
        #[cfg(feature = "fogstage")]
        fogstage::build(kit)?;
        build_slot_pebbles(kit)?;
        #[cfg(feature = "clouds")]
        clouds::build(kit)?;
        build_slot_shore(kit)?;
        #[cfg(feature = "canyon")]
        canyon::build(kit)?;
        build_slot_office(kit)?;
        build_slot_mountain(kit)?;
        #[cfg(all(feature = "skydome", not(any(feature = "sunmoon", feature = "gskydome"))))]
        skydome::build(kit)?;
        #[cfg(all(feature = "sunmoon", not(feature = "gskydome")))]
        sunmoon::build(kit)?;
        #[cfg(feature = "gskydome")]
        gskydome::build(kit)?;
        #[cfg(feature = "river")]
        river::build(kit)?;
        #[cfg(feature = "npc")]
        npc::build(kit)?;
        kit.system(SystemDesc::new("proc_field.draw", Stage::Frame, draw));
        kit.system(SystemDesc::new("proc_field.tier_note", Stage::Frame, tier_note));
        Ok(())
    }

    fn free_roam(&self) -> bool {
        true
    }
}

/// The tier this frame is drawn at, for a script that photographs the page
/// (`window.__engine.readyState().notes.tier`, read by
/// tools/studio/shoot-tier.mjs): a round's picture records the tier the
/// engine really drew, not the one its script asked for (2026-11-23, the
/// Evani.commons clean rebuild: `asset-shoot.mjs --tier high` set a key the
/// engine never read, and pictures came out at Medium unnoticed). Every scene
/// of this kit, whatever its features; only where the renderer reads the
/// note (its dev `hooks`).
fn tier_note(world: &mut World) {
    let Some(id) = world.try_res::<evani_core::tiers::Tiers>().map(|t| t.active().id.clone()) else {
        return;
    };
    if let Some(mut hold) = world.try_res_mut::<evani_render::ShotHold>() {
        hold.note("tier", id);
    }
}

/// Place every CPU asset once (the procedural module draws them).
#[cfg(all(feature = "procedural", not(any(feature = "wall", feature = "facet", feature = "granite", feature = "oak", feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
fn place(world: &mut World, spacing: f32) {
    use evani_procedural::{Path, ProcScene, Registry};
    // A community scene places its own blocks where it says.
    #[cfg(feature = "community")]
    if community::active(world) {
        community::place(world);
        return;
    }
    let features: Vec<String> = match world.try_res::<Registry>() {
        Some(r) => r.assets().filter(|a| a.info().path == Path::Cpu).map(|a| a.info().feature()).collect(),
        None => return,
    };
    // A CPU stand-in for a module part the commons app installed (the sun
    // and moon discs, drawn by the sky dome) is never placed.
    #[cfg(feature = "commons")]
    let features: Vec<String> = features.into_iter().filter(|f| !commons::hosted(world, f)).collect();
    // A many-asset build shows one of them alone at the centre when asked
    // (`kit.proc_field.only`), as the server's one-asset build places it.
    #[cfg(feature = "commons")]
    let features = commons::pick(features, commons::only(world));
    #[cfg(feature = "commons")]
    let off = commons::subject_off(world);
    // A flown landscape is shaped as its round scene shapes it (its size,
    // height and horizon) before it is placed, or placed again if it was
    // (scenefly.rs `apply_land`).
    #[cfg(feature = "fly")]
    if scenefly::apply_land(world) {
        if let Some(mut s) = world.try_res_mut::<ProcScene>() {
            s.clear();
        }
        commons::clear_handed(world);
        commons::remeasure(world);
    }
    // Its copies (rocks, trees, hedges) on the round's square, where its land
    // runs on to a horizon: at their own density there, not spread over
    // kilometres (scenefly.rs `land_square`).
    #[cfg(feature = "fly")]
    let near = scenefly::land_square(world).map(|s| ([0.0, 0.0], s * 0.5));
    let Some(mut s) = world.try_res_mut::<ProcScene>() else { return };
    #[cfg(feature = "commons")]
    if off {
        if !s.placements.is_empty() {
            s.clear();
        }
        // The grass and water it handed to their modules go too.
        drop(s);
        commons::clear_handed(world);
        return;
    }
    // An Evani.commons load plan (docs/EVANI_COMMONS.md "Load in Evani.dev")
    // builds an item with every block under it and turns composition on: only
    // the top items are placed, each assembled from its typed links (its
    // layers and base joins on its parts, its scatter links as copies), so a
    // block shows where its parent uses it, never again in the row.
    let graph = world.try_res::<evani_procedural::compose::Composition>().map(|c| c.graph);
    if let Some(g) = graph {
        let roots: Vec<String> = g.roots(&features).into_iter().map(String::from).collect();
        // A flown scene shows its one item: the material blocks its round
        // paints with are compiled in as library assets of their own, never
        // laid out beside it (scenefly.rs `the_item`).
        #[cfg(feature = "fly")]
        let roots = scenefly::the_item(world, roots);
        // (A build whose only top items an engine module draws places no
        // mesh: it is done once those are handed over.)
        #[cfg(feature = "commons")]
        let settled = (!roots.is_empty() || commons::handed(world)) && !commons::handed_stale(world, &s.style);
        #[cfg(not(feature = "commons"))]
        let settled = !roots.is_empty();
        if settled && roots.iter().all(|r| s.placements.iter().any(|p| p.feature == *r)) {
            return;
        }
        s.clear();
        #[cfg(feature = "commons")]
        let style = s.style.clone();
        let (Some(lib), reg) = (world.try_res::<Registry>(), world.res::<evani_core::params::ParamRegistry>()) else { return };
        let n = roots.len() as f32;
        // The render app knows which blocks an engine module draws (2026-12-08,
        // the fly build of the rolling hills: an open build scattered the
        // turf's short grass as copies no module drew, so the hills were bare):
        // their scatter comes back as a cover, handed to its module with every
        // other module-drawn block (commons.rs `hand_over`).
        #[cfg(feature = "commons")]
        {
            let module = |f: &str| evani_procedural::compose::module_drawn(&lib, f);
            let build = evani_procedural::compose::Build { module: &module, ..evani_procedural::compose::Build::open() };
            let mut hand = commons::HandOver::default();
            for (i, f) in roots.iter().enumerate() {
                let at = [(i as f32 - (n - 1.0) * 0.5) * spacing, 0.0, 0.0];
                #[cfg(feature = "fly")]
                let placed = evani_procedural::compose::place_in_near(g, &lib, &reg, f, at, &build, &evani_procedural::compose::Options::default(), near, &mut s);
                #[cfg(not(feature = "fly"))]
                let placed = evani_procedural::compose::place_in(g, &lib, &reg, f, at, &build, &evani_procedural::compose::Options::default(), &mut s);
                match placed {
                    Some(a) => {
                        hand.add(&lib, f, at, &a);
                        hand.add_parts(&lib, g, &reg, &style, (f, at), &a);
                    }
                    None => {
                        s.place(f, at);
                    }
                }
            }
            // A top item an engine module draws (a lake, a sea, a grass
            // field shown alone): handed to its module at the centre.
            if commons::only(world) == 0 {
                let all: Vec<String> = lib.assets().map(|a| a.info().feature()).collect();
                for f in g.roots(&all) {
                    if matches!(lib.get(f).map(|a| a.info().path), Some(Path::Gpu { .. })) {
                        hand.blocks.push((f.to_string(), [0.0; 3]));
                    }
                }
            }
            drop((lib, reg, s));
            commons::hand_over(world, hand, &style);
        }
        #[cfg(not(feature = "commons"))]
        for (i, f) in roots.iter().enumerate() {
            let at = [(i as f32 - (n - 1.0) * 0.5) * spacing, 0.0, 0.0];
            if evani_procedural::compose::place(g, &lib, &reg, f, at, &evani_procedural::compose::Options::default(), &mut s).is_none() {
                s.place(f, at);
            }
        }
        return;
    }
    if s.placements.len() == features.len() && s.placements.iter().zip(&features).all(|(p, f)| p.feature == *f) {
        return;
    }
    s.clear();
    let n = features.len() as f32;
    for (i, f) in features.iter().enumerate() {
        s.place(f, [(i as f32 - (n - 1.0) * 0.5) * spacing, 0.0, 0.0]);
    }
}

/// The realism parity scene draws its own (feature `wall`).
#[cfg(all(feature = "wall", not(any(feature = "facet", feature = "granite", feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    wall::draw(world);
}

/// The faceted ball's live scene draws its own (feature `facet`).
#[cfg(all(feature = "facet", not(any(feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    facet::draw(world);
}

/// The granite ball scene draws its own (feature `granite`; the faceted
/// ball's scene wins when both are on).
#[cfg(all(feature = "granite", not(any(feature = "facet", feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    granite::draw(world);
}

/// The concrete cone scene draws its own (feature `cone`; it wins over the
/// other scenes when several are on, the cube's apart).
#[cfg(all(feature = "cone", not(any(feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    cone::draw(world);
}

/// The concrete cube scene draws its own (feature `cube`; it wins over the
/// other scenes when several are on).
#[cfg(all(feature = "cube", not(any(feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    cube::draw(world);
}

/// The pebbles' scene draws its own (feature `pebbles`; it wins over the
/// other scenes when several are on).
#[cfg(all(feature = "pebbles", not(any(feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    draw_slot_pebbles(world);
}

/// The oak trees scene draws its own (feature `oaktree`; it wins over the
/// other scenes when several are on).
#[cfg(all(feature = "oaktree", not(any(feature = "fogstage", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    draw_slot_oaktree(world);
}

/// The distance fog's staging draws its own (feature `fogstage`, in the oak
/// trees scene's slot).
#[cfg(all(feature = "fogstage", not(any(feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    fogstage::draw(world);
}

/// The volumetric clouds' scene draws its own (feature `clouds`; it wins
/// over the other scenes when several are on, the shoreline's apart).
#[cfg(all(feature = "clouds", not(any(feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    clouds::draw(world);
}

/// The shoreline's scene draws its own (feature `shore`; it wins over the
/// other scenes when several are on, the canyons' apart).
#[cfg(all(feature = "shore", not(any(feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    draw_slot_shore(world);
}

/// The canyons' scene draws its own (feature `canyon`; it wins over the
/// other scenes when several are on, the office building's apart).
#[cfg(all(feature = "canyon", not(any(feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    canyon::draw(world);
}

/// The office building's scene draws its own (feature `office`; it wins
/// over the other scenes when several are on, the sky dome's and the
/// rivers' apart).
#[cfg(all(feature = "office", not(any(feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    draw_slot_office(world);
}

/// The dynamic sky dome's scene draws its own (feature `skydome`; it wins
/// over the other scenes when several are on, the rivers' apart).
#[cfg(all(feature = "skydome", not(any(feature = "river", feature = "sunmoon", feature = "gskydome"))))]
fn draw(world: &mut World) {
    skydome::draw(world);
}

/// The sun and moon discs' scene draws its own (feature `sunmoon`, in the
/// sky dome scene's slot).
#[cfg(all(feature = "sunmoon", not(any(feature = "river", feature = "gskydome"))))]
fn draw(world: &mut World) {
    sunmoon::draw(world);
}

/// The Gothic sky dome's scene draws its own (feature `gskydome`, in the
/// sky dome scene's slot).
#[cfg(all(feature = "gskydome", not(feature = "river")))]
fn draw(world: &mut World) {
    gskydome::draw(world);
}

/// The mountains' scene draws its own (feature `mountain`; it wins over
/// the other scenes when several are on, the sky dome's and the rivers'
/// apart).
#[cfg(all(feature = "mountain", not(any(feature = "skydome", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    draw_slot_mountain(world);
}

/// The rivers' scene draws its own (feature `river`; it wins over the
/// other scenes when several are on).
#[cfg(feature = "river")]
fn draw(world: &mut World) {
    river::draw(world);
}

/// The NPC body variations' scene draws its own (feature `npc`; it wins
/// over the other scenes when several are on, the sky dome's and the
/// rivers' apart).
#[cfg(all(feature = "npc", not(any(feature = "skydome", feature = "river"))))]
fn draw(world: &mut World) {
    npc::draw(world);
}

/// The live oak block draws its own (feature `oak`; any other scene wins
/// when it is on too).
#[cfg(all(feature = "oak", not(any(feature = "wall", feature = "facet", feature = "granite", feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    oak::draw(world);
}

#[cfg(not(any(feature = "wall", feature = "facet", feature = "granite", feature = "oak", feature = "cone", feature = "cube", feature = "pebbles", feature = "oaktree", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc")))]
fn draw(world: &mut World) {
    let p = *world.res::<Params>();
    let spacing = world.res::<ParamRegistry>().f32(p.spacing);
    #[cfg(feature = "procedural")]
    place(world, spacing);
    #[cfg(feature = "commons")]
    let free = commons::update(world);
    #[cfg(feature = "commons")]
    let stone = RenderWorld::material(&world.res::<LookData>(), "stone");
    #[cfg(feature = "commons")]
    let commons_sweep = commons::sweep_floor(world).or_else(|| commons::sky_floor(world));
    // The open-air staging's ground (`stage_set`), in place of the floor.
    #[cfg(feature = "commons")]
    let open_floor = commons::open_floor(world);
    // Whether a community scene wants the floor (its free-fly camera comes
    // through `commons::update`, as every scene's does: scenefly.rs).
    #[cfg(feature = "community")]
    let draw_floor = community::ground(world);
    #[cfg(not(feature = "community"))]
    let draw_floor = true;
    let floor = RenderWorld::material(&world.res::<LookData>(), "ground");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = CameraPose { eye: [0.0, 16.0, 34.0], target: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], fov_y_deg: 50.0 };
    #[cfg(feature = "commons")]
    if let Some(c) = free {
        rw.camera = c;
    }
    let _ = spacing;
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.01, 0.0]);
    f.scale = [400.0, 1.0, 400.0];
    f.material = floor;
    f.color = [0.5, 0.5, 0.48, 1.0];
    // The render app: a neutral grey studio floor (its look has no "ground", whose
    // fallback is the look's first material, a warm brown); under the object
    // staging, the grey studio sweep's floor (commons.rs `staging`).
    #[cfg(feature = "commons")]
    {
        f.material = stone;
        f.color = commons_sweep.unwrap_or([1.0, 1.03, 1.12, 1.0]);
        if let Some((at, size, colour)) = open_floor {
            f = MeshInstance::new(MeshId::PLANE, at);
            f.scale = [size, 1.0, size];
            f.material = stone;
            f.color = colour;
        }
    }
    if draw_floor {
        rw.draw_mesh(f);
    }
    // The render app's wind meadow or stream (its test scenes 1 and 2).
    #[cfg(feature = "commons")]
    {
        drop(rw);
        // A sky recipe's land: its distant tree line (commons.rs).
        commons::draw_sky_land(world, stone);
        // The planes a community scene's handed-over blocks lay (Oceans'
        // beach and the open sea's floor).
        #[cfg(feature = "community")]
        community::draw_grounds(world, stone);
        // The neutral staging's grey blocks (`stage_set` 1).
        commons::draw_open_air(world, stone);
        commons::draw_scene(world);
    }
}
