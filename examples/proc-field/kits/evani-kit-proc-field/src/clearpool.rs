// evani-block slot: pebbles 21700
// evani-block feature: clearpool
// evani-block beats: pebbles
//! Grey studio views for the clear Gothic pool material.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_procedural_lib::clear_pool;
use evani_render::model::{ModelId, ModelInstance, Models};
use evani_render::{MeshId, MeshInstance, RenderWorld};

struct ClearPool {
    view: F32Param,
    model: Option<ModelId>,
    tier: Option<usize>,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.clearpool_view", 0.0)
            .range(0.0, 1.0)
            .step(1.0)
            .describe("0 the whole pool, 1 a close view of the pebbles and waterline"),
    )?;
    kit.resource(ClearPool { view, model: None, tier: None });
    Ok(())
}

fn setup(reg: &mut ParamRegistry) {
    let _ = evani_procedural::studio::apply(reg);
    for (name, value) in [
        ("aq.enabled", ParamValue::Bool(false)),
        ("render.light.direction", ParamValue::Vec3([-0.48, 0.81, -0.33])),
        ("render.light.color", ParamValue::Color([0.96, 0.98, 1.0])),
        ("render.light.intensity", ParamValue::F32(1.25)),
        ("render.ambient", ParamValue::Color([0.48, 0.51, 0.55])),
        ("render.exposure", ParamValue::F32(0.82)),
        ("render.clear_color", ParamValue::Color([0.23, 0.236, 0.253])),
        ("render.ao.radius", ParamValue::F32(0.055)),
        ("render.ao.strength", ParamValue::F32(0.75)),
        ("render.ibl.strength", ParamValue::F32(0.32)),
        ("look.stylizedpbr.env_spec", ParamValue::F32(0.15)),
        ("look.stylizedpbr.wrap", ParamValue::F32(0.18)),
        ("look.stylizedpbr.haze_near", ParamValue::F32(6.5)),
        ("look.stylizedpbr.haze_far", ParamValue::F32(10.0)),
        ("fx.shadows.distance", ParamValue::F32(8.0)),
        ("fx.shadows.strength", ParamValue::F32(0.53)),
        ("fx.shadows.normal_offset", ParamValue::F32(0.002)),
        ("fx.outline.enabled", ParamValue::Bool(true)),
        ("fx.outline.thickness", ParamValue::F32(1.15)),
        ("fx.outline.strength", ParamValue::F32(0.67)),
        ("fx.outline.crease", ParamValue::F32(1.7)),
        ("fx.outline.depth_sensitivity", ParamValue::F32(5.0)),
        ("fx.outline.color", ParamValue::Color([0.014, 0.017, 0.025])),
        ("material.recipe.blend.refraction", ParamValue::F32(0.17)),
    ] {
        if let Some(id) = reg.id(name)
            && let Some(v) = reg.value(id).and_then(|like| evani_procedural::studio::coerce(like, value))
        {
            let _ = reg.set(id, v);
        }
    }
}

fn pool_model(world: &mut World) -> Option<ModelId> {
    if let Some(id) = world.res::<ClearPool>().model {
        return Some(id);
    }
    let parts = clear_pool::piece(clear_pool::SEED);
    let surfaces: Vec<_> = parts.iter().filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice()))).collect();
    let bytes = evani_procedural::surface::glb_given(&surfaces)?;
    let mut models = world.try_res_mut::<Models>()?;
    let id = models.add_glb("procedural/water-clear-pool.glb", &bytes);
    drop(models);
    world.res_mut::<ClearPool>().model = Some(id);
    Some(id)
}

pub fn draw(world: &mut World) {
    let tier = world.try_res::<Tiers>().map_or(0, |tiers| tiers.active_index());
    if world.res::<ClearPool>().tier != Some(tier) {
        setup(&mut world.res_mut::<ParamRegistry>());
        if let Some(mut scene) = world.try_res_mut::<ProcScene>() {
            scene.clear();
        }
        world.res_mut::<ClearPool>().tier = Some(tier);
    }
    if let Some(id) = pool_model(world)
        && let Some(mut models) = world.try_res_mut::<Models>()
    {
        models.draw(ModelInstance::new(id, [0.0; 3]));
    }
    let view = world.res::<ParamRegistry>().f32(world.res::<ClearPool>().view);
    let (eye, target, fov_y_deg) = if view >= 0.5 {
        ([1.22, 1.42, 2.45], [0.43, 0.14, 0.47], 25.0)
    } else {
        ([0.03, 3.12, 3.54], [0.01, 0.035, 0.0], 30.2)
    };
    let stone = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = CameraPose { eye, target, up: [0.0, 1.0, 0.0], fov_y_deg };
    let mut floor = MeshInstance::new(MeshId::PLANE, [0.0, 0.0, 0.0]);
    floor.scale = [400.0, 1.0, 400.0];
    floor.material = stone;
    floor.color = [0.28, 0.285, 0.303, 1.0];
    rw.draw_mesh(floor);
}
