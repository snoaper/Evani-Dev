//! Native input proof. No writes to the player, camera or page cache.
use super::{AuditPlayer as Player, AuditRegion as Region, build_app_with_seed};
use evani_core::{
    App,
    ecs::{Stage, SystemDesc},
    input::{Input, KeyCode, RawEvent},
};
use evani_render::{mesh::MeshLibrary, world::RenderWorld};
use evani_world_engram::{Definition, expanse::Expanse};
use std::cell::Cell;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;

fn hold(app: &mut App, key: &str, count: u32) {
    let press = |app: &App, down| {
        app.world.res_mut::<Input>().handle(&RawEvent::Key {
            code: KeyCode::new(key).unwrap(),
            down,
        })
    };
    press(app, true);
    app.run_headless(count, 1000. / 60.);
    press(app, false);
    app.run_headless(1, 1000. / 60.);
}

fn here(app: &App) -> [f64; 3] {
    let p = app.world.res::<Player>();
    let at = if p.driving { p.kart.pos } else { p.pos };
    app.world.res::<Region>().absolute(at)
}
fn reach(app: &mut App, x: f64, z: f64) {
    for _ in 0..8 {
        let [a, _, d] = here(app);
        let distance = (x - a).hypot(z - d);
        if distance < 0.135 {
            return;
        }
        let heading = (x - a).atan2(z - d) as f32;
        let delta = (heading - app.world.res::<Player>().yaw + PI).rem_euclid(TAU) - PI;
        let ticks = (delta.abs() * 30.).round() as u32;
        if ticks > 0 {
            hold(
                app,
                if delta > 0. {
                    "ArrowLeft"
                } else {
                    "ArrowRight"
                },
                ticks,
            );
        }
        hold(
            app,
            "KeyW",
            (distance.min(17.) * 60. / 5.5).round().max(1.) as u32,
        );
    }
    panic!("could not reach {x},{z} from {:?}", here(app));
}

fn supported(r: &RenderWorld, lib: &MeshLibrary, regions: &Region, p: [f32; 3]) -> bool {
    r.meshes.iter().any(|m| {
        let ground = regions.surface_mesh(m.mesh);
        let [dx, dy, dz] = std::array::from_fn(|i| p[i] - m.position[i]);
        if !ground && (!matches!(m.material, 9 | 12) || dx.abs() > 8. || dz.abs() > 8.) {
            return false;
        }
        if ground && (!(-0.001..=64.001).contains(&dx) || !(-0.001..=64.001).contains(&dz)) {
            return false;
        }
        // Survey tiles are axis-aligned. Doorsteps are part of the actual
        // yawed building model, including its non-unit parcel scale.
        let [_, sin, _, cos] = m.rotation;
        let s = 2. * sin * cos;
        let c = 1. - 2. * sin * sin;
        let x = (c * dx - s * dz) / m.scale[0];
        let z = (s * dx + c * dz) / m.scale[2];
        let y = dy / m.scale[1];
        let Some(mesh) = lib.get(m.mesh) else {
            return false;
        };
        mesh.indices.as_chunks::<3>().0.iter().any(|ids| {
            let [a, b, c] = ids.map(|i| mesh.vertices[i as usize]);
            let cross =
                |a: [f32; 6], b: [f32; 6]| (a[0] - x) * (b[2] - z) - (a[2] - z) * (b[0] - x);
            let u = cross(b, c);
            let v = cross(c, a);
            let w = cross(a, b);
            let sum = u + v + w;
            sum.abs() > 0.000001
                && [u, v, w].iter().all(|q| q * sum >= -0.000001)
                && ((u * a[1] + v * b[1] + w * c[1]) / sum - y).abs() < 0.003
        })
    })
}

#[test]
fn streamed_round_trip() {
    let seed = 7;
    let mut app = build_app_with_seed(Some(seed));
    let land = Expanse::new(seed);
    let request = Rc::new(Cell::new(false));
    let requested = request.clone();
    let mut previous: Option<[f64; 2]> = None;
    let mut samples = 0;
    app.context("stream-audit").system(
        SystemDesc::new("stream-audit", Stage::Frame, move |world| {
            let p = world.res::<Player>();
            let r = world.res::<Region>();
            let draw = world.res::<RenderWorld>();
            let a = r.absolute(p.pos);
            if let Some([x, z]) = previous {
                assert!(
                    (a[0] - x).hypot(a[2] - z) < 0.103,
                    "movement discontinuity {a:?}"
                );
            }
            previous = Some([a[0], a[2]]);
            assert_eq!(r.resident(), 16);
            assert!(r.pending() <= 7);
            assert!(
                draw.camera
                    .eye
                    .iter()
                    .chain(draw.camera.target.iter())
                    .all(|n| n.is_finite())
            );
            if requested.replace(false) {
                let h = r
                    .shelf(a[0], a[2])
                    .unwrap_or_else(|| panic!("missing tile under {a:?}"));
                assert!((p.pos[1] - h).abs() < 0.006, "surface error {a:?} / {h}");
                let lib = world.res::<MeshLibrary>();
                assert!(
                    supported(&draw, &lib, &r, p.pos),
                    "no rendered ground at {a:?}"
                );
                assert!(lib.live_count() <= evani_render::mesh::MAX_CUSTOM_MESHES);
                assert!(
                    !r.occupied(draw.camera.eye, 0.02),
                    "camera inside parcel {a:?}"
                );
                samples += 1;
                if samples % 7 == 1 {
                    println!(
                        "support {:?} frame {:?} pages {} live {}",
                        a,
                        r.origin(),
                        r.generated(),
                        lib.live_count()
                    );
                }
            }
        })
        .order(91),
    );
    app.run_headless(2, 1000. / 60.);
    let start = here(&app);
    let original = app
        .world
        .res::<Region>()
        .sites()
        .copied()
        .collect::<Vec<_>>();
    let mut route = vec![
        [6.87, -19.2],
        [7., -24.],
        [7., -36.],
        [7., -43.],
        [7., -49.],
        [-9., -49.],
        [-25., -49.],
        [-41., -49.],
        [-48.21, -48.18],
        [-53.19, -45.19],
        [-56.12, -40.32],
        [-57., -36.],
        [-57., -23.],
        [-57., -11.],
    ];
    let end = land.road_center(-57.);
    if end > 2. {
        route.push([-57., 0.]);
    }
    for i in 0..=23 {
        let x = -57. - i as f64 * 9.;
        route.push([x, land.road_center(x)]);
    }
    let inspect = |app: &mut App| {
        request.set(true);
        app.run_headless(1, 1000. / 60.);
        assert!(!request.get());
    };
    let mut return_heights = vec![];
    for (i, &[x, z]) in route.iter().enumerate() {
        reach(&mut app, x, z);
        if i >= 3 {
            inspect(&mut app);
            return_heights.push(app.world.res::<Region>().shelf(x, z).unwrap());
        }
    }
    assert!(here(&app)[0] < -260.);
    {
        let p = app.world.res::<Player>();
        let r = app.world.res::<Region>();
        let here = r.absolute(p.pos);
        let direction = (start[0] - here[0]).atan2(start[2] - here[2]) as f32;
        assert!(
            r.location(p.pos, direction)
                .is_some_and(|s| s.ends_with("ahead"))
        );
        assert!(
            r.location(p.pos, direction + PI)
                .is_some_and(|s| s.ends_with("behind"))
        );
    }
    assert_ne!(app.world.res::<Region>().origin(), [0, 0]);
    assert!(app.world.res::<Region>().generated() > 27);
    assert!(app.world.res::<Region>().prepared() > 0);
    for (i, &[x, z]) in route.iter().enumerate().rev() {
        reach(&mut app, x, z);
        if i >= 3 {
            inspect(&mut app);
            assert_eq!(
                app.world.res::<Region>().shelf(x, z).unwrap().to_bits(),
                return_heights[i - 3].to_bits()
            );
        }
    }
    reach(&mut app, start[0], start[2]);
    assert_eq!(app.world.res::<Region>().origin(), [0, 0]);
    assert!(app.world.res::<Region>().sites().copied().eq(original));
    println!(
        "{} seed {seed} home {:?}, pages generated {}, prepared {}",
        app.world.res::<Definition>().style,
        here(&app),
        app.world.res::<Region>().generated(),
        app.world.res::<Region>().prepared()
    );
}

/// Search for a clear outdoor route using the current collision survey.
/// The resulting waypoints are followed with the very same key inputs
/// as the ridge walk. No path node writes a pose or a controller state.
fn trail(app: &App, from: [i32; 2], destination: [i32; 2]) -> Vec<[i32; 2]> {
    use std::collections::{BTreeMap, VecDeque};
    let world = app.world.res::<Region>();
    let [ox, oz] = world.origin();
    assert_eq!(
        world.absolute([(65 - ox) as f32, 0., (-oz) as f32]),
        [65., 0., 0.]
    );
    let clear = |[i, j]: [i32; 2]| {
        if !(0..=133).contains(&i) || !(-122..=122).contains(&j) {
            return false;
        }
        let Some(y) = world.shelf(i as f64, j as f64) else {
            return false;
        };
        !world.occupied(
            [(i64::from(i) - ox) as f32, y, (i64::from(j) - oz) as f32],
            0.734,
        )
    };
    let mut visit = VecDeque::from([from]);
    let mut parent = BTreeMap::new();
    parent.insert(from, from);
    while let Some(p) = visit.pop_front() {
        if p == destination {
            break;
        }
        let [i, j] = p;
        for q in [[i + 1, j], [i - 1, j], [i, j + 1], [i, j - 1]] {
            if !parent.contains_key(&q) && clear(q) {
                parent.insert(q, p);
                visit.push_back(q);
            }
        }
    }
    if !parent.contains_key(&destination) {
        return vec![];
    }
    let mut line = vec![destination];
    let mut p = destination;
    let mut last = [0, 0];
    while p != from {
        let q = parent[&p];
        let axis = [q[0] - p[0], q[1] - p[1]];
        if last != [0, 0] && axis != last {
            line.push(p);
        }
        last = axis;
        p = q;
    }
    line.push(from);
    line.reverse();
    line
}

#[test]
fn streamed_settlement_has_walls_on_all_approaches() {
    use evani_world_engram::expanse::Kind;
    let seed = 42;
    let mut app = build_app_with_seed(Some(seed));
    let active = Rc::new(Cell::new(None::<[f64; 2]>));
    let sample = active.clone();
    app.context("settlement-audit").system(
        SystemDesc::new("settlement-audit", Stage::Frame, move |world| {
            let Some([x, z]) = sample.take() else {
                return;
            };
            let scene = world.res::<RenderWorld>();
            let lib = world.res::<MeshLibrary>();
            let zone = world.res::<Region>();
            let player = world.res::<Player>();
            assert!(
                supported(&scene, &lib, &zone, player.pos),
                "footing does not match rendered step {:?}",
                player.pos
            );
            assert!(
                !zone.occupied(scene.camera.eye, 0.001),
                "camera in a building"
            );
            let s = zone.sites().find(|q| q.x == x && q.z == z).unwrap();
            let mut contacts = [false; 4];
            for p in &scene.meshes {
                let [u, _, v] = zone.absolute(p.position);
                if (u - x).abs() > 0.0001 || (v - z).abs() > 0.0001 {
                    continue;
                }
                let Some(mesh) = lib.get(p.mesh) else {
                    continue;
                };
                for &[a, b, d, nx, _, nz] in &mesh.vertices {
                    let [a, b, d] = [a * p.scale[0], b * p.scale[1], d * p.scale[2]];
                    if !(0.3..2.45).contains(&b) {
                        continue;
                    }
                    for (i, (value, bound, normal)) in [
                        (a, s.width * 0.5, nx),
                        (-a, s.width * 0.5, -nx),
                        (d, s.depth * 0.5, nz),
                        (-d, s.depth * 0.5, -nz),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        if (value - bound).abs() < 0.075 && normal > 0.85 {
                            contacts[i] = true;
                        }
                    }
                }
            }
            assert_eq!(contacts, [true; 4], "mesh perimeter {x} {z}");
        })
        .order(91),
    );
    app.run_headless(2, 1000. / 60.);
    let start = here(&app);
    let links = [
        [6.87, -19.2],
        [7., -24.],
        [7., -36.],
        [7., -49.],
        [24., -49.],
        [42., -49.],
        [52., -49.],
        [56.64, -48.12],
        [61.19, -45.19],
        [64.12, -40.32],
        [65., -36.],
        [65., -18.],
        [65., 0.],
    ];
    for [x, z] in links {
        reach(&mut app, x, z);
    }
    let mut options: Vec<_> = app
        .world
        .res::<Region>()
        .sites()
        .copied()
        .filter(|s| s.kind == Kind::House && s.z.abs() < 116.)
        .collect();
    options.sort_by(|a, b| (a.x - 65.).hypot(a.z).total_cmp(&(b.x - 65.).hypot(b.z)));
    assert!(
        options.len() >= 2,
        "No village lots in the regional survey {options:?}"
    );
    let (plot, door, route) = options
        .into_iter()
        .find_map(|s| {
            let [x, z] = s.door()?;
            let (sin, cos) = f64::from(s.yaw).sin_cos();
            let approach = [x + sin * 2.52, z + cos * 2.52];
            let route = trail(&app, [65, 0], approach.map(|u| u.round() as i32));
            (!route.is_empty()).then_some((s, approach, route))
        })
        .expect("no connected house approach");
    for &[x, z] in &route {
        reach(&mut app, x as f64, z as f64);
    }
    reach(&mut app, door[0], door[1]);
    let heading = |app: &mut App, yaw: f32| {
        let delta = (yaw - app.world.res::<Player>().yaw + PI).rem_euclid(TAU) - PI;
        let ticks = (delta.abs() * 30.).round() as u32;
        if ticks > 0 {
            hold(
                app,
                if delta > 0. {
                    "ArrowLeft"
                } else {
                    "ArrowRight"
                },
                ticks,
            );
        }
    };
    heading(&mut app, plot.yaw + PI);
    hold(&mut app, "KeyW", 49);
    let pos = here(&app);
    assert!((pos[1] as f32 - plot.y).abs() < 0.72);
    let signed = (pos[0] - plot.x) * f64::from(plot.yaw.sin())
        + (pos[2] - plot.z) * f64::from(plot.yaw.cos())
        - f64::from(plot.depth) * 0.5;
    assert!(
        (0.19..=0.357).contains(&signed),
        "wrong wall stand-off {signed} at {pos:?}"
    );
    heading(&mut app, plot.yaw);
    active.set(Some([plot.x, plot.z]));
    app.run_headless(1, 1000. / 60.);
    assert!(active.get().is_none());
    println!(
        "{} seed 42 home {:?} wall clearance {:0.4} m",
        app.world.res::<Definition>().style,
        plot,
        signed
    );
    reach(&mut app, door[0], door[1]);
    for &[x, z] in route.iter().rev() {
        reach(&mut app, x as f64, z as f64);
    }
    for &[x, z] in links.iter().rev() {
        reach(&mut app, x, z);
    }
    reach(&mut app, start[0], start[2]);
}

use super::assembled::driver;

/// Walk to the parked kart, drive round the bends, take the physical exit,
/// and park on the highway after several changes of floating origin.
#[test]
fn drive_to_the_countryside() {
    use driver::{frames, key, walk};
    use evani_world_engram::seeded::IslesPlan;
    for seed in [7, 42] {
        let mut app = build_app_with_seed(Some(seed));
        frames(&mut app, 3);
        let paths = app.world.res::<IslesPlan>().clone();
        for &p in &paths.trails[2][1..] {
            walk(&mut app, p);
        }
        hold(&mut app, "KeyE", 2);
        assert!(app.world.res::<Player>().driving);
        let start = here(&app);
        let facing = app.world.res::<Player>().kart.yaw;
        hold(&mut app, "KeyA", 28);
        assert_eq!(here(&app), start);
        assert_eq!(app.world.res::<Player>().kart.yaw, facing);
        frames(&mut app, 18);
        let land = Expanse::new(seed);
        let mut route = vec![
            [25.1, -14.1],
            [24., -8.7],
            [21.2, -3.6],
            [17.6, 1.9],
            [16.4, 6.1],
            [16.6, 8.5],
            [18., 11.7],
            [20.1, 14.],
            [24., 15.],
            [29., 14.4],
            [34., 11.6],
            [37.8, 7.7],
            [39., 4.2],
            [40., 1.35],
            [42., 0.25],
        ];
        for i in 22..=123 {
            let x = i as f64 * 2.;
            let t = ((x - 65.) / 17.).clamp(0., 1.);
            route.push([x, land.road_center(x) * t * t * (3. - 2. * t)]);
        }
        let mut k = 0;
        let mut blocked = 0;
        for _ in 0..2500 {
            let [x, _, z] = here(&app);
            if x >= 224. {
                break;
            }
            let p = app.world.res::<Player>();
            let car = &p.kart;
            let look = if x < 44. { 2.65 } else { 4.2 };
            while k + 1 < route.len() && (route[k][0] - x).hypot(route[k][1] - z) < look {
                k += 1;
            }
            let [dx, dz] = [route[k][0] - x, route[k][1] - z];
            let angle = ((dx.atan2(dz) as f32 - car.yaw + PI).rem_euclid(TAU)) - PI;
            let wheelbase = match app.world.res::<Definition>().style.as_str() {
                "WK01" => 1.569,
                "WK22" => 1.522,
                _ => 1.33,
            };
            let want = (-2. * wheelbase * angle.sin() / dx.hypot(dz).max(1.) as f32).atan();
            let delta = want - p.dynamics.suspension.steering;
            let target = if x < 44. {
                4.7
            } else if x < 84. {
                6.8
            } else {
                12.
            };
            key(&app, "KeyW", car.speed < target);
            key(&app, "KeyA", delta < -0.014);
            key(&app, "KeyD", delta > 0.014);
            if p.dynamics.impact {
                blocked += 1;
            } else {
                blocked = 0;
            }
            assert!(
                blocked < 12,
                "{seed} stuck at {x},{z}, yaw {} to {:?}, index {k}",
                car.yaw,
                route[k]
            );
            drop(p);
            frames(&mut app, 1);
        }
        for code in ["KeyW", "KeyA", "KeyD"] {
            key(&app, code, false);
        }
        let [x, _, z] = here(&app);
        assert!(
            x >= 224. && (land.road_center(x) - z).abs() < 2.,
            "{seed} missed exit at {x},{z} targeting {:?}",
            route[k]
        );
        hold(&mut app, "KeyS", 95);
        let stopped = here(&app);
        assert_eq!(app.world.res::<Player>().kart.speed, 0.);
        assert!(!app.world.res::<Player>().dynamics.marks.is_empty());
        assert!(app.world.res::<Region>().origin()[0] > 128);
        hold(&mut app, "KeyE", 2);
        assert!(!app.world.res::<Player>().driving);
        hold(&mut app, "KeyA", 23);
        let [u, _, v] = here(&app);
        assert!(
            (u - stopped[0]).hypot(v - stopped[2]) > 0.95,
            "walked through parked kart"
        );
        hold(&mut app, "KeyE", 2);
        assert!(app.world.res::<Player>().driving);
        assert_eq!(stopped, here(&app));
        let before = app.world.res::<Player>().kart.yaw;
        {
            let mut input = app.world.res_mut::<Input>();
            input.handle(&RawEvent::MouseButton {
                button: 0,
                down: true,
            });
            input.handle(&RawEvent::MouseMove {
                x: 350.,
                y: 100.,
                dx: 190.,
                dy: 47.,
            });
        }
        frames(&mut app, 2);
        let camera = app.world.res::<Player>().camera();
        assert_eq!(app.world.res::<Player>().kart.yaw, before);
        let angle = (camera.target[0] - camera.eye[0]).atan2(camera.target[2] - camera.eye[2]);
        assert!((before - angle).sin().abs() > 0.2);
        app.world.res_mut::<Input>().handle(&RawEvent::MouseButton {
            button: 0,
            down: false,
        });
        key(&app, "KeyW", true);
        key(&app, "KeyA", true);
        let mut off = false;
        for _ in 0..150 {
            frames(&mut app, 1);
            let [x, _, z] = here(&app);
            if land.sample(x, z).road > 1.3 {
                off = true;
                break;
            }
        }
        assert!(off, "could not drive off road {:?}", here(&app));
        println!("driven seed {seed} from {start:?} to {stopped:?}");
    }
}

/// A deliberately staged approach supplements the uninterrupted driving test.
/// Start in the lane, coast into a generated solid, stop, and reverse free.
#[test]
fn hit_a_verge_post_and_back_out() {
    use driver::{frames, key};
    let mut app = build_app_with_seed(Some(42));
    let land = Expanse::new(42);
    frames(&mut app, 2);
    let [x, z, sign] = {
        let r = app.world.res::<Region>();
        let mut target = None;
        for x in [100., 116., 84.] {
            let z = land.road_center(x) as f32;
            for sign in [-1., 1.] {
                let at = [x as f32, 0., z + sign * 4.9];
                if let Some(y) = r.supports(at)
                    && r.occupied([at[0], y, at[2]], 0.37)
                {
                    target = Some([at[0], z, sign]);
                    break;
                }
            }
            if target.is_some() {
                break;
            }
        }
        target.expect("a posted shoulder")
    };
    let y = app
        .world
        .res::<Region>()
        .supports([x, 0., z])
        .expect("highway");
    {
        let mut p = app.world.res_mut::<Player>();
        p.driving = true;
        p.kart.pos = [x, y, z];
        p.kart.prev_pos = p.kart.pos;
        p.kart.yaw = if sign > 0. { 0. } else { PI };
    }
    frames(&mut app, 3);
    key(&app, "KeyW", true);
    for _ in 0..95 {
        frames(&mut app, 1);
        if app.world.res::<Player>().dynamics.impact {
            break;
        }
    }
    let stopped = here(&app);
    let distance = (stopped[2] - f64::from(z)) * f64::from(sign);
    assert!(
        app.world.res::<Player>().dynamics.impact && (2.0..4.4).contains(&distance),
        "post at {x},{z} sign {sign}, stopped at {stopped:?}"
    );
    key(&app, "KeyW", false);
    frames(&mut app, 2);
    hold(&mut app, "KeyS", 49);
    assert!((here(&app)[2] - stopped[2]) * f64::from(sign) < -0.75);
}
