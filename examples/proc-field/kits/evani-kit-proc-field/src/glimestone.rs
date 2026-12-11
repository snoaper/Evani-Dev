// evani-block slot: pebbles 22600
// evani-block feature: glimestone

//! Grey studio views of the Gothic limestone material sample.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_procedural::studio::{self, coerce};
use evani_procedural::surface::glb_given;
use evani_procedural_lib::material_heap;
use evani_render::model::{ModelId, ModelInstance, Models};
use evani_render::{MeshId, MeshInstance, RenderWorld};

struct LimestoneStudio {
    view: F32Param,
    model: Option<ModelId>,
    tier: Option<usize>,
    setup_frames: u8,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.glimestone_view", 0.0)
            .range(0.0, 1.0)
            .step(1.0)
            .describe("0 whole limestone specimen, 1 bedding and pores close up"),
    )?;
    kit.resource(LimestoneStudio {
        view,
        model: None,
        tier: None,
        setup_frames: 0,
    });
    Ok(())
}

fn set(reg: &mut ParamRegistry, name: &str, value: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(value) = reg.value(id).and_then(|kind| coerce(kind, value))
    {
        let _ = reg.set(id, value);
    }
}

fn light(reg: &mut ParamRegistry) {
    let _ = studio::apply(reg);
    use ParamValue::{Bool, Color, F32, Vec3};
    for (name, value) in [
        ("aq.enabled", Bool(false)),
        ("render.light.direction", Vec3([-0.43, 0.85, 0.30])),
        ("render.light.color", Color([1.0, 1.0, 1.0])),
        ("render.light.intensity", F32(1.76)),
        ("render.ambient", Color([0.29, 0.31, 0.36])),
        ("render.ibl.strength", F32(0.33)),
        ("render.ibl.specular", F32(0.04)),
        ("render.ao.strength", F32(0.64)),
        ("render.ao.radius", F32(0.09)),
        ("render.exposure", F32(0.65)),
        ("render.clear_color", Color([0.34, 0.35, 0.39])),
        ("look.stylizedpbr.env_spec", F32(0.04)),
        ("look.stylizedpbr.spec", F32(0.09)),
        ("look.stylizedpbr.wrap", F32(0.10)),
        ("look.stylizedpbr.haze_near", F32(8.0)),
        ("look.stylizedpbr.haze_far", F32(14.5)),
        ("look.stylizedpbr.pcss_light_deg", F32(11.0)),
        ("look.stylizedpbr.pcss_search", F32(24.0)),
        ("fx.shadows.distance", F32(11.0)),
        ("fx.shadows.strength", F32(0.72)),
        ("fx.outline.enabled", Bool(true)),
        ("fx.outline.thickness", F32(1.8)),
        ("fx.outline.strength", F32(0.88)),
        ("fx.outline.crease", F32(0.80)),
        ("fx.outline.depth_sensitivity", F32(5.5)),
        ("fx.outline.color", Color([0.012, 0.013, 0.019])),
        ("kit.proc_field.facet_floor.on", Bool(false)),
    ] {
        set(reg, name, value);
    }
}

fn load_model(world: &mut World) -> Option<ModelId> {
    let parts = material_heap("material-limestone")?;
    let surfaced: Vec<_> = parts
        .iter()
        .filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice())))
        .collect();
    let bytes = glb_given(&surfaced)?;
    let mut models = world.try_res_mut::<Models>()?;
    Some(models.add_glb("procedural/limestone-gothic.glb", &bytes))
}

pub fn draw(world: &mut World) {
    let tier = world
        .try_res::<Tiers>()
        .map_or(0, |tiers| tiers.active_index());
    if world.res::<LimestoneStudio>().tier != Some(tier) {
        let mut scene = world.res_mut::<LimestoneStudio>();
        scene.tier = Some(tier);
        // The tier settings can restore their own outline and shadow defaults.
        scene.setup_frames = 4;
    }
    if world.res::<LimestoneStudio>().setup_frames > 0 {
        world.res_mut::<LimestoneStudio>().setup_frames -= 1;
        light(&mut world.res_mut::<ParamRegistry>());
    }
    if world.res::<LimestoneStudio>().model.is_none() {
        if let Some(mut scene) = world.try_res_mut::<ProcScene>() {
            scene.clear();
        }
        let model = load_model(world);
        world.res_mut::<LimestoneStudio>().model = model;
    }
    if let Some(id) = world.res::<LimestoneStudio>().model
        && let Some(mut models) = world.try_res_mut::<Models>()
    {
        models.draw(ModelInstance::new(id, [0.0; 3]));
    }

    let view = world.res::<LimestoneStudio>().view;
    let close = world.res::<ParamRegistry>().f32(view) >= 0.5;
    let (eye, target, fov_y_deg) = if close {
        ([0.69, 2.31, 3.07], [-0.49, 0.98, 0.52], 34.0)
    } else {
        ([2.50, 2.96, 5.96], [0.22, 0.98, -0.03], 25.0)
    };
    let material = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut render = world.res_mut::<RenderWorld>();
    render.camera = CameraPose {
        eye,
        target,
        up: [0.0, 1.0, 0.0],
        fov_y_deg,
    };
    let mut floor = MeshInstance::new(MeshId::PLANE, [0.0, -0.003, 0.0]);
    floor.scale = [400.0, 1.0, 400.0];
    floor.material = material;
    floor.color = [0.33, 0.34, 0.38, 1.0];
    render.draw_mesh(floor);
}
