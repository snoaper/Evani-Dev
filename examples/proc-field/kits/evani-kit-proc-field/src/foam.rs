// evani-block slot: pebbles 120
// evani-block feature: foam
// evani-block run: all(feature = "foam", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak")))
// The wave foam's scene (feature `foam`, Evani.commons column 143; it
// turns on `pebbles` for its modules, the floor pass off).

//! The wave foam's live scene (feature `foam`, Evani.commons column 143,
//! photoreal): the procedural library's wave foam (`water-wave-foam`) seen as
//! its reference is (a ground cover shown alone): a standing player's eye
//! (1.7 m) just in front of the foam, pitched about 20 degrees down with a 60
//! degree horizontal field of view, so the fresh foam lies along the bottom
//! of the frame about 2 m away and its last streaks fade out near the top,
//! about 50 m away; the horizon and the sky stay above the frame. Overcast,
//! soft, even daylight: a grey sky over a dim, high sun, the dark water
//! mirroring the grey sky. In the pebbles' scene slot (its modules), with
//! the floor pass off: the asset's own water is the whole ground.
//!
//! `kit.proc_field.foam_view`: 0 the reference's view, 1 looking down into
//! the fresh foam about 2 m out (its bubbles and holes), 2 low along the water over the
//! lace and the streaks. The light knobs (`foam_exposure`, `foam_sun`,
//! `foam_sky`, `foam_ibl`, `foam_mirror`, `foam_haze`) let a shot try a
//! light without a rebuild.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct Foam {
    view: F32Param,
    eye: F32Param,
    pitch: F32Param,
    hfov: F32Param,
    exposure: F32Param,
    sun: F32Param,
    sky: F32Param,
    ibl: F32Param,
    mirror: F32Param,
    haze: F32Param,
    /// The set-up the scene last applied (NaN: not yet).
    set_for: f32,
}

/// The asset's front edge (z, m): half its default size.
const FRONT: f32 = evani_procedural_lib::foam::SIZE * 0.5;
/// Where the player stands: this far in front of the foam's front edge (m).
const STAND: f32 = 0.5;
/// The reference picture's width over its height (1672 x 941).
const ASPECT: f32 = 1672.0 / 941.0;

fn knob(kit: &mut PluginContext, name: &'static str, d: f32, lo: f32, hi: f32, what: &'static str) -> Result<F32Param, PluginError> {
    Ok(kit.param_f32(ParamDef::f32(name, d).range(lo, hi).describe(what))?)
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.foam_view", 0.0)
            .range(0.0, 2.0)
            .step(1.0)
            .describe("0 the wave foam's reference view, 1 down into the fresh foam, 2 low along the water over the lace"),
    )?;
    let foam = Foam {
        view,
        eye: knob(kit, "kit.proc_field.foam_eye", 1.7, 0.2, 10.0, "The reference view's eye height over the water (m)")?,
        pitch: knob(kit, "kit.proc_field.foam_pitch", 20.0, 0.0, 89.0, "The reference view's pitch (degrees down)")?,
        hfov: knob(kit, "kit.proc_field.foam_hfov", 60.0, 10.0, 120.0, "The reference view's horizontal field of view (degrees)")?,
        exposure: knob(kit, "kit.proc_field.foam_exposure", 0.9, 0.05, 4.0, "The picture's exposure")?,
        sun: knob(kit, "kit.proc_field.foam_sun", 1.6, 0.0, 10.0, "The high sun's strength behind the cloud (the overcast's light from above)")?,
        sky: knob(kit, "kit.proc_field.foam_sky", 0.25, 0.0, 3.0, "The overcast sky's brightness (its light on everything)")?,
        ibl: knob(kit, "kit.proc_field.foam_ibl", 0.15, 0.0, 3.0, "The sky light's strength through the image-based light")?,
        mirror: knob(kit, "kit.proc_field.foam_mirror", 0.03, 0.0, 2.0, "How much the water mirrors the grey sky")?,
        haze: knob(kit, "kit.proc_field.foam_haze", 1200.0, 20.0, 2000.0, "Where the sea air's haze is full (m)")?,
        set_for: f32::NAN,
    };
    kit.resource(foam);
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
    let mut g = *world.res::<Foam>();
    let k = {
        let reg = world.res::<ParamRegistry>();
        [
            reg.f32(g.view).round().clamp(0.0, 2.0),
            reg.f32(g.eye),
            reg.f32(g.pitch),
            reg.f32(g.hfov),
            reg.f32(g.exposure),
            reg.f32(g.sun),
            reg.f32(g.sky),
            reg.f32(g.ibl),
            reg.f32(g.mirror),
            reg.f32(g.haze),
        ]
    };
    let [view, eye, pitch, hfov, exposure, sun, sky, ibl, mirror, haze] = k;
    let cam = match view as u32 {
        1 => look([0.3, 1.0, FRONT - 1.4], 55.0, 4.0, 50.0),
        2 => look([1.5, 0.55, FRONT - 4.0], 5.0, -6.0, 60.0),
        _ => look([0.0, eye, FRONT + STAND], pitch, 0.0, hfov),
    };
    // Set up again whenever the view or a light knob changes.
    let key = k.iter().enumerate().fold(0.0f32, |a, (i, v)| a + v * (1.0 + i as f32 * 0.37));
    if key != g.set_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // Overcast: a dim sun high behind the cloud, slightly behind the
        // player (no shadows to speak of), and a bright, even grey sky that
        // lights everything from above; no studio panels.
        let (el, az) = (68f32.to_radians(), 160f32.to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([el.cos() * az.sin(), el.sin(), el.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([0.96, 0.98, 1.0]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(sun));
        set(&mut reg, "render.ambient", ParamValue::Color([sky * 0.95, sky, sky * 1.04]));
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        set(&mut reg, "render.sky.zenith", ParamValue::Color([0.62, 0.65, 0.68]));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.72, 0.75, 0.77]));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.06, 0.08, 0.085]));
        set(&mut reg, "render.sky.sun_glow", ParamValue::F32(0.0));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(ibl));
        set(&mut reg, "render.ibl.specular", ParamValue::F32(mirror));
        set(&mut reg, "render.ibl.roughness", ParamValue::F32(0.35));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(mirror));
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.6));
        set(&mut reg, "render.ao.radius", ParamValue::F32(0.08));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.3));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(12.0));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(40.0));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        // The sea air: the far water greys a little towards the overcast.
        set(&mut reg, "render.clear_color", ParamValue::Color([0.04, 0.052, 0.053]));
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(12.0));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(haze));
        set(&mut reg, "look.stylizedpbr.haze_curve", ParamValue::F32(1.0));
        // The asset's own water is the ground: no studio floor pass.
        set(&mut reg, "kit.proc_field.facet_floor.on", ParamValue::Bool(false));
        drop(reg);
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        *world.res_mut::<Foam>() = g;
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && s.placements.is_empty()
    {
        if cfg!(feature = "foam-gothic") {
            s.style = evani_procedural_lib::foam::GOTHIC.to_string();
        }
        s.place("water-wave-foam", [0.0, 0.0, 0.0]);
    }
    let floor = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // Deep water under the sheet, should any gap open past its edges.
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.4, 0.0]);
    f.scale = [600.0, 1.0, 600.0];
    f.material = floor;
    f.color = [0.016, 0.027, 0.029, 1.0];
    rw.draw_mesh(f);
}
