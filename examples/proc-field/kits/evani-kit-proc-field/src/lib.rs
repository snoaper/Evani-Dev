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

// The oak trees scene (feature `oaktree`, the Asset Studio oak session).
#[cfg(feature = "oaktree")]
pub mod oaktree;
// The pine trees scene (feature `pinetree`, Evani.commons column 98), in the
// oak trees scene's slot (it turns on `oaktree`).
#[cfg(feature = "pinetree")]
pub mod pinetree;
// The dense forest's scene (feature `forest`, Evani.commons column 99), in
// the pine trees scene's slot (it turns on `pinetree`).
#[cfg(feature = "forest")]
pub mod forest;
// The distance fog's neutral staging (feature `fogstage`, the Asset Studio
// distance fog session, column 74): plain grey blocks on flat grey ground at
// near, middle and far distance, in the oak trees scene's slot (it turns on
// `oaktree`). The render app (`commons`) reads its block layouts for the
// open-air staging `kit.proc_field.stage_set` 1 (src/commons.rs).
#[cfg(any(feature = "fogstage", feature = "commons"))]
pub mod fogstage;

// The pebbles' scene (feature `pebbles`, the Asset Studio pebbles session;
// it turns on `facet` for its floor pass).
#[cfg(feature = "pebbles")]
pub mod pebbles;
// The medium rocks' scene (feature `mrocks`, the Asset Studio medium rocks
// session, column 23; it turns on `pebbles` and with it the floor pass).
#[cfg(feature = "mrocks")]
pub mod mrocks;
// The jagged rock formation's scene (feature `jrocks`, the Asset Studio
// jagged rock formations session, column 24; it turns on `pebbles` and with
// it the floor pass).
#[cfg(feature = "jrocks")]
pub mod jrocks;
// The rounded river rocks' scene (feature `rrocks`, the Asset Studio rounded
// river rocks session, column 25; it turns on `pebbles` and with it the
// floor pass).
#[cfg(feature = "rrocks")]
pub mod rrocks;
// The rock pile's scene (feature `rpiles`, the Asset Studio rock piles
// session, column 26; it turns on `pebbles` and with it the floor pass).
#[cfg(feature = "rpiles")]
pub mod rpiles;
// The dark loam soil's scene (feature `loam`, the Asset Studio soil
// session, column 69; it turns on `pebbles` and with it the floor pass).
#[cfg(feature = "loam")]
pub mod loam;
// The stony soil scar's scene (feature `scar`, Evani.commons column 147, a
// mix laid as an assembly of its finished parts).
#[cfg(feature = "scar")]
pub mod scar;
// The fresh powder snow's scene (feature `snowpowder`, the Asset Studio
// fresh powder session, column 76; it turns on `pebbles` and with it the
// floor pass).
#[cfg(feature = "snowpowder")]
pub mod snowpowder;
// The shrubs' scene (feature `shrubs`, Evani.commons column 101; it turns
// on `pebbles` and with it the floor pass).
#[cfg(feature = "shrubs")]
pub mod shrubs;
// The moss patch's scene (feature `moss`, Evani.commons column 111; it
// turns on `pebbles` and with it the floor pass).
#[cfg(feature = "moss")]
pub mod moss;
// The wave foam's scene (feature `foam`, Evani.commons column 143; it
// turns on `pebbles` for its modules, the floor pass off).
#[cfg(feature = "foam")]
pub mod foam;
// The hedgerow's scene (feature `hedgerow`, Evani.commons column 148; it
// turns on `pebbles` and with it the floor pass).
#[cfg(feature = "hedgerow")]
pub mod hedgerow;
// The pine needles' scene (feature `needlepine`, Evani.commons column 108;
// it turns on `pebbles` and with it the floor pass).
#[cfg(feature = "needlepine")]
pub mod needlepine;
// The pine bark's scene (feature `barkpine`, Evani.commons column 96; it
// turns on `pebbles` and with it the floor pass).
#[cfg(feature = "barkpine")]
pub mod barkpine;
// The oak bark's scene (feature `barkoak`, Evani.commons column 121; it
// turns on `pebbles` and with it the floor pass).
#[cfg(feature = "barkoak")]
pub mod barkoak;

// The volumetric clouds' scene (feature `clouds`, the Asset Studio clouds
// session).
#[cfg(feature = "clouds")]
pub mod clouds;

// The shoreline's scene (feature `shore`, the Asset Studio shorelines
// session; it turns on `facet` for its floor pass).
#[cfg(feature = "shore")]
pub mod shore;
// The ocean waves' scene (feature `owaves`, Evani.commons column 144): in
// the shoreline scene's slot (it turns `shore` on), the spectral sea alone.
#[cfg(feature = "owaves")]
pub mod owaves;
// Oceans built from their blocks (feature `oceans`, Evani.commons column
// 145): in the ocean waves scene's slot (it turns `owaves` on).
#[cfg(feature = "oceans")]
pub mod oceans;

// The canyons' scene (feature `canyon`, the Asset Studio canyons session;
// it turns on `facet` for its floor pass).
#[cfg(feature = "canyon")]
pub mod canyon;

// The office building's scene (feature `office`, the Asset Studio office
// buildings session, column 13; it turns on `facet` for its floor pass).
#[cfg(feature = "office")]
pub mod office;
// The townhouses' scene (feature `townhouse`, the Asset Studio townhouses
// session, column 37): in the office building's slot (it turns `office` on
// for its modules), its own camera, light and placement.
#[cfg(feature = "townhouse")]
pub mod townhouse;
// The apartment building's scene (feature `apartment`, the Asset Studio
// apartment buildings session, column 81): in the office building's slot,
// as the townhouses', its own camera, light and placement.
#[cfg(feature = "apartment")]
pub mod apartment;

// The mountains' scene (feature `mountain`, the Asset Studio mountains
// session, column 19): the massif at the player's scale under a sky.
#[cfg(feature = "mountain")]
pub mod mountain;
#[cfg(feature = "mountains")]
pub mod mountains;
// Mountain ranges built from their blocks (feature `ranges`, Evani.commons
// column 120): in the mountains scene's slot (it turns `mountains` on for
// its modules), the range's land with the massif merged in.
#[cfg(feature = "ranges")]
pub mod ranges;
// The scree slopes' scene (feature `scree`, the Asset Studio scree slopes
// session, column 27): in the mountains scene's slot (it turns `mountain`
// on for its modules), its own camera, light and placements.
#[cfg(feature = "scree")]
pub mod scree;
// The rolling hills' scene (feature `hills`, the Asset Studio rolling hills
// session, column 28): in the mountains scene's slot, as the scree's.
#[cfg(feature = "hills")]
pub mod hills;
// The short grass's scene (feature `sgrass`, the Asset Studio short grass
// session, column 68): in the rolling hills scene's slot (its sky pass).
#[cfg(feature = "sgrass")]
pub mod shortgrass;
// Turf's scene (feature `turf`, Evani.commons column 87, a mix laid as an
// assembly): in the short grass scene's slot, which it takes over.
#[cfg(all(feature = "turf", not(feature = "turf-photoreal")))]
pub mod turf;
// Turf's scene in the photoreal style (feature `turf-photoreal`,
// Evani.commons column 88): in the same slot, in place of the Voxel one.
#[cfg(feature = "turf-photoreal")]
pub mod turf_photoreal;
// The flat terrain's scene (feature `flat`, Asset Studio column 80): the open
// plain from a standing player's eye, in the short grass scene's slot.
#[cfg(feature = "flat")]
pub mod flat;
// The caves' scene (feature `cave`, the Asset Studio caves session, column
// 29): in the mountains scene's slot, as the hills'.
#[cfg(feature = "cave")]
pub mod cave;
// The dynamic sky dome's scene (feature `skydome`, the Asset Studio sky dome
// session, column 21).
#[cfg(all(feature = "skydome", not(feature = "sunmoon")))]
pub mod skydome;
// The sun and moon discs' scene (feature `sunmoon`, the Asset Studio sun and
// moon session, column 38): in the sky dome scene's slot (it turns on
// `skydome`), golden hour over dark fields.
#[cfg(feature = "sunmoon")]
pub mod sunmoon;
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
        #[cfg(all(feature = "oaktree", not(any(feature = "fogstage", feature = "pinetree"))))]
        oaktree::build(kit)?;
        #[cfg(all(feature = "pinetree", not(any(feature = "fogstage", feature = "forest"))))]
        pinetree::build(kit)?;
        #[cfg(all(feature = "forest", not(feature = "fogstage")))]
        forest::build(kit)?;
        #[cfg(feature = "fogstage")]
        fogstage::build(kit)?;
        #[cfg(all(feature = "pebbles", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak", feature = "foam", feature = "hedgerow", feature = "scar"))))]
        pebbles::build(kit)?;
        #[cfg(all(feature = "mrocks", not(feature = "jrocks")))]
        mrocks::build(kit)?;
        #[cfg(feature = "jrocks")]
        jrocks::build(kit)?;
        #[cfg(all(feature = "rrocks", not(any(feature = "mrocks", feature = "jrocks"))))]
        rrocks::build(kit)?;
        #[cfg(all(feature = "rpiles", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks"))))]
        rpiles::build(kit)?;
        #[cfg(all(feature = "loam", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles"))))]
        loam::build(kit)?;
        #[cfg(all(feature = "snowpowder", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam"))))]
        snowpowder::build(kit)?;
        #[cfg(all(feature = "shrubs", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder"))))]
        shrubs::build(kit)?;
        #[cfg(all(feature = "moss", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs"))))]
        moss::build(kit)?;
        #[cfg(all(feature = "needlepine", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss"))))]
        needlepine::build(kit)?;
        #[cfg(all(feature = "barkpine", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine"))))]
        barkpine::build(kit)?;
        #[cfg(all(feature = "barkoak", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine"))))]
        barkoak::build(kit)?;
        #[cfg(all(feature = "foam", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak"))))]
        foam::build(kit)?;
        #[cfg(all(feature = "hedgerow", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak", feature = "foam"))))]
        hedgerow::build(kit)?;
        #[cfg(all(feature = "scar", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak", feature = "foam"))))]
        scar::build(kit)?;
        #[cfg(feature = "clouds")]
        clouds::build(kit)?;
        #[cfg(all(feature = "shore", not(feature = "owaves")))]
        shore::build(kit)?;
        #[cfg(all(feature = "owaves", not(feature = "oceans")))]
        owaves::build(kit)?;
        #[cfg(feature = "oceans")]
        oceans::build(kit)?;
        #[cfg(feature = "canyon")]
        canyon::build(kit)?;
        #[cfg(all(feature = "office", not(any(feature = "townhouse", feature = "apartment"))))]
        office::build(kit)?;
        #[cfg(all(feature = "townhouse", not(feature = "apartment")))]
        townhouse::build(kit)?;
        #[cfg(feature = "apartment")]
        apartment::build(kit)?;
        #[cfg(all(feature = "mountain", not(any(feature = "scree", feature = "hills", feature = "cave", feature = "mountains"))))]
        mountain::build(kit)?;
        #[cfg(all(feature = "mountains", not(any(feature = "scree", feature = "hills", feature = "cave", feature = "ranges"))))]
        mountains::build(kit)?;
        #[cfg(all(feature = "ranges", not(any(feature = "scree", feature = "hills", feature = "cave"))))]
        ranges::build(kit)?;
        #[cfg(all(feature = "scree", not(any(feature = "hills", feature = "cave"))))]
        scree::build(kit)?;
        #[cfg(all(feature = "hills", not(any(feature = "cave", feature = "sgrass"))))]
        hills::build(kit)?;
        #[cfg(all(feature = "sgrass", not(any(feature = "cave", feature = "flat"))))]
        shortgrass::build(kit)?;
        #[cfg(all(feature = "turf", not(any(feature = "cave", feature = "flat", feature = "turf-photoreal"))))]
        turf::build(kit)?;
        #[cfg(all(feature = "turf-photoreal", not(any(feature = "cave", feature = "flat"))))]
        turf_photoreal::build(kit)?;
        #[cfg(feature = "flat")]
        flat::build(kit)?;
        #[cfg(feature = "cave")]
        cave::build(kit)?;
        #[cfg(all(feature = "skydome", not(feature = "sunmoon")))]
        skydome::build(kit)?;
        #[cfg(feature = "sunmoon")]
        sunmoon::build(kit)?;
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
    let Some(mut s) = world.try_res_mut::<ProcScene>() else { return };
    #[cfg(feature = "commons")]
    if off {
        if !s.placements.is_empty() {
            s.clear();
        }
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
        if !roots.is_empty() && roots.iter().all(|r| s.placements.iter().any(|p| p.feature == *r)) {
            return;
        }
        s.clear();
        let (Some(lib), reg) = (world.try_res::<Registry>(), world.res::<evani_core::params::ParamRegistry>()) else { return };
        let n = roots.len() as f32;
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
    #[cfg(not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak", feature = "foam", feature = "hedgerow", feature = "scar")))]
    pebbles::draw(world);
    // The medium rocks' scene takes the pebbles' place (feature `mrocks`),
    // the jagged rock formation's too (feature `jrocks`, which wins over it).
    #[cfg(all(feature = "mrocks", not(feature = "jrocks")))]
    mrocks::draw(world);
    #[cfg(feature = "jrocks")]
    jrocks::draw(world);
    // The rounded river rocks' scene too (feature `rrocks`; the other two
    // win over it).
    #[cfg(all(feature = "rrocks", not(any(feature = "mrocks", feature = "jrocks"))))]
    rrocks::draw(world);
    // The rock pile's scene too (feature `rpiles`; the other three win
    // over it).
    #[cfg(all(feature = "rpiles", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks"))))]
    rpiles::draw(world);
    // The dark loam soil's scene too (feature `loam`; the other four win
    // over it).
    #[cfg(all(feature = "loam", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles"))))]
    loam::draw(world);
    // The fresh powder snow's scene too (feature `snowpowder`; the other
    // five win over it).
    #[cfg(all(feature = "snowpowder", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam"))))]
    snowpowder::draw(world);
    // The shrubs' scene too (feature `shrubs`; the other six win over it).
    #[cfg(all(feature = "shrubs", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder"))))]
    shrubs::draw(world);
    // The moss patch's scene too (feature `moss`; the other seven win over
    // it).
    #[cfg(all(feature = "moss", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs"))))]
    moss::draw(world);
    // The pine needles' scene too (feature `needlepine`; the other eight
    // win over it).
    #[cfg(all(feature = "needlepine", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss"))))]
    needlepine::draw(world);
    // The pine bark's scene too (feature `barkpine`; the other nine win
    // over it).
    #[cfg(all(feature = "barkpine", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine"))))]
    barkpine::draw(world);
    // The oak bark's scene too (feature `barkoak`; the other ten win over
    // it).
    #[cfg(all(feature = "barkoak", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine"))))]
    barkoak::draw(world);
    // The wave foam's scene too (feature `foam`; the other eleven win over
    // it).
    #[cfg(all(feature = "foam", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak"))))]
    foam::draw(world);
    // The hedgerow's scene too (feature `hedgerow`; the other twelve win
    // over it).
    #[cfg(all(feature = "hedgerow", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak", feature = "foam"))))]
    hedgerow::draw(world);
    // The stony soil scar's scene too (feature `scar`; the other twelve win
    // over it).
    #[cfg(all(feature = "scar", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak", feature = "foam"))))]
    scar::draw(world);
}

/// The oak trees scene draws its own (feature `oaktree`; it wins over the
/// other scenes when several are on).
#[cfg(all(feature = "oaktree", not(any(feature = "fogstage", feature = "clouds", feature = "shore", feature = "canyon", feature = "office", feature = "skydome", feature = "mountain", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    #[cfg(not(feature = "pinetree"))]
    oaktree::draw(world);
    // The pine trees scene, in the oak trees scene's slot.
    #[cfg(all(feature = "pinetree", not(feature = "forest")))]
    pinetree::draw(world);
    // The dense forest's scene, in the pine trees scene's slot.
    #[cfg(feature = "forest")]
    forest::draw(world);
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
    #[cfg(not(feature = "owaves"))]
    shore::draw(world);
    // The ocean waves' scene, in the shoreline scene's slot.
    #[cfg(all(feature = "owaves", not(feature = "oceans")))]
    owaves::draw(world);
    // Oceans, in the ocean waves scene's slot.
    #[cfg(feature = "oceans")]
    oceans::draw(world);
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
    #[cfg(not(any(feature = "townhouse", feature = "apartment")))]
    office::draw(world);
    #[cfg(all(feature = "townhouse", not(feature = "apartment")))]
    townhouse::draw(world);
    #[cfg(feature = "apartment")]
    apartment::draw(world);
}

/// The dynamic sky dome's scene draws its own (feature `skydome`; it wins
/// over the other scenes when several are on, the rivers' apart).
#[cfg(all(feature = "skydome", not(any(feature = "river", feature = "sunmoon"))))]
fn draw(world: &mut World) {
    skydome::draw(world);
}

/// The sun and moon discs' scene draws its own (feature `sunmoon`, in the
/// sky dome scene's slot).
#[cfg(all(feature = "sunmoon", not(feature = "river")))]
fn draw(world: &mut World) {
    sunmoon::draw(world);
}

/// The mountains' scene draws its own (feature `mountain`; it wins over
/// the other scenes when several are on, the sky dome's and the rivers'
/// apart).
#[cfg(all(feature = "mountain", not(any(feature = "skydome", feature = "river", feature = "npc"))))]
fn draw(world: &mut World) {
    #[cfg(not(any(feature = "scree", feature = "hills", feature = "cave", feature = "mountains")))]
    mountain::draw(world);
    #[cfg(all(feature = "mountains", not(any(feature = "scree", feature = "hills", feature = "cave", feature = "ranges"))))]
    mountains::draw(world);
    #[cfg(all(feature = "ranges", not(any(feature = "scree", feature = "hills", feature = "cave"))))]
    ranges::draw(world);
    #[cfg(all(feature = "scree", not(any(feature = "hills", feature = "cave"))))]
    scree::draw(world);
    #[cfg(all(feature = "hills", not(any(feature = "cave", feature = "sgrass"))))]
    hills::draw(world);
    #[cfg(all(feature = "sgrass", not(any(feature = "cave", feature = "flat", feature = "turf", feature = "turf-photoreal"))))]
    shortgrass::draw(world);
    #[cfg(all(feature = "turf", not(any(feature = "cave", feature = "flat", feature = "turf-photoreal"))))]
    turf::draw(world);
    #[cfg(all(feature = "turf-photoreal", not(any(feature = "cave", feature = "flat"))))]
    turf_photoreal::draw(world);
    #[cfg(feature = "flat")]
    flat::draw(world);
    #[cfg(feature = "cave")]
    cave::draw(world);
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
    // A community scene's flying camera, and whether it wants the floor.
    #[cfg(feature = "community")]
    let (fly, draw_floor) = (community::camera(world), community::ground(world));
    #[cfg(not(feature = "community"))]
    let draw_floor = true;
    let floor = RenderWorld::material(&world.res::<LookData>(), "ground");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = CameraPose { eye: [0.0, 16.0, 34.0], target: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], fov_y_deg: 50.0 };
    #[cfg(feature = "commons")]
    if let Some(c) = free {
        rw.camera = c;
    }
    #[cfg(feature = "community")]
    if let Some(c) = fly {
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
        // The neutral staging's grey blocks (`stage_set` 1).
        commons::draw_open_air(world, stone);
        commons::draw_scene(world);
    }
}
