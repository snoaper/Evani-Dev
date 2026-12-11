// evani-block slot: pebbles 325
// evani-block feature: leafoak
// evani-block run: all(feature = "leafoak", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak", feature = "foam", feature = "hedgerow", feature = "scar", feature = "croad", feature = "sandbeach")))
// The oak leaves' scene (feature `leafoak`, Evani.commons column 154,
// photoreal; it turns on `pebbles` and with it the floor pass).

//! The oak leaves' live scene (feature `leafoak`, Evani.commons column 154,
//! photoreal, 2026-12-01): the procedural library's cut sprig of oak leaves
//! (`evani_procedural_lib::oak_leaves::sprig`, the catalogue's `leaf.oak` as
//! real leaves on their twig) in the engine's realism studio under its
//! reference picture's camera and light (a studio still: the sprig propped
//! on the floor, its cut end at the lower left, its leaves fanned toward
//! the camera, the biggest hanging to the floor at the lower right, seen
//! three-quarter from above through a long lens, a soft key light from the
//! upper left in front, a neutral grey sweep that darkens toward the top),
//! so it can be tuned and shot beside the reference. Adapted from the beach
//! sand's scene (src/sandbeach.rs, column 151), whose floor pass and key
//! fall-off it shares; the sprig is drawn as one model the scene builds
//! itself (the material has no library asset to place).
//!
//! `kit.proc_field.leafoak_view`: 0 the reference's view, 1 a close-up of
//! the tall leaf's blade and the buds, 2 low along the floor from the left.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_procedural_lib::oak_leaves;
use evani_render::model::{ModelId, ModelInstance, Models};
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct LeafOak {
    view: F32Param,
    yaw: F32Param,
    turn: F32Param,
    aim: F32Param,
    aim_x: F32Param,
    el: F32Param,
    dist: F32Param,
    fov: F32Param,
    sun: F32Param,
    sun_el: F32Param,
    soft: F32Param,
    floor: Vec3Param,
    backdrop: Vec3Param,
    fall: F32Param,
    fall_front: F32Param,
    cool: F32Param,
    grip: F32Param,
    light: F32Param,
    fill: F32Param,
    exposure: F32Param,
    wrap: F32Param,
    room: F32Param,
    seed: F32Param,
    /// The view the scene was last set up for (NaN: not yet).
    set_for: f32,
    /// The sprig's model once built, and the seed it was built for.
    model: Option<ModelId>,
    built_for: f32,
}

/// The floor's colour by default (drawn at twice it): the reference's
/// neutral grey, a shade warm.
const FLOOR: [f32; 3] = [0.322, 0.313, 0.33];
/// The backdrop behind the floor's far edge: darker, as the reference's
/// sweep darkens toward the top of the frame.
const BACKDROP: [f32; 3] = [0.203, 0.196, 0.206];
/// The reference view: heading (degrees from +z towards +x), the sprig's
/// turn (degrees), aim (m across the frame and up), elevation (degrees),
/// distance (m), vertical field of view (degrees: a long lens).
const YAW: f32 = 0.0;
const TURN: f32 = 0.0;
const AIM: f32 = 0.083;
const AIM_X: f32 = -0.008;
const EL: f32 = 28.0;
const DIST: f32 = 0.7;
const FOV: f32 = 20.0;
/// The key light's heading off the camera's (degrees; negative from the
/// left) and elevation, its size (degrees) and strength, and the fill.
const SUN: f32 = -52.0;
const SUN_EL: f32 = 50.0;
const SOFT: f32 = 20.0;
const LIGHT: f32 = 4.2;
const FILL: f32 = 0.44;
/// How much less light the floor gets at the frame's right edge than at
/// its left (the key stands on the left), and at its front edge than under
/// the sprig (0: an even floor).
const FALL: f32 = 0.25;
const FALL_FRONT: f32 = 0.26;
/// How cool the fill is (0: neutral).
const COOL: f32 = 0.2;
/// How far off a surface its shadow is looked up (m): small, so a leaf's
/// shadow starts right under it.
const GRIP: f32 = 0.0012;
const EXPOSURE: f32 = 0.36;
const WRAP: f32 = 0.2;
/// The room's own light on the sprig (the image-based fill).
const ROOM: f32 = 0.42;
/// The sprig's seed.
const SEED: f32 = oak_leaves::SEED as f32;

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let f = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(name, v).range(lo, hi).describe(what);
    let view = kit.param_f32(
        f("kit.proc_field.leafoak_view", 0.0, 0.0, 2.0, "0 the oak leaves' reference view, 1 a close-up of the tall leaf's blade and the buds, 2 low along the floor from the left").step(1.0),
    )?;
    let yaw = kit.param_f32(f("kit.proc_field.leafoak_yaw", YAW, -180.0, 180.0, "The camera's heading round the sprig (degrees from +z towards +x)"))?;
    let turn = kit.param_f32(f("kit.proc_field.leafoak_turn", TURN, -180.0, 180.0, "The sprig's turn on the floor (degrees)"))?;
    let aim = kit.param_f32(f("kit.proc_field.leafoak_aim", AIM, -0.2, 0.5, "The reference view's aim: the height the camera looks at (m)"))?;
    let aim_x = kit.param_f32(f("kit.proc_field.leafoak_aim_x", AIM_X, -0.5, 0.5, "The reference view's aim across the frame (m, along the camera's right)"))?;
    let el = kit.param_f32(f("kit.proc_field.leafoak_el", EL, 0.0, 85.0, "The reference view's elevation (degrees above the floor)"))?;
    let dist = kit.param_f32(f("kit.proc_field.leafoak_dist", DIST, 0.3, 12.0, "The reference view's distance from its aim (m)"))?;
    let fov = kit.param_f32(f("kit.proc_field.leafoak_fov", FOV, 4.0, 60.0, "The reference view's vertical field of view (degrees)"))?;
    let sun = kit.param_f32(f("kit.proc_field.leafoak_sun", SUN, -180.0, 180.0, "The key light's heading off the camera's (degrees; positive from the right)"))?;
    let sun_el = kit.param_f32(f("kit.proc_field.leafoak_sun_el", SUN_EL, 10.0, 85.0, "The key light's elevation (degrees)"))?;
    let soft = kit.param_f32(f("kit.proc_field.leafoak_soft", SOFT, 1.0, 20.0, "The key light's size: how soft the sprig's shadow is (degrees)"))?;
    let light = kit.param_f32(f("kit.proc_field.leafoak_light", LIGHT, 0.2, 6.0, "The key light's strength"))?;
    let fill = kit.param_f32(f("kit.proc_field.leafoak_fill", FILL, 0.0, 2.0, "The studio's even fill light"))?;
    let exposure = kit.param_f32(f("kit.proc_field.leafoak_exposure", EXPOSURE, 0.05, 4.0, "The camera's exposure"))?;
    let wrap = kit.param_f32(f("kit.proc_field.leafoak_wrap", WRAP, 0.0, 1.0, "How far the key light wraps round into the shade (the look's wrap)"))?;
    let room = kit.param_f32(f("kit.proc_field.leafoak_room", ROOM, 0.0, 2.0, "The room's own light on the sprig (the image-based fill)"))?;
    let fall = kit.param_f32(f("kit.proc_field.leafoak_fall", FALL, 0.0, 0.7, "How much less light reaches the frame's right edge than its left (the key's fall-off; 0: even)"))?;
    let fall_front = kit.param_f32(f("kit.proc_field.leafoak_fall_front", FALL_FRONT, 0.0, 0.7, "How much less light reaches the floor at the frame's front edge than under the sprig (0: even)"))?;
    let grip = kit.param_f32(f("kit.proc_field.leafoak_grip", GRIP, 0.0002, 0.01, "How far off a surface its shadow is looked up (m; small: shadows start at the foot of what casts them)"))?;
    let cool = kit.param_f32(f("kit.proc_field.leafoak_cool", COOL, 0.0, 1.0, "How cool the fill light is (0: neutral)"))?;
    let seed = kit.param_f32(f("kit.proc_field.leafoak_seed", SEED, 0.0, 9999.0, "The sprig's seed").step(1.0))?;
    let floor = kit.param_vec3(ParamDef::color("kit.proc_field.leafoak_floor", FLOOR).describe("The studio floor's colour under the sprig"))?;
    let backdrop = kit.param_vec3(ParamDef::color("kit.proc_field.leafoak_backdrop", BACKDROP).describe("The studio backdrop's colour behind the floor"))?;
    kit.resource(LeafOak {
        view,
        yaw,
        turn,
        aim,
        aim_x,
        el,
        dist,
        fov,
        sun,
        sun_el,
        soft,
        floor,
        backdrop,
        fall,
        fall_front,
        cool,
        grip,
        light,
        fill,
        exposure,
        wrap,
        room,
        seed,
        set_for: f32::NAN,
        model: None,
        built_for: f32::NAN,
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

/// The sprig's model: built from the library for the seed and handed to the
/// models (again when the seed changes).
fn model(world: &mut World, seed: f32) -> Option<ModelId> {
    let mut g = *world.res::<LeafOak>();
    if g.model.is_none() || g.built_for != seed {
        let parts = oak_leaves::sprig(seed as u32, 1.0);
        let surfaced: Vec<_> = parts.iter().filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice()))).collect();
        let bytes = evani_procedural::surface::glb_given(&surfaced)?;
        let mut models = world.try_res_mut::<Models>()?;
        g.model = Some(models.add_glb(&format!("procedural/leaves-oak-{}.glb", seed as u32), &bytes));
        drop(models);
        g.built_for = seed;
        *world.res_mut::<LeafOak>() = g;
    }
    g.model
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<LeafOak>();
    let (view, yaw, turn, aim, aim_x, el, dist, fov, sun, sun_el, soft, light, fill, exposure, wrap, room, seed, backdrop, cool, grip) = {
        let reg = world.res::<ParamRegistry>();
        (
            reg.f32(g.view).round().clamp(0.0, 2.0),
            reg.f32(g.yaw),
            reg.f32(g.turn),
            reg.f32(g.aim),
            reg.f32(g.aim_x),
            reg.f32(g.el),
            reg.f32(g.dist),
            reg.f32(g.fov),
            reg.f32(g.sun),
            reg.f32(g.sun_el),
            reg.f32(g.soft),
            reg.f32(g.light),
            reg.f32(g.fill),
            reg.f32(g.exposure),
            reg.f32(g.wrap),
            reg.f32(g.room),
            reg.f32(g.seed).round(),
            reg.vec3(g.backdrop),
            reg.f32(g.cool),
            reg.f32(g.grip),
        )
    };
    let cam = match view as u32 {
        1 => orbit(yaw + 8.0, 30.0, 0.3, [-0.025, 0.125, -0.01], 20.0),
        2 => orbit(yaw - 40.0, 7.0, 0.75, [0.0, 0.07, 0.0], 20.0),
        _ => orbit(yaw, el, dist, [aim_x, aim, 0.0], fov),
    };
    let key = view * 1000.0
        + sun
        + sun_el * 0.0031
        + soft * 0.37
        + light * 7.7
        + fill * 3.3
        + dist * 0.001
        + (aim + aim_x) * 0.7
        + el * 0.019
        + fov * 0.023
        + yaw * 0.013
        + exposure * 11.3
        + wrap * 5.1
        + room * 2.9
        + backdrop[0] * 17.0
        + backdrop[1] * 19.0
        + backdrop[2] * 23.0
        + cool * 1.7
        + grip * 311.0;
    if key != g.set_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key from the upper left in front, a broad neutral fill.
        let (e, az) = (sun_el.to_radians(), (yaw + sun).to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), e.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 1.0, 1.0]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(light));
        set(&mut reg, "render.ambient", ParamValue::Color([fill * (1.0 - 0.1 * cool), fill, fill * (1.0 + 0.16 * cool)]));
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.55));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.8, 0.8, 0.8]));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.45, 0.45, 0.45]));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.04));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.22));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(room));
        // The leaves' wax mirrors a little of the room.
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.4));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.clear_color", ParamValue::Color(backdrop));
        // The seamless sweep: the floor fades into the backdrop behind.
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(dist - 0.3));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(dist + 1.3));
        // The reference's sweep darkens a little to its corners.
        set(&mut reg, "fx.vignette.intensity", ParamValue::F32(0.14));
        set(&mut reg, "fx.vignette.radius", ParamValue::F32(0.62));
        set(&mut reg, "fx.vignette.softness", ParamValue::F32(0.9));
        set(&mut reg, "fx.vignette.roundness", ParamValue::F32(0.6));
        // A small shadow box: the sprig is a quarter of a metre across.
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(1.0));
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0001));
        set(&mut reg, "fx.shadows.normal_offset", ParamValue::F32(grip));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(soft));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(wrap));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.on", ParamValue::Bool(true));
        set(&mut reg, "kit.proc_field.facet_floor.broad", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.fine", ParamValue::F32(0.03));
        set(&mut reg, "kit.proc_field.facet_floor.contact", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.far", ParamValue::F32(0.0));
        drop(reg);
        // Nothing of the library is placed: the sprig is drawn below.
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        *world.res_mut::<LeafOak>() = g;
    }
    if let Some(id) = model(world, seed)
        && let Some(mut models) = world.try_res_mut::<Models>()
    {
        let q = evani_render::math::quat_axis_angle([0.0, 1.0, 0.0], turn.to_radians());
        models.draw(ModelInstance::new(id, [0.0, 0.0, 0.0]).rotation(q));
    }
    let (rgb, fall, fall_front) = {
        let reg = world.res::<ParamRegistry>();
        (reg.vec3(g.floor), reg.f32(g.fall), reg.f32(g.fall_front))
    };
    let floor = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, 0.0, 0.0]);
    f.scale = [400.0, 1.0, 400.0];
    f.material = floor;
    f.color = [rgb[0] * 2.0, rgb[1] * 2.0, rgb[2] * 2.0, 1.0];
    rw.draw_mesh(f);
    let most = fall.max(fall_front);
    if most > 0.0 {
        // The key's fall-off: it stands close on the left, so the floor
        // (and the sprig with it) gets less of it to the right, and less
        // towards the camera. Two very broad soft discs, each laid so the
        // frame crosses its soft edge: none of it at the frame's left (or
        // under the sprig's middle), the asked share at the right (the
        // front). The darker of the two counts at a point.
        let s = (most * 1.25).min(1.0);
        rw.blob_strength = s;
        let y = yaw.to_radians();
        let (right, front) = ([y.cos(), -y.sin()], [y.sin(), y.cos()]);
        // The frame's half width and its front edge on the floor (m).
        let wide = dist * (0.5 * fov).to_radians().tan() * 1.5;
        let near = dist * el.to_radians().cos() - (dist * el.to_radians().sin() + aim) / (el + 0.5 * fov).to_radians().tan().max(0.1);
        for (share, dir, from, to) in [(fall, right, -wide, wide), (fall_front, front, -0.05, near)] {
            if share <= 0.0 {
                continue;
            }
            // How far out along the disc's soft edge the asked share lies
            // (the edge runs from 0.45 of the radius to the whole of it).
            let d = 0.45 + 0.55 * (0.5 - ((2.0 * share / s - 1.0).clamp(-1.0, 1.0).asin() / 3.0).sin());
            let r = ((to - from) / (1.0 - d).max(0.05)).min(15.0);
            let c = from + r;
            rw.draw_blob([dir[0] * c, 0.0, dir[1] * c], r);
        }
    }
}
