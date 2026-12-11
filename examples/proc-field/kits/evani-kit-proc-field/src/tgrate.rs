// evani-block slot: pebbles 16800
// evani-block feature: tgrate
//! The tree grate's live scene (feature `tgrate`, Evani.commons column 168,
//! Gothic Hand-Drawn, 2026-12-03): the procedural library's tree grate
//! (`city-tree-grates`: a square cast-iron rose of twelve cusped petals
//! round a riveted collar, in a surround of dressed stone over dark soil)
//! on a plain grey studio set under its reference picture's camera and
//! light (a studio still: the whole piece in frame, seen corner on from
//! three-quarters above through a long lens, a soft key from the left and
//! behind that throws its shadow to the right, an even cold grey sweep),
//! with the engine's ink outline on every edge. Adapted from the drainage
//! grate's scene (src/dgrate.rs, column 167), whose light, ink and floor it
//! shares.
//!
//! `kit.proc_field.tgrate_view`: 0 the reference's view, 1 a close-up of
//! the near corner (a cartouche, its finial and the petals either side),
//! 2 low along the near left side.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::ProcScene;
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct Tgrate {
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
    exposure: F32Param,
    shade: F32Param,
    ink: F32Param,
    line: F32Param,
    crease: F32Param,
    floor: Vec3Param,
    backdrop: Vec3Param,
    /// The set-up the scene last applied (NaN: not yet).
    set_for: f32,
    /// Frames the set-up is still applied on (a tier change puts the
    /// effects back to the tier's own list, the ink outline off).
    again: u32,
}

/// The floor's colour by default (drawn at twice it) and the backdrop
/// behind its far edge: the reference's even, cold grey.
const FLOOR: [f32; 3] = [0.1165, 0.1275, 0.165];
const BACKDROP: [f32; 3] = [0.233, 0.255, 0.33];
/// The reference view, solved from the surround's four corners in the
/// picture: heading (degrees from +z towards +x: corner on), elevation
/// (degrees), distance (m), vertical field of view (degrees: a long lens)
/// and the point the camera looks at (m).
const YAW: f32 = 45.0;
const EL: f32 = 44.57;
const DIST: f32 = 5.01;
const FOV: f32 = 16.74;
const AIM: [f32; 3] = [-0.0877, -0.1621, -0.0877];

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let f = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(name, v).range(lo, hi).describe(what);
    let view = kit.param_f32(f("kit.proc_field.tgrate_view", 0.0, 0.0, 2.0, "0 the tree grate's reference view, 1 a close-up of the near corner's cartouche and petals, 2 low along the near left side").step(1.0))?;
    let scene = Tgrate {
        view,
        yaw: kit.param_f32(f("kit.proc_field.tgrate_yaw", YAW, -180.0, 180.0, "The camera's heading round its aim (degrees from +z towards +x)"))?,
        el: kit.param_f32(f("kit.proc_field.tgrate_el", EL, 0.0, 89.0, "The reference view's elevation (degrees above the floor)"))?,
        dist: kit.param_f32(f("kit.proc_field.tgrate_dist", DIST, 0.3, 30.0, "The reference view's distance from its aim (m)"))?,
        fov: kit.param_f32(f("kit.proc_field.tgrate_fov", FOV, 4.0, 60.0, "The reference view's vertical field of view (degrees)"))?,
        aim: kit.param_vec3(ParamDef::vec3("kit.proc_field.tgrate_aim", AIM).describe("The point the reference view looks at (m)"))?,
        sun: kit.param_f32(f("kit.proc_field.tgrate_sun", -135.0, -180.0, 180.0, "The key light's heading off the camera's (degrees; negative from the left)"))?,
        sun_el: kit.param_f32(f("kit.proc_field.tgrate_sun_el", 48.0, 10.0, 85.0, "The key light's elevation (degrees)"))?,
        soft: kit.param_f32(f("kit.proc_field.tgrate_soft", 7.0, 1.0, 20.0, "The key light's size: how soft the shadows are (degrees)"))?,
        light: kit.param_f32(f("kit.proc_field.tgrate_light", 2.0, 0.0, 8.0, "The key light's strength"))?,
        fill: kit.param_f32(f("kit.proc_field.tgrate_fill", 0.62, 0.0, 3.0, "The studio's even, cool fill light"))?,
        exposure: kit.param_f32(f("kit.proc_field.tgrate_exposure", 0.6, 0.05, 4.0, "The camera's exposure"))?,
        shade: kit.param_f32(f("kit.proc_field.tgrate_shade", 0.72, 0.0, 1.0, "How dark the shadows are"))?,
        ink: kit.param_f32(f("kit.proc_field.tgrate_ink", 1.0, 0.0, 1.0, "How dark the ink outlines are"))?,
        line: kit.param_f32(f("kit.proc_field.tgrate_line", 2.4, 0.0, 4.0, "The ink outline's width (px)"))?,
        crease: kit.param_f32(f("kit.proc_field.tgrate_crease", 2.0, 0.0, 3.0, "How readily the ink draws a crease between two faces"))?,
        floor: kit.param_vec3(ParamDef::color("kit.proc_field.tgrate_floor", FLOOR).describe("The studio floor's colour under the grate"))?,
        backdrop: kit.param_vec3(ParamDef::color("kit.proc_field.tgrate_backdrop", BACKDROP).describe("The studio backdrop's colour behind the floor"))?,
        set_for: f32::NAN,
        again: 0,
    };
    kit.resource(scene);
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

pub fn draw(world: &mut World) {
    let mut g = *world.res::<Tgrate>();
    let (k, aim, floor, backdrop) = {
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
                reg.f32(g.exposure),
                reg.f32(g.shade),
                reg.f32(g.ink),
                reg.f32(g.line),
                reg.f32(g.crease),
            ],
            reg.vec3(g.aim),
            reg.vec3(g.floor),
            reg.vec3(g.backdrop),
        )
    };
    let [view, yaw, el, dist, fov, sun, sun_el, soft, light, fill, exposure, shade, ink, line, crease] = k;
    let cam = match view as u32 {
        1 => orbit(yaw, 50.0, 2.9, [0.27, 0.09, 0.27], 13.0),
        2 => orbit(yaw - 52.0, 14.0, 3.2, [0.05, 0.07, 0.3], 15.0),
        _ => orbit(yaw, el, dist, aim, fov),
    };
    // Set up again whenever the view, a light knob or the backdrop changes.
    let key = k.iter().enumerate().fold(0.0f32, |a, (i, v)| a + v * (1.0 + i as f32 * 0.37)) + backdrop[0] * 17.0 + backdrop[1] * 19.0 + backdrop[2] * 23.0;
    // A tier change puts the effects back to the tier's own list (the ink off).
    let key = key + world.try_res::<Tiers>().map_or(0.0, |t| t.active_index() as f32 * 13.7);
    if key != g.set_for {
        g.again = 4;
    }
    if g.again > 0 {
        g.again -= 1;
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key from the left and behind, a broad cool fill.
        let (e, az) = (sun_el.to_radians(), (yaw + sun).to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), e.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 1.0, 1.0]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(light));
        set(&mut reg, "render.ambient", ParamValue::Color([fill * 0.985, fill, fill * 1.024]));
        // Only the tight corners darken: the tracery is sunk a centimetre.
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.6));
        set(&mut reg, "render.ao.radius", ParamValue::F32(0.04));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.8, 0.8, 0.8]));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.45, 0.45, 0.45]));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.03));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.22));
        set(&mut reg, "look.stylizedpbr.spec", ParamValue::F32(0.08));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.35));
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.03));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.saturation", ParamValue::F32(1.0));
        set(&mut reg, "render.clear_color", ParamValue::Color(backdrop));
        // The seamless sweep: the floor fades into the backdrop behind.
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(dist + 1.2));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(dist + 4.0));
        // A small shadow box: the piece is a little over a metre wide.
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(dist + 3.0));
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0002));
        set(&mut reg, "fx.shadows.normal_offset", ParamValue::F32(0.0015));
        set(&mut reg, "fx.shadows.strength", ParamValue::F32(shade));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(soft));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.25));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        // The ink: drawn lines on every edge the depth shows.
        set(&mut reg, "fx.outline.enabled", ParamValue::Bool(ink > 0.0));
        set(&mut reg, "fx.outline.thickness", ParamValue::F32(line));
        set(&mut reg, "fx.outline.strength", ParamValue::F32(ink));
        set(&mut reg, "fx.outline.crease", ParamValue::F32(crease));
        set(&mut reg, "fx.outline.depth_sensitivity", ParamValue::F32(6.0));
        set(&mut reg, "fx.outline.color", ParamValue::Color([0.012, 0.013, 0.02]));
        // The studio floor is drawn below: no floor pass.
        set(&mut reg, "kit.proc_field.facet_floor.on", ParamValue::Bool(false));
        drop(reg);
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        *world.res_mut::<Tgrate>() = g;
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && s.placements.is_empty()
    {
        s.place("city-tree-grates", [0.0, 0.0, 0.0]);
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
