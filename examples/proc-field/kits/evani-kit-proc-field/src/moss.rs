// evani-block slot: pebbles 80
// evani-block feature: moss
// evani-block run: all(feature = "moss", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs")))
// The moss patch's scene (feature `moss`, Evani.commons column 111; it
// turns on `pebbles` and with it the floor pass).

//! The moss patch's live scene (feature `moss`, Evani.commons column 111,
//! photoreal): the procedural library's moss patch (`vegetation-moss-patches`)
//! in the engine's realism studio under its reference picture's camera and
//! light (the patch seen from the front, a little from above, a soft key
//! light from the upper left and in front, a soft shadow falling right, a
//! neutral grey sweep behind), so it can be tuned and shot beside the
//! reference. Adapted from the shrubs' scene (src/shrubs.rs, column 101),
//! whose floor pass it shares.
//!
//! `kit.proc_field.moss_view`: 0 the reference's view, 1 a close-up of the
//! big left cushion (its shoots and their tips), 2 low along the ground at
//! the front (the soil rim, the stone, the strawberry and its flowers).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct Moss {
    view: F32Param,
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

/// The floor's colour by default (drawn at twice it): the reference's
/// neutral studio grey, a touch lighter than its backdrop.
const FLOOR: [f32; 3] = [0.196, 0.198, 0.22];

/// The reference view: heading (degrees from +z towards +x), aim height
/// (m), elevation (degrees), distance (m), vertical field of view
/// (degrees) and the key light's heading off the camera's (degrees).
const YAW: f32 = 0.0;
const AIM: f32 = 0.06;
const EL: f32 = 34.0;
const DIST: f32 = 2.25;
const FOV: f32 = 22.0;
const SUN: f32 = -72.0;
/// The aim's offset along the floor (m): x to the right, z towards the
/// camera (the patch sits a little above the frame's middle).
const AIM_X: f32 = 0.03;
const AIM_Z: f32 = 0.06;

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.moss_view", 0.0)
            .range(0.0, 2.0)
            .step(1.0)
            .describe("0 the moss patch's reference view, 1 a close-up of the big left cushion, 2 low along the ground at the front"),
    )?;
    let yaw = kit.param_f32(
        ParamDef::f32("kit.proc_field.moss_yaw", YAW)
            .range(-180.0, 180.0)
            .describe("The camera's heading round the patch (degrees from +z towards +x)"),
    )?;
    let aim = kit.param_f32(
        ParamDef::f32("kit.proc_field.moss_aim", AIM)
            .range(-0.3, 1.0)
            .unit("m")
            .describe("The reference view's aim: the height the camera looks at (m)"),
    )?;
    let el = kit.param_f32(
        ParamDef::f32("kit.proc_field.moss_el", EL)
            .range(0.0, 80.0)
            .describe("The reference view's elevation (degrees above the floor)"),
    )?;
    let dist = kit.param_f32(
        ParamDef::f32("kit.proc_field.moss_dist", DIST)
            .range(0.3, 10.0)
            .unit("m")
            .describe("The reference view's distance from its aim (m)"),
    )?;
    let fov = kit.param_f32(
        ParamDef::f32("kit.proc_field.moss_fov", FOV)
            .range(5.0, 60.0)
            .describe("The reference view's vertical field of view (degrees)"),
    )?;
    let sun = kit.param_f32(
        ParamDef::f32("kit.proc_field.moss_sun", SUN)
            .range(-180.0, 180.0)
            .describe("The key light's heading off the camera's (degrees; negative from the left)"),
    )?;
    let floor = kit.param_vec3(
        ParamDef::color("kit.proc_field.moss_floor", FLOOR)
            .describe("The studio floor's colour under the patch"),
    )?;
    kit.resource(Moss {
        view,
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
    let mut g = *world.res::<Moss>();
    let (view, yaw, aim, el, dist, fov, sun) = {
        let reg = world.res::<ParamRegistry>();
        (
            reg.f32(g.view).round().clamp(0.0, 2.0),
            reg.f32(g.yaw),
            reg.f32(g.aim),
            reg.f32(g.el),
            reg.f32(g.dist),
            reg.f32(g.fov),
            reg.f32(g.sun),
        )
    };
    let cam = match view as u32 {
        1 => orbit(yaw - 10.0, 26.0, 0.75, [-0.3, 0.12, 0.08], 30.0),
        2 => orbit(yaw + 10.0, 9.0, 0.95, [0.05, 0.06, 0.24], 30.0),
        _ => orbit(yaw, el, dist, [AIM_X, aim, AIM_Z], fov),
    };
    // Set up each time the view, or the light's heading, changes.
    let key = view * 1000.0 + sun + dist * 0.001;
    if key != g.set_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key from the camera's upper left and a little in front
        // (the reference's cushions are lit on their left tops, and their
        // shadow falls right), and a fill low enough that its shadows keep
        // their depth (measured on the reference: its shadowed floor is
        // about 0.55 of its lit floor in linear light).
        let (el, az) = (37f32.to_radians(), (yaw + sun).to_radians());
        set(
            &mut reg,
            "render.light.direction",
            ParamValue::Vec3([el.cos() * az.sin(), el.sin(), el.cos() * az.cos()]),
        );
        set(
            &mut reg,
            "render.light.color",
            ParamValue::Color([1.0, 0.985, 0.965]),
        );
        set(&mut reg, "render.light.intensity", ParamValue::F32(5.0));
        set(
            &mut reg,
            "render.ambient",
            ParamValue::Color([0.165, 0.165, 0.17]),
        );
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.85));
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
        // Moss, soil and leaves mirror little of the room.
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.1));
        set(&mut reg, "render.exposure", ParamValue::F32(0.5));
        // The reference's backdrop: a neutral grey, a shade darker than its
        // floor.
        set(
            &mut reg,
            "render.clear_color",
            ParamValue::Color([0.555, 0.525, 0.515]),
        );
        // The seamless sweep: the floor fades into the backdrop just behind
        // the patch, evenly down the picture, so the frame's top is the
        // backdrop's own grey as in the reference.
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(dist + 0.45));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(dist + 1.15));
        set(&mut reg, "look.stylizedpbr.haze_curve", ParamValue::F32(1.0));
        // A small shadow box: a shadow texel of a few millimetres, for the
        // moss shoots' fine shadows.
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(6.0));
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0001));
        set(&mut reg, "fx.shadows.normal_offset", ParamValue::F32(0.012));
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
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.4));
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
            ParamValue::F32(0.02),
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
        drop(reg);
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        *world.res_mut::<Moss>() = g;
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && s.placements.is_empty()
    {
        s.place("vegetation-moss-patches", [0.0, 0.0, 0.0]);
    }
    let rgb = world.res::<ParamRegistry>().vec3(g.floor);
    let floor = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.002, 0.0]);
    f.scale = [400.0, 1.0, 400.0];
    f.material = floor;
    f.color = [rgb[0] * 2.0, rgb[1] * 2.0, rgb[2] * 2.0, 1.0];
    rw.draw_mesh(f);
}
