//! A test fixture, not a game (evani.toml): the example kit in the `pixelhd`
//! look. It keeps the HD pixel-art look covered by an engine game, so the
//! material library test still proves that look builds with every library
//! line (tools/evani-guide/tests/material_library.rs).
//!
//! * Browser (`cargo xtask live --game pixelhd-fixture`): the rAF runner.
//! * Native (`cargo run -p evani-pixelhd-fixture`): a headless run of 60 frames.

use evani_core::App;
use evani_kit_example::ExampleKitPlugin;
use evani_look_pixelhd::PixelHdLook;
use evani_render::RenderModule;

/// Build the fixture with every module this build was compiled with.
pub fn build_app() -> App {
    // Render first: fx adds its passes to the render graph render inserts.
    #[allow(unused_mut)]
    let mut app = App::new("pixelhd-fixture").with_module(RenderModule::new());
    #[cfg(feature = "fx")]
    {
        app = app.with_module(evani_fx::FxModule::compiled());
    }
    #[cfg(any(feature = "physics-simple", feature = "physics-rigid"))]
    {
        app = app.with_module(evani_physics::PhysicsModule::new());
    }
    #[cfg(feature = "net")]
    {
        app = app.with_module(evani_net::NetModule::new());
    }
    #[cfg(feature = "xr")]
    {
        app = app.with_module(evani_xr::XrModule::new());
    }
    #[cfg(feature = "live")]
    {
        app = app.with_module(evani_live::LiveModule::new());
    }
    app.with_kit(ExampleKitPlugin).with_look(PixelHdLook)
}

#[cfg(target_arch = "wasm32")]
fn main() {
    evani_core::web::run(build_app());
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let mut app = build_app();
    app.run_headless(60, 1000.0 / 60.0);
}

#[cfg(test)]
mod tests {
    use evani_core::plugin::BuildInfo;

    #[test]
    fn builds_with_the_pixelhd_look() {
        let mut app = super::build_app();
        app.run_headless(5, 1000.0 / 60.0);
        let info = app.world.res::<BuildInfo>();
        assert_eq!(info.kit.as_deref(), Some("evani-kit-example"));
        assert_eq!(info.look.as_deref(), Some("evani-look-pixelhd"));
    }
}
