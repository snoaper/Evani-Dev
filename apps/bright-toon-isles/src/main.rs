//! Browser entry point for the Bright Toon Islets pilot.
#[cfg(target_arch = "wasm32")]
mod hud;
mod scene;

use evani_core::App;
use evani_kit_bright_toon_isles::BrightToonIslesKitPlugin;
use evani_look_bright_toon::BrightToonLook;
use evani_render::RenderModule;

pub fn build_app() -> App {
    build_app_with_seed(None)
}

/// Native and browser runs share the complete scene installation path.
pub fn build_app_with_seed(seed: Option<u32>) -> App {
    let mut app = App::new("bright-toon-isles").with_module(RenderModule::new());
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
        .with_look(BrightToonLook)
        .with_kit(BrightToonIslesKitPlugin);
    #[cfg(any(feature = "bright-toon-textures", feature = "bright-toon-layering"))]
    {
        let controls = evani_look_bright_toon::surface::SurfaceControls {
            #[cfg(feature = "bright-toon-textures")]
            sky: Some(evani_look_bright_toon::surface::PaintedSky::default()),
            ..Default::default()
        };
        #[cfg(feature = "bright-toon-layering")]
        let controls = evani_look_bright_toon::surface::SurfaceControls {
            layering: evani_look_bright_toon::surface::Layering {
                paving_edge: Some(evani_look_bright_toon::surface::PavingEdge {
                    origin: [14.75, 24.7],
                    heading: std::f32::consts::PI,
                    width: 0.94,
                }),
                ..controls.layering
            },
            ..controls
        };
        let mut target = app
            .world
            .res_mut::<evani_render::kit_material::KitMaterial>();
        if let Err(error) = controls.install(&mut target) {
            app.world
                .res_mut::<evani_core::overlay::ErrorLog>()
                .error(error.to_string());
        }
    }
    if app
        .world
        .try_res::<evani_kit_bright_toon_isles::Layout>()
        .is_some()
    {
        if let Err(message) = evani_kit_bright_toon_isles::configure_seeded(
            &mut app,
            include_str!("../world.json"),
            "WK01",
            seed,
        ) {
            app.world
                .res_mut::<evani_core::overlay::ErrorLog>()
                .error(message);
            return app;
        }
        scene::install(&mut app);
        #[cfg(target_arch = "wasm32")]
        hud::install(&mut app);
    }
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
use evani_kit_bright_toon_isles::Player as AuditPlayer;
#[cfg(test)]
#[path = "../../../tools/engram/mesh_audit.rs"]
mod mesh_audit;

#[cfg(test)]
#[path = "../../../kits/evani-kit-bright-toon-isles/tests/support/assembled.rs"]
mod assembled;

#[cfg(test)]
use evani_kit_bright_toon_isles::frontier::Region as AuditRegion;
#[cfg(test)]
#[path = "../../../kits/evani-kit-bright-toon-isles/tests/support/frontier.rs"]
mod frontier;
