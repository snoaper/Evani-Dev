// evani-block slot: pebbles 130
// evani-block feature: hedgerow
// evani-block run: all(feature = "hedgerow", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak", feature = "foam")))
// The hedgerow's scene (feature `hedgerow`, Evani.commons column 148; it
// turns on `pebbles` and with it the floor pass).

//! The hedgerow's live scene (feature `hedgerow`, Evani.commons column 148,
//! photoreal): the procedural library's hedgerow (`trees-hedgerows`) in the
//! engine's realism studio under its reference picture's camera and light
//! (the row in a three-quarter view from about a metre up, its near end on
//! the left some 6 m off, its far end on the right some 10.5 m off, the
//! camera level; a soft key light high on the right, its shadows falling
//! left and back; a neutral grey sweep behind), so it can be tuned and shot
//! beside the reference. Adapted from the shrubs' scene (src/shrubs.rs,
//! column 101), whose floor pass it shares.
//!
//! The camera was solved from the reference: its near end spans about 71%
//! of the frame's height and its far end 38%, both bases a little under the
//! middle, which puts a 30 degree lens about 1.05 m up, level, with the row
//! turned 35 degrees from the picture plane.
//!
//! `kit.proc_field.hedgerow_view`: 0 the reference's view, 1 a close-up of
//! the near shrub's crown (the leaves, their veins and gloss, the young
//! shoots), 2 low along the foot at the front (the stems, grass, cow
//! parsley, herbs and stones).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct Hedgerow {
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

/// The floor's colour by default (drawn at twice it): a neutral studio grey.
const FLOOR: [f32; 3] = [0.176, 0.178, 0.202];

/// The reference view: heading (degrees from +z towards +x), aim height
/// (m), elevation (degrees), distance (m), vertical field of view
/// (degrees) and the key light's heading off the camera's (degrees).
const YAW: f32 = -35.0;
const AIM: f32 = 1.28;
const EL: f32 = 0.0;
const DIST: f32 = 9.2;
const FOV: f32 = 30.0;
const SUN: f32 = 75.0;
/// The aim's place on the floor (m): left of the row's middle, so the row
/// fills the frame from its near end on the left to its far end on the
/// right, as in the reference.
const AIM_X: f32 = -0.85;
const AIM_Z: f32 = -0.62;
const GOTHIC: bool = cfg!(feature = "hedgerow-gothic");

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.hedgerow_view", 0.0)
            .range(0.0, 2.0)
            .step(1.0)
            .describe("0 the hedgerow's reference view, 1 a close-up of the near shrub's crown, 2 low along the foot at the front"),
    )?;
    let yaw = kit.param_f32(
        ParamDef::f32(
            "kit.proc_field.hedgerow_yaw",
            if GOTHIC { -22.0 } else { YAW },
        )
        .range(-180.0, 180.0)
        .describe("The camera's heading round the hedge (degrees from +z towards +x)"),
    )?;
    let aim = kit.param_f32(
        ParamDef::f32(
            "kit.proc_field.hedgerow_aim",
            if GOTHIC { 1.27 } else { AIM },
        )
        .range(-0.3, 4.0)
        .unit("m")
        .describe("The reference view's aim: the height the camera looks at (m)"),
    )?;
    let el = kit.param_f32(
        ParamDef::f32("kit.proc_field.hedgerow_el", if GOTHIC { 15.5 } else { EL })
            .range(-10.0, 80.0)
            .describe("The reference view's elevation (degrees above the aim)"),
    )?;
    let dist = kit.param_f32(
        ParamDef::f32(
            "kit.proc_field.hedgerow_dist",
            if GOTHIC { 10.65 } else { DIST },
        )
        .range(0.5, 40.0)
        .unit("m")
        .describe("The reference view's distance from its aim (m)"),
    )?;
    let fov = kit.param_f32(
        ParamDef::f32(
            "kit.proc_field.hedgerow_fov",
            if GOTHIC { 25.0 } else { FOV },
        )
        .range(5.0, 70.0)
        .describe("The reference view's vertical field of view (degrees)"),
    )?;
    let sun = kit.param_f32(
        ParamDef::f32(
            "kit.proc_field.hedgerow_sun",
            if GOTHIC { -32.0 } else { SUN },
        )
        .range(-180.0, 180.0)
        .describe("The key light's heading off the camera's (degrees; positive from the right)"),
    )?;
    let floor = kit.param_vec3(
        ParamDef::color(
            "kit.proc_field.hedgerow_floor",
            if GOTHIC { [0.177, 0.178, 0.197] } else { FLOOR },
        )
        .describe("The studio floor's colour under the hedge"),
    )?;
    kit.resource(Hedgerow {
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
    let mut g = *world.res::<Hedgerow>();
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
        1 if GOTHIC => orbit(yaw + 15.0, 7.0, 4.8, [-2.7, 1.47, 0.26], 31.0),
        2 if GOTHIC => orbit(yaw + 16.0, 20.0, 3.3, [-2.68, 0.48, 0.52], 27.0),
        1 => orbit(yaw + 10.0, 10.0, 3.4, [-3.1, 1.55, 0.1], 30.0),
        2 => orbit(yaw + 12.0, 5.0, 3.6, [-1.6, 0.35, 0.4], 30.0),
        _ if GOTHIC => orbit(yaw, el, dist, [-0.61, aim, 0.04], fov),
        _ => orbit(yaw, el, dist, [AIM_X, aim, AIM_Z], fov),
    };
    // Set up each time the view, or the light's heading, changes.
    let key = view * 1000.0 + sun + dist * 0.001;
    let outline_reset = GOTHIC && {
        let reg = world.res::<ParamRegistry>();
        reg.id("fx.outline.enabled").and_then(|id| reg.value(id)) == Some(ParamValue::Bool(false))
    };
    if key != g.set_for || outline_reset {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key high on the camera's right (the reference's floor
        // shadow falls left of the row's near end), and a fill low enough
        // that the shadows keep their depth.
        let (el, az) = (48f32.to_radians(), (yaw + sun).to_radians());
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
        set(&mut reg, "render.light.intensity", ParamValue::F32(4.5));
        set(
            &mut reg,
            "render.ambient",
            ParamValue::Color([0.16, 0.162, 0.168]),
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
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.03));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.07));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.12));
        // Soil and matte leaves mirror little of the room (no grazing
        // sheen on the soil, no white glare on the leaves).
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.04));
        set(&mut reg, "render.exposure", ParamValue::F32(0.5));
        set(
            &mut reg,
            "render.clear_color",
            ParamValue::Color([0.5, 0.475, 0.465]),
        );
        // The seamless sweep: the floor fades into the backdrop well behind
        // the row's far end.
        set(
            &mut reg,
            "look.stylizedpbr.haze_near",
            ParamValue::F32(dist + 5.5),
        );
        set(
            &mut reg,
            "look.stylizedpbr.haze_far",
            ParamValue::F32(dist + 12.0),
        );
        // A wide shadow box for the 8 m row.
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(26.0));
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0001));
        set(&mut reg, "fx.shadows.normal_offset", ParamValue::F32(0.04));
        // A broad soft studio light: a wide sun, a wide blocker search, a
        // wrapped terminator and a strong even ambient.
        set(
            &mut reg,
            "look.stylizedpbr.pcss_light_deg",
            ParamValue::F32(2.0),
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
        if GOTHIC {
            set(
                &mut reg,
                "render.clear_color",
                ParamValue::Color([0.405, 0.411, 0.423]),
            );
            set(
                &mut reg,
                "render.light.color",
                ParamValue::Color([0.97, 0.985, 1.0]),
            );
            set(&mut reg, "render.light.intensity", ParamValue::F32(3.0));
            set(
                &mut reg,
                "render.ambient",
                ParamValue::Color([0.32, 0.33, 0.36]),
            );
            set(&mut reg, "render.exposure", ParamValue::F32(0.7));
            set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.24));
            set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.13));
            set(
                &mut reg,
                "look.stylizedpbr.haze_near",
                ParamValue::F32(dist + 2.0),
            );
            set(
                &mut reg,
                "look.stylizedpbr.haze_far",
                ParamValue::F32(dist + 9.0),
            );
            set(
                &mut reg,
                "look.stylizedpbr.pcss_light_deg",
                ParamValue::F32(3.0),
            );
            set(&mut reg, "fx.shadows.normal_offset", ParamValue::F32(0.012));
            set(&mut reg, "fx.outline.enabled", ParamValue::Bool(true));
            set(&mut reg, "fx.outline.thickness", ParamValue::F32(1.0));
            set(&mut reg, "fx.outline.strength", ParamValue::F32(0.62));
            set(&mut reg, "fx.outline.crease", ParamValue::F32(0.52));
            set(
                &mut reg,
                "fx.outline.depth_sensitivity",
                ParamValue::F32(2.0),
            );
            set(
                &mut reg,
                "fx.outline.color",
                ParamValue::Color([0.015, 0.018, 0.024]),
            );
        }
        drop(reg);
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        *world.res_mut::<Hedgerow>() = g;
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && s.placements.is_empty()
    {
        s.place("trees-hedgerows", [0.0, 0.0, 0.0]);
        if GOTHIC {
            s.style = "WK16".to_string();
        }
    }
    let rgb = world.res::<ParamRegistry>().vec3(g.floor);
    let floor = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.002, 0.0]);
    f.scale = if GOTHIC {
        [40000.0, 1.0, 40000.0]
    } else {
        [400.0, 1.0, 400.0]
    };
    f.material = floor;
    f.color = [rgb[0] * 2.0, rgb[1] * 2.0, rgb[2] * 2.0, 1.0];
    rw.draw_mesh(f);
}
