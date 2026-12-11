// evani-block slot: pebbles 19500
// evani-block feature: gcypress
// The Gothic cypress's scene (feature `gcypress`, Evani.commons column 195,
// Gothic Hand-Drawn; it turns on `pebbles` and with it the floor pass).

//! The Gothic cypress's live scene (feature `gcypress`, Evani.commons
//! column 195, Gothic Hand-Drawn, 2026-12-03): the procedural library's
//! cypress (`trees-cypress-trees`) on a plain grey studio set under its
//! reference picture's camera and light (a studio still in portrait: the
//! whole tree from a little above its foot, a soft key from above on the
//! right, a cold blue-grey sweep), with the engine's ink outline on every
//! edge, so it can be tuned and shot beside the reference. Adapted from the
//! Gothic boulders' scene (src/gboulders.rs, column 194); in the pebbles'
//! scene slot, whose floor pass it shares.
//!
//! `kit.proc_field.gcypress_view`: 0 the reference's view, 1 a close-up of
//! the clumps half way up, 2 the foot (the trunk, its roots and the mound),
//! 3 the tip.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_procedural_lib::cypress_gothic as tree;
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct Gcypress {
    view: F32Param,
    yaw: F32Param,
    el: F32Param,
    dist: F32Param,
    fov: F32Param,
    aim: F32Param,
    aim_x: F32Param,
    sun: F32Param,
    sun_el: F32Param,
    soft: F32Param,
    light: F32Param,
    fill: F32Param,
    cool: F32Param,
    exposure: F32Param,
    wrap: F32Param,
    room: F32Param,
    shade: F32Param,
    ink: F32Param,
    line: F32Param,
    crease: F32Param,
    depth: F32Param,
    floor: Vec3Param,
    backdrop: Vec3Param,
    /// The set-up the scene last applied (NaN: not yet).
    set_for: f32,
    /// Frames the set-up is still applied on (a tier change puts the
    /// effects back to the tier's own list, the ink outline off).
    again: u32,
}

/// The floor's colour by default (drawn at twice it) and the backdrop
/// behind its far edge: the reference's cold blue-grey.
const FLOOR: [f32; 3] = [0.185, 0.193, 0.235];
const BACKDROP: [f32; 3] = [0.378, 0.388, 0.436];
/// The reference view: heading (degrees from +z towards +x), elevation
/// (degrees), distance (m), vertical field of view (degrees) and the height
/// the camera looks at (m).
const YAW: f32 = -25.0;
const EL: f32 = 9.0;
const DIST: f32 = 45.0;
const FOV: f32 = 20.0;
const AIM: f32 = 4.6;
/// Where across the tree the camera looks (m from its middle).
const AIM_X: f32 = 0.0;
/// The key light's heading off the camera's (degrees; positive from the
/// right) and elevation, its size (degrees) and strength, and the fill.
const SUN: f32 = 40.0;
const SUN_EL: f32 = 66.0;
const SOFT: f32 = 9.0;
const LIGHT: f32 = 1.6;
const FILL: f32 = 0.5;
/// How cool the fill is (0: neutral).
const COOL: f32 = 0.3;
const EXPOSURE: f32 = 0.6;
const WRAP: f32 = 0.35;
/// The room's own light on the tree (the image-based fill) and how dark
/// its shadow on the floor is.
const ROOM: f32 = 0.5;
const SHADE: f32 = 0.75;
/// The ink outline: how dark, how wide (px), how readily a crease is
/// drawn and how readily a step in depth.
const INK: f32 = 0.95;
const LINE: f32 = 2.0;
const CREASE: f32 = 1.2;
const DEPTH: f32 = 5.0;

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let f = |name: &str, v: f32, lo: f32, hi: f32, what: &str| {
        ParamDef::f32(name, v).range(lo, hi).describe(what)
    };
    let view = kit.param_f32(
        f("kit.proc_field.gcypress_view", 0.0, 0.0, 3.0, "0 the cypress's reference view, 1 the clumps half way up, 2 the foot: trunk, roots and mound, 3 the tip").step(1.0),
    )?;
    let yaw = kit.param_f32(f(
        "kit.proc_field.gcypress_yaw",
        YAW,
        -180.0,
        180.0,
        "The camera's heading round the tree (degrees from +z towards +x)",
    ))?;
    let el = kit.param_f32(f(
        "kit.proc_field.gcypress_el",
        EL,
        -5.0,
        85.0,
        "The reference view's elevation (degrees above the floor)",
    ))?;
    let dist = kit.param_f32(f(
        "kit.proc_field.gcypress_dist",
        DIST,
        0.5,
        150.0,
        "The reference view's distance from its aim (m)",
    ))?;
    let fov = kit.param_f32(f(
        "kit.proc_field.gcypress_fov",
        FOV,
        4.0,
        60.0,
        "The reference view's vertical field of view (degrees)",
    ))?;
    let aim = kit.param_f32(f(
        "kit.proc_field.gcypress_aim",
        AIM,
        0.0,
        20.0,
        "The height the reference view looks at (m)",
    ))?;
    let aim_x = kit.param_f32(f(
        "kit.proc_field.gcypress_aim_x",
        AIM_X,
        -4.0,
        4.0,
        "Where across the tree the reference view looks (m from its middle)",
    ))?;
    let sun = kit.param_f32(f(
        "kit.proc_field.gcypress_sun",
        SUN,
        -180.0,
        180.0,
        "The key light's heading off the camera's (degrees; positive from the right)",
    ))?;
    let sun_el = kit.param_f32(f(
        "kit.proc_field.gcypress_sun_el",
        SUN_EL,
        10.0,
        85.0,
        "The key light's elevation (degrees)",
    ))?;
    let soft = kit.param_f32(f(
        "kit.proc_field.gcypress_soft",
        SOFT,
        1.0,
        20.0,
        "The key light's size: how soft the tree's shadows are (degrees)",
    ))?;
    let light = kit.param_f32(f(
        "kit.proc_field.gcypress_light",
        LIGHT,
        0.0,
        8.0,
        "The key light's strength",
    ))?;
    let fill = kit.param_f32(f(
        "kit.proc_field.gcypress_fill",
        FILL,
        0.0,
        3.0,
        "The studio's even fill light",
    ))?;
    let cool = kit.param_f32(f(
        "kit.proc_field.gcypress_cool",
        COOL,
        0.0,
        1.0,
        "How cool the fill light is (0: neutral)",
    ))?;
    let exposure = kit.param_f32(f(
        "kit.proc_field.gcypress_exposure",
        EXPOSURE,
        0.05,
        4.0,
        "The camera's exposure",
    ))?;
    let wrap = kit.param_f32(f(
        "kit.proc_field.gcypress_wrap",
        WRAP,
        0.0,
        1.0,
        "How far the key light wraps round into the shade (the look's wrap)",
    ))?;
    let room = kit.param_f32(f(
        "kit.proc_field.gcypress_room",
        ROOM,
        0.0,
        2.0,
        "The room's own light on the tree (the image-based fill)",
    ))?;
    let shade = kit.param_f32(f(
        "kit.proc_field.gcypress_shade",
        SHADE,
        0.0,
        1.0,
        "How dark the tree's shadows are",
    ))?;
    let ink = kit.param_f32(f(
        "kit.proc_field.gcypress_ink",
        INK,
        0.0,
        1.0,
        "How dark the ink outlines are",
    ))?;
    let line = kit.param_f32(f(
        "kit.proc_field.gcypress_line",
        LINE,
        0.0,
        4.0,
        "The ink outline's width (px)",
    ))?;
    let crease = kit.param_f32(f(
        "kit.proc_field.gcypress_crease",
        CREASE,
        0.0,
        3.0,
        "How readily the ink draws a crease between two faces",
    ))?;
    let depth = kit.param_f32(f(
        "kit.proc_field.gcypress_depth",
        DEPTH,
        0.0,
        20.0,
        "How readily the ink draws a step in depth",
    ))?;
    let floor = kit.param_vec3(
        ParamDef::color("kit.proc_field.gcypress_floor", FLOOR)
            .describe("The studio floor's colour under the tree"),
    )?;
    let backdrop = kit.param_vec3(
        ParamDef::color("kit.proc_field.gcypress_backdrop", BACKDROP)
            .describe("The studio backdrop's colour behind the floor"),
    )?;
    kit.resource(Gcypress {
        view,
        yaw,
        el,
        dist,
        fov,
        aim,
        aim_x,
        sun,
        sun_el,
        soft,
        light,
        fill,
        cool,
        exposure,
        wrap,
        room,
        shade,
        ink,
        line,
        crease,
        depth,
        floor,
        backdrop,
        set_for: f32::NAN,
        again: 0,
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
    let mut g = *world.res::<Gcypress>();
    let (k, floor, backdrop) = {
        let reg = world.res::<ParamRegistry>();
        (
            [
                reg.f32(g.view).round().clamp(0.0, 3.0),
                reg.f32(g.yaw),
                reg.f32(g.el),
                reg.f32(g.dist),
                reg.f32(g.fov),
                reg.f32(g.aim),
                reg.f32(g.aim_x),
                reg.f32(g.sun),
                reg.f32(g.sun_el),
                reg.f32(g.soft),
                reg.f32(g.light),
                reg.f32(g.fill),
                reg.f32(g.cool),
                reg.f32(g.exposure),
                reg.f32(g.wrap),
                reg.f32(g.room),
                reg.f32(g.shade),
                reg.f32(g.ink),
                reg.f32(g.line),
                reg.f32(g.crease),
                reg.f32(g.depth),
            ],
            reg.vec3(g.floor),
            reg.vec3(g.backdrop),
        )
    };
    let [
        view,
        yaw,
        el,
        dist,
        fov,
        aim,
        aim_x,
        sun,
        sun_el,
        soft,
        light,
        fill,
        cool,
        exposure,
        wrap,
        room,
        shade,
        ink,
        line,
        crease,
        depth,
    ] = k;
    // The tree's height: the close views scale with it.
    let z = tree::HEIGHT;
    let (cam, off) = match view as u32 {
        1 => (
            orbit(yaw + 10.0, 10.0, 0.5 * z, [0.0, 0.45 * z, 0.0], 30.0),
            0.5 * z,
        ),
        2 => (
            orbit(yaw - 5.0, 14.0, 0.42 * z, [0.0, 0.06 * z, 0.0], 30.0),
            0.42 * z,
        ),
        3 => (
            orbit(yaw + 20.0, 12.0, 0.4 * z, [0.0, 0.86 * z, 0.0], 30.0),
            0.4 * z,
        ),
        _ => (orbit(yaw, el, dist, [aim_x, aim, 0.0], fov), dist),
    };
    // Set up again whenever the view, a light knob or the backdrop changes.
    let key = k
        .iter()
        .enumerate()
        .fold(0.0f32, |a, (i, v)| a + v * (1.0 + i as f32 * 0.37))
        + backdrop[0] * 17.0
        + backdrop[1] * 19.0
        + backdrop[2] * 23.0;
    // A tier change puts the effects back to the tier's own list (the ink off).
    let key = key
        + world
            .try_res::<Tiers>()
            .map_or(0.0, |t| t.active_index() as f32 * 13.7);
    if key != g.set_for {
        g.again = 4;
    }
    if g.again > 0 {
        g.again -= 1;
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key from above on the left, a broad cool fill.
        let (e, az) = (sun_el.to_radians(), (yaw + sun).to_radians());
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
        set(&mut reg, "render.light.intensity", ParamValue::F32(light));
        set(
            &mut reg,
            "render.ambient",
            ParamValue::Color([fill * (1.0 - 0.1 * cool), fill, fill * (1.0 + 0.16 * cool)]),
        );
        // Only the tight corners darken: the gaps between the clumps.
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.6));
        set(&mut reg, "render.ao.radius", ParamValue::F32(0.08));
        set(
            &mut reg,
            "render.sky.horizon",
            ParamValue::Color([0.8, 0.8, 0.8]),
        );
        set(
            &mut reg,
            "render.sky.ground",
            ParamValue::Color([0.45, 0.45, 0.45]),
        );
        set(
            &mut reg,
            "render.shadow_tint_strength",
            ParamValue::F32(0.0),
        );
        // Matt foliage and bark, a wash drawing's: no mirror of the room,
        // hardly a glint.
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.05));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.2));
        set(&mut reg, "look.stylizedpbr.spec", ParamValue::F32(0.15));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(room));
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.05));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.saturation", ParamValue::F32(1.0));
        set(&mut reg, "render.clear_color", ParamValue::Color(backdrop));
        // The seamless sweep: the floor fades into the backdrop behind.
        set(
            &mut reg,
            "look.stylizedpbr.haze_near",
            ParamValue::F32(off + 6.0),
        );
        set(
            &mut reg,
            "look.stylizedpbr.haze_far",
            ParamValue::F32(off + 40.0),
        );
        // The reference's backdrop darkens a little to its corners.
        set(&mut reg, "fx.vignette.intensity", ParamValue::F32(0.05));
        set(&mut reg, "fx.vignette.radius", ParamValue::F32(0.8));
        set(&mut reg, "fx.vignette.softness", ParamValue::F32(0.9));
        set(&mut reg, "fx.vignette.roundness", ParamValue::F32(0.6));
        // A shadow box round the tree and its shadow on the floor.
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(off + 14.0));
        set(&mut reg, "fx.shadows.strength", ParamValue::F32(shade));
        set(
            &mut reg,
            "look.stylizedpbr.pcss_light_deg",
            ParamValue::F32(soft),
        );
        set(
            &mut reg,
            "look.stylizedpbr.pcss_search",
            ParamValue::F32(24.0),
        );
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(wrap));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        // The ink: drawn lines on every edge the depth and the faces show.
        set(&mut reg, "fx.outline.enabled", ParamValue::Bool(ink > 0.0));
        set(&mut reg, "fx.outline.thickness", ParamValue::F32(line));
        set(&mut reg, "fx.outline.strength", ParamValue::F32(ink));
        set(&mut reg, "fx.outline.crease", ParamValue::F32(crease));
        set(
            &mut reg,
            "fx.outline.depth_sensitivity",
            ParamValue::F32(depth),
        );
        set(
            &mut reg,
            "fx.outline.color",
            ParamValue::Color([0.012, 0.013, 0.02]),
        );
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
            ParamValue::F32(0.03),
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
        *world.res_mut::<Gcypress>() = g;
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && s.placements.is_empty()
    {
        s.place("trees-cypress-trees", [0.0, 0.0, 0.0]);
    }
    let stone = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.002, 0.0]);
    f.scale = [40000.0, 1.0, 40000.0];
    f.material = stone;
    f.color = [floor[0] * 2.0, floor[1] * 2.0, floor[2] * 2.0, 1.0];
    rw.draw_mesh(f);
}
