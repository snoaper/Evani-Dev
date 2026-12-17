//! Browser entry point for the Ember Reach pilot.
#[cfg(target_arch = "wasm32")]
mod hud;

use evani_core::App;
use evani_kit_voxel_isles::VoxelIslesKitPlugin;
use evani_look_voxel::VoxelLook;
use evani_render::RenderModule;

pub fn build_app() -> App {
    build_app_with_seed(None)
}

/// Native and browser runs share the complete scene installation path.
pub fn build_app_with_seed(seed: Option<u32>) -> App {
    let mut app = App::new("voxel-isles").with_module(RenderModule::new());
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
    app = app.with_look(VoxelLook).with_kit(VoxelIslesKitPlugin);
    #[cfg(feature = "surface")]
    evani_look_voxel::surface(&mut app);
    if let Err(message) = evani_kit_voxel_isles::configure_seeded(
        &mut app,
        include_str!("../world.json"),
        "WK08",
        seed,
    ) {
        app.world
            .res_mut::<evani_core::overlay::ErrorLog>()
            .error(message);
        return app;
    }
    evani_kit_voxel_isles::gallery::install_with::<VoxelLook>(&mut app, evani_look_voxel::roadside);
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
mod tests {
    use super::*;
    use evani_core::input::{Input, KeyCode, RawEvent};
    use evani_kit_voxel_isles::Player;
    #[test]
    fn approach_mine_from_the_south() {
        let mut app = build_app();
        {
            let mut p = app.world.res_mut::<Player>();
            p.pos = [-5.50, 0., 11.3];
            p.yaw = 0.;
        }
        app.run_headless(2, 1000. / 60.);
        app.world.res_mut::<Input>().handle(&RawEvent::Key {
            code: KeyCode::new("KeyW").unwrap(),
            down: true,
        });
        app.run_headless(44, 1000. / 60.);
        let z = app.world.res::<Player>().pos[2];
        assert!((12.65..=12.801).contains(&z), "stopped at {z}");
    }
    #[test]
    fn static_tree_and_well_obey_the_smallest_grid() {
        use evani_world_engram::style::Interpretation;
        for (yaw, size) in [(0.2, 1.38), (3.86, 0.68), (0.0, 0.95)] {
            let mut parts = vec![];
            VoxelLook::tree(&mut parts, size, 77);
            VoxelLook::landmark(&mut parts, size);
            VoxelLook::anchor(&mut parts, [1.34, 0.622, -3.72], yaw, size);
            for p in parts {
                let angle = 2.0 * p.rotation[1].atan2(p.rotation[3]) / std::f32::consts::FRAC_PI_2;
                assert!((angle - angle.round()).abs() < 1e-4);
                let mut span = p.scale;
                if angle.round() as i32 % 2 != 0 {
                    span.swap(0, 2);
                }
                for (v, w) in p.position.into_iter().zip(span) {
                    for k in [-0.5, 0.5] {
                        let edge = (v + k * w) * 32.;
                        assert!((edge - edge.round()).abs() < 1e-4);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
use evani_kit_voxel_isles::Player as AuditPlayer;
#[cfg(test)]
#[path = "../../../tools/engram/mesh_audit.rs"]
mod mesh_audit;

#[cfg(test)]
#[path = "../../../kits/evani-kit-bright-toon-isles/tests/support/assembled.rs"]
mod assembled;

#[cfg(test)]
use evani_kit_voxel_isles::gallery::Region as AuditRegion;
#[cfg(test)]
#[path = "../../../kits/evani-kit-bright-toon-isles/tests/support/frontier.rs"]
mod frontier;

#[cfg(all(test, feature = "sculpt"))]
#[test]
fn walker_lands_on_the_finished_market_pavers() {
    let mut app = build_app();
    app.world.res_mut::<evani_kit_voxel_isles::Player>().pos = [13.42, 0.0, 27.56];
    app.run_headless(3, 1000. / 60.);
    assert_eq!(
        app.world.res::<evani_kit_voxel_isles::Player>().pos[1],
        0.0625
    );
}
