// evani-block slot: shore 20
// evani-block feature: oceans
// evani-block run: feature = "oceans"
// Oceans built from their blocks (feature `oceans`, Evani.commons column
// 145): in the ocean waves scene's slot (it turns `owaves` on).

//! Oceans built from their blocks (feature `oceans`, Evani.commons column
//! 145, photoreal): the library's oceans (`water-oceans`) drawn as a game
//! gets them from their building blocks (catalog/procedural/blocks.json),
//! seen as their reference is: a standing player at the water's edge (eye
//! 1.7 m over the bed), tilted down about 8 degrees with a 60 degree
//! horizontal field of view, the horizon on the upper third, the near edge
//! of the water in the foreground and the open sea reaching to the horizon,
//! a mid-morning sun from the right, out of frame.
//!
//! Every block is linked in its folded version, never drawn here:
//!
//! * the ocean waves (`water-ocean-waves`) are merged in: the spectral sea
//!   draws the sea in their photoreal recipe;
//! * the wave foam (`water-wave-foam`) is a part, its sheet laid on the bed
//!   under the clear shallows, its lace trailing out to sea
//!   (`evani_procedural_lib::oceans::Edge::foam`);
//! * the dynamic sky dome is a part, installed as a game installs it (the
//!   sky alone, its folded photoreal recipe), its sun following the light;
//! * the distance fog is a part, its reach set for the open sea and its
//!   floor laid under the water (`oceans::FOG_FLOOR`).
//!
//! The water's edge is Oceans' own: the sea's straight beach, its bed drawn
//! here as one plain, matte ground plane at the beach's slope (the staging
//! under the water's edge; a scene that links a shore material, such as
//! Beaches, lays that material there). A block this build lacks is logged
//! as an error, never drawn as a stand-in.
//!
//! The waves stand still at `kit.proc_field.oceans_time_s` (the sea's own
//! hold), so a picture depends only on its params.
//!
//! `kit.proc_field.oceans_view`: 0 the reference's view, 1 looking down at
//! the waterline and its foam a few metres ahead, 2 low along the water
//! towards the sun side (the waves' lit and dark faces and the far glitter).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::compose::Options;
use evani_procedural::{Output, ProcScene, Registry};
use evani_procedural_lib::evani_material_nature::sea::SeaSurfaces;
use evani_procedural_lib::evani_material_proc as mp;
use evani_procedural_lib::oceans::{self, Edge};
use evani_procedural_lib::{linked, skydome, wrapped};
use evani_render::{MeshId, MeshInstance, RenderWorld};

const KEY: &str = "water-oceans";
const FOAM: &str = "water-wave-foam";
const FOG: &str = "sky-distance-fog";
/// The reference's camera: eye height over the bed, tilt down, horizontal
/// field of view (prompt.txt: "tilted down about 6 degrees ... horizon on
/// the upper third"; the picture's horizon is 29% down, about 8 degrees at
/// its lens).
const EYE_M: f32 = 1.7;
const PITCH: f32 = 7.9;
const FOV_H: f32 = 60.0;
/// The reference picture's aspect (1672 x 941), for a page with no size yet.
const ASPECT: f32 = 1672.0 / 941.0;
/// The waterline straight ahead of the player (m) and the way the land lies
/// (degrees from behind the player towards the left): the reference's
/// waterline runs from close on the right to far on the left. (Far enough
/// ahead that the swash's lobed front, which runs up to some 5 m up the sand
/// from the still waterline, crosses the lower frame with dry sand this side
/// of it, as the reference's does.)
const WATERLINE: f32 = 8.3;
const SHORE_TURN: f32 = 30.0;
/// The sea's middle and half its size (m), as the ocean waves' scene.
const SEA_CENTRE: [f32; 2] = [0.0, -150.0];
const SEA_HALF: f32 = 3000.0;
/// The moment the waves stand at.
const TIME_S: f32 = 106.0;
/// The picture's exposure: a photo of a bright coast in the morning sun,
/// the sand a mid-tone and the sky a full blue.
const EXPOSURE: f32 = 0.44;
/// The sun: ahead on the right and fairly low, mid-morning (degrees from
/// the way the player faces, and up), so its glitter lies on the right of
/// the horizon as the reference's does.
const SUN_AZ: f32 = 32.0;
const SUN_EL: f32 = 20.0;
/// The open sea's floor: a level plane this far under the water (m) from
/// where the shelf reaches it out past the horizon, so every pixel of the
/// sea has a ground behind it and the fog block reads the sea's distance
/// (with nothing behind them it takes the far sea for its horizon band and
/// greys it from some 70 m out). Its tone (linear): the dark of deep water.
const FLOOR_DEPTH: f32 = 3.0;
/// The staging sand's tone against Oceans' own dry sand: a pale beach in
/// the morning sun, as light as the foam sheet's water lies on it under the
/// shallows (at 1 the look's matte ground drew it a dark brown, the wet
/// zone near black and the foam sheet a pale band on it).
const SAND: f32 = 2.6;
const FLOOR: [f32; 3] = [0.035, 0.05, 0.055];
/// The film look's own studio haze (m: where it starts, where it is whole):
/// out past the horizon, so the fog block alone hazes the sea.
const LOOK_HAZE: [f32; 2] = [20_000.0, 120_000.0];

#[derive(Debug, Clone, Copy)]
pub struct Oceans {
    view: F32Param,
    pitch: F32Param,
    fov_h: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    sun: F32Param,
    exposure: F32Param,
    time: F32Param,
    slope: F32Param,
    foam_front: F32Param,
    foam_sink: F32Param,
    floor_depth: F32Param,
    foam_reach: F32Param,
    foam_lace: F32Param,
    foam_fresh: F32Param,
    foam_tone: F32Param,
    fog_floor: F32Param,
    fog_height: F32Param,
    sand: F32Param,
    /// The beach slope, foam placement and link, and the fog the blocks were
    /// last placed for (NaN: not yet); a change places them again.
    placed: [f32; 9],
    /// Frames to wait before placing, so every module has registered its
    /// params.
    wait: u32,
    /// The light the scene was last set up for (NaN: not yet).
    lit_for: [f32; 5],
}

fn knob(kit: &mut PluginContext, name: &str, d: f32, lo: f32, hi: f32, what: &str) -> Result<F32Param, PluginError> {
    Ok(kit.param_f32(ParamDef::f32(&format!("kit.proc_field.oceans_{name}"), d).range(lo, hi).describe(what))?)
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.oceans_view", 0.0)
            .range(0.0, 2.0)
            .step(1.0)
            .describe("0 the oceans' reference view (a standing player at the water's edge), 1 down at the waterline and its foam, 2 low along the water towards the sun side"),
    )?;
    let g = Oceans {
        view,
        pitch: knob(kit, "pitch", PITCH, -20.0, 89.0, "How far the reference view looks down (degrees)")?,
        fov_h: knob(kit, "fov_h", FOV_H, 20.0, 120.0, "The reference view's horizontal field of view (degrees)")?,
        sun_az: knob(kit, "sun_az", SUN_AZ, -180.0, 180.0, "The sun's bearing from the way the player faces (degrees; positive: to the right)")?,
        sun_el: knob(kit, "sun_el", SUN_EL, 2.0, 89.0, "The sun's elevation (degrees; mid-morning)")?,
        sun: knob(kit, "sun", 3.0, 0.0, 20.0, "The sun's strength")?,
        exposure: knob(kit, "exposure", EXPOSURE, 0.05, 4.0, "The picture's exposure")?,
        time: knob(kit, "time_s", TIME_S, 0.0, 600.0, "The moment the waves stand still at (s)")?,
        slope: knob(kit, "slope", oceans::SLOPE, 0.005, 0.3, "The beach's rise per metre under the water's edge")?,
        foam_front: knob(kit, "foam_front", oceans::FOAM_FRONT, -40.0, 10.0, "The foam sheet's front (facing the land) from the waterline (m; negative: out over the shallows)")?,
        foam_sink: knob(kit, "foam_sink", oceans::FOAM_SINK, -1.0, 0.5, "The foam sheet's base from the bed it lies on (m)")?,
        floor_depth: knob(kit, "floor_depth", FLOOR_DEPTH, 0.5, 50.0, "The open sea's level floor under the water (m)")?,
        foam_reach: knob(kit, "foam_reach", oceans::FOAM_REACH, 6.0, 190.0, "How far out the foam sheet's lace reaches (m)")?,
        foam_lace: knob(kit, "foam_lace", oceans::FOAM_LACE, 0.0, 2.0, "The foam sheet's lace width (0 to 2)")?,
        foam_fresh: knob(kit, "foam_fresh", oceans::FOAM_FRESH, 0.0, 2.0, "The foam sheet's fresh froth along its front (0 to 2)")?,
        foam_tone: knob(kit, "foam_tone", 1.0, 0.1, 3.0, "The foam sheet's water (the wet bed's tone) against Oceans' own (1)")?,
        fog_floor: knob(kit, "fog_floor", oceans::FOG_FLOOR, -400.0, 0.0, "Where the distance fog's floor lies under the water (m): the deeper, the thinner the haze over the sea")?,
        fog_height: knob(kit, "fog_height", oceans::FOG_HEIGHT, 0.5, 200.0, "How deep the distance fog's layer is (m: it thins by e every this much over its floor)")?,
        sand: knob(kit, "sand", SAND, 0.1, 3.0, "The staging sand's tone against Oceans' own dry sand (1)")?,
        placed: [f32::NAN; 9],
        wait: 3,
        lit_for: [f32::NAN; 5],
    };
    // Its dynamic sky dome block, as a game installs it: the sky alone,
    // started with the dome's folded photoreal recipe.
    let mut pw = mp::ProcWorld::sky_only().map_err(|e| PluginError(format!("oceans: the sky dome: {e}")))?;
    pw.sky = skydome::photoreal();
    {
        let mut reg = kit.world.res_mut::<ParamRegistry>();
        pw.register_params(&mut reg).map_err(|e| PluginError(format!("oceans: the sky dome: {e}")))?;
    }
    kit.resource(pw);
    kit.system(mp::system());
    kit.resource(g);
    Ok(())
}

fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(v) = reg.value(id).and_then(|like| evani_procedural::studio::coerce(like, v))
    {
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

/// The water's edge for a beach slope: the waterline `WATERLINE` m ahead.
fn edge(slope: f32) -> Edge {
    Edge::new([0.0, -WATERLINE], SHORE_TURN, slope)
}

/// Assemble Oceans from its blocks, set every block's folded recipe and the
/// links' own params, and place the parts.
fn place(world: &mut World, slope: f32, foam: [f32; 2], link: [f32; 4], fog: [f32; 2]) {
    let style = world.try_res::<ProcScene>().map(|s| s.style.clone()).unwrap_or_default();
    let mut problems: Vec<String> = Vec::new();
    let a = {
        let (Some(r), Some(reg)) = (world.try_res::<Registry>(), world.try_res::<ParamRegistry>()) else { return };
        let parent = r.generate(&reg, KEY, &style).map_or(Output::Module, |g| g.output);
        linked::assemble(&r, &reg, KEY, parent, &style, &Options { max_instances: 0, ..Options::default() })
    };
    problems.extend(a.missing.iter().cloned());
    let e = edge(slope);
    {
        let mut reg = world.res_mut::<ParamRegistry>();
        problems.extend(linked::apply_recipes(&mut reg, &a, &style));
        let water = oceans::FOAM_WATER.map(|c| (c * link[3]).min(1.0));
        for (n, v) in e.sea_params(SEA_CENTRE).into_iter().chain(oceans::sea_edge()).chain(oceans::foam_link_with(link[0], link[2], link[1], water)) {
            set(&mut reg, n, v);
        }
        for (n, x) in oceans::FOG {
            set(&mut reg, n, ParamValue::F32(x));
        }
        set(&mut reg, oceans::FOG_HEIGHT_PARAM, ParamValue::F32(fog[1]));
    }
    if let Some(mut log) = world.try_res_mut::<evani_core::overlay::ErrorLog>() {
        for line in &problems {
            log.error(format!("oceans' blocks: {line}"));
        }
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>() {
        s.clear();
        for p in &a.parts {
            if *p == FOAM {
                // On the bed under the shallows, taking its slope.
                let (at, yaw, normal) = e.foam([0.0, 0.0], foam[0], oceans::FOAM_SIZE, foam[1]);
                let k = s.place(p, at);
                if let Some(pl) = s.placements.get_mut(k) {
                    pl.yaw = yaw;
                    pl.normal = normal;
                }
            } else if *p == FOG {
                // Its floor under the water (`oceans::FOG_FLOOR`).
                s.place(p, [0.0, fog[0], 0.0]);
            } else {
                s.place(p, [0.0; 3]);
            }
        }
    }
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<Oceans>();
    let (view, pitch, fov_h, sun_az, sun_el, sun, exposure, time, slope, foam, floor_depth, link, fog, sand) = {
        let reg = world.res::<ParamRegistry>();
        (
            reg.f32(g.view).round().clamp(0.0, 2.0),
            reg.f32(g.pitch),
            reg.f32(g.fov_h),
            reg.f32(g.sun_az),
            reg.f32(g.sun_el),
            reg.f32(g.sun),
            reg.f32(g.exposure),
            reg.f32(g.time),
            reg.f32(g.slope),
            [reg.f32(g.foam_front), reg.f32(g.foam_sink)],
            reg.f32(g.floor_depth),
            [reg.f32(g.foam_reach), reg.f32(g.foam_lace), reg.f32(g.foam_fresh), reg.f32(g.foam_tone)],
            [reg.f32(g.fog_floor), reg.f32(g.fog_height)],
            reg.f32(g.sand),
        )
    };
    let lit = [sun_az, sun_el, sun, exposure, view];
    if lit != g.lit_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // Outdoors, mid-morning: the sun from the right, a little ahead,
        // warm white; the sky's blue as the ambient and in the shadows. The
        // sky is the dome block's (its sun follows the light); the haze is
        // the fog block's.
        let (el, az) = (sun_el.to_radians(), sun_az.to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([el.cos() * az.sin(), el.sin(), -el.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 0.93, 0.84]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(sun));
        set(&mut reg, "render.ambient", ParamValue::Color([0.4, 0.48, 0.64]));
        set(&mut reg, "render.shadow_tint", ParamValue::Color([0.55, 0.66, 1.0]));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.5));
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        set(&mut reg, "sky.follow_light", ParamValue::Bool(true));
        set(&mut reg, "sky.open_below", ParamValue::Bool(true));
        set(&mut reg, "kit.proc_field.facet_floor.on", ParamValue::Bool(false));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.1));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.2));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.4));
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.3));
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(LOOK_HAZE[0]));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(LOOK_HAZE[1]));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(0.6));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(4.0));
        set(&mut reg, "render.camera.near", ParamValue::F32(0.1));
        set(&mut reg, "render.camera.far", ParamValue::F32(30_000.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(60.0));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        drop(reg);
        g.lit_for = lit;
    }
    if g.wait > 0 {
        g.wait -= 1;
    } else {
        let want = [slope, foam[0], foam[1], link[0], link[1], link[2], link[3], fog[0], fog[1]];
        if want != g.placed {
            place(world, slope, foam, link, fog);
            g.placed = want;
        }
    }
    *world.res_mut::<Oceans>() = g;
    // The sea: open water with its edge, standing still at its moment.
    let on = {
        let reg = world.res::<ParamRegistry>();
        !matches!(reg.id("procedural.water.oceans.on").and_then(|id| reg.value(id)), Some(ParamValue::Bool(false)))
    };
    if let Some(sea) = world.try_res::<SeaSurfaces>() {
        if on {
            sea.set(wrapped::ocean_waves_sea(0.0, SEA_CENTRE, SEA_HALF));
        } else {
            sea.clear();
        }
        sea.hold(Some(f64::from(time)));
    }
    let e = edge(slope);
    let stand = [0.0, 0.0];
    let ground = e.ground(stand);
    let aspect = world.try_res::<RenderWorld>().map(|r| r.viewport_css).filter(|v| v[0] > 0.0 && v[1] > 0.0).map_or(ASPECT, |v| v[0] / v[1]);
    let cam = match view as u32 {
        // Down at the waterline and its foam, a step nearer it.
        1 => look([0.6, e.ground([0.6, 3.5 - WATERLINE]) + EYE_M, 3.5 - WATERLINE], 8.0, 38.0, fov_y(45.0, aspect)),
        // Low along the water towards the sun side.
        2 => {
            let p = [1.5, -WATERLINE + 1.0];
            look([p[0], e.ground(p) + 0.9, p[1]], 38.0, 3.0, fov_y(50.0, aspect))
        }
        _ => look([stand[0], ground + EYE_M, stand[1]], 0.0, pitch, fov_y(fov_h, aspect)),
    };
    let bed = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // The bed: one plain plane at the beach's slope through the waterline,
    // the staging under the water's edge (the sea reads it through the
    // water); 1.2 km a side round the waterline.
    let mut f = MeshInstance::new(MeshId::PLANE, [e.waterline[0], 0.0, e.waterline[1]]);
    f.rotation = e.bed_rotation();
    f.scale = [1200.0, 1.0, 1200.0];
    f.material = bed;
    let bed_c = oceans::BED.map(|c| (c * sand).min(1.0));
    f.color = [bed_c[0], bed_c[1], bed_c[2], 1.0];
    rw.draw_mesh(f);
    // The open sea's floor, level, out past the horizon.
    let mut fl = MeshInstance::new(MeshId::PLANE, [0.0, -floor_depth.max(0.1), -WATERLINE]);
    fl.scale = [60_000.0, 1.0, 60_000.0];
    fl.material = bed;
    fl.color = [FLOOR[0] * 2.0, FLOOR[1] * 2.0, FLOOR[2] * 2.0, 1.0];
    rw.draw_mesh(fl);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reference's lens and tilt put the horizon about 29% down the
    /// frame (the picture's), and the waterline ahead in its lower half.
    #[test]
    fn the_reference_view_puts_the_horizon_on_the_upper_third() {
        let fy = fov_y(FOV_H, ASPECT);
        let down = PITCH.to_radians().tan() / (fy * 0.5).to_radians().tan();
        let horizon = 0.5 - 0.5 * down;
        assert!((0.26..0.33).contains(&horizon), "horizon {horizon} of the height down");
        let e = edge(oceans::SLOPE);
        let eye = e.ground([0.0, 0.0]) + EYE_M;
        let below = (eye / WATERLINE).atan().to_degrees() - PITCH;
        let y = 0.5 + 0.5 * below.to_radians().tan() / (fy * 0.5).to_radians().tan();
        assert!((0.55..0.95).contains(&y), "the waterline {y} of the height down");
    }

    /// The player stands on the bed, up the beach from the waterline.
    #[test]
    fn the_player_stands_on_the_beach() {
        let e = edge(oceans::SLOPE);
        assert!(e.ground([0.0, 0.0]) > 0.0);
        assert!(e.ground([0.0, -30.0]) < 0.0);
    }
}
