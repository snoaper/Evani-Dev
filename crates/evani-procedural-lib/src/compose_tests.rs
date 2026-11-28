//! Composition from the catalogue's typed building-block links
//! (`blocks_table`, written by tools/procedural/gen_blocks.mjs from
//! catalog/procedural/blocks.json): a landscape with snow and moss is ONE
//! mesh with layered materials, and only scatter links make instances.

use evani_procedural::compose::{self, assemble, Join, Kind, Options};
use evani_procedural::geo;
use evani_procedural::surface::Surface;
use evani_procedural::{Output, Part};
use serde_json::Value;

use crate::blocks_table::GRAPH;

const BLOCKS: &str = include_str!("../../../catalog/procedural/blocks.json");
/// Granite grey (a catalogue row, as in evani-procedural's presets).
const GRANITE: Surface = Surface::hex("060003dd9c9c9a5c5c5ee8e6e099001a980099000000005d0000000000000000", 0.6, 0.0);

/// A stand-in massif: a 400 m square of ground rising to a 60 m dome, with
/// a rough hollowed flank, as ONE surfaced part (the landscape's ground).
fn massif() -> Output {
    let m = geo::height_grid([400.0, 400.0], 64, |x, z| {
        let r = (x * x + z * z).sqrt() / 200.0;
        60.0 * (1.0 - r.min(1.0)).powf(1.5) + 2.0 * (x * 0.07).sin() * (z * 0.05).cos()
    });
    Output::Parts(vec![Part::surfaced(m, GRANITE)])
}

fn scatter_blocks(id: &str, out: &mut Vec<&'static str>) {
    for e in GRAPH.edges(id) {
        match e.kind {
            Kind::Scatter(_) => out.push(e.block),
            Kind::Layer(_) | Kind::Base(Join::Merge | Join::Part) if e.block.starts_with("planned:") => scatter_blocks(e.block, out),
            _ => {}
        }
    }
}

#[test]
fn a_landscape_with_snow_and_moss_assembles_as_one_mesh_with_layered_materials() {
    let before = massif();
    assert_eq!(before.meshes().len(), 1);
    let a = assemble(&GRAPH, "terrain-mountains", before, &mut |_| None, &Options::default());
    // One mesh: the snow and the moss are material layers on it, not meshes.
    assert_eq!(a.meshes(), 1, "{:?}", a.missing);
    let layers = a.material_layers();
    assert_eq!(layers, vec![vec!["snow", "growth"]], "snow and moss (growth) are condition layers on the one surface");
    let drawn: Vec<&str> = a.layers.iter().filter(|l| l.drawn).map(|l| l.block).collect();
    assert_eq!(drawn, vec!["vegetation-moss-patches", "material:ground.snow.fresh"]);
    // The moss sits inside the alpine meadow's mask, the snow high and flat.
    let moss = a.layers.iter().find(|l| l.block == "vegetation-moss-patches").map(|l| l.mask.len());
    assert_eq!(moss, Some(4), "meadow (height band, slope) + moss (low, concave)");
    for l in a.layers.iter().filter(|l| l.drawn) {
        assert!(l.coverage > 0.0 && l.coverage < 0.6, "{} covers part of the ground: {}", l.block, l.coverage);
    }
    // Only scatter links make instances.
    let mut allowed = Vec::new();
    scatter_blocks("terrain-mountains", &mut allowed);
    assert!(!a.instances.is_empty());
    for i in &a.instances {
        assert!(allowed.contains(&i.block), "{} is not a scatter link", i.block);
    }
    for not in ["material:ground.snow.fresh", "vegetation-moss-patches", "sky-dynamic-sky-dome", "rocks-scree-slopes"] {
        assert!(!a.instances.iter().any(|i| i.block == not), "{not} made instances");
    }
    // Base parts draw on their own; with scatter off there are no instances and still one mesh.
    assert_eq!(a.parts, vec!["rocks-scree-slopes", "sky-dynamic-sky-dome", "sky-distance-fog"]);
    let bare = assemble(&GRAPH, "terrain-mountains", massif(), &mut |_| None, &Options { max_instances: 0, ..Options::default() });
    assert!(bare.instances.is_empty());
    assert_eq!(bare.meshes(), 1);
    assert_eq!(bare.material_layers(), layers);
    // Short grass only grows inside the alpine meadow's band (height 0.15..0.6, soft edge 0.15 of the range).
    let (lo, hi) = (0.0f32, 60.0 + 2.0);
    for g in a.instances.iter().filter(|i| i.block == "vegetation-short-grass") {
        let h = (g.position[1] - lo) / (hi - lo);
        assert!((0.05..=0.7).contains(&h), "short grass at height fraction {h}");
    }
    // Deterministic.
    assert_eq!(a, assemble(&GRAPH, "terrain-mountains", massif(), &mut |_| None, &Options::default()));
}

#[test]
fn the_engine_table_matches_the_catalogue_link_for_link() {
    let blocks: Value = serde_json::from_str(BLOCKS).unwrap();
    let needs = blocks["needs"].as_object().unwrap();
    assert_eq!(GRAPH.nodes.len(), needs.len(), "run node tools/procedural/gen_blocks.mjs");
    for (id, list) in needs {
        let edges = GRAPH.edges(id);
        let list = list.as_array().unwrap();
        assert_eq!(edges.len(), list.len(), "{id}");
        for (e, x) in edges.iter().zip(list) {
            assert_eq!(e.block, x["block"].as_str().unwrap(), "{id}");
            let kind = match e.kind {
                Kind::Layer(_) => "layer",
                Kind::Scatter(_) => "scatter",
                Kind::Base(_) => "base",
            };
            assert_eq!(kind, x["kind"].as_str().unwrap(), "{id} -> {}", e.block);
        }
    }
}

#[cfg(feature = "terrain-mountains")]
#[test]
fn the_real_mountain_takes_its_layers_without_a_new_mesh() {
    use evani_procedural::Values;
    let r = crate::registry();
    let Some(m) = r.get("terrain-mountains") else { panic!("compiled in") };
    let v = Values::defaults(&evani_procedural::Registry::specs(m));
    let out = m.generate(&v, 1, evani_procedural::style::REALISM);
    let before = out.meshes().len();
    let a = assemble(&GRAPH, "terrain-mountains", out, &mut |_| None, &Options { max_instances: 0, ..Options::default() });
    assert_eq!(a.meshes(), before, "layers add no meshes");
    // Drawn from its blocks the land is in height bands, so the snow and
    // the moss are laid band by band: the snow on the high land only, the
    // moss on the meadows' bands, the low land bare of snow.
    let layers = a.material_layers();
    assert!(layers.iter().any(|l| l.contains(&"snow")), "{layers:?}");
    assert!(layers.iter().any(|l| l.contains(&"growth")), "{layers:?}");
    assert!(layers.iter().any(|l| !l.contains(&"snow")), "the low land carries no snow");
    let Output::Parts(ps) = &a.output else { panic!("parts") };
    let mid = |p: &Part| p.mesh.vertices.iter().map(|v| v[1]).sum::<f32>() / p.mesh.vertices.len().max(1) as f32;
    let (snowy, bare): (Vec<&Part>, Vec<&Part>) = ps.iter().partition(|p| p.surface.is_some_and(|s| compose::conditions_of(&s).contains(&"snow")));
    let low_snow = snowy.iter().map(|p| mid(p)).fold(f32::MAX, f32::min);
    let high_bare = bare.iter().map(|p| mid(p)).fold(f32::MIN, f32::max);
    assert!(low_snow > 450.0, "snow no lower than the upper slopes: {low_snow} m");
    assert!(high_bare > 0.0);
}

/// A parent in two painted parts, a low and a high half: a layer masked to
/// the high ground lies on the high part only; scattered round a point, the
/// copies lie within its radius at the link's density.
#[test]
fn a_banded_parent_takes_a_height_layer_part_by_part_and_scatters_round_a_point() {
    let low = geo::height_grid([400.0, 200.0], 32, |_, _| 0.0);
    let mut high = geo::height_grid([400.0, 200.0], 32, |_, _| 60.0);
    geo::transform(&mut high, [1.0; 3], [0.0, 0.0, 200.0]);
    let parent = Output::Parts(vec![Part::surfaced(low, GRANITE), Part::surfaced(high, GRANITE)]);
    let a = compose::assemble_near(&GRAPH, "terrain-mountains", parent, &mut |_| None, &compose::Build::open(), &Options::default(), ([0.0, 0.0], 60.0));
    let layers = a.material_layers();
    assert!(!layers[0].contains(&"snow") && layers[1].contains(&"snow"), "{layers:?}");
    let rocks: Vec<_> = a.instances.iter().filter(|i| i.block == "rocks-medium-rocks").collect();
    assert!(!rocks.is_empty());
    // Within the radius, give or take the triangle a copy's site is in (its
    // middle inside): the grid's cells are 12.5 m.
    for i in &a.instances {
        assert!((i.position[0].powi(2) + i.position[2].powi(2)).sqrt() < 60.0 + 12.5, "{:?}", i.position);
    }
    // At the link's density over the ground within the radius (0.02 per m2).
    let area = std::f32::consts::PI * 60.0 * 60.0;
    assert!((rocks.len() as f32) > 0.01 * area && (rocks.len() as f32) < 0.03 * area, "{} rocks", rocks.len());
}

/// The blocks Flat terrain links (its Turf mix's two parts, the sky dome and
/// the distance fog) as a build that has them: the sky dome and the short
/// grass drawn by their modules, the loam a folded paint.
const FLAT_BLOCKS: [&str; 4] = ["sky-dynamic-sky-dome", "sky-distance-fog", "vegetation-short-grass", "material:ground.soil.loam"];

fn flat_build_without(gone: &'static str, f: impl FnOnce(&compose::Build)) {
    let has = |b: &str| FLAT_BLOCKS.contains(&b) && b != gone;
    let module = |b: &str| b == "sky-dynamic-sky-dome" || b == "vegetation-short-grass";
    let paint = |b: &str| (b == "material:ground.soil.loam" && b != gone).then_some(GRANITE);
    f(&compose::Build { has: &has, module: &module, surface: &paint, strict: true });
}

/// Flat terrain's land as its generator makes it: bare parts.
fn bare_land() -> Output {
    let m = geo::height_grid([40.0, 40.0], 16, |x, z| 0.05 * (x * 0.3).sin() * (z * 0.2).cos());
    Output::Parts(vec![Part::new(m, [0.07, 0.13, 0.03])])
}

/// Flat terrain assembles from its three blocks: the Turf mix's loam dresses
/// its bare land and its short grass is a cover for the grass module (not
/// copies), the sky dome and the distance fog are parts; nothing is missing.
/// The same with the land drawn by the caller's own module (a scene that
/// draws it): the parts, surface and cover come back for it to use.
#[test]
fn flat_terrain_assembles_from_its_three_blocks() {
    flat_build_without("", |build| {
        for parent in [bare_land(), Output::Module] {
            let module = matches!(parent, Output::Module);
            let a = compose::assemble_in(&GRAPH, "terrain-flat-terrain", parent, &mut |_| None, build, &Options::default());
            assert!(a.missing.is_empty(), "module parent {module}: {:?}", a.missing);
            assert_eq!(a.parts, vec!["sky-dynamic-sky-dome", "sky-distance-fog"]);
            assert_eq!(a.surfaces, vec!["material:ground.soil.loam"]);
            assert_eq!(a.covers.len(), 1);
            assert_eq!(a.covers[0].block, "vegetation-short-grass");
            assert_eq!(a.covers[0].scatter, GRAPH.edges("planned:turf")[0].kind.scatter().expect("the turf's grass is a scatter link"));
            assert!(a.instances.is_empty(), "a module-drawn block is a cover, never copies");
            match &a.output {
                Output::Parts(ps) => assert!(ps.iter().all(|p| p.surface == Some(GRANITE)), "the loam dresses the bare land"),
                o => assert!(matches!(o, Output::Module)),
            }
        }
    });
}

/// A block the build lacks is reported plainly and left out: never a
/// stand-in, never silently dropped.
#[test]
fn a_missing_block_is_reported_never_faked() {
    for gone in FLAT_BLOCKS {
        flat_build_without(gone, |build| {
            let a = compose::assemble_in(&GRAPH, "terrain-flat-terrain", bare_land(), &mut |_| None, build, &Options::default());
            assert_eq!(a.missing.len(), 1, "{gone}: {:?}", a.missing);
            assert!(a.missing[0].starts_with(gone) && a.missing[0].contains("compiled into this build"), "{:?}", a.missing);
            assert!(!a.parts.contains(&gone) && !a.surfaces.contains(&gone) && !a.covers.iter().any(|c| c.block == gone));
            assert!(a.instances.is_empty());
            if gone == "material:ground.soil.loam" {
                let Output::Parts(ps) = &a.output else { panic!("parts") };
                assert!(ps.iter().all(|p| p.surface.is_none()), "no stand-in paint");
            }
        });
    }
    // The open build (no knowledge of the build) behaves as before.
    let a = assemble(&GRAPH, "terrain-flat-terrain", bare_land(), &mut |_| None, &Options { max_instances: 0, ..Options::default() });
    assert_eq!(a.parts, vec!["sky-dynamic-sky-dome", "sky-distance-fog"]);
    assert!(a.covers.is_empty());
}

/// The real thing, with every block compiled in: the library's own registry
/// and folded versions (the loam's paint, the recipes of the dome, the fog
/// and the short grass).
#[cfg(all(feature = "terrain-flat-terrain", feature = "sky-dynamic-sky-dome", feature = "sky-distance-fog", feature = "vegetation-short-grass", feature = "material-soil-dark-loam"))]
#[test]
fn the_real_flat_terrain_takes_its_folded_blocks() {
    let style = evani_procedural::style::REALISM;
    let r = crate::registry();
    let mut reg = evani_core::params::ParamRegistry::default();
    assert!(r.register_params(&mut reg).is_ok());
    let Some(m) = r.get("terrain-flat-terrain") else { panic!("compiled in") };
    // Composed, it draws from its blocks (what `linked::draw_from_blocks` sets).
    assert!(crate::linked::draw_from_blocks(&r, &mut reg, "terrain-flat-terrain"));
    let Some((v, _)) = r.values(&reg, "terrain-flat-terrain") else { panic!("its values") };
    let out = m.generate(&v, 1, style);
    let a = crate::linked::assemble(&r, &reg, "terrain-flat-terrain", out, style, &Options { max_instances: 0, ..Options::default() });
    assert!(a.missing.is_empty(), "{:?}", a.missing);
    let Output::Parts(ps) = &a.output else { panic!("parts") };
    assert!(ps.iter().all(|p| p.surface == Some(crate::soil::ground())), "the folded loam dresses the land");
    for b in ["sky-dynamic-sky-dome", "sky-distance-fog", "vegetation-short-grass"] {
        assert!(crate::linked::recipe(b, style).is_some_and(|r| !r.is_empty()), "{b} has its folded recipe");
    }
    assert_eq!(crate::linked::recipe("sky-distance-fog", style), Some(crate::fog::recipe(style)));
}

/// A flat 20 m test patch of ground (a mix's assembly round is laid on one).
fn patch() -> Output {
    let m = geo::height_grid([20.0, 20.0], 16, |_, _| 0.0);
    Output::Parts(vec![Part::surfaced(m, GRANITE)])
}

/// Every mix (`planned:<id>`, rule R11: built as an assembly of its parts,
/// with no generator of its own) assembles on its own from its links, on a
/// test patch: each scatter part makes instances (and nothing else does),
/// each surface or base part is used, and the result is deterministic. It
/// walks the catalogue's mixes; none is named here.
#[test]
fn every_mix_assembles_from_its_own_parts_on_a_test_patch() {
    let doc: Value = serde_json::from_str(BLOCKS).expect("blocks.json parses");
    let mixes: Vec<String> = doc["planned"].as_object().expect("planned").keys().map(|k| format!("planned:{k}")).collect();
    assert!(mixes.len() >= 2, "the catalogue has mixes");
    for id in &mixes {
        let edges = GRAPH.edges(id);
        assert!(edges.len() >= 2, "{id}: a mix has two or more parts (R4)");
        let a = assemble(&GRAPH, id, patch(), &mut |_| None, &Options::default());
        let mut scatter = Vec::new();
        scatter_blocks(id, &mut scatter);
        for s in &scatter {
            assert!(a.instances.iter().any(|i| i.block == *s), "{id}: its scatter part {s} made no instances ({:?})", a.missing);
        }
        for i in &a.instances {
            assert!(scatter.contains(&i.block), "{id}: {} is not a scatter part", i.block);
        }
        for e in edges {
            if let Kind::Base(Join::Surface) = e.kind {
                assert!(a.surfaces.contains(&e.block), "{id}: its surface part {} is not used", e.block);
            }
        }
        assert_eq!(a.meshes(), 1, "{id}: the parts are laid on the patch, never a new ground mesh");
        assert_eq!(a, assemble(&GRAPH, id, patch(), &mut |_| None, &Options::default()), "{id}: deterministic");
    }
}
