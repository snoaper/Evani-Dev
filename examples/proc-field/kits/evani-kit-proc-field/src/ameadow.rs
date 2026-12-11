// evani-block slot: mountain 100
// evani-block feature: ameadow
// evani-block run: all(feature = "ameadow", not(any(feature = "cave", feature = "flat", feature = "turf", feature = "turf-photoreal")))
// The alpine meadow's scene (feature `ameadow`, Evani.commons column 155, a
// mix laid as an assembly): in the same slot (a turf scene on too wins).

//! The alpine meadow's live scene (feature `ameadow`, Evani.commons column
//! 155, 2026-12-01): a mix, laid as an assembly of its finished parts by the
//! library's `alpine_meadow` (docs/ASSET_STUDIO_GUIDE.md "Mixes: built as an
//! assembly"), as its reference shows it: a square patch of mountain meadow
//! cut out of a slope, short grass with low shrubs and moss in its hollows,
//! seen from a three-quarter view above on a neutral grey studio set under a
//! soft key light.
//!
//! * The ground, the stones, the shrubs (the library's, unchanged), the moss
//!   cushions (the library's, unchanged) and the flowers are one model
//!   (`alpine_meadow::photoreal::laid`).
//! * The grass is the library's short grass in its photoreal recipe, the
//!   pasture (unchanged), drawn by evani-grass on the slab's own top
//!   (`alpine_meadow::photoreal::grass_ground`: off the stones and the moss
//!   cushions, thin in the moss), laid `layers` times over (each patch its
//!   own blades) so the sward is as thick as a meadow's.
//!
//! It rides in the short grass scene's slot (its modules: evani-grass), with
//! the sky pass off and the backdrop and floor one plain grey.
//!
//! `kit.proc_field.ameadow_view`: 0 the reference view, 1 the front corner
//! close up (the big shrub, a stone, the cut side), 2 low across the top (the
//! hollows' moss and the flowers over the sward).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_procedural_lib::alpine_meadow::photoreal::{self, Lay};
use evani_procedural_lib::evani_grass::{Grass, Kind, Patch};
use evani_procedural_lib::wrapped::short_grass_recipe;
use evani_render::model::{ModelId, ModelInstance, Models};
use evani_render::{MeshId, MeshInstance, RenderWorld};

/// The reference view, solved from the reference's four corners: the
/// camera's heading (degrees from +z towards +x), elevation (degrees),
/// distance (m), the plan point it looks at (m) and its height (m), and its
/// vertical field of view (degrees).
const YAW: f32 = 22.0;
const EL: f32 = if cfg!(feature = "ameadow-gothic") { 59.0 } else { 51.8 };
const DIST: f32 = if cfg!(feature = "ameadow-gothic") { 7.72 } else { 7.46 };
const AIM: [f32; 3] = if cfg!(feature = "ameadow-gothic") { [0.0, 0.06, 0.08] } else { [0.05, 0.05, 0.34] };
const FOV: f32 = 26.9;
/// The key light's heading off the camera's (degrees; negative: from the
/// left), elevation, size (degrees), strength, and the even fill.
const SUN: f32 = -105.0;
const SUN_EL: f32 = 50.0;
const SOFT: f32 = 16.0;
const LIGHT: f32 = 2.4;
const FILL: f32 = 0.7;
const EXPOSURE: f32 = 0.62;
/// How much the ambient occlusion darkens the ground round the blades and
/// under the shrubs.
const AO: f32 = 0.45;
/// The studio's neutral grey (linear, before the exposure): the backdrop,
/// and the floor (drawn at twice it), measured against the reference's
/// sweep (144, 140, 140 in the picture).
const BACK: [f32; 3] = [0.417, 0.417, 0.477];
const FLOOR: [f32; 3] = [0.2, 0.2, 0.232];
/// The grass's height grid's samples along a side (evani-grass's most).
const GRID: usize = photoreal::GRID;

#[derive(Debug, Clone, Copy)]
pub struct MeadowScene {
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
    swell: F32Param,
    hollow: F32Param,
    shrubs: F32Param,
    moss: F32Param,
    stones: F32Param,
    flowers: F32Param,
    layers: F32Param,
    density: F32Param,
    /// The light and view the scene was last set up for (NaN: not yet).
    lit_for: [f32; 16],
    /// The placement the meadow was laid for (NaN: not yet).
    laid_for: [f32; 10],
    /// Whether the grass's recipe is set.
    recipe: bool,
    /// The meadow's model.
    model: Option<ModelId>,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(&format!("kit.proc_field.ameadow_{name}"), v).range(lo, hi).describe(what);
    let l = Lay::default();
    let view = kit.param_f32(p("view", 0.0, 0.0, 2.0, "0 the alpine meadow's reference view (a three-quarter view from above), 1 the patch's front corner close up, 2 low across the top").step(1.0))?;
    let yaw = kit.param_f32(p("yaw", YAW, -180.0, 180.0, "The camera's heading round the patch (degrees from +z towards +x)"))?;
    let el = kit.param_f32(p("el", EL, 0.0, 89.0, "The reference view's elevation (degrees above the floor)"))?;
    let dist = kit.param_f32(p("dist", DIST, 0.5, 20.0, "The reference view's distance from its aim (m)"))?;
    let aim = kit.param_f32(p("aim", AIM[1], -0.5, 1.0, "The height the reference view looks at (m)"))?;
    let fov = kit.param_f32(p("fov", FOV, 4.0, 60.0, "The reference view's vertical field of view (degrees)"))?;
    let sun = kit.param_f32(p("sun", SUN, -180.0, 180.0, "The key light's heading off the camera's (degrees; negative: from the left)"))?;
    let sun_el = kit.param_f32(p("sun_el", SUN_EL, 5.0, 89.0, "The key light's elevation (degrees)"))?;
    let soft = kit.param_f32(p("soft", SOFT, 1.0, 25.0, "The key light's size: how soft the shadows are (degrees)"))?;
    let light = kit.param_f32(p("light", LIGHT, 0.1, 8.0, "The key light's strength"))?;
    let fill = kit.param_f32(p("fill", FILL, 0.0, 2.0, "The studio's even fill light"))?;
    let exposure = kit.param_f32(p("exposure", EXPOSURE, 0.05, 4.0, "The picture's exposure"))?;
    let ao = kit.param_f32(p("ao", AO, 0.0, 1.0, "How much the ambient occlusion darkens the ground round the blades and under the shrubs"))?;
    let back = kit.param_vec3(ParamDef::color("kit.proc_field.ameadow_back", BACK).describe("The studio backdrop's colour (linear, before the exposure)"))?;
    let floor = kit.param_vec3(ParamDef::color("kit.proc_field.ameadow_floor", FLOOR).describe("The studio floor's colour"))?;
    let side = kit.param_f32(p("side", l.side, 1.0, 6.0, "The patch's side (m)"))?;
    let depth = kit.param_f32(p("depth", l.depth, 0.02, 0.3, "How high the slab's top stands over the floor before its relief (m): its cut sides"))?;
    let swell = kit.param_f32(p("swell", l.swell, 0.0, 0.1, "The low swells of the whole patch (m, up and down)"))?;
    let hollow = kit.param_f32(p("hollow", l.hollow, 0.0, 0.15, "How deep the hollows lie (m): the moss grows in them"))?;
    let shrubs = kit.param_f32(p("shrubs", l.shrubs, 0.0, 5.0, "How many shrubs grow on the patch").step(1.0))?;
    let moss = kit.param_f32(p("moss", l.moss, 0.0, 9.0, "How many hollows carry a group of moss cushions").step(1.0))?;
    let stones = kit.param_f32(p("stones", l.stones, 0.0, 5.0, "How many stones lie in the patch").step(1.0))?;
    let flowers = kit.param_f32(p("flowers", l.flowers, 0.0, 1.0, "How many flowers bloom in it (1: every clump in full)"))?;
    let (layers, density) = if cfg!(feature = "ameadow-gothic") { (2.0, 0.85) } else { (4.0, 2.0) };
    let layers = kit.param_f32(p("layers", layers, 1.0, 4.0, "How many times the grass is laid over the patch (each its own blades): the sward's thickness").step(1.0))?;
    let density = kit.param_f32(p("density", density, 0.1, 2.0, "Each laying's density against the grass's own"))?;
    kit.resource(MeadowScene {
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
        swell,
        hollow,
        shrubs,
        moss,
        stones,
        flowers,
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

/// Lay the meadow for `lay`: its model (the ground, stones, shrubs, moss
/// and flowers), and the grass over it, `layers` patches on the same height
/// grid at `density`.
fn lay_out(world: &mut World, lay: Lay, layers: usize, density: f32, key: &[f32; 10]) -> Option<ModelId> {
    #[cfg(feature = "ameadow-gothic")]
    let laid = evani_procedural_lib::alpine_meadow::gothic::laid(lay);
    #[cfg(not(feature = "ameadow-gothic"))]
    let laid = photoreal::laid(lay);
    let surfaced: Vec<_> = laid.parts.iter().filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice()))).collect();
    let bytes = evani_procedural::surface::glb_given(&surfaced)?;
    let name = format!("procedural/alpine-meadow-{:x}.glb", key.iter().fold(0_u32, |h, v| h.rotate_left(5) ^ v.to_bits()));
    let id = world.try_res_mut::<Models>()?.add_glb(&name, &bytes);
    if let Some(gr) = world.try_res::<Grass>() {
        let ground = photoreal::grass_ground(GRID, &laid, lay);
        gr.clear_patches();
        let h = photoreal::half(&lay);
        let n = (0..layers.clamp(1, 4)).filter(|_| gr.add_patch_on(Patch::new(Kind::Lawn, [-h, -h], [h, h]).feather(0.0).density(density), GRID, &ground).is_some()).count();
        let grown = ground.iter().filter(|y| **y > photoreal::BURY).count() as f32 / ground.len().max(1) as f32;
        let tris: u32 = laid.parts.iter().map(|p| p.mesh.triangles()).sum();
        note(&format!(
            "alpine meadow: {} shrubs, {} moss groups, {} stones, {} flowers, {tris} triangles; the short grass laid {n} times, the sward over {:.0}% of the patch",
            laid.counts[0],
            laid.counts[1],
            laid.counts[2],
            laid.counts[3],
            grown * 100.0
        ));
    }
    Some(id)
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<MeadowScene>();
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
            Lay { side: reg.f32(g.side), depth: reg.f32(g.depth), swell: reg.f32(g.swell), hollow: reg.f32(g.hollow), shrubs: reg.f32(g.shrubs), moss: reg.f32(g.moss), stones: reg.f32(g.stones), flowers: reg.f32(g.flowers) },
            reg.f32(g.layers).round().clamp(1.0, 4.0) as usize,
            reg.f32(g.density),
        )
    };
    // The short grass's photoreal recipe (the pasture), exactly as its best
    // round left it, laid at the low end of its link's scale range (a
    // mountain meadow's sward is short and fine): its blades' height and
    // width at that scale.
    if !g.recipe {
        let scale = photoreal::links().grass[0];
        let mut reg = world.res_mut::<ParamRegistry>();
        let style = if cfg!(feature = "ameadow-gothic") { evani_procedural_lib::alpine_meadow::gothic::STYLE } else { evani_procedural_lib::alpine_meadow::PHOTOREAL };
        for (name, v) in short_grass_recipe(style) {
            let v = match (name, v) {
                ("material.grass.lawn.width", ParamValue::F32(x)) if cfg!(feature = "ameadow-gothic") => ParamValue::F32(x * scale * 0.48),
                ("material.grass.lawn.height", ParamValue::F32(x)) if cfg!(feature = "ameadow-gothic") => ParamValue::F32(x * scale * 0.80),
                ("material.grass.lawn.height" | "material.grass.lawn.width", ParamValue::F32(x)) => ParamValue::F32(x * scale),
                (_, v) => v,
            };
            set(&mut reg, name, v);
        }
        drop(reg);
        g.recipe = true;
        // Nothing of the library is placed: the meadow is drawn below.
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
        if cfg!(feature = "ameadow-gothic") {
            set(&mut reg, "fx.outline.enabled", ParamValue::Bool(true));
            set(&mut reg, "fx.outline.strength", ParamValue::F32(0.82));
            set(&mut reg, "fx.outline.thickness", ParamValue::F32(1.0));
            set(&mut reg, "fx.outline.crease", ParamValue::F32(0.0));
            set(&mut reg, "fx.outline.depth_sensitivity", ParamValue::F32(1.0));
            set(&mut reg, "fx.outline.color", ParamValue::Color([0.008, 0.009, 0.014]));
        }
        // No sky: the plain grey backdrop, the floor fading into it behind
        // (a seamless sweep).
        set(&mut reg, "render.clear_color", ParamValue::Color(back));
        set(&mut reg, "kit.proc_field.sgrass_sky.on", ParamValue::Bool(false));
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(dist + 2.5));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(dist + 7.0));
        set(&mut reg, "render.camera.near", ParamValue::F32(0.05));
        set(&mut reg, "render.camera.far", ParamValue::F32(200.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(10.0));
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0001));
        set(&mut reg, "fx.shadows.normal_offset", ParamValue::F32(0.004));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(soft));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
        drop(reg);
        g.lit_for = lit;
    }
    // The meadow and its grass, laid once per placement (the model store and
    // the grass module keep them).
    let laid = [lay.side, lay.depth, lay.swell, lay.hollow, lay.shrubs, lay.moss, lay.stones, lay.flowers, layers as f32, density];
    if laid != g.laid_for {
        g.model = lay_out(world, lay, layers, density, &laid);
        g.laid_for = laid;
    }
    *world.res_mut::<MeadowScene>() = g;
    let h = photoreal::half(&lay);
    let top = lay.depth + lay.swell;
    let cam = match view as u32 {
        // The front corner: the big shrub, a stone and the cut side.
        1 => orbit(yaw + 12.0, 24.0, 2.3, [h * 0.6, top + 0.08, h * 0.62], 30.0),
        // Low across the top: the hollows' moss and the flowers.
        2 => orbit(yaw - 55.0, 13.0, 3.0, [-h * 0.25, top + 0.05, h * 0.3], 32.0),
        _ => orbit(yaw, el, dist, [AIM[0], aim, AIM[2]], fov),
    };
    if let Some(id) = g.model
        && let Some(mut models) = world.try_res_mut::<Models>()
    {
        models.draw(ModelInstance::new(id, [0.0, 0.0, 0.0]));
    }
    let stone = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // The studio floor, the meadow standing on it.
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

    /// The grass is laid on the ground's own top: every grass sample stands
    /// at or under the slab's highest ground, never floating, and where a
    /// stone or a cushion stands its blades are buried under the floor.
    #[test]
    fn alpine_meadow_grass_stands_in_the_ground() {
        let lay = Lay::default();
        let laid = photoreal::laid(lay);
        let ground = photoreal::grass_ground(GRID, &laid, lay);
        assert_eq!(ground.len(), GRID * GRID);
        let g = photoreal::Ground::new(lay);
        let h = photoreal::half(&lay);
        let mut max_top = f32::MIN;
        for j in 0..GRID {
            for i in 0..GRID {
                max_top = max_top.max(g.top(-h + 2.0 * h * i as f32 / (GRID - 1) as f32, -h + 2.0 * h * j as f32 / (GRID - 1) as f32));
            }
        }
        assert!(ground.iter().all(|y| *y <= max_top + 1e-4));
        assert!(ground.contains(&photoreal::BURY) && ground.iter().any(|y| *y > 0.0));
    }
}
