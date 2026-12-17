//! Browser entry point for the Morrow Mist pilot.
#[cfg(target_arch = "wasm32")]
mod hud;

use evani_core::App;
use evani_kit_silhouette_isles::SilhouetteIslesKitPlugin;
use evani_look_silhouette_atmosphere::SilhouetteAtmosphereLook;
use evani_render::RenderModule;

pub fn build_app() -> App {
    build_app_with_seed(None)
}

/// Native and browser runs share the complete scene installation path.
pub fn build_app_with_seed(seed: Option<u32>) -> App {
    let mut app = App::new("silhouette-isles").with_module(RenderModule::new());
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
        .with_look(SilhouetteAtmosphereLook)
        .with_kit(SilhouetteIslesKitPlugin);
    #[cfg(feature = "surface")]
    evani_look_silhouette_atmosphere::surface_at(&mut app, |world| {
        let [x, z] = world
            .res::<evani_kit_silhouette_isles::gallery::Region>()
            .origin();
        [-(x as f32), -(z as f32)]
    });
    if let Err(message) = evani_kit_silhouette_isles::configure_seeded(
        &mut app,
        include_str!("../world.json"),
        "WK22",
        seed,
    ) {
        app.world
            .res_mut::<evani_core::overlay::ErrorLog>()
            .error(message);
        return app;
    }
    evani_kit_silhouette_isles::gallery::install_with::<SilhouetteAtmosphereLook>(
        &mut app,
        evani_look_silhouette_atmosphere::roadside,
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
use evani_kit_silhouette_isles::Player as AuditPlayer;
#[cfg(test)]
#[path = "../../../tools/engram/mesh_audit.rs"]
mod mesh_audit;

#[cfg(test)]
#[path = "../../../kits/evani-kit-bright-toon-isles/tests/support/assembled.rs"]
mod assembled;

#[cfg(test)]
use evani_kit_silhouette_isles::gallery::Region as AuditRegion;
#[cfg(test)]
#[path = "../../../kits/evani-kit-bright-toon-isles/tests/support/frontier.rs"]
mod frontier;
