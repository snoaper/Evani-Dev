use evani_kit_bright_toon_isles::{ScenerySolids, launch_seed, plan, terrain_height, world_floor};
use evani_world_engram::Definition;
const WORLDS: [(&str, &str); 5] = [
    (
        "WK01",
        include_str!("../../../apps/bright-toon-isles/world.json"),
    ),
    ("WK04", include_str!("../../../apps/anime-isles/world.json")),
    ("WK08", include_str!("../../../apps/voxel-isles/world.json")),
    (
        "WK14",
        include_str!("../../../apps/watercolour-isles/world.json"),
    ),
    (
        "WK22",
        include_str!("../../../apps/silhouette-isles/world.json"),
    ),
];

#[test]
fn seed_requests_are_explicit_and_checked() {
    assert_eq!(launch_seed(None, true).unwrap(), None);
    assert_eq!(launch_seed(Some("0"), false).unwrap(), Some(0));
    assert_eq!(
        launch_seed(Some("4294967295"), false).unwrap(),
        Some(u32::MAX)
    );
    for raw in ["", "-2", " 5", "+3", "1.5", "3e2", "4294967296"] {
        assert!(launch_seed(Some(raw), false).is_err());
    }
    assert!(launch_seed(Some("12"), true).is_err());
}

#[test]
fn one_spatial_plan_per_seed_across_all_five_pilots() {
    let worlds = WORLDS.map(|(style, src)| Definition::parse(src, style).unwrap());
    for seed in [0, 7, 42, u32::MAX] {
        let w = worlds[0].generated(seed).unwrap();
        let layout = plan(&w);
        for recipe in &worlds {
            assert!(recipe.generator.is_none());
            let other = recipe.generated(seed).unwrap();
            assert_eq!(recipe.detail, other.detail);
            assert_eq!(recipe.style, other.style);
            assert_eq!(other.river, w.river);
            assert_eq!(other.crossing_inlet, w.crossing_inlet);
            assert_eq!(other.bridge, w.bridge);
            assert_eq!(other.buildings, w.buildings);
            assert_eq!(other.relief, w.relief);
            assert_eq!(other.density, w.density);
            assert_eq!(plan(&other), layout);
            assert_eq!(other.generated(seed).unwrap(), other);
            for (x, z) in [(5.9, -16.3), (-24., 10.), (10., 32.), (-18., 21.)] {
                assert_eq!(world_floor(&w, x, z), world_floor(&other, x, z));
            }
        }
    }
}

#[test]
fn rolls_regrade_the_ridge_and_move_the_settlement_and_route() {
    let base = Definition::parse(WORLDS[0].1, WORLDS[0].0).unwrap();
    let a = base.generated(7).unwrap();
    let b = base.generated(42).unwrap();
    assert_ne!(a.river, b.river);
    assert_ne!(a.bridge.family, b.bridge.family);
    assert_ne!(plan(&a).trees, plan(&b).trees);
    assert_ne!(plan(&a).trails, plan(&b).trails);
    assert_ne!(a.buildings[0].at, b.buildings[0].at);
    // Compare before global relief, outside the river warp.
    let samples = |w: &Definition| {
        [(-24., 14.), (7., -17.), (7., 5.)].map(|(x, z)| terrain_height(w, x, z) / w.relief)
    };
    let delta = samples(&a)
        .into_iter()
        .zip(samples(&b))
        .map(|(a, b)| (a - b).abs())
        .sum::<f32>();
    assert!(delta > 1.0, "terrain delta {delta}");
    let mut changed = a.clone();
    changed.seed = 42;
    let dirty = a.changes(&changed);
    assert!(dirty.terrain && dirty.grove && dirty.town && dirty.crossing);
}

#[test]
fn generated_routes_stay_dry_and_foundations_stay_level() {
    let base = Definition::parse(WORLDS[0].1, WORLDS[0].0).unwrap();
    let mut counts = std::collections::BTreeSet::new();
    for seed in (0..128).chain([u32::MAX]) {
        let w = base.generated(seed).unwrap();
        let layout = plan(&w);
        let solids = ScenerySolids::from_plan(&w, &layout);
        counts.insert(w.buildings.len());
        for path in &layout.trails {
            for p in path.windows(2) {
                for step in 0..=32 {
                    let t = step as f32 / 32.;
                    let [u, z] = std::array::from_fn(|i| p[0][i] + t * (p[1][i] - p[0][i]));
                    let x = w.river.warp(u, z);
                    let y = world_floor(&w, x, z)
                        .unwrap_or_else(|| panic!("{seed} flooded trail at {x},{z}"));
                    assert!(
                        y.is_finite() && !solids.blocks([x, y, z]),
                        "{seed} trail obstruction {x},{y},{z}"
                    );
                }
            }
        }
        for h in &w.buildings {
            let [x, z] = h.at;
            assert!(solids.blocks([x, 0., z]));
            let [width, depth] = h.footprint();
            for a in [-0.5, 0.5] {
                for b in [-0.5, 0.5] {
                    assert_eq!(
                        terrain_height(&w, x + a * width, z + b * depth),
                        0.,
                        "{seed} unsupported {h:?}"
                    );
                }
            }
        }
        for tree in &layout.trees {
            let [x, z] = tree.at;
            let y = world_floor(&w, x, z).unwrap();
            assert!(solids.blocks([x, y, z]));
            assert!(layout.trail_distance(w.river.unwarp(x, z), z) > 1.84);
        }
        let bridge = w.crossing();
        for [end, bank] in bridge.landings(w.river) {
            for z in [-0.49, 0., 0.49] {
                let v = z * w.bridge.width;
                for i in 0..=16 {
                    let x = bank + (end - bank) * i as f32 / 16.;
                    assert!(
                        world_floor(&w, x, v).is_some(),
                        "{seed} open landing at {x},{v}"
                    );
                }
            }
        }
        assert!(world_floor(&w, w.river.center, -2.).is_none());
    }
    assert_eq!(counts.len(), 2);
}
