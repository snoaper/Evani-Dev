//! The kit as a game runs it: every starter registers its controls and
//! parameters, plays by the keys in free roam, and its automatic run meets
//! the catalogue's marks, the same every time.

use super::*;
use evani_core::App;
use evani_core::play::{PlayMode, ScriptKey, free_roam_test};
use serde_json::Value;

const DT: f64 = 1000.0 / 60.0;
const CATALOGUE: &str = include_str!("../../../catalog/mechanics/mechanics.json");

fn app(id: &'static str) -> App {
    let mut a = App::new("t").with_play_mode(PlayMode::FreeRoam).with_kit(MechanicsKit::starter(id));
    a.start();
    a
}

fn set_autoplay(a: &mut App, on: bool) {
    a.world.res_mut::<ParamRegistry>().set_by_name("kit.mechanics.autoplay", ParamValue::F32(if on { 1.0 } else { 0.0 })).unwrap();
}

/// Play the starter's script to its end; the run's numbers.
fn run_script(a: &mut App) -> Value {
    run_watched(a, |_| {})
}

/// [`run_script`], with a look at the game after every step (where the
/// player stands, to hold a run to its script's own words).
fn run_watched(a: &mut App, mut each: impl FnMut(&App)) -> Value {
    set_autoplay(a, true);
    for _ in 0..3000 {
        a.run_headless(1, DT);
        each(a);
        if a.world.res::<Telemetry>().done {
            break;
        }
    }
    let t = a.world.res::<Telemetry>().clone();
    assert!(t.done && t.autoplay, "the script ended: {}", t.json());
    serde_json::from_str(&t.json()).unwrap()
}

/// The starters a test loops over: every one compiled in, or only those named
/// in `MECH_ONLY=<id>[,<id>]` (to work on one starter at a time; unset, none
/// is left out).
fn starters() -> Vec<&'static str> {
    let only = std::env::var("MECH_ONLY").unwrap_or_default();
    compiled().into_iter().filter(|c| only.is_empty() || only.split(',').any(|i| i == *c)).collect()
}

fn catalogue() -> Vec<Value> {
    let c: Value = serde_json::from_str(CATALOGUE).unwrap();
    c["mechanics"].as_array().unwrap().clone()
}

#[test]
fn every_starter_is_in_the_catalogue_in_its_order_and_compiled_in_here() {
    let cat = catalogue();
    let ids: Vec<&str> = cat.iter().map(|m| m["id"].as_str().unwrap()).collect();
    let mut last = 0;
    for (id, on) in STARTERS {
        assert!(*on, "the tests build every starter (feature `all`): `{id}` is off");
        let at = ids.iter().position(|c| c == id).unwrap_or_else(|| panic!("`{id}` is not in catalog/mechanics/mechanics.json"));
        assert!(at >= last, "`{id}` is out of the catalogue's order");
        last = at;
        assert_eq!(cat[at]["feature"].as_str(), Some(format!("evani-mechanics/{id}").as_str()));
    }
    assert_eq!(compiled().len(), STARTERS.len());
}

#[test]
fn every_starter_registers_its_parameters_actions_touch_controls_and_pause() {
    for id in starters() {
        let a = app(id);
        assert_eq!(a.world.res::<evani_core::overlay::ErrorLog>().error_count(), 0, "{id}");
        let reg = a.world.res::<ParamRegistry>();
        let mine: Vec<&str> = reg.defs().iter().filter(|d| d.name.starts_with(&format!("kit.mechanics.{id}."))).map(|d| d.name.as_str()).collect();
        assert!(mine.len() >= 8, "{id}: its own tunables: {mine:?}");
        for d in reg.defs().iter().filter(|d| d.name.starts_with("kit.mechanics.")) {
            assert_eq!(d.owner, "kit.mechanics", "{}", d.name);
            assert!(!d.description.is_empty(), "{} says what it does", d.name);
        }
        assert!(reg.id("kit.mechanics.autoplay").is_some() && reg.id("kit.mechanics.zone.box_friction").is_some());
        drop(reg);
        assert!(a.world.res::<Input>().action_id("pause").is_some(), "{id}");
        let touch = a.world.try_res::<TouchControls>().unwrap_or_else(|| panic!("{id} has no touch controls"));
        assert!(touch.layout().controls.len() >= 3, "{id}");
    }
}

#[test]
fn the_automatic_run_meets_the_catalogues_marks_for_every_starter() {
    let cat = catalogue();
    for id in starters() {
        let run = run_script(&mut app(id));
        let marks = &cat.iter().find(|m| m["id"] == id).unwrap()["run"];
        let n = |v: &Value| v.as_f64().unwrap();
        // The run's numbers, to read with `--nocapture` (the checksum shows whether a change moved a run).
        println!("{id}: {run}");
        assert_eq!(run["mechanic"], id);
        assert!(n(&run["moved_m"]) >= n(&marks["moved_m"]), "{id} moved: {run}");
        assert!(n(&run["boxes_knocked"]) >= n(&marks["boxes_knocked"]), "{id} boxes knocked over: {run}");
        if marks["landed_on_box"] == true {
            assert_eq!(run["landed_on_box"], true, "{id} stood on a box: {run}");
        }
    }
}

#[test]
fn the_same_script_gives_the_same_numbers_every_time() {
    for id in starters() {
        let mut a = app(id);
        let first = run_script(&mut a);
        // Again in the same game: switched off, moved about by hand, switched on.
        set_autoplay(&mut a, false);
        a.run_headless(90, DT);
        let again = run_script(&mut a);
        assert_eq!(first, again, "{id}: a second run in the same game");
        // And in a fresh game.
        assert_eq!(first, run_script(&mut app(id)), "{id}: a fresh game");
        assert_ne!(first["checksum"], "00000000");
    }
}

/// The keys the free-roam test plays for starter `id`: a walk, a jump, a
/// turn to the right, a run, a walk back. Falling blocks' piece falls by
/// itself and every new one comes in at the well's middle, so it plays its
/// own: the piece held right to the wall, turned there, a cell back left;
/// the marks it is held to are the same.
fn free_roam_keys(id: &str) -> Vec<ScriptKey> {
    if id == "fallingblocks" {
        return vec![ScriptKey::down(0.5, "KeyD"), ScriptKey::up(1.5, "KeyD"), ScriptKey::down(2.0, "KeyW"), ScriptKey::up(2.1, "KeyW"), ScriptKey::down(2.5, "KeyA"), ScriptKey::up(2.55, "KeyA")];
    }
    vec![ScriptKey::down(0.5, "KeyW"), ScriptKey::down(1.5, "Space"), ScriptKey::up(1.7, "Space"), ScriptKey::down(3.0, "KeyD"), ScriptKey::up(4.0, "KeyD"), ScriptKey::down(4.5, "ShiftLeft"), ScriptKey::up(8.0, "KeyW"), ScriptKey::down(8.5, "KeyS"), ScriptKey::down(9.0, "KeyE"), ScriptKey::up(11.0, "KeyS")]
}

#[test]
fn every_starter_plays_by_the_keys_in_free_roam() {
    for id in starters() {
        let mut a = app(id);
        let start = a.world.res::<Active>().0.player().pos;
        let script = free_roam_keys(id);
        free_roam_test(&mut a, 12.0, &script).unwrap_or_else(|e| panic!("{id}: {e}"));
        let p = a.world.res::<Active>().0.player().pos;
        let far = ((p[0] - start[0]).powi(2) + (p[2] - start[2]).powi(2)).sqrt();
        assert!(p.iter().all(|v| v.is_finite()) && far > 2.0 && p[1] > -0.01, "{id}: from {start:?} to {p:?}");
        let half = a.world.res::<Zone>().half;
        assert!(p[0].abs() <= half && p[2].abs() <= half, "{id} stays in the zone: {p:?}");
        let t = a.world.res::<Telemetry>();
        assert!(!t.autoplay && !t.done && t.moved_m > 2.0, "{id}: {}", t.json());
    }
}

#[test]
fn pause_holds_everything_and_every_starter_draws_its_placeholder() {
    for id in starters() {
        let mut a = app(id);
        a.run_headless(30, DT);
        a.world.res_mut::<Run>().paused = true;
        let ticks = a.world.res::<Telemetry>().ticks;
        a.run_headless(30, DT);
        assert_eq!(a.world.res::<Telemetry>().ticks, ticks, "{id}: paused");
        // The draw, with no GPU: the zone, then the camera and the placeholder.
        let look = LookData::default();
        let paint = Paint::new(&look);
        let mut rw = RenderWorld::default();
        let zone = a.world.res::<Zone>();
        zone.draw(&mut rw, &paint);
        let zone_meshes = rw.meshes.len();
        assert!(zone_meshes >= 20 && !rw.decals.is_empty(), "{id}: ground, kerbs and boxes");
        a.world.res::<Active>().0.draw(&mut Draw { rw: &mut rw, paint, zone: &zone });
        assert!(rw.meshes.len() >= zone_meshes + 7, "{id}: its placeholder");
        assert!(rw.camera.eye[1] >= camera::MIN_EYE && rw.camera.eye != rw.camera.target, "{id}: {:?}", rw.camera);
    }
}

#[cfg(feature = "explore")]
#[test]
fn the_explore_run_walks_jumps_onto_the_low_box_runs_off_it_into_the_tall_box_and_walks_off_to_the_right() {
    let mut a = app("explore");
    let free = |x: f32, z: f32, half_y: f32| a.world.res::<Zone>().bodies.bodies.iter().position(|b| !b.is_fixed() && (b.pos[0] - x).abs() < 0.05 && (b.pos[2] - z).abs() < 0.05 && (b.half[1] - half_y).abs() < 0.01).unwrap();
    // The shared zone's low wide box at the middle and its tall thin one 5 m on.
    let (low, tall) = (free(0.0, 0.0, 0.3), free(0.0, 5.0, 0.9));
    let look = LookData::default();
    // By script step: its speed along the ground (m/s, from where it went),
    // the steps it stood on the low box, and the camera: the lowest its eye
    // came and every step it was inside a box.
    let (mut ticks, mut last) = (0u32, a.world.res::<Active>().0.player().pos);
    let (mut walk_top, mut on_low, mut eye_low, mut eye_in_box) = (0.0f32, 0u32, f32::MAX, 0u32);
    let run = run_watched(&mut a, |a| {
        let p = a.world.res::<Active>().0.player();
        // The script's step just played (the run counts its own steps from 1).
        let now = a.world.res::<Telemetry>().ticks;
        if now > ticks {
            let v = ((p.pos[0] - last[0]).powi(2) + (p.pos[2] - last[2]).powi(2)).sqrt() * 60.0 / (now - ticks) as f32;
            // The script: rest 30, walk 60, jump, walk 40, rest 30, run 90, right 60, rest 30.
            if (31..=90).contains(&now) {
                walk_top = walk_top.max(v);
            }
            on_low += u32::from(p.on_box == Some(low));
        }
        (ticks, last) = (now, p.pos);
        let mut rw = RenderWorld::default();
        let zone = a.world.res::<Zone>();
        a.world.res::<Active>().0.draw(&mut Draw { rw: &mut rw, paint: Paint::new(&look), zone: &zone });
        eye_low = eye_low.min(rw.camera.eye[1]);
        eye_in_box += u32::from(zone.bodies.bodies.iter().any(|b| camera::inside(rw.camera.eye, b, 0.0)));
    });
    let run_top = run["extra"]["top_speed"].as_f64().unwrap();
    println!("explore: walked at {walk_top} m/s, ran at {run_top} m/s at most, {on_low} steps on the low box, the eye at least {eye_low} m up, {eye_in_box} steps in a box, ends at {last:?}");
    assert!((walk_top - 4.0).abs() < 0.05, "it sped up to its walking speed (4 m/s): {walk_top}");
    assert!((run_top - 7.0).abs() < 0.01, "and with run held to its running speed (7 m/s), never more: {run}");
    assert_eq!(run["extra"]["jumps"].as_f64(), Some(1.0), "one press, one jump: {run}");
    assert!(on_low >= 30, "it jumped onto the low box and stood there: {on_low} steps: {run}");
    let after = boxes_after(&a);
    println!("explore boxes after the run (index, tipped, place): {after:?}");
    let tipped: Vec<usize> = after.iter().filter(|b| b.1).map(|b| b.0).collect();
    assert_eq!(tipped, vec![tall], "it ran off the low box into the tall box, and that is the one that tips: {run}");
    let heading = run["extra"]["heading"].as_f64().unwrap();
    assert!((heading + core::f64::consts::FRAC_PI_2).abs() < 0.01 && last[0] < -2.0, "it walked off to the camera's right (-x) and faces that way: heading {heading}, at {last:?}");
    assert!(eye_low >= camera::MIN_EYE && eye_in_box == 0, "the camera stayed above the ground and out of every box: lowest {eye_low}, {eye_in_box} steps in a box");
    assert!((run["extra"]["cam_lowest"].as_f64().unwrap() - f64::from(eye_low)).abs() < 1e-4, "its own report agrees: {run}");
}

#[cfg(feature = "explore")]
#[test]
fn every_action_a_key_drives_in_explore_has_a_touch_control_on_that_same_action() {
    use evani_core::input::Binding;
    use evani_core::touch::Control;
    let a = app("explore");
    let touch = a.world.res::<TouchControls>();
    let named = |action: &str| {
        touch.layout().controls.iter().any(|c| match c {
            Control::Button(b) => b.action == action,
            Control::Stick(s) => s.x_action.as_deref() == Some(action) || s.y_action.as_deref() == Some(action),
            Control::LookPad(l) => l.x_action.as_deref() == Some(action) || l.y_action.as_deref() == Some(action),
        })
    };
    let keyed: Vec<String> = a.world.res::<Input>().actions().iter().filter(|d| d.bindings.iter().any(|b| matches!(b, Binding::Key(_) | Binding::KeyAxis { .. }))).map(|d| d.name.clone()).collect();
    for want in ["move_x", "move_y", "run", "jump", "look_x", "look_y", "pause"] {
        assert!(keyed.iter().any(|k| k == want), "`{want}` is driven by a key: {keyed:?}");
    }
    for k in &keyed {
        assert!(named(k), "`{k}` is driven by a key, and needs a touch control on the same action");
    }
    // The mouse's look actions are on the look pad, and pause is a tap.
    assert!(named("aim_x") && named("aim_y"));
    assert!(touch.layout().controls.iter().any(|c| matches!(c, Control::Button(b) if b.action == "pause" && b.mode == evani_core::touch::ButtonMode::Tap)));
}

#[cfg(feature = "explore")]
#[test]
fn the_explore_camera_turns_on_the_arrow_keys_within_its_tilt_parameters_and_looks_at_its_look_height() {
    let mut a = app("explore");
    let set = |a: &mut App, name: &str, v: f32| a.world.res_mut::<ParamRegistry>().set_by_name(name, ParamValue::F32(v)).unwrap();
    set(&mut a, "kit.mechanics.explore.cam_pitch_max", 35.0);
    set(&mut a, "kit.mechanics.explore.cam_pitch_min", -12.0);
    set(&mut a, "kit.mechanics.explore.look_height", 1.0);
    let look = LookData::default();
    let pose = |a: &App| {
        let mut rw = RenderWorld::default();
        let zone = a.world.res::<Zone>();
        a.world.res::<Active>().0.draw(&mut Draw { rw: &mut rw, paint: Paint::new(&look), zone: &zone });
        rw.camera
    };
    // Tilt = the eye's height over the look point against its distance out.
    let tilt = |c: &evani_core::camera::CameraPose| {
        let (dx, dy, dz) = (c.eye[0] - c.target[0], c.eye[1] - c.target[1], c.eye[2] - c.target[2]);
        dy.atan2((dx * dx + dz * dz).sqrt()).to_degrees()
    };
    // Held ArrowDown tilts it down over the biped as far as cam_pitch_max, ArrowUp below level as far as cam_pitch_min.
    free_roam_test(&mut a, 2.0, &[ScriptKey::down(0.1, "ArrowDown"), ScriptKey::up(1.9, "ArrowDown")]).unwrap();
    let c = pose(&a);
    let feet = a.world.res::<Active>().0.player().pos;
    assert!((tilt(&c) - 35.0).abs() < 0.1, "held at cam_pitch_max: {} degrees", tilt(&c));
    assert!((c.target[1] - feet[1] - 1.0).abs() < 0.01, "it looks at look_height on the biped: {c:?}, feet {feet:?}");
    free_roam_test(&mut a, 2.0, &[ScriptKey::down(0.1, "ArrowUp"), ScriptKey::up(1.9, "ArrowUp")]).unwrap();
    let c = pose(&a);
    assert!((tilt(&c) + 12.0).abs() < 0.1 && c.eye[1] >= camera::MIN_EYE, "held at cam_pitch_min, still above the ground: {} degrees, {c:?}", tilt(&c));
    // ArrowLeft turns it round the biped; its distance stays the parameter's.
    let before = pose(&a);
    free_roam_test(&mut a, 1.0, &[ScriptKey::down(0.1, "ArrowLeft"), ScriptKey::up(0.6, "ArrowLeft")]).unwrap();
    let after = pose(&a);
    let flat = |c: &evani_core::camera::CameraPose| [c.eye[0] - c.target[0], c.eye[2] - c.target[2]];
    let (b, f) = (flat(&before), flat(&after));
    let turned = (b[0] * f[1] - b[1] * f[0]).atan2(b[0] * f[0] + b[1] * f[1]).to_degrees().abs();
    assert!((50.0..=70.0).contains(&turned), "half a second at 120 degrees a second: {turned} degrees");
}

#[cfg(feature = "driving")]
#[test]
fn the_driving_run_knocks_the_boxes_over_brakes_and_backs_up_turns_right_slides_on_the_handbrake_and_coasts_to_a_stop() {
    use crate::driving::{CORNER_R, CORNER_X, CORNER_Z, PARTS, START};
    let mut a = app("driving");
    // The shared zone's tall thin box at the middle, 5 m up the lane, and the six cubes of its pyramid at 14 m.
    let (tall, pyramid) = {
        let z = a.world.res::<Zone>();
        let free = |f: &dyn Fn(&evani_physics::bodies::Body) -> bool| z.bodies.bodies.iter().enumerate().filter(|(_, b)| !b.is_fixed() && f(b)).map(|(i, _)| i).collect::<Vec<usize>>();
        (free(&|b| b.half[1] > 0.8 && b.pos[0].abs() < 0.05 && (b.pos[2] - 5.0).abs() < 0.05)[0], free(&|b| (b.pos[2] - 14.0).abs() < 0.05))
    };
    assert_eq!(pyramid.len(), 6);
    // After every step: where the car is; its speed ahead, its slide across
    // and its heading; whether it stands on a box; and for each box the step
    // it first tipped past 45 degrees.
    let (mut track, mut own, mut first, mut on_box) = (Vec::<[f32; 3]>::new(), Vec::<[f32; 3]>::new(), Vec::<Option<usize>>::new(), false);
    let run = run_watched(&mut a, |a| {
        let m = a.world.res::<Active>();
        let r = m.0.report();
        let n = |k: &str| r.iter().find(|x| x.0 == k).map_or(f32::NAN, |x| x.1);
        own.push([n("speed"), n("slide"), n("heading")]);
        let z = a.world.res::<Zone>();
        first.resize(z.bodies.bodies.len(), None);
        for (i, b) in z.bodies.bodies.iter().enumerate() {
            if first[i].is_none() && !b.is_fixed() && b.up()[1] < core::f32::consts::FRAC_1_SQRT_2 {
                first[i] = Some(track.len());
            }
        }
        on_box |= m.0.player().on_box.is_some();
        track.push(m.0.player().pos);
    });
    // The step each part of the script ends on (exclusive): stand, gas, brake, gas and right, handbrake, coast.
    let ends: Vec<usize> = PARTS.iter().scan(0usize, |s, n| {
        *s += *n as usize;
        Some(*s)
    }).collect();
    let part = |k: usize| (if k == 0 { 0 } else { ends[k - 1] })..ends[k];
    let speed = |r: core::ops::Range<usize>| own[r].iter().map(|o| o[0]).collect::<Vec<f32>>();
    let n = |k: &str| run["extra"][k].as_f64().unwrap() as f32;
    // The gas: how fast it got, and its biggest fall in one step (the throttle alone only ever adds speed).
    let gas = speed(part(1));
    let (fastest, fall) = (gas.iter().fold(0.0f32, |m, v| m.max(*v)), gas.windows(2).fold(0.0f32, |m, w| m.min(w[1] - w[0])));
    let over: Vec<(usize, usize)> = first.iter().enumerate().filter_map(|(i, s)| s.map(|s| (i, s))).collect();
    // The brake: the step it stood still, and how fast it backed at the end.
    let stood = part(2).find(|k| own[*k][0].abs() < 0.5);
    let backing = own[ends[2] - 1][0];
    // Gas and right: how much the throttle braked the backing car in its first 10 steps, and the heading.
    let braked = own[ends[2] + 9][0] - backing;
    let (heading_in, heading_out) = (own[ends[2] - 1][2], own[ends[3] - 1][2]);
    let reverse_up = part(3).map(|k| own[k][2]).fold(f32::MIN, f32::max);
    // The handbrake: the heading turned in its first 15 steps against the 15 before it, and its slide.
    let turned = |from: usize| own[from + 14][2] - own[from - 1][2];
    let (gripping, swinging) = (turned(ends[3] - 15), turned(ends[3]));
    let slide = part(4).map(|k| own[k][1].abs()).fold(0.0f32, f32::max);
    let scrubbed = own[ends[4] + 30][1].abs();
    let (last, edge) = (track.len() - 1, track.iter().fold(0.0f32, |m, p| m.max(p[0].abs()).max(p[2].abs())));
    let still = track[last - 30];
    println!("driving: gas to {fastest} m/s, falling at most {fall} m/s in a step; boxes over (box, step) {over:?} (the tall box {tall}, the pyramid {pyramid:?}); stood still on step {stood:?}, backing at {backing} m/s; the throttle braked it {braked} m/s in 10 steps; heading {heading_in} to {heading_out} (up to {reverse_up} backing); on the handbrake it turned {swinging} rad in 15 steps against {gripping} gripping, sliding up to {slide} m/s, {scrubbed} m/s half a second after; ends at {:?} (30 steps before {still:?}), {} m/s; farthest from the middle {edge} m", track[last], n("speed"));
    assert!(track[ends[0] - 1] == START && own[ends[0] - 1][0] == 0.0, "it stands at the start: {:?}", track[ends[0] - 1]);
    assert!(fastest > 20.0 && n("top_speed") <= 22.0, "full throttle down the lane takes it near its top speed (22 m/s) and never past it: {fastest}: {run}");
    assert!(fall < -0.1, "the boxes it drove into slowed it, throttle and all: {fall} m/s in a step");
    assert!(first[tall].is_some_and(|s| part(1).contains(&s)) && pyramid.iter().any(|i| first[*i].is_some_and(|s| s < ends[2])), "it knocked the tall box over at speed and the pyramid's cubes before it stopped: {over:?}");
    assert!(stood.is_some() && backing < -5.0 && n("reverse_top") <= 6.01, "the brake held it to a stop, then backed it up to its reverse top speed (6 m/s): {stood:?}, {backing}");
    assert!(braked > 3.0, "the throttle braked the backing car at the brake's strength (22 m/s2: 3.7 m/s in 10 steps; the throttle's own would give 1.5): {braked}");
    assert!(reverse_up > heading_in + 0.05 && heading_out < heading_in - 0.5 && own[ends[3] - 1][0] > 5.0, "steering right turned it the other way while it still backed, then right once it drove ahead: {heading_in} up to {reverse_up}, then {heading_out}");
    assert!(swinging < gripping * 1.2 && slide > 2.0, "the handbrake swung its rear out: it turned further ({swinging} against {gripping}) and slid {slide} m/s sideways");
    assert!(scrubbed < 0.1 && n("speed") == 0.0 && track[last] == still, "let go, the tyres scrubbed the slide away ({scrubbed} m/s) and it coasted to a stop: {:?}", track[last]);
    assert!(!on_box && run["landed_on_box"] == false && n("slide_top") > 2.0, "it never rode on a box: {run}");
    let reach = (CORNER_Z * CORNER_Z + CORNER_X * CORNER_X).sqrt() + CORNER_R;
    assert!(edge + reach < 30.0, "all inside the zone (its edge at 30 m): {edge} m from the middle at most");
}

#[cfg(feature = "enterexit")]
#[test]
fn the_enterexit_run_walks_to_the_car_gets_in_drives_into_the_row_of_cubes_stops_gets_out_and_walks_away() {
    use crate::car::Car;
    use crate::enterexit::{CAR_START, DOOR};
    use crate::foot::{CHEST_Y, FEET_R};
    let mut a = app("enterexit");
    // The shared zone's row of cubes: the three free cubes at z = 3.
    let row: Vec<usize> = {
        let z = a.world.res::<Zone>();
        z.bodies.bodies.iter().enumerate().filter(|(_, b)| !b.is_fixed() && (b.pos[2] - 3.0).abs() < 0.01 && (b.half[1] - 0.5).abs() < 0.01).map(|(i, _)| i).collect()
    };
    assert_eq!(row.len(), 3);
    let own = |a: &App, k: &str| a.world.res::<Active>().0.report().iter().find(|x| x.0 == k).map_or(f32::NAN, |x| x.1);
    let look = LookData::default();
    // After every step: who holds the player (0 on foot, 1 to the door, 2
    // getting in, 3 driving, 4 getting out), where the player and the car
    // are, the drawn camera's eye, the step and mode each row cube first
    // tipped in, and the steps the biped on foot was inside a box.
    let (mut modes, mut track, mut car, mut eyes, mut tipped, mut in_box) = (Vec::<u8>::new(), Vec::<[f32; 3]>::new(), Vec::<[f32; 3]>::new(), Vec::<[f32; 3]>::new(), vec![None; 3], 0u32);
    let run = run_watched(&mut a, |a| {
        let m = own(a, "mode") as u8;
        modes.push(m);
        let p = a.world.res::<Active>().0.player().pos;
        track.push(p);
        car.push([own(a, "car_x"), own(a, "car_z"), own(a, "car_speed")]);
        let mut rw = RenderWorld::default();
        let zone = a.world.res::<Zone>();
        a.world.res::<Active>().0.draw(&mut Draw { rw: &mut rw, paint: Paint::new(&look), zone: &zone });
        eyes.push(rw.camera.eye);
        for (k, i) in row.iter().enumerate() {
            if tipped[k].is_none() && zone.bodies.bodies[*i].up()[1] < core::f32::consts::FRAC_1_SQRT_2 {
                tipped[k] = Some((modes.len() - 1, m));
            }
        }
        if m <= 1 {
            let deep = |h: f32| zone.bodies.bodies.iter().any(|b| camera::inside([p[0], p[1] + h, p[2]], b, FEET_R - 0.02));
            in_box += u32::from(deep(FEET_R) || deep(CHEST_Y));
        }
    });
    let mut story: Vec<u8> = modes.clone();
    story.dedup();
    let first = |m: u8| modes.iter().position(|x| *x == m).unwrap();
    let back_on_foot = first(4) + modes[first(4)..].iter().position(|x| *x == 0).unwrap();
    let start = Car::at(CAR_START, 0.0);
    let door = start.point(DOOR);
    let pressed_at = track[first(1)];
    let reach = ((pressed_at[0] - door[0]).powi(2) + (pressed_at[2] - door[1]).powi(2)).sqrt();
    let left = car[first(4)];
    let out = track[back_on_foot];
    let parked = Car::at([left[0], 0.0, left[1]], run["extra"]["car_heading"].as_f64().unwrap() as f32);
    let beside = parked.local([out[0], out[2]]);
    let away = |p: [f32; 3]| ((p[0] - left[0]).powi(2) + (p[2] - left[1]).powi(2)).sqrt();
    let step_max = eyes.windows(2).map(|w| ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2) + (w[1][2] - w[0][2]).powi(2)).sqrt()).fold(0.0f32, f32::max);
    let eye_low = eyes.iter().map(|e| e[1]).fold(f32::MAX, f32::min);
    println!("enterexit: story {story:?}; E pressed {reach} m from the door; row cubes first tipped (step, mode) {tipped:?}; the car left at {left:?}, the biped out at {beside:?} on its axes, {} m away at the end; the eye at least {eye_low} m up, at most {step_max} m in a step; {in_box} steps in a box; {run}", away(*track.last().unwrap()));
    assert_eq!(story, vec![0, 1, 2, 3, 4, 0], "walk, to the door, in, drive, out, walk: {run}");
    assert!(reach <= 2.0 + 1e-4, "E was pressed within the reach of the door: {reach} m");
    assert!(run["extra"]["car_top_speed"].as_f64().unwrap() > 12.0, "it drove the car at speed: {run}");
    assert!(tipped.iter().any(|t| t.is_some_and(|(_, m)| m == 3)), "driving into the row of cubes knocked one over: {tipped:?}");
    assert_eq!(left[2], 0.0, "it stopped before it got out: {left:?}");
    assert!(car[first(4)..].iter().all(|c| c[0] == left[0] && c[1] == left[1]), "the car stays where it was left");
    assert!((beside[0] - DOOR[0]).abs() < 1e-3 && (beside[1] - DOOR[1]).abs() < 1e-3, "out at the driver's door, the first clear spot: {beside:?}");
    assert!(away(*track.last().unwrap()) > away(out) + 4.0, "then walked away from the car: {out:?} to {:?}", track.last());
    assert_eq!(in_box, 0, "on foot the biped was never inside a box");
    assert!(eye_low >= camera::MIN_EYE && step_max < 0.6, "the camera never went under the ground or cut: {eye_low} m up at least, {step_max} m in a step at most");
    assert!((run["extra"]["cam_jump"].as_f64().unwrap() - f64::from(step_max)).abs() < 1e-3, "its own report agrees: {run}");
    assert_eq!((run["extra"]["entries"].as_f64(), run["extra"]["exits"].as_f64(), run["extra"]["refused"].as_f64()), (Some(1.0), Some(1.0), Some(0.0)), "{run}");
}

#[cfg(feature = "enterexit")]
#[test]
fn every_action_a_key_drives_in_enterexit_has_a_touch_control_on_that_same_action() {
    use evani_core::input::Binding;
    use evani_core::touch::Control;
    let a = app("enterexit");
    let touch = a.world.res::<TouchControls>();
    let named = |action: &str| {
        touch.layout().controls.iter().any(|c| match c {
            Control::Button(b) => b.action == action,
            Control::Stick(s) => s.x_action.as_deref() == Some(action) || s.y_action.as_deref() == Some(action),
            Control::LookPad(l) => l.x_action.as_deref() == Some(action) || l.y_action.as_deref() == Some(action),
        })
    };
    let keyed: Vec<String> = a.world.res::<Input>().actions().iter().filter(|d| d.bindings.iter().any(|b| matches!(b, Binding::Key(_) | Binding::KeyAxis { .. }))).map(|d| d.name.clone()).collect();
    for want in ["move_x", "move_y", "run", "jump", "look_x", "look_y", "enter", "pause"] {
        assert!(keyed.iter().any(|k| k == want), "`{want}` is driven by a key: {keyed:?}");
    }
    for k in &keyed {
        assert!(named(k), "`{k}` is driven by a key, and needs a touch control on the same action");
    }
    // The pad's triggers are no key's: W and S (and the move stick) drive the car.
    assert!(!keyed.iter().any(|k| k == "throttle" || k == "brake"), "{keyed:?}");
    assert!(named("aim_x") && named("aim_y"));
    assert!(touch.layout().controls.iter().any(|c| matches!(c, Control::Button(b) if b.action == "enter" && b.mode == evani_core::touch::ButtonMode::Tap)));
    assert!(touch.layout().controls.iter().any(|c| matches!(c, Control::Button(b) if b.action == "pause" && b.mode == evani_core::touch::ButtonMode::Tap)));
}

#[cfg(feature = "rpg")]
#[test]
fn the_rpg_run_opens_the_chest_heals_at_the_shrine_and_throws_the_lever() {
    let run = run_script(&mut app("rpg"));
    let x = &run["extra"];
    assert_eq!((x["uses"].as_f64(), x["level"].as_f64(), x["gate_open"].as_f64()), (Some(3.0), Some(2.0), Some(1.0)), "{run}");
    assert_eq!(x["health"].as_f64(), Some(100.0), "healed from 60 to the maximum: {run}");
    assert!(x["stamina"].as_f64().unwrap() < 100.0, "the sprint cost stamina: {run}");
}

/// Each free box after a run: (index, tipped past 45 degrees, where it is).
fn boxes_after(a: &App) -> Vec<(usize, bool, [f32; 3])> {
    let z = a.world.res::<Zone>();
    z.bodies.bodies.iter().enumerate().filter(|(_, b)| !b.is_fixed()).map(|(i, b)| (i, b.up()[1] < core::f32::consts::FRAC_1_SQRT_2, b.pos)).collect()
}

#[cfg(feature = "submersible")]
#[test]
fn the_submersible_run_tips_the_tall_sunken_box_lifts_the_raft_and_drifts_to_a_stop_awash() {
    use crate::scenes::water::{SINKS, float_height};
    let mut a = app("submersible");
    // The tall thin sunken box at the middle of the basin (the other tall one
    // stands at x 6), and the floating raft at (0, 12).
    let (tall, raft) = {
        let z = a.world.res::<Zone>();
        let find = |f: &dyn Fn(&evani_physics::bodies::Body) -> bool| z.bodies.bodies.iter().position(|b| !b.is_fixed() && f(b)).unwrap();
        (find(&|b| b.half[1] > 0.8 && b.pos[0].abs() < 0.05 && b.pos[2].abs() < 0.05), find(&|b| b.half == [1.0, 0.25, 1.0]))
    };
    let mut raft_high = f32::MIN;
    let run = run_watched(&mut a, |a| raft_high = raft_high.max(a.world.res::<Zone>().bodies.bodies[raft].pos[1]));
    let after = boxes_after(&a);
    println!("submersible boxes after the run (index, tipped, place): {after:?}");
    let x = &run["extra"];
    // The script's own words: down to the floor (nose down) and along it into
    // the tall sunken box, which tips, and only that one of the sunken boxes;
    assert!(after.iter().any(|b| b.0 == tall && b.1), "the tall sunken box tipped: {run}");
    let z = a.world.res::<Zone>();
    let sunk_tipped: Vec<usize> = after.iter().filter(|b| b.1 && z.bodies.bodies[b.0].tag == SINKS).map(|b| b.0).collect();
    assert_eq!(sunk_tipped, vec![tall], "and of the sunken boxes only that one: {run}");
    assert!(x["sunk_pushed"].as_f64() >= Some(1.0) && x["deepest"].as_f64() > Some(5.0), "rammed along the floor: {run}");
    // on and up (nose up) under the raft, which is lifted and bobs back down to float;
    let floats = float_height([1.0, 0.25, 1.0], z.bodies.bodies[raft].tag);
    assert!(raft_high > floats + 0.3 && x["floats_bobbed"].as_f64() >= Some(1.0) && x["bob_m"].as_f64() > Some(0.3), "the raft was lifted from {floats} to {raft_high}: {run}");
    assert!((z.bodies.bodies[raft].pos[1] - floats).abs() < 0.3, "and floats again: {:?}", z.bodies.bodies[raft].pos);
    assert!(x["dive_tilt"].as_f64() < Some(-0.1) && x["climb_tilt"].as_f64() > Some(0.1), "it tipped nose down diving and nose up climbing: {run}");
    // then the thrust let go: it drifts to a stop, awash at the surface.
    assert_eq!(x["speed"].as_f64(), Some(0.0), "stopped: {run}");
    assert_eq!(x["depth"].as_f64().map(|d| (d * 100.0).round() / 100.0), Some(0.45), "awash at the surface: {run}");
}

#[cfg(feature = "digging")]
#[test]
fn the_digging_run_drops_the_tall_box_off_the_rim_and_ends_in_its_tunnel() {
    use crate::scenes::dig::{TALL, TOP};
    let mut a = app("digging");
    let tall = a.world.res::<Zone>().bodies.bodies.iter().position(|b| !b.is_fixed() && (0..3).all(|k| (b.pos[k] - TALL[k]).abs() < 0.05)).unwrap();
    let run = run_script(&mut a);
    let after = boxes_after(&a);
    println!("digging boxes after the run (index, tipped, place): {after:?}");
    let b = after.iter().find(|b| b.0 == tall).unwrap();
    assert!(b.1 && b.2[1] < TALL[1] - 0.5, "the tall box at the rim fell and went over when the block under it was dug: {b:?}");
    assert_eq!(after.iter().filter(|b| b.1).count(), 1, "and nothing else did: {after:?}");
    let dug = a.world.res::<Zone>().dig.dug;
    let height = run["extra"]["height"].as_f64().unwrap();
    println!("digging: {dug} blocks dug, the biped ends at height {height}");
    assert!(dug >= 5, "it dug down to the bedrock and a way ahead: {dug} blocks");
    assert!((height - 1.0).abs() < 0.01 && height < f64::from(TOP), "it ends standing on the bedrock, under the top: {run}");
}

#[cfg(feature = "platformer")]
#[test]
fn the_platformer_run_lands_on_its_low_box_stands_on_both_ledges_and_tips_the_tall_box() {
    use crate::platformer::{LANE, LEDGE_HALF, LEDGES, LOW_BOX_X, TALL_BOX_X};
    let mut a = app("platformer");
    // Its own two boxes on the lane: the low wide one and the tall thin one.
    let on_lane = |x: f32, half_y: f32| a.world.res::<Zone>().bodies.bodies.iter().position(|b| !b.is_fixed() && (b.pos[0] - x).abs() < 0.05 && (b.pos[2] - LANE).abs() < 0.05 && (b.half[1] - half_y).abs() < 0.01).unwrap();
    let (low, tall) = (on_lane(LOW_BOX_X, 0.3), on_lane(TALL_BOX_X, 0.9));
    // Steps spent standing on the low box, and at each ledge's top within its length.
    let (mut on_low, mut on_ledge) = (0u32, [0u32; 2]);
    let run = run_watched(&mut a, |a| {
        let p = a.world.res::<Active>().0.player();
        on_low += u32::from(p.on_box == Some(low));
        for (k, (x, top)) in LEDGES.iter().enumerate() {
            on_ledge[k] += u32::from((p.pos[1] - top).abs() < 1e-3 && (p.pos[0] - x).abs() <= LEDGE_HALF);
        }
    });
    println!("platformer: {on_low} steps on the low box, {on_ledge:?} on the ledges");
    assert!(on_low >= 30, "it jumped onto its low box and stood there: {on_low} steps: {run}");
    assert!(on_ledge.iter().all(|n| *n >= 30), "it stood on both ledges, its feet over each one's length: {on_ledge:?}: {run}");
    assert_eq!(run["extra"]["double_jumps"].as_f64(), Some(1.0), "the first ledge took the one double jump: {run}");
    assert_eq!(run["extra"]["lane_z"].as_f64(), Some(f64::from(LANE)), "held to its lane: {run}");
    let after = boxes_after(&a);
    println!("platformer boxes after the run (index, tipped, place): {after:?}");
    let tipped: Vec<usize> = after.iter().filter(|b| b.1).map(|b| b.0).collect();
    assert_eq!(tipped, vec![tall], "it ran off the second ledge into the tall box, and that is the one that tips: {run}");
}

#[cfg(feature = "topdown")]
#[test]
fn the_topdown_run_dashes_into_the_tall_box_and_walks_back_down_facing_up_the_picture() {
    let mut a = app("topdown");
    // The shared zone's tall thin box, at the middle and 5 m up the picture.
    let tall = a.world.res::<Zone>().bodies.bodies.iter().position(|b| !b.is_fixed() && b.half[1] > 0.8 && b.pos[0].abs() < 0.05 && (b.pos[2] - 5.0).abs() < 0.05).unwrap();
    let start = a.world.res::<Active>().0.player().pos;
    // Its fastest step (m/s) and how far up the picture (+z) it got.
    let (mut last, mut fastest, mut far_up) = (start, 0.0f32, start[2]);
    let run = run_watched(&mut a, |a| {
        let p = a.world.res::<Active>().0.player().pos;
        fastest = fastest.max(((p[0] - last[0]).powi(2) + (p[2] - last[2]).powi(2)).sqrt() * 60.0);
        far_up = far_up.max(p[2]);
        last = p;
    });
    println!("topdown: fastest {fastest} m/s, up the picture to z {far_up}, ends at {last:?}");
    assert_eq!(run["extra"]["dashes"].as_f64(), Some(1.0), "one dash: {run}");
    assert!((13.0..=14.5).contains(&fastest), "the dash is a burst at its own speed (14 m/s; a walk is 5): {fastest} m/s");
    let after = boxes_after(&a);
    println!("topdown boxes after the run (index, tipped, place): {after:?}");
    let tipped: Vec<usize> = after.iter().filter(|b| b.1).map(|b| b.0).collect();
    assert_eq!(tipped, vec![tall], "it dashed into the tall box, and that is the one that tips: {run}");
    let facing = run["extra"]["facing"].as_f64().unwrap();
    assert!(far_up - last[2] > 3.0 && facing.abs() < 0.1, "it walked back down the picture ({} m) still facing up it (heading {facing}): {run}", far_up - last[2]);
}

#[cfg(feature = "firstperson")]
#[test]
fn the_firstperson_run_looks_down_from_the_low_box_tips_the_tall_box_and_turns_right() {
    let mut a = app("firstperson");
    let free = |x: f32, z: f32, half_y: f32| a.world.res::<Zone>().bodies.bodies.iter().position(|b| !b.is_fixed() && (b.pos[0] - x).abs() < 0.05 && (b.pos[2] - z).abs() < 0.05 && (b.half[1] - half_y).abs() < 0.01).unwrap();
    // The shared zone's low wide box at the middle and its tall thin one 5 m on.
    let (low, tall) = (free(0.0, 0.0, 0.3), free(0.0, 5.0, 0.9));
    let look = LookData::default();
    // Steps on the low box and the steepest look down from it (how far the
    // view falls over 1 m); how far the camera ever is from its eyes; the
    // farthest it gets along +z; where it is and which way it looks, last.
    let (mut on_low, mut steepest, mut eye_off, mut far_z) = (0u32, 0.0f32, 0.0f32, f32::MIN);
    let (mut last, mut view) = ([0.0f32; 3], [0.0f32; 3]);
    let run = run_watched(&mut a, |a| {
        let p = a.world.res::<Active>().0.player();
        let mut rw = RenderWorld::default();
        let zone = a.world.res::<Zone>();
        a.world.res::<Active>().0.draw(&mut Draw { rw: &mut rw, paint: Paint::new(&look), zone: &zone });
        let c = &rw.camera;
        view = [c.target[0] - c.eye[0], c.target[1] - c.eye[1], c.target[2] - c.eye[2]];
        eye_off = eye_off.max((c.eye[1] - p.pos[1] - 1.62).abs());
        if p.on_box == Some(low) {
            on_low += 1;
            steepest = steepest.min(view[1]);
        }
        far_z = far_z.max(p.pos[2]);
        last = p.pos;
    });
    println!("firstperson: {on_low} steps on the low box, the steepest look from it {steepest}, the eye off by {eye_off} m, to z {far_z}, ends at {last:?} looking {view:?}");
    assert!(eye_off < 0.01, "the camera is at its eyes, 1.62 m above its feet, all along: off by {eye_off} m");
    assert!(on_low >= 30 && steepest < -0.8, "it stood on the low box and looked down at its feet from there ({on_low} steps; the view falls {steepest} m over 1 m): {run}");
    let after = boxes_after(&a);
    println!("firstperson boxes after the run (index, tipped, place): {after:?}");
    let tipped: Vec<usize> = after.iter().filter(|b| b.1).map(|b| b.0).collect();
    assert_eq!(tipped, vec![tall], "it ran off the low box into the tall box, and that is the one that tips: {run}");
    let (heading, tilt) = (run["extra"]["heading"].as_f64().unwrap(), run["extra"]["tilt"].as_f64().unwrap());
    assert!((heading + core::f64::consts::FRAC_PI_2).abs() < 0.01 && tilt.abs() < 0.01, "a quarter turn to the right, looking level again: {run}");
    assert!(view[0] < -0.99 && last[0] < -3.5 && far_z - last[2] < 0.1, "and it walked the way it then looked (-x), no further along +z: ends at {last:?} looking {view:?}");
}

#[cfg(feature = "climbing")]
#[test]
fn the_climbing_run_pulls_up_onto_the_big_box_climbs_the_wall_and_shoves_the_tall_box_off_its_top() {
    use crate::climbing::{BIG_BOX, TOP_BOX, WALL};
    let mut a = app("climbing");
    let own = |at: [f32; 3]| a.world.res::<Zone>().bodies.bodies.iter().position(|b| !b.is_fixed() && (0..3).all(|k| (b.pos[k] - at[k]).abs() < 0.05)).unwrap();
    // Its own two free boxes: the big one to pull up onto and the tall thin one on the wall's top.
    let (big, tall) = (own(BIG_BOX.0), own(TOP_BOX.0));
    let (top, end_x) = (WALL.0[1] + WALL.1[1], WALL.0[0] - WALL.1[0]);
    // Steps spent standing on the big box and on the wall's top; the most
    // the big box is ever off its place; the steps each box spent tipped
    // past 45 degrees; where the climber is last.
    let (mut on_big, mut on_top, mut big_off, mut last) = (0u32, 0u32, 0.0f32, [0.0f32; 3]);
    let mut past = Vec::<u32>::new();
    let run = run_watched(&mut a, |a| {
        let p = a.world.res::<Active>().0.player();
        on_big += u32::from(p.on_box == Some(big));
        on_top += u32::from((p.pos[1] - top).abs() < 1e-3);
        last = p.pos;
        let z = a.world.res::<Zone>();
        let b = z.bodies.bodies[big].pos;
        big_off = big_off.max(((b[0] - BIG_BOX.0[0]).powi(2) + (b[2] - BIG_BOX.0[2]).powi(2)).sqrt());
        past.resize(z.bodies.bodies.len(), 0);
        for (i, b) in z.bodies.bodies.iter().enumerate() {
            past[i] += u32::from(!b.is_fixed() && b.up()[1] < core::f32::consts::FRAC_1_SQRT_2);
        }
    });
    let after = boxes_after(&a);
    let fell = after.iter().find(|b| b.0 == tall).unwrap();
    let n = |k: &str| run["extra"][k].as_f64().unwrap();
    println!("climbing: {on_big} steps on the big box (it was shoved {big_off} m at most), {on_top} steps on the wall's top, ends at {last:?}; steps tipped {past:?}; the tall box ends {fell:?}");
    assert!(on_big >= 30 && big_off < 0.05, "it pulled up onto the big box and stood there, and the box stood where it was: {on_big} steps, shoved {big_off} m: {run}");
    assert_eq!((n("pulls"), n("holds")), (2.0, 1.0), "a pull-up onto the box, one hold on the wall, a pull-up over its top: {run}");
    assert!(n("least_stamina") < 85.0 && n("stamina") == 100.0 && (n("highest") - f64::from(top)).abs() < 0.01, "the climb cost stamina, which came back on the top, {top} m up: {run}");
    let tipped: Vec<usize> = past.iter().enumerate().filter(|(_, n)| **n > 0).map(|(i, _)| i).collect();
    assert_eq!(tipped, vec![tall], "along the top into the tall box, and that is the only box that ever goes over: {past:?}");
    assert!(fell.2[1] < 1.0 && fell.2[0] < end_x, "it was shoved off the end of the wall and lies on the ground beyond it: {fell:?}");
    assert!(on_top >= 120 && (last[1] - top).abs() < 1e-3 && last[0] > end_x + 0.35, "the climber stops on the top, its feet short of the end, and stays there: {on_top} steps, ends at {last:?}");
}

#[cfg(feature = "climbing")]
#[test]
fn the_climbing_big_boxs_weight_is_a_parameter_that_changes_the_box_in_the_zone() {
    use crate::climbing::{BIG_BOX, BIG_BOX_MASS};
    let mut a = app("climbing");
    let big = a.world.res::<Zone>().bodies.bodies.iter().position(|b| !b.is_fixed() && (0..3).all(|k| (b.pos[k] - BIG_BOX.0[k]).abs() < 0.05)).unwrap();
    {
        let reg = a.world.res::<ParamRegistry>();
        let d = reg.defs().iter().find(|d| d.name == "kit.mechanics.climbing.big_box_mass").expect("the big box's weight is a registered parameter");
        assert_eq!((reg.f32_handle(&d.name).map(|h| reg.f32(h)), d.unit.as_str()), (Some(BIG_BOX_MASS), "kg"), "{d:?}");
    }
    // The same shove (300 kg m/s through its middle) at each weight: the speed it gives is the shove over the weight.
    let shove = |a: &mut App| {
        a.run_headless(1, DT);
        let mut z = a.world.res_mut::<Zone>();
        let (at, before) = (z.bodies.bodies[big].pos, z.bodies.bodies[big].vel[2]);
        z.bodies.apply_impulse(big, at, [0.0, 0.0, 300.0]);
        z.bodies.bodies[big].vel[2] - before
    };
    let heavy = shove(&mut a);
    a.world.res_mut::<ParamRegistry>().set_by_name("kit.mechanics.climbing.big_box_mass", ParamValue::F32(300.0)).unwrap();
    let light = shove(&mut a);
    assert!((heavy - 300.0 / BIG_BOX_MASS).abs() < 1e-4 && (light - 1.0).abs() < 1e-4, "at {BIG_BOX_MASS} kg the shove gives {heavy} m/s, at 300 kg {light} m/s");
    // And a fresh zone (the automatic run starts from one) builds the box at the weight set.
    set_autoplay(&mut a, true);
    assert!((shove(&mut a) - 1.0).abs() < 1e-4, "the box built for the run weighs what the parameter says");
}

#[cfg(feature = "boat")]
#[test]
fn the_boat_run_bobs_knocks_its_buoy_flat_turns_right_and_drifts_on() {
    use crate::boat::{BUOY, START};
    let mut a = app("boat");
    // Its own buoy, straight ahead of the start: tall, riding high.
    let buoy = a.world.res::<Zone>().bodies.bodies.iter().position(|b| !b.is_fixed() && (b.pos[0] - BUOY[0]).abs() < 0.05 && (b.pos[2] - BUOY[1]).abs() < 0.05 && (b.half[1] - 1.0).abs() < 0.01).unwrap();
    // How far above and below the still surface it ever rides, and where it is last.
    let (mut high, mut low, mut last) = (0.0f32, 0.0f32, START);
    // For each box, the steps it spent tipped past 45 degrees. The buoy's
    // lean is its up axis against straight up (1 upright, 0 lying flat): the
    // flattest it gets and where it started and ended.
    let (mut past, mut flattest, mut lean) = (Vec::<u32>::new(), 1.0f32, 1.0f32);
    let from = a.world.res::<Zone>().bodies.bodies[buoy].pos;
    let run = run_watched(&mut a, |a| {
        let p = a.world.res::<Active>().0.player().pos;
        high = high.max(p[1] - START[1]);
        low = low.min(p[1] - START[1]);
        last = p;
        let z = a.world.res::<Zone>();
        past.resize(z.bodies.bodies.len(), 0);
        for (i, b) in z.bodies.bodies.iter().enumerate() {
            past[i] += u32::from(!b.is_fixed() && b.up()[1] < core::f32::consts::FRAC_1_SQRT_2);
        }
        lean = z.bodies.bodies[buoy].up()[1];
        flattest = flattest.min(lean);
    });
    let to = a.world.res::<Zone>().bodies.bodies[buoy].pos;
    let pushed = ((to[0] - from[0]).powi(2) + (to[2] - from[2]).powi(2)).sqrt();
    println!("boat: rides {high} m above and {low} m below the still surface, ends at {last:?}");
    println!("boat: steps each box spent tipped past 45 degrees: {past:?}; the buoy (box {buoy}) lay as flat as {flattest}, ends leaning {lean}, pushed {pushed} m");
    assert!((0.2..=0.3).contains(&high) && (-0.3..=-0.05).contains(&low), "set down from 0.25 m it bobs below its waterline, and it never leaves the surface: {high} m above, {low} m below");
    let n = |k: &str| run["extra"][k].as_f64().unwrap();
    assert!(n("top_speed") > 6.0, "full ahead it gets under way: {run}");
    // A floating box has no face to come to rest on: the buoy is knocked flat,
    // then comes back up as the boat shoves it on. So the run is held to the
    // knock itself, not to how the buoy lies at the end.
    let tipped: Vec<usize> = past.iter().enumerate().filter(|(_, n)| **n > 0).map(|(i, _)| i).collect();
    assert_eq!(tipped, vec![buoy], "it rammed its own buoy, and that is the only box ever tipped past 45 degrees: {past:?}");
    assert!(past[buoy] >= 30 && flattest < 0.1, "the buoy was knocked flat, for longer than a blink: {} steps past 45 degrees, as flat as {flattest}", past[buoy]);
    assert!(pushed > 10.0 && lean > core::f32::consts::FRAC_1_SQRT_2, "then it is shoved on and comes back up in the water: pushed {pushed} m, ends leaning {lean}");
    assert!((-1.7..=-1.3).contains(&n("heading")), "a quarter turn to the right under way (the heading falls): {run}");
    assert!(n("speed") > 0.5 && n("speed") < n("top_speed") * 0.5 && last[0] < -10.0, "the throttle let go, it drifts on the new way (-x), slowing: ends at {last:?}: {run}");
}

#[cfg(feature = "spaceship")]
#[test]
fn the_spaceship_run_coasts_through_the_gate_stops_before_the_wall_and_moves_on_each_axis() {
    use crate::scenes::space::{GATE, HIGH};
    let mut a = app("spaceship");
    let hangs = |at: [f32; 3]| a.world.res::<Zone>().bodies.bodies.iter().position(|b| !b.is_fixed() && (0..3).all(|k| (b.pos[k] - at[k]).abs() < 0.05)).unwrap();
    let [gx, gy, gz] = GATE;
    // The gate's two cubes and the tall thin box just past them.
    let mut gate = vec![hangs([gx - 1.2, gy - 0.45, gz]), hangs([gx + 1.2, gy + 0.45, gz]), hangs([gx, gy + 1.3, gz + 5.0])];
    gate.sort_unstable();
    // Where the ship is after every step, how upright the view is (the
    // camera's up against straight up: it rolls with the ship), and the
    // steps each box spent tipped past 45 degrees.
    let look = LookData::default();
    let (mut track, mut upright, mut past) = (Vec::<[f32; 3]>::new(), Vec::<f32>::new(), Vec::<u32>::new());
    let run = run_watched(&mut a, |a| {
        track.push(a.world.res::<Active>().0.player().pos);
        let z = a.world.res::<Zone>();
        let mut rw = RenderWorld::default();
        a.world.res::<Active>().0.draw(&mut Draw { rw: &mut rw, paint: Paint::new(&look), zone: &z });
        upright.push(rw.camera.up[1]);
        past.resize(z.bodies.bodies.len(), 0);
        for (i, b) in z.bodies.bodies.iter().enumerate() {
            past[i] += u32::from(!b.is_fixed() && b.up()[1] < core::f32::consts::FRAC_1_SQRT_2);
        }
    });
    let gone = |from: [f32; 3], to: [f32; 3]| [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let far = |d: [f32; 3]| (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let n = |k: &str| run["extra"][k].as_f64().unwrap() as f32;
    // The script's quiet moments: stopped after the gate (steps 280 and 290),
    // the strafe and the lift done (450, as the roll ends), the roll back and
    // the turn done (600), the end. The rolls are steps 397 to 516.
    let (stopped, moved, turned, end) = (track[290], track[450], track[600], track[track.len() - 1]);
    let rolled = upright[397..517].iter().copied().fold(1.0f32, f32::min);
    println!("spaceship: stopped at {stopped:?}, after the strafe and the lift {moved:?}, after the turns {turned:?}, ends at {end:?}; the view rolled to {rolled} and ends {}; tipped {past:?}", upright[upright.len() - 1]);
    let tipped: Vec<usize> = past.iter().enumerate().filter(|(_, n)| **n > 0).map(|(i, _)| i).collect();
    assert_eq!(tipped, gate, "coasting through the gate it set its two cubes and the tall box tumbling, and nothing else: {past:?}");
    // Its nose is 1.9 m ahead of its middle; the wall's near face is 0.5 m before the gate's line + 14 m.
    assert!(far(gone(track[280], stopped)) < 1e-4 && stopped[2] + 1.9 < gz + 14.0 - 0.5 && stopped[2] > gz + 5.0, "with everything let go the flight assist stopped it in front of the wall of boxes: at {stopped:?}");
    let d = gone(stopped, moved);
    assert!((-6.0..=-4.0).contains(&d[0]) && (3.5..=5.5).contains(&d[1]) && d[2].abs() < 0.05, "a strafe to the right (-x) and a move up, each braked by the assist, nothing along its nose: {d:?}");
    assert!(far(gone(moved, turned)) < 0.1, "the rolls and the turn move it nowhere: {moved:?} to {turned:?}");
    assert!(upright[396] > 0.999 && rolled < 0.95 && upright[upright.len() - 1] > 0.9, "the roll shows in the view, which comes back near level: level {}, rolled to {rolled}, ends {}", upright[396], upright[upright.len() - 1]);
    assert!(n("ahead_x") > 0.9 && (0.1..=0.45).contains(&n("ahead_y")) && n("up_y") > 0.85, "level again, a quarter turn to the left (+x) with the nose a little up: {run}");
    let d = gone(turned, end);
    let l = far(d);
    assert!(l > 8.0 && (d[0] / l - n("ahead_x")).abs() < 0.02 && (d[1] / l - n("ahead_y")).abs() < 0.02, "ahead again, the way its nose now points: {d:?}: {run}");
    assert!(far(gone(track[track.len() - 11], end)) < 1e-4 && n("speed") < 1e-6 && end[1] < HIGH - 5.0, "let go, the flight assist stopped it (not the top of the volume, {HIGH} m): ends at {end:?}");
}

#[cfg(feature = "hover")]
#[test]
fn the_hover_run_boosts_into_the_tall_box_drifts_a_quarter_turn_into_the_pyramid_and_stops_inside_the_zone() {
    use crate::hover::{START, TURN_AT};
    let mut a = app("hover");
    // The shared zone's low wide box and its tall thin box on the lane, and the six cubes of its pyramid 9 m further on.
    let (low, tall, pyramid) = {
        let z = a.world.res::<Zone>();
        let free = |f: &dyn Fn(&evani_physics::bodies::Body) -> bool| z.bodies.bodies.iter().enumerate().filter(|(_, b)| !b.is_fixed() && f(b)).map(|(i, _)| i).collect::<Vec<usize>>();
        (free(&|b| b.half[0] > 0.9 && b.pos[0].abs() < 0.05 && b.pos[2].abs() < 0.05)[0], free(&|b| b.half[1] > 0.8 && b.pos[0].abs() < 0.05 && (b.pos[2] - 5.0).abs() < 0.05)[0], free(&|b| (b.pos[2] - 14.0).abs() < 0.05))
    };
    assert_eq!(pyramid.len(), 6);
    // After every step: where the craft is; its speed ahead, its slide across
    // and its heading; and for each box the step it first tipped past 45 degrees.
    let (mut track, mut own, mut first) = (Vec::<[f32; 3]>::new(), Vec::<[f32; 3]>::new(), Vec::<Option<usize>>::new());
    let run = run_watched(&mut a, |a| {
        let m = a.world.res::<Active>();
        let r = m.0.report();
        let n = |k: &str| r.iter().find(|x| x.0 == k).map_or(f32::NAN, |x| x.1);
        own.push([n("speed"), n("slide"), n("heading")]);
        let z = a.world.res::<Zone>();
        first.resize(z.bodies.bodies.len(), None);
        for (i, b) in z.bodies.bodies.iter().enumerate() {
            if first[i].is_none() && !b.is_fixed() && b.up()[1] < core::f32::consts::FRAC_1_SQRT_2 {
                first[i] = Some(track.len());
            }
        }
        track.push(m.0.player().pos);
    });
    let n = |k: &str| run["extra"][k].as_f64().unwrap() as f32;
    let (turn, turned, last) = (TURN_AT.0 as usize, TURN_AT.1 as usize - 1, track.len() - 1);
    let far = |a: [f32; 3], b: [f32; 3]| ((a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
    let (into, slide, heading) = (own[turn - 1][0], own[turned][1], own[turned][2]);
    let edge = track.iter().fold(0.0f32, |m, p| m.max(p[0].abs()).max(p[2].abs()));
    let hit: Vec<(usize, usize)> = pyramid.iter().filter_map(|i| first[*i].map(|s| (*i, s))).collect();
    // The step the first of the pyramid's cubes went over, and the low box's place at the end.
    let drifted = hit.iter().map(|h| h.1).min().unwrap_or(0);
    let shoved = boxes_after(&a).iter().find(|b| b.0 == low).map_or(0.0, |b| far(b.2, [0.0; 3]));
    println!("hover: hovering at {:?} after 20 steps; the low box ends {shoved} m from its place, the tall box went over at step {:?}; into the turn (step {turn}) at {into} m/s, at {:?}; the turn over (step {turned}) heading {heading}, sliding {slide} m/s, {} m/s ahead, at {:?}; pyramid cubes over (box, step): {hit:?}, the first while sliding {} m/s and {} m/s ahead; ends at {:?}, {} m/s ahead, sliding {} m/s; farthest from the middle {edge} m", track[19], first[tall], track[turn - 1], own[turned][0], track[turned], own[drifted][1], own[drifted][0], track[last], n("speed"), n("slide"));
    assert!(track[19][0] == START[0] && track[19][2] == START[2] && (track[19][1] - 0.7).abs() < 0.01, "it hovers where it stands, at its ride height: {:?}", track[19]);
    assert!(n("boosts") == 1.0 && n("top_speed") > 20.5, "one boost, to more than the fans alone ever give (the thrust over the drag: 20 m/s): {run}");
    assert!(shoved > 2.0 && first[tall].is_some_and(|s| s < turn), "the boost took it down the lane into the low box and the tall box: the low one is shoved on ({shoved} m), the tall one went over before the turn: {:?}", first[tall]);
    assert!((heading - core::f32::consts::FRAC_PI_2).abs() < 0.01 && slide > into * 0.5 && slide > own[turned][0].abs() && track[turned][2] - track[turn - 1][2] > 3.0, "a quarter turn to the left with the thrust off: it then points along +x and slides on along +z across its heading, with more than half the speed it had: heading {heading}, slide {slide} after {into}, ahead {}", own[turned][0]);
    assert!(!hit.is_empty() && hit.iter().all(|h| h.1 >= turn) && own[drifted][1] > own[drifted][0].abs(), "the drift carried it sideways into the pyramid: its first cube went over after the turn began, the craft sliding faster than it went ahead: {hit:?}");
    assert!(track[last][0] - track[turned][0] > 5.0, "out of the turn the thrust took it the way it then pointed (+x): {:?} to {:?}", track[turned], track[last]);
    assert!(far(track[last - 30], track[last]) < 0.1 && n("speed").abs() < 0.3 && n("slide") < 0.3, "the brake stopped it: {run}");
    assert!(edge < 26.0, "all inside the zone, never near its edge (30 m): {edge} m from the middle at most");
}

#[cfg(feature = "strategy")]
#[test]
fn the_strategy_run_sends_three_units_tips_the_tall_box_and_walks_them_all_round_the_steps() {
    let mut a = app("strategy");
    // The shared zone's tall thin box, at the middle and 5 m up the picture.
    let tall = a.world.res::<Zone>().bodies.bodies.iter().position(|b| !b.is_fixed() && b.half[1] > 0.8 && b.pos[0].abs() < 0.05 && (b.pos[2] - 5.0).abs() < 0.05).unwrap();
    // After every step: where the lead unit is; how many units are still on
    // their way; the camera's height; and for each box the steps it spent
    // tipped past 45 degrees.
    let (mut track, mut walking, mut cam, mut past) = (Vec::<[f32; 3]>::new(), Vec::<f32>::new(), Vec::<f32>::new(), Vec::<u32>::new());
    let run = run_watched(&mut a, |a| {
        let m = a.world.res::<Active>();
        let r = m.0.report();
        let n = |k: &str| r.iter().find(|x| x.0 == k).map_or(f32::NAN, |x| x.1);
        walking.push(n("walking"));
        cam.push(n("cam_height"));
        track.push(m.0.player().pos);
        let z = a.world.res::<Zone>();
        past.resize(z.bodies.bodies.len(), 0);
        for (i, b) in z.bodies.bodies.iter().enumerate() {
            past[i] += u32::from(!b.is_fixed() && b.up()[1] < core::f32::consts::FRAC_1_SQRT_2);
        }
    });
    let n = |k: &str| run["extra"][k].as_f64().unwrap() as f32;
    let far = |a: [f32; 3], b: [f32; 2]| ((a[0] - b[0]).powi(2) + (a[2] - b[1]).powi(2)).sqrt();
    // The script's three orders are given on steps 20, 172 and 324 (the lead's places: 3 -1, then -0.9 7, then 13 2).
    let (first, second, last) = (track[171], track[323], track[track.len() - 1]);
    // The third leg: the steps the lead took to get there, the longest it was ever held up (under 1 m/s), and how far up the picture it went round the steps (their far end is at z 6.5).
    let there = (324..track.len()).find(|k| far(track[*k], [13.0, 2.0]) < 0.3);
    let (mut held, mut longest, mut round_z) = (0u32, 0u32, f32::MIN);
    for k in 325..there.unwrap_or(track.len()) {
        let v = far(track[k], [track[k - 1][0], track[k - 1][2]]) * 60.0;
        held = if v < 1.0 { held + 1 } else { 0 };
        longest = longest.max(held);
        round_z = round_z.max(track[k][2]);
    }
    let tipped: Vec<usize> = past.iter().enumerate().filter(|(_, n)| **n > 0).map(|(i, _)| i).collect();
    println!("strategy: the lead after the first order {first:?}, after the second {second:?}, ends {last:?}; the third leg took {:?} steps, held up {longest} steps at most, round the steps at z {round_z}; still walking at the end of each leg {} {} {}; the camera from {} m to {} m; tipped {past:?}", there.map(|t| t - 324), walking[171], walking[323], walking[walking.len() - 1], cam[0], cam[cam.len() - 1]);
    assert!(far(first, [3.0, -1.0]) < 0.3 && walking[171] == 0.0, "all three sent up past the low box: they are there and stand: the lead at {first:?}, {} still walking", walking[171]);
    assert!(far(second, [-0.9, 7.0]) < 0.3 && walking[323] == 0.0, "the lead alone sent on: it is there and stands: {second:?}");
    assert_eq!(tipped, vec![tall], "on its way it walked through the tall box, and that is the only box that ever goes over: {past:?}");
    assert!(there.is_some() && longest < 10 && round_z > 6.5 + 0.35, "all three sent across to beyond the steps: the lead walked round their far end without being held up: {there:?}, held up {longest} steps, round at z {round_z}");
    assert!(far(last, [13.0, 2.0]) < 0.3 && last[1] < 0.01, "and stands at its place beyond them, on the ground: {last:?}");
    assert_eq!((n("orders"), n("selected"), n("walking"), n("gave_up")), (3.0, 3.0, 0.0, 0.0), "three orders, all three units selected again, every one arrived and none gave its order up: {run}");
    assert!(cam[cam.len() - 1] > cam[0] + 5.0 && n("cam_x") > 5.0, "the camera panned after them and zoomed out: {run}");
}

#[cfg(feature = "runner")]
#[test]
fn the_runner_run_jumps_the_low_box_knocks_the_stack_over_slides_under_the_bar_and_tips_the_tall_box() {
    use crate::scenes::track::LANES;
    let mut a = app("runner");
    // The track's boxes the script meets: the low box and the stack of three in the middle lane, the tall thin box in the right lane.
    let (low, stack, tall) = {
        let z = a.world.res::<Zone>();
        let at = |lane: usize, zed: f32, half_y: f32| z.bodies.bodies.iter().enumerate().filter(|(_, b)| !b.is_fixed() && (b.pos[0] - LANES[lane]).abs() < 0.05 && (b.pos[2] - zed).abs() < 0.05 && (b.half[1] - half_y).abs() < 0.01).map(|(i, _)| i).collect::<Vec<usize>>();
        (at(1, -58.0, 0.25)[0], at(1, -44.0, 0.5), at(2, -16.0, 0.9)[0])
    };
    assert_eq!(stack.len(), 3);
    let low_from = a.world.res::<Zone>().bodies.bodies[low].pos;
    // After every step: where the runner is; its pace, lane, whether it slides, and its knocks so far; and for each box the step it first tipped past 45 degrees.
    let (mut track, mut own, mut first) = (Vec::<[f32; 3]>::new(), Vec::<[f32; 4]>::new(), Vec::<Option<usize>>::new());
    let run = run_watched(&mut a, |a| {
        let m = a.world.res::<Active>();
        let r = m.0.report();
        let n = |k: &str| r.iter().find(|x| x.0 == k).map_or(f32::NAN, |x| x.1);
        own.push([n("pace"), n("lane"), n("sliding"), n("knocks")]);
        let z = a.world.res::<Zone>();
        first.resize(z.bodies.bodies.len(), None);
        for (i, b) in z.bodies.bodies.iter().enumerate() {
            if first[i].is_none() && !b.is_fixed() && b.up()[1] < core::f32::consts::FRAC_1_SQRT_2 {
                first[i] = Some(track.len());
            }
        }
        track.push(m.0.player().pos);
    });
    let n = |k: &str| run["extra"][k].as_f64().unwrap() as f32;
    let last = track.len() - 1;
    // The step it first passes a place along the track.
    let passes = |zed: f32| track.iter().position(|p| p[2] >= zed).unwrap_or(last);
    // Into the stack: the step of the first knock, the pace before it and the least pace in the second after it.
    let hit = own.iter().position(|o| o[3] >= 1.0).unwrap_or(last);
    let (before, least) = (own[hit.saturating_sub(1)][0], own[hit..(hit + 60).min(last)].iter().fold(f32::MAX, |m, o| m.min(o[0])));
    let stack_over: Vec<Option<usize>> = stack.iter().map(|i| first[*i]).collect();
    // Under the bar (its faces are at z -30.12 and -29.88; the chest is 0.35 m round): the steps its chest is under it, and whether it slid, in the left lane, through all of them.
    let (under_from, under_to) = (passes(-30.12 - 0.35), passes(-29.88 + 0.35));
    let slid_under = own[under_from..=under_to].iter().all(|o| o[2] == 1.0 && o[1] == 0.0);
    let knocks_under = own[under_to][3] - own[under_from.saturating_sub(1)][3];
    let at_tall = passes(-16.0 - 0.6);
    let tipped: Vec<usize> = first.iter().enumerate().filter(|(_, s)| s.is_some()).map(|(i, _)| i).collect();
    let low_to = a.world.res::<Zone>().bodies.bodies[low].pos;
    println!("runner: the first knock on step {hit} at {:?} (pace {before} to {least} at least); the stack's cubes went over on steps {stack_over:?}; under the bar on steps {under_from} to {under_to} (slid all the way in the left lane: {slid_under}, knocks there {knocks_under}); at the tall box on step {at_tall} in lane {} (it went over on step {:?}); every box that went over {tipped:?} (the stack {stack:?}, the tall box {tall}); the low box from {low_from:?} to {low_to:?}; ends {:?} in lane {}, pace {}, {} knocks", track[hit], own[at_tall][1], first[tall], track[last], n("lane"), n("pace"), n("knocks"));
    assert!(n("jumps") == 1.0 && (0..3).all(|k| (low_from[k] - low_to[k]).abs() < 0.01), "a jump over the low box: one jump, and the box is where it was: {low_from:?} to {low_to:?}: {run}");
    assert!((track[hit][2] + 44.5).abs() < 0.6 && least < before - 1.5 && stack_over.iter().any(|s| s.is_some_and(|s| s < under_from)), "into the stack in the middle lane: the pace falls ({before} to {least}) and the stack goes over before the bar is reached: {stack_over:?}");
    assert!(n("slides") == 1.0 && slid_under && knocks_under == 0.0, "a change to the left lane and a slide under the bar there, untouched: {under_from} to {under_to}: {run}");
    assert!(own[at_tall][1] == 2.0 && first[tall].is_some_and(|s| s >= at_tall), "two changes across to the right lane and into the tall box in it, which goes over: lane {} on step {at_tall}, over on {:?}", own[at_tall][1], first[tall]);
    assert!(tipped.iter().all(|i| stack.contains(i) || *i == tall), "only what it ran into went over: {tipped:?}");
    assert_eq!(n("laps"), 0.0, "the script does not run to the end of the track: {run}");
}

/// One of a starter's own numbers as it stands now.
#[cfg(any(feature = "shooting", feature = "ballgame"))]
fn own(a: &App, name: &str) -> f32 {
    a.world.res::<Active>().0.report().iter().find(|(k, _)| *k == name).map(|(_, v)| *v).unwrap_or_else(|| panic!("no `{name}` in the report"))
}

/// Hold an action down (`on`) or let it go, as a touch control does.
#[cfg(any(feature = "shooting", feature = "ballgame"))]
fn hold(a: &mut App, name: &str, value: i8) {
    let id = a.world.res::<Input>().action_id(name).unwrap();
    a.world.res_mut::<Input>().set_touch(id, value);
}

#[cfg(feature = "shooting")]
#[test]
fn the_shooting_run_tips_the_tall_box_with_rays_reloads_switches_and_knocks_the_stack_apart_with_balls() {
    let mut a = app("shooting");
    let free = |x: f32, y: f32, z: f32| a.world.res::<Zone>().bodies.bodies.iter().position(|b| !b.is_fixed() && (b.pos[0] - x).abs() < 0.05 && (b.pos[1] - y).abs() < 0.05 && (b.pos[2] - z).abs() < 0.05).unwrap();
    // The shared zone's tall thin box and its stack of three.
    let tall = free(0.0, 0.9, 5.0);
    let stack = [free(4.0, 0.5, 6.0), free(4.0, 1.5, 6.0), free(4.0, 2.5, 6.0)];
    let start: Vec<[f32; 3]> = a.world.res::<Zone>().bodies.bodies.iter().map(|b| b.pos).collect();
    let tipped = |a: &App, i: usize| a.world.res::<Zone>().bodies.bodies[i].up()[1] < core::f32::consts::FRAC_1_SQRT_2;
    // When the tall box tipped and what had been fired by then; when the
    // stack first came apart (a box of it tipped or pushed 0.5 m) and with
    // which gun; how far it walked before the first shot.
    let (mut tall_at, mut stack_at, mut walked) = (None, None, 0.0f32);
    let run = run_watched(&mut a, |a| {
        let tick = a.world.res::<Telemetry>().ticks;
        let fired = own(a, "hitscan_shots") + own(a, "projectile_shots");
        if fired == 0.0 {
            walked = a.world.res::<Telemetry>().moved_m;
        }
        if tall_at.is_none() && tipped(a, tall) {
            tall_at = Some((tick, own(a, "hitscan_shots"), own(a, "projectile_shots"), own(a, "reloads")));
        }
        let apart = stack.iter().any(|&i| {
            let p = a.world.res::<Zone>().bodies.bodies[i].pos;
            tipped(a, i) || ((p[0] - start[i][0]).powi(2) + (p[2] - start[i][2]).powi(2)).sqrt() > 0.5
        });
        if stack_at.is_none() && apart {
            stack_at = Some((tick, own(a, "gun"), own(a, "reloads"), own(a, "switches"), own(a, "projectile_shots")));
        }
    });
    let after = boxes_after(&a);
    println!("shooting: walked {walked} m before the first shot; the tall box tipped at (tick, rays, balls, reloads) {tall_at:?}; the stack came apart at (tick, gun, reloads, switches, balls) {stack_at:?}; {run}");
    println!("shooting boxes after the run (index, tipped, place): {after:?}");
    assert!(walked >= 4.0, "it walked forward first: {walked} m");
    let (_, rays, balls, reloads) = tall_at.unwrap_or_else(|| panic!("the tall box never tipped: {run}"));
    assert!((1.0..=6.0).contains(&rays) && balls == 0.0 && reloads == 0.0, "the rays tipped the tall box before the reload and before any ball: {tall_at:?}");
    let (_, gun, reloads, switches, balls) = stack_at.unwrap_or_else(|| panic!("the stack never came apart: {run}"));
    assert!(gun == 1.0 && reloads == 1.0 && switches == 1.0 && balls >= 1.0, "after the reload and the switch, the balls brought the stack apart: {stack_at:?}");
    let knocked: Vec<usize> = after.iter().filter(|b| b.1).map(|b| b.0).collect();
    assert!(knocked.contains(&tall) && stack.iter().any(|i| knocked.contains(i)), "the tall box and a box of the stack tipped: {knocked:?}");
    for (i, _, p) in after.iter().filter(|b| b.0 != tall && !stack.contains(&b.0)) {
        let d = ((p[0] - start[*i][0]).powi(2) + (p[1] - start[*i][1]).powi(2) + (p[2] - start[*i][2]).powi(2)).sqrt();
        assert!(d < 0.05, "nothing else was hit: box {i} moved {d} m");
    }
    let x = |k: &str| run["extra"][k].as_f64().unwrap();
    assert_eq!((x("reloads"), x("switches"), x("dry_pulls"), x("ammo_hitscan")), (1.0, 1.0, 0.0, 12.0), "one reload filled the hitscan gun, one switch: {run}");
    assert!(x("projectile_shots") >= 4.0 && x("ammo_projectile") == 12.0 - x("projectile_shots"), "each ball used a round of its own magazine: {run}");
    assert!(x("kick_deg") == 0.0 && x("top_kick_deg") > 1.0, "the kick settled back: {run}");
}

#[cfg(feature = "shooting")]
#[test]
fn a_magazine_empties_then_fires_nothing_and_a_reload_takes_its_time_to_refill_it() {
    let mut a = app("shooting");
    a.run_headless(5, DT);
    // Held fire: a shot each fire interval (0.15 s) until the 12 rounds are gone.
    hold(&mut a, "fire", 127);
    a.run_headless(60, DT);
    let shots = own(&a, "hitscan_shots");
    assert!((6.0..=7.0).contains(&shots), "a second of held fire is 6 or 7 shots at 0.15 s: {shots}");
    a.run_headless(120, DT);
    assert_eq!((own(&a, "hitscan_shots"), own(&a, "ammo_hitscan")), (12.0, 0.0), "the magazine is empty");
    let dry = own(&a, "dry_pulls");
    a.run_headless(60, DT);
    assert!(own(&a, "hitscan_shots") == 12.0 && own(&a, "dry_pulls") > dry, "an empty magazine fires nothing; the pulls are dry");
    hold(&mut a, "fire", 0);
    // R: a reload of 1.5 s, the trigger dead while it runs, then full again.
    hold(&mut a, "reload", 127);
    a.run_headless(1, DT);
    hold(&mut a, "reload", 0);
    hold(&mut a, "fire", 127);
    a.run_headless(80, DT);
    assert_eq!((own(&a, "reloading"), own(&a, "ammo_hitscan"), own(&a, "hitscan_shots")), (1.0, 0.0, 12.0), "still reloading after 1.33 s, and no shot");
    a.run_headless(12, DT);
    assert!(own(&a, "reloads") == 1.0 && own(&a, "hitscan_shots") > 12.0, "full after 1.5 s, and the held trigger fires again");
    hold(&mut a, "fire", 0);
    // The other gun has its own full magazine; a switch drops a reload under way.
    hold(&mut a, "reload", 127);
    a.run_headless(1, DT);
    hold(&mut a, "reload", 0);
    hold(&mut a, "switch", 127);
    a.run_headless(1, DT);
    hold(&mut a, "switch", 0);
    a.run_headless(120, DT);
    assert_eq!((own(&a, "gun"), own(&a, "ammo_projectile"), own(&a, "reloads")), (1.0, 12.0, 1.0), "the projectile gun in hand, full; the dropped reload never ended");
}

#[cfg(feature = "shooting")]
#[test]
fn shots_kick_the_view_up_and_it_settles_spread_opens_moving_and_firing_and_the_sight_narrows_it_and_the_view() {
    let mut a = app("shooting");
    let look = LookData::default();
    let pose = |a: &App| {
        let mut rw = RenderWorld::default();
        let zone = a.world.res::<Zone>();
        a.world.res::<Active>().0.draw(&mut Draw { rw: &mut rw, paint: Paint::new(&look), zone: &zone });
        rw.camera
    };
    let rise = |c: &evani_core::camera::CameraPose| c.target[1] - c.eye[1];
    a.run_headless(30, DT);
    let (still, level) = (own(&a, "spread_deg"), pose(&a));
    assert!((still - 0.3).abs() < 1e-4 && rise(&level).abs() < 1e-5, "at rest: the base spread, looking level ({still})");
    // Walking opens it by the moving spread; standing again closes it.
    hold(&mut a, "move_y", -127);
    a.run_headless(30, DT);
    let walking = own(&a, "spread_deg");
    assert!((walking - 2.8).abs() < 0.05, "walking: base and moving spread: {walking}");
    hold(&mut a, "move_y", 0);
    a.run_headless(30, DT);
    assert!((own(&a, "spread_deg") - still).abs() < 1e-3, "still again: back to the base spread ({})", own(&a, "spread_deg"));
    // Held fire: each shot kicks the view up and opens the spread; they build up.
    hold(&mut a, "fire", 127);
    a.run_headless(9 * 6, DT);
    let (firing, kicked) = (own(&a, "spread_deg"), pose(&a));
    assert!(firing > still + 0.5 && own(&a, "kick_deg") > 1.0 && rise(&kicked) > 0.01,"after 6 shots the spread is {firing} deg and the view kicked up {}", rise(&kicked));
    hold(&mut a, "fire", 0);
    a.run_headless(120, DT);
    assert!(own(&a, "kick_deg") == 0.0 && (own(&a, "spread_deg") - still).abs() < 1e-4 && rise(&pose(&a)).abs() < 1e-5, "the kick and the spread settled back");
    // Down the sight: the spread narrows to its share and the view zooms in.
    hold(&mut a, "aim", 127);
    a.run_headless(30, DT);
    let sighted = pose(&a);
    assert!(own(&a, "sight") == 1.0 && (own(&a, "spread_deg") - still * 0.35).abs() < 1e-4, "down the sight: {} deg", own(&a, "spread_deg"));
    assert!((sighted.fov_y_deg - level.fov_y_deg / 1.6).abs() < 1e-3, "zoomed: {} from {}", sighted.fov_y_deg, level.fov_y_deg);
    hold(&mut a, "aim", 0);
    a.run_headless(30, DT);
    assert!(own(&a, "sight") == 0.0 && (pose(&a).fov_y_deg - level.fov_y_deg).abs() < 1e-4);
}

#[cfg(feature = "shooting")]
#[test]
fn every_action_a_key_or_the_mouse_drives_in_shooting_has_a_touch_control_on_that_same_action() {
    use evani_core::input::Binding;
    use evani_core::touch::Control;
    let a = app("shooting");
    let touch = a.world.res::<TouchControls>();
    let named = |action: &str| {
        touch.layout().controls.iter().any(|c| match c {
            Control::Button(b) => b.action == action,
            Control::Stick(s) => s.x_action.as_deref() == Some(action) || s.y_action.as_deref() == Some(action),
            Control::LookPad(l) => l.x_action.as_deref() == Some(action) || l.y_action.as_deref() == Some(action),
        })
    };
    let driven: Vec<String> = a.world.res::<Input>().actions().iter().filter(|d| d.bindings.iter().any(|b| matches!(b, Binding::Key(_) | Binding::KeyAxis { .. } | Binding::MouseButton(_)))).map(|d| d.name.clone()).collect();
    for want in ["move_x", "move_y", "run", "jump", "look_x", "look_y", "fire", "aim", "reload", "switch", "pause"] {
        assert!(driven.iter().any(|k| k == want), "`{want}` is driven by a key or a mouse button: {driven:?}");
    }
    // `grab` is the click that asks for the pointer lock: touch has no pointer to lock.
    for k in driven.iter().filter(|k| *k != "grab") {
        assert!(named(k), "`{k}` needs a touch control on the same action");
    }
    assert!(named("aim_x") && named("aim_y"), "the mouse look is on the look pad");
}

#[cfg(feature = "building")]
#[test]
fn the_building_run_builds_a_floor_a_wall_and_a_stair_climbs_it_and_tips_the_low_box_off_the_deck() {
    use crate::building::{FLOOR_T, LOW_BOX};
    use crate::zone::PIECE_TAG;
    let mut a = app("building");
    let low = a.world.res::<Zone>().bodies.bodies.iter().position(|b| !b.is_fixed() && b.half == LOW_BOX).unwrap();
    let mut top = 0.0f32;
    let run = run_watched(&mut a, |a| top = top.max(a.world.res::<Active>().0.player().pos[1]));
    let n = |k: &str| run["extra"][k].as_f64().unwrap();
    println!("building: {run}");
    // Four placed (a floor, a wall, two ramps), one removed and the floor past it with it: 5 + 4 - 2 left.
    assert!(n("placed") == 4.0 && n("removed") == 1.0 && n("fell_with") == 1.0 && n("pieces") == 7.0 && n("top_layer") == 2.0, "{run}");
    let zone = a.world.res::<Zone>();
    let pieces: Vec<[f32; 3]> = zone.bodies.bodies.iter().filter(|b| b.is_fixed() && b.tag >= PIECE_TAG).map(|b| b.pos).collect();
    let near = |p: [f32; 3]| pieces.iter().any(|q| (0..3).all(|k| (q[k] - p[k]).abs() < 0.02));
    // The floor on the ground at (-4, -1), the wall on its far edge, and the deck's first floor; its middle and far floors are gone.
    assert!(near([-3.5, FLOOR_T * 0.5, -0.5]) && near([-3.5, 0.5, 0.0]) && near([-0.5, 2.0 + FLOOR_T * 0.5, -0.5]), "{pieces:?}");
    assert!(!near([0.5, 2.0 + FLOOR_T * 0.5, -0.5]) && !near([1.5, 2.0 + FLOOR_T * 0.5, -0.5]), "{pieces:?}");
    // It walked up the two ramps to the top of the stair, nearly two levels up.
    assert!(top > 1.8 && (run["max_height_m"].as_f64().unwrap() - f64::from(top)).abs() < 1e-4, "it stood at the top of the stair: {top}: {run}");
    let tipped: Vec<usize> = boxes_after(&a).iter().filter(|b| b.1).map(|b| b.0).collect();
    assert_eq!(tipped, vec![low], "the low wide box, and only it, tipped off the deck: {run}");
    assert!(zone.bodies.bodies[low].pos[1] < 1.1, "down beside the deck: {:?}", zone.bodies.bodies[low]);
}

/// The melee starter's own numbers, by name.
#[cfg(feature = "melee")]
fn melee_own(a: &App, name: &str) -> f32 {
    a.world.res::<Active>().0.report().iter().find(|(k, _)| *k == name).map_or(f32::NAN, |kv| kv.1)
}

#[cfg(any(feature = "melee", feature = "fallingblocks"))]
fn key(a: &mut App, code: &str, down: bool) {
    use evani_core::input::{KeyCode, RawEvent};
    a.world.res_mut::<Input>().handle(&RawEvent::Key { code: KeyCode::new(code).unwrap(), down });
}

#[cfg(feature = "melee")]
#[test]
fn the_melee_run_locks_on_to_the_dummy_tips_it_with_a_combo_of_three_dodges_back_and_tips_two_cubes_with_a_heavy() {
    use crate::melee::{DUMMIES, START};
    let mut a = app("melee");
    let (dummy, cubes) = {
        let z = a.world.res::<Zone>();
        let at = |x: f32, z2: f32, half_y: f32| z.bodies.bodies.iter().position(|b| !b.is_fixed() && (b.pos[0] - x).abs() < 0.05 && (b.pos[2] - z2).abs() < 0.05 && (b.half[1] - half_y).abs() < 0.01).unwrap();
        (at(DUMMIES[0][0], DUMMIES[0][1], 0.8), [at(-4.0, 3.0, 0.5), at(-5.3, 3.0, 0.5)])
    };
    let look = LookData::default();
    // By step: when each light blow first landed and when the dummy went over;
    // where it was before and after its dodge; and while locked on, how far off
    // the camera's line of sight the biped's head and the target were, and how
    // far off facing its target the biped was (radians).
    let (mut step, mut last) = (0u32, START);
    let (mut landed, mut over) = ([None::<u32>; 3], None::<u32>);
    let (mut dodge_from, mut dodge_at) = (None::<[f32; 3]>, None::<u32>);
    let mut dodge_to = [0.0f32; 3];
    let (mut locked_steps, mut worst_view, mut worst_facing) = (0u32, 0.0f32, 0.0f32);
    let run = run_watched(&mut a, |a| {
        step += 1;
        let p = a.world.res::<Active>().0.player().pos;
        for (k, name) in ["light1_hits", "light2_hits", "light3_hits"].into_iter().enumerate() {
            if landed[k].is_none() && melee_own(a, name) > 0.0 {
                landed[k] = Some(step);
            }
        }
        let z = a.world.res::<Zone>();
        let d = z.bodies.bodies[dummy];
        if over.is_none() && d.up()[1] < core::f32::consts::FRAC_1_SQRT_2 {
            over = Some(step);
        }
        if dodge_from.is_none() && melee_own(a, "dodges") > 0.0 {
            (dodge_from, dodge_at) = (Some(last), Some(step));
        }
        if dodge_at.is_some_and(|s| step == s + 15) {
            dodge_to = p;
        }
        if melee_own(a, "locked") > 0.0 && over.is_none() {
            locked_steps += 1;
            let mut rw = RenderWorld::default();
            a.world.res::<Active>().0.draw(&mut Draw { rw: &mut rw, paint: Paint::new(&look), zone: &z });
            let c = rw.camera;
            let unit = |v: [f32; 3]| {
                let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                [v[0] / l, v[1] / l, v[2] / l]
            };
            let ahead = unit([c.target[0] - c.eye[0], c.target[1] - c.eye[1], c.target[2] - c.eye[2]]);
            let off = |q: [f32; 3]| {
                let u = unit([q[0] - c.eye[0], q[1] - c.eye[1], q[2] - c.eye[2]]);
                (u[0] * ahead[0] + u[1] * ahead[1] + u[2] * ahead[2]).clamp(-1.0, 1.0).acos()
            };
            // Once the camera has swung round (half a second in).
            if locked_steps > 30 {
                worst_view = worst_view.max(off([p[0], p[1] + 1.6, p[2]])).max(off(d.pos)).max(off([p[0], p[1], p[2]]));
                let yaw = melee_own(a, "heading");
                let want = (d.pos[0] - p[0]).atan2(d.pos[2] - p[2]);
                worst_facing = worst_facing.max(camera::wrap(want - yaw).abs());
            }
        }
        last = p;
    });
    let n = |k: &str| run["extra"][k].as_f64().unwrap();
    let after = boxes_after(&a);
    println!("melee: blows landed on steps {landed:?}, the dummy over on {over:?}; dodge from {dodge_from:?} to {dodge_to:?}; {locked_steps} steps locked on, the view at most {worst_view} rad off, facing at most {worst_facing} rad off; boxes after (index, tipped, place): {after:?}");
    // Walk up and lock on: the nearest standing box is the first dummy; it
    // faces it, and the camera frames both (within the view's half height).
    assert_eq!(n("lock_ons"), 1.0, "{run}");
    assert!(locked_steps > 60 && worst_facing < 0.05, "it faced its target while locked on: {worst_facing} rad off");
    assert!(worst_view < f32::to_radians(camera::FOV_Y * 0.5), "the camera framed the biped and the dummy: {worst_view} rad off its line of sight");
    // A light combo of three into it until it tips: each blow landed once, in
    // order, and the dummy stood through the first two and went over from the third.
    assert_eq!((n("light1_hits"), n("light2_hits"), n("light3_hits"), n("chain_best")), (1.0, 1.0, 1.0, 3.0), "{run}");
    let [l1, l2, l3] = landed.map(|s| s.unwrap());
    assert!(l1 < l2 && l2 < l3 && over.is_some_and(|o| o >= l3), "the blows on {l1}, {l2}, {l3}, the dummy over on {over:?}");
    assert!(after.iter().find(|b| b.0 == dummy).is_some_and(|b| b.1 && b.2[0] < DUMMIES[0][0]), "it went over away from the biped (-x): {after:?}");
    // Dodge: back (+x, the stick let go), its distance in its steps.
    let from = dodge_from.unwrap();
    let went = ((dodge_to[0] - from[0]).powi(2) + (dodge_to[2] - from[2]).powi(2)).sqrt();
    assert!(n("dodges") == 1.0 && (went - 3.0).abs() < 0.1 && dodge_to[0] > from[0] + 2.9, "a dodge back of 3 m: {from:?} to {dodge_to:?}");
    // A heavy attack into the row of cubes: the first two go over, and that is all.
    assert_eq!((n("heavies"), n("heavy_hits")), (1.0, 2.0), "{run}");
    let tipped: Vec<usize> = after.iter().filter(|b| b.1).map(|b| b.0).collect();
    assert_eq!(tipped, vec![cubes[0], cubes[1], dummy], "the dummy and the two cubes it hit went over, nothing else: {after:?}");
    assert!(n("heading").abs() < 0.05, "it ended facing along +z, at the cubes: {run}");
    // Nothing hit it, nothing was refused, and stamina ran down and came back up.
    assert_eq!((n("taken"), n("blocked"), n("refused"), n("lock_lost")), (0.0, 0.0, 0.0, 0.0), "{run}");
    assert!(n("stamina_low") < 60.0 && n("stamina") > n("stamina_low"), "{run}");
}

#[cfg(feature = "melee")]
#[test]
fn a_box_thrown_at_the_melee_biped_is_stopped_by_its_guard_from_the_front_and_staggers_it_otherwise() {
    use crate::melee::START;
    // A cube 1.5 m from the biped (it faces -x), sliding at it at 6 m/s.
    let throw = |guard: bool, side: f32| {
        let mut a = app("melee");
        a.run_headless(5, DT);
        if guard {
            key(&mut a, "ShiftLeft", true);
        }
        a.run_headless(2, DT);
        {
            let mut z = a.world.res_mut::<Zone>();
            let i = z.add(evani_physics::bodies::Body::dynamic([START[0] + side * 1.5, 0.9, START[2]], [0.3; 3], 6.0));
            z.bodies.bodies[i].vel = [-side * 6.0, 0.0, 0.0];
        }
        a.run_headless(40, DT);
        (melee_own(&a, "blocked"), melee_own(&a, "taken"), melee_own(&a, "stamina"))
    };
    let (blocked, taken, stamina) = throw(true, -1.0);
    assert!(blocked == 1.0 && taken == 0.0 && stamina < 100.0, "from the front, guarded: blocked for stamina: {blocked} {taken} {stamina}");
    assert_eq!(throw(true, 1.0).1, 1.0, "from behind, the guard does not help");
    assert_eq!(throw(false, -1.0).1, 1.0, "from the front, unguarded");
}

#[cfg(feature = "melee")]
#[test]
fn every_action_a_key_or_the_mouse_drives_in_melee_has_a_touch_control_on_that_same_action() {
    use evani_core::input::Binding;
    use evani_core::touch::{ButtonMode, Control};
    let a = app("melee");
    let touch = a.world.res::<TouchControls>();
    let control = |action: &str| {
        touch.layout().controls.iter().find(|c| match c {
            Control::Button(b) => b.action == action,
            Control::Stick(s) => s.x_action.as_deref() == Some(action) || s.y_action.as_deref() == Some(action),
            Control::LookPad(l) => l.x_action.as_deref() == Some(action) || l.y_action.as_deref() == Some(action),
        })
    };
    let driven: Vec<String> = a.world.res::<Input>().actions().iter().filter(|d| d.bindings.iter().any(|b| matches!(b, Binding::Key(_) | Binding::KeyAxis { .. } | Binding::MouseButton(_)))).map(|d| d.name.clone()).collect();
    for want in ["move_x", "move_y", "light", "heavy", "block", "dodge", "lock", "look_x", "look_y", "pause"] {
        assert!(driven.iter().any(|k| k == want), "`{want}` is driven by a key or a mouse button: {driven:?}");
    }
    // The mouse-look button is the pointer lock's, not an action of its own on touch.
    for k in driven.iter().filter(|k| *k != "grab") {
        assert!(control(k).is_some(), "`{k}` needs a touch control on the same action");
    }
    // Attacks, the dodge and the lock are one press each; the guard is held.
    for (action, mode) in [("light", ButtonMode::Tap), ("heavy", ButtonMode::Tap), ("dodge", ButtonMode::Tap), ("lock", ButtonMode::Tap), ("block", ButtonMode::Hold), ("pause", ButtonMode::Tap)] {
        assert!(matches!(control(action), Some(Control::Button(b)) if b.mode == mode), "`{action}`: {mode:?}");
    }
}

#[cfg(feature = "melee")]
#[test]
fn the_melee_lock_keeps_the_biped_facing_its_target_and_lets_go_out_of_range() {
    let mut a = app("melee");
    a.world.res_mut::<ParamRegistry>().set_by_name("kit.mechanics.melee.lock_range", ParamValue::F32(3.5)).unwrap();
    a.run_headless(5, DT);
    // Tab: the nearest standing box within 3.5 m is the low wide box (2.5 m off).
    key(&mut a, "Tab", true);
    a.run_headless(1, DT);
    key(&mut a, "Tab", false);
    a.run_headless(60, DT);
    assert_eq!((melee_own(&a, "locked"), melee_own(&a, "lock_ons")), (1.0, 1.0));
    let p = a.world.res::<Active>().0.player().pos;
    let want = (0.0 - p[0]).atan2(0.0 - p[2]);
    assert!(camera::wrap(want - melee_own(&a, "heading")).abs() < 0.05, "it turned to face the low box at (0, 0)");
    // Back away (S, from the camera that swung round behind it): it lets go past 3.5 m.
    key(&mut a, "KeyS", true);
    a.run_headless(90, DT);
    assert_eq!((melee_own(&a, "locked"), melee_own(&a, "lock_lost")), (0.0, 1.0), "let go once out of range");
}

#[cfg(feature = "crafting")]
#[test]
fn the_crafting_run_fells_the_post_is_refused_a_rope_gathers_fibre_and_crafts_one_rope() {
    use crate::crafting::NODE_TAG;
    let mut a = app("crafting");
    let post = a.world.res::<Zone>().bodies.bodies.iter().position(|b| b.tag == NODE_TAG).unwrap();
    assert!(a.world.res::<Zone>().bodies.bodies[post].is_fixed(), "the tall node stands as a fixed box");
    // The starter's own numbers by step: when the post went over and when
    // the craft was refused, what had been gathered then (and whether any
    // fibre, item 3 of the data, was in the bag).
    let own = |a: &App| a.world.res::<Active>().0.report().into_iter().collect::<std::collections::BTreeMap<_, _>>();
    let (mut felled_at, mut refused_at) = (None, None);
    let run = run_watched(&mut a, |a| {
        let o = own(a);
        if felled_at.is_none() && o["felled"] == 1.0 {
            felled_at = Some(o["gathered"]);
        }
        if refused_at.is_none() && o["refused"] == 1.0 {
            let fibre = (1..=8).any(|k| o[format!("slot{k}_item").as_str()] == 3.0);
            refused_at = Some((o["gathered"], fibre));
        }
    });
    let x = &run["extra"];
    let n = |k: &str| x[k].as_f64().unwrap();
    println!("crafting: felled after {felled_at:?} gathers, refused at {refused_at:?}: {run}");
    assert_eq!(felled_at, Some(4.0), "the post tipped over on its fourth gather (uses_per_node 4): {run}");
    assert_eq!(refused_at, Some((4.0, false)), "the rope was refused before any fibre was gathered: {run}");
    assert_eq!((n("gathered"), n("crafted"), n("refused"), n("felled"), n("lost")), (6.0, 1.0, 1.0, 1.0, 0.0), "{run}");
    // It ends with 3 Wood (4 gathered, 1 into the rope) and 1 Rope (item 4),
    // the two fibre used: the same inventory every play.
    assert_eq!((n("slot1_item"), n("slot1_count"), n("slot2_item"), n("slot2_count"), n("slots_used")), (1.0, 3.0, 4.0, 1.0, 2.0), "{run}");
    let after = boxes_after(&a);
    let tipped: Vec<usize> = after.iter().filter(|b| b.1).map(|b| b.0).collect();
    assert_eq!(tipped, vec![post], "the used-up post is the box that went over, and the only one: {after:?}");
    assert!(!a.world.res::<Zone>().bodies.bodies[post].is_fixed() && run["boxes_moved"] == 1, "it is a free box now, and nothing else was pushed: {run}");
}

#[cfg(feature = "crafting")]
#[test]
fn a_full_crafting_bag_gathers_nothing_more_with_the_slot_count_and_stack_size_as_parameters() {
    let mut a = app("crafting");
    let set = |a: &mut App, name: &str, v: i32| a.world.res_mut::<ParamRegistry>().set_by_name(name, ParamValue::I32(v)).unwrap();
    // One slot of two: the script's wood fills it after two gathers.
    set(&mut a, "kit.mechanics.crafting.slot_count", 1);
    set(&mut a, "kit.mechanics.crafting.stack_size", 2);
    let run = run_script(&mut a);
    let x = &run["extra"];
    let n = |k: &str| x[k].as_f64().unwrap();
    println!("crafting with one slot of two: {run}");
    assert_eq!((n("slot1_item"), n("slot1_count"), n("slots_used")), (1.0, 2.0, 1.0), "two wood, then the bag was full: {run}");
    assert_eq!(n("gathered"), 2.0, "it gathered nothing more: {run}");
    assert_eq!((n("felled"), run["boxes_knocked"].as_f64()), (0.0, Some(0.0)), "so the post kept two uses and stands: {run}");
    // Refused: the rope twice (no fibre) and both presses at the fibre cube (no room).
    assert_eq!((n("refused"), n("crafted")), (4.0, 0.0), "{run}");
    assert!(x.get("slot2_item").is_none(), "the bag has the one slot: {run}");
}

#[cfg(feature = "crafting")]
#[test]
fn a_tap_on_a_recipe_chooses_it_on_a_phone_held_sideways() {
    use crate::crafting::{DATA, Data, Panel, on_pinned_control};
    use evani_core::input::{PointerKind, RawEvent};
    use evani_core::touch::Zone as TouchZone;
    let chosen = |a: &App| a.world.res::<Active>().0.report().into_iter().find(|(k, _)| *k == "chosen").map(|kv| kv.1).unwrap();
    let tap_action = |a: &mut App, name: &str| {
        let id = a.world.res::<Input>().action_id(name).unwrap();
        a.world.res_mut::<Input>().set_touch(id, 127);
        a.run_headless(1, DT);
        a.world.res_mut::<Input>().set_touch(id, 0);
        a.run_headless(1, DT);
    };
    // A phone held sideways: 844 x 390 CSS px. The touch controls are shown
    // (a finger went down) and the bag is opened with its button's action.
    let view = [844.0f32, 390.0];
    let mut a = app("crafting");
    a.run_headless(5, DT);
    {
        let mut input = a.world.res_mut::<Input>();
        a.world.res_mut::<TouchControls>().on_touch(&mut input);
    }
    tap_action(&mut a, "bag");
    assert_eq!(chosen(&a), 0.0);
    // The second recipe's cell lies inside the move stick's half of the
    // screen on this phone (below its top quarter), so the finger that taps
    // it also starts the dynamic move stick under it.
    let data = Data::parse(DATA).unwrap();
    let r = Panel { slots: 8, recipes: data.recipes.len(), open: true }.recipe(1);
    let at = [r[0] + r[2] * 0.5, r[1] + r[3] * 0.5];
    let z = TouchZone::LEFT_HALF;
    let (fx, fy) = (at[0] / view[0], at[1] / view[1]);
    assert!(fx >= z.x0 && fx <= z.x1 && fy >= z.y0 && fy <= z.y1, "the recipe at {at:?} is in the move stick's zone on a sideways phone");
    {
        let mut input = a.world.res_mut::<Input>();
        input.handle(&RawEvent::Pointer { id: 1, x: at[0], y: at[1], down: true, primary: true, kind: PointerKind::Touch });
        let mut touch = a.world.res_mut::<TouchControls>();
        let stick = touch.layout().controls.iter().position(|c| c.id() == "move").unwrap();
        touch.press(&mut input, stick, 1, at, at, 60.0);
        assert!(touch.is_held(stick) && !on_pinned_control(&touch), "the move stick took the finger, and it is not a pinned control");
    }
    a.run_headless(1, DT);
    assert_eq!(chosen(&a), 1.0, "the tapped recipe is chosen although the move stick started under the finger");
    {
        let mut input = a.world.res_mut::<Input>();
        a.world.res_mut::<TouchControls>().release(&mut input, 1);
        input.handle(&RawEvent::Pointer { id: 1, x: at[0], y: at[1], down: false, primary: true, kind: PointerKind::Touch });
        input.handle(&RawEvent::PointerGone { id: 1 });
    }
    a.run_headless(2, DT);
    // A finger on a button (Craft) is on a control, not on the bag.
    let mut input = a.world.res_mut::<Input>();
    let mut touch = a.world.res_mut::<TouchControls>();
    let craft = touch.layout().controls.iter().position(|c| c.id() == "craft").unwrap();
    touch.press(&mut input, craft, 2, [800.0, 300.0], [800.0, 300.0], 30.0);
    assert!(on_pinned_control(&touch), "a held button is a pinned control");
}

#[cfg(feature = "abilities")]
fn abilities_own(a: &App, name: &str) -> f32 {
    a.world.res::<Active>().0.report().iter().find(|(k, _)| *k == name).map_or(f32::NAN, |kv| kv.1)
}

/// Press a key for one step, then let it go.
#[cfg(feature = "abilities")]
fn abilities_tap(a: &mut App, code: &str) {
    use evani_core::input::{KeyCode, RawEvent};
    a.world.res_mut::<Input>().handle(&RawEvent::Key { code: KeyCode::new(code).unwrap(), down: true });
    a.run_headless(1, DT);
    a.world.res_mut::<Input>().handle(&RawEvent::Key { code: KeyCode::new(code).unwrap(), down: false });
}

#[cfg(feature = "abilities")]
#[test]
fn the_abilities_run_bolts_the_tall_box_until_it_tips_blasts_the_row_dashes_and_walks_shielded_into_the_stack() {
    use core::f32::consts::FRAC_1_SQRT_2;
    let mut a = app("abilities");
    // The shared zone's tall thin box, its row of cubes and its stack of three.
    let (tall, row, stack) = {
        let z = a.world.res::<Zone>();
        let at = |x: f32, z2: f32, y: f32| z.bodies.bodies.iter().position(|b| !b.is_fixed() && (b.pos[0] - x).abs() < 0.05 && (b.pos[2] - z2).abs() < 0.05 && (b.pos[1] - y).abs() < 0.05).unwrap();
        (at(0.0, 5.0, 0.9), [at(-4.0, 3.0, 0.5), at(-5.3, 3.0, 0.5), at(-6.6, 3.0, 0.5)], [at(4.0, 6.0, 0.5), at(4.0, 6.0, 1.5), at(4.0, 6.0, 2.5)])
    };
    // By step: its pace (m/s, from where it went), when the tall box went
    // over and how many bolts had been cast by then, whether a cube of the
    // row was over before the blast, and its pace well into each cast.
    let (mut step, mut last) = (0u32, abilities::START);
    let (mut fastest, mut tipped_at, mut bolts_then) = (0.0f32, None::<u32>, 0.0f32);
    let (mut blast_at, mut row_down_before) = (None::<u32>, false);
    let (mut in_cast, mut cast_top, mut cast_walking) = (0u32, 0.0f32, 0u32);
    let run = run_watched(&mut a, |a| {
        step += 1;
        let p = a.world.res::<Active>().0.player().pos;
        let v = ((p[0] - last[0]).powi(2) + (p[2] - last[2]).powi(2)).sqrt() * 60.0;
        last = p;
        fastest = fastest.max(v);
        let z = a.world.res::<Zone>();
        let down = |i: usize| z.bodies.bodies[i].up()[1] < FRAC_1_SQRT_2;
        if tipped_at.is_none() && down(tall) {
            tipped_at = Some(step);
            bolts_then = abilities_own(a, "bolts");
        }
        if blast_at.is_none() && abilities_own(a, "blasts") > 0.0 {
            blast_at = Some(step);
            row_down_before = row.iter().any(|i| down(*i));
        }
        // Past its first steps a cast walks at its cast pace (it slows to it).
        in_cast = if abilities_own(a, "casting") > 0.0 { in_cast + 1 } else { 0 };
        if in_cast > 6 {
            cast_top = cast_top.max(v);
            cast_walking += u32::from(v > 1.5);
        }
    });
    let after = boxes_after(&a);
    println!("abilities: tall box over at step {tipped_at:?} after {bolts_then} bolts, blast at {blast_at:?}, fastest {fastest} m/s, cast pace at most {cast_top} m/s ({cast_walking} steps walking), boxes after (index, tipped, place): {after:?}");
    let x = &run["extra"];
    let n = |k: &str| x[k].as_f64().unwrap();
    let tipped = |i: &usize| after.iter().any(|b| b.0 == *i && b.1);
    // Bolts at the tall box until it tips: more than one, and none started after.
    assert!(tipped(&tall) && tipped_at.is_some(), "the tall box went over: {run}");
    assert!(bolts_then >= 2.0 && n("bolt_hits") >= 2.0, "it took more than one bolt, each a hit: {bolts_then} bolts by then: {run}");
    assert!(n("bolts") <= f64::from(bolts_then) + 1.0, "no bolt was cast once it was over (one may have been on its way): {run}");
    // A blast in the row of cubes: all three pushed, at least two over, none before.
    assert!(!row_down_before && n("blast_boxes") == 3.0, "the blast pushed the row of three, standing until then: {run}");
    assert!(row.iter().filter(|i| tipped(i)).count() >= 2, "and knocked at least two of them over: {after:?}");
    assert!(n("refused_cooling") >= 1.0, "a second blast at once was refused, cooling: {run}");
    // The cast pace: it kept moving, at its share of its speed (0.4 of 5 m/s).
    assert!(cast_top <= 2.05 && cast_walking >= 10, "it walked on while casting, at the cast pace: {cast_top} m/s, {cast_walking} steps");
    // A dash: its distance at its speed.
    assert_eq!((n("dashes"), (n("dash_m") * 100.0).round() / 100.0), (1.0, 5.0), "one dash of 5 m: {run}");
    assert!((15.5..=16.5).contains(&fastest), "at dash speed (16 m/s; a walk is 5): {fastest}");
    // Then the shield: it walked on into the stack, which gave way, and nothing hit it unshielded.
    assert!(n("shields") == 1.0 && n("shield_push_steps") >= 20.0 && n("hits_taken") == 0.0, "{run}");
    assert!(n("shield_push_slowest") > 4.95, "nothing it pushed slowed it from its 5 m/s: {run}");
    assert!(stack.iter().any(tipped), "the stack came down: {after:?}");
    assert!(n("mana_lowest") < 60.0 && n("mana_lowest") > 0.0 && n("refused_mana") == 0.0, "the casts drew the pool down and it refilled: {run}");
}

#[cfg(feature = "abilities")]
#[test]
fn the_abilities_keys_cast_each_slot_after_its_cast_time_and_refuse_it_while_it_cools_or_without_the_mana() {
    let mut a = app("abilities");
    a.run_headless(5, DT);
    // 1: a bolt, after the cast time (0.25 s: its 15th step).
    abilities_tap(&mut a, "Digit1");
    a.run_headless(12, DT);
    assert_eq!(abilities_own(&a, "bolts"), 0.0, "not before its cast time");
    a.run_headless(4, DT);
    assert_eq!(abilities_own(&a, "bolts"), 1.0);
    let mana = abilities_own(&a, "mana");
    assert!((mana - (100.0 - 12.0 + 6.0 * 17.0 / 60.0)).abs() < 0.05, "its cost taken, refilling since: {mana}");
    // At once again: cooling (0.7 s from the press).
    abilities_tap(&mut a, "Digit1");
    a.run_headless(20, DT);
    assert_eq!((abilities_own(&a, "bolts"), abilities_own(&a, "refused_cooling")), (1.0, 1.0));
    // 2 with its cost over the mana there is: refused, nothing taken.
    a.world.res_mut::<ParamRegistry>().set_by_name("kit.mechanics.abilities.blast_cost", ParamValue::F32(150.0)).unwrap();
    abilities_tap(&mut a, "Digit2");
    a.run_headless(20, DT);
    assert_eq!((abilities_own(&a, "blasts"), abilities_own(&a, "refused_mana")), (0.0, 1.0));
    a.world.res_mut::<ParamRegistry>().set_by_name("kit.mechanics.abilities.blast_cost", ParamValue::F32(30.0)).unwrap();
    abilities_tap(&mut a, "Digit2");
    a.run_headless(20, DT);
    assert_eq!(abilities_own(&a, "blasts"), 1.0);
    // 3: a dash of its distance; 4: the shield, for its time.
    abilities_tap(&mut a, "Digit3");
    a.run_headless(40, DT);
    assert_eq!((abilities_own(&a, "dashes"), (abilities_own(&a, "dash_m") * 100.0).round() / 100.0), (1.0, 5.0));
    abilities_tap(&mut a, "Digit4");
    a.run_headless(20, DT);
    let left = abilities_own(&a, "shield_left");
    assert!(abilities_own(&a, "shields") == 1.0 && left > 1.8 && left < 2.0, "the shield is up for its 2 s: {left}");
    a.run_headless(120, DT);
    assert_eq!(abilities_own(&a, "shield_left"), 0.0, "and then it is down");
}

#[cfg(feature = "abilities")]
#[test]
fn a_box_thrown_at_the_abilities_biped_shoves_it_unless_its_shield_is_up() {
    use crate::abilities::START;
    // A cube 1.5 m to the biped's side, sliding at it at 6 m/s.
    let throw = |shield: bool| {
        let mut a = app("abilities");
        a.run_headless(5, DT);
        if shield {
            abilities_tap(&mut a, "Digit4");
            a.run_headless(20, DT);
            assert!(abilities_own(&a, "shield_left") > 0.0);
        }
        let from = a.world.res::<Active>().0.player().pos;
        {
            let mut z = a.world.res_mut::<Zone>();
            let i = z.add(evani_physics::bodies::Body::dynamic([START[0] + 1.5, 0.9, START[2]], [0.3; 3], 6.0));
            z.bodies.bodies[i].vel = [-6.0, 0.0, 0.0];
        }
        a.run_headless(40, DT);
        let p = a.world.res::<Active>().0.player().pos;
        (abilities_own(&a, "hits_taken"), abilities_own(&a, "hits_ignored"), ((p[0] - from[0]).powi(2) + (p[2] - from[2]).powi(2)).sqrt())
    };
    let (taken, ignored, moved) = throw(false);
    assert!(taken == 1.0 && ignored == 0.0 && moved > 0.3, "unshielded it is hit and shoved: {taken} {ignored} {moved} m");
    let (taken, ignored, moved) = throw(true);
    assert!(taken == 0.0 && ignored == 1.0 && moved < 0.05, "shielded the hit is ignored and nothing moves it: {taken} {ignored} {moved} m");
}

#[cfg(feature = "abilities")]
#[test]
fn every_action_a_key_drives_in_abilities_has_a_touch_control_on_that_same_action() {
    use evani_core::input::Binding;
    use evani_core::touch::{ButtonMode, Control};
    let a = app("abilities");
    let touch = a.world.res::<TouchControls>();
    let control = |action: &str| {
        touch.layout().controls.iter().find(|c| match c {
            Control::Button(b) => b.action == action,
            Control::Stick(s) => s.x_action.as_deref() == Some(action) || s.y_action.as_deref() == Some(action),
            Control::LookPad(l) => l.x_action.as_deref() == Some(action) || l.y_action.as_deref() == Some(action),
        })
    };
    let keyed: Vec<String> = a.world.res::<Input>().actions().iter().filter(|d| d.bindings.iter().any(|b| matches!(b, Binding::Key(_) | Binding::KeyAxis { .. } | Binding::MouseButton(_)))).map(|d| d.name.clone()).collect();
    for want in ["move_x", "move_y", "aim_x", "aim_y", "cast_1", "cast_2", "cast_3", "cast_4", "pause"] {
        assert!(keyed.iter().any(|k| k == want), "`{want}` is driven by a key: {keyed:?}");
    }
    for k in &keyed {
        assert!(control(k).is_some(), "`{k}` is driven by a key, and needs a touch control on the same action");
    }
    // Each cast is one press; so is pause.
    for action in ["cast_1", "cast_2", "cast_3", "cast_4", "pause"] {
        assert!(matches!(control(action), Some(Control::Button(b)) if b.mode == ButtonMode::Tap), "`{action}` is a tap");
    }
}

#[cfg(feature = "ballgame")]
#[test]
fn the_ballgame_run_dribbles_up_plays_a_one_two_scores_then_shoots_wide_into_the_stack() {
    use crate::ballgame::{AWAY, HOME_A, HOME_B, STACK_TAG};
    let mut a = app("ballgame");
    let start: Vec<[f32; 3]> = a.world.res::<Zone>().bodies.bodies.iter().map(|b| b.pos).collect();
    let stack: Vec<usize> = a.world.res::<Zone>().bodies.bodies.iter().enumerate().filter(|(_, b)| (STACK_TAG..STACK_TAG + 3).contains(&b.tag)).map(|(i, _)| i).collect();
    // Who had the ball, each time it changed feet (-1: loose), with the
    // goals scored by then; where the player was when it first passed; when
    // the stack first had a box over, and the goals by then.
    let (mut owners, mut passed_at, mut stack_at) = (Vec::<(f32, f32)>::new(), None, None);
    let run = run_watched(&mut a, |a| {
        let (o, goals) = (own(a, "owner"), own(a, "goals"));
        if owners.last().is_none_or(|l| l.0 != o) {
            owners.push((o, goals));
        }
        if passed_at.is_none() && own(a, "passes") > 0.0 {
            passed_at = Some(a.world.res::<Active>().0.player().pos);
        }
        let over = stack.iter().any(|&i| a.world.res::<Zone>().bodies.bodies[i].up()[1] < core::f32::consts::FRAC_1_SQRT_2);
        if stack_at.is_none() && over {
            stack_at = Some((a.world.res::<Telemetry>().ticks, goals, own(a, "shots")));
        }
    });
    println!("ballgame: owners (owner, goals by then) {owners:?}; first pass from {passed_at:?}; the stack over at (tick, goals, shots) {stack_at:?}; {run}");
    let (h, m, away) = (HOME_A as f32, HOME_B as f32, AWAY as f32);
    // Play 1: the player has it, passes (loose), the teammate has it and plays
    // it back (loose), the player has it and shoots (loose): a goal. Play 2
    // from the kickoff: the player has it again and shoots, wide.
    let who: Vec<f32> = owners.iter().map(|o| o.0).collect();
    assert_eq!(who, [h, -1.0, m, -1.0, h, -1.0, h, -1.0], "the ball's way, foot to foot: {owners:?}");
    assert_eq!((owners[5].1, owners[6].1), (0.0, 1.0), "the first shot scored before the kickoff: {owners:?}");
    assert!(!who.contains(&away), "the opponent never got the ball");
    let p = passed_at.unwrap_or_else(|| panic!("no pass: {run}"));
    assert!(p[0] > 2.5, "it dribbled up the pitch before the pass: {p:?}");
    let x = |k: &str| run["extra"][k].as_f64().unwrap();
    assert_eq!((x("goals"), x("goals_against"), x("passes"), x("shots"), x("tackles")), (1.0, 0.0, 2.0, 2.0, 0.0), "one goal, two passes (out and back), two shots: {run}");
    let (_, goals, shots) = stack_at.unwrap_or_else(|| panic!("the stack never came down: {run}"));
    assert!(goals == 1.0 && shots == 2.0, "the second shot, wide, brought the stack down: {stack_at:?}");
    // Nothing else was hit: the shared zone's boxes are where they were.
    for (i, _, pos) in boxes_after(&a).iter().filter(|b| !stack.contains(&b.0)) {
        let d = ((pos[0] - start[*i][0]).powi(2) + (pos[1] - start[*i][1]).powi(2) + (pos[2] - start[*i][2]).powi(2)).sqrt();
        assert!(d < 0.05, "box {i} moved {d} m");
    }
}

#[cfg(feature = "ballgame")]
#[test]
fn left_alone_the_ballgame_opponent_takes_the_ball_off_the_player_runs_at_the_home_goal_and_scores() {
    use crate::ballgame::{AWAY, GOAL_X};
    let mut a = app("ballgame");
    let (mut took, mut scored, mut kickoff) = (None, None, None);
    for step in 0..1200u32 {
        a.run_headless(1, DT);
        if took.is_none() && own(&a, "owner") == AWAY as f32 {
            took = Some((step, own(&a, "tackles")));
        }
        if scored.is_none() && own(&a, "goals_against") > 0.0 {
            scored = Some((step, own(&a, "ball_x")));
        }
        if scored.is_some() && kickoff.is_none() && own(&a, "owner") == 0.0 {
            kickoff = Some(step);
            break;
        }
    }
    println!("ballgame left alone: taken {took:?}, scored {scored:?}, kickoff {kickoff:?}");
    let (took_at, tackles) = took.unwrap_or_else(|| panic!("the opponent never took the ball"));
    // It waits out the take cooldown (0.8 s) on the player's feet first.
    assert!(tackles == 1.0 && took_at >= 48, "taken off the player's feet: {took:?}");
    let (scored_at, ball_x) = scored.unwrap_or_else(|| panic!("the opponent never scored"));
    assert!(scored_at > took_at && ball_x < -GOAL_X, "into the home goal (at -x): {scored:?}");
    assert!(kickoff.is_some_and(|k| k > scored_at), "then the kickoff: the player has the ball on the centre spot again");
    assert_eq!(own(&a, "goals"), 0.0);
}

#[cfg(feature = "ballgame")]
#[test]
fn a_ballgame_shot_is_harder_the_longer_it_is_held_and_a_pass_goes_along_the_ground_to_the_teammate() {
    let shot_after = |steps: u32| {
        let mut a = app("ballgame");
        a.run_headless(2, DT);
        assert_eq!(own(&a, "owner"), 0.0, "the player has the ball at the kickoff");
        hold(&mut a, "shoot", 127);
        a.run_headless(steps, DT);
        let charge = own(&a, "charge");
        hold(&mut a, "shoot", 0);
        a.run_headless(1, DT);
        assert_eq!((own(&a, "owner"), own(&a, "shots")), (-1.0, 1.0), "let go: the shot");
        (charge, own(&a, "ball_speed"))
    };
    let (tap_charge, tap) = shot_after(1);
    let (half_charge, half) = shot_after(24);
    let (full_charge, full) = shot_after(90);
    println!("ballgame shots: tapped {tap} m/s ({tap_charge} s held), half {half} ({half_charge}), full {full} ({full_charge})");
    assert!(tap < half && half < full, "harder the longer it is held: {tap} {half} {full}");
    assert!((full_charge - 0.8).abs() < 1e-5 && (full - 24.0 * (1.0f32 + 0.04).sqrt()).abs() < 0.5, "full power is the shot speed (rising at 0.2 of it), held for the charge time: {full}");
    assert!((tap - 24.0 * 0.35).abs() < 1.0, "a tap is the shot's least share: {tap}");
    // A pass: along the ground, to the teammate, who takes it.
    let mut a = app("ballgame");
    a.run_headless(2, DT);
    hold(&mut a, "pass", 127);
    a.run_headless(1, DT);
    hold(&mut a, "pass", 0);
    assert_eq!((own(&a, "owner"), own(&a, "passes")), (-1.0, 1.0));
    let r = crate::ballgame::Feel::default().radius;
    let mut low = true;
    for _ in 0..120 {
        a.run_headless(1, DT);
        low &= (own(&a, "ball_y") - r).abs() < 1e-3;
        if own(&a, "owner") != -1.0 {
            break;
        }
    }
    assert!(low && own(&a, "owner") == 1.0, "it rolled on the ground to the teammate, who took it: owner {}", own(&a, "owner"));
}

#[cfg(feature = "ballgame")]
#[test]
fn the_ballgame_switch_gives_the_player_the_other_biped_and_the_camera_follows_the_ball_side_on() {
    use crate::ballgame::{HOME_B, PITCH_Z, STARTS};
    let mut a = app("ballgame");
    a.run_headless(2, DT);
    hold(&mut a, "switch", 127);
    a.run_headless(1, DT);
    hold(&mut a, "switch", 0);
    assert_eq!((own(&a, "controlled"), own(&a, "switches")), (HOME_B as f32, 1.0));
    let p = a.world.res::<Active>().0.player().pos;
    assert!(crate::ballgame::apart(p, STARTS[HOME_B].0) < 0.5, "the player is the other biped now: {p:?}");
    // The one it left has the ball: it plays it to the player, as the teammate does.
    a.run_headless(120, DT);
    assert!(own(&a, "passes") >= 1.0, "the new teammate played the ball to the player");
    // The camera: on its rail along the near side (+z of the pitch), high up,
    // level with the ball along the pitch and looking at it.
    let look = LookData::default();
    let mut rw = RenderWorld::default();
    {
        let zone = a.world.res::<Zone>();
        a.world.res::<Active>().0.draw(&mut Draw { rw: &mut rw, paint: Paint::new(&look), zone: &zone });
    }
    let (eye, target, ball_x) = (rw.camera.eye, rw.camera.target, own(&a, "ball_x"));
    assert!((eye[2] - (PITCH_Z + 20.0)).abs() < 1e-4 && (eye[1] - 9.0).abs() < 1e-4 && eye[0] == target[0], "side-on, on its rail: {:?}", rw.camera);
    assert!((target[0] - ball_x).abs() < 3.0, "it follows the ball along the pitch: looks at x {} with the ball at {ball_x}", target[0]);
}

#[cfg(feature = "ballgame")]
#[test]
fn every_action_a_key_or_the_mouse_drives_in_the_ballgame_has_a_touch_control_on_that_same_action() {
    use evani_core::input::Binding;
    use evani_core::touch::Control;
    let a = app("ballgame");
    let touch = a.world.res::<TouchControls>();
    let named = |action: &str| {
        touch.layout().controls.iter().any(|c| match c {
            Control::Button(b) => b.action == action,
            Control::Stick(s) => s.x_action.as_deref() == Some(action) || s.y_action.as_deref() == Some(action),
            Control::LookPad(l) => l.x_action.as_deref() == Some(action) || l.y_action.as_deref() == Some(action),
        })
    };
    let driven: Vec<String> = a.world.res::<Input>().actions().iter().filter(|d| d.bindings.iter().any(|b| matches!(b, Binding::Key(_) | Binding::KeyAxis { .. } | Binding::MouseButton(_)))).map(|d| d.name.clone()).collect();
    for want in ["move_x", "move_y", "sprint", "pass", "shoot", "switch", "pause"] {
        assert!(driven.iter().any(|k| k == want), "`{want}` is driven by a key or a mouse button: {driven:?}");
    }
    for k in &driven {
        assert!(named(k), "`{k}` needs a touch control on the same action");
    }
}

/// The falling blocks starter's own numbers, by name.
#[cfg(feature = "fallingblocks")]
fn blocks_own(a: &App, name: &str) -> f32 {
    a.world.res::<Active>().0.report().iter().find(|(k, _)| *k == name).map_or(f32::NAN, |kv| kv.1)
}

#[cfg(feature = "fallingblocks")]
#[test]
fn the_fallingblocks_run_tucks_the_long_piece_clears_a_row_then_two_and_their_cubes_tumble_out_onto_the_zone() {
    use crate::fallingblocks::{BASE, THROWN_TAG, WELL_Z};
    let mut a = app("fallingblocks");
    let own_boxes: Vec<(usize, [f32; 3])> = a.world.res::<Zone>().bodies.bodies.iter().enumerate().filter(|(_, b)| !b.is_fixed()).map(|(i, b)| (i, b.pos)).collect();
    // By step: the piece being played when the rows cleared (one, then
    // two), and the lowest the piece got while it was the third (the long
    // one, slid under the overhang on the floor).
    let (mut clears, mut last_rows) = (Vec::new(), 0.0f32);
    let mut third_lowest = f32::MAX;
    let run = run_watched(&mut a, |a| {
        let rows = blocks_own(a, "rows_cleared");
        if rows > last_rows {
            clears.push((blocks_own(a, "pieces"), rows - last_rows));
            last_rows = rows;
        }
        if blocks_own(a, "pieces") == 3.0 {
            third_lowest = third_lowest.min(a.world.res::<Active>().0.player().pos[1]);
        }
    });
    let x = &run["extra"];
    let n = |k: &str| x[k].as_f64().unwrap();
    println!("fallingblocks: clears (piece, rows) {clears:?}, the third piece's lowest {third_lowest}: {run}");
    assert_eq!(clears, vec![(4.0, 1.0), (10.0, 2.0)], "the fourth piece clears the bottom row, the tenth the two over it: {run}");
    assert!((third_lowest - (BASE + 0.5)).abs() < 1e-4, "the long piece lay on the floor of the well: {third_lowest}");
    assert_eq!((n("pieces"), n("rows_cleared"), n("cubes_thrown"), n("emptied")), (11.0, 3.0, 30.0, 0.0), "{run}");
    assert_eq!(n("cells"), 10.0, "what is left of the well: six cubes and four over them: {run}");
    // Every box that went over is a thrown cube; the zone's own boxes were
    // never touched. The thrown cubes are out in front of the well's face, on
    // the zone, at rest.
    let z = a.world.res::<Zone>();
    let thrown: Vec<&evani_physics::bodies::Body> = z.bodies.bodies.iter().filter(|b| b.tag >= THROWN_TAG).collect();
    assert_eq!(thrown.len(), 30);
    let tipped = thrown.iter().filter(|b| b.up()[1] < core::f32::consts::FRAC_1_SQRT_2).count();
    assert!(run["boxes_knocked"].as_u64().unwrap() >= 10 && tipped >= 5, "the thrown cubes tumble and tip: {tipped} lie on a side now: {run}");
    // (Cubes in a heap touch and nudge each other awake, so they are held
    // to all but still rather than to the solver's sleep.)
    let speed = |v: [f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    for b in &thrown {
        assert!(b.pos[2] > WELL_Z + 0.5 && b.pos[1] < 3.0 && b.pos[1] > 0.3, "a thrown cube out in front of the well, down on the zone: {b:?}");
        assert!(speed(b.vel) < 0.5 && speed(b.ang) < 1.0, "and come to rest, or all but: {b:?}");
    }
    // The shared zone's own boxes, 25 m behind the camera, were never
    // reached: none tipped, none went more than the hair a stack settles by
    // itself.
    for (i, at) in own_boxes {
        let b = &z.bodies.bodies[i];
        assert!((0..3).all(|k| (b.pos[k] - at[k]).abs() < 0.05) && b.up()[1] > 0.99, "the shared zone's box {i} was not touched: {at:?} to {b:?}");
    }
}

#[cfg(feature = "fallingblocks")]
#[test]
fn with_the_throw_set_to_nothing_every_cleared_cube_still_leaves_the_well() {
    use crate::fallingblocks::{THROWN_TAG, WELL_Z};
    let mut a = app("fallingblocks");
    a.world.res_mut::<ParamRegistry>().set_by_name("kit.mechanics.fallingblocks.clear_throw_impulse", ParamValue::F32(0.0)).unwrap();
    let run = run_watched(&mut a, |_| {});
    assert_eq!(run["extra"]["cubes_thrown"].as_f64(), Some(30.0), "{run}");
    let z = a.world.res::<Zone>();
    let thrown: Vec<&evani_physics::bodies::Body> = z.bodies.bodies.iter().filter(|b| b.tag >= THROWN_TAG).collect();
    assert_eq!(thrown.len(), 30);
    // The bottom row's cubes too: off the plinth, out in front of the face.
    for b in &thrown {
        assert!(b.pos[2] > WELL_Z + 0.5 + 0.2, "a cleared cube left in the well with no throw: {b:?}");
    }
}

#[cfg(feature = "fallingblocks")]
#[test]
fn a_falling_piece_falls_a_cell_each_fall_interval_faster_on_down_and_locks_after_the_lock_delay() {
    let mut a = app("fallingblocks");
    let y = |a: &App| a.world.res::<Active>().0.player().pos[1];
    // The default fall interval is 0.8 s: 48 steps a cell.
    let top = y(&a);
    a.run_headless(47, DT);
    assert_eq!(y(&a), top, "still in its first cell");
    a.run_headless(1, DT);
    assert_eq!(y(&a), top - 1.0, "one cell down after one fall interval");
    a.run_headless(48 * 3, DT);
    assert_eq!(y(&a), top - 4.0);
    // Down held: 20 cells a second, a cell every 3 steps.
    key(&mut a, "KeyS", true);
    a.run_headless(9, DT);
    key(&mut a, "KeyS", false);
    assert_eq!(y(&a), top - 7.0, "three cells in nine steps with Down held");
    // On to the floor; then it waits the lock delay (0.5 s, 30 steps) and the
    // second piece comes in.
    let mut landed = None;
    for step in 0..2000u32 {
        a.run_headless(1, DT);
        // The first piece, the S flat, on the floor: the middle of its cubes a cell up.
        if landed.is_none() && blocks_own(&a, "cells") == 0.0 && (y(&a) - (crate::fallingblocks::BASE + 1.0)).abs() < 1e-4 {
            landed = Some(step);
        }
        if blocks_own(&a, "pieces") == 2.0 {
            let waited = step - landed.unwrap();
            assert!((29..=31).contains(&waited), "it locked {waited} steps after it landed");
            assert_eq!(blocks_own(&a, "cells"), 4.0);
            return;
        }
    }
    panic!("the first piece never locked");
}

#[cfg(feature = "fallingblocks")]
#[test]
fn held_a_or_d_slides_the_piece_on_by_itself_after_the_move_delay_and_stops_at_the_wall() {
    let mut a = app("fallingblocks");
    let x = |a: &App| a.world.res::<Active>().0.player().pos[0];
    let start = x(&a);
    // A tap: one cell.
    key(&mut a, "KeyD", true);
    a.run_headless(1, DT);
    key(&mut a, "KeyD", false);
    a.run_headless(1, DT);
    assert_eq!(x(&a), start + 1.0);
    // Held: a cell at once, nothing more for the move delay (0.17 s), then
    // a cell each 0.05 s, up to the wall.
    key(&mut a, "KeyA", true);
    a.run_headless(1, DT);
    assert_eq!(x(&a), start);
    a.run_headless(10, DT);
    assert_eq!(x(&a), start, "not yet past the move delay");
    a.run_headless(1, DT);
    assert_eq!(x(&a), start - 1.0, "on by itself past the move delay");
    a.run_headless(3, DT);
    assert_eq!(x(&a), start - 2.0, "a cell each move repeat");
    a.run_headless(60, DT);
    key(&mut a, "KeyA", false);
    // The first piece is the S flat, in columns 0 to 2 at the wall: the
    // middle of its cubes over column 1 (columns count from -5 m).
    assert_eq!(x(&a), -3.5, "held to the left wall and no further");
}

#[cfg(feature = "fallingblocks")]
#[test]
fn the_well_size_is_two_parameters_that_build_it_again_with_its_frame_and_camera() {
    use crate::fallingblocks::WELL_Z;
    let mut a = app("fallingblocks");
    let frame = |a: &App| -> Vec<[f32; 3]> { a.world.res::<Zone>().bodies.bodies.iter().filter(|b| b.is_fixed() && (b.pos[2] - WELL_Z).abs() < 1.0).map(|b| b.half).collect() };
    let wide = frame(&a);
    assert_eq!(wide.len(), 4, "a plinth, two walls and a back panel");
    a.world.res_mut::<ParamRegistry>().set_by_name("kit.mechanics.fallingblocks.well_width", ParamValue::I32(6)).unwrap();
    a.world.res_mut::<ParamRegistry>().set_by_name("kit.mechanics.fallingblocks.well_height", ParamValue::I32(12)).unwrap();
    a.run_headless(2, DT);
    let small = frame(&a);
    assert_eq!(small[0][0], 4.0, "the plinth spans six cells and the walls: {small:?}");
    assert_eq!(small[1][1], 6.0, "the walls are twelve cells high: {small:?}");
    let p = a.world.res::<Active>().0.player().pos;
    assert!(p[0].abs() < 1.5 && p[1] > 11.0 && p[1] < 13.0, "the piece comes in at the top of the smaller well: {p:?}");
    assert_eq!((blocks_own(&a, "pieces"), blocks_own(&a, "cells")), (2.0, 0.0), "a fresh piece, an empty well");
    // The camera stands nearer for the smaller well, and in front of it.
    let look = LookData::default();
    let mut rw = RenderWorld::default();
    let zone = a.world.res::<Zone>();
    a.world.res::<Active>().0.draw(&mut Draw { rw: &mut rw, paint: Paint::new(&look), zone: &zone });
    assert!(rw.camera.eye[2] > WELL_Z + 8.0 && rw.camera.eye[2] < WELL_Z + 20.0 && rw.camera.eye[1] > rw.camera.target[1], "{:?}", rw.camera);
}

#[cfg(feature = "fallingblocks")]
#[test]
fn the_fallingblocks_camera_stands_in_front_a_little_above_and_sees_the_whole_well_on_a_wide_or_a_tall_screen() {
    use crate::fallingblocks::{BASE, WELL_Z};
    let a = app("fallingblocks");
    let look = LookData::default();
    for size in [[1280.0, 800.0], [700.0, 800.0], [2560.0, 1080.0], [390.0, 844.0]] {
        let mut rw = RenderWorld { viewport_css: size, ..RenderWorld::default() };
        let zone = a.world.res::<Zone>();
        a.world.res::<Active>().0.draw(&mut Draw { rw: &mut rw, paint: Paint::new(&look), zone: &zone });
        let c = rw.camera;
        assert!(c.eye[0] == 0.0 && c.eye[2] > WELL_Z && c.eye[1] > c.target[1] && c.eye[1] - c.target[1] < 6.0, "in front, a little above: {c:?}");
        // Every corner of the well's frame is inside the picture.
        let (fwd, right, up) = {
            let f = [c.target[0] - c.eye[0], c.target[1] - c.eye[1], c.target[2] - c.eye[2]];
            let l = (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt();
            let f = [f[0] / l, f[1] / l, f[2] / l];
            let r = [-f[2], 0.0, f[0]];
            let rl = (r[0] * r[0] + r[2] * r[2]).sqrt();
            let r = [r[0] / rl, 0.0, r[2] / rl];
            (f, r, [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]])
        };
        let t = (c.fov_y_deg.to_radians() * 0.5).tan();
        let aspect = size[0] / size[1];
        for x in [-6.0f32, 6.0] {
            for y in [0.0f32, BASE + 20.0] {
                let d = [x - c.eye[0], y - c.eye[1], WELL_Z + 0.5 - c.eye[2]];
                let dot = |a: [f32; 3]| a[0] * d[0] + a[1] * d[1] + a[2] * d[2];
                let (z, sx, sy) = (dot(fwd), dot(right), dot(up));
                assert!(z > 0.0 && (sx / z).abs() <= t * aspect && (sy / z).abs() <= t, "{size:?}: the corner ({x}, {y}) is in view: {c:?}");
            }
        }
    }
}

#[cfg(feature = "fallingblocks")]
#[test]
fn every_action_a_key_drives_in_fallingblocks_has_a_touch_control_on_that_same_action() {
    use evani_core::input::Binding;
    use evani_core::touch::Control;
    let a = app("fallingblocks");
    let touch = a.world.res::<TouchControls>();
    let named = |action: &str| {
        touch.layout().controls.iter().any(|c| match c {
            Control::Button(b) => b.action == action,
            Control::Stick(s) => s.x_action.as_deref() == Some(action) || s.y_action.as_deref() == Some(action),
            Control::LookPad(l) => l.x_action.as_deref() == Some(action) || l.y_action.as_deref() == Some(action),
        })
    };
    let keyed: Vec<String> = a.world.res::<Input>().actions().iter().filter(|d| d.bindings.iter().any(|b| matches!(b, Binding::Key(_) | Binding::KeyAxis { .. }))).map(|d| d.name.clone()).collect();
    for want in ["move_x", "turn", "soft_drop", "drop", "pause"] {
        assert!(keyed.iter().any(|k| k == want), "`{want}` is driven by a key: {keyed:?}");
    }
    for k in &keyed {
        assert!(named(k), "`{k}` is driven by a key, and needs a touch control on the same action");
    }
    assert!(touch.layout().controls.iter().any(|c| matches!(c, Control::Button(b) if b.action == "pause" && b.mode == evani_core::touch::ButtonMode::Tap)));
}

/// Prints a starter's automatic run, a line every few steps, for tuning a
/// script against the real run:
/// `MECH_TRACE=<id>[,<id>] cargo test -p evani-mechanics --features all print_a_run -- --ignored --nocapture`
/// (`MECH_TRACE_EVERY=<steps>`, 5 unless given).
#[test]
#[ignore = "prints a run for tuning a script; name the starters in MECH_TRACE"]
fn print_a_run() {
    let ids = std::env::var("MECH_TRACE").unwrap_or_default();
    let every: u32 = std::env::var("MECH_TRACE_EVERY").ok().and_then(|v| v.parse().ok()).unwrap_or(5);
    for id in compiled().into_iter().filter(|c| ids.split(',').any(|i| i == *c)) {
        let mut a = app(id);
        set_autoplay(&mut a, true);
        for step in 0..3000u32 {
            a.run_headless(1, DT);
            let t = a.world.res::<Telemetry>().clone();
            if step % every.max(1) == 0 || t.done {
                let p = a.world.res::<Active>().0.player();
                // The starter's own numbers as they stand at this step.
                let own: String = a.world.res::<Active>().0.report().iter().map(|(k, v)| format!(" {k} {v:.2}")).collect();
                println!("{id} {step:4} at [{:7.2}, {:6.2}, {:7.2}] on_box {:?} moved {:6.1} knocked {} pushed {};{own}", p.pos[0], p.pos[1], p.pos[2], p.on_box, t.moved_m, t.boxes_knocked, t.boxes_moved);
            }
            if t.done {
                println!("{id} end: {}", t.json());
                break;
            }
        }
    }
}

#[test]
fn a_starter_that_is_not_in_the_build_says_so() {
    let mut a = App::new("t").with_kit(MechanicsKit::starter("no-such-starter"));
    a.run_headless(1, DT);
    let log = a.world.res::<evani_core::overlay::ErrorLog>();
    assert!(log.entries().any(|e| e.message.contains("no-such-starter")), "the overlay names it");
    assert_eq!(script_at(&[(2, 'a'), (1, 'b')], 2), Some('b'));
    assert_eq!((script_at(&[(2, 'a'), (1, 'b')], 3), script_steps(&[(2, 'a'), (1, 'b')])), (None, 3));
}
