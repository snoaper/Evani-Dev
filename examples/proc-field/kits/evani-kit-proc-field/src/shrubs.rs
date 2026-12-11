// evani-block slot: pebbles 70
// evani-block feature: shrubs
// evani-block run: all(feature = "shrubs", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder")))
// The shrubs' scene (feature `shrubs`, Evani.commons column 101; it turns
// on `pebbles` and with it the floor pass).

//! The shrubs' live scene (feature `shrubs`, Evani.commons column 101,
//! photoreal, and column 220, Gothic Hand-Drawn): the library's shrub group
//! (`vegetation-shrubs`) in a grey studio under its reference picture's camera and
//! light (the group on its mound in a three-quarter view a little from
//! above, a soft key light from the upper left and in front, soft leafy
//! shadows falling right and back, a neutral grey sweep behind), so it can
//! be tuned and shot beside the reference. Adapted from the rock piles'
//! scene (src/rpiles.rs, column 26), whose floor pass it shares.
//!
//! `kit.proc_field.shrubs_view`: 0 the reference's view, 1 a close-up of the
//! big shrub's crown (the leaves, their veins and gloss, the shoots), 2 low
//! along the ground at the front (the grass, herbs, flowers and stones).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct Shrubs {
    view: F32Param,
    gothic: F32Param,
    yaw: F32Param,
    aim: F32Param,
    el: F32Param,
    dist: F32Param,
    fov: F32Param,
    sun: F32Param,
    floor: Vec3Param,
    /// The view the scene was last set up for (NaN: not yet).
    set_for: f32,
}

/// The floor's colour by default (drawn at twice it): a neutral studio grey.
const FLOOR: [f32; 3] = [0.262, 0.258, 0.26];

/// The reference view: heading (degrees from +z towards +x), aim height
/// (m), elevation (degrees), distance (m), vertical field of view
/// (degrees) and the key light's heading off the camera's (degrees).
const YAW: f32 = 0.0;
const AIM: f32 = 0.68;
const EL: f32 = 22.0;
const DIST: f32 = 5.05;
const FOV: f32 = 30.0;
const SUN: f32 = -68.0;
/// The aim's sideways offset (m): the group sits a little left of the
/// frame's middle, its shadow taking the right.
const AIM_X: f32 = 0.12;

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let gothic = kit.param_f32(
        ParamDef::f32("kit.proc_field.shrubs_gothic", 0.0)
            .range(0.0, 1.0)
            .step(1.0)
            .describe("Use the Gothic Hand-Drawn shrub and its grey studio"),
    )?;
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.shrubs_view", 0.0)
            .range(0.0, 2.0)
            .step(1.0)
            .describe("0 the shrubs' reference view, 1 a close-up of the big shrub's crown, 2 low along the ground at the front"),
    )?;
    let yaw = kit.param_f32(
        ParamDef::f32("kit.proc_field.shrubs_yaw", YAW)
            .range(-180.0, 180.0)
            .describe("The camera's heading round the group (degrees from +z towards +x)"),
    )?;
    let aim = kit.param_f32(
        ParamDef::f32("kit.proc_field.shrubs_aim", AIM)
            .range(-0.3, 3.0)
            .unit("m")
            .describe("The reference view's aim: the height the camera looks at (m)"),
    )?;
    let el = kit.param_f32(
        ParamDef::f32("kit.proc_field.shrubs_el", EL)
            .range(0.0, 80.0)
            .describe("The reference view's elevation (degrees above the floor)"),
    )?;
    let dist = kit.param_f32(
        ParamDef::f32("kit.proc_field.shrubs_dist", DIST)
            .range(0.5, 30.0)
            .unit("m")
            .describe("The reference view's distance from its aim (m)"),
    )?;
    let fov = kit.param_f32(
        ParamDef::f32("kit.proc_field.shrubs_fov", FOV)
            .range(5.0, 60.0)
            .describe("The reference view's vertical field of view (degrees)"),
    )?;
    let sun = kit.param_f32(
        ParamDef::f32("kit.proc_field.shrubs_sun", SUN)
            .range(-180.0, 180.0)
            .describe("The key light's heading off the camera's (degrees; negative from the left)"),
    )?;
    let floor = kit.param_vec3(
        ParamDef::color("kit.proc_field.shrubs_floor", FLOOR)
            .describe("The studio floor's colour under the group"),
    )?;
    kit.resource(Shrubs {
        view,
        gothic,
        yaw,
        aim,
        el,
        dist,
        fov,
        sun,
        floor,
        set_for: f32::NAN,
    });
    Ok(())
}

fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(v) = reg
            .value(id)
            .and_then(|like| evani_procedural::studio::coerce(like, v))
    {
        let _ = reg.set(id, v);
    }
}

/// A camera `dist` off at `el` degrees up, heading `yaw`, on `target`.
fn orbit(yaw: f32, el: f32, dist: f32, target: [f32; 3], fov: f32) -> CameraPose {
    let (y, e) = (yaw.to_radians(), el.to_radians());
    CameraPose {
        eye: [
            target[0] + dist * e.cos() * y.sin(),
            target[1] + dist * e.sin(),
            target[2] + dist * e.cos() * y.cos(),
        ],
        target,
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov,
    }
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<Shrubs>();
    let (view, gothic, yaw, aim, el, dist, fov, sun) = {
        let reg = world.res::<ParamRegistry>();
        (
            reg.f32(g.view).round().clamp(0.0, 2.0),
            reg.f32(g.gothic) > 0.5,
            reg.f32(g.yaw),
            reg.f32(g.aim),
            reg.f32(g.el),
            reg.f32(g.dist),
            reg.f32(g.fov),
            reg.f32(g.sun),
        )
    };
    let aim_x = if gothic { 0.0 } else { AIM_X };
    let cam = match view as u32 {
        1 => orbit(yaw - 12.0, 16.0, 2.6, [0.5, 1.15, -0.3], 30.0),
        2 => orbit(yaw + 8.0, 7.0, 2.9, [-0.35, 0.22, 0.3], 30.0),
        _ => orbit(yaw, el, dist, [aim_x, aim, 0.0], fov),
    };
    // Set up each time the view, or the light's heading, changes.
    let key = view * 1000.0 + if gothic { 4000.0 } else { 0.0 } + sun + dist * 0.001;
    if key != g.set_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key from the camera's upper left and a little in front
        // (the reference's leafy shadows fall right and back), and a fill
        // low enough that its shadows keep their depth (measured on the
        // reference: its shadowed floor is about 0.4 of its lit floor in
        // linear light).
        let (el, az) = (42f32.to_radians(), (yaw + sun).to_radians());
        set(
            &mut reg,
            "render.light.direction",
            ParamValue::Vec3([el.cos() * az.sin(), el.sin(), el.cos() * az.cos()]),
        );
        set(
            &mut reg,
            "render.light.color",
            ParamValue::Color([1.0, 0.98, 0.95]),
        );
        set(&mut reg, "render.light.intensity", ParamValue::F32(4.6));
        set(
            &mut reg,
            "render.ambient",
            ParamValue::Color([0.195, 0.197, 0.203]),
        );
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.8));
        set(
            &mut reg,
            "render.sky.horizon",
            ParamValue::Color([0.8, 0.8, 0.8]),
        );
        set(
            &mut reg,
            "render.sky.ground",
            ParamValue::Color([0.7, 0.7, 0.7]),
        );
        set(
            &mut reg,
            "render.shadow_tint_strength",
            ParamValue::F32(0.0),
        );
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.08));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.07));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.12));
        // Crumbly soil and matte leaves mirror little of the room (the dark
        // loam's scene, loam.rs).
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.1));
        set(&mut reg, "render.exposure", ParamValue::F32(0.5));
        set(
            &mut reg,
            "render.clear_color",
            ParamValue::Color([0.5, 0.475, 0.465]),
        );
        // The seamless sweep: the floor fades into the backdrop behind the
        // mound.
        set(
            &mut reg,
            "look.stylizedpbr.haze_near",
            ParamValue::F32(dist + 1.6),
        );
        set(
            &mut reg,
            "look.stylizedpbr.haze_far",
            ParamValue::F32(dist + 4.5),
        );
        // A wide shadow box, a shadow texel about 17 mm (the rock piles').
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(22.0));
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0001));
        set(&mut reg, "fx.shadows.normal_offset", ParamValue::F32(0.04));
        // A broad soft studio light: a wide sun, a wide blocker search, a
        // wrapped terminator and a strong even ambient.
        set(
            &mut reg,
            "look.stylizedpbr.pcss_light_deg",
            ParamValue::F32(6.0),
        );
        set(
            &mut reg,
            "look.stylizedpbr.pcss_search",
            ParamValue::F32(24.0),
        );
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.6));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(
            &mut reg,
            "kit.proc_field.facet_floor.on",
            ParamValue::Bool(true),
        );
        set(
            &mut reg,
            "kit.proc_field.facet_floor.broad",
            ParamValue::F32(0.0),
        );
        set(
            &mut reg,
            "kit.proc_field.facet_floor.fine",
            ParamValue::F32(0.04),
        );
        set(
            &mut reg,
            "kit.proc_field.facet_floor.contact",
            ParamValue::F32(0.0),
        );
        set(
            &mut reg,
            "kit.proc_field.facet_floor.far",
            ParamValue::F32(0.0),
        );
        set(&mut reg, "fx.outline.enabled", ParamValue::Bool(gothic));
        if gothic {
            let (e, az) = (57f32.to_radians(), (yaw + sun).to_radians());
            set(
                &mut reg,
                "render.light.direction",
                ParamValue::Vec3([e.cos() * az.sin(), e.sin(), e.cos() * az.cos()]),
            );
            set(
                &mut reg,
                "render.light.color",
                ParamValue::Color([1.0, 1.0, 1.0]),
            );
            set(&mut reg, "render.light.intensity", ParamValue::F32(3.5));
            set(
                &mut reg,
                "render.ambient",
                ParamValue::Color([0.30, 0.31, 0.35]),
            );
            set(
                &mut reg,
                "render.clear_color",
                ParamValue::Color([0.39, 0.39, 0.43]),
            );
            set(
                &mut reg,
                "look.stylizedpbr.pcss_light_deg",
                ParamValue::F32(12.0),
            );
            set(&mut reg, "fx.outline.thickness", ParamValue::F32(1.2));
            set(&mut reg, "fx.outline.strength", ParamValue::F32(0.62));
            set(&mut reg, "fx.outline.crease", ParamValue::F32(0.5));
            set(
                &mut reg,
                "fx.outline.depth_sensitivity",
                ParamValue::F32(3.5),
            );
            set(
                &mut reg,
                "fx.outline.color",
                ParamValue::Color([0.014, 0.016, 0.024]),
            );
        }
        drop(reg);
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        *world.res_mut::<Shrubs>() = g;
    }
    let style = if gothic {
        "WK16"
    } else {
        evani_procedural::REALISM
    };
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && (s.placements.is_empty() || s.style != style)
    {
        s.clear();
        s.style = style.to_owned();
        s.place("vegetation-shrubs", [0.0, 0.0, 0.0]);
    }
    let rgb = if gothic {
        [0.155, 0.157, 0.177]
    } else {
        world.res::<ParamRegistry>().vec3(g.floor)
    };
    let floor = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.002, 0.0]);
    f.scale = [400.0, 1.0, 400.0];
    f.material = floor;
    f.color = [rgb[0] * 2.0, rgb[1] * 2.0, rgb[2] * 2.0, 1.0];
    rw.draw_mesh(f);
}
