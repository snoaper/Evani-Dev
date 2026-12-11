// evani-block slot: pebbles 21300
// evani-block feature: grockwall

//! The Gothic cliff on the neutral Asset Studio set.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::surface::glb_given;
use evani_procedural::{Output, ProcScene, studio};
use evani_render::RenderWorld;
use evani_render::model::{ModelId, ModelInstance, Models};

struct RockWallStudio {
    view: F32Param,
    model: Option<ModelId>,
    tier: Option<usize>,
    setup_frames: u8,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.grockwall_view", 0.0)
            .range(0.0, 2.0)
            .step(1.0)
            .describe("0 eye-level wall, 1 projecting beds, 2 cross-cutting joints"),
    )?;
    kit.resource(RockWallStudio { view, model: None, tier: None, setup_frames: 0 });
    Ok(())
}

fn light(reg: &mut ParamRegistry) {
    let _ = studio::apply(reg);
    use ParamValue::{Bool, Color, F32, Vec3};
    for (name, value) in [
        ("aq.enabled", Bool(false)),
        ("render.light.direction", Vec3([0.55, 0.75, 0.36])),
        ("render.light.color", Color([1.0, 1.0, 1.0])),
        ("render.light.intensity", F32(1.8)),
        ("render.ambient", Color([0.34, 0.36, 0.40])),
        ("render.ibl.strength", F32(0.26)),
        ("render.ibl.specular", F32(0.04)),
        ("render.ao.strength", F32(0.68)),
        ("render.ao.radius", F32(0.22)),
        ("render.exposure", F32(0.58)),
        ("render.clear_color", Color([0.26, 0.27, 0.30])),
        ("look.stylizedpbr.env_spec", F32(0.04)),
        ("look.stylizedpbr.spec", F32(0.09)),
        ("look.stylizedpbr.wrap", F32(0.09)),
        ("look.stylizedpbr.haze_near", F32(12.0)),
        ("look.stylizedpbr.haze_far", F32(25.0)),
        ("look.stylizedpbr.pcss_light_deg", F32(5.5)),
        ("look.stylizedpbr.pcss_search", F32(24.0)),
        ("fx.shadows.distance", F32(11.0)),
        ("fx.shadows.strength", F32(0.84)),
        ("fx.outline.enabled", Bool(true)),
        ("fx.outline.thickness", F32(1.08)),
        ("fx.outline.strength", F32(0.85)),
        ("fx.outline.crease", F32(0.82)),
        ("fx.outline.depth_sensitivity", F32(5.5)),
        ("fx.outline.color", Color([0.009, 0.011, 0.018])),
        ("kit.proc_field.facet_floor.on", Bool(false)),
    ] {
        if let Some(id) = reg.id(name)
            && let Some(value) = reg.value(id).and_then(|kind| studio::coerce(kind, value))
        {
            let _ = reg.set(id, value);
        }
    }
}

fn load_model(world: &mut World) -> Option<ModelId> {
    let lib = evani_procedural_lib::registry();
    let g = lib.generate(&world.res::<ParamRegistry>(), "rocks-rock-walls", "WK16")?;
    // View zero shows bare rock as specified by the reference. The library's
    // normal composition still carries its optional growth layer.
    let Output::Parts(parts) = g.output else {
        return None;
    };
    let surfaced: Vec<_> = parts
        .iter()
        .filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice())))
        .collect();
    let bytes = glb_given(&surfaced)?;
    let mut models = world.try_res_mut::<Models>()?;
    Some(models.add_glb("procedural/rock-wall-gothic.glb", &bytes))
}

pub fn draw(world: &mut World) {
    let tier = world.try_res::<Tiers>().map_or(0, |tiers| tiers.active_index());
    if world.res::<RockWallStudio>().tier != Some(tier) {
        let mut scene = world.res_mut::<RockWallStudio>();
        scene.tier = Some(tier);
        scene.setup_frames = 4;
    }
    if world.res::<RockWallStudio>().setup_frames > 0 {
        world.res_mut::<RockWallStudio>().setup_frames -= 1;
        light(&mut world.res_mut::<ParamRegistry>());
    }
    if world.res::<RockWallStudio>().model.is_none() {
        if let Some(mut scene) = world.try_res_mut::<ProcScene>() {
            scene.clear();
        }
        let model = load_model(world);
        world.res_mut::<RockWallStudio>().model = model;
    }
    if let Some(id) = world.res::<RockWallStudio>().model
        && let Some(mut models) = world.try_res_mut::<Models>()
    {
        models.draw(ModelInstance::new(id, [0.0; 3]));
    }

    let view = world.res::<RockWallStudio>().view;
    let (eye, target, fov_y_deg) = match world.res::<ParamRegistry>().f32(view).round() as u32 {
        1 => ([2.32, 2.03, 2.6], [1.50, 2.42, 0.0], 38.0),
        2 => ([-1.85, 1.68, 2.25], [-0.91, 1.68, 0.0], 39.0),
        _ => ([0.46, 1.7, 6.0], [0.46, 1.7, 0.0], 36.0),
    };
    world.res_mut::<RenderWorld>().camera = CameraPose {
        eye,
        target,
        up: [0.0, 1.0, 0.0],
        fov_y_deg,
    };
}
