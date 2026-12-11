// evani-block slot: pebbles 21400
// evani-block feature: gsplash
//! Grey studio sweep for the Gothic water splash. View 0 frames the whole
//! crown, view 1 studies its tallest curl, and view 2 looks from behind.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_render::{MeshId, MeshInstance, RenderWorld};

struct SplashStage {
    view: F32Param,
    last_frame: Option<(u32, usize)>,
    settle: u8,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.gsplash_view", 0.0).range(0.0, 2.0).step(1.0)
            .describe("0 the whole splash, 1 the tallest curl, 2 behind the crown"),
    )?;
    kit.resource(SplashStage { view, last_frame: None, settle: 0 });
    Ok(())
}

fn set(reg: &mut ParamRegistry, name: &str, value: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(value) = reg.value(id).and_then(|kind| evani_procedural::studio::coerce(kind, value))
    {
        let _ = reg.set(id, value);
    }
}

pub fn draw(world: &mut World) {
    let view = world.res::<SplashStage>().view;
    let view = world.res::<ParamRegistry>().f32(view).round() as u32;
    let tier = world.try_res::<Tiers>().map_or(0, |tiers| tiers.active_index());
    let (eye, target, fov) = match view {
        1 => ([0.52, 1.07, 1.54], [0.51, 0.71, -0.21], 25.0),
        2 => ([-1.60, 1.78, -2.80], [0.0, 0.47, 0.0], 24.0),
        _ => ([0.18, 1.35, 3.04], [0.012, 0.452, 0.0], 26.8),
    };
    let mut stage = world.res_mut::<SplashStage>();
    let initial = stage.last_frame.is_none();
    if stage.last_frame != Some((view, tier)) {
        stage.settle = 4;
        stage.last_frame = Some((view, tier));
    }
    let apply = stage.settle > 0;
    stage.settle = stage.settle.saturating_sub(1);
    drop(stage);

    if apply {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        use ParamValue::{Bool, Color, F32, Vec3};
        for (name, value) in [
            ("aq.enabled", Bool(false)),
            ("render.clear_color", Color([0.245, 0.248, 0.265])),
            ("render.light.direction", Vec3([-0.49, 0.80, 0.35])),
            ("render.light.color", Color([1.0, 1.0, 1.0])),
            ("render.light.intensity", F32(1.11)),
            ("render.ambient", Color([0.59, 0.63, 0.70])),
            ("render.exposure", F32(0.85)),
            ("render.saturation", F32(1.0)),
            ("render.ibl.strength", F32(0.36)),
            ("render.ibl.specular", F32(0.12)),
            ("look.stylizedpbr.env_spec", F32(0.12)),
            ("look.stylizedpbr.spec", F32(0.27)),
            ("look.stylizedpbr.wrap", F32(0.35)),
            ("look.stylizedpbr.rim", F32(0.0)),
            ("look.stylizedpbr.haze_near", F32(4.0)),
            ("look.stylizedpbr.haze_far", F32(10.0)),
            ("fx.outline.enabled", Bool(true)),
            ("fx.outline.thickness", F32(1.05)),
            ("fx.outline.strength", F32(0.77)),
            ("fx.outline.crease", F32(1.28)),
            ("fx.outline.depth_sensitivity", F32(2.6)),
            ("fx.outline.color", Color([0.010, 0.014, 0.022])),
            ("fx.shadows.strength", F32(0.16)),
            ("kit.proc_field.facet_floor.on", Bool(false)),
        ] {
            set(&mut reg, name, value);
        }
    }
    if initial && let Some(mut scene) = world.try_res_mut::<ProcScene>() {
        scene.clear();
        scene.style = "WK16".to_string();
        scene.place("effects-water-splashes", [0.0; 3]);
    }

    let material = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = CameraPose { eye, target, up: [0.0, 1.0, 0.0], fov_y_deg: fov };
    let mut floor = MeshInstance::new(MeshId::PLANE, [0.0, -0.003, 0.0]);
    floor.scale = [40000.0, 1.0, 40000.0];
    floor.material = material;
    floor.color = [0.36, 0.365, 0.39, 1.0];
    rw.draw_mesh(floor);
}
