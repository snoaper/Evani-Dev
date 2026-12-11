// evani-block slot: office 20
// evani-block feature: gtown
// evani-block run: all(feature = "gtown", not(any(feature = "apartment", feature = "gapart", feature = "shopgothic", feature = "gbalcony")))
// The Gothic townhouses' scene (feature `gtown`, Evani.commons column 159,
// Gothic Hand-Drawn): in the photoreal townhouses' slot, the same asset
// generated in art style WK16 under its own camera, light and ink.

//! The Gothic townhouses' live scene (feature `gtown`, Evani.commons column
//! 159, Gothic Hand-Drawn, 2026-12-01): the procedural library's townhouses
//! (`buildings-townhouses`) generated in the Gothic Hand-Drawn art style
//! (`WK16`: a short row of timber-gabled and stone houses as an ink-and-wash
//! drawing) on a plain cold grey studio set under its reference picture's
//! camera and light (a studio still: the whole row in frame, seen
//! three-quarter from the front left at about the eaves' height through a
//! long lens, a soft key from the front left, a flat cold grey sweep), with
//! the engine's ink outline on every edge. In the photoreal townhouses'
//! slot (src/townhouse.rs, column 37), whose floor pass and modules it
//! shares; the ink is the concrete road's (src/croad.rs, column 150).
//!
//! `kit.proc_field.gtown_view`: 0 the reference's view, 1 a close-up of the
//! stone house's door, hood and lanterns, 2 the roofs (slates, crestings, a
//! stack) and a timber gable.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_render::{MeshId, MeshInstance, RenderWorld};

/// The art style the row is generated in: Gothic Hand-Drawn.
const STYLE: &str = "WK16";

#[derive(Debug, Clone, Copy)]
pub struct Gtown {
    view: F32Param,
    yaw: F32Param,
    pitch: F32Param,
    eye: Vec3Param,
    fov: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    soft: F32Param,
    light: F32Param,
    fill: F32Param,
    cool: F32Param,
    exposure: F32Param,
    wrap: F32Param,
    room: F32Param,
    shade: F32Param,
    occl: F32Param,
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
/// behind its far edge: the reference's flat cold grey.
const FLOOR: [f32; 3] = [0.0827, 0.0855, 0.11];
const BACKDROP: [f32; 3] = [0.239, 0.237, 0.275];
/// The reference view: the eye (m; the row's front faces +z, its first
/// house at -x), the heading (degrees from -z towards +x), the pitch
/// (degrees up) and the lens (degrees high).
/// Solved from the reference's paving corners and gable points (16 px rms).
const EYE: [f32; 3] = [-15.56, 4.83, 28.49];
const YAW: f32 = 29.06;
const PITCH: f32 = -0.9;
const FOV: f32 = 19.73;

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let f = |name: &str, v: f32, lo: f32, hi: f32, what: &str| {
        ParamDef::f32(name, v).range(lo, hi).describe(what)
    };
    let view = kit.param_f32(
        f("kit.proc_field.gtown_view", 0.0, 0.0, 2.0, "0 the Gothic townhouses' reference view, 1 the stone house's door, hood and lanterns, 2 the roofs and a timber gable").step(1.0),
    )?;
    let yaw = kit.param_f32(f(
        "kit.proc_field.gtown_yaw",
        YAW,
        -180.0,
        180.0,
        "The reference view's heading (degrees from -z towards +x)",
    ))?;
    let pitch = kit.param_f32(f(
        "kit.proc_field.gtown_pitch",
        PITCH,
        -30.0,
        60.0,
        "The reference view's pitch (degrees up)",
    ))?;
    let eye = kit.param_vec3(
        ParamDef::vec3("kit.proc_field.gtown_eye", EYE).describe("The reference view's eye (m)"),
    )?;
    let fov = kit.param_f32(f(
        "kit.proc_field.gtown_fov",
        FOV,
        5.0,
        90.0,
        "The reference view's lens (degrees high)",
    ))?;
    let sun_az = kit.param_f32(f("kit.proc_field.gtown_sun_az", -38.0, -180.0, 180.0, "The key light's bearing from the front's normal (degrees; negative: from the row's left end)"))?;
    let sun_el = kit.param_f32(f(
        "kit.proc_field.gtown_sun_el",
        48.0,
        5.0,
        89.0,
        "The key light's elevation (degrees)",
    ))?;
    let soft = kit.param_f32(f(
        "kit.proc_field.gtown_soft",
        10.0,
        1.0,
        20.0,
        "The key light's size: how soft the row's shadow is (degrees)",
    ))?;
    let light = kit.param_f32(f(
        "kit.proc_field.gtown_light",
        1.6,
        0.0,
        8.0,
        "The key light's strength",
    ))?;
    let fill = kit.param_f32(f(
        "kit.proc_field.gtown_fill",
        0.85,
        0.0,
        3.0,
        "The studio's even fill light",
    ))?;
    let cool = kit.param_f32(f(
        "kit.proc_field.gtown_cool",
        0.0,
        0.0,
        1.0,
        "How cool the fill light is (0: neutral)",
    ))?;
    let exposure = kit.param_f32(f(
        "kit.proc_field.gtown_exposure",
        1.0,
        0.05,
        4.0,
        "The camera's exposure",
    ))?;
    let wrap = kit.param_f32(f(
        "kit.proc_field.gtown_wrap",
        0.6,
        0.0,
        1.0,
        "How far the key light wraps round into the shade (the look's wrap)",
    ))?;
    let room = kit.param_f32(f(
        "kit.proc_field.gtown_room",
        1.0,
        0.0,
        2.0,
        "The room's own light on the row (the image-based fill)",
    ))?;
    let shade = kit.param_f32(f(
        "kit.proc_field.gtown_shade",
        0.6,
        0.0,
        1.0,
        "How dark the row's shadow is",
    ))?;
    let occl = kit.param_f32(f(
        "kit.proc_field.gtown_occl",
        0.5,
        0.0,
        2.0,
        "How dark the corners' own shade is",
    ))?;
    let ink = kit.param_f32(f(
        "kit.proc_field.gtown_ink",
        0.9,
        0.0,
        1.0,
        "How dark the ink outlines are",
    ))?;
    let line = kit.param_f32(f(
        "kit.proc_field.gtown_line",
        1.5,
        0.0,
        4.0,
        "The ink outline's width (px)",
    ))?;
    let crease = kit.param_f32(f(
        "kit.proc_field.gtown_crease",
        1.0,
        0.0,
        3.0,
        "How readily the ink draws a crease between two faces",
    ))?;
    let depth = kit.param_f32(f(
        "kit.proc_field.gtown_depth",
        6.0,
        0.0,
        40.0,
        "How readily the ink draws a step in depth",
    ))?;
    let floor = kit.param_vec3(
        ParamDef::color("kit.proc_field.gtown_floor", FLOOR)
            .describe("The studio floor's colour under the row"),
    )?;
    let backdrop = kit.param_vec3(
        ParamDef::color("kit.proc_field.gtown_backdrop", BACKDROP)
            .describe("The studio backdrop's colour behind the floor"),
    )?;
    kit.resource(Gtown {
        view,
        yaw,
        pitch,
        eye,
        fov,
        sun_az,
        sun_el,
        soft,
        light,
        fill,
        cool,
        exposure,
        wrap,
        room,
        shade,
        occl,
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

/// A camera at `eye` heading `yaw` degrees (from -z towards +x), `pitch` up.
fn look(eye: [f32; 3], yaw: f32, pitch: f32, fov: f32) -> CameraPose {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    let d = [y.sin() * p.cos(), p.sin(), -y.cos() * p.cos()];
    CameraPose {
        eye,
        target: [
            eye[0] + d[0] * 30.0,
            eye[1] + d[1] * 30.0,
            eye[2] + d[2] * 30.0,
        ],
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov,
    }
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<Gtown>();
    let (k, eye, floor, backdrop) = {
        let reg = world.res::<ParamRegistry>();
        (
            [
                reg.f32(g.view).round().clamp(0.0, 2.0),
                reg.f32(g.yaw),
                reg.f32(g.pitch),
                reg.f32(g.fov),
                reg.f32(g.sun_az),
                reg.f32(g.sun_el),
                reg.f32(g.soft),
                reg.f32(g.light),
                reg.f32(g.fill),
                reg.f32(g.cool),
                reg.f32(g.exposure),
                reg.f32(g.wrap),
                reg.f32(g.room),
                reg.f32(g.shade),
                reg.f32(g.occl),
                reg.f32(g.ink),
                reg.f32(g.line),
                reg.f32(g.crease),
                reg.f32(g.depth),
            ],
            reg.vec3(g.eye),
            reg.vec3(g.floor),
            reg.vec3(g.backdrop),
        )
    };
    let [
        view,
        yaw,
        pitch,
        fov,
        sun_az,
        sun_el,
        soft,
        light,
        fill,
        cool,
        exposure,
        wrap,
        room,
        shade,
        occl,
        ink,
        line,
        crease,
        depth,
    ] = k;
    let cam = match view as u32 {
        // The stone house's door under its hood, the lanterns, the steps.
        1 => look([-2.2, 2.3, 9.0], 17.0, 0.5, 28.0),
        // The roofs: slates, crestings, a stack, a timber gable's framing.
        2 => look([-8.5, 8.2, 11.0], 33.0, -5.7, 28.0),
        _ => look(eye, yaw, pitch, fov),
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
        // A drawing's light: a broad even fill and a soft key from the
        // front left, so the fronts are a shade paler than the row's left
        // end and the row's shadow falls to the right and behind.
        let (e, az) = (sun_el.to_radians(), sun_az.to_radians());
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
        set(&mut reg, "render.ao.strength", ParamValue::F32(occl));
        set(&mut reg, "render.ao.radius", ParamValue::F32(0.35));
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
        // The seamless sweep: the floor fades into the backdrop behind.
        set(
            &mut reg,
            "look.stylizedpbr.haze_near",
            ParamValue::F32(42.0),
        );
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(95.0));
        set(
            &mut reg,
            "fx.shadows.distance",
            ParamValue::F32(if view == 0.0 { 55.0 } else { 34.0 }),
        );
        set(&mut reg, "fx.shadows.strength", ParamValue::F32(shade));
        // The ink: drawn lines on every edge the depth shows.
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
        *world.res_mut::<Gtown>() = g;
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && (s.placements.is_empty() || s.style != STYLE)
    {
        s.clear();
        s.style = STYLE.to_string();
        s.place("buildings-townhouses", [0.0, 0.0, 0.0]);
    }
    let stone = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.002, 0.0]);
    // Wider than the camera sees: its far edge is past the far plane, so no
    // horizon is inked.
    f.scale = [8000.0, 1.0, 8000.0];
    f.material = stone;
    f.color = [floor[0] * 2.0, floor[1] * 2.0, floor[2] * 2.0, 1.0];
    rw.draw_mesh(f);
}
