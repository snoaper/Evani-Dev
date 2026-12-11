// evani-block slot: oaktree 23100
// evani-block feature: gforest
// evani-block beats: pinetree, forest
// The Gothic dense forest's scene (feature `gforest`, Evani.commons column
// 231, Gothic Hand-Drawn), in the pine trees scene's slot; it turns on
// `forest` to reuse its view finder and is drawn in its place.

//! The Gothic dense forest's scene (feature `gforest`, Evani.commons column
//! 231, Gothic Hand-Drawn, 2026-12-04): the procedural library's dense
//! forest cluster (`trees-dense-forest-clusters`) generated in art style
//! WK16, from a player standing inside it, under its locked reference
//! picture's framing: the forest alone (no undergrowth, no open sky), a
//! standing eye (1.7 m), level, a 70 degree view, trunks on every side from
//! about 2 m to the far stand fading into a pale, cold mist; a low
//! mid-morning sun from ahead and to the left lights the trunks' left flanks
//! and drops pale patches on the dark needle floor; the engine's ink outline
//! on every edge.
//!
//! Its block, Pine trees, is laid over the stand's floor by the engine's
//! composition (`linked::assemble`) in its folded Gothic version, never drawn
//! here; a block this build lacks is reported, never faked. The stand point
//! and heading come from the photoreal scene's view finder
//! ([`crate::forest::view_in`]), on the Gothic trees.
//!
//! `kit.proc_field.gforest_view`: 0 the reference view, 1 the near trunks and
//! their lowest boughs, 2 up into the crowns overhead, 3 the needle floor
//! and its fallen twigs close up.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural::compose::Options;
use evani_procedural::{ProcScene, Registry};
use evani_procedural_lib::linked;
use evani_render::RenderWorld;

use crate::forest::{Sight, copy_points, trunk_feet, trunks};

/// The asset the scene shows, its block, and the art style: Gothic
/// Hand-Drawn.
const ASSET: &str = "trees-dense-forest-clusters";
const TREES: &str = "trees-pine-trees";
const STYLE: &str = "WK16";

/// A 70 degree horizontal view at the reference's 1672:941, as a vertical
/// field of view (degrees).
const FOV_Y: f32 = 43.02;
/// The player's eye over the floor (m).
const EYE: f32 = 1.7;
/// The mist the far stand fades into (linear): the reference's pale, cold
/// slate between the far trunks.
const MIST: [f32; 3] = [0.3, 0.315, 0.36];

#[derive(Debug, Clone, Copy)]
pub struct GothicForest {
    view: F32Param,
    heading: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    light: F32Param,
    fill: F32Param,
    exposure: F32Param,
    mist_near: F32Param,
    mist_far: F32Param,
    ink: F32Param,
    line: F32Param,
    depth: F32Param,
    /// The set-up the scene last applied (NaN: not yet), and frames it is
    /// still applied on (a tier change puts the effects back, the ink off).
    set_for: f32,
    again: u32,
    placed: bool,
    wait: u32,
    clear: [f32; 2],
    auto_heading: f32,
    ground: f32,
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| {
        ParamDef::f32(&format!("kit.proc_field.gforest_{name}"), v)
            .range(lo, hi)
            .describe(what)
    };
    let view = kit.param_f32(p("view", 0.0, 0.0, 3.0, "0 the reference view (a player standing inside the forest), 1 the near trunks and their lowest boughs, 2 up into the crowns, 3 the needle floor close up").step(1.0))?;
    let heading = kit.param_f32(p("heading", 0.0, -180.0, 180.0, "The player's heading turned from the most open view's (degrees; positive: to the right)"))?;
    let sun_az = kit.param_f32(p("sun_az", -42.0, -180.0, 180.0, "The sun's bearing from the player's heading (degrees; negative: from the left)"))?;
    let sun_el = kit.param_f32(p("sun_el", 30.0, 5.0, 89.0, "The sun's elevation (degrees; mid-morning)"))?;
    let light = kit.param_f32(p("light", 3.0, 0.0, 8.0, "The sun's strength"))?;
    let fill = kit.param_f32(p("fill", 0.55, 0.0, 2.0, "The cold light under the crowns"))?;
    let exposure = kit.param_f32(p("exposure", 1.25, 0.05, 4.0, "The picture's exposure"))?;
    let mist_near = kit.param_f32(p("mist_near", 0.0, 0.0, 200.0, "Where the mist between the trunks starts (m)"))?;
    let mist_far = kit.param_f32(p("mist_far", 30.0, 1.0, 2000.0, "Where the far stand is all mist (m)"))?;
    let ink = kit.param_f32(p("ink", 0.85, 0.0, 1.0, "How dark the ink outlines are"))?;
    let line = kit.param_f32(p("line", 1.3, 0.0, 4.0, "The ink outline's width (px)"))?;
    let depth = kit.param_f32(p("depth", 4.0, 0.0, 20.0, "How readily the ink draws a step in depth"))?;
    kit.resource(GothicForest {
        view,
        heading,
        sun_az,
        sun_el,
        light,
        fill,
        exposure,
        mist_near,
        mist_far,
        ink,
        line,
        depth,
        set_for: f32::NAN,
        again: 0,
        placed: false,
        wait: 3,
        clear: [0.0; 2],
        auto_heading: 0.0,
        ground: 0.0,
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

/// A camera at `eye` looking `pitch` degrees up on heading `yaw` (degrees
/// from -z towards +x), a vertical field of view `fov`.
fn look(eye: [f32; 3], yaw: f32, pitch: f32, fov: f32) -> CameraPose {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    let d = [y.sin() * p.cos(), p.sin(), -y.cos() * p.cos()];
    CameraPose {
        eye,
        target: [
            eye[0] + d[0] * 100.0,
            eye[1] + d[1] * 100.0,
            eye[2] + d[2] * 100.0,
        ],
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov,
    }
}

/// The most open view anywhere in the inner part of the stand (the Gothic
/// pines stand in groups of three with spreading roots and low fronds, so a
/// clear lane is rarer than among the photoreal pines): what stands at eye
/// height (every copy's boughs, fronds and roots in the eye band, and the
/// trunks), then [`Sight::best_view`] within 55% of the radius of the middle,
/// in from the rim so the stand is all round the eye.
pub fn open_view(points: &[[f32; 3]], feet: &[[f32; 2]], copies: &[evani_procedural::compose::Instance], radius: f32) -> ([f32; 2], f32, f32) {
    let mut sight = Sight::new(radius);
    let band: Vec<[f32; 3]> = points
        .iter()
        .copied()
        .filter(|p| p[1] > Sight::LO / 1.3 && p[1] < Sight::HI / 0.75)
        .collect();
    sight.add_copies(&band, copies);
    for t in trunks(feet, copies) {
        sight.fill(t[0], t[1]);
    }
    // The stand's rim counts as a wall, so the view looks in through the
    // stand, never out past its edge onto open ground.
    let edge = radius - 1.0;
    let n = ((radius + 6.0) / Sight::CELL).ceil() as i32;
    for j in -n..=n {
        for i in -n..=n {
            let (x, z) = (i as f32 * Sight::CELL, j as f32 * Sight::CELL);
            if x * x + z * z > edge * edge {
                sight.fill(x, z);
            }
        }
    }
    sight.best_view((radius * 0.55).clamp(2.0, 22.0))
}

/// Place the stand (its floor and litter) and its block's copies (the
/// engine's composition of its links) in the Gothic style, and find the
/// stand point among the Gothic trees.
fn place(world: &mut World, o: &mut GothicForest) {
    let (a, feet, points, radius, seed) = {
        let (Some(r), Some(reg)) = (
            world.try_res::<Registry>(),
            world.try_res::<ParamRegistry>(),
        ) else {
            return;
        };
        let Some(g) = r.generate(&reg, ASSET, STYLE) else {
            return;
        };
        let (radius, seed) = r
            .values(&reg, ASSET)
            .map_or((36.0, 1), |(v, s)| (v.f("radius"), s as u32));
        let a = linked::assemble(&r, &reg, ASSET, g.output, STYLE, &Options::default());
        let (feet, points) = r.generate(&reg, TREES, STYLE).map_or_else(
            || (Vec::new(), Vec::new()),
            |t| (trunk_feet(&t.output), copy_points(&t.output)),
        );
        (a, feet, points, radius, seed)
    };
    if let Some(mut log) = world.try_res_mut::<evani_core::overlay::ErrorLog>() {
        for line in a.missing.iter().filter(|m| !m.starts_with("scatter LOD")) {
            log.error(format!("Gothic dense forest's blocks: {line}"));
        }
    }
    let (p, heading, _) = open_view(&points, &feet, &a.instances, radius);
    o.clear = p;
    o.auto_heading = heading;
    o.ground = evani_procedural_lib::forest::floor_height(radius, seed, p[0], p[1]);
    if let Some(mut s) = world.try_res_mut::<ProcScene>() {
        s.clear();
        s.style = STYLE.to_string();
        s.place(ASSET, [0.0, 0.0, 0.0]);
        a.place(&mut s, [0.0, 0.0, 0.0]);
    }
    o.placed = true;
}

pub fn draw(world: &mut World) {
    let mut o = *world.res::<GothicForest>();
    let k = {
        let reg = world.res::<ParamRegistry>();
        [
            reg.f32(o.view).round().clamp(0.0, 3.0),
            reg.f32(o.heading),
            reg.f32(o.sun_az),
            reg.f32(o.sun_el),
            reg.f32(o.light),
            reg.f32(o.fill),
            reg.f32(o.exposure),
            reg.f32(o.mist_near),
            reg.f32(o.mist_far),
            reg.f32(o.ink),
            reg.f32(o.line),
            reg.f32(o.depth),
        ]
    };
    let [view, heading, sun_az, sun_el, light, fill, exposure, mn, mf, ink, line, depth] = k;
    let heading = o.auto_heading + heading;
    let key = k
        .iter()
        .enumerate()
        .fold(o.auto_heading, |a, (i, v)| a + v * (1.0 + i as f32 * 0.37))
        + world
            .try_res::<Tiers>()
            .map_or(0.0, |t| t.active_index() as f32 * 13.7);
    if key != o.set_for {
        o.again = 4;
        o.set_for = key;
    }
    if o.again > 0 {
        o.again -= 1;
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        // A still picture holds every effect. Dev scene only.
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A low sun from ahead and to the left, through the crowns: the
        // trunks' left flanks catch it, the floor gets pale patches.
        let (e, az) = (sun_el.to_radians(), (heading + sun_az).to_radians());
        set(
            &mut reg,
            "render.light.direction",
            ParamValue::Vec3([e.cos() * az.sin(), e.sin(), -e.cos() * az.cos()]),
        );
        set(
            &mut reg,
            "render.light.color",
            ParamValue::Color([0.92, 0.95, 1.0]),
        );
        set(&mut reg, "render.light.intensity", ParamValue::F32(light));
        // Under the crowns a cold, even slate light.
        set(
            &mut reg,
            "render.ambient",
            ParamValue::Color([fill * 0.9, fill * 0.95, fill * 1.12]),
        );
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.0));
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        // The sky only lights the stand (never seen): a cold grey.
        set(
            &mut reg,
            "render.sky.zenith",
            ParamValue::Color([0.36, 0.39, 0.46]),
        );
        set(
            &mut reg,
            "render.sky.horizon",
            ParamValue::Color([0.42, 0.44, 0.5]),
        );
        set(
            &mut reg,
            "render.sky.ground",
            ParamValue::Color([0.05, 0.05, 0.07]),
        );
        set(&mut reg, "render.sky.sun_glow", ParamValue::F32(0.0));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.4));
        set(&mut reg, "render.ibl.specular", ParamValue::F32(0.05));
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.8));
        // Matt ink and wash: hardly a glint.
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.05));
        set(&mut reg, "look.stylizedpbr.spec", ParamValue::F32(0.15));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.1));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.3));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        // The reference is near-neutral slate: little colour.
        set(&mut reg, "render.saturation", ParamValue::F32(0.55));
        // The far stand fades into a pale, cold mist (the backdrop's
        // colour), even in distance; the close-ups keep a little.
        let (mn, mf) = if view == 0.0 { (mn, mf) } else { (mn + 6.0, mf + 30.0) };
        set(&mut reg, "render.clear_color", ParamValue::Color(MIST));
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(mn));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(mf));
        set(&mut reg, "look.stylizedpbr.haze_curve", ParamValue::F32(0.0));
        set(&mut reg, "fx.vignette.intensity", ParamValue::F32(0.25));
        // The sun through gaps in the crowns: fairly sharp patches.
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(1.2));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(6.0));
        set(&mut reg, "fx.shadows.strength", ParamValue::F32(0.85));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(70.0));
        // The ink: drawn lines on every edge the depth and the faces show.
        set(&mut reg, "fx.outline.enabled", ParamValue::Bool(ink > 0.0));
        set(&mut reg, "fx.outline.thickness", ParamValue::F32(line));
        set(&mut reg, "fx.outline.strength", ParamValue::F32(ink));
        set(&mut reg, "fx.outline.crease", ParamValue::F32(1.2));
        set(&mut reg, "fx.outline.depth_sensitivity", ParamValue::F32(depth));
        set(
            &mut reg,
            "fx.outline.color",
            ParamValue::Color([0.012, 0.013, 0.02]),
        );
        set(&mut reg, "render.camera.near", ParamValue::F32(0.1));
        set(&mut reg, "render.camera.far", ParamValue::F32(600.0));
    }
    if !o.placed {
        if o.wait > 0 {
            o.wait -= 1;
        } else {
            place(world, &mut o);
        }
    }
    *world.res_mut::<GothicForest>() = o;
    let eye = [o.clear[0], o.ground + EYE, o.clear[1]];
    let cam = match view as u32 {
        // The near trunks and their lowest boughs, a little to the right.
        1 => look(eye, heading + 30.0, 14.0, 38.0),
        // Up into the crowns.
        2 => look(eye, heading, 55.0, FOV_Y),
        // The needle floor and its fallen twigs, a few metres ahead.
        3 => look(eye, heading - 20.0, -38.0, 30.0),
        // The reference: a standing player, level.
        _ => look(eye, heading, 0.0, FOV_Y),
    };
    // Nothing past the stand's rim: what shows through the far trunks is
    // the mist alone (the reference has no open ground beyond the forest).
    world.res_mut::<RenderWorld>().camera = cam;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The real Gothic stand (the library's forest and its folded Gothic
    /// Pine trees): every copy is the Pine trees block and the view finder
    /// finds a stand with an open view among them.
    #[test]
    fn the_gothic_stand_has_an_open_view() {
        let r = evani_procedural_lib::registry();
        let mut reg = ParamRegistry::default();
        assert!(r.register_params(&mut reg).is_ok());
        let Some(g) = r.generate(&reg, ASSET, STYLE) else { panic!("compiled in") };
        let a = linked::assemble(&r, &reg, ASSET, g.output, STYLE, &Options::default());
        assert!(a.instances.iter().all(|i| i.block == TREES));
        let Some(t) = r.generate(&reg, TREES, STYLE) else { panic!("its block") };
        let (feet, points) = (trunk_feet(&t.output), copy_points(&t.output));
        assert!(!feet.is_empty(), "the Gothic group's trunks");
        let (p, h, score) = open_view(&points, &feet, &a.instances, 36.0);
        println!("stand {p:?} heading {h} score {score}, {} copies", a.instances.len());
        assert!(score > 0.0, "no open view found");
    }
}
