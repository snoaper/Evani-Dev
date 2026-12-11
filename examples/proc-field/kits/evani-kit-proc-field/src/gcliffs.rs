// evani-block slot: mountain 20300
// evani-block feature: gcliffs
// The Gothic cliffs' scene (feature `gcliffs`, Evani.commons column 203,
// Gothic Hand-Drawn): in the mountains scene's slot (it turns `mountain` on
// for its modules), its own two cameras, light, ink and placements.

//! The cliffs built from their blocks in the Gothic Hand-Drawn style
//! (feature `gcliffs`, Evani.commons column 203, 2026-12-04): the procedural
//! library's cliffs (`terrain-cliffs`, art style `WK16`: a limestone cliff
//! line whose face is the Rock walls block's own beds) drawn as a game gets
//! it from its building blocks (catalog/procedural/blocks.json), under its
//! two-view reference picture's cameras and light (mid-morning sun from one
//! side, a light haze in the distance), in the style's ink.
//!
//! The land and the face are the asset's own output (the walls and the
//! limestone inside it); everything else is a linked block in its folded
//! version, never drawn here:
//!
//! * the scree slope (`rocks-scree-slopes`, a part) lies against the foot of
//!   the face, its own Gothic slate talus, sized to the face with its own
//!   params (no wall of its own: the cliff is the wall);
//! * the large boulders (`rocks-large-boulders`) are the composition's
//!   scattered copies, at the link's density and scale range, those that
//!   fall on the ground below the face kept (the reference's blocks below
//!   the face; the composition laid over the whole land would bury it in
//!   thousands of heaps);
//! * the short grass (`vegetation-short-grass`, the Turf mix's) is a cover
//!   evani-grass lays over the soil, in the grass's folded Gothic recipe;
//! * the dynamic sky dome and the distance fog are parts, each with its
//!   folded Gothic recipe.
//!
//! A block this build lacks is logged as an error, never drawn as a
//! stand-in.
//!
//! `kit.proc_field.gcliffs_view`: 0 the aerial overview (the reference's
//! left panel), 1 the player's eye at the cliff's foot (the right panel), 2
//! a close-up of the face's beds, 3 the ground at the player's feet.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{PluginContext, PluginError};
use evani_procedural::compose::{Instance, Options};
use evani_procedural::{ProcScene, Registry};
use evani_procedural_lib::cliffs_gothic::{Cliff, EDGE, STYLE};
use evani_procedural_lib::evani_grass::{Grass, Kind, Patch};
use evani_procedural_lib::evani_material_proc as mp;
use evani_procedural_lib::scree::Slope;
use evani_procedural_lib::{linked, skydome};
use evani_render::RenderWorld;

const KEY: &str = "terrain-cliffs";
const SCREE: &str = "rocks-scree-slopes";
const SCREE_P: &str = "procedural.rocks.scree_slopes";
const BOULDERS: &str = "rocks-large-boulders";
const SKY: &str = "sky-dynamic-sky-dome";
const SEED: u32 = 1;
/// The scree against the face: its middle along the cliff (m, x), its width
/// along the foot and run out (m), its steepness (rise per m).
const SCREE_AT: f32 = 4.0;
const SCREE_SIZE: f32 = 92.0;
const SCREE_RUN: f32 = 15.0;
const SCREE_SLOPE: f32 = 0.6;
/// Where the scree's head meets the face (m in front of the edge).
const SCREE_HEAD: f32 = 1.6;
/// The boulders kept: below the face, on the foot's ground, in front of the
/// scree's toe and out to here (m in front of the edge), at most this many.
const BOULDER_BAND: [f32; 2] = [13.0, 40.0];
const BOULDER_MAX: usize = 9;
/// The distance fog over the cliff country: the fog block's own registered
/// params (its folded Gothic recipe is the rest): clear for the first 60 m,
/// a light haze by a kilometre.
pub const FOG: [(&str, f32); 2] = [("procedural.sky.distance_fog.start", 60.0), ("procedural.sky.distance_fog.visibility", 1100.0)];
/// The grass tiles (m): plan squares over the land round both cameras.
const TILE: f32 = 40.0;
const TILES_X: [f32; 2] = [-80.0, 80.0];
const TILES_Z: [f32; 2] = [EDGE - 40.0, EDGE + 80.0];

#[derive(Debug, Clone, Copy)]
pub struct GCliffs {
    view: F32Param,
    air_yaw: F32Param,
    air_pitch: F32Param,
    air_dist: F32Param,
    eye_x: F32Param,
    eye_z: F32Param,
    eye_yaw: F32Param,
    eye_pitch: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    exposure: F32Param,
    ink: F32Param,
    placed: bool,
    grass: bool,
    wait: u32,
    lit_for: [f32; 5],
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(&format!("kit.proc_field.gcliffs_{name}"), v).range(lo, hi).describe(what);
    let view = kit.param_f32(p("view", 0.0, 0.0, 3.0, "0 the aerial overview (the reference's left panel), 1 the player's eye at the cliff's foot (the right panel), 2 the face's beds close up, 3 the ground at the player's feet").step(1.0))?;
    let air_yaw = kit.param_f32(p("air_yaw", 30.0, -180.0, 180.0, "The aerial camera's heading (degrees from -z towards +x)"))?;
    let air_pitch = kit.param_f32(p("air_pitch", 45.0, 5.0, 89.0, "The aerial camera's pitch down (degrees)"))?;
    let air_dist = kit.param_f32(p("air_dist", 92.0, 20.0, 600.0, "The aerial camera's distance from the face's middle (m)"))?;
    let eye_x = kit.param_f32(p("eye_x", 3.0, -100.0, 100.0, "Where the player stands along the cliff (m, x)"))?;
    let eye_z = kit.param_f32(p("eye_z", 27.0, 5.0, 120.0, "How far in front of the face the player stands (m)"))?;
    let eye_yaw = kit.param_f32(p("eye_yaw", -4.0, -90.0, 90.0, "The player's heading off straight at the face (degrees; positive: to the right)"))?;
    let eye_pitch = kit.param_f32(p("eye_pitch", -9.0, -40.0, 40.0, "How far the player looks down (negative: up; degrees)"))?;
    let sun_az = kit.param_f32(p("sun_az", 55.0, -180.0, 180.0, "The sun's bearing off the face's own facing (degrees; negative: from the left)"))?;
    let sun_el = kit.param_f32(p("sun_el", 38.0, 5.0, 89.0, "The sun's elevation (degrees; mid-morning)"))?;
    let exposure = kit.param_f32(p("exposure", 1.05, 0.05, 4.0, "The picture's exposure"))?;
    let ink = kit.param_f32(p("ink", 0.85, 0.0, 1.0, "How dark the style's ink outline is"))?;
    // The dynamic sky dome block, as a game installs it: the sky alone, in
    // the dome's folded Gothic recipe.
    let mut pw = mp::ProcWorld::sky_only().map_err(|e| PluginError(format!("gcliffs: the sky dome: {e}")))?;
    pw.sky = skydome::gothic();
    {
        let mut reg = kit.world.res_mut::<ParamRegistry>();
        pw.register_params(&mut reg).map_err(|e| PluginError(format!("gcliffs: the sky dome: {e}")))?;
    }
    kit.resource(pw);
    kit.system(mp::system());
    kit.resource(GCliffs { view, air_yaw, air_pitch, air_dist, eye_x, eye_z, eye_yaw, eye_pitch, sun_az, sun_el, exposure, ink, placed: false, grass: false, wait: 3, lit_for: [f32::NAN; 5] });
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

/// The scree's placement: its head against the face at [`SCREE_AT`], its
/// fall line out from the face (+z), on the foot's ground. (origin, yaw).
fn scree_spot(world: &World, cliff: &Cliff) -> Option<([f32; 3], f32)> {
    let r = world.try_res::<Registry>()?;
    let reg = world.try_res::<ParamRegistry>()?;
    let (v, seed) = r.values(&reg, SCREE)?;
    let s = Slope::new(&v, seed as u32);
    let (hx, _) = s.head();
    // A quarter turn: the slope's +x (downhill) onto the world's +z.
    let yaw = -std::f32::consts::FRAC_PI_2;
    let head_z = EDGE + SCREE_HEAD;
    let z0 = head_z - hx;
    let toe_x = SCREE_RUN * 0.5;
    let toe = cliff.height(SCREE_AT, z0 + toe_x);
    Some(([SCREE_AT, toe - s.ground(toe_x, 0.0) - 0.25, z0], yaw))
}

/// Place the cliffs, their parts and their copies.
fn place(world: &mut World) {
    let cliff = Cliff::new(1.0, SEED);
    let mut problems: Vec<String> = Vec::new();
    let mut placements: Vec<(&'static str, [f32; 3], f32, f32)> = Vec::new();
    let a = {
        let (Some(r), Some(reg)) = (world.try_res::<Registry>(), world.try_res::<ParamRegistry>()) else { return };
        let Some(g) = r.generate(&reg, KEY, STYLE) else { return };
        linked::assemble(&r, &reg, KEY, g.output, STYLE, &Options { seed: SEED, max_instances: 6000, ..Options::default() })
    };
    for m in &a.missing {
        if !m.starts_with("scatter LOD") {
            problems.push(m.clone());
        }
    }
    let scree = scree_spot(world, &cliff);
    for p in &a.parts {
        if *p == SCREE {
            match scree {
                Some((at, yaw)) => placements.push((p, at, yaw, 1.0)),
                None => problems.push(format!("{SCREE}: its slope can't be laid out")),
            }
        } else {
            placements.push((p, [0.0; 3], 0.0, 1.0));
        }
    }
    // The boulders below the face: copies on the foot's ground in front of
    // the scree's toe, the nearest to the face first, spread along it.
    let mut below: Vec<Instance> = a
        .instances
        .iter()
        .filter(|i| i.block == BOULDERS)
        .filter(|i| {
            let (x, z) = (i.position[0], i.position[2]);
            let d = z - EDGE;
            x.abs() < 52.0 && d > BOULDER_BAND[0] && d < BOULDER_BAND[1] && !cliff.on_top(x, z) && (i.position[1] - cliff.height(x, z)).abs() < 1.0
        })
        .copied()
        .collect();
    below.sort_by(|p, q| p.position[2].total_cmp(&q.position[2]));
    let mut kept: Vec<Instance> = Vec::new();
    for i in below {
        if kept.len() >= BOULDER_MAX {
            break;
        }
        if kept.iter().all(|k| (k.position[0] - i.position[0]).hypot(k.position[2] - i.position[2]) > 9.0) {
            kept.push(i);
        }
    }
    for i in &kept {
        placements.push((i.block, i.position, i.yaw, i.scale));
    }
    if !a.instances.iter().any(|i| i.block == BOULDERS) {
        problems.push(format!("{BOULDERS}: no copies laid"));
    }
    {
        let mut reg = world.res_mut::<ParamRegistry>();
        problems.extend(linked::apply_recipes(&mut reg, &a, STYLE));
        for (n, x) in FOG {
            set(&mut reg, n, ParamValue::F32(x));
        }
    }
    if let Some(mut log) = world.try_res_mut::<evani_core::overlay::ErrorLog>() {
        for line in &problems {
            log.error(format!("gcliffs' blocks: {line}"));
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

/// The short grass over the soil round both cameras: the land's height on
/// each tile, the grass sunk out of sight on the rock and on the scree.
fn lay_grass(world: &World, scree: Option<([f32; 3], f32)>) -> bool {
    let Some(gr) = world.try_res::<Grass>() else { return false };
    let cliff = Cliff::new(1.0, SEED);
    gr.clear_patches();
    let cos_rock = 40f32.to_radians().cos();
    let n = 129usize;
    let mut z = TILES_Z[0];
    while z < TILES_Z[1] {
        let mut x = TILES_X[0];
        while x < TILES_X[1] {
            let (min, max) = ([x, z], [x + TILE, z + TILE]);
            let mut h = Vec::with_capacity(n * n);
            for j in 0..n {
                for i in 0..n {
                    let px = min[0] + TILE * i as f32 / (n - 1) as f32;
                    let pz = min[1] + TILE * j as f32 / (n - 1) as f32;
                    let y = cliff.height(px, pz);
                    // The scree's bed covers the foot from the face to its toe.
                    let on_scree = scree.is_some_and(|(at, _)| (px - at[0]).abs() < SCREE_SIZE * 0.5 && pz > EDGE && pz < EDGE + SCREE_HEAD + SCREE_RUN);
                    let ok = cliff.normal(px, pz)[1] >= cos_rock && !on_scree;
                    h.push(if ok { y + 0.005 } else { y - 3.0 });
                }
            }
            let patch = Patch::new(Kind::Lawn, min, max).feather(0.0);
            let _ = gr.add_patch_on(patch, n, &h);
            x += TILE;
        }
        z += TILE;
    }
    true
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<GCliffs>();
    let (view, ay, ap, ad, ex, ez, eyaw, epitch, sun_az, sun_el, exposure, ink) = {
        let reg = world.res::<ParamRegistry>();
        (
            reg.f32(g.view).round().clamp(0.0, 3.0),
            reg.f32(g.air_yaw),
            reg.f32(g.air_pitch),
            reg.f32(g.air_dist),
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
    if !g.placed {
        if g.wait == 3 {
            let mut reg = world.res_mut::<ParamRegistry>();
            let _ = evani_procedural::studio::apply(&mut reg);
            // The scree sized to the face, with no wall of its own.
            set(&mut reg, &format!("{SCREE_P}.size"), ParamValue::F32(SCREE_SIZE));
            set(&mut reg, &format!("{SCREE_P}.length"), ParamValue::F32(SCREE_RUN));
            set(&mut reg, &format!("{SCREE_P}.slope"), ParamValue::F32(SCREE_SLOPE));
            set(&mut reg, &format!("{SCREE_P}.cliff"), ParamValue::F32(0.0));
            set(&mut reg, &format!("{SCREE_P}.apron"), ParamValue::F32(3.0));
            set(&mut reg, &format!("{SCREE_P}.curve"), ParamValue::F32(0.0));
            set(&mut reg, &format!("{SCREE_P}.focus_radius"), ParamValue::F32(40.0));
            drop(reg);
            if let Some(mut s) = world.try_res_mut::<ProcScene>() {
                s.clear();
            }
        }
        if g.wait > 0 {
            g.wait -= 1;
        } else {
            place(world);
            g.placed = true;
        }
    }
    if g.placed && !g.grass {
        let cliff = Cliff::new(1.0, SEED);
        g.grass = lay_grass(world, scree_spot(world, &cliff));
    }
    let lit = [sun_az, sun_el, exposure, view, ink];
    if lit != g.lit_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // Outdoors, mid-morning: the sun from one side of the face (which
        // looks to +z), a cold white; the sky's cold light as the ambient.
        let (e, az) = (sun_el.to_radians(), (180.0 + sun_az).to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), -e.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([0.96, 0.97, 1.0]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(2.2));
        set(&mut reg, "render.ambient", ParamValue::Color([0.58, 0.61, 0.72]));
        set(&mut reg, "render.shadow_tint", ParamValue::Color([0.55, 0.62, 0.9]));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.5));
        set(&mut reg, "sky.follow_light", ParamValue::Bool(true));
        set(&mut reg, "sky.open_below", ParamValue::Bool(view == 0.0));
        set(&mut reg, "render.clear_color", ParamValue::Color([0.08, 0.09, 0.12]));
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.6));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.3));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.05));
        set(&mut reg, "look.stylizedpbr.spec", ParamValue::F32(0.08));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.08));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        // The haze is the fog block's alone.
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(20_000.0));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(120_000.0));
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(0.8));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(6.0));
        let ground = view == 1.0 || view == 3.0;
        set(&mut reg, "render.camera.near", ParamValue::F32(if ground { 0.15 } else { 1.0 }));
        set(&mut reg, "render.camera.far", ParamValue::F32(60_000.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(if ground { 140.0 } else { 320.0 }));
        // The grass needs no carpet of its own: the land is under it.
        set(&mut reg, "material.grass.ground", ParamValue::Bool(false));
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
    *world.res_mut::<GCliffs>() = g;
    // The face's middle and the player's stand on the foot's ground.
    let mid = [5.0, 9.0, EDGE + 4.0];
    let cam = match view as u32 {
        1 | 3 => {
            let cliff = Cliff::new(1.0, SEED);
            let (x, z) = (ex, EDGE + ez);
            let eye = [x, cliff.height(x, z) + 1.7, z];
            if view == 1.0 { look(eye, eyaw, epitch, 60.0) } else { look(eye, eyaw + 20.0, 40.0, 60.0) }
        }
        // The beds close up: a long lens from the foot.
        2 => look([ex, 12.0, EDGE + 30.0], eyaw - 10.0, -8.0, 18.0),
        // The aerial overview: high oblique, the whole cliff line in frame.
        _ => {
            let (y, p) = (ay.to_radians(), ap.to_radians());
            let d = [y.sin() * p.cos(), -p.sin(), -y.cos() * p.cos()];
            let eye = [mid[0] - d[0] * ad, mid[1] - d[1] * ad, mid[2] - d[2] * ad];
            look(eye, ay, ap, 60.0)
        }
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

    /// The scene is made from its blocks: the cliffs, the scree, the sky
    /// dome, the fog and boulders below the face are placed, no block is
    /// reported missing, and every boulder kept is on the foot's ground.
    #[test]
    fn the_gothic_cliffs_are_made_from_their_blocks() {
        let mut a = App::new("t").with_module(evani_render::RenderModule::new()).with_module(evani_procedural_lib::module()).with_kit(Scene);
        a.start();
        for _ in 0..6 {
            draw(&mut a.world);
        }
        let s = a.world.res::<ProcScene>();
        let placed: Vec<String> = s.placements.iter().map(|p| p.feature.clone()).collect();
        println!("placed {placed:?}");
        for f in [KEY, SCREE, SKY, "sky-distance-fog", BOULDERS] {
            assert!(placed.iter().any(|p| p == f), "{f} placed");
        }
        assert_eq!(s.style, STYLE);
        if let Some(log) = a.world.try_res::<evani_core::overlay::ErrorLog>() {
            assert_eq!(log.error_count(), 0, "{:?}", log.entries().collect::<Vec<_>>());
        }
        let cliff = Cliff::new(1.0, SEED);
        for p in s.placements.iter().filter(|p| p.feature == BOULDERS) {
            assert!(!cliff.on_top(p.position[0], p.position[2]), "{:?}", p.position);
        }
    }
}
