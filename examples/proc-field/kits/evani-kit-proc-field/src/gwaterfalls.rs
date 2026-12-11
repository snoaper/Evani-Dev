// evani-block slot: mountain 20100
// evani-block feature: gwaterfalls
// The Gothic waterfalls' scene (feature `gwaterfalls`, Evani.commons column
// 201, Gothic Hand-Drawn): in the mountains scene's slot (it turns `mountain`
// on for its modules), its own camera, light, ink and placements.

//! The waterfalls built from their blocks in the Gothic Hand-Drawn style
//! (feature `gwaterfalls`, Evani.commons column 201, 2026-12-04): the
//! procedural library's waterfalls (`water-waterfalls`, art style `WK16`: a
//! stepped cliff of the Rock walls block's beds, the Waterfall sheet's
//! curtains pouring down it, the Clear pool's water in the plunge pool)
//! drawn as a game gets it from its building blocks
//! (catalog/procedural/blocks.json), under its reference picture's camera
//! (a standing player's eye on the pool's shore, level, 60 degrees across)
//! and light (mid-morning sun from one side), in the style's ink.
//!
//! The land, the face, the curtains and the pool are the asset's own output;
//! everything else is a linked block in its folded version, never drawn
//! here: the water splashes and the wave foam where the falls land (parts),
//! the rounded river rocks and the large boulders in and round the pool, the
//! moss on the shelves, the ferns and shrubs on the shores, a birch on the
//! left bluff and pines along the clifftop (copies, at their links' scale
//! ranges), the mountains far off on the left, the clouds, the dynamic sky
//! dome and the distance fog (parts, each in its folded Gothic recipe).
//! A block this build lacks is logged as an error, never drawn as a
//! stand-in.
//!
//! `kit.proc_field.gwaterfalls_view`: 0 the player's eye on the shore (the
//! reference's view), 1 where the main fall lands, 2 the face's beds and
//! the curtain close up, 3 the aerial overview.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{PluginContext, PluginError};
use evani_procedural::compose::Options;
use evani_procedural::{ProcScene, Registry};
use evani_procedural_lib::evani_material_proc as mp;
use evani_procedural_lib::waterfalls_gothic::{Falls, STYLE, WATER_Y};
use evani_procedural_lib::{linked, skydome};
use evani_render::RenderWorld;

const KEY: &str = "water-waterfalls";
const SKY: &str = "sky-dynamic-sky-dome";
const SPLASH: &str = "effects-water-splashes";
const FOAM: &str = "water-wave-foam";
const CLOUDS: &str = "sky-volumetric-looking-clouds";
const MOUNTAINS: &str = "terrain-mountains";
const SEED: u32 = 1;
/// The material the asset lays itself (the waterfall sheet's curtains): the
/// engine's composition has no paint for a heap material, so its own line is
/// a note, not an error.
const LAID_BY_THE_ASSET: &str = "material:water.waterfall";
/// The waterfalls' own blocks (catalog/procedural/blocks.json).
const OWN: [&str; 16] = [
    "rocks-rock-walls",
    "effects-water-splashes",
    "rocks-rounded-river-rocks",
    "material:water.waterfall",
    "material:water.pool.clear",
    "water-wave-foam",
    "rocks-large-boulders",
    "vegetation-moss-patches",
    "trees-birch-trees",
    "trees-pine-trees",
    "vegetation-shrubs",
    "vegetation-ferns",
    "terrain-mountains",
    "sky-volumetric-looking-clouds",
    "sky-dynamic-sky-dome",
    "sky-distance-fog",
];
/// The distance fog: the fog block's own registered params (its folded
/// Gothic recipe is the rest): clear over the pool, a haze by a kilometre.
pub const FOG: [(&str, f32); 2] = [("procedural.sky.distance_fog.start", 90.0), ("procedural.sky.distance_fog.visibility", 1300.0)];
/// The mountains far off past the left bluff: where the massif's origin
/// goes (m), so its slopes fill the gap above the bluff.
const MOUNTAINS_AT: [f32; 3] = [-2400.0, -260.0, -3600.0];

/// The copies the scene lays (block, x, z, yaw degrees, scale; y from the
/// land, a copy on the clifftop at its edge's height). Each block's scale
/// is within its link's range.
const COPIES: &[(&str, f32, f32, f32, f32)] = &[
    // Water-worn stones standing out of the near water, right of the
    // shelf, and round the pool.
    ("rocks-rounded-river-rocks", 3.5, 43.0, 20.0, 1.3),
    ("rocks-rounded-river-rocks", 6.5, 41.0, 75.0, 1.2),
    ("rocks-rounded-river-rocks", 1.0, 39.0, 140.0, 1.25),
    ("rocks-rounded-river-rocks", 8.0, 37.5, 200.0, 1.0),
    ("rocks-rounded-river-rocks", 4.5, 35.0, 260.0, 1.1),
    ("rocks-rounded-river-rocks", -2.0, 33.0, 310.0, 0.9),
    ("rocks-rounded-river-rocks", 10.0, 31.0, 45.0, 1.15),
    ("rocks-rounded-river-rocks", 1.5, 28.0, 100.0, 1.0),
    ("rocks-rounded-river-rocks", -7.0, 27.0, 170.0, 1.0),
    ("rocks-rounded-river-rocks", 13.0, 26.0, 15.0, 1.2),
    ("rocks-rounded-river-rocks", -14.0, 20.0, 230.0, 0.9),
    ("rocks-rounded-river-rocks", 17.0, 33.0, 290.0, 1.1),
    // Large wet boulders on the near-left shelf, in the water and at the
    // bluff's foot and the right shore.
    ("rocks-large-boulders", -6.0, 39.5, 30.0, 0.9),
    ("rocks-large-boulders", -11.0, 33.0, 160.0, 1.1),
    ("rocks-large-boulders", 9.5, 34.0, 110.0, 0.8),
    ("rocks-large-boulders", -19.0, 25.0, 250.0, 1.1),
    ("rocks-large-boulders", 21.0, 24.0, 200.0, 1.0),
    ("rocks-large-boulders", -25.0, 17.0, 60.0, 1.0),
    // Moss on the shelf and the boulders' feet.
    ("vegetation-moss-patches", -4.5, 42.0, 0.0, 1.0),
    ("vegetation-moss-patches", -8.5, 37.0, 70.0, 1.0),
    ("vegetation-moss-patches", -22.0, 22.0, 210.0, 1.0),
    // Ferns along the near-left shelf.
    ("vegetation-ferns", -3.0, 44.5, 10.0, 1.2),
    ("vegetation-ferns", -5.5, 42.5, 120.0, 1.1),
    ("vegetation-ferns", -1.5, 46.5, 230.0, 1.0),
    ("vegetation-ferns", -8.0, 40.5, 300.0, 1.0),
    ("vegetation-ferns", -10.5, 37.5, 40.0, 0.9),
    // Shrubs at the bluff's foot and on the shelf's back.
    ("vegetation-shrubs", -21.0, 27.0, 0.0, 1.0),
    ("vegetation-shrubs", -13.0, 36.0, 200.0, 0.9),
    ("vegetation-shrubs", 24.0, 28.0, 90.0, 1.1),
    // A birch on the left bluff's top, pines along the clifftop behind the falls.
    ("trees-birch-trees", -32.0, 6.0, 0.0, 1.0),
    ("trees-pine-trees", -14.0, -6.0, 0.0, 1.1),
    ("trees-pine-trees", 2.0, -8.0, 80.0, 1.2),
    ("trees-pine-trees", 18.0, -4.0, 160.0, 1.0),
    ("trees-pine-trees", 34.0, -3.0, 240.0, 1.15),
    ("trees-pine-trees", -26.0, 3.0, 300.0, 0.9),
    ("trees-pine-trees", 44.0, -6.0, 30.0, 1.0),
];

#[derive(Debug, Clone, Copy)]
pub struct GWaterfalls {
    view: F32Param,
    eye_x: F32Param,
    eye_z: F32Param,
    eye_yaw: F32Param,
    eye_pitch: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    exposure: F32Param,
    ink: F32Param,
    placed: bool,
    wait: u32,
    lit_for: [f32; 5],
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(&format!("kit.proc_field.gwaterfalls_{name}"), v).range(lo, hi).describe(what);
    let view = kit.param_f32(p("view", 0.0, 0.0, 3.0, "0 the player's eye on the pool's shore (the reference's view), 1 where the main fall lands, 2 the face's beds and the curtain close up, 3 the aerial overview").step(1.0))?;
    let eye_x = kit.param_f32(p("eye_x", 3.0, -60.0, 60.0, "Where the player stands along the pool (m, x)"))?;
    let eye_z = kit.param_f32(p("eye_z", 51.0, 20.0, 100.0, "How far out from the face the player stands (m, z)"))?;
    let eye_yaw = kit.param_f32(p("eye_yaw", -8.0, -90.0, 90.0, "The player's heading off straight at the face (degrees; positive: to the right)"))?;
    let eye_pitch = kit.param_f32(p("eye_pitch", -4.7, -40.0, 40.0, "How far the player looks down (negative: up; degrees)"))?;
    let sun_az = kit.param_f32(p("sun_az", -50.0, -180.0, 180.0, "The sun's bearing off the face's own facing (degrees; negative: from the left)"))?;
    let sun_el = kit.param_f32(p("sun_el", 34.0, 5.0, 89.0, "The sun's elevation (degrees; mid-morning)"))?;
    let exposure = kit.param_f32(p("exposure", 1.0, 0.05, 4.0, "The picture's exposure"))?;
    let ink = kit.param_f32(p("ink", 0.85, 0.0, 1.0, "How dark the style's ink outline is"))?;
    // The dynamic sky dome block, as a game installs it: the sky alone, in
    // the dome's folded Gothic recipe, past the distant mountains.
    let mut pw = mp::ProcWorld::sky_only().map_err(|e| PluginError(format!("gwaterfalls: the sky dome: {e}")))?;
    pw.sky = skydome::gothic();
    pw.sky_radius = 40_000.0;
    {
        let mut reg = kit.world.res_mut::<ParamRegistry>();
        pw.register_params(&mut reg).map_err(|e| PluginError(format!("gwaterfalls: the sky dome: {e}")))?;
    }
    kit.resource(pw);
    kit.system(mp::system());
    kit.resource(GWaterfalls { view, eye_x, eye_z, eye_yaw, eye_pitch, sun_az, sun_el, exposure, ink, placed: false, wait: 3, lit_for: [f32::NAN; 5] });
    Ok(())
}

fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(v) = reg.value(id).and_then(|like| evani_procedural::studio::coerce(like, v))
    {
        let _ = reg.set(id, v);
    }
}

/// A camera at `eye` looking `pitch` degrees down (negative: up) on heading
/// `yaw` (degrees from -z towards +x), a vertical field of view `fov`.
fn look(eye: [f32; 3], yaw: f32, pitch: f32, fov: f32) -> CameraPose {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    let d = [y.sin() * p.cos(), -p.sin(), -y.cos() * p.cos()];
    CameraPose { eye, target: [eye[0] + d[0] * 30.0, eye[1] + d[1] * 30.0, eye[2] + d[2] * 30.0], up: [0.0, 1.0, 0.0], fov_y_deg: fov }
}

/// The vertical field of view that is 60 degrees across at 16:9.
fn fov_y() -> f32 {
    2.0 * ((30f32.to_radians().tan()) * 9.0 / 16.0).atan().to_degrees()
}

/// Where a copy of `block` at (x, z) stands: on the land (the clifftop's
/// ground behind the face); a stone in the pool rests on rubble just under
/// the surface, standing out of the water as the reference's do (the bed
/// itself is 1 to 1.6 m down).
fn ground(f: &Falls, block: &str, x: f32, z: f32) -> f32 {
    let y = f.height(x, z);
    if !f.wet(x, z) {
        return y;
    }
    match block {
        "rocks-rounded-river-rocks" => WATER_Y - 0.16,
        "rocks-large-boulders" => WATER_Y - 0.9,
        _ => y.max(WATER_Y),
    }
}

/// Place the waterfalls, their parts and their copies.
fn place(world: &mut World, eye: [f32; 3], heading: f32) {
    let falls = Falls::new(1.0, SEED);
    let mut problems: Vec<String> = Vec::new();
    let mut placements: Vec<(&'static str, [f32; 3], f32, f32)> = Vec::new();
    let a = {
        let (Some(r), Some(reg)) = (world.try_res::<Registry>(), world.try_res::<ParamRegistry>()) else { return };
        let Some(g) = r.generate(&reg, KEY, STYLE) else { return };
        linked::assemble(&r, &reg, KEY, g.output, STYLE, &Options { seed: SEED, max_instances: 0, ..Options::default() })
    };
    let mut notes: Vec<String> = Vec::new();
    for m in &a.missing {
        let block = m.split(": ").next().unwrap_or("");
        if !OWN.contains(&block) && !m.starts_with("scatter LOD") {
            // A link the Mountains block brings along with its merge (its
            // scree, rocks, forest, grass): the massif is laid far off as a
            // copy here, so its own dressing is its own scene's.
            notes.push(m.clone());
        } else if m.starts_with("scatter LOD") || m.starts_with(LAID_BY_THE_ASSET) {
            notes.push(m.clone());
        } else if m.starts_with(MOUNTAINS) || m.contains("no shader layer draws it yet") || m.contains("layer needs catalogue-material parts") {
            // The massif is laid far off as a copy (below), not merged into
            // the pool's land; a layer the engine can't blend is the scene's
            // moss copies.
            notes.push(m.clone());
        } else {
            problems.push(m.clone());
        }
    }
    let has = |b: &str| world.try_res::<Registry>().is_some_and(|r| r.get(b).is_some());
    for p in &a.parts {
        match *p {
            SPLASH => {
                // Splashes along where each fall lands (the block's own
                // crown is 1.7 m across): a row under the wide main curtain,
                // three under the second.
                for (k, l) in falls.landings.iter().enumerate() {
                    let (n, scale) = [(5, 3.6), (3, 3.0)].get(k).copied().unwrap_or((1, 1.0));
                    let width = [15.0, 8.5].get(k).copied().unwrap_or(0.0);
                    for i in 0..n {
                        let t = if n > 1 { i as f32 / (n - 1) as f32 - 0.5 } else { 0.0 };
                        placements.push((p, [l[0] + t * width * 0.8, WATER_Y, l[2] + 0.3 + 0.5 * (i % 2) as f32], (37.0 * i as f32).to_radians(), scale));
                    }
                }
            }
            FOAM => {
                // The foam spreading over the pool from the falls (the block
                // is a 60 m sheet of streaks): one, centred off the landings.
                let l = falls.landings.first().copied().unwrap_or([0.0, WATER_Y, 4.0]);
                placements.push((p, [l[0] + 6.0, WATER_Y - 0.03, l[2] + 20.0], 0.0, 0.85));
            }
            CLOUDS => {
                for (at, scale) in skydome::gothic_heap_places(heading, eye) {
                    placements.push((p, at, 0.0, scale));
                }
            }
            _ => placements.push((p, [0.0; 3], 0.0, 1.0)),
        }
    }
    if has(MOUNTAINS) {
        placements.push((MOUNTAINS, MOUNTAINS_AT, 0.0, 1.0));
    } else {
        problems.push(format!("{MOUNTAINS}: not compiled into this build, so it isn't drawn"));
    }
    for &(block, x, z, yaw, scale) in COPIES {
        if has(block) {
            placements.push((block, [x, ground(&falls, block, x, z) - 0.03, z], yaw.to_radians(), scale));
        } else {
            problems.push(format!("{block}: not compiled into this build, so no copies are laid"));
        }
    }
    {
        let mut reg = world.res_mut::<ParamRegistry>();
        problems.extend(linked::apply_recipes(&mut reg, &a, STYLE));
        for (n, x) in FOG {
            set(&mut reg, n, ParamValue::F32(x));
        }
        // The clouds block's own Gothic recipe, as the dome lays it.
        for (name, v) in skydome::GOTHIC_CLOUDS {
            set(&mut reg, name, ParamValue::F32(v));
        }
        set(&mut reg, "procedural.sky.volumetric_looking_clouds.field", ParamValue::F32(skydome::GOTHIC_FIELD));
    }
    if let Some(mut log) = world.try_res_mut::<evani_core::overlay::ErrorLog>() {
        for line in &problems {
            log.error(format!("gwaterfalls' blocks: {line}"));
        }
        for line in &notes {
            log.note(format!("gwaterfalls' blocks: {line}"));
        }
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>() {
        s.clear();
        s.style = STYLE.to_owned();
        s.place(KEY, [0.0; 3]);
        for (f, at, yaw, scale) in &placements {
            let k = s.place(f, *at);
            if let Some(p) = s.placements.get_mut(k) {
                p.yaw = *yaw;
                p.scale = *scale;
            }
        }
    }
}

/// The player's eye and heading for the shore view.
fn shore_eye(ex: f32, ez: f32) -> [f32; 3] {
    let falls = Falls::new(1.0, SEED);
    [ex, falls.height(ex, ez).max(WATER_Y) + 1.7, ez]
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<GWaterfalls>();
    let (view, ex, ez, eyaw, epitch, sun_az, sun_el, exposure, ink) = {
        let reg = world.res::<ParamRegistry>();
        (
            reg.f32(g.view).round().clamp(0.0, 3.0),
            reg.f32(g.eye_x),
            reg.f32(g.eye_z),
            reg.f32(g.eye_yaw),
            reg.f32(g.eye_pitch),
            reg.f32(g.sun_az),
            reg.f32(g.sun_el),
            reg.f32(g.exposure),
            reg.f32(g.ink),
        )
    };
    let eye = shore_eye(ex, ez);
    if !g.placed {
        if g.wait == 3 {
            let mut reg = world.res_mut::<ParamRegistry>();
            let _ = evani_procedural::studio::apply(&mut reg);
            drop(reg);
            if let Some(mut s) = world.try_res_mut::<ProcScene>() {
                s.clear();
            }
        }
        if g.wait > 0 {
            g.wait -= 1;
        } else {
            place(world, eye, 180.0 - eyaw);
            g.placed = true;
        }
    }
    let lit = [sun_az, sun_el, exposure, view, ink];
    if lit != g.lit_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // Outdoors, mid-morning: the sun from one side of the face (which
        // looks to +z), a cold white; the sky's cold light as the ambient.
        let (e, az) = (sun_el.to_radians(), (180.0 + sun_az).to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), -e.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([0.94, 0.96, 1.0]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(2.0));
        set(&mut reg, "render.ambient", ParamValue::Color([0.56, 0.6, 0.72]));
        set(&mut reg, "render.shadow_tint", ParamValue::Color([0.55, 0.62, 0.9]));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.5));
        set(&mut reg, "sky.follow_light", ParamValue::Bool(true));
        set(&mut reg, "sky.open_below", ParamValue::Bool(view == 3.0));
        set(&mut reg, "render.clear_color", ParamValue::Color([0.08, 0.09, 0.12]));
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.6));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.3));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.08));
        set(&mut reg, "look.stylizedpbr.spec", ParamValue::F32(0.1));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.08));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        // The haze is the fog block's alone.
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(20_000.0));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(120_000.0));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(0.8));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(6.0));
        set(&mut reg, "render.camera.near", ParamValue::F32(if view == 3.0 { 1.0 } else { 0.15 }));
        set(&mut reg, "render.camera.far", ParamValue::F32(60_000.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(if view == 3.0 { 320.0 } else { 160.0 }));
        // The style's ink: drawn lines on the edges the depth shows and on
        // the creases of the beds.
        set(&mut reg, "fx.outline.enabled", ParamValue::Bool(ink > 0.0));
        set(&mut reg, "fx.outline.thickness", ParamValue::F32(1.05));
        set(&mut reg, "fx.outline.strength", ParamValue::F32(ink));
        set(&mut reg, "fx.outline.crease", ParamValue::F32(0.8));
        set(&mut reg, "fx.outline.depth_sensitivity", ParamValue::F32(5.0));
        set(&mut reg, "fx.outline.color", ParamValue::Color([0.009, 0.011, 0.018]));
        drop(reg);
        g.lit_for = lit;
    }
    *world.res_mut::<GWaterfalls>() = g;
    let fov = fov_y();
    let cam = match view as u32 {
        // Where the main fall lands: from the water's edge, a longer lens.
        1 => look([eye[0] - 6.0, eye[1], eye[2] - 14.0], eyaw - 10.0, 3.0, 22.0),
        // The beds and the main curtain close up, from the pool.
        2 => look([eye[0] - 8.0, eye[1] + 1.0, eye[2] - 22.0], eyaw - 12.0, -24.0, 20.0),
        // The aerial overview: high oblique over the pool.
        3 => look([eye[0], eye[1] + 70.0, eye[2] + 45.0], eyaw, 38.0, fov * 1.4),
        // The player's eye on the shore: level, 60 degrees across.
        _ => look(eye, eyaw, epitch, fov),
    };
    // The sky dome round the camera, as a game keeps its sky.
    if let Some(mut sc) = world.try_res_mut::<ProcScene>()
        && let Some(p) = sc.placements.iter_mut().find(|p| p.feature == SKY)
        && p.position != cam.eye
    {
        p.position = cam.eye;
    }
    world.res_mut::<RenderWorld>().camera = cam;
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_core::App;
    use evani_core::plugin::KitPlugin;

    struct Scene;
    impl KitPlugin for Scene {
        fn name(&self) -> &'static str {
            "proc_field"
        }
        fn build(&self, kit: &mut PluginContext) -> Result<(), PluginError> {
            build(kit)
        }
    }

    /// The scene is made from its blocks: the waterfalls, their parts and
    /// every block's copies are placed, no block is reported missing, and the
    /// player stands on a dry shore.
    #[test]
    fn the_gothic_waterfalls_are_made_from_their_blocks() {
        let mut a = App::new("t").with_module(evani_render::RenderModule::new()).with_module(evani_procedural_lib::module()).with_kit(Scene);
        a.start();
        for _ in 0..6 {
            draw(&mut a.world);
        }
        let s = a.world.res::<ProcScene>();
        let placed: Vec<String> = s.placements.iter().map(|p| p.feature.clone()).collect();
        println!("placed {placed:?}");
        for f in [KEY, SKY, "sky-distance-fog", SPLASH, FOAM, CLOUDS, MOUNTAINS, "rocks-rounded-river-rocks", "rocks-large-boulders", "vegetation-moss-patches", "vegetation-ferns", "vegetation-shrubs", "trees-birch-trees", "trees-pine-trees"] {
            assert!(placed.iter().any(|p| p == f), "{f} placed");
        }
        assert_eq!(s.style, STYLE);
        if let Some(log) = a.world.try_res::<evani_core::overlay::ErrorLog>() {
            assert_eq!(log.error_count(), 0, "{:?}", log.entries().collect::<Vec<_>>());
        }
        let falls = Falls::new(1.0, SEED);
        assert!(!falls.wet(3.0, 51.0), "the player's shore is dry");
    }
}
