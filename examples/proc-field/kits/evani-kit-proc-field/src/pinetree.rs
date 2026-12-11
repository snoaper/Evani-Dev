// evani-block slot: oaktree 10
// evani-block feature: pinetree
// evani-block run: all(feature = "pinetree", not(any(feature = "fogstage", feature = "forest")))
// evani-block draw: all(feature = "pinetree", not(feature = "forest"))
// The pine trees scene (feature `pinetree`, Evani.commons column 98), in the
// oak trees scene's slot (it turns on `oaktree`).

//! The pine trees scene (feature `pinetree`, Evani.commons column 98,
//! 2026-11-25): the procedural library's photoreal pines, the reference's
//! group of three (the asset's default `grove`), built from their blocks (the
//! pine bark and pine needles blocks' own paints), in the engine's realism
//! studio, lit and framed as their reference picture: an even warm grey
//! sweep, a soft key light from the front left, the camera a little above
//! the ground and level, the tall tree from its roots to its leader filling
//! the frame's height. Adapted from the oak trees scene (src/oaktree.rs),
//! in whose slot it runs.
//!
//! `kit.proc_field.pinetree_view`: 0 the reference's framing, 1 the tall
//! tree's trunk foot and lowest boughs close up, 2 a bough's needle tufts
//! close up. The light, backdrop and floor stay the same in every view.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_render::{MeshId, MeshInstance, RenderWorld};

/// The asset the scene shows.
pub const ASSET: &str = "trees-pine-trees";

/// The key light's elevation and azimuth (degrees; azimuth from +z towards
/// +x): from in front and to the camera's left, as the reference's lit left
/// sides and the shadows falling right and back show.
pub const SUN: (f32, f32) = (36.0, -86.0);

/// The studio's backdrop and floor (linear), a warm mid grey as the
/// reference's sweep (about 119, 114, 112 drawn).
const BACKDROP: [f32; 3] = [0.326, 0.306, 0.297];
const FLOOR: [f32; 4] = [0.316, 0.298, 0.29, 1.0];

#[derive(Debug, Clone, Copy)]
pub struct PineTree {
    view: F32Param,
    /// The view the scene was last set up for (NaN: not yet).
    set_for: f32,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.pinetree_view", 0.0)
            .range(0.0, 2.0)
            .step(1.0)
            .describe("The pine trees' view: 0 the reference's framing, 1 the trunk foot close up, 2 a bough's needle tufts close up"),
    )?;
    kit.resource(PineTree {
        view,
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

/// The camera for each view (the tall pine's foot at the origin, 14 m tall
/// by default; the other two behind it, left and right).
pub fn pose(view: f32) -> CameraPose {
    if view > 1.5 {
        // Needle tufts on a low bough's outer half, from in front and a
        // little below.
        CameraPose {
            eye: [-1.2, 4.6, 6.0],
            target: [-1.9, 4.9, 1.2],
            up: [0.0, 1.0, 0.0],
            fov_y_deg: 30.0,
        }
    } else if view > 0.5 {
        // The trunk's foot, its roots and the lowest boughs.
        CameraPose {
            eye: [-0.6, 2.2, 8.5],
            target: [0.0, 2.3, 0.0],
            up: [0.0, 1.0, 0.0],
            fov_y_deg: 36.0,
        }
    } else {
        // The reference's framing: a little above the ground, level.
        CameraPose {
            eye: [0.2, 6.0, 29.5],
            target: [0.2, 6.6, 0.0],
            up: [0.0, 1.0, 0.0],
            fov_y_deg: 30.0,
        }
    }
}

pub fn draw(world: &mut World) {
    let mut o = *world.res::<PineTree>();
    let view = world.res::<ParamRegistry>().f32(o.view).round();
    if view != o.set_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        // The engine's studio, then the reference's light.
        let _ = evani_procedural::studio::apply(&mut reg);
        // A studio picture holds every effect: adaptive quality may not shed
        // the shadows on a busy machine. Dev scene only.
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        let (el, az) = (SUN.0.to_radians(), SUN.1.to_radians());
        set(
            &mut reg,
            "render.light.direction",
            ParamValue::Vec3([el.cos() * az.sin(), el.sin(), el.cos() * az.cos()]),
        );
        set(
            &mut reg,
            "render.light.color",
            ParamValue::Color([1.0, 0.97, 0.93]),
        );
        set(&mut reg, "render.light.intensity", ParamValue::F32(2.6));
        set(
            &mut reg,
            "render.ambient",
            ParamValue::Color([0.35, 0.345, 0.34]),
        );
        // A large soft key (a studio softbox): wide penumbrae, the shadows
        // filled so the floor under the crowns stays light.
        set(
            &mut reg,
            "look.stylizedpbr.pcss_light_deg",
            ParamValue::F32(16.0),
        );
        set(
            &mut reg,
            "look.stylizedpbr.pcss_search",
            ParamValue::F32(30.0),
        );
        set(&mut reg, "fx.shadows.strength", ParamValue::F32(0.7));
        // Screen-space occlusion darkens the crowns' insides.
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.9));
        set(
            &mut reg,
            "render.sky.horizon",
            ParamValue::Color([1.1, 1.08, 1.05]),
        );
        set(
            &mut reg,
            "render.sky.ground",
            ParamValue::Color([0.72, 0.7, 0.68]),
        );
        set(&mut reg, "render.exposure", ParamValue::F32(0.7));
        // The studio's seamless warm grey.
        set(&mut reg, "render.clear_color", ParamValue::Color(BACKDROP));
        // Rough bark and needles reflect little of the studio.
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.2));
        let d = pose(0.0);
        let dist = (0..3)
            .map(|k| (d.eye[k] - d.target[k]).powi(2))
            .sum::<f32>()
            .sqrt();
        set(
            &mut reg,
            "look.stylizedpbr.haze_near",
            ParamValue::F32(dist * 1.6),
        );
        set(
            &mut reg,
            "look.stylizedpbr.haze_far",
            ParamValue::F32(dist * 4.0),
        );
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(70.0));
        drop(reg);
        o.set_for = view;
        *world.res_mut::<PineTree>() = o;
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && s.placements.is_empty()
    {
        s.place(ASSET, [0.0, 0.0, 0.0]);
    }
    let floor = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = pose(view);
    // The reference's floor: a smooth warm grey, the sweep's own.
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.002, 0.0]);
    f.scale = [600.0, 1.0, 600.0];
    f.material = floor;
    f.color = FLOOR;
    rw.draw_mesh(f);
}
