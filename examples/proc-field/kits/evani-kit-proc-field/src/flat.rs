// evani-block slot: mountain 110
// evani-block feature: flat
// evani-block run: feature = "flat"
// The flat terrain's scene (feature `flat`, Asset Studio column 80): the open
// plain from a standing player's eye, in the short grass scene's slot.

//! The flat terrain's live scene (feature `flat`, Asset Studio column 80,
//! 2026-11-22): the procedural library's flat terrain (`terrain-flat-terrain`)
//! as the open plain of its reference picture, as a game shows it, from a
//! player standing on it: a standing eye (1.7 m), tilted down about 9
//! degrees, a 60 degree view, the horizon about 74% up the frame, a
//! mid-morning sun from one side and a haze in the distance. A scene, not a
//! studio: the land runs level to a straight horizon (the asset's own
//! `horizon`), level under its grass (its unevenness the grass's own
//! tussocks; see [`BUMPS`]), with worn patches of bare soil (`worn`).
//! Nothing stands on it. It rides in the short grass scene's slot.
//!
//! It is made from its library blocks (2026-11-23, the owner: Flat terrain
//! is built from its parts), each in its folded version, as a game gets them
//! (`evani_procedural_lib::linked`): the scene draws the land itself, so it
//! assembles the asset with its land as its own module's and takes from the
//! assembly its Turf mix (the dark loam dressing the bare land, through the
//! `Composition` the procedural module draws it with, and the short grass
//! laid over the whole land by evani-grass, `flat::Flat::cover`), its
//! dynamic sky dome (installed with its photoreal recipe; no sky pass of its
//! own) and its distance fog (placed on the ground; no haze of its own). A
//! block this build lacks is logged as an error, never drawn as a stand-in.
//! The fog's reach over the plain is the fog block's own params ([`FOG`]);
//! everything else of each block is its folded recipe.
//!
//! `kit.proc_field.flat_view`: 0 the reference view, 1 the ground at the
//! player's feet (looking down), 2 low along the ground, 3 from the air.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{PluginContext, PluginError};
use evani_procedural::compose::Options;
use evani_procedural::{Output, ProcScene, Registry};
use evani_procedural_lib::evani_grass::Grass;
use evani_procedural_lib::evani_material_proc as mp;
use evani_procedural_lib::flat::Flat;
use evani_procedural_lib::{linked, skydome};
use evani_render::RenderWorld;

const ASSET: &str = "terrain-flat-terrain";
const PREFIX: &str = "procedural.terrain.flat_terrain";
/// The plain as the scene sets it: the finely drawn square round the player
/// (m; its cells 0.4 m), how far the land runs on, its gentle bumps and
/// tussocky lumps (m) and its worn patches' share.
///
/// Level under the grass (2026-11-25, round 3): evani-grass lays a patch's
/// carpet flat at its lowest point, so the 0.2 m bumps and 0.1 m lumps (and
/// the blades sunk 3 m in the hollows) put the carpet under the land: the
/// bare loam showed all round the player and the sward began in a hard line
/// 46 m out, where the coarse patches lifted it back over the land. The
/// plain's unevenness is now the grass's own tussocks; its worn patches are
/// bare loam over the carpet.
const SIZE: f32 = if cfg!(feature = "gflat") { 30.0 } else { 80.0 };
const HORIZON: f32 = if cfg!(feature = "gflat") { 1800.0 } else { 9000.0 };
const BUMPS: f32 = 0.0;
const LUMPS: f32 = 0.0;
const WORN: f32 = if cfg!(feature = "gflat") { 0.65 } else { 0.5 };
/// The short grass (the Turf mix's): fine tiles a side round the stand, out
/// to this far each way (m), each with its own height grid (0.2 m between
/// samples); past them coarse patches carry its carpet to the horizon.
const TILES: usize = 3;
const NEAR: f32 = if cfg!(feature = "gflat") { 14.5 } else { 39.0 };
/// The distance fog over the plain: three of the fog block's own registered
/// params, set once at start-up for a 9 km plain under a dome; the rest of
/// the fog is its folded recipe. Live-tunable under their own names.
///
/// Chosen by pictures (2026-11-23, `.evani/shots/flat-from-blocks/`): it
/// starts 40 m out, so the near and middle ground stay clear. Round 3
/// (2026-11-25), with the sward now running unbroken to the horizon: a
/// visibility of 1600 m and 0.2 of it aloft, a light haze along a straight
/// horizon over far ground that keeps its olive and straw (at 300 m the far
/// half of the land dissolved into a grey band and the horizon sank to 72%
/// up the frame; the reference keeps its far ground in sight). At the
/// recipe's 0.4 aloft the same fog greys the whole sky. The folded recipe
/// as it is (48 m, for the fog's own staging) hides the plain 50 m out.
///
/// The Gothic plain (Evani.commons column 234 round 2, 2026-12-07): the
/// fog's longest visibility and none of it aloft, so the far ground keeps
/// its dark slate under a crisp skyline; the pale band over the skyline is
/// the fog's own deeper layer ([`GOTHIC`]).
pub const FOG: [(&str, f32); 3] = if cfg!(feature = "gflat") {
    [("procedural.sky.distance_fog.start", 40.0), ("procedural.sky.distance_fog.visibility", 2000.0), ("procedural.distance_fog.aloft", 0.0)]
} else {
    [("procedural.sky.distance_fog.start", 40.0), ("procedural.sky.distance_fog.visibility", 1600.0), ("procedural.distance_fog.aloft", 0.2)]
};
/// The Gothic plain's blocks as its reference lays them (column 234 round
/// 2), each a registered param of the block itself, set once at start-up and
/// live-tunable under its own name; chosen by pictures and band-by-band
/// measures against the locked reference (`.evani/tmp/col234`).
///
/// The fog: a 15 m layer covering the whole sky, paler along the horizon, so
/// the sky runs from a pale band on the skyline to slate overhead, and a
/// thin mist lying on the far ground from 40 m, so the plain lightens with
/// distance; a fine faint pen line only. The dome: its slate darker
/// overhead, no heaps (a dark one was cut by the frame's edge). The short
/// grass: fewer, broader and longer leaves in strong tufts, each clump one
/// tone, lighter feet (no black blades), a few dry clumps and straw tips,
/// lighter at a low angle far off, its blades drawn 1.3 of the tier's
/// distance; no carpet, since the Turf mix's loam is the ground between the
/// clumps and on to the horizon (the carpet past the blades was the pale
/// streaked strip under the skyline).
const GOTHIC: [(&str, f32); 34] = [
    ("procedural.sky.distance_fog.height", 15.0),
    ("procedural.distance_fog.sky", 1.0),
    ("procedural.distance_fog.horizon", -0.2),
    ("procedural.distance_fog.lie", 0.4),
    ("procedural.distance_fog.lie_start", 40.0),
    ("procedural.distance_fog.lie_height", 5.0),
    ("procedural.distance_fog.ink", 0.16),
    ("procedural.distance_fog.ink_width", 0.8),
    ("procedural.distance_fog.hatch", 0.08),
    ("sky.brightness", 0.037),
    ("sky.cirrus", 1.0),
    ("sky.cloud_coverage", 0.0),
    ("material.grass.distance", 1.3),
    ("material.grass.ao", 0.3),
    ("material.grass.lawn.height", 0.34),
    ("material.grass.lawn.width", 0.026),
    ("material.grass.lawn.density", 480.0),
    ("material.grass.lawn.tuft", 1.0),
    ("material.grass.lawn.clump", 1.0),
    ("material.grass.lawn.clump_tone", 0.4),
    ("material.grass.lawn.patch_light", 0.4),
    ("material.grass.lawn.root_dark", 0.15),
    ("material.grass.lawn.bare", 0.0),
    ("material.grass.lawn.dryness", 0.17),
    ("material.grass.lawn.dry_tips", 0.5),
    ("material.grass.lawn.sheen", 0.45),
    ("material.grass.lawn.fade", 0.65),
    ("render.light.intensity", 2.4),
    ("render.saturation", 0.7),
    ("fx.shadows.distance", 30.0),
    ("look.stylizedpbr.haze_near", 20_000.0),
    ("look.stylizedpbr.haze_far", 120_000.0),
    ("render.camera.near", 0.12),
    ("render.camera.far", 80_000.0),
];
/// The Gothic plain's colours (linear): the fog's pale blue-white, the
/// dome's greyed tint, the grass's lighter foot and its straw, a warm
/// mid-morning sun from the side and a cool skylight.
const GOTHIC_COLORS: [(&str, [f32; 3]); 6] = [
    ("procedural.sky.distance_fog.color", [0.9, 0.94, 1.0]),
    ("sky.tint", [1.0, 0.95, 0.9]),
    ("material.grass.lawn.root", [0.11, 0.12, 0.135]),
    ("material.grass.lawn.dry", [0.55, 0.46, 0.25]),
    ("render.light.color", [1.0, 0.88, 0.70]),
    ("render.ambient", [0.6, 0.66, 0.76]),
];
/// A 60 degree horizontal view at the reference's 1651x953 as a vertical
/// field of view.
const FOV_Y: f32 = 36.87;

#[derive(Debug, Clone, Copy)]
pub struct FlatScene {
    view: F32Param,
    heading: F32Param,
    pitch: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    exposure: F32Param,
    fov: F32Param,
    blades: F32Param,
    /// Whether the plain's params and its blocks were set.
    set: bool,
    /// The light the scene was last set up for (NaN: not yet).
    lit_for: [f32; 4],
    /// Whether the assembly brought the short grass's cover.
    covered: bool,
    /// The land's numbers the grass was last laid for (NaN: not yet), and
    /// the frames spent waiting for the grass's resource.
    grass_for: [f32; 8],
    grass_wait: u32,
    /// The player's eye.
    eye: [f32; 3],
    /// Frames to wait before placing the land, so the library makes it once
    /// with every param already set.
    wait: u32,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(&format!("kit.proc_field.flat_{name}"), v).range(lo, hi).describe(what);
    let view = kit.param_f32(p("view", 0.0, 0.0, 3.0, "0 the reference view (a standing player on the plain), 1 the ground at the player's feet, 2 low along the ground, 3 from the air").step(1.0))?;
    let heading = kit.param_f32(p("heading", 0.0, -180.0, 180.0, "The player's heading (degrees from -z towards +x)"))?;
    let pitch = kit.param_f32(p("pitch", if cfg!(feature = "gflat") { 9.9 } else { 9.1 }, -30.0, 60.0, "How far the player looks down (degrees; 9.1: the horizon 74% up the frame, 9.9: 75.5%)"))?;
    let sun_az = kit.param_f32(p("sun_az", if cfg!(feature = "gflat") { 72.0 } else { -75.0 }, -180.0, 180.0, "The sun's bearing from the player's heading (degrees; negative: from the left)"))?;
    let sun_el = kit.param_f32(p("sun_el", 32.0, 5.0, 89.0, "The sun's elevation (degrees; mid-morning)"))?;
    let exposure = kit.param_f32(p("exposure", if cfg!(feature = "gflat") { 0.9 } else { 0.58 }, 0.05, 4.0, "The picture's exposure"))?;
    let fov = kit.param_f32(p("fov", FOV_Y, 10.0, 90.0, "The reference view's vertical field of view (degrees; 36.87: 60 degrees across at 1651x953)"))?;
    let blades = kit.param_f32(p("blades", 1.0, 0.0, 1.0, "1: the Turf mix's short grass grows on the land; 0: the land alone").step(1.0))?;
    // Its dynamic sky dome block, as a game installs it: the sky alone,
    // started with the dome's folded photoreal recipe.
    let mut pw = mp::ProcWorld::sky_only().map_err(|e| PluginError(format!("flat: the sky dome: {e}")))?;
    pw.sky = if cfg!(feature = "gflat") { skydome::gothic() } else { skydome::photoreal() };
    {
        let mut reg = kit.world.res_mut::<ParamRegistry>();
        pw.register_params(&mut reg).map_err(|e| PluginError(format!("flat: the sky dome: {e}")))?;
    }
    kit.resource(pw);
    kit.system(mp::system());
    // The procedural module draws the land with its links: the Turf mix's
    // dark loam dresses its bare parts.
    kit.resource(evani_procedural_lib::composition());
    kit.resource(Placed::default());
    kit.resource(FlatScene { view, heading, pitch, sun_az, sun_el, exposure, fov, blades, set: false, lit_for: [f32::NAN; 4], covered: false, grass_for: [f32::NAN; 8], grass_wait: 0, eye: [0.0, 1.9, 0.0], wait: 0 });
    Ok(())
}

/// The parts the assembly placed beside the land (the sky dome, the fog).
#[derive(Debug, Clone, Default)]
pub struct Placed(Vec<&'static str>);

fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(v) = reg.value(id).and_then(|like| evani_procedural::studio::coerce(like, v))
    {
        let _ = reg.set(id, v);
    }
}

/// A camera at `eye` looking `pitch` degrees down on heading `yaw` (degrees
/// from -z towards +x), a vertical field of view `fov`.
fn look(eye: [f32; 3], yaw: f32, pitch: f32, fov: f32) -> CameraPose {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    let d = [y.sin() * p.cos(), -p.sin(), -y.cos() * p.cos()];
    CameraPose { eye, target: [eye[0] + d[0] * 100.0, eye[1] + d[1] * 100.0, eye[2] + d[2] * 100.0], up: [0.0, 1.0, 0.0], fov_y_deg: fov }
}

/// The land as its live params have it.
fn land(world: &World) -> Option<(evani_procedural::Values, u64)> {
    let r = world.try_res::<Registry>()?;
    let reg = world.try_res::<ParamRegistry>()?;
    r.values(&reg, ASSET)
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<FlatScene>();
    let (view, face, pitch, sun_az, sun_el, exposure, fov, blades) = {
        let reg = world.res::<ParamRegistry>();
        (reg.f32(g.view).round().clamp(0.0, 3.0), reg.f32(g.heading), reg.f32(g.pitch), reg.f32(g.sun_az), reg.f32(g.sun_el), reg.f32(g.exposure), reg.f32(g.fov), reg.f32(g.blades).round())
    };
    if !g.set {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        // The plain: level ground on to the horizon, gently uneven and
        // lumpy, with worn hollows.
        for (n, v) in [("size", SIZE), ("bumps", BUMPS), ("edge", 0.0), ("horizon", HORIZON), ("lumps", LUMPS), ("worn", WORN)] {
            set(&mut reg, &format!("{PREFIX}.{n}"), ParamValue::F32(v));
        }
        drop(reg);
        // Its blocks: the land is this scene's own drawing, so the asset is
        // assembled with its land as its own module's.
        if cfg!(feature = "gflat") && let Some(mut scene) = world.try_res_mut::<ProcScene>() {
            scene.style = skydome::GOTHIC.to_string();
        }
        let style = world.try_res::<ProcScene>().map(|s| s.style.clone()).unwrap_or_default();
        let a = match (world.try_res::<Registry>(), world.try_res::<ParamRegistry>()) {
            (Some(r), Some(reg)) => Some(linked::assemble(&r, &reg, ASSET, Output::Module, &style, &Options { max_instances: 0, ..Options::default() })),
            _ => None,
        };
        let mut problems: Vec<String> = Vec::new();
        match &a {
            Some(a) => {
                problems.extend(a.missing.iter().cloned());
                let mut reg = world.res_mut::<ParamRegistry>();
                problems.extend(linked::apply_recipes(&mut reg, a, &style));
                // Its own turf off: the land is bare for its Turf mix.
                if let Some(r) = world.try_res::<Registry>()
                    && !linked::draw_from_blocks(&r, &mut reg, ASSET)
                {
                    problems.push(format!("{ASSET}: it can't be told to draw from its blocks, so its own turf would cover them"));
                }
                // The fog's reach over the plain (its own params).
                for (n, v) in FOG {
                    set(&mut reg, n, ParamValue::F32(v));
                }
                if cfg!(feature = "gflat") {
                    for (n, v) in GOTHIC {
                        set(&mut reg, n, ParamValue::F32(v));
                    }
                    for (n, c) in GOTHIC_COLORS {
                        set(&mut reg, n, ParamValue::Color(c));
                    }
                    set(&mut reg, "sky.cloud_volume", ParamValue::Bool(true));
                    set(&mut reg, "material.grass.ground", ParamValue::Bool(false));
                }
                g.covered = a.covers.iter().any(|c| c.block == "vegetation-short-grass");
            }
            None => problems.push(format!("{ASSET}: the procedural library isn't installed, so its blocks can't be assembled")),
        }
        if let Some(mut log) = world.try_res_mut::<evani_core::overlay::ErrorLog>() {
            for line in &problems {
                log.error(format!("flat terrain's blocks: {line}"));
            }
        }
        if let Some(a) = a {
            world.res_mut::<Placed>().0 = a.parts;
        }
        if let Some(mut s) = world.try_res_mut::<ProcScene>() {
            s.clear();
        }
        g.wait = 3;
        g.set = true;
    }
    let lit = [face + sun_az, sun_el, exposure, view];
    if lit != g.lit_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // Outdoors, mid-morning: a warm sun from the player's side, a
        // near-neutral hazy skylight as the ambient, the sky's blue in the
        // shadows (no studio panels). Round 3 (2026-11-25): the sun warmer
        // and the skylight greyer, with the frame's saturation at 0.72, so
        // the sward reads the reference's olive and straw, not lawn green
        // (measured on the middle ground: red to green 0.95 and blue to
        // green 0.61 against the reference's 0.96 and 0.58).
        let (e, az) = (sun_el.to_radians(), (face + sun_az).to_radians());
        // The light's direction is towards the sun; headings are from -z
        // towards +x.
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), -e.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 0.8, 0.58]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(3.4));
        set(&mut reg, "render.ambient", ParamValue::Color([0.52, 0.52, 0.5]));
        set(&mut reg, "render.saturation", ParamValue::F32(0.72));
        set(&mut reg, "render.shadow_tint", ParamValue::Color([0.55, 0.66, 1.0]));
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.4));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.5));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.2));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.1));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.5));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        if cfg!(feature = "gflat") {
            // A warm side sun over a cool skylight: the lit leaves and the
            // loam turn a little warm, the shade stays slate.
            for (n, c) in GOTHIC_COLORS.iter().filter(|(n, _)| n.starts_with("render.")) {
                set(&mut reg, n, ParamValue::Color(*c));
            }
        }
        // The sky is the dome block's (its sun follows the light); the haze
        // is the fog block's: none of the look's own studio haze.
        set(&mut reg, "sky.follow_light", ParamValue::Bool(true));
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(0.6));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(4.0));
        set(&mut reg, "render.camera.near", ParamValue::F32(0.12));
        set(&mut reg, "render.camera.far", ParamValue::F32(80_000.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(if view == 3.0 { 400.0 } else { 120.0 }));
        if cfg!(feature = "gflat") {
            // (The light's own numbers of the Gothic set: its sun, its
            // saturation, no look haze, near shadows for the tufts.)
            for (n, v) in GOTHIC.iter().filter(|(n, _)| n.starts_with("render.") || n.starts_with("look.") || (n.starts_with("fx.") && view != 3.0)) {
                set(&mut reg, n, ParamValue::F32(*v));
            }
        }
        drop(reg);
        g.lit_for = lit;
    }
    if g.wait > 0 {
        g.wait -= 1;
    } else {
        // The land and the parts its assembly brought (the sky dome, the fog
        // on the ground), once every param is set.
        let parts = world.res::<Placed>().0.clone();
        if let Some(mut s) = world.try_res_mut::<ProcScene>()
            && s.placements.is_empty()
        {
            s.place(ASSET, [0.0, 0.0, 0.0]);
            for f in parts {
                s.place(f, [0.0, 0.0, 0.0]);
            }
        }
    }
    // The player's stand and the short grass round it, on the land as its
    // params have it now: laid again whenever the land changes.
    if let Some((v, seed)) = land(world) {
        let key = [v.f("size"), v.f("bumps"), v.f("lumps"), v.f("worn"), v.f("edge"), v.f("horizon"), seed as f32, if g.covered { blades } else { 0.0 }];
        if key != g.grass_for {
            if let Some(gr) = world.try_res::<Grass>() {
                // (The land as the scene's art style draws it: the Gothic
                // plain's worn ground is winding paths the grass leaves bare.)
                let style = world.try_res::<ProcScene>().map(|s| s.style.clone()).unwrap_or_default();
                let l = Flat::styled(&v, seed as u32, &style);
                g.eye = [0.0, l.ground(0.0, 0.0) + 1.7, 0.0];
                gr.clear_patches();
                // The Turf mix's short grass over the whole land.
                if blades >= 0.5 && g.covered {
                    for (patch, n, h) in l.cover(NEAR, TILES, [0.0; 3]) {
                        let _ = gr.add_patch_on(patch, n, &h);
                    }
                }
                g.grass_for = key;
            } else if g.grass_wait <= 120 {
                // No grass module yet (or none in this build): stand the
                // player on the land all the same.
                g.grass_wait += 1;
                g.eye = [0.0, Flat::new(&v, seed as u32).ground(0.0, 0.0) + 1.7, 0.0];
            }
        }
    }
    *world.res_mut::<FlatScene>() = g;
    let cam = match view as u32 {
        // The ground at the player's feet.
        1 => look(g.eye, face + 20.0, 50.0, 40.0),
        // Low along the ground.
        2 => look([g.eye[0], g.eye[1] - 1.25, g.eye[2]], face - 6.0, 1.0, FOV_Y),
        // From the air, as a free-flying camera sees the plain.
        3 => look([g.eye[0], g.eye[1] + 28.0, g.eye[2]], face, 24.0, 50.0),
        _ => look(g.eye, face, pitch, fov),
    };
    world.res_mut::<RenderWorld>().camera = cam;
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_core::App;
    use evani_core::plugin::KitPlugin;

    /// The flat terrain scene's parameters and sky pass alone.
    struct Scene;
    impl KitPlugin for Scene {
        fn name(&self) -> &'static str {
            "proc_field"
        }
        fn build(&self, kit: &mut PluginContext) -> Result<(), PluginError> {
            build(kit)
        }
    }

    /// The scene is made from its blocks: the land and the two parts its
    /// assembly brought (the sky dome, the fog) are placed, the Turf mix's
    /// short grass is a cover, no block is reported missing, the fog's reach
    /// is the fog's own params, and there is no sky pass of its own.
    #[test]
    fn the_scene_is_made_from_its_blocks() {
        let mut a = App::new("t").with_module(evani_render::RenderModule::new()).with_module(evani_procedural_lib::module()).with_kit(Scene);
        a.start();
        for _ in 0..6 {
            draw(&mut a.world);
        }
        let placed: Vec<String> = a.world.res::<ProcScene>().placements.iter().map(|p| p.feature.clone()).collect();
        assert_eq!(placed, vec![ASSET, "sky-dynamic-sky-dome", "sky-distance-fog"]);
        assert!(a.world.res::<FlatScene>().covered, "the Turf mix's short grass is a cover");
        {
            let reg = a.world.res::<ParamRegistry>();
            assert_eq!(reg.id(&format!("{PREFIX}.blocks")).and_then(|id| reg.value(id)), Some(ParamValue::F32(1.0)), "drawn from its blocks");
        }
        if let Some(log) = a.world.try_res::<evani_core::overlay::ErrorLog>() {
            assert_eq!(log.error_count(), 0, "{:?}", log.entries().collect::<Vec<_>>());
        }
        let reg = a.world.res::<ParamRegistry>();
        for (n, v) in FOG {
            let id = reg.id(n);
            assert!(id.is_some(), "{n} is the fog block's own param");
            assert_eq!(id.and_then(|id| reg.value(id)), Some(ParamValue::F32(v)), "{n}");
        }
        assert!(reg.id("kit.proc_field.flat_haze_near").is_none() && reg.id("kit.proc_field.flat_haze_far").is_none(), "no haze of its own");
        drop(reg);
        let gp = a.world.res::<evani_render::game_pass::GamePasses>();
        assert!(gp.pass("proc_field.flat_sky").is_none(), "no sky pass of its own");
        assert!(gp.pass(evani_procedural_lib::fog::PASS).is_some(), "the fog block's pass");
    }

    /// Run as the proof game runs it (the kit's own draw system, frame by
    /// frame): the fog pass gets the placed fog's numbers.
    #[test]
    fn the_fog_reaches_its_pass_in_the_running_scene() {
        let mut a = App::new("t").with_module(evani_render::RenderModule::new()).with_module(evani_procedural_lib::module()).with_kit(crate::ProcFieldKit);
        a.run_headless(20, 1000.0 / 60.0);
        let placed: Vec<String> = a.world.res::<ProcScene>().placements.iter().map(|p| p.feature.clone()).collect();
        assert!(placed.iter().any(|p| p == "sky-distance-fog"), "{placed:?}");
        let gp = a.world.res::<evani_render::game_pass::GamePasses>();
        let d = gp.data(evani_procedural_lib::fog::PASS);
        assert!(d.first().is_some_and(|h| h[3] > 0.5), "the fog pass draws: {d:?}");
        // With the plain's reach (the fog's own params, `FOG`).
        let vis = FOG[1].1;
        assert!(d.get(2).is_some_and(|r| (r[0] - vis).abs() < 1e-3), "the plain's visibility reaches the pass: {d:?}");
        assert!(d.get(1).is_some_and(|r| (r[0] - evani_procedural_lib::fog::density(vis, FOG[0].1)).abs() < 1e-6), "{d:?}");
    }
}
