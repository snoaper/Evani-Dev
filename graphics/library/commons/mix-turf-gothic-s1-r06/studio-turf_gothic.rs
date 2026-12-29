// evani-block slot: mountain 90
// evani-block feature: turf-gothic
// evani-block run: all(feature = "turf-gothic", not(any(feature = "cave", feature = "flat")))
// Turf's scene in the Gothic Hand-Drawn style (feature `turf-gothic`,
// Evani.commons column 233): drawn in place of the photoreal one.

//! Turf's live scene in the Gothic Hand-Drawn style (feature `turf-gothic`,
//! Evani.commons column 233, 2026-12-04; the photoreal style's is
//! `turf-photoreal`, the Voxel style's `turf`): a mix, laid as an assembly
//! of its finished parts by the library's `turf::gothic`
//! (docs/ASSET_STUDIO_GUIDE.md "Mixes: built as an assembly"), as its
//! reference shows it: a square slab of turf seen from a three-quarter view
//! above, corner on, short grass in silver-grey waves over near-black soil
//! with worn bare patches and a few loose clods, on a cold grey studio set
//! under a soft key light, drawn in ink.
//!
//! * The soil is the photoreal turf's slab (the same links and copies) in
//!   the folded Gothic dark loam's paint (column 183, unchanged): its body on
//!   the top, its damp tone in the cut, its clod tone on loose clods in the
//!   worn patches (`turf::gothic::soil`).
//! * The grass is the library's short grass, its pasture laid in the
//!   Gothic palette (`turf::gothic::grass_recipe`), drawn by evani-grass on
//!   the slab's own top where the composer's copies of it lie, the soil worn
//!   bare between them, laid `layers` times over.
//! * The style's ink: drawn lines on every edge the depth shows and on the
//!   creases, as the Gothic dark loam's scene draws them.
//!
//! It rides in the short grass scene's slot (its modules: evani-grass), with
//! the sky pass off and the backdrop and floor one cold grey.
//!
//! `kit.proc_field.turfg_view`: 0 the reference view, 1 a close-up of the
//! patch's front corner (the cut side and the grass over its edge), 2 low
//! across the top (the waves of the sward and a bare patch).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_procedural_lib::evani_grass::{Grass, Kind, Patch};
use evani_procedural_lib::turf::gothic::{self, Layer};
use evani_procedural_lib::turf::photoreal::{self, Lay};
use evani_render::model::{ModelId, ModelInstance, Models};
use evani_render::{MeshId, MeshInstance, RenderWorld};

/// The reference view: the camera's heading (degrees from +z towards +x:
/// 45 looks at the patch corner on), elevation (degrees), distance (m) and
/// aim height (m), its vertical field of view (degrees).
const YAW: f32 = 45.0;
const EL: f32 = 52.0;
const DIST: f32 = 3.95;
const AIM: f32 = -0.02;
const FOV: f32 = 34.0;
/// The key light's heading off the camera's (degrees; negative: from the
/// left), elevation, size (degrees), strength, and the even fill (raised
/// so the troughs between the crests stay mid grey, as the reference's do).
const SUN: f32 = -120.0;
const SUN_EL: f32 = 45.0;
const SOFT: f32 = 10.0;
const LIGHT: f32 = 2.3;
const FILL: f32 = 1.4;
const EXPOSURE: f32 = 0.56;
/// How much the ambient occlusion darkens the soil round the blades.
const AO: f32 = 0.6;
/// The cold grey set (linear, before the exposure): the backdrop, and the
/// floor (drawn at twice it).
const BACK: [f32; 3] = [0.3, 0.33, 0.5];
const FLOOR: [f32; 3] = [0.135, 0.15, 0.23];
/// The Gothic ink: how dark, how wide (px) and how readily a crease between
/// two faces is drawn (off: on the blades every crease read as noise; the
/// outlines alone draw the tufts, the clods and the cut).
const INK: f32 = 1.0;
const LINE: f32 = 1.3;
/// How readily a depth step draws a line: low, so the outlines fall on the
/// slab, the tufts' silhouettes and the stones, never on every blade.
const DEPTH_INK: f32 = 1.0;
const CREASE: f32 = 0.0;
/// How saturated the picture is: the Gothic style's near-monochrome.
const SATURATION: f32 = 0.85;
/// The grass's height grid's samples along a side (evani-grass's most).
const GRID: usize = 129;

#[derive(Debug, Clone, Copy)]
pub struct TurfGothic {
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
    ao: F32Param,
    back: Vec3Param,
    floor: Vec3Param,
    ink: F32Param,
    line: F32Param,
    crease: F32Param,
    depth_ink: F32Param,
    depth: F32Param,
    wear: F32Param,
    patch: F32Param,
    mound: F32Param,
    swell: F32Param,
    layers: F32Param,
    density: F32Param,
    /// The light and view the scene was last set up for (NaN: not yet), and
    /// how many more frames to set it again (a tier's effects settle late).
    lit_for: f32,
    again: u32,
    /// The placement the grass was laid for (NaN: not yet).
    laid_for: [f32; 10],
    /// Whether the grass's recipe is set.
    recipe: bool,
    /// The soil's model and the placement it was laid for.
    model: Option<(ModelId, [f32; 8])>,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(&format!("kit.proc_field.turfg_{name}"), v).range(lo, hi).describe(what);
    let l = gothic::lay();
    let view = kit.param_f32(p("view", 0.0, 0.0, 2.0, "0 the Gothic turf's reference view (a three-quarter view from above, corner on), 1 the patch's front corner close up, 2 low across the top").step(1.0))?;
    let yaw = kit.param_f32(p("yaw", YAW, -180.0, 180.0, "The camera's heading round the patch (degrees from +z towards +x)"))?;
    let el = kit.param_f32(p("el", EL, 0.0, 89.0, "The reference view's elevation (degrees above the floor)"))?;
    let dist = kit.param_f32(p("dist", DIST, 0.5, 30.0, "The reference view's distance from its aim (m)"))?;
    let aim = kit.param_f32(p("aim", AIM, -0.5, 1.0, "The height the reference view looks at (m)"))?;
    let fov = kit.param_f32(p("fov", FOV, 4.0, 60.0, "The reference view's vertical field of view (degrees)"))?;
    let sun = kit.param_f32(p("sun", SUN, -180.0, 180.0, "The key light's heading off the camera's (degrees; negative: from the left)"))?;
    let sun_el = kit.param_f32(p("sun_el", SUN_EL, 5.0, 89.0, "The key light's elevation (degrees)"))?;
    let soft = kit.param_f32(p("soft", SOFT, 1.0, 25.0, "The key light's size: how soft the shadows are (degrees)"))?;
    let light = kit.param_f32(p("light", LIGHT, 0.1, 8.0, "The key light's strength"))?;
    let fill = kit.param_f32(p("fill", FILL, 0.0, 2.0, "The studio's even fill light"))?;
    let exposure = kit.param_f32(p("exposure", EXPOSURE, 0.05, 4.0, "The picture's exposure"))?;
    let ao = kit.param_f32(p("ao", AO, 0.0, 1.0, "How much the ambient occlusion darkens the soil round the blades"))?;
    let back = kit.param_vec3(ParamDef::color("kit.proc_field.turfg_back", BACK).describe("The cold studio backdrop's colour (linear, before the exposure)"))?;
    let floor = kit.param_vec3(ParamDef::color("kit.proc_field.turfg_floor", FLOOR).describe("The cold studio floor's colour"))?;
    let ink = kit.param_f32(p("ink", INK, 0.0, 1.0, "The Gothic ink: how dark its outlines are"))?;
    let line = kit.param_f32(p("line", LINE, 0.0, 4.0, "The Gothic ink outline's width (px)"))?;
    let crease = kit.param_f32(p("crease", CREASE, 0.0, 3.0, "How readily the Gothic ink draws a crease between two faces"))?;
    let depth_ink = kit.param_f32(p("depth_ink", DEPTH_INK, 0.0, 16.0, "How readily the Gothic ink draws a line at a step in depth (low: only the slab, tufts and stones)"))?;
    let depth = kit.param_f32(p("depth", l.depth, 0.01, 0.4, "How high the slab's top stands over the floor at the sward's base (m): its cut sides"))?;
    let wear = kit.param_f32(p("wear", l.wear, 0.0, 2.0, "How large the worn bare patches are against the reference's (0: none)"))?;
    let patch = kit.param_f32(p("patch", l.patch, 0.05, 2.0, "How long the worn bare patches are drawn out along the comb, against the reference's"))?;
    let mound = kit.param_f32(p("mound", l.mound, 0.0, 0.2, "How high the sward swells into a hummock round a larger copy of the grass (m)"))?;
    let swell = kit.param_f32(p("swell", l.swell, 0.0, 0.1, "The low swells of the whole patch (m, up and down)"))?;
    let layers = kit.param_f32(p("layers", 4.0, 1.0, 4.0, "How many times the grass is laid over the patch (each its own blades): the sward's thickness").step(1.0))?;
    let density = kit.param_f32(p("density", 2.0, 0.1, 2.0, "Each laying's density against the grass's own"))?;
    kit.resource(TurfGothic {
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
        ao,
        back,
        floor,
        ink,
        line,
        crease,
        depth_ink,
        depth,
        wear,
        patch,
        mound,
        swell,
        layers,
        density,
        lit_for: f32::NAN,
        again: 0,
        laid_for: [f32::NAN; 10],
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

/// The placement's numbers, to tell when it changed.
fn key(lay: Lay) -> [f32; 8] {
    [lay.side, lay.depth, lay.radius, lay.wear, lay.patch, lay.hollow, lay.mound, lay.swell]
}

/// The soil's model for `lay`, built once per placement.
fn model(world: &mut World, lay: Lay) -> Option<ModelId> {
    let mut g = *world.res::<TurfGothic>();
    if let Some((id, k)) = g.model
        && k == key(lay)
    {
        return Some(id);
    }
    let parts = gothic::soil(lay);
    let surfaced: Vec<_> = parts.iter().filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice()))).collect();
    let bytes = evani_procedural::surface::glb_given(&surfaced)?;
    let k = key(lay);
    let name = format!("procedural/turf-gothic-soil-{:x}.glb", k.iter().fold(0_u32, |h, v| h.rotate_left(5) ^ v.to_bits()));
    let id = world.try_res_mut::<Models>()?.add_glb(&name, &bytes);
    g.model = Some((id, k));
    *world.res_mut::<TurfGothic>() = g;
    Some(id)
}

/// Lay the grass over the soil: the troughs' and the crests' grass
/// `layers` times each and the tufts once, over the patch's square, each
/// kind on its own height grid (`gothic::layer_ground`) at `density`.
fn lay_grass(gr: &Grass, lay: Lay, layers: usize, density: f32) -> usize {
    gr.clear_patches();
    let h = lay.side * 0.5;
    let mut laid = 0;
    // The troughs' sward (lawn) and the crests' (the mud kind's slot), each
    // `layers` times; the tufts (the meadow kind's slot) once.
    for (layer, kind, times) in [(Layer::Sward, Kind::Lawn, layers.clamp(1, 4)), (Layer::Crest, Kind::Mud, layers.clamp(1, 4)), (Layer::Tufts, Kind::Meadow, 1)] {
        let ground = gothic::layer_ground(GRID, lay, layer);
        laid += (0..times).filter(|_| gr.add_patch_on(Patch::new(kind, [-h, -h], [h, h]).feather(0.0).density(density), GRID, &ground).is_some()).count();
    }
    note(&format!("turf (Gothic): the short grass laid {laid} times over the soil, the sward over {:.0}% of it", gothic::cover(lay, GRID) * 100.0));
    laid
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<TurfGothic>();
    let (view, yaw, el, dist, aim, fov, sun, sun_el, soft, light, fill, exposure, ao, back, floor, pen, lay, layers, density) = {
        let reg = world.res::<ParamRegistry>();
        let base = gothic::lay();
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
            reg.f32(g.ao),
            reg.vec3(g.back),
            reg.vec3(g.floor),
            [reg.f32(g.ink), reg.f32(g.line), reg.f32(g.crease), reg.f32(g.depth_ink)],
            Lay { depth: reg.f32(g.depth), wear: reg.f32(g.wear), patch: reg.f32(g.patch), mound: reg.f32(g.mound), swell: reg.f32(g.swell), ..base },
            reg.f32(g.layers).round().clamp(1.0, 4.0) as usize,
            reg.f32(g.density),
        )
    };
    // The short grass's pasture in the Gothic palette, every other name as
    // its best round left it.
    if !g.recipe {
        let mut reg = world.res_mut::<ParamRegistry>();
        for (name, v) in gothic::grass_recipe() {
            set(&mut reg, name, v);
        }
        // The crests', tufts' and troughs' own grass kinds.
        for (name, v) in gothic::kind_recipes() {
            set(&mut reg, &name, v);
        }
        drop(reg);
        g.recipe = true;
        // Nothing of the library is placed: the turf is drawn below.
        if let Some(mut s) = world.try_res_mut::<ProcScene>() {
            s.clear();
        }
    }
    let lit = [view, yaw, el, dist, sun, sun_el, soft, light, fill, exposure, back[0], back[1] * 3.1, back[2] * 7.3, aim, fov, ao, pen[0] * 1.7, pen[1] * 2.9, pen[2] * 4.3, pen[3] * 5.9]
        .iter()
        .enumerate()
        .fold(0.0_f32, |h, (i, v)| h + v * (1.0 + i as f32 * 0.137))
        + world.try_res::<Tiers>().map_or(0.0, |t| t.active_index() as f32 * 13.7);
    if lit != g.lit_for {
        g.again = 4;
    }
    if g.again > 0 {
        g.again -= 1;
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft, neutral key from behind on the left, a broad neutral fill.
        let (e, az) = (sun_el.to_radians(), (yaw + sun).to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), e.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 1.0, 1.0]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(light));
        set(&mut reg, "render.ambient", ParamValue::Color([fill, fill, fill]));
        set(&mut reg, "render.ao.strength", ParamValue::F32(ao));
        set(&mut reg, "render.ao.radius", ParamValue::F32(0.03));
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        set(&mut reg, "render.sky.zenith", ParamValue::Color([0.8, 0.8, 0.8]));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.8, 0.8, 0.8]));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.3, 0.3, 0.3]));
        set(&mut reg, "render.sky.sun_glow", ParamValue::F32(0.0));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.spec", ParamValue::F32(0.08));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.3));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.3));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.6));
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.0));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        // The style's near-monochrome: the pasture's few olive and straw
        // leaves drawn as cold greys like the rest.
        set(&mut reg, "render.saturation", ParamValue::F32(SATURATION));
        // No sky: the plain cold grey backdrop, the floor fading into it
        // behind (a seamless sweep), a little darker to the corners.
        set(&mut reg, "render.clear_color", ParamValue::Color(back));
        set(&mut reg, "kit.proc_field.sgrass_sky.on", ParamValue::Bool(false));
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(dist + 1.5));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(dist + 6.0));
        set(&mut reg, "fx.vignette.intensity", ParamValue::F32(0.05));
        set(&mut reg, "fx.vignette.radius", ParamValue::F32(0.62));
        set(&mut reg, "fx.vignette.softness", ParamValue::F32(0.9));
        set(&mut reg, "fx.vignette.roundness", ParamValue::F32(0.6));
        set(&mut reg, "render.camera.near", ParamValue::F32(0.05));
        set(&mut reg, "render.camera.far", ParamValue::F32(200.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(12.0));
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0001));
        set(&mut reg, "fx.shadows.normal_offset", ParamValue::F32(0.004));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(soft));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
        // The Gothic ink: drawn lines on every edge the depth shows and on
        // the creases (the blades, the clods, the slab's cut).
        let [ink, line, crease, depth_ink] = pen;
        set(&mut reg, "fx.outline.enabled", ParamValue::Bool(ink > 0.0));
        set(&mut reg, "fx.outline.thickness", ParamValue::F32(line));
        set(&mut reg, "fx.outline.strength", ParamValue::F32(ink));
        set(&mut reg, "fx.outline.crease", ParamValue::F32(crease));
        set(&mut reg, "fx.outline.depth_sensitivity", ParamValue::F32(depth_ink));
        set(&mut reg, "fx.outline.color", ParamValue::Color([0.008, 0.009, 0.014]));
        drop(reg);
        g.lit_for = lit;
    }
    // The grass, laid once per placement (the grass module keeps it).
    let k = key(lay);
    let laid = [k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], layers as f32, density];
    if laid != g.laid_for
        && let Some(gr) = world.try_res::<Grass>()
    {
        lay_grass(&gr, lay, layers, density);
        g.laid_for = laid;
    }
    *world.res_mut::<TurfGothic>() = g;
    let top = lay.depth;
    let h = lay.side * 0.5;
    let cam = match view as u32 {
        // The front corner: its cut side and the grass over its edge.
        1 => orbit(yaw + 4.0, 24.0, 1.3, [h * 0.8, top * 0.7, h * 0.8], 26.0),
        // Low across the top: the sward's waves and a bare patch.
        2 => orbit(yaw - 10.0, 16.0, 2.0, [0.0, top, 0.0], 30.0),
        _ => orbit(yaw, el, dist, [0.0, aim, 0.0], fov),
    };
    if let Some(id) = model(world, lay)
        && let Some(mut models) = world.try_res_mut::<Models>()
    {
        models.draw(ModelInstance::new(id, [0.0, 0.0, 0.0]));
    }
    let stone = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // The studio floor, the turf standing on it.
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

    /// The grass is laid on the Gothic slab's own top: every grass sample
    /// stands at or under the slab's highest point, never floating, and bare
    /// soil buries its blades under the floor.
    #[test]
    fn gothic_turf_grass_stands_in_the_soil() {
        let ground = gothic::grass_ground(GRID, gothic::lay());
        assert_eq!(ground.len(), GRID * GRID);
        let parts = gothic::soil(gothic::lay());
        let max_top = parts.iter().flat_map(|p| p.mesh.vertices.iter().map(|v| v[1])).fold(f32::MIN, f32::max);
        assert!(ground.iter().all(|y| *y <= max_top + 1e-4));
        assert!(ground.contains(&photoreal::BURY) && ground.iter().any(|y| *y > 0.0));
    }
}
