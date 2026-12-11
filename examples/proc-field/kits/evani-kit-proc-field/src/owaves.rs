// evani-block slot: shore 10
// evani-block feature: owaves
// evani-block run: all(feature = "owaves", not(feature = "oceans"))
// The ocean waves' scene (feature `owaves`, Evani.commons column 144): in
// the shoreline scene's slot (it turns `shore` on), the spectral sea alone.

//! The ocean waves' scene (feature `owaves`, Evani.commons column 144): the
//! library's ocean waves (`water-ocean-waves`, the spectral sea) with their
//! photoreal recipe (`evani_procedural_lib::wrapped::ocean_waves_photoreal`),
//! seen the way their reference is: open ocean and nothing else, from a
//! standing player's eye 1.7 m over the water, pitched down about 19 degrees
//! with a 60 degree horizontal field of view, so the waves fill the frame from
//! a couple of metres ahead along the bottom edge to about 100 m away along
//! the top edge; the horizon and the sky stay above the frame. A clear
//! mid-morning sun from the front left, out of frame, seen only as glints and
//! glitter on the waves.
//!
//! The sea goes to the spectral sea's pass the way a game hands it over:
//! `ocean_waves_sea` into the `SeaSurfaces` resource. The waves stand still at
//! `kit.proc_field.owaves_time_s` (the sea's own hold), so a picture depends
//! only on its params, never on how long the page ran before the shot. The
//! eye rides the long swell under it, so it stays 1.7 m over the water.
//!
//! `kit.proc_field.owaves_view`: 0 the reference's view, 1 looking down at
//! the near ripples and glints a few metres ahead, 2 low along the swell
//! towards the sun side (the crests' light and dark sides).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{PluginContext, PluginError};
use evani_procedural_lib::evani_material_nature::sea::SeaSurfaces;
use evani_procedural_lib::wrapped;
use evani_render::RenderWorld;

#[derive(Debug, Clone, Copy)]
pub struct OceanWaves {
    view: F32Param,
    eye: F32Param,
    pitch: F32Param,
    fov_h: F32Param,
    heading: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    sun: F32Param,
    exposure: F32Param,
    time: F32Param,
    /// Whether the look and the recipe are set (once, on the first frame:
    /// a view change keeps whatever was tuned live since).
    ready: bool,
}

/// The reference's camera: a standing player's eye over the water, pitched
/// down, its horizontal field of view (prompt.txt and ref_classes.json).
const EYE_M: f32 = 1.7;
const PITCH: f32 = 19.0;
const FOV_H: f32 = 60.0;
/// The reference picture's aspect (1672 x 941), for a page with no size yet.
const ASPECT: f32 = 1672.0 / 941.0;
/// The moment the waves stand at: rows of crests in the middle distance,
/// glints on the sun side, a trough just ahead.
const TIME_S: f32 = 100.0;

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.owaves_view", 0.0)
            .range(0.0, 2.0)
            .step(1.0)
            .describe("0 the ocean waves' reference view (a standing player's eye, pitched down 19 degrees, 60 degree field of view), 1 looking down at the near ripples and glints, 2 low along the swell towards the sun side"),
    )?;
    let eye = kit.param_f32(ParamDef::f32("kit.proc_field.owaves_eye", EYE_M).range(0.5, 20.0).unit("m").describe("The eye's height over the water under it (m)"))?;
    let pitch = kit.param_f32(ParamDef::f32("kit.proc_field.owaves_pitch", PITCH).range(0.0, 89.0).describe("How far the reference view looks down (degrees)"))?;
    let fov_h = kit.param_f32(ParamDef::f32("kit.proc_field.owaves_fov_h", FOV_H).range(20.0, 120.0).describe("The reference view's horizontal field of view (degrees)"))?;
    let heading = kit.param_f32(ParamDef::f32("kit.proc_field.owaves_heading", 0.0).range(-180.0, 180.0).describe("The way the eye faces (degrees from -z towards +x)"))?;
    let sun_az = kit.param_f32(ParamDef::f32("kit.proc_field.owaves_sun_az", -34.0).range(-180.0, 180.0).describe("The sun's bearing from the way the eye faces (degrees; negative: to the left)"))?;
    let sun_el = kit.param_f32(ParamDef::f32("kit.proc_field.owaves_sun_el", 24.0).range(2.0, 89.0).describe("The sun's elevation (degrees; mid-morning)"))?;
    let sun = kit.param_f32(ParamDef::f32("kit.proc_field.owaves_sun", 3.0).range(0.0, 20.0).describe("The sun's strength"))?;
    let exposure = kit.param_f32(ParamDef::f32("kit.proc_field.owaves_exposure", 0.62).range(0.05, 4.0).describe("The picture's exposure"))?;
    let time = kit.param_f32(ParamDef::f32("kit.proc_field.owaves_time_s", TIME_S).range(0.0, 600.0).unit("s").describe("The moment the waves stand still at"))?;
    kit.resource(OceanWaves { view, eye, pitch, fov_h, heading, sun_az, sun_el, sun, exposure, time, ready: false });
    Ok(())
}

fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name) {
        let _ = reg.set(id, v);
    }
}

/// The vertical field of view for a horizontal one at `aspect` (width over height).
fn fov_y(fov_h: f32, aspect: f32) -> f32 {
    2.0 * ((fov_h.to_radians() * 0.5).tan() / aspect.max(0.1)).atan().to_degrees()
}

/// A camera at `eye` facing `heading` (degrees from -z towards +x), `pitch` degrees down.
fn look(eye: [f32; 3], heading: f32, pitch: f32, fov_y_deg: f32) -> CameraPose {
    let (h, p) = (heading.to_radians(), pitch.to_radians());
    CameraPose {
        eye,
        target: [eye[0] + h.sin() * p.cos() * 10.0, eye[1] - p.sin() * 10.0, eye[2] - h.cos() * p.cos() * 10.0],
        up: [0.0, 1.0, 0.0],
        fov_y_deg,
    }
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<OceanWaves>();
    let (view, eye_m, pitch, fov_h, heading, sun_az, sun_el, sun, exposure, time) = {
        let reg = world.res::<ParamRegistry>();
        (
            reg.f32(g.view).round().clamp(0.0, 2.0),
            reg.f32(g.eye),
            reg.f32(g.pitch),
            reg.f32(g.fov_h),
            reg.f32(g.heading),
            reg.f32(g.sun_az),
            reg.f32(g.sun_el),
            reg.f32(g.sun),
            reg.f32(g.exposure),
            reg.f32(g.time),
        )
    };
    // The library's on/off switch for the entry (a host reads it first).
    let on = {
        let reg = world.res::<ParamRegistry>();
        !matches!(reg.id("procedural.water.ocean_waves.on").and_then(|id| reg.value(id)), Some(ParamValue::Bool(false)))
    };
    if !g.ready {
        let mut reg = world.res_mut::<ParamRegistry>();
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // The look: no studio floor pass, no haze, no rim; the sea is lit by
        // the sun and the clear sky it reflects.
        set(&mut reg, "kit.proc_field.facet_floor.on", ParamValue::Bool(false));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(5000.0));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(9000.0));
        // (A mid-morning sun: warm golden-white glints, about sRGB 255, 238,
        // 210.)
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 0.86, 0.66]));
        set(&mut reg, "render.ambient", ParamValue::Color([0.55, 0.62, 0.72]));
        set(&mut reg, "render.clear_color", ParamValue::Color([0.78, 0.86, 0.95]));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.78, 0.86, 0.95]));
        // The library's photoreal ocean waves.
        let _ = wrapped::apply_ocean_waves_photoreal(&mut reg);
        drop(reg);
        g.ready = true;
        *world.res_mut::<OceanWaves>() = g;
    }
    {
        // Every frame: the sun and exposure follow their live params.
        let (e, az) = (sun_el.to_radians(), (heading + sun_az).to_radians());
        let mut reg = world.res_mut::<ParamRegistry>();
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), -e.cos() * az.cos()]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(sun));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
    }
    // The sea: open water round the eye, standing still at its moment.
    let level = 0.0;
    let ride = match world.try_res::<SeaSurfaces>() {
        Some(sea) => {
            if on {
                sea.set(wrapped::ocean_waves_sea(level, [0.0, -150.0], 3000.0));
            } else {
                sea.clear();
            }
            sea.hold(Some(f64::from(time)));
            // The eye rides the long swell under it (waves over ~30 m).
            sea.height_at(&world.res::<ParamRegistry>(), [0.0, 0.0], 30.0).unwrap_or(0.0)
        }
        None => 0.0,
    };
    let aspect = world.try_res::<RenderWorld>().map(|r| r.viewport_css).filter(|v| v[0] > 0.0 && v[1] > 0.0).map_or(ASPECT, |v| v[0] / v[1]);
    let fy = fov_y(fov_h, aspect);
    let base = [0.0, level + ride + eye_m, 0.0];
    let cam = match view as u32 {
        // The near ripples and glints, a few metres ahead, looking well down.
        1 => look(base, heading - 25.0, 48.0, fov_y(40.0, aspect)),
        // Low along the swell towards the sun side: the crests' lit and dark faces.
        2 => look([base[0], base[1] - eye_m * 0.5, base[2]], heading - 35.0, 6.0, fov_y(50.0, aspect)),
        _ => look(base, heading, pitch, fy),
    };
    world.res_mut::<RenderWorld>().camera = cam;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reference's lens: 60 degrees across a 16:9 frame is about 36
    /// degrees up and down, so a 19 degree pitch puts the top edge just under
    /// the horizon (about 100 m ahead from 1.7 m) and the bottom edge about
    /// 2 m ahead.
    #[test]
    fn the_reference_view_spans_the_near_waves_to_100_m() {
        let fy = fov_y(FOV_H, ASPECT);
        assert!((fy - 36.0).abs() < 1.0, "vertical field of view {fy}");
        let top = (PITCH - fy * 0.5).to_radians();
        let bottom = (PITCH + fy * 0.5).to_radians();
        assert!(top > 0.0, "the horizon stays above the frame");
        let far = EYE_M / top.tan();
        let near = EYE_M / bottom.tan();
        assert!((60.0..200.0).contains(&far), "top edge {far} m away");
        assert!((1.5..3.5).contains(&near), "bottom edge {near} m away");
    }

    /// The camera looks down the way it faces.
    #[test]
    fn the_camera_faces_its_heading_and_pitch() {
        let c = look([0.0, 1.7, 0.0], 0.0, PITCH, 36.0);
        assert!(c.target[2] < 0.0 && c.target[1] < 1.7 && c.target[0].abs() < 1e-4);
    }
}
