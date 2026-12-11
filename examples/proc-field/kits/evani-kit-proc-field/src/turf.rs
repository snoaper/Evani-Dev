// evani-block slot: mountain 70
// evani-block feature: turf
// evani-block mod: all(feature = "turf", not(feature = "turf-photoreal"))
// evani-block run: all(feature = "turf", not(any(feature = "cave", feature = "flat", feature = "turf-photoreal")))
// Turf's scene (feature `turf`, Evani.commons column 87, a mix laid as an
// assembly): in the short grass scene's slot, which it takes over.

//! Turf's live scene (feature `turf`, Evani.commons column 87, Turf in the
//! Voxel style, rounds 4 to 6, 2026-11-25): a mix, laid as an assembly of
//! its finished parts by the library's `turf` (docs/ASSET_STUDIO_GUIDE.md
//! "Mixes: built as an assembly"), as its reference shows it: a square slab of
//! voxel turf, a low, gently swelling sward of short grass over red-brown
//! soil worn open in ragged strips, seen from a three-quarter view above on a
//! neutral grey studio set under a soft key light.
//!
//! * The soil is the voxel dark loam's own tones (column 83) laid as the
//!   turf's slab: 62 cubes of 2.75 cm a side, six deep, straight-sided, its
//!   top swelling under the sward and roughened where worn
//!   (`turf::voxel::ground`), the top's ramp and the cut's tinted apart
//!   (`kit.proc_field.turf_top_tint`, `kit.proc_field.turf_tint`,
//!   `turf::voxel::slab`).
//! * The grass is the library's short grass in its Voxel recipe (column 82)
//!   laid at the turf's scale (`turf::voxel::grass_recipe`: the soil's cube
//!   as its voxel, one to three cubes high, olive), drawn by evani-grass over
//!   the slab's top and a ring a cube wide round it, worn open in strips where
//!   the composer's copies of it are thinnest, its rim's tufts hanging over
//!   the cut in runs (`turf::voxel::grass_ground`), laid `layers` times over
//!   (each patch its own blades) so the carpet is dense.
//!
//! It rides in the short grass scene's slot (its modules: evani-grass), with
//! the sky pass off and the backdrop and floor a plain grey.
//!
//! `kit.proc_field.turf_view`: 0 the reference view, 1 a close-up of the
//! patch's front corner (the cut side and the grass over its edge), 2 low
//! across the top (the carpet and a bare patch).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_procedural_lib::evani_grass::{Grass, Kind, Patch};
use evani_procedural_lib::turf::voxel::{self, Lay};
use evani_render::model::{ModelId, ModelInstance, Models};
use evani_render::{MeshId, MeshInstance, RenderWorld};

/// The reference view: the camera's heading (degrees from +z towards +x),
/// elevation (degrees), distance (m) and aim height (m), its vertical field
/// of view (degrees).
const YAW: f32 = 45.0;
const EL: f32 = 35.0;
const DIST: f32 = 5.2;
const AIM: f32 = -0.06;
const FOV: f32 = 19.0;
/// The key light's heading off the camera's (degrees; negative: from the
/// left), elevation, size (degrees), strength, and the even fill.
const SUN: f32 = -45.0;
const SUN_EL: f32 = 55.0;
const SOFT: f32 = 12.0;
const LIGHT: f32 = 3.4;
const FILL: f32 = 0.85;
const EXPOSURE: f32 = 0.5;
/// The studio's warm mid grey (linear, before the exposure): the backdrop,
/// and the floor (drawn at twice it).
const BACK: [f32; 3] = [0.363, 0.342, 0.389];
const FLOOR: [f32; 3] = [0.176, 0.165, 0.19];
/// The grass's height grid's samples along a side (evani-grass's most).
const GRID: usize = 129;

#[derive(Debug, Clone, Copy)]
pub struct TurfScene {
    view: F32Param,
    yaw: F32Param,
    el: F32Param,
    dist: F32Param,
    aim: F32Param,
    fov: F32Param,
    sun: F32Param,
    sun_el: F32Param,
    soft: F32Param,
    light: F32Param,
    fill: F32Param,
    exposure: F32Param,
    back: Vec3Param,
    floor: Vec3Param,
    depth: F32Param,
    tint: Vec3Param,
    top_tint: Vec3Param,
    radius: F32Param,
    wear: F32Param,
    sink: F32Param,
    mound: F32Param,
    patch: F32Param,
    swell: F32Param,
    drape: F32Param,
    layers: F32Param,
    /// The light and view the scene was last set up for (NaN: not yet).
    lit_for: [f32; 16],
    /// The placement the grass was laid for (NaN: not yet).
    laid_for: [f32; 9],
    /// Whether the grass's recipe is set.
    recipe: bool,
    /// The soil's model and the depth, tints and lay it was laid at.
    model: Option<(ModelId, usize, [f32; 3], [f32; 3], Lay)>,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(&format!("kit.proc_field.turf_{name}"), v).range(lo, hi).describe(what);
    let l = Lay::default();
    let view = kit.param_f32(p("view", 0.0, 0.0, 2.0, "0 the turf's reference view (a three-quarter view from above), 1 the patch's front corner close up, 2 low across the top").step(1.0))?;
    let yaw = kit.param_f32(p("yaw", YAW, -180.0, 180.0, "The camera's heading round the patch (degrees from +z towards +x)"))?;
    let el = kit.param_f32(p("el", EL, 0.0, 89.0, "The reference view's elevation (degrees above the floor)"))?;
    let dist = kit.param_f32(p("dist", DIST, 0.5, 20.0, "The reference view's distance from its aim (m)"))?;
    let aim = kit.param_f32(p("aim", AIM, -0.5, 1.0, "The height the reference view looks at (m)"))?;
    let fov = kit.param_f32(p("fov", FOV, 4.0, 60.0, "The reference view's vertical field of view (degrees)"))?;
    let sun = kit.param_f32(p("sun", SUN, -180.0, 180.0, "The key light's heading off the camera's (degrees; negative: from the left)"))?;
    let sun_el = kit.param_f32(p("sun_el", SUN_EL, 5.0, 89.0, "The key light's elevation (degrees)"))?;
    let soft = kit.param_f32(p("soft", SOFT, 1.0, 25.0, "The key light's size: how soft the shadows are (degrees)"))?;
    let light = kit.param_f32(p("light", LIGHT, 0.1, 8.0, "The key light's strength"))?;
    let fill = kit.param_f32(p("fill", FILL, 0.0, 2.0, "The studio's even fill light"))?;
    let exposure = kit.param_f32(p("exposure", EXPOSURE, 0.05, 4.0, "The picture's exposure"))?;
    let back = kit.param_vec3(ParamDef::color("kit.proc_field.turf_back", BACK).describe("The studio backdrop's colour (linear, before the exposure)"))?;
    let floor = kit.param_vec3(ParamDef::color("kit.proc_field.turf_floor", FLOOR).describe("The studio floor's colour"))?;
    let depth = kit.param_f32(p("depth", voxel::DEPTH as f32, 1.0, 20.0, "How many cubes of the soil's cut sides stand above the floor").step(1.0))?;
    let tint = kit.param_vec3(ParamDef::vec3("kit.proc_field.turf_tint", voxel::TINT).range(0.0, 4.0).describe("The turf's cut sides: the loam's cut tones multiplied by this (linear)"))?;
    let top_tint = kit.param_vec3(ParamDef::vec3("kit.proc_field.turf_top_tint", voxel::TOP_TINT).range(0.0, 4.0).describe("The turf's worn top: the loam's top tones multiplied by this (linear)"))?;
    let radius = kit.param_f32(p("radius", l.radius, 0.05, 2.0, "The sward's reach round one scattered copy of the short grass (m): neighbouring copies join into one sward"))?;
    let wear = kit.param_f32(p("wear", l.wear, 0.0, 1.0, "How much of the soil is worn bare: higher opens more and larger bare patches"))?;
    let sink = kit.param_f32(p("sink", l.sink, 0.0, 0.3, "How deep the grass's columns are set into the soil (m): only their tips show"))?;
    let mound = kit.param_f32(p("mound", l.mound, 0.0, 0.3, "How high the sward swells into low mounds round the larger copies (m, at most the sink)"))?;
    let patch = kit.param_f32(p("patch", l.patch, 0.05, 2.0, "The worn bare strips' length (m)"))?;
    let swell = kit.param_f32(p("swell", l.swell, 0.0, 0.2, "How high the ground swells under the sward (m, in half-cube steps)"))?;
    let drape = kit.param_f32(p("drape", l.drape, 0.0, 1.0, "How much of the rim has tufts hanging over the cut"))?;
    let layers = kit.param_f32(p("layers", 4.0, 1.0, 4.0, "How many times the grass is laid over the patch (each its own blades at the patch's highest density): the carpet's thickness").step(1.0))?;
    kit.resource(TurfScene {
        view,
        yaw,
        el,
        dist,
        aim,
        fov,
        sun,
        sun_el,
        soft,
        light,
        fill,
        exposure,
        back,
        floor,
        depth,
        tint,
        top_tint,
        radius,
        wear,
        sink,
        mound,
        patch,
        swell,
        drape,
        layers,
        lit_for: [f32::NAN; 16],
        laid_for: [f32::NAN; 9],
        recipe: false,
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

/// The soil's slab at `depth` cubes, the cut's `tint` and the top's `top`
/// over `lay`'s ground, built once per all of them.
fn model(world: &mut World, depth: usize, tint: [f32; 3], top: [f32; 3], lay: Lay) -> Option<ModelId> {
    let mut g = *world.res::<TurfScene>();
    if let Some((id, d, t, u, l)) = g.model
        && d == depth
        && t == tint
        && u == top
        && l == lay
    {
        return Some(id);
    }
    let parts = voxel::slab(depth, tint, top, &voxel::ground(lay));
    let surfaced: Vec<_> = parts.iter().filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice()))).collect();
    let bytes = evani_procedural::surface::glb_given(&surfaced)?;
    let name = format!(
        "procedural/turf-soil-{depth}-{:.3}-{:.3}-{:.3}-{:.3}-{:.3}-{:.3}-{:.3}-{:.3}-{:.3}-{:.3}.glb",
        tint[0], tint[1], tint[2], top[0], top[1], top[2], lay.radius, lay.wear, lay.patch, lay.swell
    );
    let id = world.try_res_mut::<Models>()?.add_glb(&name, &bytes);
    g.model = Some((id, depth, tint, top, lay));
    *world.res_mut::<TurfScene>() = g;
    Some(id)
}

/// Lay the grass over the soil at `depth`: `layers` patches over the patch's
/// square, each on the same height grid.
fn lay_grass(gr: &Grass, depth: usize, lay: Lay, layers: usize) -> usize {
    let tops = voxel::tops(&voxel::soil_laid(depth, lay));
    let ground = voxel::grass_ground(&tops, GRID, lay);
    gr.clear_patches();
    let h = voxel::grass_half();
    let laid = (0..layers.clamp(1, 4)).filter(|_| gr.add_patch_on(Patch::new(Kind::Lawn, [-h, -h], [h, h]).feather(0.0).density(2.0), GRID, &ground).is_some()).count();
    note(&format!("turf: the short grass laid {laid} times over the soil, the sward over {:.0}% of it", voxel::cover(lay) * 100.0));
    laid
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<TurfScene>();
    let (view, yaw, el, dist, aim, fov, sun, sun_el, soft, light, fill, exposure, back, floor, depth, tint, top_tint, lay, layers) = {
        let reg = world.res::<ParamRegistry>();
        (
            reg.f32(g.view).round().clamp(0.0, 2.0),
            reg.f32(g.yaw),
            reg.f32(g.el),
            reg.f32(g.dist),
            reg.f32(g.aim),
            reg.f32(g.fov),
            reg.f32(g.sun),
            reg.f32(g.sun_el),
            reg.f32(g.soft),
            reg.f32(g.light),
            reg.f32(g.fill),
            reg.f32(g.exposure),
            reg.vec3(g.back),
            reg.vec3(g.floor),
            reg.f32(g.depth).round().clamp(1.0, 20.0) as usize,
            reg.vec3(g.tint),
            reg.vec3(g.top_tint),
            Lay {
                radius: reg.f32(g.radius),
                wear: reg.f32(g.wear),
                sink: reg.f32(g.sink),
                mound: reg.f32(g.mound),
                patch: reg.f32(g.patch),
                swell: reg.f32(g.swell),
                drape: reg.f32(g.drape),
            },
            reg.f32(g.layers).round().clamp(1.0, 4.0) as usize,
        )
    };
    // The short grass's Voxel recipe as its best round left it, laid at the
    // turf's scale and tint.
    if !g.recipe {
        let mut reg = world.res_mut::<ParamRegistry>();
        for (name, v) in voxel::grass_recipe() {
            set(&mut reg, name, v);
        }
        drop(reg);
        g.recipe = true;
        // Nothing of the library is placed: the turf is drawn below.
        if let Some(mut s) = world.try_res_mut::<ProcScene>() {
            s.clear();
        }
    }
    let lit = [view, yaw, el, dist, sun, sun_el, soft, light, fill, exposure, back[0], back[1], back[2], aim, fov, 0.0];
    if lit != g.lit_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        if g.lit_for[0].is_nan() {
            let _ = evani_procedural::studio::apply(&mut reg);
        }
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key from the camera's upper left, a broad neutral fill.
        let (e, az) = (sun_el.to_radians(), (yaw + sun).to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), e.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 0.98, 0.95]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(light));
        set(&mut reg, "render.ambient", ParamValue::Color([fill, fill, fill * 1.03]));
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.85));
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        set(&mut reg, "render.sky.zenith", ParamValue::Color([0.8, 0.8, 0.8]));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.8, 0.8, 0.8]));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.3, 0.3, 0.3]));
        set(&mut reg, "render.sky.sun_glow", ParamValue::F32(0.0));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.04));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.3));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.35));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.6));
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.0));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        // No sky: the plain grey backdrop, the floor fading into it behind
        // (a seamless sweep).
        set(&mut reg, "render.clear_color", ParamValue::Color(back));
        set(&mut reg, "kit.proc_field.sgrass_sky.on", ParamValue::Bool(false));
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(dist + 1.5));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(dist + 5.0));
        set(&mut reg, "render.camera.near", ParamValue::F32(0.05));
        set(&mut reg, "render.camera.far", ParamValue::F32(200.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(8.0));
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0001));
        set(&mut reg, "fx.shadows.normal_offset", ParamValue::F32(0.004));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(soft));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
        drop(reg);
        g.lit_for = lit;
    }
    // The grass, laid once per placement (the grass module keeps it).
    let laid = [depth as f32, lay.radius, lay.wear, lay.sink, lay.mound, lay.patch, lay.swell, lay.drape, layers as f32];
    if laid != g.laid_for
        && let Some(gr) = world.try_res::<Grass>()
    {
        lay_grass(&gr, depth, lay, layers);
        g.laid_for = laid;
    }
    *world.res_mut::<TurfScene>() = g;
    let top = depth as f32 * voxel::CUBE;
    let h = voxel::SIDE * 0.5;
    let cam = match view as u32 {
        // The front corner: its cut side and the grass over its edge.
        1 => orbit(yaw + 4.0, 24.0, 1.7, [h * 0.72, top * 0.6, h * 0.72], 26.0),
        // Low across the top: the carpet and a bare patch.
        2 => orbit(yaw - 10.0, 14.0, 2.2, [0.0, top, 0.1], 30.0),
        _ => orbit(yaw, el, dist, [0.0, aim, 0.0], fov),
    };
    if let Some(id) = model(world, depth, tint, top_tint, lay)
        && let Some(mut models) = world.try_res_mut::<Models>()
    {
        models.draw(ModelInstance::new(id, [0.0, 0.0, 0.0]));
    }
    let stone = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // The studio floor, the turf standing in it.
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

    /// The grass is laid on the soil's own top: every grass sample stands at
    /// or under its cell's soil, never floating, and bare soil buries its
    /// columns under the floor.
    #[test]
    fn turf_grass_stands_in_the_soil() {
        let tops = voxel::tops(&voxel::soil(voxel::DEPTH));
        let ground = voxel::grass_ground(&tops, GRID, Lay::default());
        assert_eq!(ground.len(), GRID * GRID);
        let max_top = tops.iter().copied().fold(f32::MIN, f32::max);
        assert!(ground.iter().all(|y| *y <= max_top + 1e-4));
        assert!(ground.iter().any(|y| *y == voxel::BURY) && ground.iter().any(|y| *y > 0.0));
    }
}
