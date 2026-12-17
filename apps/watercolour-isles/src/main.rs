//! Browser entry point for the Apricot Coast pilot.
#[cfg(target_arch = "wasm32")]
mod hud;

use evani_core::App;
use evani_kit_watercolour_isles::WatercolourIslesKitPlugin;
use evani_look_watercolour::WatercolourLook;
use evani_render::RenderModule;

pub fn build_app() -> App {
    build_app_with_seed(None)
}

/// Native and browser runs share the complete scene installation path.
pub fn build_app_with_seed(seed: Option<u32>) -> App {
    let mut app = App::new("watercolour-isles").with_module(RenderModule::new());
    #[cfg(feature = "fx")]
    {
        app = app.with_module(evani_fx::FxModule::compiled());
    }
    #[cfg(feature = "physics-simple")]
    {
        app = app.with_module(evani_physics::PhysicsModule::new());
    }
    #[cfg(feature = "live")]
    {
        app = app.with_module(evani_live::LiveModule::new());
    }
    app = app
        .with_look(WatercolourLook)
        .with_kit(WatercolourIslesKitPlugin);
    #[cfg(feature = "surface")]
    evani_look_watercolour::surface(&mut app);
    if let Err(message) = evani_kit_watercolour_isles::configure_seeded(
        &mut app,
        include_str!("../world.json"),
        "WK14",
        seed,
    ) {
        app.world
            .res_mut::<evani_core::overlay::ErrorLog>()
            .error(message);
        return app;
    }
    evani_kit_watercolour_isles::gallery::install_with::<WatercolourLook>(
        &mut app,
        evani_look_watercolour::roadside,
    );
    #[cfg(target_arch = "wasm32")]
    hud::install(&mut app);
    app
}

#[cfg(target_arch = "wasm32")]
fn main() {
    evani_core::web::run(build_app());
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let mut app = build_app();
    app.run_headless(60, 1000.0 / 60.0);
    println!("{}", app.world.res::<evani_core::overlay::Overlay>().text());
}

#[cfg(test)]
use evani_kit_watercolour_isles::Player as AuditPlayer;
#[cfg(test)]
#[path = "../../../tools/engram/mesh_audit.rs"]
mod mesh_audit;

#[cfg(test)]
#[path = "../../../kits/evani-kit-bright-toon-isles/tests/support/assembled.rs"]
mod assembled;

#[cfg(test)]
use evani_kit_watercolour_isles::gallery::Region as AuditRegion;
#[cfg(test)]
#[path = "../../../kits/evani-kit-bright-toon-isles/tests/support/frontier.rs"]
mod frontier;
