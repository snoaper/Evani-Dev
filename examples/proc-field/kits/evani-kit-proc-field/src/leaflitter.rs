// evani-block slot: pebbles 360
// evani-block feature: leaflitter
// evani-block run: all(feature = "leaflitter", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak", feature = "foam", feature = "hedgerow", feature = "scar", feature = "croad", feature = "sandbeach", feature = "dgrate", feature = "steelrail", feature = "epoles", feature = "bicycle", feature = "bollards", feature = "asphaltcracked", feature = "vines", feature = "gwall")))
// The leaf litter's scene (feature `leaflitter`, Evani.commons column 176,
// Gothic Hand-Drawn; it turns on `pebbles` and with it the floor pass).

//! The leaf litter's live scene (feature `leaflitter`, Evani.commons column
//! 176, Gothic Hand-Drawn, 2026-12-02): the procedural library's patch of
//! autumn leaf litter (`evani_procedural_lib::leaf_litter::piece`, the
//! catalogue's `ground.leaf_litter` as real leaves under the foliage recipe,
//! on a bed of soil under the ground recipe) on a plain grey studio set under
//! its reference picture's camera and light (a studio still: the whole patch
//! in frame, one corner towards the camera, seen three-quarter from a little
//! under forty degrees up through a long lens, a soft key from above on the
//! left, a cold neutral grey sweep), with the engine's ink outline on every
//! edge, so it can be tuned and shot beside the reference. Adapted from the
//! cracked asphalt's scene (src/asphaltcracked.rs, column 164), whose floor
//! pass and ink it shares; the patch is drawn as one model the scene builds
//! itself (the material has no library asset to place).
//!
//! `kit.proc_field.leaflitter_view`: 0 the reference's view, 1 a close-up of
//! the leaves in the middle of the patch, 2 low across it.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_procedural_lib::leaf_litter;
use evani_render::model::{ModelId, ModelInstance, Models};
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct LeafLitter {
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
    cool: F32Param,
    exposure: F32Param,
    wrap: F32Param,
    room: F32Param,
    shade: F32Param,
    ink: F32Param,
    line: F32Param,
    crease: F32Param,
    floor: Vec3Param,
    backdrop: Vec3Param,
    gain: F32Param,
    gloss: F32Param,
    rough: F32Param,
    curl: F32Param,
    cover: F32Param,
    pen: F32Param,
    seed: F32Param,
    /// The set-up the scene last applied (NaN: not yet).
    set_for: f32,
    /// Frames the set-up is still applied on (a tier change puts the
    /// effects back to the tier's own list, the ink outline off).
    again: u32,
    /// The patch's model once built, what it was built for and how many
    /// have been built.
    model: Option<ModelId>,
    built_for: f32,
    built: u32,
}

/// The floor's colour by default (drawn at twice it) and the backdrop
/// behind its far edge: the reference's cold neutral grey.
const FLOOR: [f32; 3] = [0.158, 0.173, 0.218];
const BACKDROP: [f32; 3] = [0.28, 0.306, 0.388];
/// The reference view, solved from the patch's corners in its picture:
/// heading (degrees from +z towards +x), elevation (degrees), distance (m),
/// vertical field of view (degrees: a long lens) and the point the camera
/// looks at (m).
const YAW: f32 = 45.0;
const EL: f32 = 36.0;
const DIST: f32 = 3.8;
const FOV: f32 = 13.36;
const AIM: [f32; 3] = [0.0, 0.0, 0.0];
/// The key light's heading off the camera's (degrees; positive from the
/// right) and elevation, its size (degrees) and strength, and the fill.
const SUN: f32 = -105.0;
const SUN_EL: f32 = 52.0;
const SOFT: f32 = 6.0;
const LIGHT: f32 = 1.9;
const FILL: f32 = 0.7;
/// How cool the fill is (0: neutral).
const COOL: f32 = 0.12;
const EXPOSURE: f32 = 0.6;
const WRAP: f32 = 0.2;
/// The room's own light on the patch (the image-based fill).
const ROOM: f32 = 0.35;
/// How dark the shadows under and between the leaves are.
const SHADE: f32 = 0.42;
/// The ink outline: how dark, how wide (px) and how readily a crease is
/// drawn.
const INK: f32 = 1.0;
const LINE: f32 = 1.4;
const CREASE: f32 = 1.4;

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let f = |name: &str, v: f32, lo: f32, hi: f32, what: &str| {
        ParamDef::f32(name, v).range(lo, hi).describe(what)
    };
    let look = leaf_litter::Look::DEFAULT;
    let view = kit.param_f32(
        f("kit.proc_field.leaflitter_view", 0.0, 0.0, 2.0, "0 the leaf litter's reference view, 1 a close-up of the leaves in the middle of the patch, 2 low across it").step(1.0),
    )?;
    let yaw = kit.param_f32(f(
        "kit.proc_field.leaflitter_yaw",
        YAW,
        -180.0,
        180.0,
        "The camera's heading round its aim (degrees from +z towards +x)",
    ))?;
    let el = kit.param_f32(f(
        "kit.proc_field.leaflitter_el",
        EL,
        0.0,
        85.0,
        "The reference view's elevation (degrees above the floor)",
    ))?;
    let dist = kit.param_f32(f(
        "kit.proc_field.leaflitter_dist",
        DIST,
        0.3,
        14.0,
        "The reference view's distance from its aim (m)",
    ))?;
    let fov = kit.param_f32(f(
        "kit.proc_field.leaflitter_fov",
        FOV,
        4.0,
        60.0,
        "The reference view's vertical field of view (degrees)",
    ))?;
    let aim = kit.param_vec3(
        ParamDef::vec3("kit.proc_field.leaflitter_aim", AIM)
            .describe("The point the reference view looks at (m)"),
    )?;
    let sun = kit.param_f32(f(
        "kit.proc_field.leaflitter_sun",
        SUN,
        -180.0,
        180.0,
        "The key light's heading off the camera's (degrees; positive from the right)",
    ))?;
    let sun_el = kit.param_f32(f(
        "kit.proc_field.leaflitter_sun_el",
        SUN_EL,
        10.0,
        85.0,
        "The key light's elevation (degrees)",
    ))?;
    let soft = kit.param_f32(f(
        "kit.proc_field.leaflitter_soft",
        SOFT,
        1.0,
        20.0,
        "The key light's size: how soft the leaves' shadows are (degrees)",
    ))?;
    let light = kit.param_f32(f(
        "kit.proc_field.leaflitter_light",
        LIGHT,
        0.0,
        8.0,
        "The key light's strength",
    ))?;
    let fill = kit.param_f32(f(
        "kit.proc_field.leaflitter_fill",
        FILL,
        0.0,
        3.0,
        "The studio's even fill light",
    ))?;
    let cool = kit.param_f32(f(
        "kit.proc_field.leaflitter_cool",
        COOL,
        0.0,
        1.0,
        "How cool the fill light is (0: neutral)",
    ))?;
    let exposure = kit.param_f32(f(
        "kit.proc_field.leaflitter_exposure",
        EXPOSURE,
        0.05,
        4.0,
        "The camera's exposure",
    ))?;
    let wrap = kit.param_f32(f(
        "kit.proc_field.leaflitter_wrap",
        WRAP,
        0.0,
        1.0,
        "How far the key light wraps round into the shade (the look's wrap)",
    ))?;
    let room = kit.param_f32(f(
        "kit.proc_field.leaflitter_room",
        ROOM,
        0.0,
        2.0,
        "The room's own light on the patch (the image-based fill)",
    ))?;
    let shade = kit.param_f32(f(
        "kit.proc_field.leaflitter_shade",
        SHADE,
        0.0,
        1.0,
        "How dark the shadows under and between the leaves are",
    ))?;
    let ink = kit.param_f32(f(
        "kit.proc_field.leaflitter_ink",
        INK,
        0.0,
        1.0,
        "How dark the ink outlines are",
    ))?;
    let line = kit.param_f32(f(
        "kit.proc_field.leaflitter_line",
        LINE,
        0.0,
        4.0,
        "The ink outline's width (px)",
    ))?;
    let crease = kit.param_f32(f(
        "kit.proc_field.leaflitter_crease",
        CREASE,
        0.0,
        3.0,
        "How readily the ink draws a crease between two faces",
    ))?;
    let floor = kit.param_vec3(
        ParamDef::color("kit.proc_field.leaflitter_floor", FLOOR)
            .describe("The studio floor's colour under the patch"),
    )?;
    let backdrop = kit.param_vec3(
        ParamDef::color("kit.proc_field.leaflitter_backdrop", BACKDROP)
            .describe("The studio backdrop's colour behind the floor"),
    )?;
    let gain = kit.param_f32(f(
        "kit.proc_field.leaflitter_gain",
        look.gain,
        0.2,
        3.0,
        "A multiplier on every tone of the litter",
    ))?;
    let gloss = kit.param_f32(f(
        "kit.proc_field.leaflitter_gloss",
        look.gloss,
        0.0,
        1.0,
        "How glossy the leaves and grass are (0: dry and matt)",
    ))?;
    let rough = kit.param_f32(f(
        "kit.proc_field.leaflitter_rough",
        look.rough,
        0.05,
        1.0,
        "The soil's, pebbles' and twigs' roughness",
    ))?;
    let curl = kit.param_f32(f(
        "kit.proc_field.leaflitter_curl",
        look.curl,
        0.0,
        2.0,
        "How far the leaves' lobes curl up",
    ))?;
    let cover = kit.param_f32(f(
        "kit.proc_field.leaflitter_cover",
        look.cover,
        0.0,
        1.5,
        "How many leaves lie on the bed",
    ))?;
    let pen = kit.param_f32(f(
        "kit.proc_field.leaflitter_pen",
        look.pen,
        0.0,
        1.5,
        "How much pen work (veinlets, hatching and specks) is drawn",
    ))?;
    let seed = kit.param_f32(
        f(
            "kit.proc_field.leaflitter_seed",
            leaf_litter::SEED as f32,
            0.0,
            9999.0,
            "The patch's seed",
        )
        .step(1.0),
    )?;
    kit.resource(LeafLitter {
        view,
        yaw,
        el,
        dist,
        fov,
        aim,
        sun,
        sun_el,
        soft,
        light,
        fill,
        cool,
        exposure,
        wrap,
        room,
        shade,
        ink,
        line,
        crease,
        floor,
        backdrop,
        gain,
        gloss,
        rough,
        curl,
        cover,
        pen,
        seed,
        set_for: f32::NAN,
        again: 0,
        model: None,
        built_for: f32::NAN,
        built: 0,
    });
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
        eye: [
            target[0] + dist * e.cos() * y.sin(),
            target[1] + dist * e.sin(),
            target[2] + dist * e.cos() * y.cos(),
        ],
        target,
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov,
    }
}

/// The patch's model: built from the library for the seed and the look and
/// handed to the models (again when either changes).
fn model(world: &mut World, seed: f32, look: &leaf_litter::Look) -> Option<ModelId> {
    let mut g = *world.res::<LeafLitter>();
    let key = seed
        + look.gain * 3.1
        + look.gloss * 7.3
        + look.rough * 11.9
        + look.curl * 17.3
        + look.cover * 23.9
        + look.pen * 29.3;
    if g.model.is_none() || g.built_for != key {
        let parts = leaf_litter::piece_with(seed as u32, 1.0, look);
        let surfaced: Vec<_> = parts
            .iter()
            .filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice())))
            .collect();
        let bytes = evani_procedural::surface::glb_given(&surfaced)?;
        let mut models = world.try_res_mut::<Models>()?;
        g.model = Some(models.add_glb(&format!("procedural/leaf-litter-{}.glb", g.built), &bytes));
        drop(models);
        g.built_for = key;
        g.built += 1;
        *world.res_mut::<LeafLitter>() = g;
    }
    g.model
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<LeafLitter>();
    let (k, aim, floor, backdrop, look, seed) = {
        let reg = world.res::<ParamRegistry>();
        (
            [
                reg.f32(g.view).round().clamp(0.0, 2.0),
                reg.f32(g.yaw),
                reg.f32(g.el),
                reg.f32(g.dist),
                reg.f32(g.fov),
                reg.f32(g.sun),
                reg.f32(g.sun_el),
                reg.f32(g.soft),
                reg.f32(g.light),
                reg.f32(g.fill),
                reg.f32(g.cool),
                reg.f32(g.exposure),
                reg.f32(g.wrap),
                reg.f32(g.room),
                reg.f32(g.shade),
                reg.f32(g.ink),
                reg.f32(g.line),
                reg.f32(g.crease),
            ],
            reg.vec3(g.aim),
            reg.vec3(g.floor),
            reg.vec3(g.backdrop),
            leaf_litter::Look {
                gain: reg.f32(g.gain),
                gloss: reg.f32(g.gloss),
                rough: reg.f32(g.rough),
                curl: reg.f32(g.curl),
                cover: reg.f32(g.cover),
                pen: reg.f32(g.pen),
            },
            reg.f32(g.seed).round(),
        )
    };
    let [
        view,
        yaw,
        el,
        dist,
        fov,
        sun,
        sun_el,
        soft,
        light,
        fill,
        cool,
        exposure,
        wrap,
        room,
        shade,
        ink,
        line,
        crease,
    ] = k;
    let cam = match view as u32 {
        1 => orbit(yaw + 8.0, 44.0, 2.4, [0.05, 0.03, 0.08], 13.0),
        2 => orbit(yaw - 40.0, 13.0, 3.2, [0.0, 0.07, 0.0], 13.0),
        _ => orbit(yaw, el, dist, aim, fov),
    };
    // Set up again whenever the view, a light knob or the backdrop changes.
    let key = k
        .iter()
        .enumerate()
        .fold(0.0f32, |a, (i, v)| a + v * (1.0 + i as f32 * 0.37))
        + backdrop[0] * 17.0
        + backdrop[1] * 19.0
        + backdrop[2] * 23.0;
    // A tier change puts the effects back to the tier's own list (the ink off).
    let key = key
        + world
            .try_res::<Tiers>()
            .map_or(0.0, |t| t.active_index() as f32 * 13.7);
    if key != g.set_for {
        g.again = 4;
    }
    if g.again > 0 {
        g.again -= 1;
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key from above on the left, a broad cool fill.
        let (e, az) = (sun_el.to_radians(), (yaw + sun).to_radians());
        set(
            &mut reg,
            "render.light.direction",
            ParamValue::Vec3([e.cos() * az.sin(), e.sin(), e.cos() * az.cos()]),
        );
        set(
            &mut reg,
            "render.light.color",
            ParamValue::Color([1.0, 1.0, 1.0]),
        );
        set(&mut reg, "render.light.intensity", ParamValue::F32(light));
        set(
            &mut reg,
            "render.ambient",
            ParamValue::Color([fill * (1.0 - 0.1 * cool), fill, fill * (1.0 + 0.16 * cool)]),
        );
        // The gaps between and under the leaves darken.
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.45));
        set(&mut reg, "render.ao.radius", ParamValue::F32(0.03));
        set(
            &mut reg,
            "render.sky.horizon",
            ParamValue::Color([0.8, 0.8, 0.8]),
        );
        set(
            &mut reg,
            "render.sky.ground",
            ParamValue::Color([0.45, 0.45, 0.45]),
        );
        set(
            &mut reg,
            "render.shadow_tint_strength",
            ParamValue::F32(0.0),
        );
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.22));
        set(&mut reg, "look.stylizedpbr.spec", ParamValue::F32(0.1));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(room));
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.0));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.saturation", ParamValue::F32(1.0));
        set(&mut reg, "render.clear_color", ParamValue::Color(backdrop));
        // The seamless sweep: the floor fades into the backdrop behind.
        set(
            &mut reg,
            "look.stylizedpbr.haze_near",
            ParamValue::F32(dist + 0.9),
        );
        set(
            &mut reg,
            "look.stylizedpbr.haze_far",
            ParamValue::F32(dist + 3.2),
        );
        // The reference's backdrop darkens a little to its corners.
        set(&mut reg, "fx.vignette.intensity", ParamValue::F32(0.05));
        set(&mut reg, "fx.vignette.radius", ParamValue::F32(0.7));
        set(&mut reg, "fx.vignette.softness", ParamValue::F32(0.9));
        set(&mut reg, "fx.vignette.roundness", ParamValue::F32(0.6));
        // A small shadow box: the patch is a metre across.
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(dist + 1.4));
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0002));
        set(
            &mut reg,
            "fx.shadows.normal_offset",
            ParamValue::F32(0.0015),
        );
        set(&mut reg, "fx.shadows.strength", ParamValue::F32(shade));
        set(
            &mut reg,
            "look.stylizedpbr.pcss_light_deg",
            ParamValue::F32(soft),
        );
        set(
            &mut reg,
            "look.stylizedpbr.pcss_search",
            ParamValue::F32(24.0),
        );
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(wrap));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        // The ink: drawn lines on every edge the depth shows.
        set(&mut reg, "fx.outline.enabled", ParamValue::Bool(ink > 0.0));
        set(&mut reg, "fx.outline.thickness", ParamValue::F32(line));
        set(&mut reg, "fx.outline.strength", ParamValue::F32(ink));
        set(&mut reg, "fx.outline.crease", ParamValue::F32(crease));
        set(
            &mut reg,
            "fx.outline.depth_sensitivity",
            ParamValue::F32(8.0),
        );
        set(
            &mut reg,
            "fx.outline.color",
            ParamValue::Color([0.012, 0.013, 0.02]),
        );
        set(
            &mut reg,
            "kit.proc_field.facet_floor.on",
            ParamValue::Bool(true),
        );
        set(
            &mut reg,
            "kit.proc_field.facet_floor.broad",
            ParamValue::F32(0.0),
        );
        set(
            &mut reg,
            "kit.proc_field.facet_floor.fine",
            ParamValue::F32(0.03),
        );
        set(
            &mut reg,
            "kit.proc_field.facet_floor.contact",
            ParamValue::F32(0.0),
        );
        set(
            &mut reg,
            "kit.proc_field.facet_floor.far",
            ParamValue::F32(0.0),
        );
        drop(reg);
        // Nothing of the library is placed: the patch is drawn below.
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        *world.res_mut::<LeafLitter>() = g;
    }
    if let Some(id) = model(world, seed, &look)
        && let Some(mut models) = world.try_res_mut::<Models>()
    {
        models.draw(ModelInstance::new(id, [0.0, 0.0, 0.0]));
    }
    let stone = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, 0.0, 0.0]);
    f.scale = [400.0, 1.0, 400.0];
    f.material = stone;
    f.color = [floor[0] * 2.0, floor[1] * 2.0, floor[2] * 2.0, 1.0];
    rw.draw_mesh(f);
}
