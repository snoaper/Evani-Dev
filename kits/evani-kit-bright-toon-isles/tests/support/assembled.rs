//! Run inside each real browser binary, including installed terrain, bespoke
//! districts, solids, actor and draw systems. No staging, warps or pose edits.
use super::{AuditPlayer as Player, build_app_with_seed};
use evani_core::ecs::{Stage, SystemDesc};
use evani_render::{mesh::MeshLibrary, world::RenderWorld};
use evani_world_engram::{Definition, seeded::IslesPlan};
use std::f32::consts::FRAC_PI_2;
#[path = "driver.rs"]
pub(super) mod driver;
use driver::*;

/// Independently intersect the submitted world-space triangles and trail
/// blocks below the traveller. Do not query the simulation's floor here.
fn has_support(draw: &RenderWorld, library: &MeshLibrary, [x, y, z]: [f32; 3]) -> bool {
    draw.meshes.iter().any(|part| {
        if part.mesh == evani_render::mesh::MeshId::CUBE && part.scale == [0.5, 0.375, 0.5] {
            return (part.position[0] - x).abs() <= 0.25
                && (part.position[2] - z).abs() <= 0.25
                && (part.position[1] + 0.1875 - y).abs() < 0.001;
        }
        if part.position != [0.; 3] || part.scale != [1.; 3] {
            return false;
        }
        let Some(mesh) = library.get(part.mesh) else {
            return false;
        };
        mesh.indices.as_chunks::<3>().0.iter().any(|&tri| {
            let [a, b, c] = tri.map(|i| mesh.vertices[i as usize]);
            if a[4] < 0.1 || (a[0] - x).abs() > 1.5 || (a[2] - z).abs() > 1.5 {
                return false;
            }
            let [bx, bz, cx, cz] = [b[0] - a[0], b[2] - a[2], c[0] - a[0], c[2] - a[2]];
            let det = bx * cz - bz * cx;
            if det.abs() < 1e-7 {
                return false;
            }
            let u = ((x - a[0]) * cz - (z - a[2]) * cx) / det;
            let v = ((z - a[2]) * bx - (x - a[0]) * bz) / det;
            u >= -0.0001
                && v >= -0.0001
                && u + v <= 1.0001
                && ((1. - u - v) * a[1] + u * b[1] + v * c[1] - y).abs() < 0.055
        })
    })
}

#[test]
fn assembled_walks_default_and_two_generated_isles() {
    for seed in [None, Some(7), Some(42)] {
        let mut app = build_app_with_seed(seed);
        let w = app.world.res::<Definition>().clone();
        let paths = app.world.res::<IslesPlan>().clone();
        let span = w.crossing();
        let mid = (span.start + span.end) * 0.5;
        let potter = w
            .buildings
            .iter()
            .find(|h| h.id == "potter")
            .unwrap()
            .clone();
        println!(
            "{} request={seed:?} seed={} river={:?} bridge={:?} potter={:?} grove={}",
            w.style,
            w.seed,
            w.river,
            w.bridge,
            potter,
            paths.trees.len()
        );
        assert_eq!(seed.is_some(), w.generator.is_some());
        if let Some(s) = seed {
            assert_eq!(w.seed, s);
            assert!(paths.trees.len() > 8);
        }
        // RenderModule clears its list after Stage::Frame. Request each
        // close-range sample from inside the submission stage.
        let sample = std::rc::Rc::new(std::cell::Cell::new(false));
        let requested = sample.clone();
        let mut checked = false;
        app.context("walk").system(
            SystemDesc::new("walk.verify", Stage::Frame, move |world| {
                let player = world.res::<Player>();
                let draw = world.res::<RenderWorld>();
                assert!(
                    player.pos[1] >= -0.01,
                    "unexpected fall at {:?}",
                    player.pos
                );
                assert!(
                    draw.camera
                        .eye
                        .iter()
                        .chain(draw.camera.target.iter())
                        .all(|v| v.is_finite())
                );
                if requested.replace(false) {
                    let library = world.res::<MeshLibrary>();
                    assert!(
                        has_support(&draw, &library, player.pos),
                        "unsupported ridge {:?}",
                        player.pos
                    );
                }
                if checked {
                    return;
                }
                checked = true;
                let w = world.res::<Definition>();
                let library = world.res::<MeshLibrary>();
                assert!(
                    has_support(&draw, &library, player.pos),
                    "unsupported spawn {:?}",
                    player.pos
                );
                // Inspect the actual emitted deck and walls, including the voxel
                // market's merged joinery instead of relying on the input recipe.
                for [x, y, z] in w.crossing().deck() {
                    assert!(
                        draw.meshes.iter().any(|m| (m.position[0] - x).abs() < 0.035
                            && (m.position[2] - z).abs() < 0.04
                            && (m.scale[2] - w.bridge.width).abs() < 0.04
                            && (m.position[1] + m.scale[1] * 0.5 - y).abs() < 0.052),
                        "missing board at {x},{y},{z}"
                    );
                }
                for h in &w.buildings {
                    let [x, z] = h.at;
                    let visible = draw.meshes.iter().any(|m| {
                        let wall = (m.position[0] - x).abs() < 0.04
                            && (m.position[2] - z).abs() < 0.04
                            && (m.scale[0] - h.width).abs() < 0.05
                            && (m.scale[2] - 3.4).abs() < 0.06
                            && m.scale[1] > 2.;
                        wall || (w.style == "WK08"
                            && library.get(m.mesh).is_some_and(|mesh| {
                                mesh.vertices.iter().any(|v| {
                                    (v[0] + m.position[0] - x + h.width * 0.5).abs() < 0.095
                                        && (v[2] + m.position[2] - z).abs() < 1.8
                                        && (0.25..2.45).contains(&v[1])
                                        && v[3].abs() > 0.9
                                })
                            }))
                    });
                    assert!(visible, "missing wall of {}", h.id);
                }
            })
            .order(91),
        );
        frames(&mut app, 3);
        let spawn = position(&app);
        assert!(spawn[1] > 1.);
        if seed.is_some() {
            for &[x, z] in paths.trails[0].iter().chain(paths.trails[0].iter().rev()) {
                walk(&mut app, [w.river.warp(x, z), z]);
            }
        }
        let kart_route = if seed.is_some() {
            &paths.trails[2][1..]
        } else {
            &[[11.7, -15.0], [17.95, -16.8], [22.08, -18.68]][..]
        };
        for &p in kart_route {
            walk(&mut app, p);
        }
        hold(&mut app, "KeyE", 2);
        assert!(app.world.res::<Player>().driving);
        hold(&mut app, "KeyW", 58);
        assert!(app.world.res::<Player>().kart.pos[2] > -15.);
        hold(&mut app, "KeyE", 2);
        assert!(!app.world.res::<Player>().driving);
        let dismount = position(&app);
        assert!(
            (dismount[1] - 0.08).abs() < 0.001,
            "asphalt at {dismount:?}"
        );
        println!("{} dismount={dismount:?}", w.style);
        for p in [[5.38, -1.7], [1., 0.], [mid, 0.]] {
            walk(&mut app, p);
        }
        let bridge = position(&app);
        assert!((bridge[1] - span.height(bridge[0])).abs() < 0.001);
        face(&mut app, -FRAC_PI_2);
        hold(&mut app, "KeyA", 20);
        let rail = position(&app);
        assert!(
            (span.rail_offset() - rail[2]).abs() < 0.44
                && rail[2] < span.rail_offset()
                && rail[1] > 0.06,
            "rail {rail:?}"
        );
        walk(&mut app, [mid, 0.]);
        let ridge = if seed.is_some() {
            &paths.trails[1][..]
        } else {
            &[
                [-12.87, 0.38],
                [-13., 3.32],
                [-13.7, 6.42],
                [-16.25, 8.05],
                [-20.3, 11.4],
                [-20., 14.5],
                [-16.7, 16.3],
                [-14.45, 18.42],
                [-12.48, 19.],
            ][..]
        };
        for (i, &[x, z]) in ridge.iter().enumerate() {
            walk(&mut app, [w.river.warp(x, z), z]);
            if i == 5 {
                sample.set(true);
                frames(&mut app, 1);
                assert!(!sample.get());
            }
        }
        // Go around the living pine on the west ledge, then use the
        // centre of the runway for the three pickups.
        for p in [[-12.40, 19.98], [-9.32, 19.98], [-7.55, 19.]] {
            walk(&mut app, p);
        }
        face(&mut app, FRAC_PI_2);
        assert!((position(&app)[1] - 0.62).abs() < 0.05);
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
        let square = if seed.is_some() {
            &paths.trails[3][..]
        } else {
            &[[0.8, 20.0], [6.5, 23.2], [13.84, 27.07]][..]
        };
        for &p in square {
            walk(&mut app, p);
        }
        assert!(app.world.res::<Player>().coins.iter().all(|&c| c));
        let market = position(&app);
        let top = match w.style.as_str() {
            "WK01" => 0.025,
            "WK08" => 0.0625,
            _ => 0.044,
        };
        assert!((market[1] - top).abs() < 0.001, "market paving {market:?}");
        // A straight walk into a building must stop at the street face.
        let [x, z] = potter.at;
        for p in [[13.84, 25.9], [x - 0.42, 25.9], [x - 0.42, 27.1]] {
            walk(&mut app, p);
        }
        face(&mut app, 0.);
        hold(&mut app, "KeyW", 116);
        let wall = position(&app);
        assert!(
            (wall[0] - x).abs() < potter.width * 0.5 && (1.7..3.25).contains(&(z - wall[2])),
            "wall {wall:?} for {potter:?}"
        );
        face(&mut app, std::f32::consts::PI);
        let eye = app.world.res::<RenderWorld>().camera.eye;
        assert!(
            eye[2] < z - 1.69 && eye[1] > wall[1] + 1.85,
            "camera crossed the facade {eye:?} of {potter:?}"
        );
        println!(
            "{} {seed:?} spawn={spawn:?}, bridge={bridge:?}, rail={rail:?}, apex={apex:?}, landed={landed:?}, coins=3, square={market:?}, wall={wall:?}, eye={eye:?}",
            w.style
        );
    }
}

// These independent, staged contact probes complement the uninterrupted
// journeys above. Only the starting pose is set directly. Key input then
// approaches each structural face or passes through the adjoining opening.
#[test]
fn pedestrian_contacts_and_openings() {
    let mut app = build_app_with_seed(None);
    let style = app.world.res::<Definition>().style.clone();
    let mut approach = |x: f32, z: f32, yaw: f32, steps: u32| {
        {
            let mut p = app.world.res_mut::<Player>();
            p.pos = [x, 0., z];
            p.yaw = yaw;
        }
        frames(&mut app, 2);
        hold(&mut app, "KeyW", steps);
        let at = position(&app);
        println!("{style} from {x},{z} ended at {at:?}");
        at
    };
    let rail = approach(25., -14.55, -FRAC_PI_2, 57);
    assert!(
        (21.85..22.8).contains(&rail[0]),
        "unblocked road rail {rail:?}"
    );
    for z in [-18.68, -9.6] {
        let open = approach(25., z, -FRAC_PI_2, 65);
        assert!(open[0] < 19.3, "kart access at {open:?}");
    }
    let south = std::f32::consts::PI;
    match style.as_str() {
        "WK01" => {
            let pine = approach(-12.64, 19.92, south, 21);
            assert!((18.5..18.72).contains(&pine[2]), "launch tree {pine:?}");
        }
        "WK04" => {
            let gate = approach(-8.773, 19.8, south, 21);
            assert!((18.9..19.13).contains(&gate[2]), "moon gate {gate:?}");
            let open = approach(-9.638, 19.8, south, 21);
            assert!(open[2] < 18.1, "moon gate opening {open:?}");
        }
        _ => {
            let pine = approach(-10.74, 19.92, south, 21);
            assert!((19.24..19.72).contains(&pine[2]), "launch tree {pine:?}");
        }
    }
    if style == "WK22" {
        let quay = approach(9.60, 26., 0., 29);
        assert!((26.9..27.7).contains(&quay[2]), "quay rail {quay:?}");
    }
    if style == "WK14" {
        for x in [11.87, 15.11] {
            let pier = approach(x, 37.72, 0., 18);
            assert!((38.25..38.41).contains(&pier[2]), "market pier {pier:?}");
        }
        let open = approach(13.49, 37.72, 0., 18);
        assert!(open[2] > 38.98, "market arch {open:?}");
        let trunk = approach(8.22, -16.3, 0., 25);
        assert!((-15.95..-15.31).contains(&trunk[2]), "apricot {trunk:?}");
        let pier = approach(-23.89, 13.1, 0., 28);
        assert!((13.75..14.13).contains(&pier[2]), "cloister {pier:?}");
        let open = approach(-25.10, 13.1, 0., 25);
        assert!(open[2] > 15.2, "cloister opening {open:?}");
    }
}

/// Independent failure path. The uninterrupted route above must stay dry.
#[test]
fn missed_jump_recovers_at_the_launch_bank() {
    for seed in [None, Some(7), Some(42)] {
        let mut app = build_app_with_seed(seed);
        {
            let mut p = app.world.res_mut::<Player>();
            p.pos = [-9.15, 0.62, 19.];
            p.yaw = FRAC_PI_2;
        }
        frames(&mut app, 2);
        key(&app, "KeyW", true);
        frames(&mut app, 49);
        assert!(position(&app)[1] < 0., "expected a genuine fall");
        frames(&mut app, 11);
        key(&app, "KeyW", false);
        frames(&mut app, 65);
        let reset = position(&app);
        assert!(
            reset[0] < -7.24 && (reset[1] - 0.62).abs() < 0.05,
            "failed recovery {reset:?}"
        );
        walk(&mut app, [-7.55, 19.]);
        face(&mut app, FRAC_PI_2);
        key(&app, "KeyW", true);
        hold(&mut app, "Space", 2);
        frames(&mut app, 52);
        key(&app, "KeyW", false);
        frames(&mut app, 4);
        let landed = position(&app);
        assert!(
            landed[0] > -3.88 && (landed[1] - 0.62).abs() < 0.04,
            "retry at {landed:?}"
        );
    }
}
