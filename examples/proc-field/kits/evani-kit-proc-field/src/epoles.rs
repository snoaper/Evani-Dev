// evani-block slot: pebbles 190
// evani-block feature: epoles
// evani-block run: all(feature = "epoles", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak", feature = "foam", feature = "hedgerow", feature = "scar", feature = "croad", feature = "sandbeach", feature = "dgrate", feature = "steelrail")))
// The electricity poles' scene (feature `epoles`, Evani.commons column 161,
// Gothic Hand-Drawn; it turns on `pebbles` and with it the floor pass).

//! The electricity poles' live scene (feature `epoles`, Evani.commons column
//! 161, Gothic Hand-Drawn, 2026-12-01): the procedural library's two Gothic
//! electricity poles and their wires (`city-electricity-poles`) on a plain
//! grey studio set under their reference picture's camera and light (a
//! studio still: both poles whole in frame, seen corner on from about half
//! their height through a normal lens, the smaller one to the right and a
//! little further off; a soft key from high on the right, a cold neutral
//! grey sweep with no horizon), with the engine's ink outline on every edge,
//! so they can be tuned and shot beside the reference. Adapted from the
//! steel rail's studio (column 156) and the concrete road's placing and ink
//! (src/croad.rs, column 150); in the pebbles' scene slot, whose floor pass
//! it shares.
//!
//! `kit.proc_field.epoles_view`: 0 the reference's view, 1 a close-up of
//! the main pole's head (arms, braces, insulators), 2 a close-up of its
//! plinth, lantern and junction box.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_procedural_lib::electricity_poles as poles;
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct Epoles {
    view: F32Param,
    eye: Vec3Param,
    aim: Vec3Param,
    fov: F32Param,
    sun: F32Param,
    sun_el: F32Param,
    soft: F32Param,
    light: F32Param,
    fill: F32Param,
    cool: F32Param,
    exposure: F32Param,
    wrap: F32Param,
    room: F32Param,
    spec: F32Param,
    shade: F32Param,
    ao: F32Param,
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

/// The floor's colour (drawn at twice it) and the backdrop behind its far
/// edge: the reference's cold neutral grey, the same from corner to corner.
const FLOOR: [f32; 3] = [0.156, 0.166, 0.203];
const BACKDROP: [f32; 3] = [0.376, 0.376, 0.416];
/// The reference view, solved from its vanishing points (the arms' and the
/// plinths' edges meet the eye line 1,730 px right and 1,820 px left of the
/// picture's middle: a 32 degree lens, the poles 45 degrees corner on) and
/// from the poles' feet and tips: where the camera stands (m), the point it
/// looks at and its vertical field of view (degrees).
const EYE: [f32; 3] = [-3.654, 3.65, 13.965];
const AIM: [f32; 3] = [-1.064, 3.5, 0.258];
const FOV: f32 = 32.1;
/// The key light: where it comes from (degrees from the camera's side
/// round to the right), its elevation, its size (degrees) and strength,
/// and the fill.
const SUN: f32 = 62.0;
const SUN_EL: f32 = 77.0;
const SOFT: f32 = 13.0;
const LIGHT: f32 = 2.2;
const FILL: f32 = 0.75;
/// How cool the fill is (0: neutral).
const COOL: f32 = 0.2;
const EXPOSURE: f32 = 0.6;
const WRAP: f32 = 0.3;
/// The room's own light on the poles (the image-based fill).
const ROOM: f32 = 0.3;
/// How strongly the key glances off them, how dark their shadow is, and
/// how dark the corners are.
const SPEC: f32 = 0.08;
const SHADE: f32 = 0.62;
const AO: f32 = 0.35;
/// The ink outline: how dark, how wide (px) and how readily a crease is
/// drawn.
const INK: f32 = 0.92;
const LINE: f32 = 1.6;
const CREASE: f32 = 1.2;

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let f = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(name, v).range(lo, hi).describe(what);
    let view = kit.param_f32(f("kit.proc_field.epoles_view", 0.0, 0.0, 2.0, "0 the electricity poles' reference view, 1 a close-up of the main pole's head, 2 a close-up of its plinth, lantern and junction box").step(1.0))?;
    let eye = kit.param_vec3(ParamDef::vec3("kit.proc_field.epoles_eye", EYE).describe("Where the reference view's camera stands (m)"))?;
    let aim = kit.param_vec3(ParamDef::vec3("kit.proc_field.epoles_aim", AIM).describe("The point the reference view looks at (m)"))?;
    let fov = kit.param_f32(f("kit.proc_field.epoles_fov", FOV, 4.0, 70.0, "The reference view's vertical field of view (degrees)"))?;
    let sun = kit.param_f32(f("kit.proc_field.epoles_sun", SUN, -180.0, 180.0, "Where the key light comes from (degrees from the camera's side round to the right)"))?;
    let sun_el = kit.param_f32(f("kit.proc_field.epoles_sun_el", SUN_EL, 10.0, 88.0, "The key light's elevation (degrees)"))?;
    let soft = kit.param_f32(f("kit.proc_field.epoles_soft", SOFT, 1.0, 20.0, "The key light's size: how soft the poles' shadows are (degrees)"))?;
    let light = kit.param_f32(f("kit.proc_field.epoles_light", LIGHT, 0.0, 8.0, "The key light's strength"))?;
    let fill = kit.param_f32(f("kit.proc_field.epoles_fill", FILL, 0.0, 3.0, "The studio's even fill light"))?;
    let cool = kit.param_f32(f("kit.proc_field.epoles_cool", COOL, 0.0, 1.0, "How cool the fill light is (0: neutral)"))?;
    let exposure = kit.param_f32(f("kit.proc_field.epoles_exposure", EXPOSURE, 0.05, 4.0, "The camera's exposure"))?;
    let wrap = kit.param_f32(f("kit.proc_field.epoles_wrap", WRAP, 0.0, 1.0, "How far the key light wraps round into the shade (the look's wrap)"))?;
    let room = kit.param_f32(f("kit.proc_field.epoles_room", ROOM, 0.0, 2.0, "The room's own light on the poles (the image-based fill)"))?;
    let spec = kit.param_f32(f("kit.proc_field.epoles_spec", SPEC, 0.0, 2.0, "How strongly the key light glances off the poles"))?;
    let shade = kit.param_f32(f("kit.proc_field.epoles_shade", SHADE, 0.0, 1.0, "How dark the poles' shadows are"))?;
    let ao = kit.param_f32(f("kit.proc_field.epoles_ao", AO, 0.0, 2.0, "How dark the corners and hollows are"))?;
    let ink = kit.param_f32(f("kit.proc_field.epoles_ink", INK, 0.0, 1.0, "How dark the ink outlines are"))?;
    let line = kit.param_f32(f("kit.proc_field.epoles_line", LINE, 0.0, 4.0, "The ink outline's width (px)"))?;
    let crease = kit.param_f32(f("kit.proc_field.epoles_crease", CREASE, 0.0, 3.0, "How readily the ink draws a crease between two faces"))?;
    let floor = kit.param_vec3(ParamDef::color("kit.proc_field.epoles_floor", FLOOR).describe("The studio floor's colour under the poles"))?;
    let backdrop = kit.param_vec3(ParamDef::color("kit.proc_field.epoles_backdrop", BACKDROP).describe("The studio backdrop's colour behind the floor"))?;
    kit.resource(Epoles { view, eye, aim, fov, sun, sun_el, soft, light, fill, cool, exposure, wrap, room, spec, shade, ao, ink, line, crease, floor, backdrop, set_for: f32::NAN, again: 0 });
    Ok(())
}

fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(v) = reg.value(id).and_then(|like| evani_procedural::studio::coerce(like, v))
    {
        let _ = reg.set(id, v);
    }
}

/// A camera at `eye` looking at `target`.
fn shot(eye: [f32; 3], target: [f32; 3], fov: f32) -> CameraPose {
    CameraPose { eye, target, up: [0.0, 1.0, 0.0], fov_y_deg: fov }
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<Epoles>();
    let (k, eye, aim, floor, backdrop) = {
        let reg = world.res::<ParamRegistry>();
        (
            [
                reg.f32(g.view).round().clamp(0.0, 2.0),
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
                reg.f32(g.spec),
                reg.f32(g.shade),
                reg.f32(g.ao),
                reg.f32(g.ink),
                reg.f32(g.line),
                reg.f32(g.crease),
            ],
            reg.vec3(g.eye),
            reg.vec3(g.aim),
            reg.vec3(g.floor),
            reg.vec3(g.backdrop),
        )
    };
    let [view, fov, sun, sun_el, soft, light, fill, cool, exposure, wrap, room, spec, shade, ao, ink, line, crease] = k;
    // The main pole stands half the spacing to the left of the middle.
    let main = [-poles::SPACING * 0.5, 0.0, 0.0];
    let cam = match view as u32 {
        1 => shot([main[0] - 0.6, 4.7, 7.6], [main[0] + 0.25, 5.75, 0.0], 30.0),
        2 => shot([main[0] - 0.9, 2.5, 6.4], [main[0] + 0.1, 2.3, 0.0], 36.0),
        _ => shot(eye, aim, fov),
    };
    let dist = ((cam.eye[0] - cam.target[0]).powi(2) + (cam.eye[2] - cam.target[2]).powi(2)).sqrt();
    // Set up again whenever the view, a light knob or the backdrop changes.
    let key = k.iter().enumerate().fold(0.0f32, |a, (i, v)| a + v * (1.0 + i as f32 * 0.37)) + backdrop[0] * 17.0 + backdrop[1] * 19.0 + backdrop[2] * 23.0;
    // A tier change puts the effects back to the tier's own list (the ink off).
    let key = key + world.try_res::<Tiers>().map_or(0.0, |t| t.active_index() as f32 * 13.7);
    if key != g.set_for {
        g.again = 4;
    }
    if g.again > 0 {
        g.again -= 1;
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key from high on the right, a broad cool fill.
        let heading = (cam.eye[0] - cam.target[0]).atan2(cam.eye[2] - cam.target[2]);
        let (e, az) = (sun_el.to_radians(), heading + sun.to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), e.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 1.0, 1.0]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(light));
        set(&mut reg, "render.ambient", ParamValue::Color([fill * (1.0 - 0.1 * cool), fill, fill * (1.0 + 0.16 * cool)]));
        set(&mut reg, "render.ao.strength", ParamValue::F32(ao));
        set(&mut reg, "render.ao.radius", ParamValue::F32(0.18));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.8, 0.8, 0.8]));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.45, 0.45, 0.45]));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.22));
        set(&mut reg, "look.stylizedpbr.spec", ParamValue::F32(spec));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(room));
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.0));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.saturation", ParamValue::F32(1.0));
        set(&mut reg, "render.clear_color", ParamValue::Color(backdrop));
        // The seamless sweep: the floor fades into the backdrop behind the
        // poles, so no horizon shows.
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(dist + 3.0));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(dist + 16.0));
        set(&mut reg, "fx.vignette.intensity", ParamValue::F32(0.03));
        set(&mut reg, "fx.vignette.radius", ParamValue::F32(0.75));
        set(&mut reg, "fx.vignette.softness", ParamValue::F32(0.9));
        set(&mut reg, "fx.vignette.roundness", ParamValue::F32(0.6));
        // A shadow box that holds both poles and their wires.
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(dist + 14.0));
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0006));
        set(&mut reg, "fx.shadows.normal_offset", ParamValue::F32(0.008));
        set(&mut reg, "fx.shadows.strength", ParamValue::F32(shade));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(soft));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(wrap));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        // The ink: drawn lines on every edge the depth shows.
        set(&mut reg, "fx.outline.enabled", ParamValue::Bool(ink > 0.0));
        set(&mut reg, "fx.outline.thickness", ParamValue::F32(line));
        set(&mut reg, "fx.outline.strength", ParamValue::F32(ink));
        set(&mut reg, "fx.outline.crease", ParamValue::F32(crease));
        set(&mut reg, "fx.outline.color", ParamValue::Color([0.012, 0.013, 0.02]));
        set(&mut reg, "kit.proc_field.facet_floor.on", ParamValue::Bool(true));
        set(&mut reg, "kit.proc_field.facet_floor.broad", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.fine", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.contact", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.far", ParamValue::F32(0.0));
        drop(reg);
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        *world.res_mut::<Epoles>() = g;
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && s.placements.is_empty()
    {
        s.place("city-electricity-poles", [0.0, 0.0, 0.0]);
    }
    let stone = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, 0.0, 0.0]);
    // Out past the camera's far plane, so no far edge is inked as a horizon.
    f.scale = [40000.0, 1.0, 40000.0];
    f.material = stone;
    f.color = [floor[0] * 2.0, floor[1] * 2.0, floor[2] * 2.0, 1.0];
    rw.draw_mesh(f);
}
