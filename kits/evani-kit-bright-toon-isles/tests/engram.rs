use evani_kit_bright_toon_isles::{CROSSING_Z, LEDGES, Layout, Player, SPAWN, world_floor};
use evani_world_engram::{Definition, bridge::Family};
fn base() -> Definition {
    Definition::parse(
        include_str!("../../../apps/bright-toon-isles/world.json"),
        "WK01",
    )
    .unwrap_or_else(|e| panic!("invalid Bright Toon fixture: {e}"))
}
#[test]
fn foundations_exclude_unbuildable_land_and_busy_paths() {
    let mut w = base();
    let sample = w.buildings[0].clone();
    w.buildings = vec![sample];
    for at in [
        [-7., 0.],
        [-15., -5.],
        [5.9, -16.3],
        [13.42, 27.56],
        [25., -18.7],
    ] {
        w.buildings[0].at = at;
        assert!(w.validate("WK01").is_err());
    }
    w.buildings[0].at = [5., 39.];
    w.buildings[0].width = 2.5;
    assert!(w.validate("WK01").is_err());
    w.buildings[0].at = [11., 35.];
    w.validate("WK01").unwrap();
}
#[test]
fn moved_bank_pool_and_deck_stay_consistent() {
    let mut w = base();
    for drift in [-0.25, 0., 0.25] {
        w.river.drift = drift;
        for (x, z, solid) in [
            (-15., -5.5, false),
            (-20.34, -5.5, true),
            (-15., -10.54, true),
            (-15., -1.55, true),
            (-15., -10.39, false),
        ] {
            assert_eq!(world_floor(&w, w.river.warp(x, z), z).is_some(), solid);
        }
        for width in [6., 10., 12.] {
            w.river.width = width;
            for center in [-9., -7., -5.] {
                w.river.center = center;
                for family in [Family::Arch, Family::Truss] {
                    w.bridge.family = family;
                    for [x, y, z] in w.crossing().deck() {
                        assert!((world_floor(&w, x, z).unwrap() - y).abs() < 0.001);
                    }
                    let [west, east] = w.river.banks(-5.);
                    assert!(world_floor(&w, (west + east) * 0.5, -5.).is_none());
                    assert!(world_floor(&w, east + 0.12, -5.).is_some());
                    for x in [SPAWN[0], 25., 13.42] {
                        assert_eq!(w.river.warp(x, 0.), x);
                    }
                }
            }
        }
    }
}
#[test]
fn all_pilots_preserve_playable_anchors() {
    let layout = Layout::new().unwrap();
    for (style, source) in [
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
    ] {
        let w = Definition::parse(source, style).unwrap();
        let p = Player::from_world(&w, Some("A"));
        assert_eq!(world_floor(&w, p.pos[0], p.pos[2]), Some(p.pos[1]));
        assert!(Player::from_world(&w, Some("B")).driving);
        assert!(
            layout
                .track
                .samples
                .iter()
                .all(|s| world_floor(&w, s.pos[0], s.pos[2]).is_some())
        );
        let c = Player::from_world(&w, Some("C"));
        assert!(world_floor(&w, c.pos[0], CROSSING_Z).is_none());
        for ledge in LEDGES {
            assert_eq!(
                world_floor(&w, (ledge.west + ledge.east) * 0.5, CROSSING_Z),
                Some(ledge.height)
            );
        }
        let d = Player::from_world(&w, Some("D"));
        assert_eq!(world_floor(&w, d.pos[0], d.pos[2]), Some(0.));
    }
}

#[test]
fn the_pool_ends_at_the_visible_bank_and_the_jump_remains_crossable() {
    use evani_kit_bright_toon_isles::CROSSING_POOL_END;
    let world = base();
    for x in [-11.9, -8., -5.62, -2.1] {
        assert!(world_floor(&world, x, CROSSING_POOL_END - 0.03).is_none());
        assert!(world_floor(&world, x, CROSSING_POOL_END + 0.03).is_some());
    }
    for ledge in LEDGES {
        assert_eq!(
            world_floor(&world, (ledge.west + ledge.east) * 0.5, CROSSING_Z),
            Some(ledge.height)
        );
    }
    let camera = Player::from_world(&world, Some("C")).camera();
    assert!(world_floor(&world, camera.eye[0], camera.eye[2]).is_none());
}

#[test]
fn anime_inlet_keeps_both_jump_banks_and_the_west_trail() {
    let w =
        Definition::parse(include_str!("../../../apps/anime-isles/world.json"), "WK04").unwrap();
    assert!(world_floor(&w, -6., 12.).is_none());
    assert!(world_floor(&w, -12.5, 12.).is_some());
    for x in [-9., -3.] {
        assert_eq!(world_floor(&w, x, 19.), Some(0.62));
    }
}
