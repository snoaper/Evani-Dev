//! Camera exposure for tracking a moving subject. This is a regular Evani
//! game pass. It can be left out of the game's build or toggled at runtime.
use crate::atelier::P;
use evani_core::{App, ecs::World, plugin::PluginError};
use evani_render::game_pass::{self, GamePass, GamePasses, PassParam, Stage};
pub const PASS: &str = "cinema.shutter";
pub const SHADER: &str = include_str!("shutter.wgsl");

/// Metres, metres per second, and yaw from +Z. The protected volume moves
/// with the subject. World geometry behind it still has its own velocity.
#[derive(Clone, Copy, Debug)]
pub struct Tracking {
    pub centre: P,
    pub half_extent: P,
    pub yaw: f32,
    pub speed: f32,
}
impl Tracking {
    pub fn update(self, world: &World) {
        let Some(mut passes) = world.try_res_mut::<GamePasses>() else {
            return;
        };
        let Some(data) = passes.data_mut(PASS) else {
            return;
        };
        let [x, y, z] = self.centre;
        let (s, c) = self.yaw.sin_cos();
        let [w, h, l] = self.half_extent.map(f32::abs);
        data.clear();
        data.extend([[x, y, z, self.speed], [s, c, w, l], [h, 0., 0., 0.]]);
    }
}
pub fn install(app: &mut App) -> Result<(), PluginError> {
    let mut ctx = app.context("look.cinema");
    let pass = GamePass::fullscreen(PASS, SHADER)
        .at(Stage::BeforeTonemap)
        .reads("scene", "hdr")
        .reads_depth("depth")
        .param(PassParam::f32("seconds", 0.0333, 0., 0.07).describe("Optical exposure in seconds"))
        .param(
            PassParam::f32("limit", 0.064, 0.0, 0.11)
                .describe("Maximum streak as a fraction of image width"),
        );
    game_pass::add(&mut ctx, pass)
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_core::params::ParamRegistry;
    use evani_render::RenderModule;

    #[test]
    fn game_pass_uses_world_space_and_preserves_a_stationary_view() {
        let mut app = App::new("optics").with_module(RenderModule::new());
        install(&mut app).unwrap_or_else(|e| panic!("shutter: {e}"));
        assert_eq!(game_pass::check(&app.world), Ok(1));
        let reg = app.world.res::<ParamRegistry>();
        for key in [
            "look.cinema.shutter.seconds",
            "look.cinema.shutter.limit",
            "look.cinema.shutter.on",
        ] {
            assert!(reg.id(key).is_some(), "{key}");
        }
        let mut t = Tracking {
            centre: [47., 6., -14.],
            half_extent: [1., 0.7, 2.1],
            yaw: std::f32::consts::PI,
            speed: 13.,
        };
        t.update(&app.world);
        {
            let passes = app.world.res::<GamePasses>();
            let f = passes.data(PASS);
            assert_eq!(f.len(), 3);
            assert_eq!(f[0], [47., 6., -14., 13.]);
            assert!((f[1][1] + 1.).abs() < 1e-5);
        }
        t.speed = 0.;
        t.update(&app.world);
        assert_eq!(app.world.res::<GamePasses>().data(PASS)[0][3], 0.);
    }
}
