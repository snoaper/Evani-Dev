//! The concrete road's live scene (feature `croad`, Evani.commons column
//! 150, Gothic Hand-Drawn): the procedural library's concrete road
//! (`roads-concrete-roads`) as its reference shows it, from where a player
//! stands on it: a standing eye 1.7 m over the slabs at the road's near
//! end, by its middle joint, tilted down 6 degrees, a 60 degree view across,
//! so the horizon sits on the upper third and the road leads away and bends
//! right between its kerbs and verges. Overcast midday: a dim light from
//! high above and an even cold sky light, so the road's own flat tones
//! carry the picture; the distance sinks into a blue-grey gloom (the
//! look's haze into the backdrop), and the engine's ink outline draws the
//! kerb stones', boulders' and grasses' edges. In the pebbles' scene slot
//! (its modules), the floor pass off.
//!
//! `kit.proc_field.croad_view`: 0 the reference's view, 1 down onto the
//! slabs at the player's feet (the joints, tones and cracks), 2 low along
//! the left gutter, kerb and verge.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_procedural_lib::concrete_road as road;
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct Croad {
    view: F32Param,
    pitch: F32Param,
    hfov: F32Param,
    exposure: F32Param,
    sun: F32Param,
    sky: F32Param,
    gloom: F32Param,
    ink: F32Param,
    /// The set-up the scene last applied (NaN: not yet).
    set_for: f32,
}

/// The reference picture's width over its height (1672 x 941).
const ASPECT: f32 = 1672.0 / 941.0;
/// The road's near end (x, m) and how far along it the player stands (m).
const START: f32 = -road::LENGTH * 0.5;
const STAND: f32 = 1.4;
/// The gloom the distance sinks into (linear): the overcast's blue-grey.
const GLOOM: [f32; 3] = [0.3, 0.345, 0.43];
/// The land behind the road (context, not the road): far hills as low
/// domes (x, z, their half sizes across, up and deep, m) that the gloom
/// layers by distance, the nearest closing the view where the road bends
/// out of sight.
const HILLS: [[f32; 5]; 8] = [
    [78.0, 52.0, 34.0, 9.0, 30.0],
    [120.0, -70.0, 70.0, 17.0, 60.0],
    [170.0, 80.0, 90.0, 24.0, 70.0],
    [230.0, -30.0, 130.0, 38.0, 100.0],
    [330.0, 160.0, 190.0, 60.0, 150.0],
    [360.0, -220.0, 210.0, 52.0, 160.0],
    [520.0, 0.0, 300.0, 95.0, 220.0],
    [60.0, -64.0, 30.0, 7.0, 26.0],
];
/// Cypresses beside the road (context): how far along it (m), how far to
/// its side (m; negative: left) and their height (m).
const TREES: [[f32; 3]; 9] = [
    [36.0, -17.0, 9.0],
    [43.0, -21.0, 12.0],
    [58.0, -15.0, 10.0],
    [63.0, -19.0, 7.0],
    [84.0, -16.0, 11.0],
    [48.0, 16.0, 9.0],
    [55.0, 21.0, 12.0],
    [72.0, 15.0, 10.0],
    [90.0, 18.0, 12.0],
];
/// The backdrop's dark (linear).
const DARK: [f32; 4] = [0.02, 0.023, 0.031, 1.0];

fn knob(kit: &mut PluginContext, name: &'static str, d: f32, lo: f32, hi: f32, what: &'static str) -> Result<F32Param, PluginError> {
    Ok(kit.param_f32(ParamDef::f32(name, d).range(lo, hi).describe(what))?)
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.croad_view", 0.0)
            .range(0.0, 2.0)
            .step(1.0)
            .describe("0 the concrete road's reference view, 1 down onto the slabs at the player's feet, 2 low along the left kerb and verge"),
    )?;
    let scene = Croad {
        view,
        pitch: knob(kit, "kit.proc_field.croad_pitch", 6.0, -10.0, 89.0, "The reference view's pitch (degrees down)")?,
        hfov: knob(kit, "kit.proc_field.croad_hfov", 60.0, 10.0, 120.0, "The reference view's horizontal field of view (degrees)")?,
        exposure: knob(kit, "kit.proc_field.croad_exposure", 0.9, 0.05, 4.0, "The picture's exposure")?,
        sun: knob(kit, "kit.proc_field.croad_sun", 3.0, 0.0, 10.0, "The overcast's light from high above")?,
        sky: knob(kit, "kit.proc_field.croad_sky", 1.5, 0.0, 3.0, "The overcast sky's even light on everything")?,
        gloom: knob(kit, "kit.proc_field.croad_gloom", 420.0, 20.0, 2000.0, "Where the distance has sunk into the gloom (m)")?,
        ink: knob(kit, "kit.proc_field.croad_ink", 0.9, 0.0, 1.0, "How dark the ink outlines are")?,
        set_for: f32::NAN,
    };
    kit.resource(scene);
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

/// A camera at `eye` looking `pitch` degrees down along `heading` (degrees
/// from -z towards +x), its vertical field of view from `hfov` at the
/// reference's aspect.
fn look(eye: [f32; 3], pitch: f32, heading: f32, hfov: f32) -> CameraPose {
    let (p, h) = (pitch.to_radians(), heading.to_radians());
    let dir = [p.cos() * h.sin(), -p.sin(), -p.cos() * h.cos()];
    let fov_y = 2.0 * ((hfov.to_radians() * 0.5).tan() / ASPECT).atan();
    CameraPose {
        eye,
        target: [eye[0] + dir[0], eye[1] + dir[1], eye[2] + dir[2]],
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov_y.to_degrees(),
    }
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<Croad>();
    let k = {
        let reg = world.res::<ParamRegistry>();
        [
            reg.f32(g.view).round().clamp(0.0, 2.0),
            reg.f32(g.pitch),
            reg.f32(g.hfov),
            reg.f32(g.exposure),
            reg.f32(g.sun),
            reg.f32(g.sky),
            reg.f32(g.gloom),
            reg.f32(g.ink),
        ]
    };
    let [view, pitch, hfov, exposure, sun, sky, gloom, ink] = k;
    let stand = START + STAND;
    let cam = match view as u32 {
        1 => look([stand + 1.0, road::TOP + 1.7, -1.1], 30.0, 78.0, 55.0),
        2 => look([stand + 1.0, road::TOP + 0.75, -road::WIDTH * 0.5 + 1.3], 9.0, 78.0, 55.0),
        _ => look([stand, road::TOP + 1.7, -0.3], pitch, 90.0, hfov),
    };
    // Set up again whenever the view or a light knob changes.
    let key = k.iter().enumerate().fold(0.0f32, |a, (i, v)| a + v * (1.0 + i as f32 * 0.37));
    if key != g.set_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // Overcast midday: a dim, cold light from high above and a little
        // ahead of the player, soft-edged, and an even cold sky light; no
        // studio panels, no mirror of the room.
        let (el, az) = (72f32.to_radians(), 60f32.to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([el.cos() * az.sin(), el.sin(), -el.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([0.93, 0.96, 1.0]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(sun));
        set(&mut reg, "render.ambient", ParamValue::Color([sky * 0.93, sky * 0.97, sky * 1.06]));
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        set(&mut reg, "render.sky.zenith", ParamValue::Color([0.3, 0.33, 0.4]));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.42, 0.46, 0.56]));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.05, 0.055, 0.07]));
        set(&mut reg, "render.sky.sun_glow", ParamValue::F32(0.0));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.15));
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.0));
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.7));
        set(&mut reg, "render.ao.radius", ParamValue::F32(0.25));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.4));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(12.0));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(60.0));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.saturation", ParamValue::F32(1.0));
        // The gloom: the distance fades into the backdrop's blue-grey.
        set(&mut reg, "render.clear_color", ParamValue::Color(GLOOM));
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(14.0));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(gloom));
        set(&mut reg, "look.stylizedpbr.haze_curve", ParamValue::F32(0.0));
        // The ink: drawn lines on every edge the depth shows.
        set(&mut reg, "fx.outline.enabled", ParamValue::Bool(ink > 0.0));
        set(&mut reg, "fx.outline.thickness", ParamValue::F32(2.0));
        set(&mut reg, "fx.outline.strength", ParamValue::F32(ink));
        set(&mut reg, "fx.outline.crease", ParamValue::F32(1.0));
        set(&mut reg, "fx.outline.color", ParamValue::Color([0.02, 0.022, 0.035]));
        // The asset's own verges are the ground: no studio floor pass.
        set(&mut reg, "kit.proc_field.facet_floor.on", ParamValue::Bool(false));
        drop(reg);
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        *world.res_mut::<Croad>() = g;
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && s.placements.is_empty()
    {
        s.place("roads-concrete-roads", [0.0, 0.0, 0.0]);
    }
    let floor = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // Dark land under and beyond the verges, on into the gloom.
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.01, 0.0]);
    f.scale = [1200.0, 1.0, 1200.0];
    f.material = floor;
    f.color = [0.024, 0.027, 0.036, 1.0];
    rw.draw_mesh(f);
    for h in HILLS {
        let mut m = MeshInstance::new(MeshId::DOME, [h[0], -0.02, h[1]]);
        m.scale = [h[2] * 2.0, h[3] * 2.0, h[4] * 2.0];
        m.material = floor;
        m.color = DARK;
        rw.draw_mesh(m);
    }
    for t in TREES {
        // Beside the road's line where it has bent (as the asset bends it).
        let k = ((t[0] / road::LENGTH - road::STRAIGHT) / (1.0 - road::STRAIGHT)).max(0.0);
        let (lean, h) = (2.0 * road::CURVE * k / ((1.0 - road::STRAIGHT) * road::LENGTH), t[2]);
        let l = (1.0 + lean * lean).sqrt();
        let at = [START + t[0] - lean / l * t[1], h * 0.5, road::CURVE * k * k + t[1] / l];
        let mut m = MeshInstance::new(MeshId::CONE, at);
        m.scale = [h * 0.17, h, h * 0.17];
        m.material = floor;
        m.color = DARK;
        rw.draw_mesh(m);
    }
}
