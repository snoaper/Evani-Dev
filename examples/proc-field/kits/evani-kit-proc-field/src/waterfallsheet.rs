// evani-block slot: pebbles 21600
// evani-block feature: waterfallsheet
//! The waterfall sheet on the grey studio sweep. View 0 shows the locked
//! composition. Views 1 and 2 show the lip and impact respectively.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_procedural_lib::waterfall_sheet;
use evani_render::mesh::MeshLibrary;
use evani_render::{MeshId, MeshInstance, RenderWorld};

const BACK: [f32; 3] = [0.187, 0.187, 0.209];
const FLOOR: [f32; 3] = [0.136, 0.137, 0.176];
const VIEW: &str = "kit.proc_field.waterfallsheet_view";

struct Studio {
    view: F32Param,
    tier: Option<usize>,
    settling: u8,
    water: Vec<MeshInstance>,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view =
        kit.param_f32(ParamDef::f32(VIEW, 0.0).range(0.0, 2.0).step(1.0).describe(
            "0 the whole waterfall sheet, 1 the rolled lip, 2 the breakers at the foot",
        ))?;
    kit.resource(Studio {
        view,
        tier: None,
        settling: 0,
        water: Vec::new(),
    });
    Ok(())
}

pub fn draw(world: &mut World) -> bool {
    let Some(mut studio) = world.try_res_mut::<Studio>() else {
        return false;
    };
    if studio.water.is_empty() {
        let look = world.res::<LookData>();
        let mut meshes = world.res_mut::<MeshLibrary>();
        let parts = waterfall_sheet::sheet(waterfall_sheet::SEED, 1.0);
        studio.water = parts
            .into_iter()
            .filter_map(|part| {
                let mut draw = MeshInstance::new(meshes.add(part.mesh)?, [0.0; 3]);
                draw.material = RenderWorld::material(&look, part.material);
                draw.color = part.color;
                Some(draw)
            })
            .collect();
        if let Some(mut scene) = world.try_res_mut::<ProcScene>() {
            scene.clear();
        }
    }

    let tier = world
        .try_res::<Tiers>()
        .map_or(0, |tiers| tiers.active_index());
    if studio.tier != Some(tier) {
        studio.tier = Some(tier);
        studio.settling = 4;
    }
    if studio.settling > 0 {
        studio.settling -= 1;
        light(&mut world.res_mut::<ParamRegistry>());
    }

    let view = world.res::<ParamRegistry>().f32(studio.view).round() as u32;
    let mut render = world.res_mut::<RenderWorld>();
    render.camera = camera(view);
    let mut floor = MeshInstance::new(MeshId::PLANE, [0.0, 0.0, 0.0]);
    floor.scale = [400.0, 1.0, 400.0];
    floor.material = RenderWorld::material(&world.res::<LookData>(), "stone");
    floor.color = [FLOOR[0] * 2.0, FLOOR[1] * 2.0, FLOOR[2] * 2.0, 1.0];
    render.draw_mesh(floor);
    for draw in &studio.water {
        render.draw_mesh(*draw);
    }
    true
}

fn camera(view: u32) -> CameraPose {
    let (yaw, elevation, distance, target, fov) = match view {
        1 => (37.0_f32, 19.0_f32, 4.6, [0.58, 4.74, -0.60], 26.0),
        2 => (20.0, 24.0, 4.9, [-0.39, 0.37, 0.67], 32.0),
        _ => (27.0, 9.0, 16.0, [0.23, 2.38, -0.23], 26.0),
    };
    let (sy, cy) = yaw.to_radians().sin_cos();
    let (se, ce) = elevation.to_radians().sin_cos();
    CameraPose {
        eye: [
            target[0] + distance * sy * ce,
            target[1] + distance * se,
            target[2] + distance * cy * ce,
        ],
        target,
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov,
    }
}

fn light(reg: &mut ParamRegistry) {
    use ParamValue::{Bool, Color, F32, Vec3};
    let _ = evani_procedural::studio::apply(reg);
    let settings = [
        ("aq.enabled", Bool(false)),
        ("render.light.direction", Vec3([-0.42, 0.60, 0.68])),
        ("render.light.color", Color([0.96, 0.98, 1.0])),
        ("render.light.intensity", F32(1.35)),
        ("render.ambient", Color([0.52, 0.55, 0.62])),
        ("render.clear_color", Color(BACK)),
        ("render.exposure", F32(0.92)),
        ("render.saturation", F32(0.79)),
        ("render.ao.strength", F32(0.0)),
        ("render.ibl.strength", F32(0.25)),
        ("render.ibl.specular", F32(0.05)),
        ("fx.shadows.strength", F32(0.0)),
        ("look.stylizedpbr.wrap", F32(0.4)),
        ("look.stylizedpbr.spec", F32(0.12)),
        ("look.stylizedpbr.haze_near", F32(18.0)),
        ("look.stylizedpbr.haze_far", F32(32.0)),
        ("look.stylizedpbr.haze_strength", F32(0.0)),
        ("kit.proc_field.facet_floor.on", Bool(true)),
        ("kit.proc_field.facet_floor.broad", F32(0.0)),
        ("kit.proc_field.facet_floor.fine", F32(0.025)),
        ("kit.proc_field.facet_floor.contact", F32(0.0)),
        ("kit.proc_field.facet_floor.far", F32(0.0)),
        ("fx.vignette.intensity", F32(0.07)),
        ("fx.vignette.radius", F32(0.75)),
        ("fx.vignette.softness", F32(0.9)),
    ];
    for (name, value) in settings {
        if let Some(id) = reg.id(name)
            && let Some(v) = reg
                .value(id)
                .and_then(|like| evani_procedural::studio::coerce(like, value))
        {
            let _ = reg.set(id, v);
        }
    }
}
