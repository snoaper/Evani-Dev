//! An uninterrupted, input-only run from the hill to the square. No teleports.
use evani_core::{
    App,
    input::{Input, KeyCode, RawEvent},
};
use evani_kit_cinematic_isles::{CinematicIslesKitPlugin, Player, configure};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
fn key(app: &App, button: &str, down: bool) {
    app.world.res_mut::<Input>().handle(&RawEvent::Key {
        code: KeyCode::new(button).unwrap_or_else(|| panic!("unknown test key {button}")),
        down,
    });
}
fn frames(app: &mut App, n: u32) {
    app.run_headless(n, 1000.0 / 60.0);
}
fn hold(app: &mut App, button: &str, n: u32) {
    key(app, button, true);
    frames(app, n);
    key(app, button, false);
    frames(app, 1);
}
fn position(app: &App) -> [f32; 3] {
    app.world.res::<Player>().pos
}
fn face(app: &mut App, yaw: f32) {
    let delta = (yaw - app.world.res::<Player>().yaw + PI).rem_euclid(TAU) - PI;
    let count = (delta.abs() * 30.).round() as u32;
    if count > 0 {
        hold(
            app,
            if delta > 0. {
                "ArrowLeft"
            } else {
                "ArrowRight"
            },
            count,
        );
    }
}
fn walk(app: &mut App, [x, z]: [f32; 2]) {
    for _ in 0..12 {
        let [u, _, v] = position(app);
        let d = (u - x).hypot(v - z);
        assert_eq!(
            app.world.res::<Player>().falls,
            0,
            "unexpected fall walking to ({x},{z})"
        );
        if d < 0.124 {
            return;
        }
        face(app, (x - u).atan2(z - v));
        let speed = if app.world.res::<Player>().side_on() {
            7.65
        } else {
            5.2
        };
        hold(app, "KeyW", (d * 60. / speed).round().clamp(1., 90.) as u32);
    }
    panic!("failed to reach {x},{z} from {:?}", position(app));
}

const WORLD: &str = include_str!("../../../apps/cinematic-isles/world.json");
fn game() -> App {
    let mut app = App::new("route").with_kit(CinematicIslesKitPlugin);
    configure(&mut app, WORLD).unwrap_or_else(|e| panic!("Valdora world: {e}"));
    frames(&mut app, 3);
    app
}

#[test]
fn continuous_route_to_the_bell_steps() {
    let mut app = game();
    for p in [
        [0., -4.5],
        [10., -4.5],
        [36., -4.],
        [49., -4.],
        [57., -11.],
        [58., -13.],
    ] {
        walk(&mut app, p);
    }
    hold(&mut app, "KeyE", 2);
    assert!(app.world.res::<Player>().driving);
    hold(&mut app, "KeyW", 60);
    let at = app.world.res::<Player>().car.pos;
    key(&app, "KeyW", true);
    hold(&mut app, "KeyD", 24);
    key(&app, "KeyW", false);
    let turned = app.world.res::<Player>().car.pos;
    println!("road {at:?} => {turned:?}");
    assert!(at[2] < -15.5 && turned[0] > at[0] + 0.24);
    hold(&mut app, "KeyE", 2);
    assert!(!app.world.res::<Player>().driving);
    for p in [
        [59., -12.],
        [52., -4.],
        [42., 10.],
        [32., 24.],
        [10., 34.],
        [-14., 36.],
        [-16., 52.],
        [-14., 62.],
        [-10., 66.],
        [-7., 66.],
        [-5.8, 66.],
        [-2.02, 66.],
    ] {
        walk(&mut app, p);
    }
    face(&mut app, FRAC_PI_2);
    key(&app, "KeyW", true);
    key(&app, "Space", true);
    frames(&mut app, 16);
    let apex = position(&app);
    key(&app, "Space", false);
    frames(&mut app, 20);
    key(&app, "KeyW", false);
    frames(&mut app, 2);
    let landing = position(&app);
    println!("leap {apex:?} => {landing:?}");
    assert!(
        apex[0].abs() < 0.24
            && apex[1] > 0.43
            && landing[0] > 1.22
            && (landing[1] - 0.26).abs() < 0.01
    );
    for p in [
        [9.5, 66.],
        [17., 66.],
        [30., 71.],
        [35., 73.],
        [55., 73.],
        [56.50, 73.],
        [56.50, 60.],
        [56.50, 55.8],
    ] {
        walk(&mut app, p);
    }
    let end = app.world.res::<Player>();
    assert_eq!(end.visited, 15);
    assert_eq!(end.falls, 0);
    assert!(end.pos[1] >= 1.1 && end.drove && end.jumped && end.grounded);
}

#[test]
fn a_missed_jump_resets_to_safe_rock() {
    let mut app = game();
    hold(&mut app, "Digit3", 2);
    hold(&mut app, "KeyW", 15);
    frames(&mut app, 66);
    let p = app.world.res::<Player>();
    assert!(p.grounded && p.pos[0] < -1.5 && !p.jumped && p.falls == 1);
}

#[test]
fn comparison_flight_corresponds_to_live_input() {
    let mut app = game();
    hold(&mut app, "Digit3", 2);
    key(&app, "KeyW", true);
    key(&app, "Space", true);
    frames(&mut app, 16);
    let mut staged = Player::default();
    staged.stage(2, true);
    let p = app.world.res::<Player>();
    for i in 0..3 {
        assert!((p.pos[i] - staged.pos[i]).abs() < 0.01);
    }
    assert!((p.vy - staged.vy).abs() < 0.01);
    assert!(!p.grounded && p.show_actor());
}

#[test]
fn world_data_has_independent_streams_and_rejects_bad_lenses() {
    use evani_kit_cinematic_isles::WorldSpec;
    let world = WorldSpec::parse(WORLD).unwrap_or_else(|e| panic!("world: {e}"));
    assert_ne!(world.stream("pass"), world.stream("trail"));
    assert!(WorldSpec::parse(&WORLD.replace("44,", "144,")).is_err());
    assert!(WorldSpec::parse(&WORLD.replace("WK24", "WK01")).is_err());
    for i in 0..4 {
        let cam = world.camera(i, 0.);
        let other = world.camera(i, 0.6);
        assert!(other.eye[0] > cam.eye[0] + 0.59);
        assert_eq!(cam.fov_y_deg, other.fov_y_deg);
    }
}

/// A second input-only journey follows the generated footpath downhill, over
/// the actual abutments and into the hill village. No landmark shortcut.
#[test]
fn over_the_river_to_the_generated_hill_town() {
    use evani_kit_cinematic_isles::Layout;
    for seed in [514263, 7, 42, 110921] {
        let mut app = App::new("north").with_kit(CinematicIslesKitPlugin);
        let text = Box::leak(WORLD.replace("514263", &seed.to_string()).into_boxed_str());
        configure(&mut app, text).unwrap_or_else(|e| panic!("world {e}"));
        frames(&mut app, 2);
        let route = app
            .world
            .res::<Layout>()
            .country
            .as_ref()
            .expect("survey")
            .route
            .clone();
        let mut bridge = false;
        for target in route {
            walk(&mut app, target);
            let player = app.world.res::<Player>();
            let [x, y, z] = player.pos;
            if (x - 8.).abs() < 0.2 && (z + 151.).abs() < 0.3 {
                assert!((y - 2.).abs() < 0.01);
                bridge = true;
            }
            assert!(player.grounded && player.falls == 0);
        }
        let [x, y, z] = position(&app);
        let plan = app.world.res::<Layout>();
        let country = plan.country.as_ref().expect("survey");
        assert!(
            bridge && x > 86. && y > 18. && z < -163.0,
            "seed {seed}: {x} {y} {z}"
        );
        assert!(country.houses.len() >= 8);
        assert!(country.blocked(86.4, 167.5));
        assert!(
            country
                .houses
                .iter()
                .all(|h| country.blocked(h.centre[0], -h.centre[2]))
        );
        assert!(country.blocked(8., 151.78));
        assert!(country.blocked(8., 149.0));
        println!(
            "seed {seed} -> bell terrace {x:.2} {y:.2} {z:.2}, {} sites",
            country.houses.len()
        );
    }
}

#[test]
fn third_person_boom_stays_in_front_of_belfry_and_house() {
    use evani_kit_cinematic_isles::Layout;
    let app = game();
    let map = app.world.res::<Layout>();
    let country = map.country.as_ref().expect("survey");
    let check = |x: f32, z: f32, yaw: f32| {
        let p = Player {
            pos: [x, map.floor(x, z).expect("ground"), z],
            yaw,
            third_person: true,
            ..Default::default()
        };
        assert!(map.permits(&p, x, z));
        let eye = p.camera(&map).eye;
        assert!(map.permits(&p, eye[0], eye[2]));
        assert!((eye[0] - x).hypot(eye[2] - z) < 3.15);
        assert!(eye[1] > p.pos[1] + 1.5);
    };
    check(86.37, -164.47, 0.);
    let lot = &country.houses[0];
    let (a, b) = lot.yaw.sin_cos();
    let delta = lot.size[2] * 0.5 + 0.85;
    check(
        lot.centre[0] + a * delta,
        lot.centre[2] + b * delta,
        lot.yaw,
    );
}

#[test]
fn disabled_uplands_never_offer_invisible_ground() {
    use evani_kit_cinematic_isles::{Layout, configure_region};
    let mut app = App::new("plateau").with_kit(CinematicIslesKitPlugin);
    configure_region(&mut app, WORLD, false).expect("fallback");
    frames(&mut app, 2);
    hold(&mut app, "KeyW", 180);
    let p = app.world.res::<Player>();
    let map = app.world.res::<Layout>();
    assert!(map.country.is_none() && map.floor(0., -135.).is_none());
    assert!(p.pos[2] > -12. && p.falls == 0);
}

#[test]
fn braking_stays_at_rest_and_reverse_needs_a_new_gesture() {
    let mut app = game();
    hold(&mut app, "Digit2", 2);
    hold(&mut app, "KeyW", 49);
    key(&app, "KeyS", true);
    frames(&mut app, 120);
    let at = app.world.res::<Player>().car.pos;
    assert_eq!(app.world.res::<Player>().car.speed, 0.);
    frames(&mut app, 75);
    assert_eq!(at, app.world.res::<Player>().car.pos);
    key(&app, "KeyS", false);
    frames(&mut app, 2);
    hold(&mut app, "KeyS", 16);
    assert!(app.world.res::<Player>().car.speed < 0.);
}

#[test]
fn a_held_run_clears_the_deck_with_the_traveller_visible() {
    let mut app = game();
    for button in ["KeyD", "KeyW"] {
        hold(&mut app, "Digit3", 2);
        key(&app, button, true);
        key(&app, "Space", true);
        frames(&mut app, 2);
        key(&app, "Space", false);
        for _ in 0..235 {
            frames(&mut app, 1);
            let p = app.world.res::<Player>();
            assert!(p.show_actor());
            assert_eq!(p.falls, 0);
            let cam = p.camera(&app.world.res::<evani_kit_cinematic_isles::Layout>());
            assert!(cam.eye[1] > -0.1);
        }
        let p = app.world.res::<Player>();
        assert!(
            p.jumped && p.grounded && p.pos[0] > 18. && (p.pos[2] - 66.).abs() < 0.1,
            "held {button} {:?}",
            p.pos
        );
        drop(p);
        key(&app, button, false);
        frames(&mut app, 2);
    }
}
#[test]
fn no_lane_clip_and_actual_thin_poles_block_both_camera_and_car() {
    use evani_kit_cinematic_isles::Layout;
    use evani_kit_kart_racer::touring::Ground;
    let mut app = game();
    hold(&mut app, "Digit2", 2);
    hold(&mut app, "KeyA", 180);
    let at = app.world.res::<Player>().car.pos;
    assert_eq!(at, [60., 5., -14.]);
    assert_eq!(app.world.res::<Player>().car.yaw, PI);
    // Back up to the open saddle before turning. The first stretch to
    // the north is a shoreline, not a flat apron.
    hold(&mut app, "KeyS", 111);
    hold(&mut app, "KeyW", 24);
    key(&app, "KeyW", true);
    hold(&mut app, "KeyA", 79);
    frames(&mut app, 42);
    key(&app, "KeyW", false);
    let p = app.world.res::<Player>();
    let map = app.world.res::<Layout>();
    assert!(p.car.pos[0] < 54.2, "{:?}", p.car.pos);
    assert!(map.track.locate(p.car.pos, 0).lateral.abs() > map.track.half_width + 1.);
    assert_eq!(map.floor(p.car.pos[0], p.car.pos[2]), Some(p.car.pos[1]));
    assert!(!map.clear([55., 0., 66.75], PI, [0.99, 2.053]));
    drop(map);
    drop(p);
    {
        let mut map = app.world.res_mut::<Layout>();
        map.barriers.push([-1., -10., 1., -10.]);
        map.barriers.push([-1., 4.5, 1., 4.5]);
        map.survey();
    }
    hold(&mut app, "Digit2", 2);
    {
        let p = app.world.res::<Player>();
        let c = p.camera(&app.world.res::<Layout>());
        assert!(c.eye[2] < -9.60 && c.eye[2] > -11.);
    }
    app.world.res_mut::<Player>().car.speed = 39.;
    hold(&mut app, "ArrowUp", 60);
    let p = app.world.res::<Player>();
    assert!(
        p.car.pos[2] >= -21.95 && p.car.pos[2] < -21.6,
        "{:?}",
        p.car.pos
    );
    assert_eq!(p.car.speed, 0.);
}

#[test]
fn steer_only_rotates_tyres_and_mouse_orbit_does_not_steer() {
    let mut app = game();
    for button in ["ArrowLeft", "KeyA", "ArrowRight", "KeyD"] {
        hold(&mut app, "Digit2", 2);
        hold(&mut app, button, 200);
        let p = app.world.res::<Player>();
        assert_eq!(p.car.pos, [60., 5., -14.]);
        assert_eq!(p.car.yaw, PI);
        assert!(p.car.steer_vis.abs() > 0.86);
        assert_eq!(p.drive.turn_rate, 0.);
    }
    {
        let mut i = app.world.res_mut::<Input>();
        i.handle(&RawEvent::MouseButton {
            button: 0,
            down: true,
        });
        i.handle(&RawEvent::MouseMove {
            x: 350.,
            y: 100.,
            dx: 190.,
            dy: 47.,
        });
    }
    frames(&mut app, 3);
    let p = app.world.res::<Player>();
    assert!(
        (p.orbit + 0.475).abs() < 0.001 && (p.orbit_pitch - 0.1175).abs() < 0.001,
        "{} {}",
        p.orbit,
        p.orbit_pitch
    );
    assert_eq!(p.car.yaw, PI);
    drop(p);
    app.world.res_mut::<Input>().handle(&RawEvent::Blur);
    frames(&mut app, 2);
    hold(&mut app, "ArrowUp", 36);
    assert!(app.world.res::<Player>().car.pos[2] < -14.6);
}

#[test]
fn no_shortcut_through_rail_or_drop_and_escape_pauses_once() {
    use evani_core::pointer_lock::{LockLoss, PointerLock};
    use evani_kit_cinematic_isles::Layout;
    let mut app = game();
    hold(&mut app, "Digit2", 2);
    {
        let mut layout = app.world.res_mut::<Layout>();
        layout.barriers.push([-1.18, -4., -1.18, 4.]);
        layout.survey();
        assert!(!layout.clear_entry([60., 5., -14.], [58.05, 5., -14.]));
        assert!(!layout.clear_entry([60., 5., -14.], [60., 9., -13.]));
        assert!(layout.clear_entry([60., 5., -14.], [61.95, 5., -14.]));
    }
    hold(&mut app, "KeyE", 2);
    let pos = app.world.res::<Player>().pos;
    assert!(pos[0] > 61.2, "unsafe driver side {pos:?}");
    hold(&mut app, "KeyE", 2);
    assert!(app.world.res::<Player>().driving);
    let held = app.world.res::<Player>().car.pos;
    {
        let mut lock = app.world.res_mut::<PointerLock>();
        lock.on_locked();
        lock.on_lost(LockLoss::Escape);
    }
    frames(&mut app, 3);
    hold(&mut app, "KeyW", 24);
    assert!(app.world.res::<Player>().paused);
    assert_eq!(held, app.world.res::<Player>().car.pos);
    hold(&mut app, "KeyP", 3);
    assert!(!app.world.res::<Player>().paused);
    hold(&mut app, "KeyV", 3);
    let view = app.world.res::<Player>().camera(&app.world.res::<Layout>());
    assert!(view.eye[2] < held[2] && view.fov_y_deg > 55.);
}

#[test]
fn driver_can_brake_and_back_out_of_a_collision() {
    use evani_kit_cinematic_isles::Layout;
    let mut app = game();
    hold(&mut app, "Digit2", 2);
    {
        let mut map = app.world.res_mut::<Layout>();
        map.barriers.push([-3., -10., 3., -10.]);
        map.survey();
    }
    hold(&mut app, "KeyW", 187);
    let hit = app.world.res::<Player>().car.pos;
    assert!(hit[2] < -21.7 && hit[2] > -22.0);
    hold(&mut app, "KeyS", 68);
    assert!(app.world.res::<Player>().car.pos[2] > hit[2] + 2.7);
    hold(&mut app, "KeyW", 39);
    assert!(app.world.res::<Player>().car.speed >= 0.);
}

#[test]
fn live_raised_deck_landing_continues_the_gear_arc() {
    let mut app = game();
    hold(&mut app, "Digit3", 2);
    key(&app, "KeyW", true);
    key(&app, "Space", true);
    let mut previous = 0.;
    let mut touch = 0;
    for tick in 1..=42 {
        frames(&mut app, 1);
        let p = app.world.res::<Player>();
        let [feet, bag] = p.action_phase();
        if p.grounded && touch == 0 {
            touch = tick;
            assert!(bag.is_some() && feet.is_none());
        }
        let gear = bag.unwrap_or(1.);
        assert!(
            (gear - previous).abs() < 0.042,
            "{tick}: {gear} from {previous}"
        );
        previous = gear;
    }
    assert_eq!(touch, 27);
    assert_eq!(previous, 1.);
}

#[cfg(feature = "expanse")]
#[test]
fn seeded_highway_can_be_driven_out_and_back_without_moving_the_vehicle_directly() {
    use evani_kit_cinematic_isles::{Layout, Surface};
    // Start the integration exercise on the physical east link. No pose
    // writes between departure and return. The driver steers using only
    // the sampled road ahead, at normal game acceleration and steering rates.
    let mut app = game();
    hold(&mut app, "Digit2", 2);
    {
        let mut map = app.world.res_mut::<Layout>();
        map.enable_expanse();
        let mut p = app.world.res_mut::<Player>();
        p.car.pos = [172., 5., 0.];
        p.car.yaw = FRAC_PI_2;
    }
    let mut peak = 0.;
    let mut distance = 0.;
    let mut max_error = 0f64;
    let mut samples = 0;
    let mut origin_changes = 0;
    let mut last = [0i64; 2];
    let mut along = 1.;
    let mut reverse = false;
    let mut done = false;
    let region = app.world.res::<Layout>().range.as_ref().unwrap().region;
    for _ in 0..22600 {
        let p = app.world.res::<Player>();
        let [x, z] = p.absolute();
        let goal = region.street(x + along * 8.15);
        let error = region.street(x) - z;
        max_error = max_error.max(error.abs());
        peak = f32::max(peak, p.car.speed);
        distance = f64::max(distance, x);
        assert!(p.car.speed.is_finite() && p.car.yaw.is_finite());
        if samples % 750 == 0 {
            println!(
                "AUTO {samples} {x} {z} v={} a={} offset={error} revers={reverse}",
                p.car.speed, p.car.yaw
            );
        }
        assert!(!p.drive.impact, "hit at {x} {z} {:?}", p.car.pos);
        if p.origin != last {
            origin_changes += 1;
            last = p.origin;
        }
        if x >= 1330. && !reverse {
            along = -1.;
        }
        if along < 0. && p.car.speed == 0. {
            reverse = true;
        }
        if reverse && x < 197. {
            done = true;
            break;
        }
        let wish = 8.15f32.atan2(((goal - z) * along) as f32);
        let a = wish - p.car.yaw;
        let delta = a.sin().atan2(a.cos()) * along as f32;
        key(&app, "ArrowLeft", delta > 0.023);
        key(&app, "ArrowRight", delta < -0.023);
        key(&app, "KeyW", along > 0. && p.car.speed < 14.2);
        key(
            &app,
            "KeyS",
            along < 0. && (p.car.speed != 0. || reverse && samples % 4 != 0),
        );
        drop(p);
        frames(&mut app, 1);
        samples += 1;
        if samples % 127 == 0 {
            let p = app.world.res::<Player>();
            let map = app.world.res::<Layout>();
            let at = p.car.pos;
            let surface = map.ground(at[0], at[2]).unwrap();
            assert_eq!(
                surface.surface,
                Surface::Asphalt,
                "at {:?} local {at:?} yaw {} speed {} offset {} along {along}",
                p.absolute(),
                p.car.yaw,
                p.car.speed,
                error
            );
            assert!((at[1] - surface.y).abs() < 0.17);
        }
    }
    println!(
        "COUNTRY out and reverse {samples} ticks, X {distance}, {origin_changes} rebases, peak {peak:.1} m/s, maximum lateral error {max_error:.2}"
    );
    assert!(
        done && origin_changes >= 2 && max_error < 1.6,
        "{}m at {:?}",
        distance,
        app.world.res::<Player>().absolute()
    );
}

#[test]
#[cfg(feature = "expanse")]
fn camera_at_one_address_is_independent_of_floating_origin() {
    use evani_kit_cinematic_isles::Layout;
    let app = game();
    let mut map = app.world.res_mut::<Layout>();
    map.enable_expanse();
    let a = Player {
        pos: [500., 11., 60.],
        ..Default::default()
    };
    let before = a.camera(&map);
    map.range.as_mut().unwrap().offset = [1024, 0];
    let b = Player {
        origin: [1024, 0],
        pos: [-524., 11., 60.],
        ..Default::default()
    };
    let after = b.camera(&map);
    assert_eq!(a.absolute(), b.absolute());
    assert_eq!(before.eye[1], after.eye[1]);
    assert_eq!(before.fov_y_deg, after.fov_y_deg);
    assert_eq!(a.zone(), b.zone());
    assert_ne!(a.zone(), 3);
}
