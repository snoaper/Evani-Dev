// evani-block slot: pebbles 20900
// evani-block feature: gdirt
// evani-block beats: pebbles
//! The Gothic dirt roads' live scene (feature `gdirt`, Evani.commons column
//! 209, Gothic Hand-Drawn, 2026-12-04): the procedural library's dirt road
//! (`roads-dirt-roads`: packed, rutted earth in the dirt road block's
//! paint, the small stones block's chips pressed in) shown alone, as its
//! reference shows it: from a standing walker's eye (1.7 m over the hump),
//! pitched down twenty degrees through a sixty-degree lens, looking along
//! the road; the earth fills the frame from two metres ahead along the
//! bottom edge to the far field along the top, and neither the horizon nor
//! the sky is in the picture. Overcast midday: a dim, soft light from high
//! ahead and an even cold sky light; the engine's ink outline draws the
//! ruts' walls, the tread and the stones' edges. Adapted from the Gothic
//! cobblestone roads' scene (src/gcobble.rs, column 157); in the pebbles'
//! scene slot, whose modules it shares.
//!
//! `kit.proc_field.gdirt_view`: 0 the reference's view, 1 down onto the
//! ruts at the walker's feet, 2 low along the road, 3 the road from high
//! above its near end.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_procedural_lib::dirt_road_gothic as road;
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct Gdirt {
    view: F32Param,
    pitch: F32Param,
    hfov: F32Param,
    back: F32Param,
    sun: F32Param,
    sun_az: F32Param,
    sky: F32Param,
    warm: F32Param,
    exposure: F32Param,
    shade: F32Param,
    ao: F32Param,
    haze_near: F32Param,
    haze_far: F32Param,
    ink: F32Param,
    line: F32Param,
    crease: F32Param,
    depth: F32Param,
    floor: Vec3Param,
    mist: Vec3Param,
    /// The set-up the scene last applied (NaN: not yet).
    set_for: f32,
    /// Frames the set-up is still applied on (a tier change puts the
    /// effects back to the tier's own list, the ink outline off).
    again: u32,
}

/// The reference's frame (1672 x 941).
const ASPECT: f32 = 1672.0 / 941.0;
/// The reference view: the camera's pitch down and horizontal field of view
/// (degrees) and how far in from the road's near end the walker stands (m).
const PITCH: f32 = 20.0;
const HFOV: f32 = 60.0;
const BACK: f32 = 0.3;
/// The day's light: the sun's strength behind the overcast and its heading
/// (degrees from the view's towards the right), the sky's even light and how
/// warm it is (0: the cold sky as it is).
const SUN: f32 = 1.3;
const SUN_AZ: f32 = 0.0;
const SKY: f32 = 1.4;
const WARM: f32 = 0.3;
const EXPOSURE: f32 = 0.53;
/// How dark the shadows are, and the ruts' and stones' own shade.
const SHADE: f32 = 0.45;
const AO: f32 = 0.45;
/// Where the day's haze starts and where it has taken the stones (m).
const HAZE_NEAR: f32 = 40.0;
const HAZE_FAR: f32 = 600.0;
/// The ink outline: how dark, how wide (px), how readily a crease is drawn
/// and how readily a step in depth.
const INK: f32 = 0.9;
const LINE: f32 = 1.5;
const CREASE: f32 = 0.8;
const DEPTH: f32 = 5.0;
/// The plain ground beyond the road's edge and the haze's colour.
const FLOOR: [f32; 3] = [0.065, 0.072, 0.088];
const MIST: [f32; 3] = [0.3, 0.32, 0.37];
/// How dark the picture's corners are drawn.
const VIGNETTE: f32 = 0.3;
/// The height of the road's crown, where the walker stands (m).
const CROWN: f32 = road::LIFT + road::HUMP;

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let f = |name: &str, v: f32, lo: f32, hi: f32, what: &str| {
        ParamDef::f32(name, v).range(lo, hi).describe(what)
    };
    let view = kit.param_f32(f("kit.proc_field.gdirt_view", 0.0, 0.0, 3.0, "0 the road's reference view, 1 down onto the stones at the walker's feet, 2 low along the road's edge edge, 3 from high above its near end").step(1.0))?;
    let pitch = kit.param_f32(f(
        "kit.proc_field.gdirt_pitch",
        PITCH,
        0.0,
        80.0,
        "How far down the reference view looks (degrees)",
    ))?;
    let hfov = kit.param_f32(f(
        "kit.proc_field.gdirt_hfov",
        HFOV,
        20.0,
        100.0,
        "The reference view's horizontal field of view (degrees)",
    ))?;
    let back = kit.param_f32(f(
        "kit.proc_field.gdirt_back",
        BACK,
        0.0,
        20.0,
        "How far in from the road's near end the walker stands (m)",
    ))?;
    let sun = kit.param_f32(f(
        "kit.proc_field.gdirt_sun",
        SUN,
        0.0,
        6.0,
        "The sun's strength behind the overcast",
    ))?;
    let sun_az = kit.param_f32(f(
        "kit.proc_field.gdirt_sun_az",
        SUN_AZ,
        -180.0,
        180.0,
        "The sun's heading off the view's (degrees; positive from the right)",
    ))?;
    let sky = kit.param_f32(f(
        "kit.proc_field.gdirt_sky",
        SKY,
        0.0,
        3.0,
        "The overcast sky's even light",
    ))?;
    let warm = kit.param_f32(f(
        "kit.proc_field.gdirt_warm",
        WARM,
        0.0,
        1.0,
        "How warm the sky's light is (0: cold)",
    ))?;
    let exposure = kit.param_f32(f(
        "kit.proc_field.gdirt_exposure",
        EXPOSURE,
        0.05,
        4.0,
        "The camera's exposure",
    ))?;
    let shade = kit.param_f32(f(
        "kit.proc_field.gdirt_shade",
        SHADE,
        0.0,
        1.0,
        "How dark the shadows are",
    ))?;
    let ao = kit.param_f32(f(
        "kit.proc_field.gdirt_ao",
        AO,
        0.0,
        2.0,
        "How dark the ruts' and stones' own shade is",
    ))?;
    let haze_near = kit.param_f32(f(
        "kit.proc_field.gdirt_haze_near",
        HAZE_NEAR,
        0.0,
        200.0,
        "Where the day's haze starts (m)",
    ))?;
    let haze_far = kit.param_f32(f(
        "kit.proc_field.gdirt_haze_far",
        HAZE_FAR,
        1.0,
        600.0,
        "Where the haze has taken the stones (m)",
    ))?;
    let ink = kit.param_f32(f(
        "kit.proc_field.gdirt_ink",
        INK,
        0.0,
        1.0,
        "How dark the ink outlines are",
    ))?;
    let line = kit.param_f32(f(
        "kit.proc_field.gdirt_line",
        LINE,
        0.0,
        4.0,
        "The ink outline's width (px)",
    ))?;
    let crease = kit.param_f32(f(
        "kit.proc_field.gdirt_crease",
        CREASE,
        0.0,
        3.0,
        "How readily the ink draws a crease between two faces",
    ))?;
    let depth = kit.param_f32(f(
        "kit.proc_field.gdirt_depth",
        DEPTH,
        0.0,
        20.0,
        "How readily the ink draws a step in depth",
    ))?;
    let floor = kit.param_vec3(
        ParamDef::color("kit.proc_field.gdirt_floor", FLOOR)
            .describe("The plain ground beyond the road's edge"),
    )?;
    let mist = kit.param_vec3(
        ParamDef::color("kit.proc_field.gdirt_mist", MIST).describe("The haze's colour"),
    )?;
    kit.resource(Gdirt {
        view,
        pitch,
        hfov,
        back,
        sun,
        sun_az,
        sky,
        warm,
        exposure,
        shade,
        ao,
        haze_near,
        haze_far,
        ink,
        line,
        crease,
        depth,
        floor,
        mist,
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

/// A camera at `eye` looking `pitch` degrees down along `heading` (degrees
/// from -z towards +x), its vertical field of view from `hfov` at the
/// reference's aspect.
fn look(eye: [f32; 3], pitch: f32, heading: f32, hfov: f32) -> CameraPose {
    let (p, h) = (pitch.to_radians(), heading.to_radians());
    let dir = [p.cos() * h.sin(), -p.sin(), -p.cos() * h.cos()];
    let fov_y = 2.0 * ((hfov.to_radians() * 0.5).tan() / ASPECT).atan();
    CameraPose {
        eye,
        target: [eye[0] + dir[0], eye[1] + dir[1], eye[2] + dir[2]],
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov_y.to_degrees(),
    }
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<Gdirt>();
    let (k, floor, mist) = {
        let reg = world.res::<ParamRegistry>();
        (
            [
                reg.f32(g.view).round().clamp(0.0, 3.0),
                reg.f32(g.pitch),
                reg.f32(g.hfov),
                reg.f32(g.back),
                reg.f32(g.sun),
                reg.f32(g.sun_az),
                reg.f32(g.sky),
                reg.f32(g.warm),
                reg.f32(g.exposure),
                reg.f32(g.shade),
                reg.f32(g.ao),
                reg.f32(g.haze_near),
                reg.f32(g.haze_far),
                reg.f32(g.ink),
                reg.f32(g.line),
                reg.f32(g.crease),
                reg.f32(g.depth),
            ],
            reg.vec3(g.floor),
            reg.vec3(g.mist),
        )
    };
    let [
        view,
        pitch,
        hfov,
        back,
        sun,
        sun_az,
        sky,
        warm,
        exposure,
        shade,
        ao,
        haze_near,
        haze_far,
        ink,
        line,
        crease,
        depth,
    ] = k;
    // The walker: on the walker's line, a little in from the near end.
    let (x, z, eye) = (0.0, road::LENGTH * 0.5 - back, CROWN + 1.7);
    let cam = match view as u32 {
        1 => look([x, eye, z - 1.2], 62.0, 0.0, 50.0),
        2 => look([x + 0.4, CROWN + 0.5, z - 1.5], 14.0, 6.0, 50.0),
        3 => look([x - 3.0, CROWN + 9.0, z + 4.0], 38.0, 8.0, 60.0),
        _ => look([x, eye, z], pitch, 0.0, hfov),
    };
    // Set up again whenever the view, a light knob or a colour changes.
    let key = k
        .iter()
        .enumerate()
        .fold(0.0f32, |a, (i, v)| a + v * (1.0 + i as f32 * 0.37))
        + floor[0] * 17.0
        + floor[1] * 19.0
        + mist[0] * 23.0
        + mist[2] * 29.0;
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
        // Overcast midday: a dim, soft light from high above and an even
        // sky light; no studio panels, no mirror of a room.
        let (el, az) = (74f32.to_radians(), sun_az.to_radians());
        set(
            &mut reg,
            "render.light.direction",
            ParamValue::Vec3([el.cos() * az.sin(), el.sin(), -el.cos() * az.cos()]),
        );
        set(
            &mut reg,
            "render.light.color",
            ParamValue::Color([1.0, 1.0, 1.0]),
        );
        set(&mut reg, "render.light.intensity", ParamValue::F32(sun));
        set(
            &mut reg,
            "render.ambient",
            ParamValue::Color([
                sky * (0.95 + 0.12 * warm),
                sky * (0.975 + 0.05 * warm),
                sky * (1.04 - 0.08 * warm),
            ]),
        );
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        set(
            &mut reg,
            "render.sky.zenith",
            ParamValue::Color([mist[0] * 1.6, mist[1] * 1.6, mist[2] * 1.6]),
        );
        set(&mut reg, "render.sky.horizon", ParamValue::Color(mist));
        set(
            &mut reg,
            "render.sky.ground",
            ParamValue::Color([0.05, 0.055, 0.07]),
        );
        set(&mut reg, "render.sky.sun_glow", ParamValue::F32(0.0));
        set(
            &mut reg,
            "render.shadow_tint_strength",
            ParamValue::F32(0.0),
        );
        // Matt stone, a wash drawing's: no mirror of the sky, hardly a glint.
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.15));
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.2));
        set(&mut reg, "look.stylizedpbr.spec", ParamValue::F32(0.08));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.4));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        // Only the ruts' walls and the stones' feet darken.
        set(&mut reg, "render.ao.strength", ParamValue::F32(ao));
        set(&mut reg, "render.ao.radius", ParamValue::F32(0.05));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(40.0));
        set(&mut reg, "fx.shadows.strength", ParamValue::F32(shade));
        set(
            &mut reg,
            "look.stylizedpbr.pcss_light_deg",
            ParamValue::F32(14.0),
        );
        set(
            &mut reg,
            "look.stylizedpbr.pcss_search",
            ParamValue::F32(24.0),
        );
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.saturation", ParamValue::F32(1.0));
        // The day's haze: the far stones pale into one even band.
        set(&mut reg, "render.clear_color", ParamValue::Color(mist));
        set(
            &mut reg,
            "look.stylizedpbr.haze_near",
            ParamValue::F32(haze_near),
        );
        set(
            &mut reg,
            "look.stylizedpbr.haze_far",
            ParamValue::F32(haze_far),
        );
        set(&mut reg, "fx.vignette.intensity", ParamValue::F32(VIGNETTE));
        // The ink: drawn lines on the ruts' walls, the tread and the stones.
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
            ParamValue::Color([0.03, 0.033, 0.046]),
        );
        // The plain ground is drawn below: no studio floor pass.
        set(
            &mut reg,
            "kit.proc_field.facet_floor.on",
            ParamValue::Bool(false),
        );
        drop(reg);
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        *world.res_mut::<Gdirt>() = g;
    }
    // The road alone: its earth wears its dirt road block and its chips are
    // its small stones block (both inside the asset), so nothing else is
    // placed.
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && s.placements.is_empty()
    {
        s.place("roads-dirt-roads", [0.0, 0.0, 0.0]);
    }
    let stone = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // Plain dark ground under and beyond the road.
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.002, 0.0]);
    f.scale = [2400.0, 1.0, 2400.0];
    f.material = stone;
    f.color = [floor[0], floor[1], floor[2], 1.0];
    rw.draw_mesh(f);
}
