//! The stony soil scar's live scene (feature `scar`, Evani.commons column
//! 147, 2026-11-28): a mix, laid as an assembly of its finished parts by the
//! library's `stony_scar` (docs/ASSET_STUDIO_GUIDE.md "Mixes: built as an
//! assembly"), as its reference shows it: a square block of a steep bank of
//! worn bare soil with broken rock in it, seen from a three-quarter view
//! above, corner on, on a neutral grey studio set under a soft key light.
//!
//! * The soil is the dark loam's folded paint (column 69, unchanged) on the
//!   bank's top and its cut sides (`stony_scar::photoreal::lay`).
//! * The rocks are the library's medium rocks (unchanged), sunk into the bank,
//!   thickest at its shoulder, with fragments broken off them round them.
//!
//! It rides in the pebbles' scene slot (its modules, the stone and ground
//! recipes), with the sky off and the backdrop and floor the reference's warm
//! mid grey.
//!
//! `kit.proc_field.scar_view`: 0 the reference view, 1 a close-up of the
//! crest's outcrop at the back right (rock stood up out of the soil, its
//! fragments), 2 down the worn track (its gullies, rills and grit).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_procedural_lib::stony_scar::photoreal::{self, Lay};
use evani_render::model::{ModelId, ModelInstance, Models};
use evani_render::{MeshId, MeshInstance, RenderWorld};

/// The reference view: the camera's heading (degrees from +z towards +x:
/// 45 looks at the patch corner on), elevation (degrees), distance (m), aim
/// height (m) and its plan offset (m, along x and z), its vertical field of
/// view (degrees).
/// Round 2: fitted to the reference's visible corners and edge lines (the
/// front-left corner top and foot, the back corners, the front and right
/// floor edges), then to its whole outline (overlap 0.96): the block seen
/// mostly from its front, its right cut side nearly edge on, from about 26
/// degrees up (round 1's three-corner fit, 36 degrees round, showed the right
/// side as a broad dark wedge and the slab 12 points too small).
const YAW: f32 = 27.0;
const EL: f32 = 25.9;
const DIST: f32 = 8.3;
const AIM: f32 = 0.21;
const AIM_X: f32 = -0.19;
const AIM_Z: f32 = -0.05;
const FOV: f32 = 18.0;
/// The key light's heading off the camera's (degrees; negative: from the
/// left), elevation, size (degrees), strength, the even fill and the
/// exposure. Round 2: high and from the left, as the reference's (its top
/// lit, its front cut face in half shade, its right side in shade). Round 3
/// (review: "the slab's cast shadow is weak"): a little further round to the
/// left and stronger, over a weaker fill, so the block's shadow falls darker
/// on the floor to its right. Round 4 (review: "a hard near-black wedge (L
/// 53) hugs the right side face, where the reference's shadow is soft and
/// mid-grey (95-113)"): a broad key (25 degrees across: a wide penumbra
/// spreading right and to the front) and the shadow half as deep
/// ([`SHADOW`], the shadow map's strength: measured 106 on the floor).
const SUN: f32 = -118.0;
/// Round 5 (review: "the reference's shadow spreads further right and
/// forward (floor 95 there vs the round's 135)"): the key lower, so the
/// shadow reaches further (floor 108 to 117 there, the reference's 113 to
/// 115; the soil's lit tone 100, the reference's 100).
const SUN_EL: f32 = 44.0;
const SOFT: f32 = 25.0;
const SHADOW: f32 = 0.5;
const LIGHT: f32 = 6.6;
const FILL: f32 = 0.72;
/// Round 6 (review: "overall a touch dark: top centre L 100 vs 110, floor
/// 127 vs 134, backdrop 121 vs 129"): a little higher (measured backdrop
/// 128, floor 135), the light's direction and the shadow unchanged.
const EXPOSURE: f32 = 0.56;
/// How much the ambient occlusion darkens the soil round the rocks and in
/// the rills.
const AO: f32 = 0.85;
/// The studio's warm mid grey (linear, before the exposure): the backdrop,
/// and the floor (drawn at twice it). The reference: backdrop about 124,
/// 120, 119, floor 137 to 117. Round 3 (review: "floor too bright and warm,
/// lit 148 against 134, red over blue 8 against 4"): darker, and a touch
/// blue so the warm light draws it neutral (measured 136, 136, 134).
const BACK: [f32; 3] = [0.478, 0.462, 0.462];
const FLOOR: [f32; 3] = [0.106, 0.104, 0.111];

#[derive(Debug, Clone, Copy)]
pub struct ScarScene {
    view: F32Param,
    yaw: F32Param,
    el: F32Param,
    dist: F32Param,
    aim: F32Param,
    aim_x: F32Param,
    aim_z: F32Param,
    fov: F32Param,
    sun: F32Param,
    sun_el: F32Param,
    soft: F32Param,
    shadow: F32Param,
    light: F32Param,
    fill: F32Param,
    exposure: F32Param,
    ao: F32Param,
    back: Vec3Param,
    floor: Vec3Param,
    side: F32Param,
    width: F32Param,
    base: F32Param,
    rise: F32Param,
    twist: F32Param,
    rills: F32Param,
    gap: F32Param,
    rocks: F32Param,
    sink: F32Param,
    stones: F32Param,
    /// The light and view the scene was last set up for (NaN: not yet).
    lit_for: [f32; 19],
    /// The model and the placement it was laid for.
    model: Option<(ModelId, [f32; 10])>,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(&format!("kit.proc_field.scar_{name}"), v).range(lo, hi).describe(what);
    let l = Lay::default();
    let view = kit.param_f32(p("view", 0.0, 0.0, 2.0, "0 the stony soil scar's reference view (a three-quarter view from above, mostly from its front), 1 the crest's outcrop close up, 2 down the worn track").step(1.0))?;
    let yaw = kit.param_f32(p("yaw", YAW, -180.0, 180.0, "The camera's heading round the patch (degrees from +z towards +x)"))?;
    let el = kit.param_f32(p("el", EL, 0.0, 89.0, "The reference view's elevation (degrees above the floor)"))?;
    let dist = kit.param_f32(p("dist", DIST, 0.5, 30.0, "The reference view's distance from its aim (m)"))?;
    let aim = kit.param_f32(p("aim", AIM, -0.5, 2.0, "The height the reference view looks at (m)"))?;
    let aim_x = kit.param_f32(p("aim_x", AIM_X, -2.0, 2.0, "The reference view's aim along x (m)"))?;
    let aim_z = kit.param_f32(p("aim_z", AIM_Z, -2.0, 2.0, "The reference view's aim along z (m)"))?;
    let fov = kit.param_f32(p("fov", FOV, 4.0, 60.0, "The reference view's vertical field of view (degrees)"))?;
    let sun = kit.param_f32(p("sun", SUN, -180.0, 180.0, "The key light's heading off the camera's (degrees; negative: from the left)"))?;
    let sun_el = kit.param_f32(p("sun_el", SUN_EL, 5.0, 89.0, "The key light's elevation (degrees)"))?;
    let soft = kit.param_f32(p("soft", SOFT, 1.0, 25.0, "The key light's size: how soft the shadows are (degrees)"))?;
    let shadow = kit.param_f32(p("shadow", SHADOW, 0.0, 1.0, "How deep the key light's shadows are (1: black where the key is hidden)"))?;
    let light = kit.param_f32(p("light", LIGHT, 0.1, 8.0, "The key light's strength"))?;
    let fill = kit.param_f32(p("fill", FILL, 0.0, 2.0, "The studio's even fill light"))?;
    let exposure = kit.param_f32(p("exposure", EXPOSURE, 0.05, 4.0, "The picture's exposure"))?;
    let ao = kit.param_f32(p("ao", AO, 0.0, 1.0, "How much the ambient occlusion darkens the soil round the rocks and in the rills"))?;
    let back = kit.param_vec3(ParamDef::color("kit.proc_field.scar_back", BACK).describe("The studio backdrop's colour (linear, before the exposure)"))?;
    let floor = kit.param_vec3(ParamDef::color("kit.proc_field.scar_floor", FLOOR).describe("The studio floor's colour"))?;
    let side = kit.param_f32(p("side", l.side, 0.5, 8.0, "The patch's length up the bank (m)"))?;
    let width = kit.param_f32(p("width", l.width, 0.5, 8.0, "The patch's width across the bank (m)"))?;
    let base = kit.param_f32(p("base", l.base, 0.02, 0.5, "How high the bank's top stands at its toe (m): the front cut side"))?;
    let rise = kit.param_f32(p("rise", l.rise, 0.0, 3.0, "How much higher the bank's back right corner stands than its toe (m)"))?;
    let twist = kit.param_f32(p("twist", l.twist, 0.0, 1.0, "The share of the rise the back corner keeps"))?;
    let rills = kit.param_f32(p("rills", l.rills, 0.0, 0.15, "How deep the deepest gully down the worn track is (m); the rills a third of it"))?;
    let gap = kit.param_f32(p("gap", l.gap, 0.08, 1.0, "How far apart the gullies run (m)"))?;
    let rocks = kit.param_f32(p("rocks", l.rocks, 0.0, 30.0, "How many of the medium rocks stick out of the scar").step(1.0))?;
    let sink = kit.param_f32(p("sink", l.sink, 0.0, 0.8, "How deep the rocks are sunk into the bank: a share of each rock's height"))?;
    let stones = kit.param_f32(p("stones", l.stones, 0.0, 2.0, "How many broken fragments lie on the scar (1: the default count)"))?;
    kit.resource(ScarScene {
        view,
        yaw,
        el,
        dist,
        aim,
        aim_x,
        aim_z,
        fov,
        sun,
        sun_el,
        soft,
        shadow,
        light,
        fill,
        exposure,
        ao,
        back,
        floor,
        side,
        width,
        base,
        rise,
        twist,
        rills,
        gap,
        rocks,
        sink,
        stones,
        lit_for: [f32::NAN; 19],
        model: None,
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

/// The placement's numbers, to tell when it changed.
fn key(lay: Lay) -> [f32; 10] {
    [lay.side, lay.width, lay.base, lay.rise, lay.twist, lay.rills, lay.gap, lay.rocks, lay.sink, lay.stones]
}

/// The scar's model for `lay`, built once per placement.
fn model(world: &mut World, lay: Lay) -> Option<ModelId> {
    let mut g = *world.res::<ScarScene>();
    if let Some((id, k)) = g.model
        && k == key(lay)
    {
        return Some(id);
    }
    let parts = photoreal::lay(lay);
    let surfaced: Vec<_> = parts.iter().filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice()))).collect();
    let bytes = evani_procedural::surface::glb_given(&surfaced)?;
    let k = key(lay);
    let name = format!("procedural/stony-scar-{:x}.glb", k.iter().fold(0_u32, |h, v| h.rotate_left(5) ^ v.to_bits()));
    let id = world.try_res_mut::<Models>()?.add_glb(&name, &bytes);
    let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
    note(&format!("stony scar: {} parts, {tris} triangles, {} rocks", parts.len(), photoreal::rocks(&lay).len()));
    g.model = Some((id, k));
    *world.res_mut::<ScarScene>() = g;
    Some(id)
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<ScarScene>();
    let (view, yaw, el, dist, aim, fov, sun, sun_el, soft, shadow, light, fill, exposure, ao, back, floor, lay) = {
        let reg = world.res::<ParamRegistry>();
        (
            reg.f32(g.view).round().clamp(0.0, 2.0),
            reg.f32(g.yaw),
            reg.f32(g.el),
            reg.f32(g.dist),
            [reg.f32(g.aim_x), reg.f32(g.aim), reg.f32(g.aim_z)],
            reg.f32(g.fov),
            reg.f32(g.sun),
            reg.f32(g.sun_el),
            reg.f32(g.soft),
            reg.f32(g.shadow),
            reg.f32(g.light),
            reg.f32(g.fill),
            reg.f32(g.exposure),
            reg.f32(g.ao),
            reg.vec3(g.back),
            reg.vec3(g.floor),
            Lay {
                side: reg.f32(g.side),
                width: reg.f32(g.width),
                base: reg.f32(g.base),
                rise: reg.f32(g.rise),
                twist: reg.f32(g.twist),
                rills: reg.f32(g.rills),
                gap: reg.f32(g.gap),
                rocks: reg.f32(g.rocks),
                sink: reg.f32(g.sink),
                stones: reg.f32(g.stones),
            },
        )
    };
    let lit = [view, yaw, el, dist, sun, sun_el, soft, light, fill, exposure, back[0], back[1], back[2], aim[0], aim[1], aim[2], fov, ao, shadow];
    if lit != g.lit_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key from the camera's upper left, a broad neutral fill.
        let (e, az) = (sun_el.to_radians(), (yaw + sun).to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), e.cos() * az.cos()]));
        // A touch less red than white: the loam's paint is warm enough.
        set(&mut reg, "render.light.color", ParamValue::Color([0.95, 1.0, 1.0]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(light));
        // The fill a little cool, so the soil's shade stays a neutral brown.
        set(&mut reg, "render.ambient", ParamValue::Color([fill * 0.92, fill, fill * 1.12]));
        set(&mut reg, "render.ao.strength", ParamValue::F32(ao));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.8, 0.8, 0.8]));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.3, 0.3, 0.3]));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.04));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.3));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.6));
        // Dry soil and weathered stone mirror nothing of the room.
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.02));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.clear_color", ParamValue::Color(back));
        // The seamless sweep: the floor fades into the backdrop behind.
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(dist + 1.0));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(dist + 5.0));
        set(&mut reg, "fx.vignette.intensity", ParamValue::F32(0.05));
        set(&mut reg, "fx.vignette.radius", ParamValue::F32(0.62));
        set(&mut reg, "fx.vignette.softness", ParamValue::F32(0.9));
        set(&mut reg, "fx.vignette.roundness", ParamValue::F32(0.6));
        set(&mut reg, "render.camera.near", ParamValue::F32(0.05));
        set(&mut reg, "render.camera.far", ParamValue::F32(200.0));
        // A shadow box round the patch (3 m across, its shoulder over a
        // metre high).
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(5.0));
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0001));
        set(&mut reg, "fx.shadows.strength", ParamValue::F32(shadow));
        set(&mut reg, "fx.shadows.normal_offset", ParamValue::F32(0.004));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(soft));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.3));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.on", ParamValue::Bool(true));
        set(&mut reg, "kit.proc_field.facet_floor.broad", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.fine", ParamValue::F32(0.04));
        set(&mut reg, "kit.proc_field.facet_floor.contact", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.far", ParamValue::F32(0.0));
        drop(reg);
        // Nothing of the library is placed: the scar is drawn below.
        if g.lit_for[0].is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.lit_for = lit;
        *world.res_mut::<ScarScene>() = g;
    }
    let [hx, hz] = photoreal::half(&lay);
    let cam = match view as u32 {
        // The crest's outcrop at the back right: rock stood up out of the
        // soil, its fragments.
        1 => {
            let at = [hx * 0.3, photoreal::top(hx * 0.3, -hz * 0.8, &lay) + 0.1, -hz * 0.8];
            orbit(yaw + 8.0, 30.0, 2.6, at, 26.0)
        }
        // Down the worn track: its gullies and rills, the grit in them.
        2 => orbit(yaw - 6.0, 22.0, 3.2, [-hx * 0.2, photoreal::top(-hx * 0.2, 0.0, &lay), 0.0], 30.0),
        _ => orbit(yaw, el, dist, aim, fov),
    };
    if let Some(id) = model(world, lay)
        && let Some(mut models) = world.try_res_mut::<Models>()
    {
        models.draw(ModelInstance::new(id, [0.0, 0.0, 0.0]));
    }
    let stone = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // The studio floor, the bank standing on it.
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, 0.0, 0.0]);
    f.scale = [400.0, 1.0, 400.0];
    f.material = stone;
    f.color = [floor[0] * 2.0, floor[1] * 2.0, floor[2] * 2.0, 1.0];
    rw.draw_mesh(f);
}

/// A line in the browser's console (the web build only).
fn note(line: &str) {
    #[cfg(target_arch = "wasm32")]
    evani_core::web::console_log(false, line);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = line;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The scene's views look at the scar: the reference view's aim and the
    /// close-ups' targets lie over the patch, inside its height.
    #[test]
    fn scar_views_look_at_the_patch() {
        let lay = Lay::default();
        let [hx, hz] = photoreal::half(&lay);
        for (x, z) in [(hx * 0.3, -hz * 0.8), (-hx * 0.2, 0.0)] {
            let y = photoreal::top(x, z, &lay);
            assert!(y > 0.0 && y < lay.base + lay.rise + 0.2, "{y}");
        }
        assert!(AIM_X.abs() < hx && AIM_Z.abs() < hz && AIM < lay.base + lay.rise);
    }
}
