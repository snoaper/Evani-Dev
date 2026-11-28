//! Evani.Dev __ID__: a game started from the `__MECHANIC__` starter mechanic
//! (__MECHANIC_NAME__; docs/MECHANICS.md). Which engine modules exist is
//! decided at build time by evani.toml (through Cargo features, see
//! Cargo.toml); this file only adds what was compiled in.
//!
//! * Browser (`cargo xtask build __ID__`): the rAF runner.
//! * Native (`cargo run -p evani-__ID__`): a headless run that prints the
//!   overlay, so the wiring can be checked without a browser.

use evani_core::App;
use evani_kit___SNAKE__::__CAMEL__KitPlugin;
use evani_render::RenderModule;

/// Build the game with every module this build was compiled with.
pub fn build_app() -> App {
    #[allow(unused_mut)]
    let mut app = App::new("__ID__").with_module(RenderModule::new());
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
    // Dev only: the live control API.
    #[cfg(feature = "live")]
    {
        app = app.with_module(evani_live::LiveModule::new());
    }
    app.with_kit(__CAMEL__KitPlugin).with_look(__LOOK_EXPR__)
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
mod tests {
    use super::*;
    use evani_core::params::ParamRegistry;
    use evani_core::plugin::BuildInfo;

    #[test]
    fn modules_match_features() {
        let mut app = build_app();
        app.run_headless(5, 1000.0 / 60.0);
        assert_eq!(app.world.res::<evani_core::overlay::ErrorLog>().error_count(), 0);
        let info = app.world.res::<BuildInfo>();
        let has = |l: &str| info.modules.iter().any(|(_, label)| *label == l);
        assert!(has("render"));
        assert_eq!(has("fx"), cfg!(feature = "fx"));
        assert_eq!(has("net"), cfg!(feature = "net"));
        assert_eq!(has("live"), cfg!(feature = "live"));
        assert_eq!(info.kit.as_deref(), Some("evani-kit-__ID__"));
        drop(info);
        // The starter's parameters are this game's own.
        let reg = app.world.res::<ParamRegistry>();
        assert!(reg.id("kit.__SNAKE__.autoplay").is_some());
    }
}
