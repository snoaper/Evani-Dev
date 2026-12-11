// evani-block slot: pebbles 21900
// evani-block feature: gbirch
//! Studio views of the Gothic birch grove. Uses the grey sweep and cool
//! fill from the Gothic boulders' studio, at the scale of a stand of trees.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_render::{MeshId, MeshInstance, RenderWorld};

struct Studio {
    view: F32Param,
    applied: Option<(u32, usize)>,
    settle: u8,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.gbirch_view", 0.0).range(0.0, 2.0).step(1.0)
            .describe("0 the whole grove, 1 bark and roots, 2 boughs and foliage"),
    )?;
    kit.resource(Studio { view, applied: None, settle: 0 });
    Ok(())
}

fn orbit(yaw: f32, pitch: f32, distance: f32, target: [f32; 3], lens: f32) -> CameraPose {
    let (sy, cy) = yaw.to_radians().sin_cos();
    let (sp, cp) = pitch.to_radians().sin_cos();
    CameraPose {
        eye: [target[0] + distance * cp * sy, target[1] + distance * sp, target[2] + distance * cp * cy],
        target,
        up: [0.0, 1.0, 0.0],
        fov_y_deg: lens,
    }
}

fn light(reg: &mut ParamRegistry, distance: f32) {
    use ParamValue::{Bool, Color, F32, Vec3};
    let _ = evani_procedural::studio::apply(reg);
    for (name, value) in [
        ("aq.enabled", Bool(false)),
        ("render.light.direction", Vec3([-0.42, 0.78, 0.46])),
        ("render.light.color", Color([1.0, 1.0, 1.0])),
        ("render.light.intensity", F32(1.75)),
        ("render.ambient", Color([0.49, 0.49, 0.52])),
        ("render.ao.strength", F32(0.65)),
        ("render.ao.radius", F32(0.24)),
        ("render.shadow_tint_strength", F32(0.0)),
        ("render.ibl.strength", F32(0.48)),
        ("render.ibl.specular", F32(0.05)),
        ("render.exposure", F32(0.76)),
        ("render.saturation", F32(1.0)),
        ("render.clear_color", Color([0.288, 0.294, 0.324])),
        ("render.sky.zenith", Color([0.288, 0.294, 0.324])),
        ("render.sky.horizon", Color([0.288, 0.294, 0.324])),
        ("render.sky.ground", Color([0.288, 0.294, 0.324])),
        ("look.stylizedpbr.haze_near", F32(distance + 2.4)),
        ("look.stylizedpbr.haze_far", F32(distance + 18.0)),
        ("look.stylizedpbr.haze_curve", F32(1.0)),
        ("look.stylizedpbr.env_spec", F32(0.035)),
        ("look.stylizedpbr.spec", F32(0.12)),
        ("look.stylizedpbr.fill", F32(0.22)),
        ("look.stylizedpbr.wrap", F32(0.32)),
        ("look.stylizedpbr.rim", F32(0.0)),
        ("look.stylizedpbr.pcss_light_deg", F32(12.0)),
        ("fx.shadows.distance", F32(distance + 14.0)),
        ("fx.shadows.strength", F32(0.68)),
        ("fx.outline.enabled", Bool(true)),
        ("fx.outline.thickness", F32(1.0)),
        ("fx.outline.strength", F32(0.76)),
        ("fx.outline.crease", F32(1.35)),
        ("fx.outline.depth_sensitivity", F32(3.0)),
        ("fx.outline.color", Color([0.019, 0.021, 0.030])),
        ("fx.vignette.intensity", F32(0.075)),
        ("kit.proc_field.facet_floor.on", Bool(false)),
    ] {
        if let Some(id) = reg.id(name)
            && let Some(coerced) = reg.value(id).and_then(|like| evani_procedural::studio::coerce(like, value))
        {
            let _ = reg.set(id, coerced);
        }
    }
}

pub fn draw(world: &mut World) {
    let view = world.res::<ParamRegistry>().f32(world.res::<Studio>().view).round() as u32;
    let tier = world.try_res::<Tiers>().map_or(0, |tiers| tiers.active_index());
    let (yaw, pitch, distance, target, lens) = match view {
        1 => (-19.0, 13.0, 8.5, [0.8, 1.65, 0.55], 34.0),
        2 => (24.0, -4.0, 13.0, [0.9, 6.7, 0.0], 30.0),
        _ => (-9.0, 7.0, 32.5, [0.12, 4.61, 0.0], 20.0),
    };
    let update = {
        let mut studio = world.res_mut::<Studio>();
        if studio.applied != Some((view, tier)) {
            studio.applied = Some((view, tier));
            studio.settle = 4;
        }
        let update = studio.settle > 0;
        studio.settle = studio.settle.saturating_sub(1);
        update
    };
    if update {
        light(&mut world.res_mut::<ParamRegistry>(), distance);
    }
    if let Some(mut scene) = world.try_res_mut::<ProcScene>()
        && scene.placements.is_empty()
    {
        scene.style = "WK16".into();
        scene.place("trees-birch-trees", [0.0; 3]);
    }
    let material = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut render = world.res_mut::<RenderWorld>();
    render.camera = orbit(yaw, pitch, distance, target, lens);
    let mut floor = MeshInstance::new(MeshId::PLANE, [0.0, -0.003, 0.0]);
    floor.scale = [40000.0, 1.0, 40000.0];
    floor.color = [0.293, 0.301, 0.329, 1.0];
    floor.material = material;
    render.draw_mesh(floor);
}
