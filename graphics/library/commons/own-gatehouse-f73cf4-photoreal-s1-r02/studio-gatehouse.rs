// evani-block slot: pebbles 24400
// evani-block feature: gatehouse

//! The gatehouse's live scene (feature `gatehouse`, Evani.commons column
//! 244, photoreal, 2026-12-10): the procedural library's gatehouse
//! (`evani_procedural_lib::own_gatehouse::parts`) in the engine's realism
//! studio under its reference picture's camera and light (a studio still:
//! the front gable and its pointed archway on the left, the long wall
//! running back on the right, seen from a little above through a longish
//! lens; a soft key from the front left, a warm grey sweep). In the
//! pebbles' scene slot, whose floor pass it shares; the building is drawn as
//! one model the scene makes itself, as the beach sand's scene does
//! (src/sandbeach.rs).
//!
//! `kit.proc_field.gatehouse_view`: 0 the reference's view, 1 the archway
//! close up, 2 the roof and the stack, 3 the long wall and a slit window,
//! 4 the building from behind.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_procedural_lib::own_gatehouse as gate;
use evani_render::model::{ModelId, ModelInstance, Models};
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct Gatehouse {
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
    exposure: F32Param,
    room: F32Param,
    seed: F32Param,
    floor: Vec3Param,
    backdrop: Vec3Param,
    /// What the scene was last set up for (NaN: not yet).
    set_for: f32,
    /// Frames the set-up is still applied on (a tier change puts the
    /// tier's own values back).
    again: u32,
    model: Option<ModelId>,
    built_for: f32,
}

/// The floor's colour by default (drawn at twice it) and the backdrop
/// behind its far edge: the reference's warm grey.
const FLOOR: [f32; 3] = [0.47, 0.422, 0.405];
const BACKDROP: [f32; 3] = [0.611, 0.491, 0.453];
/// The reference view: heading (degrees from +z towards +x), elevation
/// (degrees), distance (m), vertical field of view (degrees) and its aim.
const YAW: f32 = 25.5;
const EL: f32 = 0.4;
const DIST: f32 = 25.1;
const FOV: f32 = 20.8;
const AIM: [f32; 3] = [-0.2, 3.34, 0.53];
/// The key light's heading off the camera's (degrees; negative from the
/// left: well to the camera's left, so the long wall and the passage lie in
/// the room's soft shade and the building's shadow falls to its right, as
/// the reference's) and elevation, its size (degrees) and strength, and the
/// room's fill.
const SUN: f32 = -55.0;
const SUN_EL: f32 = 42.0;
const SOFT: f32 = 8.0;
const LIGHT: f32 = 0.8;
const FILL: f32 = 1.1;
const EXPOSURE: f32 = 0.6;
const ROOM: f32 = 1.0;

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let f = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(name, v).range(lo, hi).describe(what);
    let view = kit.param_f32(f("kit.proc_field.gatehouse_view", 0.0, 0.0, 4.0, "0 the gatehouse's reference view, 1 the archway close up, 2 the roof and the stack, 3 the long wall and a slit window, 4 from behind").step(1.0))?;
    let yaw = kit.param_f32(f("kit.proc_field.gatehouse_yaw", YAW, -180.0, 180.0, "The camera's heading round the gatehouse (degrees from +z towards +x)"))?;
    let el = kit.param_f32(f("kit.proc_field.gatehouse_el", EL, -5.0, 85.0, "The reference view's elevation (degrees above its aim)"))?;
    let dist = kit.param_f32(f("kit.proc_field.gatehouse_dist", DIST, 2.0, 60.0, "The reference view's distance from its aim (m)"))?;
    let fov = kit.param_f32(f("kit.proc_field.gatehouse_fov", FOV, 4.0, 60.0, "The reference view's vertical field of view (degrees)"))?;
    let aim = kit.param_vec3(ParamDef::vec3("kit.proc_field.gatehouse_aim", AIM).describe("The point the reference view looks at (m)"))?;
    let sun = kit.param_f32(f("kit.proc_field.gatehouse_sun", SUN, -180.0, 180.0, "The key light's heading off the camera's (degrees; negative from the left)"))?;
    let sun_el = kit.param_f32(f("kit.proc_field.gatehouse_sun_el", SUN_EL, 10.0, 85.0, "The key light's elevation (degrees)"))?;
    let soft = kit.param_f32(f("kit.proc_field.gatehouse_soft", SOFT, 1.0, 20.0, "The key light's size: how soft the shadows are (degrees)"))?;
    let light = kit.param_f32(f("kit.proc_field.gatehouse_light", LIGHT, 0.0, 8.0, "The key light's strength"))?;
    let fill = kit.param_f32(f("kit.proc_field.gatehouse_fill", FILL, 0.0, 3.0, "The studio's even fill light"))?;
    let exposure = kit.param_f32(f("kit.proc_field.gatehouse_exposure", EXPOSURE, 0.05, 4.0, "The camera's exposure"))?;
    let room = kit.param_f32(f("kit.proc_field.gatehouse_room", ROOM, 0.0, 2.0, "The room's own light on the gatehouse (the image-based fill)"))?;
    let seed = kit.param_f32(f("kit.proc_field.gatehouse_seed", gate::SEED as f32, 0.0, 9999.0, "The gatehouse's seed").step(1.0))?;
    let floor = kit.param_vec3(ParamDef::color("kit.proc_field.gatehouse_floor", FLOOR).describe("The studio floor's colour under the gatehouse"))?;
    let backdrop = kit.param_vec3(ParamDef::color("kit.proc_field.gatehouse_backdrop", BACKDROP).describe("The studio backdrop's colour behind the floor"))?;
    kit.resource(Gatehouse { view, yaw, el, dist, fov, aim, sun, sun_el, soft, light, fill, exposure, room, seed, floor, backdrop, set_for: f32::NAN, again: 0, model: None, built_for: f32::NAN });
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

/// The gatehouse's model: built from the library for the seed and handed
/// to the models (again when the seed changes).
fn model(world: &mut World, seed: f32) -> Option<ModelId> {
    let mut g = *world.res::<Gatehouse>();
    if g.model.is_none() || g.built_for != seed {
        let parts = gate::parts(seed as u32, 1.0);
        let surfaced: Vec<_> = parts.iter().filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice()))).collect();
        let bytes = evani_procedural::surface::glb_given(&surfaced)?;
        let mut models = world.try_res_mut::<Models>()?;
        g.model = Some(models.add_glb(&format!("procedural/gatehouse-{}.glb", seed as u32), &bytes));
        drop(models);
        g.built_for = seed;
        *world.res_mut::<Gatehouse>() = g;
    }
    g.model
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<Gatehouse>();
    let (k, aim, floor, backdrop) = {
        let reg = world.res::<ParamRegistry>();
        (
            [reg.f32(g.view).round().clamp(0.0, 4.0), reg.f32(g.yaw), reg.f32(g.el), reg.f32(g.dist), reg.f32(g.fov), reg.f32(g.sun), reg.f32(g.sun_el), reg.f32(g.soft), reg.f32(g.light), reg.f32(g.fill), reg.f32(g.exposure), reg.f32(g.room), reg.f32(g.seed).round()],
            reg.vec3(g.aim),
            reg.vec3(g.floor),
            reg.vec3(g.backdrop),
        )
    };
    let [view, yaw, el, dist, fov, sun, sun_el, soft, light, fill, exposure, room, seed] = k;
    let (hw, hl) = (gate::W * 0.5, gate::L * 0.5);
    let (cam, off) = match view as u32 {
        1 => (orbit(yaw - 10.0, 4.0, 7.5, [0.0, 1.9, hl], 30.0), 7.5),
        2 => (orbit(yaw + 12.0, 26.0, 8.5, [0.6, 5.6, -0.6], 30.0), 8.5),
        3 => (orbit(yaw + 44.0, 8.0, 5.4, [hw, 1.9, -0.4], 32.0), 5.4),
        4 => (orbit(yaw + 190.0, 16.0, dist, aim, fov), dist),
        _ => (orbit(yaw, el, dist, aim, fov), dist),
    };
    // Set up again whenever the view, a light knob or the backdrop changes.
    let key = k.iter().take(12).enumerate().fold(0.0f32, |a, (i, v)| a + v * (1.0 + i as f32 * 0.37)) + backdrop[0] * 17.0 + backdrop[1] * 19.0 + backdrop[2] * 23.0;
    let key = key + world.try_res::<evani_core::tiers::Tiers>().map_or(0.0, |t| t.active_index() as f32 * 13.7);
    if key != g.set_for {
        g.again = 4;
    }
    if g.again > 0 {
        g.again -= 1;
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key from beside the camera, a broad warm fill.
        let (e, az) = (sun_el.to_radians(), (yaw + sun).to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), e.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 0.97, 0.93]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(light));
        set(&mut reg, "render.ambient", ParamValue::Color([fill, fill * 0.99, fill * 0.97]));
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.6));
        set(&mut reg, "render.ao.radius", ParamValue::F32(0.35));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.84, 0.82, 0.8]));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.8, 0.77, 0.73]));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.0));
        // Matt stone: hardly a glint, nothing of the room mirrored.
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.06));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.6));
        set(&mut reg, "look.stylizedpbr.fill_yaw", ParamValue::F32(110.0));
        set(&mut reg, "look.stylizedpbr.fill_pitch", ParamValue::F32(20.0));
        set(&mut reg, "look.stylizedpbr.fill_r", ParamValue::F32(1.0));
        set(&mut reg, "look.stylizedpbr.fill_g", ParamValue::F32(0.97));
        set(&mut reg, "look.stylizedpbr.fill_b", ParamValue::F32(0.93));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(room));
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.04));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.clear_color", ParamValue::Color(backdrop));
        // The seamless sweep: the floor fades into the backdrop behind.
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(off + 6.0));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(off + 30.0));
        set(&mut reg, "fx.vignette.intensity", ParamValue::F32(0.1));
        set(&mut reg, "fx.vignette.radius", ParamValue::F32(0.7));
        set(&mut reg, "fx.vignette.softness", ParamValue::F32(0.9));
        set(&mut reg, "fx.vignette.roundness", ParamValue::F32(0.6));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(off + 10.0));
        set(&mut reg, "fx.shadows.strength", ParamValue::F32(1.0));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(soft));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.15));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.on", ParamValue::Bool(true));
        set(&mut reg, "kit.proc_field.facet_floor.broad", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.fine", ParamValue::F32(0.03));
        set(&mut reg, "kit.proc_field.facet_floor.contact", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.far", ParamValue::F32(0.0));
        drop(reg);
        // Nothing of the library is placed: the gatehouse is drawn below.
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        let now = *world.res::<Gatehouse>();
        *world.res_mut::<Gatehouse>() = Gatehouse { set_for: g.set_for, again: g.again, ..now };
    }
    if let Some(id) = model(world, seed)
        && let Some(mut models) = world.try_res_mut::<Models>()
    {
        models.draw(ModelInstance::new(id, [0.0, 0.0, 0.0]));
    }
    let stone = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.002, 0.0]);
    f.scale = [4000.0, 1.0, 4000.0];
    f.material = stone;
    f.color = [floor[0] * 2.0, floor[1] * 2.0, floor[2] * 2.0, 1.0];
    rw.draw_mesh(f);
}
