//! The dynamic sky dome in the Gothic Hand-Drawn style (feature `gskydome`,
//! Evani.commons column 179, 2026-12-03): the library's sky dome
//! (`sky-dynamic-sky-dome`, evani-material-proc's dome) started with its
//! Gothic recipe (`evani_procedural_lib::skydome::gothic`) and built from its
//! two linked blocks in their folded Gothic versions, never drawn here: the
//! sun and its hand-drawn strokes are the Gothic sun and moon discs (the
//! dome's `sky-discs` part, `skydome::gothic_discs`), the clouds the Gothic
//! volumetric-looking clouds (the procedural module's cloud pass, its recipe
//! `skydome::GOTHIC_CLOUDS`, laid in the sky by `skydome::GOTHIC_HEAPS`).
//!
//! Staged as its locked reference: the sky alone over a thin, flat,
//! featureless dark ground strip along the bottom tenth, from a standing
//! player's eye (1.7 m), 90 degrees across, tilted up so the sky fills nine
//! tenths of the frame, mid-morning, the sun out of frame to the upper left.
//!
//! `kit.proc_field.gskydome_view`: 0 the reference's view, 1 high overhead,
//! 2 turned towards the sun's side.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_procedural_lib::evani_material_proc as mp;
use evani_procedural_lib::skydome;
use evani_render::{MeshId, MeshInstance, RenderWorld};

/// The clouds block's feature (its placements are the procedural module's
/// to draw).
const CLOUDS: &str = "sky-volumetric-looking-clouds";
/// How many heaps the scene can lay (the library's layout fills the first).
const HEAPS: usize = skydome::GOTHIC_HEAPS.len();

#[derive(Debug, Clone, Copy)]
pub struct GSkyDome {
    view: F32Param,
    pitch: F32Param,
    fov: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    ground: Vec3Param,
    haze: Vec3Param,
    exposure: F32Param,
    /// Per heap: bearing (degrees right of the view), base elevation
    /// (degrees), distance (m) and scale (0: off).
    heaps: [[F32Param; 4]; HEAPS],
    /// The values the light, haze and clouds were last set for.
    set_for: [f32; 9 + 4 * HEAPS],
}

/// The reference's camera: eye height (m), the tilt up that puts the
/// horizon at 90.6 percent of the frame's height (its locked picture's
/// skyline row, 853 of 941), and the vertical field of view of a 90 degree
/// horizontal one at 1672 x 941.
const EYE: f32 = 1.7;
const PITCH: f32 = 24.6;
const FOV_Y: f32 = 58.7;
/// The view 0 heading (degrees from +z towards +x): looking along -z.
const HEADING: f32 = 180.0;
/// The sun, out of frame to the upper left: its bearing to the left of the
/// view and its elevation (degrees), where the recipe was fitted.
const SUN_AZ: f32 = skydome::GOTHIC_SUN[0];
const SUN_EL: f32 = skydome::GOTHIC_SUN[1];
/// The thin featureless strip under the sky: a flat cool near-black (the
/// reference's about 27, 34, 48 of 255), and the distance haze over it, the
/// strip's own colour so it runs to the skyline as one flat tone.
const GROUND: [f32; 3] = [0.03, 0.06, 0.15];
/// The look's haze colour: the sky's pale horizon (linear), which the
/// clouds block's far heaps and cirrus pale into.
const HAZE: [f32; 3] = [0.32, 0.4, 0.58];
/// The exposure the recipe is fitted under (the dome's brightness is set
/// against it; the clouds block's ink and wash are its own tones).
const EXPOSURE: f32 = 2.4;
/// How far under the eye the strip lies (m): at the frame's bottom edge
/// (about 5 degrees down) it is then 520 m off.
const STRIP_DROP: f32 = 45.0;
/// The dome's radius here (m): past the farthest heap, so the dome (drawn
/// into the depth like any mesh) never hides a cloud.
const SKY_RADIUS: f32 = 40_000.0;

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.gskydome_view", 0.0)
            .range(0.0, 2.0)
            .step(1.0)
            .describe("0 the Gothic sky dome's reference view (a player's eye, the horizon low), 1 high overhead (the zenith in view), 2 towards the sun's side"),
    )?;
    let pitch = kit.param_f32(ParamDef::f32("kit.proc_field.gskydome_pitch", PITCH).range(0.0, 89.0).unit("deg").describe("The reference view's tilt up (degrees; 24.6 puts the skyline at 90.6 percent of the frame's height)"))?;
    let fov = kit.param_f32(ParamDef::f32("kit.proc_field.gskydome_fov_y", FOV_Y).range(20.0, 120.0).unit("deg").describe("The vertical field of view (58.7: 90 degrees across at 16:9)"))?;
    let sun_az = kit.param_f32(ParamDef::f32("kit.proc_field.gskydome_sun_az", SUN_AZ).range(-180.0, 180.0).unit("deg").describe("The sun's bearing to the left of the reference view (degrees)"))?;
    let sun_el = kit.param_f32(ParamDef::f32("kit.proc_field.gskydome_sun_el", SUN_EL).range(1.0, 89.0).unit("deg").describe("The sun's elevation (degrees)"))?;
    let ground = kit.param_vec3(ParamDef::color("kit.proc_field.gskydome_ground", GROUND).range(0.0, 10.0).describe("The bare ground strip's colour"))?;
    let haze = kit.param_vec3(ParamDef::color("kit.proc_field.gskydome_haze", HAZE).range(0.0, 4.0).describe("The look's haze colour (linear): the sky's pale horizon"))?;
    let exposure = kit.param_f32(ParamDef::f32("kit.proc_field.gskydome_exposure", EXPOSURE).range(0.1, 8.0).describe("The camera's exposure the recipe is fitted under"))?;
    let mut heaps = Vec::with_capacity(HEAPS);
    for i in 0..HEAPS {
        let d = skydome::GOTHIC_HEAPS.get(i).copied().unwrap_or((0.0, 20.0, 4000.0, 0.0));
        let n = i + 1;
        heaps.push([
            kit.param_f32(ParamDef::f32(&format!("kit.proc_field.gskydome_heap{n}_bearing"), d.0).range(-90.0, 90.0).unit("deg").describe("This heap's bearing right of the view (degrees)"))?,
            kit.param_f32(ParamDef::f32(&format!("kit.proc_field.gskydome_heap{n}_elevation"), d.1).range(0.0, 80.0).unit("deg").describe("This heap's base elevation (degrees)"))?,
            kit.param_f32(ParamDef::f32(&format!("kit.proc_field.gskydome_heap{n}_distance"), d.2).range(100.0, 30000.0).unit("m").describe("This heap's distance (m)"))?,
            kit.param_f32(ParamDef::f32(&format!("kit.proc_field.gskydome_heap{n}_scale"), d.3).range(0.0, 2000.0).describe("This heap's scale (0: no heap)"))?,
        ]);
    }
    let heaps: [[F32Param; 4]; HEAPS] = heaps.try_into().map_err(|_| PluginError("gskydome: heap params".into()))?;
    // The dome, as a game installs it: the sky alone, started with the
    // library's Gothic recipe and the Gothic discs block.
    let mut pw = mp::ProcWorld::sky_only().map_err(|e| PluginError(format!("gskydome: {e}")))?;
    pw.sky = skydome::gothic();
    pw.discs = skydome::gothic_discs();
    pw.sky_radius = SKY_RADIUS;
    {
        let mut reg = kit.world.res_mut::<ParamRegistry>();
        pw.register_params(&mut reg).map_err(|e| PluginError(format!("gskydome: {e}")))?;
    }
    kit.resource(pw);
    kit.system(mp::system());
    kit.resource(GSkyDome { view, pitch, fov, sun_az, sun_el, ground, haze, exposure, heaps, set_for: [f32::NAN; 9 + 4 * HEAPS] });
    Ok(())
}

fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name) {
        let _ = reg.set(id, v);
    }
}

/// The camera at the player's eye, heading `heading` and tilted up `pitch`
/// degrees.
fn eye_camera(heading: f32, pitch: f32, fov_y: f32) -> CameraPose {
    let (h, p) = (heading.to_radians(), pitch.to_radians());
    let eye = [0.0, EYE, 0.0];
    CameraPose {
        eye,
        target: [eye[0] + h.sin() * p.cos() * 10.0, eye[1] + p.sin() * 10.0, eye[2] + h.cos() * p.cos() * 10.0],
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov_y,
    }
}

/// Where a heap sits: `bearing` right of the view's heading, its base
/// `elev` degrees up, `dist` m out.
fn heap_at(bearing: f32, elev: f32, dist: f32) -> [f32; 3] {
    let b = (HEADING - bearing).to_radians();
    [b.sin() * dist, EYE + dist * elev.to_radians().tan(), b.cos() * dist]
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<GSkyDome>();
    let (view, pitch, fov, sun_az, sun_el, ground, haze, exposure, heaps) = {
        let reg = world.res::<ParamRegistry>();
        let heaps: [[f32; 4]; HEAPS] = g.heaps.map(|h| h.map(|p| reg.f32(p)));
        (reg.f32(g.view).round().clamp(0.0, 2.0), reg.f32(g.pitch), reg.f32(g.fov), reg.f32(g.sun_az), reg.f32(g.sun_el), reg.vec3(g.ground), reg.vec3(g.haze), reg.f32(g.exposure), heaps)
    };
    let cam = match view as u32 {
        1 => eye_camera(HEADING, 70.0, fov),
        2 => eye_camera(HEADING + sun_az * 0.6, 30.0, fov),
        _ => eye_camera(HEADING, pitch, fov),
    };
    let mut now = [0.0f32; 9 + 4 * HEAPS];
    now[..9].copy_from_slice(&[view, sun_az, sun_el, haze[0], haze[1], haze[2], fov, pitch, exposure]);
    for (i, h) in heaps.iter().enumerate() {
        now[9 + 4 * i..13 + 4 * i].copy_from_slice(h);
    }
    if now != g.set_for {
        let first = g.set_for[0].is_nan();
        let sun = mp::sky::sun_direction(sun_el, HEADING + sun_az);
        let mut reg = world.res_mut::<ParamRegistry>();
        // Mid-morning sun; the dome's sun follows it, and so does the cloud
        // block's light.
        set(&mut reg, "render.light.direction", ParamValue::Vec3(sun));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 0.97, 0.92]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(2.9));
        set(&mut reg, "sky.follow_light", ParamValue::Bool(true));
        set(&mut reg, "sky.open_below", ParamValue::Bool(true));
        // One pixel's angle in this view, as a game tells the discs.
        set(&mut reg, "sky.disc_pixel", ParamValue::F32(fov / 941.0));
        set(&mut reg, "render.clear_color", ParamValue::Color(haze));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(&mut reg, "render.camera.far", ParamValue::F32(100_000.0));
        if first {
            // The clouds block's own Gothic recipe, set once as a game does.
            for (name, v) in skydome::GOTHIC_CLOUDS {
                set(&mut reg, name, ParamValue::F32(v));
            }
            // How much of the sky round the heaps holds its smaller ones
            // (the dome's laying of the block).
            set(&mut reg, "procedural.sky.volumetric_looking_clouds.field", ParamValue::F32(skydome::GOTHIC_FIELD));
            // The field's reach, the far air and the curls (the link's
            // params on the block's pass).
            for (name, v) in skydome::GOTHIC_LAYING {
                set(&mut reg, name, ParamValue::F32(v));
            }
        }
        drop(reg);
        g.set_for = now;
        *world.res_mut::<GSkyDome>() = g;
        // The clouds laid in the sky (the link's params).
        if let Some(mut s) = world.try_res_mut::<ProcScene>() {
            s.placements.clear();
            for h in heaps.iter().filter(|h| h[3] > 0.0) {
                let i = s.place(CLOUDS, heap_at(h[0], h[1], h[2]));
                s.placements[i].scale = h[3];
            }
        }
    }
    let material = RenderWorld::material(&world.res::<LookData>(), "dirt");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // One flat, featureless dark strip to the skyline, nothing on it: laid
    // STRIP_DROP under the eye, so every part of it in view lies past the
    // look's 450 m distance haze and it runs to the skyline as one flat tone
    // (the haze's colour is the sky's horizon, for the clouds' far air).
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -STRIP_DROP, 0.0]);
    f.scale = [60_000.0, 1.0, 60_000.0];
    f.material = material;
    f.color = [ground[0], ground[1], ground[2], 1.0];
    rw.draw_mesh(f);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The library's heaps land where the scene lays them, in the view's
    /// middle sky.
    #[test]
    fn the_heaps_sit_in_the_middle_sky_ahead() {
        let lib = skydome::gothic_heap_places(HEADING, [0.0, EYE, 0.0]);
        for (k, &(b, e, d, s)) in skydome::GOTHIC_HEAPS.iter().enumerate() {
            let at = heap_at(b, e, d);
            assert!(at[2] < 0.0, "ahead of the eye");
            for c in 0..3 {
                assert!((at[c] - lib[k].0[c]).abs() < 1e-2, "{at:?} {:?}", lib[k].0);
            }
            assert_eq!(s, lib[k].1);
        }
    }
}
