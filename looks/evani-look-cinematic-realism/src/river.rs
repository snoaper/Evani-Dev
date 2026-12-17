//! Surveyed channel depths and a screen-space water reflection pass.
//! The caller supplies the sections, flow and obstacles in world metres.
use evani_core::{App, ecs::World};
use evani_render::game_pass::{self, GamePass, GamePasses, PassParam, Stage};
use evani_world_engram::channel::{ACROSS, Survey};
pub const PASS: &str = "cinema.river";
pub const SHADER: &str = include_str!("river.wgsl");
const ROW: usize = 2 + ACROSS.div_ceil(4);
const PIER_CAP: usize = 16;
/// World X, world Z, half width and half length of each obstruction.
pub type Obstruction = [f32; 4];

pub fn install(app: &mut App, river: &Survey, piers: &[Obstruction]) -> Result<(), String> {
    let n = river.rows.len();
    if n < 2
        || n * ACROSS != river.depth.len()
        || n * ROW + 2 + PIER_CAP > game_pass::MAX_DATA
        || piers.len() > PIER_CAP
    {
        return Err("unsupported reach size or pier count".into());
    }
    let mut ctx = app.context("look.cinema");
    let pass = GamePass::fullscreen(PASS, SHADER)
        .at(Stage::BeforeTonemap)
        .reads("scene", "hdr")
        .reads_depth("depth")
        .param(
            PassParam::f32("inspect", 0., 0., 3.)
                .describe("Survey diagnostic 1 depth, 2 water footprint, 3 optical weight"),
        )
        .param(
            PassParam::f32("current", 0.79, 0., 3.)
                .describe("Channel current in metres per second"),
        )
        .param(PassParam::f32("wind", 0.52, 0., 2.).describe("Wave slope multiplier"))
        .param(PassParam::f32("reflection", 0.92, 0., 1.).describe("View-dependent reflection"))
        .param(
            PassParam::f32("sediment", 0.52, 0., 2.).describe("Suspended sediment concentration"),
        )
        .param(
            PassParam::f32("foam", 0.61, 0., 1.)
                .describe("Whitewater at the bank and obstructions"),
        );
    game_pass::add(&mut ctx, pass).map_err(|e| e.to_string())?;
    let mut passes = app.world.res_mut::<GamePasses>();
    let data = passes.data_mut(PASS).ok_or("missing river pass")?;
    data.clear();
    data.push([
        river.profile.level,
        river.profile.start,
        1. / river.profile.spacing,
        n as f32,
    ]);
    data.push([0., piers.len() as f32, 1., ROW as f32]);
    data.extend_from_slice(piers);
    data.resize(2 + PIER_CAP, [0.; 4]);
    for (i, s) in river.rows.iter().enumerate() {
        data.push([s.centre, s.span, s.tangent[0], s.tangent[1]]);
        data.push([s.distance, s.z, 0., 0.]);
        let row = &river.depth[i * ACROSS..(i + 1) * ACROSS];
        for g in row.chunks(4) {
            let mut chunk = [0.; 4];
            chunk[..g.len()].copy_from_slice(g);
            data.push(chunk);
        }
    }
    Ok(())
}
/// Simulation time drives the waves. Pause and frozen review views
/// have stable lighting. A rebased camera is outside this reach.
pub fn tick(world: &World, seconds: f32, here: bool) {
    if let Some(mut passes) = world.try_res_mut::<GamePasses>()
        && let Some(data) = passes.data_mut(PASS)
        && let Some(clock) = data.get_mut(1)
    {
        clock[0] = seconds;
        clock[2] = if here { 1. } else { 0. };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_world_engram::channel::Channel;
    #[test]
    fn actual_water_code_and_controls_are_bound() {
        let mut app = App::new("estuary").with_module(evani_render::RenderModule::new());
        let plan = Channel {
            level: -1.,
            start: 0.,
            end: 10.,
            spacing: 0.25,
            margin: 1.,
        }
        .survey(|d| (d * 0.25, 4.), |_, _| -3.)
        .unwrap();
        install(&mut app, &plan, &[[0., 0., 1., 0.5]]).unwrap();
        assert_eq!(game_pass::check(&app.world), Ok(1));
        tick(&app.world, 13.2, true);
        let passes = app.world.res::<GamePasses>();
        assert_eq!(passes.data(PASS).len(), 2 + PIER_CAP + 41 * ROW);
        assert_eq!(passes.data(PASS)[1], [13.2, 1., 1., 15.]);
        assert_eq!(passes.data(PASS)[20], [2.; 4]);
    }
}
