//! Free-fly carried onto a round's own engine (docs/SCENES.md "A fly site is
//! its round's own build"). Written into the render app of a scratch build by
//! `cargo xtask commons fly` (commons_fly_round.rs); never part of the engine.
//!
//! The round's scene module keeps drawing exactly as at its commit, setting
//! its own view-0 camera every frame. This module runs last in the frame:
//! until the first fly input it leaves that camera untouched (so the start
//! frame is the round's picture) and keeps the engine's free-fly camera
//! (evani-core `fly`, carried onto the commit beside it) standing on it; from
//! the first input on, the fly camera owns the view, with the scene's own
//! field of view and far plane. It also sets the round's start params, hides
//! the stats overlay and writes `evani-fly-start {...}` (the view-0 pose) on
//! the console whenever that pose changes before anyone flies.
//!
//! The start hold (on unless the page address says `hold=0`, docs/SCENES.md
//! "The start hold"): until the first frame is shown, the start frame is the
//! same on any PC load. The tier is pinned to the round's (the first-run
//! warm-up, which picks by measured speed, stops: a busy PC picked medium),
//! adaptive quality is paused (no render-scale cut), and the sim clock the
//! scene and the engine's modules draw by (`Time::render_seconds`) stands at
//! the round's capture time. It lets go on the first fly input, or
//! [`RELEASE_AFTER_READY_MS`] after the engine says the picture is final
//! (`window.__engine.readyState().ready`); then the clock runs on from the
//! held time, adaptive quality is back as the scene left it, and a tier the
//! visitor had saved is put back.

use evani_core::App;
use evani_core::camera::CameraPose;
use evani_core::ecs::{Stage, SystemDesc, World};
use evani_core::fly::{self, FlyBounds, FlySetup, Flyer};
use evani_core::params::{ParamRegistry, ParamValue};
use evani_core::tiers::Tiers;
use evani_core::time::Time;
use evani_render::RenderWorld;

/// The params the round's picture was shot with (`commons fly` writes them).
const START_PARAMS: &[(&str, f32)] = &[/*EVANI_FLY_START_PARAMS*/];
/// The round picture's tier and capture time (`commons fly` writes them).
const HOLD_TIER: &str = /*EVANI_FLY_HOLD_TIER*/"high";
const HOLD_SECONDS: f64 = /*EVANI_FLY_HOLD_SECONDS*/8.0;
/// The page address switch: `hold=0` (or `off`) starts as before the hold.
pub const HOLD_SWITCH: &str = "hold";
/// How long after the engine's ready answer the hold still stands, so a
/// picture taken on that answer is of the held frame.
pub const RELEASE_AFTER_READY_MS: f64 = 10_000.0;
/// Drawn frames before letting go when the build has no ready answer.
const RELEASE_FRAMES_UNREADY: u32 = 600;
/// The console line of the hold (engaged, then let go).
pub const HOLD_LINE: &str = "evani-fly-hold";

/// The console line with the view-0 pose (read by scene-fly-check.mjs).
pub const START_LINE: &str = "evani-fly-start";

#[derive(Debug, Clone, Default)]
struct Carry {
    frame: u32,
    start: Option<CameraPose>,
    said: Option<CameraPose>,
    announced: bool,
    hold: Hold,
}

/// The start hold's state.
#[derive(Debug, Clone, Default)]
struct Hold {
    /// Holding now (from the first frame until it lets go).
    on: bool,
    /// Switched off by the page address, or already let go.
    done: bool,
    /// The visitor's saved tier, put back when the hold lets go.
    saved_tier: Option<String>,
    /// `aq.enabled` as the scene left it on the first frame.
    aq: Option<bool>,
    /// When the engine first said ready (ms, wall clock).
    ready_at: Option<f64>,
    /// Sim seconds added after letting go, so the clock runs on from the held time.
    offset: Option<f64>,
    released_by: &'static str,
}

/// The app with the fly camera carried onto it.
pub fn carry(mut app: App) -> App {
    {
        let mut kit = app.context("kit.proc_field");
        if let Err(e) = fly::install(&mut kit, FlySetup { prefix: "kit.proc_field.fly_", start: None, bounds: FlyBounds::OPEN, engaged: true }) {
            say(true, &format!("evani-fly: the free-fly camera could not be installed: {e}"));
        }
        kit.resource(Carry { hold: Hold { done: !hold_switch_on(&address()), ..Hold::default() }, ..Carry::default() });
        kit.system(SystemDesc::new("fly_carry.clock", Stage::Frame, clock_system).order(i32::MIN));
        kit.system(SystemDesc::new("fly_carry.camera", Stage::Frame, carry_system).order(i32::MAX));
    }
    app
}

fn say(error: bool, line: &str) {
    #[cfg(all(target_arch = "wasm32", not(evani_headless)))]
    evani_core::web::console_log(error, line);
    #[cfg(not(all(target_arch = "wasm32", not(evani_headless))))]
    if error {
        eprintln!("{line}");
    } else {
        println!("{line}");
    }
}

fn start_line(p: &CameraPose) -> String {
    let v = |a: [f32; 3]| format!("[{},{},{}]", a[0], a[1], a[2]);
    format!("{START_LINE} {{\"position\":{},\"target\":{},\"up\":{},\"fov_y_deg\":{}}}", v(p.eye), v(p.target), v(p.up), p.fov_y_deg)
}

/// Is the start hold switched on by the page address (its query and hash)?
/// Only `hold=0`, `off`, `false` or `no` switches it off.
pub fn hold_switch_on(address: &str) -> bool {
    !address
        .split(['?', '#', '&'])
        .any(|kv| kv.split_once('=').is_some_and(|(k, v)| k == HOLD_SWITCH && matches!(v, "0" | "off" | "false" | "no")))
}

/// The page address's query and hash (empty natively).
#[cfg(all(target_arch = "wasm32", not(evani_headless)))]
fn address() -> String {
    use wasm_bindgen::JsValue;
    use web_sys::js_sys::{Reflect, global};
    let loc = Reflect::get(&global(), &JsValue::from_str("location")).unwrap_or(JsValue::UNDEFINED);
    let part = |k: &str| Reflect::get(&loc, &JsValue::from_str(k)).ok().and_then(|v| v.as_string()).unwrap_or_default();
    format!("{}{}", part("search"), part("hash"))
}

#[cfg(not(all(target_arch = "wasm32", not(evani_headless))))]
fn address() -> String {
    String::new()
}

/// `window.__engine.readyState().ready`; `None` when the build has no ready answer.
#[cfg(all(target_arch = "wasm32", not(evani_headless)))]
fn engine_ready() -> Option<bool> {
    use wasm_bindgen::{JsCast, JsValue};
    use web_sys::js_sys::{Function, Reflect, global};
    let engine = Reflect::get(&global(), &JsValue::from_str("__engine")).ok()?;
    let f = Reflect::get(&engine, &JsValue::from_str("readyState")).ok()?.dyn_into::<Function>().ok()?;
    let s = f.call0(&engine).ok()?;
    Some(Reflect::get(&s, &JsValue::from_str("ready")).ok()?.as_bool().unwrap_or(false))
}

#[cfg(not(all(target_arch = "wasm32", not(evani_headless))))]
fn engine_ready() -> Option<bool> {
    None
}

/// First in the frame: while the hold stands, the sim clock reads the
/// round's capture time; after it, the clock runs on from there.
fn clock_system(world: &mut World) {
    let (on, offset) = match world.try_res::<Carry>() {
        Some(c) => (c.hold.on || (!c.hold.done && c.frame == 0), c.hold.offset),
        None => return,
    };
    let mut t = world.res_mut::<Time>();
    if on {
        t.sim_seconds = HOLD_SECONDS;
        t.alpha = 0.0;
    } else if let Some(o) = offset {
        t.sim_seconds = t.tick as f64 * f64::from(t.fixed_dt) + o;
    }
}

/// Last in the frame: pin the tier and pause adaptive quality while the hold
/// stands; let go on the first fly input or after the engine's ready answer.
fn hold_step(world: &mut World, c: &mut Carry, moved: bool) {
    if c.hold.done {
        return;
    }
    if !c.hold.on {
        c.hold.on = true;
        c.hold.saved_tier = world
            .try_res::<evani_core::save::SaveData>()
            .and_then(|s| s.load_raw(evani_core::quality::SAVED_TIER_KEY).ok().flatten());
        let reg = world.res::<ParamRegistry>();
        c.hold.aq = reg.id("aq.enabled").and_then(|id| reg.value(id)).and_then(|v| if let ParamValue::Bool(b) = v { Some(b) } else { None });
        drop(reg);
        say(false, &format!("{HOLD_LINE} {{\"held\":true,\"tier\":\"{HOLD_TIER}\",\"time_s\":{HOLD_SECONDS}}}"));
    }
    let release = if moved {
        Some("input")
    } else {
        match engine_ready() {
            Some(true) => {
                let now = evani_core::time::now_ms();
                let at = *c.hold.ready_at.get_or_insert(now);
                (now - at >= RELEASE_AFTER_READY_MS).then_some("ready")
            }
            Some(false) => None,
            None => (c.frame >= RELEASE_FRAMES_UNREADY).then_some("frames"),
        }
    };
    if let Some(by) = release {
        let ticked = {
            let t = world.res::<Time>();
            t.tick as f64 * f64::from(t.fixed_dt)
        };
        let h = &mut c.hold;
        h.on = false;
        h.done = true;
        h.released_by = by;
        h.offset = Some(HOLD_SECONDS - ticked);
        if let Some(aq) = h.aq {
            let _ = world.res_mut::<ParamRegistry>().set_by_name("aq.enabled", ParamValue::Bool(aq));
        }
        if let Some(id) = h.saved_tier.as_deref().filter(|id| *id != HOLD_TIER) {
            world.res_mut::<Tiers>().set_active(id);
        }
        say(false, &format!("{HOLD_LINE} {{\"held\":false,\"by\":\"{by}\"}}"));
        return;
    }
    if world.res::<Tiers>().active().id != HOLD_TIER {
        world.res_mut::<Tiers>().set_active(HOLD_TIER);
    }
    // Set only when it differs: a param change restarts the engine's ready count.
    let mut reg = world.res_mut::<ParamRegistry>();
    if let Some(id) = reg.id("aq.enabled")
        && !matches!(reg.value(id), Some(ParamValue::Bool(false)))
    {
        let _ = reg.set(id, ParamValue::Bool(false));
    }
}

fn carry_system(world: &mut World) {
    let Some(mut c) = world.try_res::<Carry>().map(|c| c.clone()) else { return };
    c.frame += 1;
    if c.frame <= 3 {
        let mut reg = world.res_mut::<ParamRegistry>();
        for (name, v) in START_PARAMS {
            if let Some(id) = reg.id(name) {
                let _ = reg.set(id, ParamValue::F32(*v));
            }
        }
    }
    if c.frame == 1
        && let Some(mut o) = world.try_res_mut::<evani_core::overlay::Overlay>()
    {
        o.enabled = false;
    }
    let scene = world.res::<RenderWorld>().camera;
    let mut flyer = *world.res::<Flyer>();
    if !flyer.moved {
        // Stand on the scene's own camera; the view stays the scene's.
        let paused = flyer.paused;
        flyer = Flyer::looking(scene.eye, scene.target);
        flyer.paused = paused;
        *world.res_mut::<Flyer>() = flyer;
        if let Some(mut f) = world.try_res_mut::<fly::Fly>() {
            let b = &mut f.bounds;
            let (dx, dz) = (scene.eye[0] - b.centre[0], scene.eye[2] - b.centre[2]);
            b.radius = b.radius.max((dx * dx + dz * dz).sqrt() * 1.1);
            b.floor = b.floor.min(scene.eye[1]);
            b.ceiling = b.ceiling.max(scene.eye[1] * 1.1);
        }
        c.start = Some(scene);
        if c.said != Some(scene) {
            say(false, &start_line(&scene));
            c.said = Some(scene);
        }
    } else if let Some(s) = c.start {
        world.res_mut::<RenderWorld>().camera = flyer.pose(s.fov_y_deg);
    }
    // The engine's ready line once and the page's flag every frame (as
    // `fly::camera` writes them; not called itself, since it would set the
    // far plane: the scene keeps its own).
    if !c.announced {
        c.announced = true;
        say(false, &fly::ready_line(&flyer));
    }
    hold_step(world, &mut c, flyer.moved);
    flag(&flyer, &c.hold);
    *world.res_mut::<Carry>() = c;
}

/// `window.__evaniFly = {mode: "free-fly", ready: true, character: false,
/// eye, yaw, pitch, paused, hold: {held, tier, time_s, by}}` (core fly's page
/// flag, with the start hold's state).
#[cfg(all(target_arch = "wasm32", not(evani_headless)))]
fn flag(f: &Flyer, h: &Hold) {
    use wasm_bindgen::JsValue;
    use web_sys::js_sys;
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
    let hold = js_sys::Object::new();
    for (k, v) in [
        ("held", JsValue::from_bool(h.on)),
        ("tier", JsValue::from_str(HOLD_TIER)),
        ("time_s", JsValue::from_f64(HOLD_SECONDS)),
        ("by", if h.released_by.is_empty() { JsValue::NULL } else { JsValue::from_str(h.released_by) }),
    ] {
        let _ = js_sys::Reflect::set(&hold, &JsValue::from_str(k), &v);
    }
    set("hold", hold.into());
    let _ = js_sys::Reflect::set(&js_sys::global(), &JsValue::from_str("__evaniFly"), &o);
}

#[cfg(not(all(target_arch = "wasm32", not(evani_headless))))]
fn flag(_: &Flyer, _: &Hold) {}
