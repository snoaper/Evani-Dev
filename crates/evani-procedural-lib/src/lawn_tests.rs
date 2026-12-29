use super::{short_grass_mown, short_grass_overgrown, short_grass_pasture};
use evani_core::params::{ParamRegistry, ParamValue};
use evani_grass::{params::GrassParams, plan::tier};

type Recipe = [(&'static str, ParamValue)];

fn scalar(recipe: &Recipe, name: &str) -> f32 {
    match recipe.iter().find(|(key, _)| *key == name) {
        Some((_, ParamValue::F32(value))) => *value,
        _ => panic!("missing scalar {name}"),
    }
}

#[test]
fn lawn_recipes_switch_without_stale_or_clamped_values() {
    let mut registry = ParamRegistry::new();
    GrassParams::register(&mut registry).unwrap();
    let pasture = short_grass_pasture();
    for recipe in (1..=super::LAWN_COUNT).map(super::lawn_recipe) {
        // Each preset must reset the whole pasture, including its global controls.
        assert!(recipe.iter().map(|p| p.0).eq(pasture.iter().map(|p| p.0)));
        for (name, value) in recipe {
            let outcome = registry.set_by_name(name, value).unwrap();
            assert_eq!(outcome.value, value, "{name} was clamped");
        }
    }
}

#[test]
fn lawns_keep_ground_covered_within_the_high_tier_budget() {
    for recipe in (1..=super::LAWN_COUNT).map(super::lawn_recipe) {
        assert!(recipe.contains(&("material.grass.ground", ParamValue::Bool(true))));
        assert_eq!(scalar(&recipe, "material.grass.lawn.bare"), 0.0);
        assert_eq!(scalar(&recipe, "material.grass.lawn.mud"), 0.0);
        let blades = scalar(&recipe, "material.grass.blades");
        let segments = scalar(&recipe, "material.grass.segments");
        let triangles = tier(3).scaled(blades, segments).max_triangles() + 2;
        assert!(
            triangles <= 500_000,
            "{triangles} triangles including ground"
        );
    }
}

#[test]
fn mowing_gives_a_shorter_even_canopy_without_weeds() {
    let mown = short_grass_mown();
    let overgrown = short_grass_overgrown();
    for key in ["height", "height_var", "uneven", "weeds", "heads"] {
        let name = format!("material.grass.lawn.{key}");
        assert!(scalar(&mown, &name) < scalar(&overgrown, &name), "{name}");
    }
    assert_eq!(scalar(&mown, "material.grass.lawn.weeds"), 0.0);
    assert_eq!(scalar(&mown, "material.grass.lawn.heads"), 0.0);
}

#[test]
fn catalog_ids_are_unique_and_match_documented_names() {
    let catalog = include_str!("../../../docs/LAWN_PRESETS.md");
    let mut seen = std::collections::BTreeSet::new();
    for id in 0..=super::LAWN_COUNT {
        let name = super::lawn_name(id).unwrap();
        assert!(seen.insert(name), "duplicate name {name}");
        assert!(
            catalog.contains(&format!("| {id} | {name} |")),
            "{id} {name}"
        );
        assert!(super::lawn_camera_lift(id) >= 0.0);
    }
    assert!(super::lawn_name(usize::MAX).is_none());
    assert_eq!(super::lawn_recipe(usize::MAX), short_grass_pasture());
}

#[test]
fn saved_lawn_ids_keep_their_meaning() {
    // URL selections and saved scenes refer to these numeric IDs, so a
    // reorder is a breaking change even when the docs are updated with it.
    let names = [
        "Grazed pasture",
        "Mown lawn",
        "Overgrown lawn",
        "Kentucky bluegrass",
        "Perennial ryegrass",
        "Tall fescue",
        "Fine fescue",
        "Creeping bentgrass",
        "Bermuda",
        "St. Augustine",
        "Zoysia",
        "Centipede",
        "Bahia",
        "Buffalo",
        "Seashore paspalum",
        "Switchgrass",
        "Big bluestem",
        "Little bluestem",
        "Prairie dropseed",
        "Blue grama",
        "Timothy",
        "Orchardgrass",
        "Meadow foxtail",
        "Sweet vernal grass",
        "Redtop",
        "American beachgrass",
        "Saltmeadow cordgrass",
        "Tufted hairgrass",
        "Reed canary grass",
        "Common reed",
    ];
    assert_eq!(super::LAWN_COUNT + 1, names.len());
    for (id, name) in names.into_iter().enumerate() {
        assert_eq!(super::lawn_name(id), Some(name), "preset {id}");
    }
    assert_eq!(super::lawn_recipe(0), short_grass_pasture());
    assert_eq!(super::lawn_recipe(1), short_grass_mown());
    assert_eq!(super::lawn_recipe(2), short_grass_overgrown());
    let invalid = super::LAWN_COUNT + 1;
    assert_eq!(super::lawn_name(invalid), None);
    assert_eq!(super::lawn_recipe(invalid), short_grass_pasture());
    assert_eq!(super::lawn_camera_lift(invalid), 0.0);
}

#[test]
fn preset_silhouettes_are_distinct_and_repeatable() {
    let mut shapes = std::collections::BTreeMap::new();
    for id in 0..=super::LAWN_COUNT {
        let recipe = super::lawn_recipe(id);
        assert_eq!(recipe, super::lawn_recipe(id), "unstable preset {id}");
        // Changing just the colour or a rounding bit must not pass as a
        // different growth habit. Compare mm, tenths of mm and percentages.
        let signature = [
            ("height", 1000.0),
            ("width", 10000.0),
            ("lean", 100.0),
            ("curl", 100.0),
            ("clump", 100.0),
            ("heads", 100.0),
        ]
        .map(|(field, scale)| {
            let n = scalar(&recipe, &format!("material.grass.lawn.{field}"));
            assert!(n.is_finite(), "preset {id}: {field}");
            (n * scale).round() as i32
        });
        if let Some(other) = shapes.insert(signature, id) {
            panic!("presets {other} and {id} have the same silhouette {signature:?}");
        }
    }
}

#[test]
fn standing_camera_clears_the_canopy_without_lifting_above_short_turf() {
    for id in 0..=super::LAWN_COUNT {
        let recipe = super::lawn_recipe(id);
        let height = scalar(&recipe, "material.grass.lawn.height");
        let lift = super::lawn_camera_lift(id);
        let range = match id {
            0 | 1 | 3..=14 => 0.01..=0.16,
            2 => 0.16..=0.55,
            _ => 0.16..=2.0,
        };
        assert!(range.contains(&height), "preset {id}: {height} m");
        assert!(lift.is_finite() && lift >= 0.0, "preset {id}: {lift} m");
        if height <= 0.55 {
            assert_eq!(lift, 0.0, "preset {id} should keep the standing view");
        } else {
            // Maintain 1.15 m of clearance above the nominal tall stand.
            let clearance = 1.7 + lift - height;
            assert!(
                (clearance - 1.15).abs() < 1e-5,
                "preset {id}: {clearance} m"
            );
        }
    }
}

#[test]
fn special_seed_heads_reset_when_returning_to_turf() {
    for id in 0..=super::LAWN_COUNT {
        let recipe = super::lawn_recipe(id);
        let form = scalar(&recipe, "material.grass.lawn.head_form");
        assert_eq!(
            form,
            match id {
                16 => 1.0,
                19 => 2.0,
                _ => 0.0,
            }
        );
        if form > 0.0 {
            assert!(scalar(&recipe, "material.grass.lawn.ear_width") > 0.0);
            assert!(scalar(&recipe, "material.grass.lawn.heads") > 0.0);
        }
    }
}
