//! evani-procedural-lib: the Evani.Dev procedural library's assets, by
//! category (catalog/procedural/library.json; docs/PROCEDURAL.md).
//!
//! Every category and every asset is its own Cargo feature, and a game
//! turns on only what its evani.toml lists (`[modules] procedural =
//! ["terrain", "geometry-cube-cuboid"]`), so nothing else is compiled into
//! its download. [`registry`] holds exactly the compiled-in assets;
//! [`module`] is the engine module that registers their live params, draws
//! the placed CPU assets and hosts the wrapped engine modules.
//!
//! - Built generators: [`geometry`] (cube / cuboid), [`terrain`] (rolling
//!   hills).
//! - Wrapped as they are ([`wrapped`]): the storm sea and ocean (spectral
//!   sea), lakes, ponds, rivers and glass (the nature pass), the sky dome,
//!   short grass, long grass and wheat (evani-grass).
//! - Every other listed asset: a placeholder made from its name
//!   (generated.rs, written by tools/procedural/gen_library.py), replaced
//!   one by one by category workers ([`template`] is the asset to copy).

/// One basic generator ([`evani_procedural::FnAsset`]) registered behind
/// its own Cargo feature: `basic!(r, "<feature>", "<category>", "<id>",
/// "<name>", "<material>", [params], |v: &Values, seed: u32| -> Output)`.
/// The function is a plain (non-capturing) closure, so each asset is its own
/// code, compiled only with its feature.
macro_rules! basic {
    ($r:expr, $feat:literal, $cat:literal, $id:literal, $name:literal, $mat:literal, [$($p:expr),* $(,)?], $make:expr) => {
        #[cfg(feature = $feat)]
        {
            const PARAMS: &[evani_procedural::ParamSpec] = &[$($p),*];
            $r.add(Box::new(evani_procedural::FnAsset { info: evani_procedural::AssetInfo::cpu($cat, $id, $name).material($mat), params: PARAMS, make: $make }));
        }
    };
}

pub mod clock;
pub mod geometry;
mod generated;
#[cfg(feature = "cat-effects")]
pub mod effects;
#[cfg(feature = "cat-textures")]
pub mod textures;
#[cfg(feature = "cat-agriculture")]
pub mod agriculture;
#[cfg(feature = "cat-sky")]
pub mod sky;
#[cfg(feature = "sky-volumetric-looking-clouds")]
pub mod clouds;
// The distance fog's depth-based height fog (Asset Studio column 77).
#[cfg(feature = "sky-distance-fog")]
pub mod fog;
// The ground mist's marched low layer (Evani.commons column 205).
#[cfg(feature = "sky-ground-mist")]
pub mod mist;
// The dynamic sky dome's photoreal recipe (Asset Studio column 21).
#[cfg(feature = "sky-dynamic-sky-dome")]
pub mod skydome;
// The sun and moon discs' photoreal recipe (Asset Studio column 38).
#[cfg(feature = "sky-sun-and-moon-discs")]
pub mod sunmoon;
#[cfg(feature = "cat-water")]
pub mod water;
#[cfg(feature = "water-shorelines")]
pub mod shore;
// The river valley (the Asset Studio rivers session, column 20).
#[cfg(feature = "water-rivers")]
pub mod river;
// The wave foam (Evani.commons column 143, photoreal).
#[cfg(feature = "water-wave-foam")]
pub mod foam;
// Oceans built from their blocks (Evani.commons column 145, photoreal).
#[cfg(feature = "water-oceans")]
pub mod oceans;
#[cfg(feature = "cat-trees")]
pub mod trees;
// The photoreal oak (the Asset Studio oak session); the rivers' bank oaks
// are grown by it too.
#[cfg(any(feature = "trees-oak-trees", feature = "water-rivers"))]
pub mod oak;
#[cfg(feature = "cat-vegetation")]
pub mod vegetation;
// The vines in the Gothic Hand-Drawn style (Evani.commons column 173).
#[cfg(feature = "vegetation-vines")]
pub mod vines;
// The bushes in the Gothic Hand-Drawn style (Evani.commons column 193).
#[cfg(feature = "vegetation-bushes")]
pub mod bushes;
#[cfg(feature = "cat-rocks")]
pub mod rocks;
// The pebbles' stones and their group (the Asset Studio pebbles session).
#[cfg(feature = "rocks-pebbles")]
pub mod pebbles;
// The medium rocks' group of broken rock (the Asset Studio medium rocks
// session, column 23).
#[cfg(feature = "rocks-medium-rocks")]
pub mod medium_rocks;
// The jagged rock formation's blades, spires and rubble (the Asset Studio
// jagged rock formations session, column 24). The scree slopes' stones are
// its blades too (column 27): built for either, its formation only for its
// own asset.
#[cfg(any(feature = "rocks-jagged-rock-formations", feature = "rocks-scree-slopes", feature = "terrain-caves"))]
#[cfg_attr(not(feature = "rocks-jagged-rock-formations"), allow(dead_code))]
pub mod jagged_rocks;
// The caves' limestone passage (the Asset Studio caves session, column 29);
// its fallen stones are the jagged rock formation's broken stones.
#[cfg(feature = "terrain-caves")]
pub mod caves;
// The scree slopes' talus under its rock wall (the Asset Studio scree slopes
// session, column 27).
#[cfg(feature = "rocks-scree-slopes")]
pub mod scree;
// The rounded river rocks' group of water-polished stones (the Asset Studio
// rounded river rocks session, column 25).
#[cfg(feature = "rocks-rounded-river-rocks")]
pub mod river_rocks;
// The rock piles (the Asset Studio rock piles session, column 26).
#[cfg(feature = "rocks-rock-piles")]
pub mod rock_piles;
// The shrub group (Evani.commons column 101, photoreal).
#[cfg(feature = "vegetation-shrubs")]
pub mod shrubs;
// The hedgerow (Evani.commons column 148, photoreal).
#[cfg(feature = "trees-hedgerows")]
pub mod hedgerows;
// The moss patch (Evani.commons column 111, photoreal).
#[cfg(feature = "vegetation-moss-patches")]
pub mod moss;
// The same moss patch's Gothic Hand-Drawn item: a raised patch of dark earth
// with frosted moss cushions and the plants between them, drawn in ink and
// wash (Evani.commons column 210).
#[cfg(feature = "vegetation-moss-patches")]
pub mod moss_gothic;
// The dark loam soil heap (the Asset Studio soil session, column 69).
#[cfg(feature = "material-soil-dark-loam")]
pub mod soil;
// The fresh powder snow heap (the Asset Studio fresh powder session, column
// 76).
#[cfg(feature = "material-snow-fresh-powder")]
pub mod snow;
// The pine bark slab (Evani.commons column 96).
#[cfg(feature = "material-bark-pine")]
pub mod pine_bark;
// The cut pine twig of pine needles (Evani.commons column 108, photoreal).
#[cfg(feature = "material-needles-pine")]
pub mod pine_needles;
// The paints the two pine blocks lend what is built from them (Evani.commons
// column 98, Pine trees).
#[cfg(any(feature = "material-bark-pine", feature = "material-needles-pine"))]
pub mod pine_paint;
// The photoreal pine trees, built from the pine bark and needles blocks
// (Evani.commons column 98).
#[cfg(feature = "trees-pine-trees")]
pub mod pine;
// The dense forest's needle floor, its trees the Pine trees block scattered
// over it (Evani.commons column 99).
#[cfg(feature = "trees-dense-forest-clusters")]
pub mod forest;
// The thick chunk of oak bark (Evani.commons column 121, photoreal).
#[cfg(feature = "material-bark-oak")]
pub mod oak_bark;
// The tipped heap of beach sand (Evani.commons column 151, photoreal).
#[cfg(feature = "material-sand-beach")]
pub mod sand;
// The length of steel rail (Evani.commons column 156, Gothic Hand-Drawn).
#[cfg(feature = "material-steel-rail")]
pub mod steel_rail;
// The slab of cracked asphalt (Evani.commons column 164, Gothic Hand-Drawn).
#[cfg(feature = "material-asphalt-cracked")]
pub mod asphalt;
// The block of smooth concrete with its Gothic niche (Evani.commons column
// 190, Gothic Hand-Drawn).
#[cfg(feature = "material-concrete-smooth")]
pub mod concrete_gothic;
// The square of flagstone paving (Evani.commons column 187, Gothic Hand-Drawn).
#[cfg(feature = "material-flagstone-paving")]
pub mod flagstone;
// The cut sprig of oak leaves drawn in ink (Evani.commons column 207, Gothic
// Hand-Drawn).
#[cfg(feature = "material-leaves-oak")]
pub mod oak_leaves_gothic;
/// The distance fog's scene params for art style `style` ([`fog::recipe`]),
/// empty when this build has no distance fog: the render app's fog staging
/// calls it in every Evani.commons build, most of which list another asset.
pub fn fog_recipe(style: &str) -> Vec<(String, evani_core::params::ParamValue)> {
    #[cfg(feature = "sky-distance-fog")]
    return fog::recipe(style);
    #[cfg(not(feature = "sky-distance-fog"))]
    {
        let _ = style;
        Vec::new()
    }
}

/// The ground mist's scene params for art style `style` ([`mist::recipe`]),
/// empty when this build has no ground mist: the staging sets them as a game
/// in that style would.
pub fn mist_recipe(style: &str) -> Vec<(String, evani_core::params::ParamValue)> {
    #[cfg(feature = "sky-ground-mist")]
    return mist::recipe(style);
    #[cfg(not(feature = "sky-ground-mist"))]
    {
        let _ = style;
        Vec::new()
    }
}

// Fine blocks (WK10): the OctoFight courtyard art crate's voxel kernel,
// palette and objects, and the five courtyard scenes built from them. The
// art crate's files name each other `crate::vox` and `crate::pal`;
// these imports give them the same paths here.
#[cfg(feature = "fine-blocks")]
pub mod fine_blocks;
#[cfg(feature = "fine-blocks")]
use fine_blocks::{pal, vox};
/// The catalogue-material items packed by Evani.commons (`material-<name>`: the
/// heap of a catalogue material, drawn by the proc-field kit, not registered in
/// [`registry`]): the feature keys compiled into this build.
pub const MATERIAL_ITEMS: &[&str] = &[
    #[cfg(feature = "material-soil-dark-loam")]
    "material-soil-dark-loam",
    #[cfg(feature = "material-snow-fresh-powder")]
    "material-snow-fresh-powder",
    #[cfg(feature = "material-bark-pine")]
    "material-bark-pine",
    #[cfg(feature = "material-needles-pine")]
    "material-needles-pine",
    #[cfg(feature = "material-bark-oak")]
    "material-bark-oak",
    #[cfg(feature = "material-sand-beach")]
    "material-sand-beach",
    #[cfg(feature = "material-steel-rail")]
    "material-steel-rail",
    #[cfg(feature = "material-asphalt-cracked")]
    "material-asphalt-cracked",
    #[cfg(feature = "material-concrete-smooth")]
    "material-concrete-smooth",
    #[cfg(feature = "material-flagstone-paving")]
    "material-flagstone-paving",
    #[cfg(feature = "material-leaves-oak")]
    "material-leaves-oak",
];

/// The heap geometry of material item `key` at the seed and mesh density the
/// Evani.commons field uses (the High tier, density 1), or `None` when `key`
/// is no material item compiled into this build. `commons stats` counts it.
#[allow(unused_variables)]
pub fn material_heap(key: &str) -> Option<Vec<evani_procedural::Part>> {
    #[cfg(feature = "material-soil-dark-loam")]
    if key == "material-soil-dark-loam" {
        return Some(soil::heap(soil::RADIUS, soil::HEIGHT, 69, 1.0));
    }
    #[cfg(feature = "material-snow-fresh-powder")]
    if key == "material-snow-fresh-powder" {
        return Some(snow::heap(snow::RADIUS, snow::HEIGHT, 76, 1.0));
    }
    #[cfg(feature = "material-bark-pine")]
    if key == "material-bark-pine" {
        return Some(pine_bark::piece(pine_bark::SEED, 1.0));
    }
    #[cfg(feature = "material-needles-pine")]
    if key == "material-needles-pine" {
        return Some(pine_needles::twig(pine_needles::SEED, 1.0));
    }
    #[cfg(feature = "material-bark-oak")]
    if key == "material-bark-oak" {
        return Some(oak_bark::piece(oak_bark::SEED, 1.0));
    }
    #[cfg(feature = "material-sand-beach")]
    if key == "material-sand-beach" {
        return Some(sand::heap(sand::RADIUS, sand::HEIGHT, sand::SEED, 1.0));
    }
    #[cfg(feature = "material-steel-rail")]
    if key == "material-steel-rail" {
        return Some(steel_rail::piece(steel_rail::SEED, 1.0));
    }
    #[cfg(feature = "material-asphalt-cracked")]
    if key == "material-asphalt-cracked" {
        return Some(asphalt::piece(asphalt::SEED, 1.0));
    }
    #[cfg(feature = "material-concrete-smooth")]
    if key == "material-concrete-smooth" {
        return Some(concrete_gothic::piece(concrete_gothic::SEED, 1.0));
    }
    #[cfg(feature = "material-flagstone-paving")]
    if key == "material-flagstone-paving" {
        return Some(flagstone::piece(flagstone::SEED, 1.0));
    }
    #[cfg(feature = "material-leaves-oak")]
    if key == "material-leaves-oak" {
        return Some(oak_leaves_gothic::sprig(oak_leaves_gothic::SEED, 1.0));
    }
    None
}

// Turf, a mix laid as an assembly of its finished parts, in two styles: the
// voxel dark loam and the short grass (Evani.commons column 87, the Voxel
// style), and the dark loam's paint and the short grass (column 88, the
// photoreal style).
#[cfg(feature = "mix-turf")]
pub mod turf;
// Stony soil scar, a mix laid as an assembly of its finished parts: the
// dark loam's paint on a steep bank and the medium rocks sunk into it
// (Evani.commons column 147, the photoreal style).
#[cfg(feature = "mix-stony-scar")]
pub mod stony_scar;
// Alpine meadow, a mix laid as an assembly of its finished parts: the short
// grass, the shrubs and the moss patches in one mountain meadow
// (Evani.commons column 155, the photoreal style).
#[cfg(feature = "mix-alpine-meadow")]
pub mod alpine_meadow;

/// The mixes compiled into this build (`mix-<name>`: a mix of the block tree,
/// laid from its finished parts; not registered in [`registry`]).
pub const MIX_ITEMS: &[&str] = &[
    #[cfg(feature = "mix-turf")]
    "mix-turf",
    #[cfg(feature = "mix-stony-scar")]
    "mix-stony-scar",
    #[cfg(feature = "mix-alpine-meadow")]
    "mix-alpine-meadow",
];

/// The laid geometry of mix item `key` in art style `style` (`None`: the
/// style the build lays it in) that `commons stats` counts, or `None` when
/// `key` is no mix compiled into this build; an error names a style it has
/// no laying for.
#[allow(unused_variables)]
pub fn mix_parts(key: &str, style: Option<&str>) -> Option<Result<Vec<evani_procedural::Part>, String>> {
    #[cfg(feature = "mix-turf")]
    if key == turf::KEY {
        return Some(turf::parts(style));
    }
    #[cfg(feature = "mix-stony-scar")]
    if key == stony_scar::KEY {
        return Some(stony_scar::parts(style));
    }
    #[cfg(feature = "mix-alpine-meadow")]
    if key == alpine_meadow::KEY {
        return Some(alpine_meadow::parts(style));
    }
    None
}

/// The blocks a mix item is laid from (its parts, in the tree's order) and
/// the engine module that draws its module-drawn part (`None`: no such part).
pub fn mix_blocks(key: &str) -> Option<(&'static [&'static str], Option<&'static str>)> {
    #[cfg(feature = "mix-turf")]
    if key == turf::KEY {
        return Some((&[turf::GRASS, turf::SOIL], Some("grass")));
    }
    #[cfg(feature = "mix-stony-scar")]
    if key == stony_scar::KEY {
        return Some((&[stony_scar::SOIL, stony_scar::ROCKS], None));
    }
    #[cfg(feature = "mix-alpine-meadow")]
    if key == alpine_meadow::KEY {
        return Some((&[alpine_meadow::GRASS, alpine_meadow::SHRUBS, alpine_meadow::MOSS], Some("grass")));
    }
    let _ = key;
    None
}

/// A material item's heap in art style `style`: dark loam in the Voxel style
/// (`WK08`, Asset Studio column 83) is its block of cubes
/// (`soil::voxel::block`); in the Gothic style (`WK16`, column 183) the heap
/// in its Gothic paint (`soil::gothic::heap`); every other style is
/// [`material_heap`].
pub fn material_heap_styled(key: &str, style: &str) -> Option<Vec<evani_procedural::Part>> {
    #[cfg(feature = "material-soil-dark-loam")]
    if key == "material-soil-dark-loam" && style == "WK08" {
        return Some(soil::voxel::block(soil::voxel::CELLS, soil::voxel::SIZE, 83));
    }
    // In the Gothic Hand-Drawn style (`WK16`, column 183) it is the same heap
    // in its Gothic paint: the same triangles as [`material_heap`].
    #[cfg(feature = "material-soil-dark-loam")]
    if key == "material-soil-dark-loam" && style == "WK16" {
        return Some(soil::gothic::heap(soil::RADIUS, soil::HEIGHT, 69, 1.0));
    }
    let _ = style;
    material_heap(key)
}
#[cfg(feature = "cat-roads")]
pub mod roads;
// The concrete road in the Gothic Hand-Drawn style (Evani.commons column 150).
#[cfg(feature = "roads-concrete-roads")]
pub mod concrete_road;
// The drainage grate in the Gothic Hand-Drawn style (Evani.commons column 167).
#[cfg(feature = "city-drainage-grates")]
pub mod drain_grate;
#[cfg(feature = "cat-buildings")]
pub mod buildings;
#[cfg(feature = "cat-architecture")]
pub mod architecture;
#[cfg(feature = "cat-furniture")]
pub mod furniture;
#[cfg(feature = "cat-props")]
pub mod props;
#[cfg(feature = "cat-industrial")]
pub mod industrial;
#[cfg(feature = "cat-city")]
pub mod city;
// The electricity poles in the Gothic Hand-Drawn style (Evani.commons column 161).
#[cfg(feature = "city-electricity-poles")]
pub mod electricity_poles;
// The flower beds in the Gothic Hand-Drawn style (Evani.commons column 172).
#[cfg(feature = "vegetation-flower-beds")]
pub mod flower_beds;
// The bollards in the Gothic Hand-Drawn style (Evani.commons column 166).
#[cfg(feature = "city-bollards")]
pub mod bollards;
#[cfg(feature = "cat-vehicles")]
pub mod vehicles;
// The bicycle in the Gothic Hand-Drawn style (Evani.commons column 163).
#[cfg(feature = "vehicles-bicycles")]
pub mod bicycle;
#[cfg(feature = "cat-aircraft")]
pub mod aircraft;
#[cfg(feature = "cat-boats")]
pub mod boats;
#[cfg(feature = "cat-humans")]
pub mod humans;
#[cfg(feature = "cat-clothing")]
pub mod clothing;
#[cfg(feature = "cat-animals")]
pub mod animals;
#[cfg(feature = "cat-weapons")]
pub mod weapons;
pub mod template;
pub mod terrain;
// The flat terrain and its open plain (Asset Studio column 80).
#[cfg(feature = "terrain-flat-terrain")]
pub mod flat;
// The red-rock canyons (the Asset Studio canyons session, column 12).
#[cfg(feature = "terrain-canyons")]
pub mod canyon;
// The photoreal mountain massif (the Asset Studio mountains session, column 19).
#[cfg(feature = "terrain-mountains")]
pub mod mountain;
// Mountain ranges built from their blocks, the Mountains massif merged in
// as their central peak (Evani.commons column 120).
#[cfg(feature = "terrain-mountain-ranges")]
pub mod ranges;
// The photoreal office building (the Asset Studio office buildings session,
// column 13).
#[cfg(feature = "buildings-office-buildings")]
pub mod office;
// The photoreal terrace of townhouses (the Asset Studio townhouses session,
// column 37).
#[cfg(feature = "buildings-townhouses")]
pub mod townhouse;
// The townhouses in the Gothic Hand-Drawn style (Evani.commons column 159):
// the same asset's second native style, WK16.
#[cfg(feature = "buildings-townhouses")]
pub mod townhouse_gothic;
// The shops in the Gothic Hand-Drawn style (Evani.commons column 160).
#[cfg(feature = "buildings-shops")]
pub mod shop_gothic;
// The photoreal NPC line-up (the Asset Studio full NPC body variations
// session, column 22).
#[cfg(feature = "humans-full-npc-body-variations")]
pub mod npc;
// The photoreal apartment block (the Asset Studio apartment buildings
// sessions, columns 14 and 81).
#[cfg(feature = "buildings-apartment-buildings")]
pub mod apartment;
// The apartment building in the Gothic Hand-Drawn style (Evani.commons
// column 170): the library's default; the photoreal block behind its
// `photoreal` param.
#[cfg(feature = "buildings-apartment-buildings")]
pub mod apartment_gothic;
// The balcony in the Gothic Hand-Drawn style (Evani.commons column 171):
// the library's default; the plain slab balcony behind its `photoreal`
// param.
#[cfg(feature = "architecture-balconies")]
pub mod balcony_gothic;
// The walls in the Gothic Hand-Drawn style (Evani.commons column 175): the
// library's default; the plain brick wall behind its `photoreal` param.
#[cfg(feature = "architecture-walls")]
pub mod wall_gothic;
// The castles in the Gothic Hand-Drawn style (Evani.commons column 199): the
// library's default; the plain castle behind its `photoreal` param.
#[cfg(feature = "buildings-castles")]
pub mod castle_gothic;
// The large boulders in the Gothic Hand-Drawn style (Evani.commons column
// 194): the library's default; the plain boulder behind its `photoreal` param.
#[cfg(feature = "rocks-large-boulders")]
pub mod boulders_gothic;
// The columns in the Gothic Hand-Drawn style (Evani.commons column 197): the
// library's default; the plain fluted column behind its `photoreal` param.
#[cfg(feature = "architecture-columns")]
pub mod column_gothic;
pub mod wrapped;
// Which engine module draws an asset (the sky dome, grass, water; the discs'
// sky part), and installing it as a game does (Evani.commons' render app).
pub mod hosts;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod realism_tests;
// The building-block graph (catalog/procedural/blocks.json): ids, whys, no cycles.
#[cfg(test)]
mod blocks_tests;
// The same graph, typed, as engine data (feature `compose`; written by
// tools/procedural/gen_blocks.mjs).
#[cfg(any(test, feature = "compose"))]
#[rustfmt::skip]
pub mod blocks_table;
#[cfg(test)]
mod compose_tests;
// The registry's worked example: the oak through discover, configure,
// execute, validate and reproduce (docs/COMMONS_REGISTRY.md).
#[cfg(test)]
#[cfg(all(feature = "manifest", feature = "trees-oak-trees"))]
mod registry_tests;

/// The world resource that assembles each placed asset from its typed
/// building-block links ([`evani_procedural::compose`]): add it with
/// `ctx.resource(evani_procedural_lib::composition())`.
#[cfg(feature = "compose")]
pub fn composition() -> evani_procedural::compose::Composition {
    evani_procedural::compose::Composition { graph: &blocks_table::GRAPH, surface: linked::surface }
}

// Assembling an asset from its linked library blocks, each in its folded
// version (the Turf mix's loam paint and short grass, the sky dome's and the
// distance fog's recipes), for a scene or game that draws the asset itself.
#[cfg(any(test, feature = "compose"))]
pub mod linked;

pub use evani_procedural as base;
use evani_procedural::{ProcModule, Registry};

#[cfg(feature = "host-grass")]
pub use evani_grass;
#[cfg(feature = "host-nature")]
pub use evani_material_nature;
#[cfg(feature = "host-sky")]
pub use evani_material_proc;

/// Every category and asset compiled into this build.
pub fn registry() -> Registry {
    let mut r = Registry::new();
    generated::categories(&mut r);
    #[cfg(feature = "geometry-cube-cuboid")]
    r.add(Box::new(geometry::CubeCuboid));
    #[cfg(feature = "terrain-rolling-hills")]
    r.add(Box::new(terrain::RollingHills));
    // Batch A and B, the basic generators (one feature each).
    #[cfg(feature = "cat-geometry")]
    geometry::register(&mut r);
    #[cfg(feature = "cat-terrain")]
    terrain::register(&mut r);
    #[cfg(feature = "cat-rocks")]
    rocks::register(&mut r);
    #[cfg(feature = "cat-vegetation")]
    vegetation::register(&mut r);
    #[cfg(feature = "cat-trees")]
    trees::register(&mut r);
    #[cfg(feature = "cat-water")]
    water::register(&mut r);
    #[cfg(feature = "cat-sky")]
    sky::register(&mut r);
    #[cfg(feature = "cat-agriculture")]
    agriculture::register(&mut r);
    #[cfg(feature = "cat-textures")]
    textures::register(&mut r);
    #[cfg(feature = "cat-effects")]
    effects::register(&mut r);
    #[cfg(feature = "cat-roads")]
    roads::register(&mut r);
    #[cfg(feature = "cat-buildings")]
    buildings::register(&mut r);
    #[cfg(feature = "cat-architecture")]
    architecture::register(&mut r);
    #[cfg(feature = "cat-furniture")]
    furniture::register(&mut r);
    #[cfg(feature = "cat-props")]
    props::register(&mut r);
    #[cfg(feature = "cat-industrial")]
    industrial::register(&mut r);
    #[cfg(feature = "cat-city")]
    city::register(&mut r);
    #[cfg(feature = "cat-vehicles")]
    vehicles::register(&mut r);
    #[cfg(feature = "cat-aircraft")]
    aircraft::register(&mut r);
    #[cfg(feature = "cat-boats")]
    boats::register(&mut r);
    #[cfg(feature = "cat-humans")]
    humans::register(&mut r);
    #[cfg(feature = "cat-clothing")]
    clothing::register(&mut r);
    #[cfg(feature = "cat-animals")]
    animals::register(&mut r);
    #[cfg(feature = "cat-weapons")]
    weapons::register(&mut r);
    // The OctoFight castle-courtyard scenes, in fine blocks (WK10).
    #[cfg(feature = "fine-blocks")]
    fine_blocks::register(&mut r);
    wrapped::register(&mut r);
    generated::placeholders(&mut r);
    r
}

/// The procedural module over [`registry`], hosting the wrapped modules
/// this build needs (the grass and the nature pass; the sky dome is the
/// kit's to install). Add it after the render module; an app that adds a
/// wrapped module itself says so with `.hosted_elsewhere(&["nature"])`.
pub fn module() -> ProcModule {
    #[allow(unused_mut)]
    let mut m = ProcModule::new(registry());
    #[cfg(feature = "host-nature")]
    {
        m = m.host("nature", Box::new(evani_material_nature::NatureModule::new()));
    }
    // The shoreline (a CPU asset) draws its water with the nature pass.
    #[cfg(feature = "water-shorelines")]
    {
        m = m.host_always("nature", Box::new(evani_material_nature::NatureModule::new()));
    }
    // So do the rivers (a CPU valley), and their banks' long grass is
    // evani-grass's.
    #[cfg(feature = "water-rivers")]
    {
        m = m.host_always("nature", Box::new(evani_material_nature::NatureModule::new()));
        m = m.host_always("grass", Box::new(evani_grass::GrassModule::new()));
    }
    // The mountains' meadows round a player: evani-grass (opt-in).
    #[cfg(feature = "mountain-grass")]
    {
        m = m.host_always("grass", Box::new(evani_grass::GrassModule::new()));
    }
    #[cfg(feature = "host-grass")]
    {
        m = m.host("grass", Box::new(evani_grass::GrassModule::new()));
    }
    // The volumetric clouds draw themselves: a ray-marched volume.
    #[cfg(feature = "sky-volumetric-looking-clouds")]
    {
        m = m.host_drawing("clouds", &[clouds::FEATURE], Box::new(clouds::CloudVolume::new()));
    }
    // So does the distance fog: one full-screen pass over the scene's depth.
    #[cfg(feature = "sky-distance-fog")]
    {
        m = m.host_drawing("fog", &[fog::FEATURE], Box::new(fog::DistanceFog::new()));
    }
    // The ground mist's pass (off until its density is above 0; its puffs
    // are still the CPU mesh, so it is hosted, not drawn by the host).
    #[cfg(feature = "sky-ground-mist")]
    {
        m = m.host_always("mist", Box::new(mist::GroundMist::new()));
    }
    m
}

#[cfg(test)]
mod material_item_tests {
    /// Every material item compiled in has a heap, so `commons stats` counts it natively (and one that is not compiled in has none).
    #[test]
    fn a_material_item_has_a_counted_heap_and_others_have_none() {
        for key in super::MATERIAL_ITEMS {
            let parts = super::material_heap(key).unwrap_or_else(|| panic!("{key} has no heap"));
            let tris: u64 = parts.iter().map(|p| u64::from(p.mesh.triangles())).sum();
            assert!(tris > 1000, "{key}: {tris} triangles");
        }
        assert!(super::material_heap("rocks-pebbles").is_none());
        assert!(super::material_heap("material-no-such-heap").is_none());
    }
}
