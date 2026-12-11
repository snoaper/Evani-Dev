// evani-block slot: office 60
// evani-block feature: gbalcony
// evani-block run: feature = "gbalcony"
// The Gothic balcony's scene (feature `gbalcony`, Evani.commons column 171,
// Gothic Hand-Drawn): in the office building's slot, as the townhouses',
// its own camera, light, ink and placement.

//! The Gothic balcony's live scene (feature `gbalcony`, Evani.commons column
//! 171, Gothic Hand-Drawn, 2026-12-02): the procedural library's balcony
//! (`architecture-balconies`, crate::balcony_gothic: a stone balcony on a
//! piece of wall drawn in ink and wash) on a plain grey studio set under its
//! reference picture's camera and light (a studio still: the whole piece in
//! frame, three-quarter from its front right and a little above through a
//! long lens, a soft key from the upper left, one neutral grey behind and
//! under it), with the engine's ink outline on every edge. In the office
//! building's slot (its modules, its floor pass); set up as the Gothic
//! apartment building's scene (column 170).
//!
//! `kit.proc_field.gbalcony_view`: 0 the reference's view, 1 the fins, their
//! pendants and arches from low down, 2 the corner pier, its pinnacle and
//! the balustrade, 3 the window and the wall from the front left.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct GBalcony {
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
    shade: F32Param,
    occlude: F32Param,
    ink: F32Param,
    line: F32Param,
    crease: F32Param,
    floor: Vec3Param,
    backdrop: Vec3Param,
    /// The set-up the scene last applied (NaN: not yet).
    set_for: f32,
    /// Frames the set-up is still applied on (a tier change puts the
    /// effects back to the tier's own list, the ink outline off).
    again: u32,
}

/// The floor's colour by default (drawn at twice it) and the backdrop
/// behind its far edge: the reference's one cold neutral grey.
const FLOOR: [f32; 3] = [0.110, 0.111, 0.119];
const BACKDROP: [f32; 3] = [0.3026, 0.3063, 0.3295];
/// The reference view: heading (degrees from +z towards +x), elevation
/// (degrees), distance (m), vertical field of view (degrees: a long lens)
/// and the point the camera looks at (m).
const YAW: f32 = 40.0;
const EL: f32 = 11.0;
const DIST: f32 = 24.2;
const FOV: f32 = 15.5;
const AIM: [f32; 3] = [0.05, 3.0, 0.75];
/// The key light's heading off the camera's (degrees; negative: from the
/// left) and elevation, its size (degrees) and strength, and the fill.
const SUN: f32 = -42.0;
const SUN_EL: f32 = 60.0;
const SOFT: f32 = 8.0;
const LIGHT: f32 = 1.7;
const FILL: f32 = 1.6;
/// How cool the fill is (0: neutral).
const COOL: f32 = 0.7;
const EXPOSURE: f32 = 0.95;
const WRAP: f32 = 0.35;
/// The room's own light on the building (the image-based fill), how dark its
/// shadows are and how dark its corners.
const ROOM: f32 = 0.8;
const SHADE: f32 = 0.5;
const OCCLUDE: f32 = 0.7;
/// The ink outline: how dark, how wide (px) and how readily a crease is
/// drawn.
const INK: f32 = 0.9;
const LINE: f32 = 1.8;
const CREASE: f32 = 1.0;

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let f = |name: &str, v: f32, lo: f32, hi: f32, what: &str| {
        ParamDef::f32(name, v).range(lo, hi).describe(what)
    };
    let view = kit.param_f32(
        f("kit.proc_field.gbalcony_view", 0.0, 0.0, 3.0, "0 the Gothic balcony's reference view, 1 the fins, their pendants and arches from low down, 2 the corner pier, its pinnacle and the balustrade, 3 the window and the wall from the front left").step(1.0),
    )?;
    let yaw = kit.param_f32(f(
        "kit.proc_field.gbalcony_yaw",
        YAW,
        -180.0,
        180.0,
        "The camera's heading round its aim (degrees from +z towards +x)",
    ))?;
    let el = kit.param_f32(f(
        "kit.proc_field.gbalcony_el",
        EL,
        0.0,
        85.0,
        "The reference view's elevation (degrees above the floor)",
    ))?;
    let dist = kit.param_f32(f(
        "kit.proc_field.gbalcony_dist",
        DIST,
        5.0,
        200.0,
        "The reference view's distance from its aim (m)",
    ))?;
    let fov = kit.param_f32(f(
        "kit.proc_field.gbalcony_fov",
        FOV,
        4.0,
        60.0,
        "The reference view's vertical field of view (degrees)",
    ))?;
    let aim = kit.param_vec3(
        ParamDef::vec3("kit.proc_field.gbalcony_aim", AIM)
            .describe("The point the reference view looks at (m)"),
    )?;
    let sun = kit.param_f32(f(
        "kit.proc_field.gbalcony_sun",
        SUN,
        -180.0,
        180.0,
        "The key light's heading off the camera's (degrees; negative from the left)",
    ))?;
    let sun_el = kit.param_f32(f(
        "kit.proc_field.gbalcony_sun_el",
        SUN_EL,
        10.0,
        85.0,
        "The key light's elevation (degrees)",
    ))?;
    let soft = kit.param_f32(f(
        "kit.proc_field.gbalcony_soft",
        SOFT,
        1.0,
        20.0,
        "The key light's size: how soft the shadows are (degrees)",
    ))?;
    let light = kit.param_f32(f(
        "kit.proc_field.gbalcony_light",
        LIGHT,
        0.0,
        8.0,
        "The key light's strength",
    ))?;
    let fill = kit.param_f32(f(
        "kit.proc_field.gbalcony_fill",
        FILL,
        0.0,
        3.0,
        "The studio's even fill light",
    ))?;
    let cool = kit.param_f32(f(
        "kit.proc_field.gbalcony_cool",
        COOL,
        0.0,
        1.0,
        "How cool the fill light is (0: neutral)",
    ))?;
    let exposure = kit.param_f32(f(
        "kit.proc_field.gbalcony_exposure",
        EXPOSURE,
        0.05,
        4.0,
        "The camera's exposure",
    ))?;
    let wrap = kit.param_f32(f(
        "kit.proc_field.gbalcony_wrap",
        WRAP,
        0.0,
        1.0,
        "How far the key light wraps round into the shade (the look's wrap)",
    ))?;
    let room = kit.param_f32(f(
        "kit.proc_field.gbalcony_room",
        ROOM,
        0.0,
        2.0,
        "The room's own light on the building (the image-based fill)",
    ))?;
    let shade = kit.param_f32(f(
        "kit.proc_field.gbalcony_shade",
        SHADE,
        0.0,
        1.0,
        "How dark the building's shadows are",
    ))?;
    let occlude = kit.param_f32(f(
        "kit.proc_field.gbalcony_occlude",
        OCCLUDE,
        0.0,
        1.5,
        "How dark its corners and recesses are (ambient occlusion)",
    ))?;
    let ink = kit.param_f32(f(
        "kit.proc_field.gbalcony_ink",
        INK,
        0.0,
        1.0,
        "How dark the ink outlines are",
    ))?;
    let line = kit.param_f32(f(
        "kit.proc_field.gbalcony_line",
        LINE,
        0.0,
        4.0,
        "The ink outline's width (px)",
    ))?;
    let crease = kit.param_f32(f(
        "kit.proc_field.gbalcony_crease",
        CREASE,
        0.0,
        3.0,
        "How readily the ink draws a crease between two faces",
    ))?;
    let floor = kit.param_vec3(
        ParamDef::color("kit.proc_field.gbalcony_floor", FLOOR)
            .describe("The studio floor's colour under the building"),
    )?;
    let backdrop = kit.param_vec3(
        ParamDef::color("kit.proc_field.gbalcony_backdrop", BACKDROP)
            .describe("The studio backdrop's colour behind the floor"),
    )?;
    kit.resource(GBalcony {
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
        shade,
        occlude,
        ink,
        line,
        crease,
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
    let mut g = *world.res::<GBalcony>();
    let (k, aim, floor, backdrop) = {
        let reg = world.res::<ParamRegistry>();
        (
            [
                reg.f32(g.view).round().clamp(0.0, 3.0),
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
                reg.f32(g.shade),
                reg.f32(g.occlude),
                reg.f32(g.ink),
                reg.f32(g.line),
                reg.f32(g.crease),
            ],
            reg.vec3(g.aim),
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
        occlude,
        ink,
        line,
        crease,
    ] = k;
    let cam = match view as u32 {
        // The fins, their pendants and the arches between them, from low down.
        1 => orbit(yaw - 14.0, 3.0, 13.0, [0.1, 1.25, 1.0], 20.0),
        // The corner pier, its pinnacle and the balustrade.
        2 => orbit(yaw + 4.0, 13.0, 12.0, [1.0, 3.25, 1.5], 20.0),
        // The window and the wall from the front left.
        3 => orbit(yaw - 72.0, 12.0, dist, aim, fov),
        _ => orbit(yaw, el, dist, aim, fov),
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
        // A soft, faintly cool key from the upper left, a broad cool fill: the
        // tops pale, the fronts in half light.
        let (e, az) = (sun_el.to_radians(), (yaw + sun).to_radians());
        set(
            &mut reg,
            "render.light.direction",
            ParamValue::Vec3([e.cos() * az.sin(), e.sin(), e.cos() * az.cos()]),
        );
        set(
            &mut reg,
            "render.light.color",
            ParamValue::Color([0.93, 0.96, 1.0]),
        );
        set(&mut reg, "render.light.intensity", ParamValue::F32(light));
        set(
            &mut reg,
            "render.ambient",
            ParamValue::Color([fill * (1.0 - 0.1 * cool), fill, fill * (1.0 + 0.16 * cool)]),
        );
        set(&mut reg, "render.ao.strength", ParamValue::F32(occlude));
        set(&mut reg, "render.ao.radius", ParamValue::F32(0.6));
        set(
            &mut reg,
            "render.sky.horizon",
            ParamValue::Color([0.8, 0.8, 0.8]),
        );
        set(
            &mut reg,
            "render.sky.ground",
            ParamValue::Color([0.6, 0.6, 0.6]),
        );
        set(
            &mut reg,
            "render.shadow_tint_strength",
            ParamValue::F32(0.0),
        );
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.2));
        set(&mut reg, "look.stylizedpbr.spec", ParamValue::F32(0.0));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(room));
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.0));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.saturation", ParamValue::F32(1.0));
        set(&mut reg, "render.clear_color", ParamValue::Color(backdrop));
        // The seamless sweep: the floor fades into the backdrop behind.
        set(
            &mut reg,
            "look.stylizedpbr.haze_near",
            ParamValue::F32(dist + 12.0),
        );
        set(
            &mut reg,
            "look.stylizedpbr.haze_far",
            ParamValue::F32(dist + 40.0),
        );
        set(
            &mut reg,
            "fx.shadows.distance",
            ParamValue::F32(dist + 16.0),
        );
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
        // The ink: drawn lines on every edge the depth shows.
        set(&mut reg, "fx.outline.enabled", ParamValue::Bool(ink > 0.0));
        set(&mut reg, "fx.outline.thickness", ParamValue::F32(line));
        set(&mut reg, "fx.outline.strength", ParamValue::F32(ink));
        set(&mut reg, "fx.outline.crease", ParamValue::F32(crease));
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
        *world.res_mut::<GBalcony>() = g;
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && s.placements.is_empty()
    {
        s.place("architecture-balconies", [0.0, 0.0, 0.0]);
    }
    let stone = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.002, 0.0]);
    // Wide enough that its far edge stays over the frame at this low view.
    f.scale = [4000.0, 1.0, 4000.0];
    f.material = stone;
    f.color = [floor[0] * 2.0, floor[1] * 2.0, floor[2] * 2.0, 1.0];
    rw.draw_mesh(f);
}
