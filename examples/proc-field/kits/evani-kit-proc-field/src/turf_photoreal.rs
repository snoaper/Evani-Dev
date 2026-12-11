// evani-block slot: mountain 80
// evani-block feature: turf-photoreal
// evani-block run: all(feature = "turf-photoreal", not(any(feature = "cave", feature = "flat", feature = "turf-gothic")))
// Turf's scene in the photoreal style (feature `turf-photoreal`,
// Evani.commons column 88): in the same slot, in place of the Voxel one.

//! Turf's live scene in the photoreal style (feature `turf-photoreal`,
//! Evani.commons column 88, 2026-11-25; the Voxel style's is `turf`): a mix,
//! laid as an assembly of its finished parts by the library's `turf`
//! (docs/ASSET_STUDIO_GUIDE.md "Mixes: built as an assembly"), as its
//! reference shows it: a square patch of turf cut out of
//! a field, short grass grown over dark soil in low hummocks with worn bare
//! patches, seen from a three-quarter view above, corner on, on a neutral
//! grey studio set under a soft key light.
//!
//! * The soil is a slab of the dark loam's folded paint (column 69,
//!   unchanged), its top in low swells and hummocks, sunk a little where it
//!   is worn bare, its cut sides a few centimetres high
//!   (`turf::photoreal::soil`).
//! * The grass is the library's short grass in its photoreal recipe, the
//!   pasture (unchanged), drawn by evani-grass on the slab's own top where
//!   the composer's copies of it lie, the soil worn bare between them
//!   (`turf::photoreal::grass_ground`), laid `layers` times over (each patch
//!   its own blades) so the sward is as thick as a turf's.
//!
//! It rides in the short grass scene's slot (its modules: evani-grass), with
//! the sky pass off and the backdrop and floor one plain grey.
//!
//! `kit.proc_field.turf_view`: 0 the reference view, 1 a close-up of the
//! patch's front corner (the cut side and the grass over its edge), 2 low
//! across the top (the hummocks and a bare patch).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_procedural_lib::evani_grass::{Grass, Kind, Patch};
use evani_procedural_lib::turf::photoreal::{self, Lay};
use evani_procedural_lib::wrapped::short_grass_recipe;
use evani_render::model::{ModelId, ModelInstance, Models};
use evani_render::{MeshId, MeshInstance, RenderWorld};

/// The reference view: the camera's heading (degrees from +z towards +x:
/// 45 looks at the patch corner on), elevation (degrees), distance (m) and
/// aim height (m), its vertical field of view (degrees).
const YAW: f32 = 45.0;
const EL: f32 = 39.0;
const DIST: f32 = 8.1;
const AIM: f32 = -0.117;
const FOV: f32 = 18.0;
/// The key light's heading off the camera's (degrees; negative: from the
/// left), elevation, size (degrees), strength, and the even fill.
const SUN: f32 = -40.0;
const SUN_EL: f32 = 55.0;
const SOFT: f32 = 14.0;
const LIGHT: f32 = 1.5;
const FILL: f32 = 1.0;
const EXPOSURE: f32 = 0.62;
/// How much the ambient occlusion darkens the soil round the blades and in
/// the worn hollows.
const AO: f32 = 0.45;
/// The studio's neutral light grey (linear, before the exposure): the
/// backdrop, and the floor (drawn at twice it).
const BACK: [f32; 3] = [0.423, 0.435, 0.504];
const FLOOR: [f32; 3] = [0.201, 0.207, 0.24];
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
    ao: F32Param,
    back: Vec3Param,
    floor: Vec3Param,
    side: F32Param,
    depth: F32Param,
    radius: F32Param,
    wear: F32Param,
    patch: F32Param,
    hollow: F32Param,
    mound: F32Param,
    swell: F32Param,
    layers: F32Param,
    density: F32Param,
    /// The light and view the scene was last set up for (NaN: not yet).
    lit_for: [f32; 16],
    /// The placement the grass was laid for (NaN: not yet).
    laid_for: [f32; 10],
    /// Whether the grass's recipe is set.
    recipe: bool,
    /// The soil's model and the placement it was laid for.
    model: Option<(ModelId, [f32; 8])>,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(&format!("kit.proc_field.turf_{name}"), v).range(lo, hi).describe(what);
    let l = Lay::default();
    let view = kit.param_f32(p("view", 0.0, 0.0, 2.0, "0 the turf's reference view (a three-quarter view from above, corner on), 1 the patch's front corner close up, 2 low across the top").step(1.0))?;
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
    let ao = kit.param_f32(p("ao", AO, 0.0, 1.0, "How much the ambient occlusion darkens the soil round the blades and in the worn hollows"))?;
    let back = kit.param_vec3(ParamDef::color("kit.proc_field.turf_back", BACK).describe("The studio backdrop's colour (linear, before the exposure)"))?;
    let floor = kit.param_vec3(ParamDef::color("kit.proc_field.turf_floor", FLOOR).describe("The studio floor's colour"))?;
    let side = kit.param_f32(p("side", l.side, 0.5, 6.0, "The patch's side (m)"))?;
    let depth = kit.param_f32(p("depth", l.depth, 0.01, 0.2, "How high the slab's top stands over the floor at the sward's base (m): its cut sides"))?;
    let radius = kit.param_f32(p("radius", l.radius, 0.05, 2.0, "The sward's reach round one scattered copy of the short grass (m): neighbouring copies join into one sward"))?;
    let wear = kit.param_f32(p("wear", l.wear, 0.0, 1.0, "How much of the soil is worn bare: higher opens more and larger bare patches"))?;
    let patch = kit.param_f32(p("patch", l.patch, 0.05, 2.0, "The worn bare patches' size (m)"))?;
    let hollow = kit.param_f32(p("hollow", l.hollow, 0.0, 0.05, "How far a worn bare patch lies under the sward's base (m)"))?;
    let mound = kit.param_f32(p("mound", l.mound, 0.0, 0.2, "How high the sward swells into a hummock round a larger copy of the grass (m)"))?;
    let swell = kit.param_f32(p("swell", l.swell, 0.0, 0.1, "The low swells of the whole patch (m, up and down)"))?;
    let layers = kit.param_f32(p("layers", 4.0, 1.0, 4.0, "How many times the grass is laid over the patch (each its own blades): the sward's thickness").step(1.0))?;
    let density = kit.param_f32(p("density", 2.0, 0.1, 2.0, "Each laying's density against the grass's own"))?;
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
        ao,
        back,
        floor,
        side,
        depth,
        radius,
        wear,
        patch,
        hollow,
        mound,
        swell,
        layers,
        density,
        lit_for: [f32::NAN; 16],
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
    let mut g = *world.res::<TurfScene>();
    if let Some((id, k)) = g.model
        && k == key(lay)
    {
        return Some(id);
    }
    let parts = photoreal::soil(lay);
    let surfaced: Vec<_> = parts.iter().filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice()))).collect();
    let bytes = evani_procedural::surface::glb_given(&surfaced)?;
    let k = key(lay);
    let name = format!("procedural/turf-soil-{:x}.glb", k.iter().fold(0_u32, |h, v| h.rotate_left(5) ^ v.to_bits()));
    let id = world.try_res_mut::<Models>()?.add_glb(&name, &bytes);
    g.model = Some((id, k));
    *world.res_mut::<TurfScene>() = g;
    Some(id)
}

/// Lay the grass over the soil: `layers` patches over the patch's square,
/// each on the same height grid at `density`.
fn lay_grass(gr: &Grass, lay: Lay, layers: usize, density: f32) -> usize {
    let ground = photoreal::grass_ground(GRID, lay);
    gr.clear_patches();
    let h = lay.side * 0.5;
    let laid = (0..layers.clamp(1, 4)).filter(|_| gr.add_patch_on(Patch::new(Kind::Lawn, [-h, -h], [h, h]).feather(0.0).density(density), GRID, &ground).is_some()).count();
    note(&format!("turf: the short grass laid {laid} times over the soil, the sward over {:.0}% of it", photoreal::cover(lay, GRID) * 100.0));
    laid
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<TurfScene>();
    let (view, yaw, el, dist, aim, fov, sun, sun_el, soft, light, fill, exposure, ao, back, floor, lay, layers, density) = {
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
            reg.f32(g.ao),
            reg.vec3(g.back),
            reg.vec3(g.floor),
            Lay { side: reg.f32(g.side), depth: reg.f32(g.depth), radius: reg.f32(g.radius), wear: reg.f32(g.wear), patch: reg.f32(g.patch), hollow: reg.f32(g.hollow), mound: reg.f32(g.mound), swell: reg.f32(g.swell) },
            reg.f32(g.layers).round().clamp(1.0, 4.0) as usize,
            reg.f32(g.density),
        )
    };
    // The short grass's photoreal recipe (the pasture), exactly as its best
    // round left it.
    if !g.recipe {
        let mut reg = world.res_mut::<ParamRegistry>();
        for (name, v) in short_grass_recipe(evani_procedural_lib::turf::PHOTOREAL) {
            set(&mut reg, name, v);
        }
        drop(reg);
        g.recipe = true;
        // Nothing of the library is placed: the turf is drawn below.
        if let Some(mut s) = world.try_res_mut::<ProcScene>() {
            s.clear();
        }
    }
    let lit = [view, yaw, el, dist, sun, sun_el, soft, light, fill, exposure, back[0], back[1], back[2], aim, fov, ao];
    if lit != g.lit_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        if g.lit_for[0].is_nan() {
            let _ = evani_procedural::studio::apply(&mut reg);
        }
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key from the camera's upper left, a broad neutral fill.
        let (e, az) = (sun_el.to_radians(), (yaw + sun).to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), e.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 0.97, 0.92]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(light));
        set(&mut reg, "render.ambient", ParamValue::Color([fill, fill, fill * 1.02]));
        set(&mut reg, "render.ao.strength", ParamValue::F32(ao));
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        set(&mut reg, "render.sky.zenith", ParamValue::Color([0.8, 0.8, 0.8]));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.8, 0.8, 0.8]));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.35, 0.34, 0.33]));
        set(&mut reg, "render.sky.sun_glow", ParamValue::F32(0.0));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.08));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.15));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.15));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.6));
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.1));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        // No sky: the plain grey backdrop, the floor fading into it behind
        // (a seamless sweep).
        set(&mut reg, "render.clear_color", ParamValue::Color(back));
        set(&mut reg, "kit.proc_field.sgrass_sky.on", ParamValue::Bool(false));
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(dist + 1.5));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(dist + 5.0));
        set(&mut reg, "render.camera.near", ParamValue::F32(0.05));
        set(&mut reg, "render.camera.far", ParamValue::F32(200.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(9.0));
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0001));
        set(&mut reg, "fx.shadows.normal_offset", ParamValue::F32(0.004));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(soft));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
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
    *world.res_mut::<TurfScene>() = g;
    let top = lay.depth;
    let h = lay.side * 0.5;
    let cam = match view as u32 {
        // The front corner: its cut side and the grass over its edge.
        1 => orbit(yaw + 4.0, 22.0, 2.0, [h * 0.82, top, h * 0.82], 26.0),
        // Low across the top: the hummocks and a bare patch.
        2 => orbit(yaw - 10.0, 14.0, 3.2, [0.0, top, 0.0], 30.0),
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

    /// The grass is laid on the soil's own top: every grass sample stands
    /// at or under the slab's highest point, never floating, and bare soil
    /// buries its blades under the floor.
    #[test]
    fn turf_grass_stands_in_the_soil() {
        let ground = photoreal::grass_ground(GRID, Lay::default());
        assert_eq!(ground.len(), GRID * GRID);
        let parts = photoreal::soil(Lay::default());
        let max_top = parts.iter().flat_map(|p| p.mesh.vertices.iter().map(|v| v[1])).fold(f32::MIN, f32::max);
        assert!(ground.iter().all(|y| *y <= max_top + 1e-4));
        assert!(ground.iter().any(|y| *y == photoreal::BURY) && ground.iter().any(|y| *y > 0.0));
    }
}
