//! An uninterrupted, input-only run from the hill to the square. No teleports.
use evani_core::App;
use evani_kit_bright_toon_isles::{BrightToonIslesKitPlugin, Player, configure};
use std::f32::consts::FRAC_PI_2;
#[path = "support/driver.rs"]
mod driver;
use driver::*;

fn traverse(style: &str, source: &'static str) {
    let mut app = App::new("route").with_kit(BrightToonIslesKitPlugin);
    configure(&mut app, source, style).unwrap_or_else(|e| panic!("could not load {style}: {e}"));
    frames(&mut app, 3);
    for p in [[11.7, -15.0], [17.95, -16.8], [22.08, -18.68]] {
        walk(&mut app, p);
    }
    hold(&mut app, "KeyE", 2);
    assert!(app.world.res::<Player>().driving);
    hold(&mut app, "KeyW", 58);
    let z = app.world.res::<Player>().kart.pos[2];
    assert!(z > -15.);
    hold(&mut app, "KeyE", 2);
    assert!(!app.world.res::<Player>().driving);
    for p in [[5.38, -1.7], [1.0, 0.0], [-6.58, 0.0]] {
        walk(&mut app, p);
    }
    let bridge = position(&app);
    assert!(bridge[1] > 0.06);
    for p in [
        [-13.09, 0.],
        [-19.8, 0.63],
        [-25.7, 3.8],
        [-25.7, 10.05],
        [-22.4, 13.3],
        [-16.7, 16.3],
        [-12.48, 18.99],
        [-7.55, 19.],
    ] {
        walk(&mut app, p);
    }
    face(&mut app, FRAC_PI_2);
    let takeoff = position(&app);
    assert!((takeoff[1] - 0.62).abs() < 0.05);
    key(&app, "KeyW", true);
    hold(&mut app, "Space", 2);
    frames(&mut app, 20);
    let apex = position(&app);
    assert!(
        apex[1] > 1.45 && (-7.24..-3.88).contains(&apex[0]),
        "{apex:?}"
    );
    frames(&mut app, 32);
    key(&app, "KeyW", false);
    frames(&mut app, 4);
    let landed = position(&app);
    assert!(
        landed[0] > -3.88 && (landed[1] - 0.62).abs() < 0.04,
        "{landed:?}"
    );
    assert!(app.world.res::<Player>().coins.iter().any(|c| *c));
    for p in [[0.8, 20.0], [6.5, 23.2], [13.84, 27.07]] {
        walk(&mut app, p);
    }
    println!(
        "{style} kart z={z:.2}, bridge={bridge:?}, takeoff={takeoff:?}, midair={apex:?}, landed={landed:?}, town={:?}",
        position(&app)
    );
}
#[test]
fn continuous_route_all_pilots_and_both_truss_fixtures() {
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
        (
            "WK01",
            include_str!("../../../tools/engram/examples/high-orchard.json"),
        ),
        (
            "WK08",
            include_str!("../../../tools/engram/examples/high-orchard-voxel.json"),
        ),
    ] {
        traverse(style, source);
    }
}
