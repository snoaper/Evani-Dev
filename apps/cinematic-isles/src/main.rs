//! Valdora • the WK24 look, one live world and four repeatable play moments.
#[cfg(feature = "sculpt")]
mod countryside;
#[cfg(target_arch = "wasm32")]
mod hud;
#[cfg(all(feature = "sculpt", feature = "physics-simple"))]
mod road;
mod scene;
#[cfg(feature = "sculpt")]
mod turf;
use evani_core::{App, overlay::ErrorLog};
use evani_kit_cinematic_isles::{CinematicIslesKitPlugin, Layout};
use evani_look_cinematic_realism::{
    CinematicRealismLook,
    daylight::{self, Daylight},
};
use evani_render::RenderModule;

fn configure(app: &mut App) -> Result<(), String> {
    evani_kit_cinematic_isles::configure_region(
        app,
        include_str!("../world.json"),
        cfg!(feature = "sculpt"),
    )?;
    let light = app.world.res::<Layout>().world.lighting;
    #[cfg(feature = "surface")]
    if evani_world_engram::attribute("data-evani-quality").as_deref() != Some("auto") {
        daylight::full_resolution(app)?;
    }
    daylight::apply(
        app,
        Daylight {
            exposure: light.exposure,
            haze: light.haze,
            sun: light.sun,
            warmth: light.warmth,
        },
    )?;
    #[cfg(feature = "surface")]
    evani_look_cinematic_realism::surface::install(app)?;
    #[cfg(feature = "surface")]
    evani_look_cinematic_realism::shutter::install(app).map_err(|e| e.to_string())?;
    #[cfg(all(feature = "surface", feature = "sculpt"))]
    {
        use evani_world_engram::{
            channel::Channel,
            uplands::{BRIDGE, WATER, river},
        };
        let layout = app.world.res::<Layout>();
        let bank = layout.country.as_ref().ok_or("missing river datum")?;
        let survey = Channel {
            level: WATER + 16.,
            start: -224.,
            end: -59.,
            spacing: 0.25,
            margin: 1.,
        }
        .survey(|z| river(-z), |x, z| bank.height(x, -z) + 16.)?;
        drop(layout);
        evani_look_cinematic_realism::river::install(
            app,
            &survey,
            &[
                [3.06, -BRIDGE, 0.34, 0.82],
                [6.4, -BRIDGE, 0.23, 0.88],
                [9.6, -BRIDGE, 0.23, 0.88],
                [12.94, -BRIDGE, 0.34, 0.82],
            ],
        )?;
    }
    scene::install(app)?;
    #[cfg(target_arch = "wasm32")]
    hud::install(app);
    Ok(())
}

pub fn build_app() -> App {
    #[allow(unused_mut)]
    let mut app = App::new("cinematic-isles").with_module(RenderModule::new());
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
        .with_look(CinematicRealismLook)
        .with_kit(CinematicIslesKitPlugin);
    if let Err(e) = configure(&mut app) {
        app.world.res_mut::<ErrorLog>().error(e);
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
    app.run_headless(2, 1000. / 60.);
    println!("{}", app.world.res::<evani_core::overlay::Overlay>().text());
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod geometry_check;
