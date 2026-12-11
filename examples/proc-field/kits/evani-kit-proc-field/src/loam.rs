// evani-block slot: pebbles 50
// evani-block feature: loam
// evani-block run: all(feature = "loam", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles")))
// The dark loam soil's scene (feature `loam`, the Asset Studio soil
// session, column 69; it turns on `pebbles` and with it the floor pass).

//! The dark loam's live scene (feature `loam`, the Asset Studio dark loam
//! session, column 69, 2026-11-10): the procedural library's heap of dark
//! loam (`evani_procedural_lib::soil::heap`, the catalogue's
//! `ground.soil.loam` as real geometry) in the engine's realism studio under
//! its reference picture's camera and light (a studio still: a conical heap
//! of crumbly dark brown soil with clods on its lower slopes and loose
//! crumbs round its foot, a three-quarter view from a little above the
//! floor through a long lens, a soft key light from the upper left, a light
//! neutral grey sweep), so it can be tuned and shot beside the reference.
//! Adapted from the pine bark's scene (src/barkpine.rs, column 40), whose
//! floor pass it shares; the heap is drawn as one model the scene builds
//! itself (the material has no library asset to place).
//!
//! `kit.proc_field.loam_view`: 0 the reference's view, 1 a close-up of the
//! clods on the lower left slope, 2 low along the floor at the heap's foot.
//!
//! Evani.commons, photoreal (column 69, 2026-11-24): the item's locked
//! reference is a broad, low pile of near-black loam seen from about 11
//! degrees up through a long lens in a 16:9 frame, its long end turned away
//! on the right, a soft key low from the left that leaves the right flank in
//! shade, on a warm mid-grey sweep (backdrop about 121, the floor 132 to 141
//! in front). The heap's turn, the view and the light follow it, and the
//! backdrop is a param of its own (`kit.proc_field.loam_back`).
//!
//! `kit.proc_field.loam_voxel` 1 (column 83, the Voxel style): the library's
//! voxel block of dark loam (`soil::voxel::block`) instead, under its own
//! reference's camera (a three-quarter view from about 30 degrees up, the
//! block filling most of a square frame), a soft key from the upper left and
//! a plain neutral grey backdrop and floor. Views 1 and 2 are then a
//! close-up of the top's front corner and one low along a cut side.
//!
//! `kit.proc_field.loam_gothic` 1 (Evani.commons column 183, the Gothic
//! Hand-Drawn style, `WK16`, 2026-12-03): the same heap in its Gothic paint
//! (`soil::gothic::heap`: near-black blue-grey loam, pale grains and pale
//! roots) under its locked reference's camera (a broad low pile filling the
//! width of a 3:2 frame, seen from about 32 degrees up through a long lens),
//! a soft key from the upper left, a cold even grey set (about 116, 120, 131
//! everywhere) and the engine's ink outline on every edge and crease, as the
//! Gothic style draws (adapted from the cracked asphalt's ink, column 164).
//! Views 1 and 2 are then a close-up of the clods on the left slope and one
//! low along the floor at the heap's foot.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_procedural_lib::soil;
use evani_render::model::{ModelId, ModelInstance, Models};
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct Loam {
    view: F32Param,
    yaw: F32Param,
    turn: F32Param,
    aim: F32Param,
    el: F32Param,
    dist: F32Param,
    fov: F32Param,
    sun: F32Param,
    sun_el: F32Param,
    soft: F32Param,
    floor: Vec3Param,
    back: Vec3Param,
    contact: F32Param,
    light: F32Param,
    fill: F32Param,
    voxel: F32Param,
    gothic: F32Param,
    ink: F32Param,
    line: F32Param,
    crease: F32Param,
    /// The view the scene was last set up for (NaN: not yet).
    set_for: f32,
    /// Frames the set-up is still applied on (a tier change puts the
    /// effects back to the tier's own list, the ink outline off).
    again: u32,
    /// The heap's model once built.
    model: Option<ModelId>,
    /// The voxel block's model once built.
    vmodel: Option<ModelId>,
    /// The Gothic heap's model once built.
    gmodel: Option<ModelId>,
}

/// The floor's colour by default (drawn at twice it): the reference's warm
/// mid grey, lighter towards the camera than the backdrop.
const FLOOR: [f32; 3] = [0.276, 0.262, 0.26];
/// The backdrop's colour (linear, before the exposure): the reference's warm
/// mid grey (about 124, 120, 118 as drawn).
const BACK: [f32; 3] = [0.502, 0.469, 0.451];
/// The reference view: heading (degrees from +z towards +x), the heap's
/// turn (degrees: its long end away on the right), aim height (m),
/// elevation (degrees), distance (m), vertical field of view (degrees: a
/// long lens).
const YAW: f32 = 0.0;
const TURN: f32 = 20.0;
const AIM: f32 = 0.11;
const EL: f32 = 12.0;
const DIST: f32 = 3.05;
const FOV: f32 = 12.8;
/// The key light's heading off the camera's (degrees; negative from the
/// left) and elevation, its size (degrees) and strength, and the fill.
const SUN: f32 = -85.0;
const SUN_EL: f32 = 18.0;
const SOFT: f32 = 9.0;
const LIGHT: f32 = 3.85;
const FILL: f32 = 0.8;
const CONTACT: f32 = 0.5;

/// The voxel block's reference view (column 83): heading, aim height (m),
/// elevation (degrees), distance (m), field of view (degrees), the key's
/// heading off the camera's and elevation, its size, strength and the fill,
/// and the studio's neutral grey (floor colour, drawn at twice it, and the
/// backdrop).
const V_YAW: f32 = 36.0;
const V_AIM: f32 = 0.33;
const V_EL: f32 = 33.0;
const V_DIST: f32 = 3.65;
const V_FOV: f32 = 19.0;
const V_SUN: f32 = -28.0;
const V_SUN_EL: f32 = 62.0;
const V_SOFT: f32 = 12.0;
const V_LIGHT: f32 = 2.3;
const V_FILL: f32 = 0.8;
const V_FLOOR: [f32; 3] = [0.278, 0.282, 0.292];
const V_BACK: [f32; 3] = [0.67, 0.67, 0.67];

/// The Gothic heap's reference view (column 183): heading, the heap's turn
/// (its long side across the frame), aim height (m), elevation (degrees),
/// distance (m), field of view (degrees), the key's heading off the camera's
/// and elevation, its size, strength and the fill, and the cold grey set
/// (the floor's colour, drawn at twice it, and the backdrop).
const G_YAW: f32 = 0.0;
const G_TURN: f32 = 0.0;
const G_AIM: f32 = 0.0;
const G_EL: f32 = 32.0;
const G_DIST: f32 = 3.08;
const G_FOV: f32 = 14.0;
const G_SUN: f32 = -60.0;
const G_SUN_EL: f32 = 48.0;
const G_SOFT: f32 = 10.0;
const G_LIGHT: f32 = 2.1;
const G_FILL: f32 = 1.0;
const G_FLOOR: [f32; 3] = [0.17, 0.19, 0.25];
const G_BACK: [f32; 3] = [0.4, 0.45, 0.6];
/// The Gothic ink: how dark, how wide (px) and how readily a crease between
/// two faces is drawn.
const INK: f32 = 1.0;
const LINE: f32 = 2.0;
const CREASE: f32 = 1.4;

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let f = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(name, v).range(lo, hi).describe(what);
    let view =
        kit.param_f32(f("kit.proc_field.loam_view", 0.0, 0.0, 2.0, "0 the dark loam's reference view, 1 a close-up of the clods on the lower slope, 2 low along the floor").step(1.0))?;
    let yaw = kit.param_f32(f("kit.proc_field.loam_yaw", YAW, -180.0, 180.0, "The camera's heading round the heap (degrees from +z towards +x)"))?;
    let turn = kit.param_f32(f("kit.proc_field.loam_turn", TURN, -180.0, 180.0, "The heap's turn on the floor (degrees)"))?;
    let aim = kit.param_f32(f("kit.proc_field.loam_aim", AIM, -0.2, 0.5, "The reference view's aim: the height the camera looks at (m)"))?;
    let el = kit.param_f32(f("kit.proc_field.loam_el", EL, 0.0, 85.0, "The reference view's elevation (degrees above the floor)"))?;
    let dist = kit.param_f32(f("kit.proc_field.loam_dist", DIST, 0.3, 12.0, "The reference view's distance from its aim (m)"))?;
    let fov = kit.param_f32(f("kit.proc_field.loam_fov", FOV, 4.0, 60.0, "The reference view's vertical field of view (degrees)"))?;
    let sun = kit.param_f32(f("kit.proc_field.loam_sun", SUN, -180.0, 180.0, "The key light's heading off the camera's (degrees; negative from the left)"))?;
    let sun_el = kit.param_f32(f("kit.proc_field.loam_sun_el", SUN_EL, 10.0, 85.0, "The key light's elevation (degrees)"))?;
    let soft = kit.param_f32(f("kit.proc_field.loam_soft", SOFT, 1.0, 20.0, "The key light's size: how soft the heap's shadow is (degrees)"))?;
    let light = kit.param_f32(f("kit.proc_field.loam_light", LIGHT, 0.2, 6.0, "The key light's strength"))?;
    let fill = kit.param_f32(f("kit.proc_field.loam_fill", FILL, 0.0, 2.0, "The studio's even fill light"))?;
    let contact = kit.param_f32(f("kit.proc_field.loam_contact", CONTACT, 0.0, 1.0, "How dark the floor is right under the heap's foot (soft contact; 0: none)"))?;
    let floor = kit.param_vec3(ParamDef::color("kit.proc_field.loam_floor", FLOOR).describe("The studio floor's colour under the heap"))?;
    let back = kit.param_vec3(ParamDef::color("kit.proc_field.loam_back", BACK).describe("The studio backdrop's colour behind the heap (linear, before the exposure)"))?;
    let voxel = kit.param_f32(f("kit.proc_field.loam_voxel", 0.0, 0.0, 1.0, "1: the Voxel style's block of dark loam (column 83) under its own reference's view; 0: the heap").step(1.0))?;
    let gothic = kit.param_f32(
        f("kit.proc_field.loam_gothic", 0.0, 0.0, 1.0, "1: the Gothic Hand-Drawn heap of dark loam (column 183) in its ink, under its own reference's view; 0: the photoreal heap").step(1.0),
    )?;
    let ink = kit.param_f32(f("kit.proc_field.loam_ink", INK, 0.0, 1.0, "The Gothic heap's ink: how dark its outlines are"))?;
    let line = kit.param_f32(f("kit.proc_field.loam_line", LINE, 0.0, 4.0, "The Gothic heap's ink outline width (px)"))?;
    let crease = kit.param_f32(f("kit.proc_field.loam_crease", CREASE, 0.0, 3.0, "How readily the Gothic ink draws a crease between two faces"))?;
    kit.resource(Loam {
        view,
        yaw,
        turn,
        aim,
        el,
        dist,
        fov,
        sun,
        sun_el,
        soft,
        floor,
        back,
        contact,
        light,
        fill,
        voxel,
        gothic,
        ink,
        line,
        crease,
        set_for: f32::NAN,
        again: 0,
        model: None,
        vmodel: None,
        gmodel: None,
    });
    Ok(())
}

fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(v) = reg.value(id).and_then(|like| evani_procedural::studio::coerce(like, v))
    {
        let _ = reg.set(id, v);
    }
}

/// A camera `dist` off at `el` degrees up, heading `yaw`, on `target`.
fn orbit(yaw: f32, el: f32, dist: f32, target: [f32; 3], fov: f32) -> CameraPose {
    let (y, e) = (yaw.to_radians(), el.to_radians());
    CameraPose {
        eye: [target[0] + dist * e.cos() * y.sin(), target[1] + dist * e.sin(), target[2] + dist * e.cos() * y.cos()],
        target,
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov,
    }
}

/// The voxel block's model: built once from the library.
fn vmodel(world: &mut World) -> Option<ModelId> {
    let mut g = *world.res::<Loam>();
    if g.vmodel.is_none() {
        let parts = soil::voxel::block(soil::voxel::CELLS, soil::voxel::SIZE, 83);
        let surfaced: Vec<_> = parts.iter().filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice()))).collect();
        let bytes = evani_procedural::surface::glb_given(&surfaced)?;
        let mut models = world.try_res_mut::<Models>()?;
        g.vmodel = Some(models.add_glb("procedural/soil-dark-loam-voxel.glb", &bytes));
        drop(models);
        *world.res_mut::<Loam>() = g;
    }
    g.vmodel
}

/// The Gothic heap's model: built once from the library.
fn gmodel(world: &mut World) -> Option<ModelId> {
    let mut g = *world.res::<Loam>();
    if g.gmodel.is_none() {
        let parts = soil::gothic::heap(soil::RADIUS, soil::HEIGHT, 69, 1.0);
        let surfaced: Vec<_> = parts.iter().filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice()))).collect();
        let bytes = evani_procedural::surface::glb_given(&surfaced)?;
        let mut models = world.try_res_mut::<Models>()?;
        g.gmodel = Some(models.add_glb("procedural/soil-dark-loam-gothic.glb", &bytes));
        drop(models);
        *world.res_mut::<Loam>() = g;
    }
    g.gmodel
}

/// The heap's model: built once from the library and handed to the models.
fn model(world: &mut World) -> Option<ModelId> {
    let mut g = *world.res::<Loam>();
    if g.model.is_none() {
        let parts = soil::heap(soil::RADIUS, soil::HEIGHT, 69, 1.0);
        let surfaced: Vec<_> = parts.iter().filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice()))).collect();
        let bytes = evani_procedural::surface::glb_given(&surfaced)?;
        let mut models = world.try_res_mut::<Models>()?;
        g.model = Some(models.add_glb("procedural/soil-dark-loam.glb", &bytes));
        drop(models);
        *world.res_mut::<Loam>() = g;
    }
    g.model
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<Loam>();
    let (view, yaw, turn, aim, el, dist, fov, sun, sun_el, soft, light, fill, voxel, gothic, back, pen) = {
        let reg = world.res::<ParamRegistry>();
        let voxel = reg.f32(g.voxel) > 0.5;
        let gothic = !voxel && reg.f32(g.gothic) > 0.5;
        // The voxel block and the Gothic heap keep their own references'
        // views while the heap's params stay at their defaults.
        let pick = |p: F32Param, d: f32, v: f32, gv: f32| {
            let x = reg.f32(p);
            if x != d {
                x
            } else if voxel {
                v
            } else if gothic {
                gv
            } else {
                x
            }
        };
        let back = reg.vec3(g.back);
        (
            reg.f32(g.view).round().clamp(0.0, 2.0),
            pick(g.yaw, YAW, V_YAW, G_YAW),
            // The voxel block keeps its own reference's square-on turn.
            pick(g.turn, TURN, 0.0, G_TURN),
            pick(g.aim, AIM, V_AIM, G_AIM),
            pick(g.el, EL, V_EL, G_EL),
            pick(g.dist, DIST, V_DIST, G_DIST),
            pick(g.fov, FOV, V_FOV, G_FOV),
            pick(g.sun, SUN, V_SUN, G_SUN),
            pick(g.sun_el, SUN_EL, V_SUN_EL, G_SUN_EL),
            pick(g.soft, SOFT, V_SOFT, G_SOFT),
            pick(g.light, LIGHT, V_LIGHT, G_LIGHT),
            pick(g.fill, FILL, V_FILL, G_FILL),
            voxel,
            gothic,
            if voxel {
                V_BACK
            } else if gothic && back == BACK {
                G_BACK
            } else {
                back
            },
            [reg.f32(g.ink), reg.f32(g.line), reg.f32(g.crease)],
        )
    };
    let cam = match (view as u32, voxel, gothic) {
        (1, true, _) => orbit(yaw, 32.0, 1.6, [0.2, 0.62, 0.2], 18.0),
        (2, true, _) => orbit(yaw - 12.0, 8.0, 2.2, [-0.1, 0.36, 0.0], 18.0),
        (1, false, true) => orbit(yaw - 18.0, 30.0, 1.3, [-0.22, 0.1, 0.08], 16.0),
        (2, false, true) => orbit(yaw + 14.0, 7.0, 1.5, [0.1, 0.06, 0.25], 18.0),
        (1, false, false) => orbit(yaw - 24.0, 24.0, 1.1, [-0.2, 0.09, 0.2], 16.0),
        (2, false, false) => orbit(yaw + 20.0, 6.0, 1.3, [0.12, 0.05, 0.3], 18.0),
        _ => orbit(yaw, el, dist, [0.0, aim, 0.0], fov),
    };
    let key = view * 1000.0
        + sun
        + sun_el * 0.0031
        + soft * 0.37
        + light * 7.7
        + fill * 3.3
        + dist * 0.001
        + yaw * 0.013
        + (back[0] * 1.3 + back[1] * 2.9 + back[2] * 5.1) * 0.01
        + if voxel { 5000.0 } else { 0.0 }
        + if gothic { 9000.0 + pen[0] * 3.7 + pen[1] * 5.3 + pen[2] * 7.1 } else { 0.0 };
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
        // A soft key from the camera's upper left, a broad neutral fill.
        let (e, az) = (sun_el.to_radians(), (yaw + sun).to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), e.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 1.0, 1.0]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(light));
        // The heap's fill a little cool, so its shade stays a neutral
        // dark brown (a warm fill read orange in the darks).
        let tint = if voxel {
            [1.0, 1.0, 1.025]
        } else if gothic {
            // The Gothic shade neutral: the cold set and the paint give its
            // blue-grey.
            [1.0, 1.0, 1.0]
        } else {
            [0.94, 1.0, 1.12]
        };
        set(&mut reg, "render.ambient", ParamValue::Color([fill * tint[0], fill * tint[1], fill * tint[2]]));
        set(&mut reg, "render.ao.strength", ParamValue::F32(if voxel { 0.9 } else { 0.7 }));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.8, 0.8, 0.8]));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.3, 0.3, 0.3]));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.04));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.3));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.6));
        // A crumbly soil mirrors nothing of the room.
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.0));
        set(&mut reg, "render.exposure", ParamValue::F32(0.5));
        set(&mut reg, "render.clear_color", ParamValue::Color(back));
        // The seamless sweep: the floor fades into the backdrop behind.
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(dist + 0.6));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(dist + 3.0));
        // The reference's backdrop darkens a little to its corners.
        set(&mut reg, "fx.vignette.intensity", ParamValue::F32(if voxel { 0.12 } else { 0.05 }));
        set(&mut reg, "fx.vignette.radius", ParamValue::F32(0.62));
        set(&mut reg, "fx.vignette.softness", ParamValue::F32(0.9));
        set(&mut reg, "fx.vignette.roundness", ParamValue::F32(0.6));
        // A small shadow box: the heap is under a metre across.
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(if voxel { 4.0 } else { 3.0 }));
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0001));
        set(&mut reg, "fx.shadows.normal_offset", ParamValue::F32(0.004));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(soft));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.35));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.on", ParamValue::Bool(true));
        set(&mut reg, "kit.proc_field.facet_floor.broad", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.fine", ParamValue::F32(0.04));
        set(&mut reg, "kit.proc_field.facet_floor.contact", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.far", ParamValue::F32(0.0));
        // The Gothic ink: drawn lines on every edge the depth shows and on
        // the creases between the clods' faces.
        let [ink, line, crease] = pen;
        set(&mut reg, "fx.outline.enabled", ParamValue::Bool(gothic && ink > 0.0));
        if gothic {
            set(&mut reg, "fx.outline.thickness", ParamValue::F32(line));
            set(&mut reg, "fx.outline.strength", ParamValue::F32(ink));
            set(&mut reg, "fx.outline.crease", ParamValue::F32(crease));
            set(&mut reg, "fx.outline.depth_sensitivity", ParamValue::F32(8.0));
            set(&mut reg, "fx.outline.color", ParamValue::Color([0.008, 0.009, 0.014]));
            set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.0));
            set(&mut reg, "look.stylizedpbr.spec", ParamValue::F32(0.08));
            set(&mut reg, "render.ao.radius", ParamValue::F32(0.03));
            set(&mut reg, "render.saturation", ParamValue::F32(1.0));
        }
        drop(reg);
        // Nothing of the library is placed: the heap is drawn below.
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        *world.res_mut::<Loam>() = g;
    }
    let id = if voxel {
        vmodel(world)
    } else if gothic {
        gmodel(world)
    } else {
        model(world)
    };
    if let Some(id) = id
        && let Some(mut models) = world.try_res_mut::<Models>()
    {
        let q = evani_render::math::quat_axis_angle([0.0, 1.0, 0.0], turn.to_radians());
        models.draw(ModelInstance::new(id, [0.0, 0.0, 0.0]).rotation(q));
    }
    let (rgb, contact) = {
        let reg = world.res::<ParamRegistry>();
        let rgb = reg.vec3(g.floor);
        let rgb = match (voxel, gothic) {
            (true, _) if rgb == FLOOR => V_FLOOR,
            (false, true) if rgb == FLOOR => G_FLOOR,
            _ => rgb,
        };
        (rgb, if voxel { 0.0 } else { reg.f32(g.contact) })
    };
    let floor = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, 0.0, 0.0]);
    f.scale = [400.0, 1.0, 400.0];
    f.material = floor;
    f.color = [rgb[0] * 2.0, rgb[1] * 2.0, rgb[2] * 2.0, 1.0];
    rw.draw_mesh(f);
    if contact > 0.0 {
        // Soft contact round the heap's foot, where it thins to the floor.
        rw.blob_strength = contact;
        let n = 12;
        for i in 0..n {
            let a = (i as f32 / n as f32 * std::f32::consts::TAU) + turn.to_radians();
            let r = soil::RADIUS * 0.8;
            rw.draw_blob([a.cos() * r, -0.03, a.sin() * r], soil::RADIUS * 0.42);
        }
    }
}
