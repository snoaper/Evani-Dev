//! The apartment building's live scene (feature `apartment`, the Asset
//! Studio apartment buildings session, column 81, 2026-11-22): the
//! procedural library's apartment block (`buildings-apartment-buildings`) in
//! the engine's realism studio under its reference picture's camera and
//! light (a brick mid-rise seen from its front-left corner at standing eye
//! height through a longish lens, the front lit, the left side in half
//! shade, on a seamless neutral grey sweep under a soft key from the front).
//!
//! The camera is the one rounds 1 and 2 were scored from (the orbit about
//! the block's bounds: 30.9 degrees round to the left, 7.9 degrees under the
//! aim, a 21.5 degree lens), written out as an eye 1.6 m over the floor and
//! 59.7 m from an aim a little over the block's middle.
//!
//! `kit.proc_field.apartment_view`: 0 the reference's view, 1 the entrance
//! with the lower balconies either side, 2 a balcony bay from close by (the
//! glass, what stands behind it, the brick).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct Apartment {
    view: F32Param,
    yaw: F32Param,
    el: F32Param,
    dist: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    key: F32Param,
    fill: F32Param,
    ibl: F32Param,
    exposure: F32Param,
    floor: Vec3Param,
    backdrop: Vec3Param,
    /// The view the scene was last set up for (NaN: not yet).
    set_for: f32,
    /// The light it was last lit with (view, sun, key, fill, sky, exposure).
    lit_for: [f32; 7],
}

/// The floor's colour by default (drawn at twice it) and the backdrop's:
/// the reference's neutral studio grey (its floor a little lighter than its
/// backdrop: about 155 and 146 of 255 under the studio's light).
const FLOOR: [f32; 3] = [0.175, 0.177, 0.192];
const BACKDROP: [f32; 3] = [0.663, 0.659, 0.659];

/// The reference view: heading (from +z towards +x; the block's front faces
/// +z, its left side -x), elevation (degrees; under the aim), distance (m),
/// aim and lens.
/// Column 81 round 5: 3% nearer and the aim 0.65 m to the right, so the
/// block fills the frame's height as the reference's (0.88, round 4's
/// 0.855) and stands a little left of centre (0.48).
const YAW: f32 = -30.9;
const EL: f32 = -7.9;
const DIST: f32 = 58.0;
const AIM: [f32; 3] = [0.55, 9.77, 1.03];
const FOV: f32 = 21.5;
/// The studio's light: a soft key from the front-left, over the camera's
/// shoulder (the reference's front lit, its left side a little less, the
/// slabs' shadows falling straight down), a broad even fill, the studio
/// sky's light and reflections, the exposure. Round 5: the key a little
/// further left (-24 degrees, was -12), so the left side's panels are lit
/// evenly instead of grazed (the roof's shadow streaked their top floor).
const SUN_AZ: f32 = -24.0;
const SUN_EL: f32 = 45.0;
const KEY: f32 = 4.0;
const FILL: f32 = 1.25;
const IBL: f32 = 1.3;
const EXPOSURE: f32 = 0.5;

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.apartment_view", 0.0)
            .range(0.0, 2.0)
            .step(1.0)
            .describe("0 the apartment block's reference view (the reference's camera and light), 1 the entrance and the lower balconies, 2 a balcony bay from close by"),
    )?;
    let yaw = kit.param_f32(ParamDef::f32("kit.proc_field.apartment_yaw", YAW).range(-180.0, 180.0).describe("The reference view's heading round the block (degrees from +z towards +x)"))?;
    let el = kit.param_f32(ParamDef::f32("kit.proc_field.apartment_el", EL).range(-20.0, 89.0).describe("The reference view's elevation (degrees above the aim's level)"))?;
    let dist = kit.param_f32(ParamDef::f32("kit.proc_field.apartment_dist", DIST).range(5.0, 600.0).unit("m").describe("The reference view's distance from its aim (m)"))?;
    let sun_az = kit.param_f32(ParamDef::f32("kit.proc_field.apartment_sun_az", SUN_AZ).range(-180.0, 180.0).describe("The key light's bearing (degrees from +z, the front's normal, towards +x)"))?;
    let sun_el = kit.param_f32(ParamDef::f32("kit.proc_field.apartment_sun_el", SUN_EL).range(5.0, 89.0).describe("The key light's elevation (degrees)"))?;
    let key = kit.param_f32(ParamDef::f32("kit.proc_field.apartment_key", KEY).range(0.0, 10.0).describe("The key light's strength"))?;
    let fill = kit.param_f32(ParamDef::f32("kit.proc_field.apartment_fill", FILL).range(0.0, 2.0).describe("The studio's even fill (ambient grey)"))?;
    let ibl = kit.param_f32(ParamDef::f32("kit.proc_field.apartment_sky", IBL).range(0.0, 3.0).describe("The studio sky's light and reflections (image-based light strength)"))?;
    let exposure = kit.param_f32(ParamDef::f32("kit.proc_field.apartment_exposure", EXPOSURE).range(0.05, 4.0).describe("The camera's exposure"))?;
    let floor = kit.param_vec3(ParamDef::color("kit.proc_field.apartment_floor", FLOOR).describe("The studio floor's colour under the apartment block"))?;
    let backdrop = kit.param_vec3(ParamDef::color("kit.proc_field.apartment_backdrop", BACKDROP).describe("The studio backdrop's colour behind the apartment block"))?;
    kit.resource(Apartment { view, yaw, el, dist, sun_az, sun_el, key, fill, ibl, exposure, floor, backdrop, set_for: f32::NAN, lit_for: [f32::NAN; 7] });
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
        eye: [target[0] + dist * e.cos() * y.sin(), target[1] + dist * e.sin(), target[2] + dist * e.cos() * y.cos()],
        target,
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov,
    }
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<Apartment>();
    let (view, yaw, el, dist, backdrop, light) = {
        let reg = world.res::<ParamRegistry>();
        let view = reg.f32(g.view).round().clamp(0.0, 2.0);
        (view, reg.f32(g.yaw), reg.f32(g.el), reg.f32(g.dist), reg.vec3(g.backdrop), [view, reg.f32(g.sun_az), reg.f32(g.sun_el), reg.f32(g.key), reg.f32(g.fill), reg.f32(g.ibl), reg.f32(g.exposure)])
    };
    let [_, sun_az, sun_el, key, fill, ibl, exposure] = light;
    let cam = match view as u32 {
        // The entrance: the canopy, the lobby, the planters and the lowest
        // balconies either side.
        1 => orbit(yaw + 14.0, 2.0, 24.0, [0.3, 3.6, 7.5], 34.0),
        // The left balcony bay from close by, a little under its second
        // balcony: the glass, what stands behind it, the laid brick.
        2 => orbit(yaw + 4.0, -4.0, 13.0, [-5.6, 8.2, 7.2], 36.0),
        _ => orbit(yaw, el, dist, AIM, FOV),
    };
    if view != g.set_for || light != g.lit_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key from the front, a little from the left (the
        // reference's front is lit, its left side a little less, the slabs'
        // and the canopy's shadows fall straight down), a broad neutral
        // fill. (The direction points at the light.)
        let (e, az) = (sun_el.to_radians(), sun_az.to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), e.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 0.98, 0.95]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(key));
        set(&mut reg, "render.ambient", ParamValue::Color([fill, fill, fill]));
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.8));
        set(&mut reg, "render.ao.radius", ParamValue::F32(1.0));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.8, 0.8, 0.8]));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.72, 0.72, 0.72]));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.3));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.15));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(ibl));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.clear_color", ParamValue::Color(backdrop));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(8.0));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.4));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        // The seamless sweep: the floor fades into the backdrop behind.
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(dist + 30.0));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(dist + 130.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(if view == 0.0 { dist + 40.0 } else { 60.0 }));
        set(&mut reg, "kit.proc_field.facet_floor.on", ParamValue::Bool(true));
        set(&mut reg, "kit.proc_field.facet_floor.broad", ParamValue::F32(0.03));
        set(&mut reg, "kit.proc_field.facet_floor.fine", ParamValue::F32(0.05));
        set(&mut reg, "kit.proc_field.facet_floor.contact", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.far", ParamValue::F32(0.0));
        drop(reg);
        if view != g.set_for
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = view;
        g.lit_for = light;
        *world.res_mut::<Apartment>() = g;
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && s.placements.is_empty()
    {
        s.place("buildings-apartment-buildings", [0.0, 0.0, 0.0]);
    }
    let rgb = world.res::<ParamRegistry>().vec3(g.floor);
    let floor = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.002, 0.0]);
    f.scale = [900.0, 1.0, 900.0];
    f.material = floor;
    f.color = [rgb[0] * 2.0, rgb[1] * 2.0, rgb[2] * 2.0, 1.0];
    rw.draw_mesh(f);
}
