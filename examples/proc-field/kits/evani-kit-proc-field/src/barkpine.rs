// evani-block slot: pebbles 100
// evani-block feature: barkpine
// evani-block run: all(feature = "barkpine", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine")))
// The pine bark's scene (feature `barkpine`, Evani.commons column 96; it
// turns on `pebbles` and with it the floor pass).

//! The pine bark's live scene (feature `barkpine`, Evani.commons column 96,
//! 2026-11-24): the procedural library's slab of pine bark
//! (`evani_procedural_lib::pine_bark::piece`, the catalogue's `bark.pine` as
//! real geometry under the bark recipe) in the engine's realism studio under
//! its reference picture's camera and light (a studio still: a broken slab
//! of plated pine bark arching over the floor, its low end near on the left,
//! its curled end away on the right, seen three-quarter from a little above
//! through a long lens, a soft key light from the front left, a neutral
//! grey sweep), so it can be tuned and shot beside the reference.
//! Adapted from the dark loam's and the fresh powder's scenes (src/loam.rs,
//! src/snowpowder.rs), whose floor pass it shares; the slab is drawn as one
//! model the scene builds itself (the material has no library asset to
//! place).
//!
//! `kit.proc_field.barkpine_view`: 0 the reference's view, 1 a close-up of
//! the plates on the slab's back, 2 low along the floor into the arch.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_procedural_lib::pine_bark;
use evani_render::model::{ModelId, ModelInstance, Models};
use evani_render::{MeshId, MeshInstance, RenderWorld};

/// Floor contact points kept for the soft contact shadow.
const CONTACTS: usize = 16;

#[derive(Debug, Clone, Copy)]
pub struct BarkPine {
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
    light: F32Param,
    fill: F32Param,
    exposure: F32Param,
    wrap: F32Param,
    contact: F32Param,
    seed: F32Param,
    floor: Vec3Param,
    backdrop: Vec3Param,
    /// The view the scene was last set up for (NaN: not yet).
    set_for: f32,
    /// The slab's model once built, the seed it was built for, and where it
    /// touches the floor (x, z in the model's own frame).
    model: Option<ModelId>,
    built_for: f32,
    contacts: [[f32; 2]; CONTACTS],
    contact_count: usize,
}

/// The floor's colour by default (drawn at twice it): the reference's
/// neutral mid grey (about 131, 127, 126 as drawn under the warm key),
/// lighter towards the camera than the backdrop.
const FLOOR: [f32; 3] = [0.276, 0.273, 0.305];
/// The backdrop's colour (linear, before the exposure): the reference's
/// neutral grey (about 116, 112, 111 as drawn).
const BACKDROP: [f32; 3] = [0.543, 0.519, 0.53];
/// The reference view: heading (degrees from +z towards +x: the camera
/// stands front left of the slab), the slab's turn (degrees), aim (m along
/// x and up), elevation (degrees), distance (m), vertical field of view
/// (degrees: a long lens).
const YAW: f32 = -30.0;
const TURN: f32 = 0.0;
const AIM: f32 = 0.1;
const AIM_X: f32 = 0.0;
const EL: f32 = 20.0;
const DIST: f32 = 1.78;
const FOV: f32 = 15.0;
/// The key light's heading off the camera's (degrees; negative from the
/// left) and elevation, its size (degrees) and strength, the fill, the
/// exposure and the look's wrap.
const SUN: f32 = -45.0;
const SUN_EL: f32 = 52.0;
const SOFT: f32 = 12.0;
const LIGHT: f32 = 3.6;
const FILL: f32 = 0.55;
const EXPOSURE: f32 = 0.32;
const WRAP: f32 = 0.35;
const CONTACT: f32 = 0.35;

const GOTHIC: bool = cfg!(feature = "barkpineg");

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let f = |name: &str, v: f32, lo: f32, hi: f32, what: &str| {
        ParamDef::f32(name, v).range(lo, hi).describe(what)
    };
    let view = kit.param_f32(
        f("kit.proc_field.barkpine_view", 0.0, 0.0, 2.0, "0 the pine bark's reference view, 1 a close-up of the plates on its back, 2 low along the floor into the arch").step(1.0),
    )?;
    let yaw = kit.param_f32(f(
        "kit.proc_field.barkpine_yaw",
        if GOTHIC { 28.0 } else { YAW },
        -180.0,
        180.0,
        "The camera's heading round the slab (degrees from +z towards +x)",
    ))?;
    let turn = kit.param_f32(f(
        "kit.proc_field.barkpine_turn",
        TURN,
        -180.0,
        180.0,
        "The slab's turn on the floor (degrees)",
    ))?;
    let aim = kit.param_f32(f(
        "kit.proc_field.barkpine_aim",
        if GOTHIC { 0.56 } else { AIM },
        -0.2,
        if GOTHIC { 1.2 } else { 0.5 },
        "The reference view's aim: the height the camera looks at (m)",
    ))?;
    let aim_x = kit.param_f32(f(
        "kit.proc_field.barkpine_aim_x",
        if GOTHIC { 0.13 } else { AIM_X },
        -0.5,
        0.5,
        "The reference view's aim along the slab (m)",
    ))?;
    let el = kit.param_f32(f(
        "kit.proc_field.barkpine_el",
        if GOTHIC { 8.0 } else { EL },
        0.0,
        85.0,
        "The reference view's elevation (degrees above the floor)",
    ))?;
    let dist = kit.param_f32(f(
        "kit.proc_field.barkpine_dist",
        if GOTHIC { 2.67 } else { DIST },
        0.3,
        12.0,
        "The reference view's distance from its aim (m)",
    ))?;
    let fov = kit.param_f32(f(
        "kit.proc_field.barkpine_fov",
        if GOTHIC { 26.0 } else { FOV },
        4.0,
        60.0,
        "The reference view's vertical field of view (degrees)",
    ))?;
    let sun = kit.param_f32(f(
        "kit.proc_field.barkpine_sun",
        if GOTHIC { -40.0 } else { SUN },
        -180.0,
        180.0,
        "The key light's heading off the camera's (degrees; negative from the left)",
    ))?;
    let sun_el = kit.param_f32(f(
        "kit.proc_field.barkpine_sun_el",
        if GOTHIC { 73.0 } else { SUN_EL },
        10.0,
        85.0,
        "The key light's elevation (degrees)",
    ))?;
    let soft = kit.param_f32(f(
        "kit.proc_field.barkpine_soft",
        if GOTHIC { 18.0 } else { SOFT },
        1.0,
        20.0,
        "The key light's size: how soft the slab's shadow is (degrees)",
    ))?;
    let light = kit.param_f32(f(
        "kit.proc_field.barkpine_light",
        LIGHT,
        0.2,
        8.0,
        "The key light's strength",
    ))?;
    let fill = kit.param_f32(f(
        "kit.proc_field.barkpine_fill",
        if GOTHIC { 0.66 } else { FILL },
        0.0,
        2.0,
        "The studio's even fill light",
    ))?;
    let exposure = kit.param_f32(f(
        "kit.proc_field.barkpine_exposure",
        EXPOSURE,
        0.05,
        4.0,
        "The camera's exposure",
    ))?;
    let wrap = kit.param_f32(f(
        "kit.proc_field.barkpine_wrap",
        if GOTHIC { 0.23 } else { WRAP },
        0.0,
        1.0,
        "How far the key light wraps round into the shade (the look's wrap)",
    ))?;
    let contact = kit.param_f32(f(
        "kit.proc_field.barkpine_contact",
        CONTACT,
        0.0,
        1.0,
        "How dark the floor is right where the slab touches it (soft contact; 0: none)",
    ))?;
    let seed = kit.param_f32(
        f(
            "kit.proc_field.barkpine_seed",
            if GOTHIC {
                pine_bark::gothic::SEED as f32
            } else {
                pine_bark::SEED as f32
            },
            0.0,
            9999.0,
            "The slab's seed",
        )
        .step(1.0),
    )?;
    let floor = kit.param_vec3(
        ParamDef::color(
            "kit.proc_field.barkpine_floor",
            if GOTHIC { [0.265, 0.282, 0.325] } else { FLOOR },
        )
        .describe("The studio floor's colour under the slab"),
    )?;
    let backdrop = kit.param_vec3(
        ParamDef::color(
            "kit.proc_field.barkpine_backdrop",
            if GOTHIC { [0.598, 0.612, 0.685] } else { BACKDROP },
        )
        .describe("The studio backdrop's colour behind the floor"),
    )?;
    kit.resource(BarkPine {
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
        light,
        fill,
        exposure,
        wrap,
        contact,
        seed,
        floor,
        backdrop,
        set_for: f32::NAN,
        model: None,
        built_for: f32::NAN,
        contacts: [[0.0; 2]; CONTACTS],
        contact_count: 0,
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

/// The slab's model: built from the library for the seed and handed to the
/// models (again when the seed changes), with the points where it touches
/// the floor.
fn model(world: &mut World, seed: f32) -> Option<ModelId> {
    let mut g = *world.res::<BarkPine>();
    if g.model.is_none() || g.built_for != seed {
        let parts = if GOTHIC {
            pine_bark::gothic::piece(seed as u32)
        } else {
            pine_bark::piece(seed as u32, 1.0)
        };
        let mut touch: Vec<[f32; 2]> = parts
            .iter()
            .flat_map(|p| p.mesh.vertices.iter())
            .filter(|v| v[1] < 0.003)
            .map(|v| [v[0], v[2]])
            .collect();
        touch.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let n = touch.len().min(CONTACTS);
        for (k, c) in g.contacts.iter_mut().take(n).enumerate() {
            *c = touch[k * touch.len() / n];
        }
        g.contact_count = n;
        let surfaced: Vec<_> = parts
            .iter()
            .filter_map(|p| p.surface.as_ref().map(|s| (&p.mesh, s, p.uvs.as_slice())))
            .collect();
        let bytes = evani_procedural::surface::glb_given(&surfaced)?;
        let mut models = world.try_res_mut::<Models>()?;
        g.model =
            Some(models.add_glb(&format!("procedural/bark-pine-{}.glb", seed as u32), &bytes));
        drop(models);
        g.built_for = seed;
        *world.res_mut::<BarkPine>() = g;
    }
    g.model
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<BarkPine>();
    let (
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
        light,
        fill,
        exposure,
        wrap,
        seed,
        backdrop,
    ) = {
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
            reg.f32(g.seed).round(),
            reg.vec3(g.backdrop),
        )
    };
    let cam = match view as u32 {
        1 if GOTHIC => orbit(yaw + 15.0, 14.0, 0.94, [0.19, 0.64, 0.05], 32.0),
        2 if GOTHIC => orbit(yaw + 37.0, 15.0, 1.4, [0.23, 0.59, 0.0], 35.0),
        1 => orbit(yaw + 10.0, 38.0, 0.6, [-0.08, 0.14, 0.02], 16.0),
        2 => orbit(yaw - 10.0, 6.0, 1.3, [0.1, 0.06, 0.0], 18.0),
        _ => orbit(yaw, el, dist, [aim_x, aim, 0.0], fov),
    };
    let key = view * 1000.0
        + sun
        + sun_el * 0.0031
        + soft * 0.37
        + light * 7.7
        + fill * 3.3
        + dist * 0.001
        + yaw * 0.013
        + exposure * 11.3
        + wrap * 5.1
        + backdrop[0] * 17.0
        + backdrop[1] * 19.0
        + backdrop[2] * 23.0;
    if key != g.set_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key from the camera's front left, a broad neutral fill.
        let (e, az) = (sun_el.to_radians(), (yaw + sun).to_radians());
        set(
            &mut reg,
            "render.light.direction",
            ParamValue::Vec3([e.cos() * az.sin(), e.sin(), e.cos() * az.cos()]),
        );
        set(
            &mut reg,
            "render.light.color",
            ParamValue::Color(if GOTHIC {
                [0.98, 0.99, 1.0]
            } else {
                [1.0, 0.98, 0.95]
            }),
        );
        set(&mut reg, "render.light.intensity", ParamValue::F32(light));
        set(
            &mut reg,
            "render.ambient",
            ParamValue::Color([fill * 0.96, fill, fill * 1.06]),
        );
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.8));
        set(
            &mut reg,
            "render.sky.horizon",
            ParamValue::Color([0.8, 0.8, 0.8]),
        );
        set(
            &mut reg,
            "render.sky.ground",
            ParamValue::Color([0.3, 0.3, 0.3]),
        );
        set(
            &mut reg,
            "render.shadow_tint_strength",
            ParamValue::F32(0.0),
        );
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.04));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.3));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.6));
        // Dry bark mirrors nothing of the room.
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.0));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.clear_color", ParamValue::Color(backdrop));
        // The seamless sweep: the floor fades into the backdrop behind.
        set(
            &mut reg,
            "look.stylizedpbr.haze_near",
            ParamValue::F32(dist + 0.5),
        );
        set(
            &mut reg,
            "look.stylizedpbr.haze_far",
            ParamValue::F32(dist + 2.5),
        );
        // The reference's backdrop darkens a little to its corners.
        set(&mut reg, "fx.vignette.intensity", ParamValue::F32(0.08));
        set(&mut reg, "fx.vignette.radius", ParamValue::F32(0.62));
        set(&mut reg, "fx.vignette.softness", ParamValue::F32(0.9));
        set(&mut reg, "fx.vignette.roundness", ParamValue::F32(0.6));
        // A small shadow box: the slab is under a metre long.
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(3.0));
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0001));
        set(&mut reg, "fx.shadows.normal_offset", ParamValue::F32(0.003));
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
            ParamValue::F32(0.04),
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
        // Nothing of the library is placed: the slab is drawn below.
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        *world.res_mut::<BarkPine>() = g;
    }
    if let Some(id) = model(world, seed)
        && let Some(mut models) = world.try_res_mut::<Models>()
    {
        let q = evani_render::math::quat_axis_angle([0.0, 1.0, 0.0], turn.to_radians());
        models.draw(ModelInstance::new(id, [0.0, 0.0, 0.0]).rotation(q));
    }
    let g = *world.res::<BarkPine>();
    let (rgb, contact) = {
        let reg = world.res::<ParamRegistry>();
        (reg.vec3(g.floor), reg.f32(g.contact))
    };
    let floor = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, 0.0, 0.0]);
    f.scale = [400.0, 1.0, 400.0];
    f.material = floor;
    f.color = [rgb[0] * 2.0, rgb[1] * 2.0, rgb[2] * 2.0, 1.0];
    rw.draw_mesh(f);
    if contact > 0.0 {
        // Soft contact where the slab's ends and edges rest on the floor.
        rw.blob_strength = contact;
        let (c, s) = (turn.to_radians().cos(), turn.to_radians().sin());
        for p in g.contacts.iter().take(g.contact_count) {
            rw.draw_blob([p[0] * c + p[1] * s, -0.02, -p[0] * s + p[1] * c], 0.035);
        }
    }
}
