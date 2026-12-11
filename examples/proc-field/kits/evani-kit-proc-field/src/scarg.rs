// evani-block slot: pebbles 23500
// evani-block feature: scarg
//! Gothic scar on the grey studio sweep.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_procedural_lib::stony_scar::gothic;
use evani_render::model::{ModelId, ModelInstance, Models};
use evani_render::{MeshId, MeshInstance, RenderWorld};

struct Scar {
    view: F32Param,
    yaw: F32Param,
    pitch: F32Param,
    distance: F32Param,
    aim: F32Param,
    fill: F32Param,
    key: F32Param,
    ink: F32Param,
    tier: Option<usize>,
    settings: [f32; 3],
    model: Option<ModelId>,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name, default, min, max| ParamDef::f32(&format!("kit.proc_field.scarg_{name}"), default).range(min, max);
    let view = kit.param_f32(p("view", 0.0, 0.0, 2.0).step(1.0).describe("0 studio, 1 slate ledges, 2 soil and scree"))?;
    let yaw = kit.param_f32(p("yaw", -45.0, -180.0, 180.0).describe("Orbit heading in degrees"))?;
    let pitch = kit.param_f32(p("pitch", 33.0, 1.0, 89.0).describe("Orbit elevation in degrees"))?;
    let distance = kit.param_f32(p("distance", 9.98, 2.0, 20.0).describe("Distance from the bank in metres"))?;
    let aim = kit.param_f32(p("aim", 0.61, 0.0, 2.0).describe("Height of the aim in metres"))?;
    let fill = kit.param_f32(p("fill", 0.33, 0.0, 2.0).describe("Neutral studio fill"))?;
    let key = kit.param_f32(p("key", 2.46, 0.0, 8.0).describe("Soft studio key"))?;
    let ink = kit.param_f32(p("ink", 0.87, 0.0, 1.0).describe("Outline strength"))?;
    kit.resource(Scar {
        view, yaw, pitch, distance, aim, fill, key, ink,
        tier: None, settings: [f32::NAN; 3], model: None,
    });
    Ok(())
}

fn orbit(yaw: f32, pitch: f32, distance: f32, target: [f32; 3], fov: f32) -> CameraPose {
    let (az, el) = (yaw.to_radians(), pitch.to_radians());
    CameraPose {
        eye: [
            target[0] + distance * el.cos() * az.sin(),
            target[1] + distance * el.sin(),
            target[2] + distance * el.cos() * az.cos(),
        ],
        target,
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov,
    }
}

fn studio(reg: &mut ParamRegistry, [fill, key, ink]: [f32; 3]) {
    let _ = evani_procedural::studio::apply(reg);
    use ParamValue::{Bool, Color, F32, Vec3};
    for (name, value) in [
        ("aq.enabled", Bool(false)),
        ("render.light.direction", Vec3([-0.44, 0.79, 0.42])),
        ("render.light.color", Color([1.0, 1.0, 1.0])),
        ("render.light.intensity", F32(key)),
        ("render.ambient", Color([fill * 0.98, fill, fill * 1.055])),
        ("render.clear_color", Color([0.35, 0.36, 0.39])),
        ("render.exposure", F32(0.78)),
        ("render.saturation", F32(0.88)),
        ("render.ao.strength", F32(0.79)),
        ("render.ao.radius", F32(0.14)),
        ("render.ibl.strength", F32(0.36)),
        ("render.ibl.specular", F32(0.03)),
        ("render.shadow_tint_strength", F32(0.0)),
        ("look.stylizedpbr.env_spec", F32(0.03)),
        ("look.stylizedpbr.wrap", F32(0.11)),
        ("look.stylizedpbr.rim", F32(0.0)),
        ("look.stylizedpbr.haze_near", F32(10.0)),
        ("look.stylizedpbr.haze_far", F32(20.0)),
        ("look.stylizedpbr.pcss_light_deg", F32(10.0)),
        ("fx.shadows.distance", F32(8.0)),
        ("fx.shadows.strength", F32(0.85)),
        ("fx.outline.enabled", Bool(ink > 0.0)),
        ("fx.outline.color", Color([0.009, 0.010, 0.016])),
        ("fx.outline.thickness", F32(1.15)),
        ("fx.outline.strength", F32(ink)),
        ("fx.outline.depth_sensitivity", F32(0.30)),
        ("fx.outline.crease", F32(0.34)),
        ("fx.vignette.intensity", F32(0.05)),
        ("kit.proc_field.facet_floor.on", Bool(true)),
        ("kit.proc_field.facet_floor.broad", F32(0.0)),
        ("kit.proc_field.facet_floor.fine", F32(0.03)),
        ("kit.proc_field.facet_floor.far", F32(0.0)),
    ] {
        if let Some(id) = reg.id(name)
            && let Some(v) = reg.value(id).and_then(|like| evani_procedural::studio::coerce(like, value))
        {
            let _ = reg.set(id, v);
        }
    }
}

fn model(world: &mut World) -> Option<ModelId> {
    let parts = gothic::lay();
    let surfaces: Vec<_> = parts.iter().filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice()))).collect();
    let bytes = evani_procedural::surface::glb_given(&surfaces)?;
    Some(world.try_res_mut::<Models>()?.add_glb("procedural/scar-gothic.glb", &bytes))
}

pub fn draw(world: &mut World) {
    let (camera, settings) = {
        let s = world.res::<Scar>();
        let r = world.res::<ParamRegistry>();
        let yaw = r.f32(s.yaw);
        let cam = match r.f32(s.view).round() as u32 {
            1 => orbit(yaw + 11.0, 26.0, 2.85, [-0.86, 1.02, -0.53], 33.0),
            2 => orbit(yaw + 8.0, 27.0, 2.80, [0.27, 0.42, 0.58], 37.0),
            _ => orbit(yaw, r.f32(s.pitch), r.f32(s.distance), [0.0, r.f32(s.aim), -0.05], 26.0),
        };
        (cam, [r.f32(s.fill), r.f32(s.key), r.f32(s.ink)])
    };
    let tier = world.try_res::<Tiers>().map(|t| t.active_index());
    if world.res::<Scar>().model.is_none() {
        if let Some(mut scene) = world.try_res_mut::<ProcScene>() {
            scene.clear();
        }
        let id = model(world);
        world.res_mut::<Scar>().model = id;
    }
    let (id, restage) = {
        let s = world.res::<Scar>();
        (s.model, s.tier != tier || s.settings != settings)
    };
    if restage {
        studio(&mut world.res_mut::<ParamRegistry>(), settings);
        let mut s = world.res_mut::<Scar>();
        s.tier = tier;
        s.settings = settings;
    }
    if let Some(id) = id
        && let Some(mut models) = world.try_res_mut::<Models>()
    {
        models.draw(ModelInstance::new(id, [0.0; 3]));
    }
    let stone = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut render = world.res_mut::<RenderWorld>();
    render.camera = camera;
    let mut floor = MeshInstance::new(MeshId::PLANE, [0.0, -0.002, 0.0]);
    floor.scale = [400.0, 1.0, 400.0];
    floor.material = stone;
    floor.color = [0.24, 0.25, 0.29, 1.0];
    render.draw_mesh(floor);
}
