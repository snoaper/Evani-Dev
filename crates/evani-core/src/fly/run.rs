//! The fly camera's plugin: actions, params, systems and the page's flag
//! (feature `fly`, and this crate's own tests).

use super::*;
use crate::ecs::{Stage, SystemDesc, World};
use crate::input::{ActionDef, ActionId, Input};
use crate::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use crate::plugin::{PluginContext, PluginError};
use crate::time::Time;

/// The fly camera's actions.
#[derive(Debug, Clone, Copy)]
pub struct FlyActions {
    pub move_x: ActionId,
    pub move_y: ActionId,
    pub look_x: ActionId,
    pub look_y: ActionId,
    pub aim_x: ActionId,
    pub aim_y: ActionId,
    pub rise: ActionId,
    pub sink: ActionId,
    pub fast: ActionId,
    pub grab: ActionId,
    pub pause: ActionId,
}

#[derive(Debug, Clone, Copy)]
struct FlyParams {
    speed: F32Param,
    fast: F32Param,
    sens: F32Param,
    rate: F32Param,
    fov: F32Param,
    far: F32Param,
}

/// The installed fly camera: its actions, params, bounds and whether it owns
/// the view this frame.
#[derive(Debug, Clone, Copy)]
pub struct Fly {
    pub actions: FlyActions,
    params: FlyParams,
    pub bounds: FlyBounds,
    /// It owns the view (the app's own camera is not asked for).
    pub engaged: bool,
    /// The scene's middle and radius, for the far plane.
    reach: Option<([f32; 3], f32)>,
    /// The ready line was written.
    announced: bool,
    /// The scene named its own camera: its bounds never move the start.
    own_start: bool,
}

/// What [`install`] needs.
#[derive(Debug, Clone, Copy)]
pub struct FlySetup {
    /// The params' name prefix (`kit.proc_field.fly_`): `<prefix>speed`,
    /// `fast`, `mouse_sens`, `look_rate`, `fov_y`, `far`.
    pub prefix: &'static str,
    /// The scene's own camera `(eye, look)`, when it names one; else the
    /// start waits for [`frame_scene`] (and stands at [`DEFAULT_START`]).
    pub start: Option<([f32; 3], [f32; 3])>,
    pub bounds: FlyBounds,
    /// Engaged from the first frame (a scene build), or only when the app
    /// says so ([`engage`]).
    pub engaged: bool,
}

/// The start camera when nothing better is known.
pub const DEFAULT_START: ([f32; 3], [f32; 3]) = ([0.0, 25.0, 80.0], [0.0, 0.0, 0.0]);

fn action(kit: &mut PluginContext, def: Result<ActionDef, crate::input::BindingParseError>, what: &str) -> Result<ActionId, PluginError> {
    let def = def.map_err(|e| PluginError(e.to_string()))?;
    Ok(kit.action(def.describe(what)))
}

/// The touch layout: a move stick on the left half, a look pad on the right
/// half, Up and Down on the right, pause top right.
#[cfg(feature = "touch-look")]
pub fn touch_layout() -> crate::touch::TouchLayout {
    use crate::touch::{Anchor, Button, LookPad, Stick, TouchLayout, Zone};
    TouchLayout::new()
        .stick(Stick::two_axis("move", "move_x", "move_y").dynamic(Zone::LEFT_HALF).at(Anchor::BottomLeft, 8.0, 16.0).label("Fly"))
        .look_pad(LookPad::new("look", "aim_x", "aim_y").zone(Zone::RIGHT_HALF).sensitivity(2.0))
        .button(Button::hold("up", "rise", "Up").at(Anchor::BottomRight, 4.0, 26.0))
        .button(Button::hold("down", "sink", "Down").at(Anchor::BottomRight, 4.0, 6.0))
        .pause("pause")
}

/// Install the fly camera: its actions (`move_x`, `move_y`, `look_x`,
/// `look_y`, `aim_x`, `aim_y`, `rise`, `sink`, `fast`, `grab`, `pause`), the
/// touch layout (with `touch-look`), the pointer lock, its params and its
/// two systems. Once per app.
pub fn install(kit: &mut PluginContext, setup: FlySetup) -> Result<(), PluginError> {
    let actions = FlyActions {
        move_x: action(kit, ActionDef::axis("move_x", &["keys:KeyA/KeyD", "pad:axis:0"]), "Fly left and right.")?,
        move_y: action(kit, ActionDef::axis("move_y", &["keys:KeyW/KeyS", "pad:axis:1"]), "Fly forward and back, along the view.")?,
        look_x: action(kit, ActionDef::axis("look_x", &["keys:ArrowLeft/ArrowRight", "pad:axis:2"]), "Turn left and right.")?,
        look_y: action(kit, ActionDef::axis("look_y", &["keys:ArrowUp/ArrowDown", "pad:axis:3"]), "Look up and down.")?,
        aim_x: action(kit, ActionDef::axis("aim_x", &["mouse:dx"]), "Mouse turn (with the mouse held, or the pointer lock).")?,
        aim_y: action(kit, ActionDef::axis("aim_y", &["mouse:dy"]), "Mouse look up and down.")?,
        rise: action(kit, ActionDef::button("rise", &["key:Space", "key:KeyE", "pad:button:0"]), "Fly up.")?,
        sink: action(kit, ActionDef::button("sink", &["key:ControlLeft", "key:ControlRight", "key:KeyC", "key:KeyQ", "pad:button:1"]), "Fly down.")?,
        fast: action(kit, ActionDef::button("fast", &["key:ShiftLeft", "key:ShiftRight", "pad:button:5"]), "Fly faster while held.")?,
        grab: action(kit, ActionDef::button("grab", &["mouse:0"]), "Hold to look with the mouse; a click asks for the pointer lock.")?,
        pause: action(kit, ActionDef::button("pause", &["key:Escape", "key:KeyP", "pad:button:9"]), "Pause: hold the flight (Esc first gives the mouse back).")?,
    };
    #[cfg(feature = "touch-look")]
    kit.touch_controls(touch_layout())?;
    #[cfg(feature = "pointer-lock")]
    kit.pointer_lock();
    let p = |n: &str| format!("{}{n}", setup.prefix);
    let params = FlyParams {
        speed: kit.param_f32(ParamDef::f32(&p("speed"), 14.0).range(0.5, 200.0).unit("m/s").describe("Free-fly camera: flying speed"))?,
        fast: kit.param_f32(ParamDef::f32(&p("fast"), 5.0).range(1.0, 20.0).unit("x").describe("Free-fly camera: speed multiplier while Shift is held"))?,
        sens: kit.param_f32(ParamDef::f32(&p("mouse_sens"), 0.12).range(0.01, 1.0).unit("deg/px").describe("Free-fly camera: mouse and look pad turn per pixel"))?,
        rate: kit.param_f32(ParamDef::f32(&p("look_rate"), 80.0).range(10.0, 360.0).unit("deg/s").describe("Free-fly camera: turn rate on the arrow keys"))?,
        fov: kit.param_f32(ParamDef::f32(&p("fov_y"), 50.0).range(10.0, 100.0).unit("deg").describe("Free-fly camera: the vertical field of view"))?,
        far: kit.param_f32(ParamDef::f32(&p("far"), 6000.0).range(100.0, 20000.0).unit("m").describe("Free-fly camera: how far the camera sees (at least the whole scene from where it is)"))?,
    };
    let start = setup.start.unwrap_or(DEFAULT_START);
    let mut bounds = setup.bounds;
    if !bounds.holds(start.0) {
        // A scene camera outside the bounds widens them, never moves the camera.
        let (dx, dz) = (start.0[0] - bounds.centre[0], start.0[2] - bounds.centre[2]);
        bounds.radius = bounds.radius.max((dx * dx + dz * dz).sqrt() * 1.1);
        bounds.floor = bounds.floor.min(start.0[1]);
        bounds.ceiling = bounds.ceiling.max(start.0[1] * 1.1);
    }
    kit.resource(Fly { actions, params, bounds, engaged: setup.engaged, reach: None, announced: false, own_start: setup.start.is_some() });
    kit.resource(Flyer::looking(start.0, start.1));
    kit.system(SystemDesc::new("core.fly.step", Stage::Update, fly_system));
    kit.system(SystemDesc::new("core.fly.lock", Stage::Frame, lock_system));
    Ok(())
}

/// Whether the fly camera is installed and owns the view.
pub fn engaged(world: &World) -> bool {
    world.try_res::<Fly>().is_some_and(|f| f.engaged)
}

/// Give the view to the fly camera (`true`) or back to the app's own camera.
/// Letting go releases the pointer lock.
pub fn engage(world: &mut World, on: bool) {
    let Some(mut f) = world.try_res_mut::<Fly>() else { return };
    if f.engaged == on {
        return;
    }
    f.engaged = on;
    drop(f);
    #[cfg(feature = "pointer-lock")]
    if !on && let Some(mut lock) = world.try_res_mut::<crate::pointer_lock::PointerLock>() {
        lock.release();
    }
}

/// The scene's geometry spans `lo`..`hi`: frame it (the start view, while
/// nobody has flown and the scene named no camera of its own), fit the
/// bounds round it and the start, and reach it with the far plane. Seen on
/// a picture `aspect` wide.
pub fn frame_scene(world: &mut World, lo: [f32; 3], hi: [f32; 3], aspect: f32) {
    let Some(fly) = world.try_res::<Fly>().map(|f| *f) else { return };
    let fov = world.res::<ParamRegistry>().f32(fly.params.fov);
    let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
    let r = ((hi[0] - lo[0]).powi(2) + (hi[1] - lo[1]).powi(2) + (hi[2] - lo[2]).powi(2)).sqrt() * 0.5;
    let mut flyer = *world.res::<Flyer>();
    let mut bounds = fly.bounds;
    if !fly.own_start && !flyer.moved {
        let (eye, look) = frame(lo, hi, fov, aspect);
        let paused = flyer.paused;
        flyer = Flyer::looking(eye, look);
        flyer.paused = paused;
        bounds = FlyBounds::for_scene(lo, hi, eye);
    } else {
        let wide = FlyBounds::for_scene(lo, hi, flyer.pos);
        bounds.radius = bounds.radius.max(wide.radius + {
            let (dx, dz) = (wide.centre[0] - bounds.centre[0], wide.centre[2] - bounds.centre[2]);
            (dx * dx + dz * dz).sqrt()
        });
        bounds.floor = bounds.floor.min(wide.floor);
        bounds.ceiling = bounds.ceiling.max(wide.ceiling);
    }
    *world.res_mut::<Flyer>() = flyer;
    let mut f = world.res_mut::<Fly>();
    f.bounds = bounds;
    f.reach = Some((c, r));
}

fn touch_active(world: &World) -> bool {
    #[cfg(feature = "touch")]
    {
        world.try_res::<crate::touch::TouchControls>().is_some_and(|t| t.active())
    }
    #[cfg(not(feature = "touch"))]
    {
        let _ = world;
        false
    }
}

/// Read one step's input from the actions.
pub fn read_input(world: &World, a: &FlyActions) -> FlyInput {
    #[cfg(feature = "pointer-lock")]
    let mouse_look = touch_active(world) || crate::pointer_lock::locked(world);
    #[cfg(not(feature = "pointer-lock"))]
    let mouse_look = touch_active(world);
    let i = world.res::<Input>();
    FlyInput {
        move_x: i.value(a.move_x).clamp(-1.0, 1.0),
        move_y: i.value(a.move_y).clamp(-1.0, 1.0),
        look_x: i.value(a.look_x).clamp(-1.0, 1.0),
        look_y: i.value(a.look_y).clamp(-1.0, 1.0),
        aim_x: i.value(a.aim_x),
        aim_y: i.value(a.aim_y),
        rise: i.down(a.rise),
        sink: i.down(a.sink),
        fast: i.down(a.fast),
        mouse_look: mouse_look || i.down(a.grab),
        pause: i.just_pressed(a.pause),
    }
}

/// One fixed step of flight (deterministic: the fixed step only).
pub fn fly_system(world: &mut World) {
    let Some(k) = world.try_res::<Fly>().map(|k| *k) else { return };
    if !k.engaged {
        return;
    }
    let dt = world.res::<Time>().fixed_dt;
    let input = read_input(world, &k.actions);
    let tune = {
        let r = world.res::<ParamRegistry>();
        FlyTune { speed: r.f32(k.params.speed), fast: r.f32(k.params.fast), sens: r.f32(k.params.sens), rate: r.f32(k.params.rate) }
    };
    let mut f = *world.res::<Flyer>();
    f.step(&input, &tune, dt, &k.bounds);
    *world.res_mut::<Flyer>() = f;
}

/// The pointer lock: asked for on a click in the scene, given back on pause.
/// Esc always lets go first (the page side, `web/pointer_lock.rs`).
pub fn lock_system(world: &mut World) {
    let Some(k) = world.try_res::<Fly>().map(|k| *k) else { return };
    if !k.engaged {
        return;
    }
    let clicked = world.res::<Input>().just_pressed(k.actions.grab);
    let paused = world.res::<Flyer>().paused;
    let touch = touch_active(world);
    #[cfg(not(feature = "pointer-lock"))]
    let _ = (clicked, paused, touch);
    #[cfg(feature = "pointer-lock")]
    {
        let Some(mut lock) = world.try_res_mut::<crate::pointer_lock::PointerLock>() else { return };
        let _ = lock.take_loss();
        if paused {
            if lock.wanted() {
                lock.release();
            }
        } else if clicked && !touch && !lock.wanted() && !lock.is_locked() {
            lock.request();
        }
    }
}

/// The far plane for an eye at `eye`: the tuned reach, or the whole scene
/// from there when that is further (within the renderer's range).
pub fn far_for(tuned: f32, eye: [f32; 3], reach: Option<([f32; 3], f32)>) -> f32 {
    let need = reach.map_or(0.0, |(c, r)| {
        let d = ((eye[0] - c[0]).powi(2) + (eye[1] - c[1]).powi(2) + (eye[2] - c[2]).powi(2)).sqrt();
        (d + r) * 1.2
    });
    tuned.max(need).min(100_000.0)
}

/// The fly camera's pose this frame (and its far plane, through
/// `render.camera.far` when the renderer has it), `None` when it isn't
/// installed or doesn't own the view. The first engaged frame writes the
/// ready line ([`READY_LINE`]) on the web console and the native log.
pub fn camera(world: &mut World) -> Option<CameraPose> {
    let k = world.try_res::<Fly>().map(|k| *k)?;
    if !k.engaged {
        return None;
    }
    let f = *world.try_res::<Flyer>()?;
    let (fov, far) = {
        let r = world.res::<ParamRegistry>();
        (r.f32(k.params.fov), far_for(r.f32(k.params.far), f.pos, k.reach))
    };
    {
        let mut reg = world.res_mut::<ParamRegistry>();
        if let Some(id) = reg.id("render.camera.far")
            && !matches!(reg.value(id), Some(ParamValue::F32(v)) if (v - far).abs() <= far * 0.01)
        {
            let _ = reg.set(id, ParamValue::F32(far));
        }
    }
    if !k.announced {
        world.res_mut::<Fly>().announced = true;
        #[cfg(all(target_arch = "wasm32", not(evani_headless)))]
        crate::web::console_log(false, &ready_line(&f));
    }
    #[cfg(all(target_arch = "wasm32", not(evani_headless)))]
    web_flag(&f);
    Some(f.pose(fov))
}

/// `window.__evaniFly = {mode: "free-fly", ready: true, character: false,
/// eye: [x, y, z], yaw, pitch}`, kept current every engaged frame, so a
/// headless page check sees the mode and that the camera moved.
#[cfg(all(target_arch = "wasm32", not(evani_headless)))]
fn web_flag(f: &Flyer) {
    use wasm_bindgen::JsValue;
    let Some(w) = web_sys::window() else { return };
    let o = js_sys::Object::new();
    let set = |k: &str, v: JsValue| {
        let _ = js_sys::Reflect::set(&o, &JsValue::from_str(k), &v);
    };
    set("mode", JsValue::from_str("free-fly"));
    set("ready", JsValue::TRUE);
    set("character", JsValue::FALSE);
    let eye = js_sys::Array::new();
    for v in f.pos {
        eye.push(&JsValue::from_f64(f64::from(v)));
    }
    set("eye", eye.into());
    set("yaw", JsValue::from_f64(f64::from(f.yaw)));
    set("pitch", JsValue::from_f64(f64::from(f.pitch)));
    set("paused", JsValue::from_bool(f.paused));
    let _ = js_sys::Reflect::set(&w, &JsValue::from_str("__evaniFly"), &o);
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::App;
    use crate::input::{KeyCode, RawEvent};
    use crate::plugin::KitPlugin;

    /// A kit that shows a scene (a 12 x 9 x 10 m house on the ground) and
    /// nothing else: the fly camera owns the view, framed on its bounds.
    struct SceneKit;

    impl KitPlugin for SceneKit {
        fn name(&self) -> &'static str {
            "scene_test"
        }
        fn build(&self, kit: &mut PluginContext) -> Result<(), PluginError> {
            install(kit, FlySetup { prefix: "kit.scene_test.fly_", start: None, bounds: FlyBounds::OPEN, engaged: true })?;
            kit.system(SystemDesc::new("scene_test.frame", Stage::Frame, |w: &mut World| frame_scene(w, HOUSE.0, HOUSE.1, 16.0 / 9.0)));
            Ok(())
        }
        fn free_roam(&self) -> bool {
            true
        }
    }

    const HOUSE: ([f32; 3], [f32; 3]) = ([-6.0, 0.0, -5.0], [6.0, 9.0, 5.0]);
    const DT: f64 = 1000.0 / 60.0;

    fn key(app: &mut App, code: &str, down: bool) {
        let Some(code) = KeyCode::new(code) else { panic!("{code}") };
        app.world.res_mut::<Input>().handle(&RawEvent::Key { code, down });
    }

    fn pose(app: &mut App) -> CameraPose {
        let Some(p) = camera(&mut app.world) else { panic!("the fly camera doesn't own the view") };
        p
    }

    /// The automated proof (docs/SCENES.md "Free-fly"): a scene loads in the
    /// headless runtime straight into free-fly, framed from outside it, and
    /// synthetic WASD, Space, Ctrl and mouse input (never a real device) move
    /// and turn the camera; Esc pauses it; a studio camera takes the view back.
    #[test]
    fn a_scene_loads_into_free_fly_and_synthetic_wasd_and_mouse_move_the_camera() {
        let mut app = App::new("fly-test").with_kit(SceneKit);
        app.start();
        app.run_headless(3, DT);
        assert!(engaged(&app.world), "the scene opens in free-fly");
        let start = pose(&mut app);
        assert!((0..3).any(|i| start.eye[i] < HOUSE.0[i] || start.eye[i] > HOUSE.1[i]), "the start {:?} is outside the house", start.eye);
        assert!(app.world.res::<Fly>().bounds.holds(start.eye), "and inside the fly bounds");
        assert!(ready_line(&app.world.res::<Flyer>()).contains("\"mode\":\"free-fly\",\"ready\":true,\"character\":false"));

        // W for half a second: forward along the view, towards the house.
        key(&mut app, "KeyW", true);
        app.run_headless(30, DT);
        key(&mut app, "KeyW", false);
        app.run_headless(1, DT);
        let w = pose(&mut app);
        let to = |p: [f32; 3]| ((p[0]).powi(2) + (p[1] - 4.5).powi(2) + p[2].powi(2)).sqrt();
        assert!(to(w.eye) < to(start.eye) - 5.0, "W flew towards the scene: {:?} -> {:?}", start.eye, w.eye);
        // D strafes, Space rises, Ctrl sinks.
        key(&mut app, "KeyD", true);
        app.run_headless(20, DT);
        key(&mut app, "KeyD", false);
        let d = pose(&mut app);
        assert!(((d.eye[0] - w.eye[0]).powi(2) + (d.eye[2] - w.eye[2]).powi(2)).sqrt() > 2.0 && (d.eye[1] - w.eye[1]).abs() < 1e-3, "D strafed level: {:?} -> {:?}", w.eye, d.eye);
        key(&mut app, "Space", true);
        app.run_headless(20, DT);
        key(&mut app, "Space", false);
        let up = pose(&mut app);
        assert!(up.eye[1] > d.eye[1] + 2.0, "Space rose");
        key(&mut app, "ControlLeft", true);
        app.run_headless(10, DT);
        key(&mut app, "ControlLeft", false);
        assert!(pose(&mut app).eye[1] < up.eye[1] - 1.0, "Ctrl sank");

        // The mouse turns the view while its button is held (the pointer
        // lock's grant is the page's; held is the same look).
        let before = *app.world.res::<Flyer>();
        app.world.res_mut::<Input>().handle(&RawEvent::MouseButton { button: 0, down: true });
        app.world.res_mut::<Input>().handle(&RawEvent::MouseMove { x: 400.0, y: 300.0, dx: 60.0, dy: -20.0 });
        app.run_headless(1, DT);
        app.world.res_mut::<Input>().handle(&RawEvent::MouseButton { button: 0, down: false });
        app.run_headless(1, DT);
        let after = *app.world.res::<Flyer>();
        assert!((after.yaw - before.yaw).abs() > 1.0 && (after.pitch - before.pitch).abs() > 0.5, "the mouse turned it: {before:?} -> {after:?}");

        // Esc pauses (after the page has let go of the mouse): nothing moves.
        key(&mut app, "Escape", true);
        app.run_headless(1, DT);
        key(&mut app, "Escape", false);
        assert!(app.world.res::<Flyer>().paused, "Esc paused");
        let held = pose(&mut app).eye;
        key(&mut app, "KeyW", true);
        app.run_headless(10, DT);
        key(&mut app, "KeyW", false);
        assert_eq!(pose(&mut app).eye, held, "paused: W does nothing");

        // A studio camera takes the view back; giving it back resumes.
        engage(&mut app.world, false);
        assert!(camera(&mut app.world).is_none());
        engage(&mut app.world, true);
        assert!(camera(&mut app.world).is_some());
    }
}
