// evani-block slot: office 30
// evani-block feature: apartment
// evani-block run: all(feature = "apartment", not(any(feature = "gapart", feature = "shopgothic", feature = "gbalcony")))
// The apartment building's scene (feature `apartment`, the Asset Studio
// apartment buildings session, column 81): in the office building's slot,
// as the townhouses', its own camera, light and placement.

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
//!
//! Column 81 round 6: a cool sky fill and a warmer key a little nearer the
//! front (the shaded side a cooler, darker brown, as the reference's), and
//! the backdrop a sweep (pass `kit.proc_field.apartment_sweep.*`): darker at
//! the top, lighter towards the floor, a little lighter to the right.
//!
//! Column 81 round 7 (round 6's review: the whole building a little bright,
//! subject mean 98.5 against 84.9, the backdrop's top 6 levels light): the
//! exposure lower, the backdrop and floor raised to keep their grey; the
//! sweep's right-hand lift levels off past the middle, as the reference's
//! backdrop (dark at its top left, even from the middle to the right); the
//! studio sky's sheen a setting of its own (`kit.proc_field.apartment_sheen`).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_render::game_pass::{self, GamePass, PassParam, Stage};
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
    wrap: F32Param,
    cam_fill: F32Param,
    soft: F32Param,
    sheen: F32Param,
    key_tint: Vec3Param,
    fill_tint: Vec3Param,
    floor: Vec3Param,
    backdrop: Vec3Param,
    /// The view the scene was last set up for (NaN: not yet).
    set_for: f32,
    /// The light it was last lit with (view, sun, key, fill, sky, exposure,
    /// wrap, the camera's fill, the shadows' softness, the key's and the
    /// fill's tints, the sky's sheen).
    lit_for: [f32; 17],
}

/// The floor's colour by default (drawn at twice it) and the backdrop's:
/// the reference's neutral studio grey (its floor a little lighter than its
/// backdrop: about 155 and 146 of 255 under the studio's light).
/// Round 6: lighter (the lower key lights it less; the reference's near
/// floor about 160). Round 7: lighter again under the lower exposure.
const FLOOR: [f32; 3] = [0.325, 0.325, 0.345];
/// Round 6: the backdrop's grey where the sweep is lightest (low in the
/// frame, about 153 of 255, as the reference's below its middle); the sweep
/// pass darkens it towards the top.
/// Round 7: raised with the lower exposure.
const BACKDROP: [f32; 3] = [0.74, 0.737, 0.737];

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
/// Round 6 (round 5's review: the shaded side L 98, R-B +78 against the
/// reference's 84 and +40, the corner flat): the key 6 degrees nearer the
/// front and lower (32 degrees: the roof's shadow on the side shorter and
/// crisper), no wrap round the edge, so the side takes less of it; the key a
/// warm sun and the fill (`render.ambient`, at most 1 a channel: round 5's
/// 1.25 grey was refused, so the studio's warm default lit the side) a cool
/// sky, so what the key misses reads cooler; a little more of the look's
/// fill on the lit front.
const SUN_AZ: f32 = -18.0;
const SUN_EL: f32 = 32.0;
const KEY: f32 = 4.0;
/// The fill's strength times its tint (a colour, so at most 1 a channel):
/// round 5's grey 1.25 as a cool sky of about the same brightness.
const FILL: f32 = 0.72;
const IBL: f32 = 1.3;
/// Round 7: lower (the lit front brick L 138 against 130).
const EXPOSURE: f32 = 0.49;
const WRAP: f32 = 0.0;
/// The look's fill (no shadows; it lifts the lit faces) and the key's
/// softness (degrees).
const CAM_FILL: f32 = 0.35;
const SOFT: f32 = 4.0;
/// The studio sky's reflections on the facade (the look's environment
/// specular).
const SHEEN: f32 = 0.3;
const KEY_TINT: [f32; 3] = [1.0, 0.93, 0.83];
const FILL_TINT: [f32; 3] = [0.66, 0.8, 1.0];
/// The backdrop's sweep (a pass on the picture's background only, before the
/// tone map): its gain at the frame's top (the reference's backdrop about
/// 137 there against 153 lower down), how far down it reaches full (a share
/// of the frame) and how much lighter its right edge is than its left.
/// Round 7: the top darker (round 6's 145 against the reference's 139) and
/// the right-hand lift reaching full by the frame's middle.
const SWEEP_PASS: &str = "proc_field.apartment_sweep";
const SWEEP: (f32, f32, f32) = (0.81, 0.65, 0.16);
const SWEEP_WGSL: &str = "
fn pass_main(uv: vec2<f32>, px: vec2<f32>) -> vec4<f32> {
    let c = textureSample(scene, samp, uv).rgb;
    let d = textureLoad(depth, vec2<i32>(px), 0);
    // Down the frame: from the top's gain to full by `reach`, easing in.
    let s = 1.0 - pow(1.0 - clamp(uv.y / max(param_reach(), 0.05), 0.0, 1.0), 2.2);
    // Across: lighter from the left edge to the middle, even beyond it.
    let g = mix(param_top(), 1.0, s) * (1.0 + param_side() * (smoothstep(0.05, 0.5, uv.x) - 0.5));
    return vec4<f32>(select(c, c * g, d <= 0.0), 1.0);
}
";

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
    let wrap = kit.param_f32(ParamDef::f32("kit.proc_field.apartment_wrap", WRAP).range(0.0, 1.0).describe("How far the key light wraps round a face turned from it (the shaded side's share)"))?;
    let cam_fill = kit.param_f32(ParamDef::f32("kit.proc_field.apartment_cam_fill", CAM_FILL).range(0.0, 2.0).describe("The look's fill (no shadows; it lifts the lit faces)"))?;
    let soft = kit.param_f32(ParamDef::f32("kit.proc_field.apartment_soft", SOFT).range(0.5, 20.0).describe("How soft the key's shadows are (the light's size, degrees)"))?;
    let sheen = kit.param_f32(ParamDef::f32("kit.proc_field.apartment_sheen", SHEEN).range(0.0, 1.0).describe("The studio sky's reflections on the facade (environment specular)"))?;
    let key_tint = kit.param_vec3(ParamDef::color("kit.proc_field.apartment_key_tint", KEY_TINT).describe("The key light's colour (a warm sun)"))?;
    let fill_tint = kit.param_vec3(ParamDef::color("kit.proc_field.apartment_fill_tint", FILL_TINT).describe("The fill's colour (a cool sky), times the fill's strength"))?;
    let floor = kit.param_vec3(ParamDef::color("kit.proc_field.apartment_floor", FLOOR).describe("The studio floor's colour under the apartment block"))?;
    let backdrop = kit.param_vec3(ParamDef::color("kit.proc_field.apartment_backdrop", BACKDROP).describe("The studio backdrop's colour behind the apartment block"))?;
    game_pass::add(
        kit,
        GamePass::fullscreen(SWEEP_PASS, SWEEP_WGSL)
            .at(Stage::BeforeTonemap)
            .reads("scene", "hdr")
            .reads_depth("depth")
            .param(PassParam::f32("top", SWEEP.0, 0.3, 1.5).describe("The backdrop's light at the frame's top, a share of its light low down"))
            .param(PassParam::f32("reach", SWEEP.1, 0.05, 1.0).describe("How far down the frame the backdrop reaches its full light"))
            .param(PassParam::f32("side", SWEEP.2, -0.5, 0.5).describe("How much lighter the backdrop is from its left edge to its middle (even beyond)")),
    )?;
    kit.resource(Apartment { view, yaw, el, dist, sun_az, sun_el, key, fill, ibl, exposure, wrap, cam_fill, soft, sheen, key_tint, fill_tint, floor, backdrop, set_for: f32::NAN, lit_for: [f32::NAN; 17] });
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
        let (kt, ft) = (reg.vec3(g.key_tint), reg.vec3(g.fill_tint));
        (view, reg.f32(g.yaw), reg.f32(g.el), reg.f32(g.dist), reg.vec3(g.backdrop), [view, reg.f32(g.sun_az), reg.f32(g.sun_el), reg.f32(g.key), reg.f32(g.fill), reg.f32(g.ibl), reg.f32(g.exposure), reg.f32(g.wrap), reg.f32(g.cam_fill), reg.f32(g.soft), kt[0], kt[1], kt[2], ft[0], ft[1], ft[2], reg.f32(g.sheen)])
    };
    let [_, sun_az, sun_el, key, fill, ibl, exposure, wrap, cam_fill, soft, k0, k1, k2, f0, f1, f2, sheen] = light;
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
        set(&mut reg, "render.light.color", ParamValue::Color([k0, k1, k2]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(key));
        set(&mut reg, "render.ambient", ParamValue::Color([(fill * f0).min(1.0), (fill * f1).min(1.0), (fill * f2).min(1.0)]));
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.8));
        set(&mut reg, "render.ao.radius", ParamValue::F32(1.0));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.8, 0.8, 0.8]));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.72, 0.72, 0.72]));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(sheen));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(cam_fill));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(ibl));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.clear_color", ParamValue::Color(backdrop));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(soft));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(wrap));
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
        set(&mut reg, "kit.proc_field.apartment_sweep.on", ParamValue::Bool(true));
        // The library's default is the Gothic drawing since column 170: this
        // scene is the photoreal brick block's.
        set(&mut reg, "procedural.buildings.apartment_buildings.photoreal", ParamValue::F32(1.0));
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

#[cfg(test)]
mod tests {
    use super::*;
    use evani_core::App;
    use evani_core::plugin::KitPlugin;

    /// The faceted ball's floor pass and the apartment's backdrop sweep.
    struct Scene;
    impl KitPlugin for Scene {
        fn name(&self) -> &'static str {
            "proc_field"
        }
        fn build(&self, kit: &mut PluginContext) -> Result<(), PluginError> {
            crate::facet::build(kit)?;
            build(kit)
        }
    }

    /// Round 6: the backdrop's sweep pass is accepted and its WGSL compiles
    /// beside the floor pass.
    #[test]
    fn apartment_sweep_pass_checks_clean() {
        let mut a = App::new("t").with_module(evani_render::RenderModule::new()).with_kit(Scene);
        a.start();
        assert_eq!(game_pass::check(&a.world), Ok(2));
    }
}
