// evani-block slot: pebbles 290
// evani-block feature: gleafoak
// evani-block run: all(feature = "gleafoak", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak", feature = "foam", feature = "hedgerow", feature = "scar", feature = "croad", feature = "sandbeach", feature = "dgrate", feature = "steelrail", feature = "epoles", feature = "bicycle", feature = "bollards", feature = "asphaltcracked", feature = "vines", feature = "gwall", feature = "flagstonepaving")))
// The Gothic oak leaves' scene (feature `gleafoak`, Evani.commons column
// 207, Gothic Hand-Drawn; it turns on `pebbles` and with it the floor pass).

//! The Gothic oak leaves' live scene (feature `gleafoak`, Evani.commons
//! column 207, Gothic Hand-Drawn, 2026-12-03): the procedural library's cut
//! sprig of oak leaves drawn in ink (`evani_procedural_lib::oak_leaves_gothic`,
//! the catalogue's `leaf.oak` with its pen work as real geometry) hung
//! before a plain cold grey ground under its reference picture's camera and
//! light (a studio still: the whole sprig in frame, seen from the front and
//! a little above through a long lens, its cut stub at the upper right, a
//! soft key from the upper left, no floor in view), with the engine's ink
//! outline on every edge, so it can be tuned and shot beside the reference.
//! Adapted from the Gothic cracked asphalt's scene (src/asphaltcracked.rs,
//! column 164); the sprig is drawn as one model the scene builds itself
//! (the material has no library asset to place), hung `LIFT` over the floor
//! so the floor falls out of frame and the ground behind is the backdrop.
//!
//! `kit.proc_field.gleafoak_view`: 0 the reference's view, 1 a close-up of
//! the big middle leaf's lobes and veins, 2 the twig's stub and knots from
//! the right.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_procedural_lib::oak_leaves_gothic as oak;
use evani_render::RenderWorld;
use evani_render::model::{ModelId, ModelInstance, Models};

#[derive(Debug, Clone, Copy)]
pub struct GLeafOak {
    view: F32Param,
    yaw: F32Param,
    el: F32Param,
    dist: F32Param,
    fov: F32Param,
    aim: Vec3Param,
    sun: F32Param,
    sun_el: F32Param,
    soft: F32Param,
    light: F32Param,
    fill: F32Param,
    cool: F32Param,
    exposure: F32Param,
    wrap: F32Param,
    room: F32Param,
    ink: F32Param,
    line: F32Param,
    crease: F32Param,
    depth: F32Param,
    backdrop: Vec3Param,
    gain: F32Param,
    pen: F32Param,
    curl: F32Param,
    seed: F32Param,
    /// The set-up the scene last applied (NaN: not yet).
    set_for: f32,
    /// Frames the set-up is still applied on (a tier change puts the
    /// effects back to the tier's own list, the ink outline off).
    again: u32,
    /// The sprig's model once built, what it was built for and how many
    /// have been built.
    model: Option<ModelId>,
    built_for: f32,
    built: u32,
}

/// How high the sprig hangs over the floor (m): the floor falls below the
/// frame and the ground behind the sprig is the backdrop alone.
const LIFT: f32 = 0.6;
/// The backdrop: the reference's plain cold grey.
const BACKDROP: [f32; 3] = [0.3, 0.315, 0.36];
/// The reference view: heading (degrees from +z towards +x), elevation
/// (degrees), distance (m), vertical field of view (degrees: a long lens)
/// and the point the camera looks at (m, on the sprig as the library lays
/// it out: the picture's middle).
const YAW: f32 = 0.0;
const EL: f32 = 6.0;
const DIST: f32 = 0.74;
const FOV: f32 = 20.0;
const AIM: [f32; 3] = [0.0, oak::MIDDLE, 0.0];
/// The key light's heading off the camera's (degrees; negative from the
/// left) and elevation, its size (degrees) and strength, and the fill.
const SUN: f32 = -38.0;
const SUN_EL: f32 = 52.0;
const SOFT: f32 = 10.0;
const LIGHT: f32 = 3.2;
const FILL: f32 = 0.25;
/// How cool the fill is (0: neutral).
const COOL: f32 = 0.0;
const EXPOSURE: f32 = 0.7;
const WRAP: f32 = 0.2;
/// The room's own light on the sprig (the image-based fill).
const ROOM: f32 = 0.15;
/// The ink outline: how dark, how wide (px), how readily a crease is drawn
/// and how readily a step in depth.
const INK: f32 = 0.95;
const LINE: f32 = 2.8;
const CREASE: f32 = 1.2;
const DEPTH: f32 = 6.0;

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let f = |name: &str, v: f32, lo: f32, hi: f32, what: &str| {
        ParamDef::f32(name, v).range(lo, hi).describe(what)
    };
    let look = oak::Look::DEFAULT;
    let view = kit.param_f32(f("kit.proc_field.gleafoak_view", 0.0, 0.0, 2.0, "0 the Gothic oak leaves' reference view, 1 a close-up of the big middle leaf's lobes and veins, 2 the twig's stub and knots from the right").step(1.0))?;
    let yaw = kit.param_f32(f(
        "kit.proc_field.gleafoak_yaw",
        YAW,
        -180.0,
        180.0,
        "The camera's heading round its aim (degrees from +z towards +x)",
    ))?;
    let el = kit.param_f32(f(
        "kit.proc_field.gleafoak_el",
        EL,
        -30.0,
        85.0,
        "The reference view's elevation (degrees)",
    ))?;
    let dist = kit.param_f32(f(
        "kit.proc_field.gleafoak_dist",
        DIST,
        0.2,
        4.0,
        "The reference view's distance from its aim (m)",
    ))?;
    let fov = kit.param_f32(f(
        "kit.proc_field.gleafoak_fov",
        FOV,
        4.0,
        60.0,
        "The reference view's vertical field of view (degrees)",
    ))?;
    let aim = kit.param_vec3(
        ParamDef::vec3("kit.proc_field.gleafoak_aim", AIM)
            .describe("The point the reference view looks at, on the sprig as laid out (m)"),
    )?;
    let sun = kit.param_f32(f(
        "kit.proc_field.gleafoak_sun",
        SUN,
        -180.0,
        180.0,
        "The key light's heading off the camera's (degrees; positive from the right)",
    ))?;
    let sun_el = kit.param_f32(f(
        "kit.proc_field.gleafoak_sun_el",
        SUN_EL,
        10.0,
        85.0,
        "The key light's elevation (degrees)",
    ))?;
    let soft = kit.param_f32(f(
        "kit.proc_field.gleafoak_soft",
        SOFT,
        1.0,
        20.0,
        "The key light's size: how soft the leaves' shadows are (degrees)",
    ))?;
    let light = kit.param_f32(f(
        "kit.proc_field.gleafoak_light",
        LIGHT,
        0.0,
        8.0,
        "The key light's strength",
    ))?;
    let fill = kit.param_f32(f(
        "kit.proc_field.gleafoak_fill",
        FILL,
        0.0,
        3.0,
        "The studio's even fill light",
    ))?;
    let cool = kit.param_f32(f(
        "kit.proc_field.gleafoak_cool",
        COOL,
        0.0,
        1.0,
        "How cool the fill light is (0: neutral)",
    ))?;
    let exposure = kit.param_f32(f(
        "kit.proc_field.gleafoak_exposure",
        EXPOSURE,
        0.05,
        4.0,
        "The camera's exposure",
    ))?;
    let wrap = kit.param_f32(f(
        "kit.proc_field.gleafoak_wrap",
        WRAP,
        0.0,
        1.0,
        "How far the key light wraps round into the shade (the look's wrap)",
    ))?;
    let room = kit.param_f32(f(
        "kit.proc_field.gleafoak_room",
        ROOM,
        0.0,
        2.0,
        "The room's own light on the sprig (the image-based fill)",
    ))?;
    let ink = kit.param_f32(f(
        "kit.proc_field.gleafoak_ink",
        INK,
        0.0,
        1.0,
        "How dark the ink outlines are",
    ))?;
    let line = kit.param_f32(f(
        "kit.proc_field.gleafoak_line",
        LINE,
        0.0,
        4.0,
        "The ink outline's width (px)",
    ))?;
    let crease = kit.param_f32(f(
        "kit.proc_field.gleafoak_crease",
        CREASE,
        0.0,
        3.0,
        "How readily the ink draws a crease between two faces",
    ))?;
    let depth = kit.param_f32(f(
        "kit.proc_field.gleafoak_depth",
        DEPTH,
        0.0,
        20.0,
        "How readily the ink draws a step in depth",
    ))?;
    let backdrop = kit.param_vec3(
        ParamDef::color("kit.proc_field.gleafoak_backdrop", BACKDROP)
            .describe("The plain grey ground behind the sprig"),
    )?;
    let gain = kit.param_f32(f(
        "kit.proc_field.gleafoak_gain",
        look.gain,
        0.2,
        3.0,
        "A multiplier on every tone of the sprig",
    ))?;
    let pen = kit.param_f32(f(
        "kit.proc_field.gleafoak_pen",
        look.pen,
        0.0,
        1.5,
        "How much pen work (veins, hatching, flecks) is drawn",
    ))?;
    let curl = kit.param_f32(f(
        "kit.proc_field.gleafoak_curl",
        look.curl,
        0.0,
        2.0,
        "How far each lobe's end hooks forward",
    ))?;
    let seed = kit.param_f32(
        f(
            "kit.proc_field.gleafoak_seed",
            oak::SEED as f32,
            0.0,
            9999.0,
            "The sprig's seed",
        )
        .step(1.0),
    )?;
    kit.resource(GLeafOak {
        view,
        yaw,
        el,
        dist,
        fov,
        aim,
        sun,
        sun_el,
        soft,
        light,
        fill,
        cool,
        exposure,
        wrap,
        room,
        ink,
        line,
        crease,
        depth,
        backdrop,
        gain,
        pen,
        curl,
        seed,
        set_for: f32::NAN,
        again: 0,
        model: None,
        built_for: f32::NAN,
        built: 0,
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

/// The sprig's model: built from the library for the seed and the look and
/// handed to the models (again when either changes).
fn model(world: &mut World, seed: f32, look: &oak::Look) -> Option<ModelId> {
    let mut g = *world.res::<GLeafOak>();
    let key = seed + look.gain * 3.1 + look.pen * 7.3 + look.curl * 11.9;
    if g.model.is_none() || g.built_for != key {
        let parts = oak::sprig_with(seed as u32, 1.0, look);
        let surfaced: Vec<_> = parts
            .iter()
            .filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice())))
            .collect();
        let bytes = evani_procedural::surface::glb_given(&surfaced)?;
        let mut models = world.try_res_mut::<Models>()?;
        g.model = Some(models.add_glb(
            &format!("procedural/leaves-oak-gothic-{}.glb", g.built),
            &bytes,
        ));
        drop(models);
        g.built_for = key;
        g.built += 1;
        *world.res_mut::<GLeafOak>() = g;
    }
    g.model
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<GLeafOak>();
    let (k, aim, backdrop, look, seed) = {
        let reg = world.res::<ParamRegistry>();
        (
            [
                reg.f32(g.view).round().clamp(0.0, 2.0),
                reg.f32(g.yaw),
                reg.f32(g.el),
                reg.f32(g.dist),
                reg.f32(g.fov),
                reg.f32(g.sun),
                reg.f32(g.sun_el),
                reg.f32(g.soft),
                reg.f32(g.light),
                reg.f32(g.fill),
                reg.f32(g.cool),
                reg.f32(g.exposure),
                reg.f32(g.wrap),
                reg.f32(g.room),
                reg.f32(g.ink),
                reg.f32(g.line),
                reg.f32(g.crease),
                reg.f32(g.depth),
            ],
            reg.vec3(g.aim),
            reg.vec3(g.backdrop),
            oak::Look {
                gain: reg.f32(g.gain),
                pen: reg.f32(g.pen),
                curl: reg.f32(g.curl),
            },
            reg.f32(g.seed).round(),
        )
    };
    let [
        view,
        yaw,
        el,
        dist,
        fov,
        sun,
        sun_el,
        soft,
        light,
        fill,
        cool,
        exposure,
        wrap,
        room,
        ink,
        line,
        crease,
        depth,
    ] = k;
    let hung = |p: [f32; 3]| [p[0], p[1] + LIFT, p[2]];
    let cam = match view as u32 {
        1 => orbit(
            yaw - 8.0,
            10.0,
            0.3,
            hung([-0.06, oak::MIDDLE - 0.06, 0.02]),
            20.0,
        ),
        2 => orbit(
            yaw + 38.0,
            18.0,
            0.28,
            hung([0.08, oak::MIDDLE + 0.07, 0.0]),
            20.0,
        ),
        _ => orbit(yaw, el, dist, hung(aim), fov),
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
        // A soft key from the upper left, a broad cool fill.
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
        // The shade between the leaves and under the curled lobes.
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.8));
        set(&mut reg, "render.ao.radius", ParamValue::F32(0.02));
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
        // Matt leaves, an ink drawing's: hardly a glint.
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.03));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.2));
        set(&mut reg, "look.stylizedpbr.spec", ParamValue::F32(0.12));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(room));
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.03));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.saturation", ParamValue::F32(1.0));
        set(&mut reg, "render.clear_color", ParamValue::Color(backdrop));
        // No haze over the sprig: it hangs in an empty grey room.
        set(
            &mut reg,
            "look.stylizedpbr.haze_near",
            ParamValue::F32(dist + 3.0),
        );
        set(
            &mut reg,
            "look.stylizedpbr.haze_far",
            ParamValue::F32(dist + 6.0),
        );
        // The reference's ground darkens a little to its corners.
        set(&mut reg, "fx.vignette.intensity", ParamValue::F32(0.04));
        set(&mut reg, "fx.vignette.radius", ParamValue::F32(0.75));
        set(&mut reg, "fx.vignette.softness", ParamValue::F32(0.9));
        set(&mut reg, "fx.vignette.roundness", ParamValue::F32(0.6));
        // A small shadow box: the sprig is a third of a metre across, and
        // its leaves shade the ones behind them.
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(dist + 0.6));
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0001));
        set(
            &mut reg,
            "fx.shadows.normal_offset",
            ParamValue::F32(0.0006),
        );
        set(&mut reg, "fx.shadows.strength", ParamValue::F32(0.75));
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
        // No floor: the sprig hangs before the backdrop alone.
        set(
            &mut reg,
            "kit.proc_field.facet_floor.on",
            ParamValue::Bool(false),
        );
        drop(reg);
        // Nothing of the library is placed: the sprig is drawn below.
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        *world.res_mut::<GLeafOak>() = g;
    }
    if let Some(id) = model(world, seed, &look)
        && let Some(mut models) = world.try_res_mut::<Models>()
    {
        models.draw(ModelInstance::new(id, [0.0, LIFT, 0.0]));
    }
    world.res_mut::<RenderWorld>().camera = cam;
}
