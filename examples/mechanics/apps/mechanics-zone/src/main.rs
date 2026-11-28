//! Evani.commons mechanics zone (dev only, never a game): the starter
//! mechanic its build lists, on the grey zone (docs/MECHANICS.md).
//!
//! * Browser: the game, played by hand. Setting `kit.mechanics.autoplay` to 1
//!   (`window.__engine.paramSet`) plays the starter's own script; the run's
//!   numbers are kept on `window.__mechanics` as JSON text (the headless
//!   viewport run, tools/mechanics/mech-run.mjs, reads them).
//! * Native (`cargo run -p evani-mechanics-zone --features
//!   evani-mechanics/<id>`): plays the script headless and ends with one
//!   `evani-load {json}` line (what was compiled, the run's numbers and the
//!   errors logged) for `cargo xtask commons load`.

use evani_core::App;
use evani_mechanics::MechanicsKit;
use evani_render::RenderModule;

pub fn build_app() -> App {
    #[allow(unused_mut)]
    let mut app = App::new("mechanics-zone").with_module(RenderModule::new());
    // Dev only: the live control API.
    #[cfg(feature = "live")]
    {
        app = app.with_module(evani_live::LiveModule::new());
    }
    app.with_kit(MechanicsKit::default()).with_look(evani_look_basic::BasicLook)
}

/// Keep the run's numbers where a page can read them.
#[cfg(target_arch = "wasm32")]
fn publish(world: &mut evani_core::ecs::World) {
    use wasm_bindgen::JsValue;
    let Some(t) = world.try_res::<evani_mechanics::telemetry::Telemetry>() else { return };
    // Twice a second while it changes, and once more when the script ends.
    if !(t.ticks % 30 == 0 || t.done) {
        return;
    }
    if let Some(w) = web_sys::window() {
        let _ = js_sys::Reflect::set(&w, &JsValue::from_str("__mechanics"), &JsValue::from_str(&t.json()));
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    let app = build_app().with_system(evani_core::ecs::SystemDesc::new("mechanics_zone.publish", evani_core::ecs::Stage::Frame, publish));
    evani_core::web::run(app);
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    use evani_core::params::{ParamRegistry, ParamValue};
    let mut app = build_app();
    app.start();
    let _ = app.world.res_mut::<ParamRegistry>().set_by_name("kit.mechanics.autoplay", ParamValue::F32(1.0));
    for _ in 0..6000 {
        app.run_headless(1, 1000.0 / 60.0);
        if app.world.try_res::<evani_mechanics::telemetry::Telemetry>().is_none_or(|t| t.done) {
            break;
        }
    }
    println!("{}", app.world.res::<evani_core::overlay::Overlay>().text());
    let q = |v: &[String]| v.iter().map(|s| format!("\"{}\"", s.replace(['"', '\\'], ""))).collect::<Vec<_>>().join(",");
    let compiled: Vec<String> = evani_mechanics::compiled().into_iter().map(String::from).collect();
    let errors: Vec<String> = app.world.res::<evani_core::overlay::ErrorLog>().entries().filter(|e| e.severity == evani_core::overlay::Severity::Error).map(|e| e.message.clone()).collect();
    let run = evani_mechanics::telemetry_json(&app.world).unwrap_or_else(|| "null".into());
    println!("evani-load {{\"compiled\":[{}],\"run\":{run},\"errors\":[{}]}}", q(&compiled), q(&errors));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_zone_app_builds_with_the_starter_its_features_list() {
        let mut app = build_app();
        app.run_headless(5, 1000.0 / 60.0);
        let errors = app.world.res::<evani_core::overlay::ErrorLog>().error_count();
        // With no starter feature the kit says so; with one it runs clean.
        assert_eq!(errors == 0, !evani_mechanics::compiled().is_empty());
    }
}
