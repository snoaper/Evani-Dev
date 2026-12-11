// evani-block slot: pebbles 22700
// evani-block feature: ruttedroad
//! Grey studio capture of the Gothic rutted road material (column 227).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_procedural_lib::rutted_road;
use evani_render::model::{ModelId, ModelInstance, Models};
use evani_render::{MeshId, MeshInstance, RenderWorld};

struct RoadStudio {
    view: F32Param,
    yaw: F32Param,
    elevation: F32Param,
    distance: F32Param,
    fov: F32Param,
    tier: Option<usize>,
    settle: u8,
    model: Option<ModelId>,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.ruttedroad_view", 0.0)
            .range(0.0, 2.0)
            .step(1.0)
            .describe("0 the whole road sample, 1 the broken shoulders, 2 low down a rut"),
    )?;
    let yaw = kit.param_f32(
        ParamDef::f32("kit.proc_field.ruttedroad_yaw", 34.0)
            .range(-180.0, 180.0)
            .describe("Reference camera yaw in degrees"),
    )?;
    let elevation = kit.param_f32(
        ParamDef::f32("kit.proc_field.ruttedroad_elevation", 27.0)
            .range(5.0, 85.0)
            .describe("Reference camera elevation in degrees"),
    )?;
    let distance = kit.param_f32(
        ParamDef::f32("kit.proc_field.ruttedroad_distance", 7.4)
            .range(3.0, 30.0)
            .describe("Reference camera distance in metres"),
    )?;
    let fov = kit.param_f32(
        ParamDef::f32("kit.proc_field.ruttedroad_fov", 21.3)
            .range(6.0, 70.0)
            .describe("Reference camera vertical field of view in degrees"),
    )?;
    kit.resource(RoadStudio {
        view,
        yaw,
        elevation,
        distance,
        fov,
        tier: None,
        settle: 0,
        model: None,
    });
    Ok(())
}

fn orbit(yaw: f32, elevation: f32, distance: f32, target: [f32; 3], fov_y_deg: f32) -> CameraPose {
    let (az, el) = (yaw.to_radians(), elevation.to_radians());
    CameraPose {
        eye: [
            target[0] + distance * el.cos() * az.sin(),
            target[1] + distance * el.sin(),
            target[2] + distance * el.cos() * az.cos(),
        ],
        target,
        up: [0.0, 1.0, 0.0],
        fov_y_deg,
    }
}

fn lighting(reg: &mut ParamRegistry) {
    let _ = evani_procedural::studio::apply(reg);
    for (name, value) in [
        ("aq.enabled", ParamValue::Bool(false)),
        (
            "render.light.direction",
            ParamValue::Vec3([-0.28, 0.85, 0.445]),
        ),
        ("render.light.color", ParamValue::Color([1.0, 1.0, 1.0])),
        ("render.light.intensity", ParamValue::F32(1.65)),
        ("render.ambient", ParamValue::Color([0.73, 0.74, 0.76])),
        ("render.ao.strength", ParamValue::F32(0.74)),
        ("render.ao.radius", ParamValue::F32(0.055)),
        ("render.shadow_tint_strength", ParamValue::F32(0.0)),
        ("render.ibl.strength", ParamValue::F32(0.46)),
        ("render.ibl.specular", ParamValue::F32(0.0)),
        ("render.exposure", ParamValue::F32(0.71)),
        ("render.clear_color", ParamValue::Color([0.36, 0.38, 0.43])),
        ("look.stylizedpbr.env_spec", ParamValue::F32(0.0)),
        ("look.stylizedpbr.spec", ParamValue::F32(0.09)),
        ("look.stylizedpbr.wrap", ParamValue::F32(0.27)),
        ("look.stylizedpbr.rim", ParamValue::F32(0.0)),
        ("look.stylizedpbr.haze_near", ParamValue::F32(9.7)),
        ("look.stylizedpbr.haze_far", ParamValue::F32(13.0)),
        ("look.stylizedpbr.pcss_light_deg", ParamValue::F32(12.0)),
        ("fx.shadows.distance", ParamValue::F32(16.0)),
        ("fx.shadows.bias", ParamValue::F32(0.0002)),
        ("fx.shadows.normal_offset", ParamValue::F32(0.0015)),
        ("fx.shadows.strength", ParamValue::F32(0.55)),
        ("fx.outline.enabled", ParamValue::Bool(true)),
        ("fx.outline.thickness", ParamValue::F32(1.65)),
        ("fx.outline.strength", ParamValue::F32(0.82)),
        ("fx.outline.crease", ParamValue::F32(0.93)),
        ("fx.outline.depth_sensitivity", ParamValue::F32(8.0)),
        ("fx.outline.color", ParamValue::Color([0.008, 0.010, 0.016])),
        ("kit.proc_field.facet_floor.on", ParamValue::Bool(true)),
        ("kit.proc_field.facet_floor.broad", ParamValue::F32(0.0)),
        ("kit.proc_field.facet_floor.fine", ParamValue::F32(0.02)),
        ("kit.proc_field.facet_floor.contact", ParamValue::F32(0.0)),
        ("kit.proc_field.facet_floor.far", ParamValue::F32(0.0)),
    ] {
        if let Some(id) = reg.id(name)
            && let Some(value) = reg
                .value(id)
                .and_then(|like| evani_procedural::studio::coerce(like, value))
        {
            let _ = reg.set(id, value);
        }
    }
}

pub fn draw(world: &mut World) {
    let tier = world
        .try_res::<Tiers>()
        .map_or(0, |tiers| tiers.active_index());
    let (view, yaw, elevation, distance, fov) = {
        let stage = world.res::<RoadStudio>();
        let reg = world.res::<ParamRegistry>();
        (
            reg.f32(stage.view) as u32,
            reg.f32(stage.yaw),
            reg.f32(stage.elevation),
            reg.f32(stage.distance),
            reg.f32(stage.fov),
        )
    };
    let first = world.res::<RoadStudio>().tier.is_none();
    {
        let mut stage = world.res_mut::<RoadStudio>();
        if stage.tier != Some(tier) {
            stage.tier = Some(tier);
            stage.settle = 4;
        }
    }
    if world.res::<RoadStudio>().settle != 0 {
        world.res_mut::<RoadStudio>().settle -= 1;
        lighting(&mut world.res_mut::<ParamRegistry>());
    }
    if first && let Some(mut scene) = world.try_res_mut::<ProcScene>() {
        scene.clear();
    }
    if world.res::<RoadStudio>().model.is_none() {
        let parts = rutted_road::piece(rutted_road::SEED, 1.0);
        let surfaces: Vec<_> = parts
            .iter()
            .filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice())))
            .collect();
        if let Some(bytes) = evani_procedural::surface::glb_given(&surfaces) {
            let id = world
                .res_mut::<Models>()
                .add_glb("procedural/dirt-road-with-ruts.glb", &bytes);
            world.res_mut::<RoadStudio>().model = Some(id);
        }
    }
    if let Some(id) = world.res::<RoadStudio>().model {
        world
            .res_mut::<Models>()
            .draw(ModelInstance::new(id, [0.0; 3]));
    }
    let material = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut render = world.res_mut::<RenderWorld>();
    render.camera = match view {
        1 => orbit(yaw + 11.0, 36.0, 5.0, [0.28, 0.17, 0.72], 16.0),
        2 => orbit(-8.0, 22.0, 6.2, [0.04, 0.16, 0.01], 18.0),
        _ => orbit(yaw, elevation, distance, [-0.43, -0.32, -0.08], fov),
    };
    let mut floor = MeshInstance::new(MeshId::PLANE, [0.0; 3]);
    floor.scale = [400.0, 1.0, 400.0];
    floor.material = material;
    floor.color = [0.38, 0.416, 0.49, 1.0];
    render.draw_mesh(floor);
}
