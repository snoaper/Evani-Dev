//! The render app's cameras, test scenes and measures (kit feature
//! `commons`): the player camera's placement, the two-view presets, fixed
//! sim time, each test scene, the measure line and its spec ids against
//! catalog/procedural/ref_classes.json, and the library's own wind and
//! current measured against their spec ranges.

use evani_core::App;
use evani_core::params::{ParamRegistry, ParamValue};
use evani_procedural::{AssetInfo, Category, FnAsset, Output, ParamSpec as P, Part, ProcModule, Registry, Values};
use evani_render::mesh::Mesh;
use evani_render::{RenderModule, RenderWorld};

use crate::ProcFieldKit;
use crate::commons::Staging;
use crate::scenes;

/// A closed box from `lo` to `hi` (outward, counter-clockwise).
fn cuboid(lo: [f32; 3], hi: [f32; 3]) -> Mesh {
    let c = |i: u32| [if i & 1 == 0 { lo[0] } else { hi[0] }, if i & 2 == 0 { lo[1] } else { hi[1] }, if i & 4 == 0 { lo[2] } else { hi[2] }, 0.0, 1.0, 0.0];
    let vertices = (0..8).map(c).collect();
    #[rustfmt::skip]
    let indices = vec![
        0, 2, 1, 1, 2, 3, // -z
        4, 5, 6, 5, 7, 6, // +z
        0, 1, 4, 1, 5, 4, // -y
        2, 6, 3, 3, 6, 7, // +y
        0, 4, 2, 2, 4, 6, // -x
        1, 3, 5, 3, 7, 5, // +x
    ];
    Mesh { vertices, indices }
}

const KNEES: &[P] = &[P::num("knees", 5.0, 0.0, 70.0)];
const FACE: &[P] = &[P::num("smile", 0.0, -1.0, 1.0), P::num("open", 0.0, 0.0, 1.0), P::num("brows", 0.0, -1.0, 1.0), P::num("blink", 0.0, 0.0, 1.0)];

/// A slab 20 m by 10 m, 2 m high: a landform with a flat top.
fn slab(_v: &Values, _s: u32) -> Output {
    Output::Parts(vec![Part::new(cuboid([-10.0, 0.0, -5.0], [10.0, 2.0, 5.0]), [0.5; 3])])
}

/// A body whose height drops with its knees (70 degrees: three quarters).
fn body(v: &Values, _s: u32) -> Output {
    let h = 2.0 - 0.5 * v.f("knees") / 70.0;
    Output::Parts(vec![Part::new(cuboid([-0.3, 0.0, -0.2], [0.3, h, 0.2]), [0.5; 3])])
}

/// A face: a grid whose corners lift with the smile on both sides alike
/// (`asym`: the left side only).
fn face_mesh(v: &Values, asym: bool) -> Output {
    let mut m = Mesh::default();
    for j in 0..5 {
        for i in 0..9 {
            let x = -0.08 + 0.02 * i as f32;
            let w = if asym { x.max(0.0) } else { x.abs() };
            let y = 0.02 * j as f32 + v.f("smile") * 0.5 * w + v.f("open") * 0.01 * (j as f32 - 2.0).abs();
            m.vertices.push([x, y, 0.1, 0.0, 0.0, 1.0]);
        }
    }
    for j in 0..4u32 {
        for i in 0..8u32 {
            let a = j * 9 + i;
            m.indices.extend_from_slice(&[a, a + 1, a + 9, a + 1, a + 10, a + 9]);
        }
    }
    Output::Parts(vec![Part::new(m, [0.5; 3])])
}

/// Gust fronts at known uneven times, 6 m/s along +x, over a 3 m/s breeze.
fn breeze(_v: &Values, _s: u64, p: [f32; 3], t: f32) -> [f32; 3] {
    const STARTS: [f32; 10] = [3.0, 9.0, 13.5, 22.0, 27.0, 36.0, 40.0, 49.5, 55.0, 63.0];
    let mut g = 0.0;
    for s in STARTS {
        let tau = t - s - (p[0] + 15.0) / 6.0;
        if tau > 0.0 && tau < 3.0 {
            g += (std::f32::consts::PI * tau / 3.0).sin().powi(2);
        }
    }
    let turb = (std::f32::consts::TAU * 0.9 * t - 0.3 * p[0]).sin();
    [3.0 * (1.0 + 0.2 * turb) + 3.6 * g, 0.0, 0.0]
}

/// The library's flow in miniature: a channel profile and a lee eddy.
fn brook(_v: &Values, _s: u64, c: &evani_procedural::behaviour::Channel, p: [f32; 3], _t: f32) -> [f32; 2] {
    let zr = (p[2] / c.half_width).clamp(-1.0, 1.0);
    let mut u = [1.0 * (1.0 - zr * zr), 0.0];
    for &([cx, cz], r) in &c.rocks {
        let (ex, ez) = (p[0] - (cx + 2.0 * r), p[2] - cz);
        let q = (ex * ex + ez * ez) / (4.0 * r * r);
        let w = (-q * q).exp();
        let om = std::f32::consts::TAU / 4.0;
        u = [u[0] * (1.0 - w) - om * ez * w, u[1] * (1.0 - w) + om * ex * w];
    }
    u
}

fn registry(asset: FnAsset) -> Registry {
    let mut r = Registry::new();
    r.add_category(Category { id: "test", name: "Test" });
    r.add(Box::new(asset));
    r.behaviours_mut().add_wind("test-breeze", breeze);
    r.behaviours_mut().add_flow("test-brook", brook);
    r
}

fn app_with(asset: FnAsset) -> App {
    let mut a = App::new("t").with_module(RenderModule::new()).with_module(ProcModule::new(registry(asset))).with_kit(ProcFieldKit);
    a.start();
    a
}

fn asset(id: &'static str, params: &'static [P], make: fn(&Values, u32) -> Output) -> FnAsset {
    FnAsset { info: AssetInfo::cpu("test", id, id), params, make }
}

fn set(a: &mut App, name: &str, v: f32) {
    let mut reg = a.world.res_mut::<ParamRegistry>();
    let id = reg.id(name).unwrap_or_else(|| panic!("no param {name}"));
    reg.set(id, ParamValue::F32(v)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
}

fn get(a: &App, name: &str) -> f32 {
    let reg = a.world.res::<ParamRegistry>();
    match reg.id(name).and_then(|id| reg.value(id)) {
        Some(ParamValue::F32(x)) => x,
        v => panic!("{name}: {v:?}"),
    }
}

fn camera(a: &App) -> evani_core::camera::CameraPose {
    a.world.res::<RenderWorld>().camera
}

fn near(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn the_defaults_keep_the_fixed_camera_and_draw_nothing_new() {
    let mut a = app_with(asset("slab", &[], slab));
    a.run_headless(3, 1000.0 / 60.0);
    let c = camera(&a);
    #[cfg(not(feature = "fly"))]
    assert_eq!((c.eye, c.target, c.fov_y_deg), ([0.0, 16.0, 34.0], [0.0, 1.0, 0.0], 50.0));
    // A fly build (scenefly.rs, docs/SCENES.md "Free-fly") opens every scene
    // in free-fly: its default view is the fly camera's start, outside the
    // slab and looking at its middle.
    #[cfg(feature = "fly")]
    {
        let f = *a.world.res::<evani_core::fly::Flyer>();
        assert!(evani_core::fly::engaged(&a.world), "the fly camera has the view");
        assert_eq!(c.eye, f.pos, "the view is the fly camera's");
        assert!(f.pos[0].abs() > 10.0 || f.pos[1] > 2.0 || f.pos[2].abs() > 5.0, "the start {:?} is outside the slab", f.pos);
        let unit = |v: [f32; 3]| {
            let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            [v[0] / l, v[1] / l, v[2] / l]
        };
        let (look, mid) = (unit([c.target[0] - c.eye[0], c.target[1] - c.eye[1], c.target[2] - c.eye[2]]), unit([-c.eye[0], 1.0 - c.eye[1], -c.eye[2]]));
        assert!(look[0] * mid[0] + look[1] * mid[1] + look[2] * mid[2] > 0.99, "it looks at the slab's middle: {c:?}");
    }
    assert!(a.world.res::<Staging>().instances.is_empty());
    assert!(a.world.res::<Staging>().line.is_none());
    // The orbit is the one it was: framed on the bounds at the fixed pitch.
    set(&mut a, "kit.proc_field.cam_free", 1.0);
    a.run_headless(1, 1000.0 / 60.0);
    let c = camera(&a);
    let r = (100.0f32 + 1.0 + 25.0).sqrt();
    let d = r / 25f32.to_radians().sin() * 1.1;
    let p = 23.81f32.to_radians();
    assert_eq!(c.target, [0.0, 1.0, 0.0]);
    assert!(near(c.eye[1], 1.0 + d * p.sin(), 1e-3) && near(c.eye[2], d * p.cos(), 1e-3) && c.fov_y_deg == 50.0, "{c:?}");
}

#[test]
fn the_player_camera_stands_on_the_ground_at_cam_stand() {
    let mut a = app_with(asset("slab", &[], slab));
    for (k, v) in [("cam_free", 2.0), ("cam_yaw_deg", 90.0), ("cam_stand", 0.5), ("cam_pitch_deg", 0.0)] {
        set(&mut a, &format!("kit.proc_field.{k}"), v);
    }
    a.run_headless(2, 1000.0 / 60.0);
    // Half the horizontal radius (sqrt(10^2 + 5^2)) out on +x: on the
    // slab's top (2 m), eye 1.7 m above it, looking level towards -x.
    let rh = 125f32.sqrt();
    let c = camera(&a);
    assert!(near(c.eye[0], 0.5 * rh, 1e-3) && near(c.eye[1], 3.7, 1e-3) && near(c.eye[2], 0.0, 1e-3), "{c:?}");
    assert!(near(c.target[0] - c.eye[0], -1.0, 1e-4) && near(c.target[1], c.eye[1], 1e-4), "{c:?}");
    // 60 degrees across a 3:2 picture.
    assert!(near(c.fov_y_deg, (2.0 * (30f32.to_radians().tan() / 1.5).atan()).to_degrees(), 1e-3), "{c:?}");
    // Outside the slab: on the floor. Looking up 10 degrees, a 2 m eye.
    set(&mut a, "kit.proc_field.cam_stand", 2.0);
    set(&mut a, "kit.proc_field.cam_pitch_deg", 10.0);
    set(&mut a, "kit.proc_field.cam_eye_m", 2.0);
    a.run_headless(1, 1000.0 / 60.0);
    let c = camera(&a);
    assert!(near(c.eye[0], 2.0 * rh, 1e-3) && near(c.eye[1], 2.0, 1e-3), "{c:?}");
    assert!(near(c.target[1] - c.eye[1], 10f32.to_radians().sin(), 1e-4), "{c:?}");
    // From the +z side at the centre: facing -z.
    set(&mut a, "kit.proc_field.cam_yaw_deg", 0.0);
    set(&mut a, "kit.proc_field.cam_stand", 0.0);
    a.run_headless(1, 1000.0 / 60.0);
    let c = camera(&a);
    assert!(near(c.eye[0], 0.0, 1e-3) && near(c.eye[1], 4.0, 1e-3) && c.target[2] < c.eye[2], "{c:?}");
}

/// A cloud in miniature: a box 8 m wide whose base is 6 m up (the library's
/// cumulus at its defaults), in the sky category.
fn puff(_v: &Values, _s: u32) -> Output {
    Output::Parts(vec![Part::new(cuboid([-4.0, 6.0, -1.5], [4.0, 11.0, 1.5]), [0.9; 3])])
}

fn sky_app(make: fn(&Values, u32) -> Output) -> App {
    let mut r = Registry::new();
    r.add_category(Category { id: "sky", name: "Sky" });
    r.add(Box::new(FnAsset { info: AssetInfo::cpu("sky", "puff", "Puff"), params: &[], make }));
    let mut a = App::new("t").with_module(RenderModule::new()).with_module(ProcModule::new(r)).with_kit(ProcFieldKit);
    a.start();
    a
}

fn player(a: &mut App, yaw: f32, pitch: f32, stand: f32, fov: f32) {
    for (k, v) in [("cam_free", 2.0), ("cam_yaw_deg", yaw), ("cam_pitch_deg", pitch), ("cam_stand", stand), ("cam_fov_deg", fov), ("cam_eye_m", 1.7)] {
        set(a, &format!("kit.proc_field.{k}"), v);
    }
}

/// The eye report's number for `key` (`null` as None).
fn eye_num(line: &str, key: &str) -> Option<f32> {
    let at = line.find(&format!("\"{key}\":"))? + key.len() + 3;
    let v: String = line[at..].chars().take_while(|c| *c != ',' && *c != '}').collect();
    v.parse().ok()
}

#[test]
fn at_stand_1_the_player_stands_on_the_assets_edge_not_beside_it() {
    // Shorelines, Scree slopes, Flat terrain (2026-11-14): stand 1 is the
    // bounds radius, the half diagonal (11.2 m here); along +z the slab ends
    // at 5 m, so the player stood 6 m out on the floor, its eye 1.7 m over
    // y = 0, under the slab's 2 m top. Now it stands on the top at its edge.
    let mut a = app_with(asset("slab", &[], slab));
    set(&mut a, "kit.proc_field.stats", 1.0);
    for yaw in [0.0, 90.0, 180.0, 30.0] {
        player(&mut a, yaw, -9.1, 1.0, 60.0);
        a.run_headless(2, 1000.0 / 60.0);
        let c = camera(&a);
        assert!(c.eye[0].abs() <= 10.0 && c.eye[2].abs() <= 5.0, "yaw {yaw}: off the slab {c:?}");
        assert!(near(c.eye[1], 3.7, 1e-3), "yaw {yaw}: eye {c:?}");
        // At its edge, facing in.
        let y = yaw.to_radians();
        let out = c.eye[0] * y.sin() + c.eye[2] * y.cos();
        let edge = (10.0 / y.sin().abs().max(1e-6)).min(5.0 / y.cos().abs().max(1e-6));
        assert!(out > edge - 0.6 && out <= edge, "yaw {yaw}: {out} from the middle, its edge {edge}");
        let line = a.world.res::<Staging>().eye.clone().unwrap_or_default();
        assert!(line.contains("\"inside\":false") && line.contains("\"standable\":true"), "{line}");
        assert!(near(eye_num(&line, "ground").unwrap_or(-1.0), 2.0, 1e-3), "{line}");
    }
    // Over 1 is out on the floor, as before.
    player(&mut a, 0.0, 0.0, 2.0, 60.0);
    a.run_headless(1, 1000.0 / 60.0);
    let c = camera(&a);
    assert!(near(c.eye[2], 2.0 * 125f32.sqrt(), 1e-3) && near(c.eye[1], 1.7, 1e-3), "{c:?}");
}

#[test]
fn a_cloud_is_drawn_in_the_air_ahead_never_round_the_eye() {
    // Volumetric-looking clouds (2026-11-14): the player stood in the middle
    // (stand 0), the cloud's top counted as ground, so the eye stood on the
    // cloud, inside its volume. Now the player stands on the floor and the
    // cloud, at its own altitude, is drawn ahead, wholly in the picture.
    let mut a = sky_app(puff);
    set(&mut a, "kit.proc_field.stats", 1.0);
    player(&mut a, 0.0, 17.3, 0.0, 75.0);
    a.run_headless(3, 1000.0 / 60.0);
    let c = camera(&a);
    assert!(near(c.eye[1], 1.7, 1e-3) && near(c.eye[0], 0.0, 1e-3) && near(c.eye[2], 0.0, 1e-3), "{c:?}");
    let at = a.world.res::<evani_procedural::ProcScene>().placements[0].position;
    assert_eq!(at[1], 0.0, "its altitude is its own");
    assert!(at[2] < -8.0 && near(at[0], 0.0, 1e-3), "ahead of the player (-z): {at:?}");
    let aspect = 1.5;
    assert!(crate::stand::box_in_view([at[0] - 4.0, 6.0, at[2] - 1.5], [at[0] + 4.0, 11.0, at[2] + 1.5], c.eye, 0.0, 17.3, c.fov_y_deg, aspect));
    let line = a.world.res::<Staging>().eye.clone().unwrap_or_default();
    assert!(line.contains("\"inside\":false") && line.contains("\"standable\":false") && line.contains("\"surface\":null"), "{line}");
    // The mask (no asset) keeps the camera, and the cloud comes back ahead.
    set(&mut a, "kit.proc_field.subject_off", 1.0);
    a.run_headless(2, 1000.0 / 60.0);
    assert_eq!(camera(&a).eye, c.eye);
    set(&mut a, "kit.proc_field.subject_off", 0.0);
    a.run_headless(2, 1000.0 / 60.0);
    assert_eq!(a.world.res::<evani_procedural::ProcScene>().placements[0].position, at);
    assert_eq!(camera(&a).eye, c.eye);
    // Turned round, it is ahead again (+x for yaw 270).
    player(&mut a, 270.0, 17.3, 0.0, 75.0);
    a.run_headless(2, 1000.0 / 60.0);
    let at = a.world.res::<evani_procedural::ProcScene>().placements[0].position;
    assert!(at[0] > 8.0 && near(at[2], 0.0, 1e-3), "{at:?}");
    // The orbit (an object's views) frames it where the library put it.
    set(&mut a, "kit.proc_field.cam_free", 1.0);
    a.run_headless(2, 1000.0 / 60.0);
    assert_eq!(a.world.res::<evani_procedural::ProcScene>().placements[0].position, [0.0; 3]);
    assert_eq!(camera(&a).target[1], 8.5);
}

#[test]
fn the_two_view_presets_frame_the_landform_from_above_and_inside() {
    let mut a = app_with(asset("slab", &[], slab));
    set(&mut a, "kit.proc_field.view_preset", 1.0);
    a.run_headless(2, 1000.0 / 60.0);
    // The overview: 45 degrees down, 30 degrees off the long (x) axis.
    let c = camera(&a);
    let v = [c.eye[0] - c.target[0], c.eye[1] - c.target[1], c.eye[2] - c.target[2]];
    let h = (v[0] * v[0] + v[2] * v[2]).sqrt();
    assert!(near(v[1].atan2(h).to_degrees(), 45.0, 0.01), "{c:?}");
    assert!(near(v[0].atan2(v[2]).to_degrees(), 120.0, 0.01), "{c:?}");
    assert!(near(c.target[1], 1.0, 1e-4));
    // The whole slab fits: its bounds sphere inside the narrower view.
    let r = 126f32.sqrt();
    let d = (h * h + v[1] * v[1]).sqrt();
    assert!(d * (c.fov_y_deg * 0.5).to_radians().sin() >= r, "{c:?}");
    // The inside view: 0.3 of the radius out on +x, on the top, level.
    set(&mut a, "kit.proc_field.view_preset", 2.0);
    a.run_headless(1, 1000.0 / 60.0);
    let c = camera(&a);
    assert!(near(c.eye[0], 0.3 * 125f32.sqrt(), 1e-3) && near(c.eye[1], 3.7, 1e-3), "{c:?}");
    assert!(near(c.target[1], c.eye[1], 1e-4) && c.target[0] < c.eye[0], "{c:?}");
}

#[test]
fn a_fixed_time_gives_the_same_frame_twice() {
    let mut a = app_with(asset("breeze", &[], slab));
    set(&mut a, "kit.proc_field.test_scene", 1.0);
    set(&mut a, "kit.proc_field.time_free", 1.0);
    set(&mut a, "kit.proc_field.time_s", 10.0);
    a.run_headless(2, 1000.0 / 60.0);
    let first = format!("{:?}", a.world.res::<Staging>().instances);
    set(&mut a, "kit.proc_field.time_s", 10.5);
    a.run_headless(3, 1000.0 / 60.0);
    let later = format!("{:?}", a.world.res::<Staging>().instances);
    set(&mut a, "kit.proc_field.time_s", 10.0);
    a.run_headless(7, 1000.0 / 60.0);
    let again = format!("{:?}", a.world.res::<Staging>().instances);
    assert_eq!(first, again, "the same time_s draws the same frame, whatever the sim clock did");
    assert_ne!(first, later, "half a second later the meadow has moved");
}

#[test]
fn the_wind_field_stages_the_meadow_moved_by_the_wind() {
    let mut a = app_with(asset("breeze", &[], slab));
    set(&mut a, "kit.proc_field.test_scene", 1.0);
    set(&mut a, "kit.proc_field.time_free", 1.0);
    set(&mut a, "kit.proc_field.time_s", 20.0);
    a.run_headless(2, 1000.0 / 60.0);
    // Its own camera: at the meadow's edge, eye height.
    let c = camera(&a);
    assert!(near(c.eye[1], 1.7, 1e-4) && c.eye[2] > scenes::MEADOW_HALF, "{c:?}");
    // No asset mesh: it acts only through its wind.
    assert!(a.world.res::<evani_procedural::ProcScene>().placements.is_empty());
    let inst = a.world.res::<Staging>().instances.clone();
    assert_eq!(inst.len(), 1 + 48 * 48 + 2 * 4 + 1 + 6);
    // The grass leans downwind (+x): the tufts' tips are displaced along +x.
    let lean: f32 = inst[1..1 + 48 * 48].iter().map(|m| m.rotation[2]).sum::<f32>();
    assert!(lean < 0.0, "a tuft leaning +x turns about -z: {lean}");
    // And drawn: the frame's draw adds every proxy.
    a.world.res_mut::<RenderWorld>().meshes.clear();
    crate::commons::draw_scene(&mut a.world);
    assert_eq!(a.world.res::<RenderWorld>().meshes.len(), inst.len());
}

#[test]
fn the_current_channel_carries_the_leaves_downstream() {
    let mut a = app_with(asset("brook", &[], slab));
    set(&mut a, "kit.proc_field.test_scene", 2.0);
    set(&mut a, "kit.proc_field.time_free", 1.0);
    set(&mut a, "kit.proc_field.time_s", 20.0);
    a.run_headless(2, 1000.0 / 60.0);
    let first = a.world.res::<Staging>().instances.clone();
    set(&mut a, "kit.proc_field.time_s", 20.5);
    a.run_headless(1, 1000.0 / 60.0);
    let later = a.world.res::<Staging>().instances.clone();
    assert_eq!(first.len(), 4 + 19);
    let moved = first[4..].iter().zip(&later[4..]).filter(|(p, q)| q.position[0] > p.position[0] + 0.05).count();
    assert!(moved >= 10, "most leaves drift downstream: {moved}");
    assert!(a.world.res::<evani_procedural::ProcScene>().placements.is_empty());
}

#[test]
fn the_pose_set_poses_the_asset_and_puts_it_back() {
    let mut a = app_with(asset("body", KNEES, body));
    set(&mut a, "kit.proc_field.test_scene", 3.0);
    set(&mut a, "kit.proc_field.pose", 2.0);
    a.run_headless(2, 1000.0 / 60.0);
    // The crouch: the table's 110 degrees, clamped to the asset's 70.
    assert_eq!(get(&a, "procedural.test.body.knees"), 70.0);
    assert_eq!(a.world.res::<evani_procedural::ProcScene>().placements.len(), 1);
    set(&mut a, "kit.proc_field.pose", 1.0);
    a.run_headless(1, 1000.0 / 60.0);
    assert_eq!(get(&a, "procedural.test.body.knees"), 30.0);
    set(&mut a, "kit.proc_field.measure", 1.0);
    a.run_headless(1, 1000.0 / 60.0);
    let line = a.world.res::<Staging>().line.clone().unwrap_or_default();
    // The crouch keeps three quarters of the rest volume; what needs the
    // rig's joints is null.
    assert_eq!(line, "evani-field-measure {\"elbow_range_deg\":null,\"knee_range_deg\":null,\"volume_kept\":0.75,\"intersection_cm\":null,\"foot_slide_cm\":null}");
    set(&mut a, "kit.proc_field.test_scene", 0.0);
    a.run_headless(1, 1000.0 / 60.0);
    assert_eq!(get(&a, "procedural.test.body.knees"), 5.0, "back to its own value");
}

#[test]
fn the_expression_set_measures_symmetry_from_the_vertices() {
    let mut a = app_with(asset("face", FACE, |v, _| face_mesh(v, false)));
    set(&mut a, "kit.proc_field.test_scene", 4.0);
    set(&mut a, "kit.proc_field.pose", 1.0);
    a.run_headless(2, 1000.0 / 60.0);
    assert_eq!(get(&a, "procedural.test.face.smile"), 1.0);
    set(&mut a, "kit.proc_field.pose", 2.0);
    a.run_headless(1, 1000.0 / 60.0);
    assert_eq!((get(&a, "procedural.test.face.smile"), get(&a, "procedural.test.face.open"), get(&a, "procedural.test.face.brows")), (0.0, 1.0, 1.0));
    set(&mut a, "kit.proc_field.measure", 1.0);
    a.run_headless(1, 1000.0 / 60.0);
    let line = a.world.res::<Staging>().line.clone().unwrap_or_default();
    assert_eq!(line, "evani-field-measure {\"symmetry_err\":0,\"blink_gap_mm\":null,\"lip_seal_mm\":null,\"teeth_clip_mm\":null}");
    // A one-sided smile is caught.
    let mut b = app_with(asset("face", FACE, |v, _| face_mesh(v, true)));
    set(&mut b, "kit.proc_field.test_scene", 4.0);
    set(&mut b, "kit.proc_field.measure", 1.0);
    b.run_headless(2, 1000.0 / 60.0);
    let line = b.world.res::<Staging>().line.clone().unwrap_or_default();
    assert!(!line.contains("\"symmetry_err\":0,") && !line.contains("\"symmetry_err\":null"), "{line}");
}

#[test]
fn the_wind_measures_read_the_proxies() {
    let m = scenes::wind_measures(&|p, t| breeze(&Values::default(), 0, p, t));
    let v = |id: &str| m.iter().find(|(k, _)| *k == id).and_then(|(_, v)| *v).unwrap_or_else(|| panic!("{id}: {m:?}"));
    assert!(v("direction_coherence") > 0.95, "{m:?}");
    assert!(v("flag_alignment_deg") < 5.0, "{m:?}");
    assert!(near(v("gust_front_speed"), 6.0, 1.5), "the fronts run at 6 m/s: {m:?}");
    // The starts in the window (5..65 s) after their 15..25 m run-in.
    assert!(near(v("gust_interval_s"), 6.9, 1.5), "{m:?}");
    assert!(v("gust_peak_ratio") > 1.35, "{m:?}");
    assert!((0.1..=0.6).contains(&v("tree_crown_hz")), "the crowns sway slowly: {m:?}");
    assert!(near(v("flag_flutter_hz"), 0.75 * 3.0, 0.6), "{m:?}");
    // No wind: nothing sways, nothing to time.
    let still = scenes::wind_measures(&|_, _| [0.0; 3]);
    let s = |id: &str| still.iter().find(|(k, _)| *k == id).and_then(|(_, v)| *v);
    assert_eq!(s("grass_sway_amp"), Some(0.0));
    assert_eq!((s("grass_sway_hz"), s("gust_peak_ratio"), s("gust_interval_s"), s("tree_crown_hz")), (None, None, None, None));
}

#[test]
fn the_current_measures_read_the_markers() {
    let m = scenes::current_measures(&|c, p, t| brook(&Values::default(), 0, c, p, t));
    let v = |id: &str| m.iter().find(|(k, _)| *k == id).and_then(|(_, v)| *v).unwrap_or_else(|| panic!("{id}: {m:?}"));
    assert!(near(v("surface_speed"), 0.98, 0.05), "{m:?}");
    assert!(near(v("bank_ratio"), 0.44, 0.06), "1 - 0.75^2 = 0.4375: {m:?}");
    assert!(v("direction_follow_deg") < 3.0, "{m:?}");
    assert!(near(v("eddy_period_s"), 4.0, 1.0), "{m:?}");
}

#[test]
fn the_measure_line_is_json_with_null_for_unmeasured() {
    let m: scenes::Measures = vec![("a", Some(1.234_56)), ("b", None), ("c", Some(f32::NAN)), ("d", Some(-2.0))];
    assert_eq!(scenes::measure_line(&m), "evani-field-measure {\"a\":1.2346,\"b\":null,\"c\":null,\"d\":-2}");
}

/// The spec ids per test scene are ref_classes.json's, in its order.
#[test]
fn the_spec_ids_match_the_catalogue() {
    let cat = include_str!("../../../../../catalog/procedural/ref_classes.json");
    let ids_of = |scene: &str| -> Vec<String> {
        let at = cat.find(&format!("\"test_scene\": \"{scene}\"")).unwrap_or_else(|| panic!("{scene}"));
        let rest = &cat[at..];
        let end = rest.find("] }").unwrap_or(rest.len());
        rest[..end].split("{ \"id\": \"").skip(1).map(|s| s.split('"').next().unwrap_or("").to_string()).collect()
    };
    for (scene, ids) in scenes::SCENES.iter().zip([&scenes::WIND_IDS[..], &scenes::CURRENT_IDS[..], &scenes::POSE_IDS[..], &scenes::EXPRESSION_IDS[..]]) {
        assert_eq!(ids_of(scene), ids.to_vec(), "{scene}");
        assert!(cat.contains(&format!("\"{scene}\": \"")), "{scene} is a test scene");
    }
}

/// The library's own wind gusts and water currents pass their spec.
#[test]
fn the_library_wind_and_current_pass_their_spec() {
    let lib = evani_procedural_lib::registry();
    let cat = include_str!("../../../../../catalog/procedural/ref_classes.json");
    let range = |id: &str| -> (f32, f32) {
        let at = cat.find(&format!("{{ \"id\": \"{id}\"")).unwrap_or_else(|| panic!("{id}"));
        let r = &cat[at..];
        let r = &r[r.find("\"range\": [").unwrap_or(0) + 10..];
        let r = &r[..r.find(']').unwrap_or(0)];
        let mut it = r.split(',').map(|x| x.trim().parse::<f32>().unwrap_or(f32::NAN));
        (it.next().unwrap_or(f32::NAN), it.next().unwrap_or(f32::NAN))
    };
    let mut fails = Vec::new();
    let defaults = |f: &str| {
        let a = lib.get(f).unwrap_or_else(|| panic!("{f}"));
        Values::defaults(&Registry::specs(a))
    };
    let wv = defaults("sky-wind-gust-effects");
    let wind = lib.behaviours().wind("sky-wind-gust-effects").unwrap_or_else(|| panic!("no wind"));
    let mut all = scenes::wind_measures(&|p, t| wind(&wv, 1, p, t));
    let fv = defaults("water-water-currents");
    let flow = lib.behaviours().flow("water-water-currents").unwrap_or_else(|| panic!("no flow"));
    all.extend(scenes::current_measures(&|c, p, t| flow(&fv, 1, c, p, t)));
    for (id, v) in &all {
        let (lo, hi) = range(id);
        match v {
            Some(x) if *x >= lo && *x <= hi => {}
            _ => fails.push(format!("{id} = {v:?} not in [{lo}, {hi}]")),
        }
    }
    assert!(fails.is_empty(), "{fails:#?}\nall: {all:?}");
}

// ---- A submitted scene set-up (Evani.App docs/evani-commons.md 2.4) ----
// Every camera, backdrop and light value of `staging.setup` is honoured in
// every view, whatever the rig and the open-air staging; `stage_set` and
// `exposure` (kit src/commons.rs) are new and change nothing at their
// defaults.

fn value(a: &App, name: &str) -> Option<ParamValue> {
    let reg = a.world.res::<ParamRegistry>();
    reg.id(name).and_then(|id| reg.value(id))
}

fn vec3(a: &App, name: &str) -> [f32; 3] {
    match value(a, name) {
        Some(ParamValue::Color(c) | ParamValue::Vec3(c)) => c,
        v => panic!("{name}: {v:?}"),
    }
}

fn set_all(a: &mut App, ps: &[(&str, f32)]) {
    for (k, v) in ps {
        set(a, &format!("kit.proc_field.{k}"), *v);
    }
    a.run_headless(2, 1000.0 / 60.0);
}

const ORBIT: &[(&str, f32)] = &[("cam_free", 1.0), ("cam_yaw_deg", 30.0), ("cam_pitch_deg", 20.0), ("cam_dist_scale", 1.0), ("cam_aim_y", 0.0), ("cam_lens_deg", 50.0), ("sun_free", 1.0), ("sun_yaw_deg", 135.0), ("sun_pitch_deg", 40.0)];
const PLAYER: &[(&str, f32)] = &[("cam_free", 2.0), ("cam_yaw_deg", 0.0), ("cam_pitch_deg", 13.9), ("cam_fov_deg", 60.0), ("cam_eye_m", 1.7), ("cam_stand", 1.0), ("sun_free", 1.0), ("sun_yaw_deg", 180.0), ("sun_pitch_deg", 2.0)];

#[test]
fn every_camera_value_of_a_set_up_moves_the_camera_in_both_rigs_and_every_staging() {
    let mut a = app_with(asset("slab", &[], slab));
    type Steps = &'static [(&'static str, f32)];
    let rigs: [(Steps, Steps); 2] = [
        (ORBIT, &[("cam_yaw_deg", 40.0), ("cam_pitch_deg", 25.0), ("cam_dist_scale", 1.2), ("cam_aim_y", 0.2), ("cam_lens_deg", 35.0)]),
        (PLAYER, &[("cam_yaw_deg", 10.0), ("cam_pitch_deg", 10.0), ("cam_fov_deg", 75.0), ("cam_eye_m", 2.2), ("cam_stand", 0.5)]),
    ];
    for (base, moves) in rigs {
        let mut staged = vec![];
        for open in [0.0, 1.0, 2.0] {
            set_all(&mut a, &[("stage_set", open)]);
            set_all(&mut a, base);
            let at = camera(&a);
            staged.push(at);
            for (k, v) in moves {
                set_all(&mut a, &[(k, *v)]);
                assert_ne!(camera(&a), at, "{k} = {v} moves the camera (stage_set {open})");
                set_all(&mut a, base);
                assert_eq!(camera(&a), at, "{k} back: the same camera again");
            }
        }
        // The open-air staging never moves the camera.
        assert!(staged.windows(2).all(|w| w[0] == w[1]), "{staged:?}");
    }
    set_all(&mut a, &[("stage_set", 0.0)]);
}

#[test]
fn the_light_view_changes_the_light_in_both_rigs_and_every_staging() {
    let mut a = app_with(asset("slab", &[], slab));
    for base in [ORBIT, PLAYER] {
        for open in [0.0, 1.0, 2.0] {
            set_all(&mut a, &[("stage_set", open)]);
            set_all(&mut a, base);
            let d0 = vec3(&a, "render.light.direction");
            // drawPlan's light view: the sun 90 to 150 degrees round, 20 to 50 up.
            let sun_yaw = base.iter().find(|(k, _)| *k == "sun_yaw_deg").map_or(0.0, |(_, v)| *v);
            set_all(&mut a, &[("sun_yaw_deg", sun_yaw + 120.0), ("sun_pitch_deg", 30.0)]);
            let d1 = vec3(&a, "render.light.direction");
            assert!((d0[0] - d1[0]).abs() + (d0[1] - d1[1]).abs() + (d0[2] - d1[2]).abs() > 0.5, "{d0:?} vs {d1:?} (stage_set {open})");
            assert!((d1[1] - 30f32.to_radians().sin()).abs() < 1e-4, "{d1:?}");
            set_all(&mut a, base);
            assert_eq!(vec3(&a, "render.light.direction"), d0);
        }
    }
}

#[test]
fn exposure_scales_whatever_the_staging_set_and_one_leaves_it() {
    let mut a = app_with(asset("slab", &[], slab));
    set_all(&mut a, PLAYER);
    // Untouched: the realism studio's own (0.62).
    let studio = get(&a, "render.exposure");
    assert!((studio - 0.62).abs() < 1e-6, "{studio}");
    set_all(&mut a, &[("exposure", 2.0)]);
    assert!((get(&a, "render.exposure") - 2.0 * studio).abs() < 1e-6);
    // The object's sweep sets its own (0.9): the multiplier follows it.
    set_all(&mut a, ORBIT);
    assert!((get(&a, "render.exposure") - 1.8).abs() < 1e-5, "{}", get(&a, "render.exposure"));
    set_all(&mut a, &[("exposure", 0.5)]);
    assert!((get(&a, "render.exposure") - 0.45).abs() < 1e-5);
    // Back at 1: the staging's own exactly.
    set_all(&mut a, &[("exposure", 1.0)]);
    assert_eq!(get(&a, "render.exposure"), 0.9);
    set_all(&mut a, PLAYER);
    assert_eq!(get(&a, "render.exposure"), studio);
    // Out of range is refused or held to 0.25..4, never more.
    let mut reg = a.world.res_mut::<ParamRegistry>();
    let id = reg.id("kit.proc_field.exposure").unwrap_or_else(|| panic!("no exposure"));
    if reg.set(id, ParamValue::F32(9.0)).is_ok() {
        drop(reg);
        a.run_headless(2, 1000.0 / 60.0);
        assert!(get(&a, "render.exposure") <= 4.0 * studio + 1e-5);
    }
}

#[test]
fn stage_set_stages_the_neutral_blocks_and_the_skyfield_and_puts_everything_back() {
    use crate::commons::{SKYFIELD_GROUND, open_floor};
    use crate::fogstage::{GREY, SUBJECTS};
    let mut a = app_with(asset("slab", &[], slab));
    set_all(&mut a, PLAYER);
    let sky = vec3(&a, "render.clear_color");
    // The far plane (the render app's `camera-range` feature; absent here).
    let far = |a: &App| match value(a, "render.camera.far") {
        Some(ParamValue::F32(v)) => Some(v),
        _ => None,
    };
    let far0 = far(&a);
    let exp0 = get(&a, "render.exposure");
    assert!(open_floor(&a.world).is_none());
    // 1: the neutral staging (the fog's layout: this build has no air
    // effect): its pale sky, flat grey ground to the horizon under the eye.
    set_all(&mut a, &[("stage_set", 1.0)]);
    assert_eq!(vec3(&a, "render.clear_color"), SUBJECTS[0].horizon);
    let warm = [1.0, 0.87, 0.72];
    assert_eq!(vec3(&a, "render.light.color"), crate::commons::ISOLATED_LIGHT, "neutral light on the grey staging");
    let Some((at, size, colour)) = open_floor(&a.world) else { panic!("no ground") };
    let eye = camera(&a).eye;
    assert!(colour == GREY && size >= 8000.0 && (at[0] - eye[0]).abs() < 1e-4 && (at[2] - eye[2]).abs() < 1e-4, "{at:?} {size} {colour:?}");
    assert!(far(&a).is_none_or(|v| v >= 6000.0));
    // 2: the sky as it was over a thin flat dark strip.
    set_all(&mut a, &[("stage_set", 2.0)]);
    assert_eq!(vec3(&a, "render.clear_color"), sky);
    assert_eq!(vec3(&a, "render.light.color"), warm, "the studio's light back");
    assert!(open_floor(&a.world).is_some_and(|(_, _, c)| c == SKYFIELD_GROUND));
    // 0: everything back.
    set_all(&mut a, &[("stage_set", 0.0)]);
    assert!(open_floor(&a.world).is_none());
    assert_eq!(vec3(&a, "render.clear_color"), sky);
    assert_eq!(far(&a), far0);
    assert_eq!(get(&a, "render.exposure"), exp0);
    // The object's sweep gives way to the neutral staging and comes back.
    set_all(&mut a, ORBIT);
    let sweep = vec3(&a, "render.clear_color");
    assert_eq!(sweep, crate::commons::SWEEP_BACKDROP);
    set_all(&mut a, &[("stage_set", 1.0)]);
    assert_eq!(vec3(&a, "render.clear_color"), SUBJECTS[0].horizon);
    set_all(&mut a, &[("stage_set", 0.0)]);
    a.run_headless(2, 1000.0 / 60.0);
    assert_eq!(vec3(&a, "render.clear_color"), sweep);
    assert_eq!(get(&a, "render.exposure"), 0.9);
}

// ---- The studio's sky survives every take-down (2026-11-14, staging-lost) --
// The film look sets the sky (`render.clear_color`) at start with
// `post_param`: a value over the engine's default, never the default itself.
// Taking the grey sweep (or the neutral staging) down used to reset its
// params to their registered defaults, so a sky view after a sweep showed the
// engine's near-black clear colour with no haze; and the server's shooter
// sent each param in its own call, so a sky view's `cam_free 1` landed a frame
// before its `staging 2` and put the sweep up for that frame. These tests set
// the look's sky as the look does (before the first frame), which the tests
// above never did: their "sky" was the engine's default, so a reset passed.

/// The film look's sky (looks/evani-look-stylizedpbr, its `post_param`).
const LOOK_SKY: [f32; 3] = [0.5, 0.64, 0.82];

/// A field app with the look's sky set over the engine's default, as the look
/// sets it at start (before the kit's first frame stages the studio).
fn looked_app() -> App {
    let mut a = app_with(asset("slab", &[], slab));
    {
        let mut reg = a.world.res_mut::<ParamRegistry>();
        let id = reg.id("render.clear_color").unwrap_or_else(|| panic!("no clear colour"));
        reg.set(id, ParamValue::Color(LOOK_SKY)).unwrap_or_else(|e| panic!("{e:?}"));
    }
    a.run_headless(1, 1000.0 / 60.0);
    a
}

/// A sky view as the server sends it: the orbit camera with the studio sky.
const SKY_ORBIT: &[(&str, f32)] = &[("cam_free", 1.0), ("cam_yaw_deg", 30.0), ("cam_pitch_deg", 20.0), ("cam_dist_scale", 1.0), ("sun_free", 1.0), ("sun_yaw_deg", 135.0), ("sun_pitch_deg", 40.0), ("staging", 2.0)];

/// Every param's value, by name.
fn all_values(a: &App) -> Vec<(String, Option<ParamValue>)> {
    let reg = a.world.res::<ParamRegistry>();
    reg.defs().iter().map(|d| (d.name.clone(), reg.id(&d.name).and_then(|id| reg.value(id)))).collect()
}

#[test]
fn the_looks_sky_comes_back_after_the_sweep_is_taken_down() {
    let mut a = looked_app();
    assert_eq!(vec3(&a, "render.clear_color"), LOOK_SKY);
    // The sky view's camera lands a frame before its staging: the sweep goes
    // up for that frame (staging 0 is the object's sweep for the orbit)...
    set(&mut a, "kit.proc_field.cam_free", 1.0);
    a.run_headless(1, 1000.0 / 60.0);
    assert_eq!(vec3(&a, "render.clear_color"), crate::commons::SWEEP_BACKDROP);
    // ...and comes down the next: the look's sky, not the engine's default.
    set(&mut a, "kit.proc_field.staging", 2.0);
    a.run_headless(1, 1000.0 / 60.0);
    assert_eq!(vec3(&a, "render.clear_color"), LOOK_SKY, "the look's sky after the sweep");
    // The neutral staging's take-down puts the look's sky back too.
    set_all(&mut a, &[("stage_set", 1.0)]);
    assert_ne!(vec3(&a, "render.clear_color"), LOOK_SKY);
    set_all(&mut a, &[("stage_set", 0.0)]);
    assert_eq!(vec3(&a, "render.clear_color"), LOOK_SKY, "the look's sky after stage_set 1 -> 0");
    // Sweep, neutral staging, sweep, sky: still the look's.
    set_all(&mut a, &[("staging", 1.0)]);
    set_all(&mut a, &[("stage_set", 1.0)]);
    set_all(&mut a, &[("stage_set", 0.0)]);
    set_all(&mut a, &[("staging", 2.0)]);
    assert_eq!(vec3(&a, "render.clear_color"), LOOK_SKY);
}

#[test]
fn a_views_params_give_the_same_scene_landing_one_per_frame_or_all_at_once() {
    let mut once = looked_app();
    let mut spread = looked_app();
    for (k, v) in SKY_ORBIT {
        set(&mut once, &format!("kit.proc_field.{k}"), *v);
    }
    once.run_headless(SKY_ORBIT.len() as u32 + 2, 1000.0 / 60.0);
    for (k, v) in SKY_ORBIT {
        set(&mut spread, &format!("kit.proc_field.{k}"), *v);
        spread.run_headless(1, 1000.0 / 60.0);
    }
    spread.run_headless(2, 1000.0 / 60.0);
    let (a, b) = (all_values(&once), all_values(&spread));
    let differ: Vec<_> = a.iter().zip(&b).filter(|(x, y)| x != y).map(|(x, y)| format!("{}: {:?} vs {:?}", x.0, x.1, y.1)).collect();
    assert!(differ.is_empty(), "landing one per frame changed the scene:\n{}", differ.join("\n"));
    assert_eq!(vec3(&spread, "render.clear_color"), LOOK_SKY);
    assert_eq!(camera(&once), camera(&spread));
}

#[test]
fn the_ready_report_names_the_staging_drawn_and_its_backdrop() {
    use crate::commons::staging_word;
    use evani_render::ShotHold;
    assert_eq!(
        [staging_word(None, None), staging_word(Some(0), Some(true)), staging_word(Some(0), Some(false)), staging_word(Some(1), Some(true)), staging_word(Some(2), None)],
        ["sky", "sweep", "sky", "isolated", "skyfield"]
    );
    let mut a = looked_app();
    // The renderer's `hooks` add the hold; this test app has none: no report.
    assert!(a.world.try_res::<ShotHold>().is_none());
    a.world.insert_resource(ShotHold::default());
    let report = |a: &mut App, ps: &[(&str, f32)]| {
        set_all(a, ps);
        let (waiting, notes) = a.world.res_mut::<ShotHold>().take();
        let note = |k: &str| notes.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone());
        (waiting, note("staging"), note("backdrop"))
    };
    // Placed, the field's sky: nothing waited on.
    let (w, s, b) = report(&mut a, &[("cam_free", 2.0)]);
    assert!(w.is_empty(), "{w:?}");
    assert_eq!((s.as_deref(), b.as_deref()), (Some("sky"), Some("0.5000,0.6400,0.8200")));
    let (_, s, _) = report(&mut a, &[("cam_free", 1.0)]);
    assert_eq!(s.as_deref(), Some("sweep"));
    let (_, s, b) = report(&mut a, &[("staging", 2.0)]);
    assert_eq!((s.as_deref(), b.as_deref()), (Some("sky"), Some("0.5000,0.6400,0.8200")));
    let (_, s, _) = report(&mut a, &[("stage_set", 1.0)]);
    assert_eq!(s.as_deref(), Some("isolated"));
    let (_, s, _) = report(&mut a, &[("stage_set", 2.0)]);
    assert_eq!(s.as_deref(), Some("skyfield"));
}

/// 2026-11-23 (BUGS F-49, `round-picture-records-the-real-tier`): a shot
/// script asked for the High tier with a key the engine never read, so round
/// pictures came out at whatever tier the warm-up picked and nothing said so.
/// The ready report names the tier each frame is really drawn at
/// (`readyState().notes.tier`), and it follows a change of tier.
#[test]
fn the_ready_report_names_the_tier_drawn() {
    use evani_core::tiers::Tiers;
    use evani_render::ShotHold;
    let mut a = looked_app();
    a.world.insert_resource(ShotHold::default());
    let tier = |a: &mut App| {
        a.run_headless(1, 1000.0 / 60.0);
        let (_, notes) = a.world.res_mut::<ShotHold>().take();
        notes.iter().find(|(k, _)| *k == "tier").map(|(_, v)| v.clone())
    };
    let now = a.world.res::<Tiers>().active().id.clone();
    assert_eq!(tier(&mut a), Some(now));
    for id in ["high", "low", "medium"] {
        assert!(a.world.res_mut::<Tiers>().set_active(id), "{id}");
        assert_eq!(tier(&mut a).as_deref(), Some(id));
    }
}
