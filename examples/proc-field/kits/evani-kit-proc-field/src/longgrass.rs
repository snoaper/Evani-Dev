// evani-block slot: mountain 50
// evani-block feature: lgrass
// evani-block run: all(feature = "lgrass", not(any(feature = "cave", feature = "sgrass")))
// The long grass's scene (feature `lgrass`, Evani.commons column 152): in the
// rolling hills scene's slot (its sky pass), as the short grass's.

//! The long grass's live scene (feature `lgrass`, Evani.commons column 152,
//! 2026-12-01): the procedural library's long grass (`vegetation-long-grass`,
//! evani-grass's meadow kind) as an uncut summer meadow, as a game shows it,
//! shown alone (subject-only framing, a cover) under its reference's camera
//! and light: a standing eye (1.7 m) pitched 20 degrees down, 60 degrees
//! across at the reference's 1672 x 941, so the grass fills the frame from
//! about 2 m ahead along the bottom edge to about 50 m along the top and the
//! horizon and sky stay above it; a mid-morning sun from the left. A scene,
//! not a studio: one level field of the grass's own patch
//! (`wrapped::long_grass_patch`) with its recipe (`wrapped::long_grass_recipe`),
//! the blades round the player and the module's carpet on past them, a plain
//! under the haze past the field. It rides in the rolling hills scene's slot
//! (its modules, its sky pass), as the short grass's scene does.
//!
//! With `lgrass-gothic` (Evani.commons column 191) the same field wears the
//! long grass's Gothic Hand-Drawn recipe (`wrapped::long_grass_gothic`) under
//! a cold, pale, low light from the left, the ground and the haze a dark
//! slate, and the engine's ink outline (`fx.outline`) on the blades' edges.
//!
//! `kit.proc_field.lgrass_view`: 0 the reference view, 1 the grass at the
//! player's feet (looking down), 2 low along the ground through the seed
//! heads, 3 from the air.

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
#[cfg(feature = "lgrass-gothic")]
use evani_core::tiers::Tiers;
use evani_procedural_lib::evani_grass::Grass;
use evani_procedural_lib::wrapped::{long_grass_patch, long_grass_recipe};
use evani_render::game_pass::{self, GamePass, PassParam, Stage};
use evani_render::{MeshId, MeshInstance, RenderWorld};

/// The asset's on/off switch (the library's, read by the host).
const ON: &str = "procedural.vegetation.long_grass.on";
/// The field: half its width (m). Its far edge lies a pixel under the
/// horizon from a standing eye.
const FIELD_HALF: f32 = 1500.0;
/// The reference's view: 60 degrees across at its 1672 x 941 as a vertical
/// field of view, pitched 20 degrees down from a standing eye.
const REF_FOV_Y: f32 = 36.0;
const PITCH: f32 = 20.0;

/// The art style the scene shows the grass in.
#[cfg(not(feature = "lgrass-gothic"))]
const STYLE: &str = evani_procedural::style::REALISM;
#[cfg(feature = "lgrass-gothic")]
const STYLE: &str = evani_procedural_lib::wrapped::GOTHIC;
/// Whether the scene is the Gothic one.
const GOTHIC: bool = cfg!(feature = "lgrass-gothic");

#[derive(Debug, Clone, Copy)]
pub struct LongGrassScene {
    view: F32Param,
    heading: F32Param,
    pitch: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    exposure: F32Param,
    haze_near: F32Param,
    haze_far: F32Param,
    fov: F32Param,
    ink: F32Param,
    line: F32Param,
    depth: F32Param,
    /// Whether the asset's recipe is set (once, after the studio light).
    recipe: bool,
    /// The light the scene was last set up for (NaN: not yet).
    lit_for: [f32; 10],
    /// Whether the field's patch is with evani-grass, and the frames spent
    /// waiting for its resource.
    grass: bool,
    grass_wait: u32,
}

const SKY_PASS: &str = "proc_field.lgrass_sky";

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(&format!("kit.proc_field.lgrass_{name}"), v).range(lo, hi).describe(what);
    let view = kit.param_f32(p("view", 0.0, 0.0, 3.0, "0 the reference view (a standing player looking down at the meadow ahead), 1 the grass at the player's feet, 2 low along the ground through the seed heads, 3 from the air").step(1.0))?;
    let heading = kit.param_f32(p("heading", 0.0, -180.0, 180.0, "The player's heading (degrees from -z towards +x)"))?;
    let pitch = kit.param_f32(p("pitch", PITCH, -30.0, 60.0, "How far the player looks down (degrees; 20: the reference's cover framing, the grass from about 2 m to 50 m with the horizon above the frame)"))?;
    let sun_az = kit.param_f32(p("sun_az", if GOTHIC { -80.0 } else { -68.0 }, -180.0, 180.0, "The sun's bearing from the player's heading (degrees; negative: from the left)"))?;
    let sun_el = kit.param_f32(p("sun_el", if GOTHIC { 24.0 } else { 30.0 }, 5.0, 89.0, "The sun's elevation (degrees; mid-morning)"))?;
    let exposure = kit.param_f32(p("exposure", if GOTHIC { 0.62 } else { 0.39 }, 0.05, 4.0, "The picture's exposure"))?;
    let haze_near = kit.param_f32(p("haze_near", if GOTHIC { 25.0 } else { 200.0 }, 0.0, 20000.0, "Where the distance haze begins (m)"))?;
    let haze_far = kit.param_f32(p("haze_far", if GOTHIC { 260.0 } else { 9000.0 }, 100.0, 100000.0, "Where the haze has hidden the land in the sky's colour (m)"))?;
    let fov = kit.param_f32(p("fov", REF_FOV_Y, 10.0, 90.0, "The reference view's vertical field of view (degrees; 36: 60 degrees across at the reference's 1672 x 941)"))?;
    // The ink (the Gothic scene only): how dark the outlines are, how wide
    // (px) and how readily a step in depth draws one.
    let ink = kit.param_f32(p("ink", if GOTHIC { 0.55 } else { 0.0 }, 0.0, 1.0, "How dark the ink outlines on the blades are (0: none)"))?;
    let line = kit.param_f32(p("line", 1.0, 0.0, 4.0, "The ink outline's width (px)"))?;
    let depth = kit.param_f32(p("depth", 6.0, 0.0, 20.0, "How readily the ink draws a step in depth"))?;
    // The rolling hills scene's sky (views 2 and 3 only; the reference view
    // has none): clear, deeper blue overhead, fair-weather clouds.
    game_pass::add(
        kit,
        GamePass::fullscreen(SKY_PASS, super::hills::SKY_WGSL)
            .at(Stage::AfterOpaque)
            .order(5)
            .reads("scene", "hdr")
            .reads_depth("depth")
            .param(PassParam::color("zenith", [0.3, 0.5, 1.0]).describe("The sky overhead as a share of its colour at the horizon"))
            .param(PassParam::f32("curve", 2.4, 0.5, 8.0).describe("How quickly the sky deepens from the horizon up"))
            .param(PassParam::f32("glow", 0.3, 0.0, 3.0).describe("How much brighter the sky is towards the sun"))
            .param(PassParam::f32("clouds", 0.66, 0.0, 1.2).describe("Where the clouds begin (higher: fewer clouds)")),
    )?;
    kit.resource(LongGrassScene { view, heading, pitch, sun_az, sun_el, exposure, haze_near, haze_far, fov, ink, line, depth, recipe: false, lit_for: [f32::NAN; 10], grass: false, grass_wait: 0 });
    Ok(())
}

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

pub fn draw(world: &mut World) {
    let mut g = *world.res::<LongGrassScene>();
    let (view, face, pitch, sun_az, sun_el, exposure, near, far, on, fov, ink, line, depth) = {
        let reg = world.res::<ParamRegistry>();
        let on = !matches!(reg.id(ON).and_then(|id| reg.value(id)), Some(ParamValue::Bool(false)));
        (reg.f32(g.view).round().clamp(0.0, 3.0), reg.f32(g.heading), reg.f32(g.pitch), reg.f32(g.sun_az), reg.f32(g.sun_el), reg.f32(g.exposure), reg.f32(g.haze_near), reg.f32(g.haze_far), on, reg.f32(g.fov), reg.f32(g.ink), reg.f32(g.line), reg.f32(g.depth))
    };
    // A tier change puts the effects back to the tier's own list (the ink
    // off), so the Gothic scene sets them up again.
    #[cfg(feature = "lgrass-gothic")]
    let tier = world.try_res::<Tiers>().map_or(0.0, |t| t.active_index() as f32);
    #[cfg(not(feature = "lgrass-gothic"))]
    let tier = 0.0;
    let lit = [face, sun_az, sun_el, exposure, near, far, ink, line, depth, tier];
    if lit != g.lit_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        if g.lit_for[0].is_nan() {
            // (The studio is the Material library's: it also sets the
            // library's grass reach and turns the grass's own ground carpet
            // off. The asset's recipe, set below after it, puts both back
            // as a game has them.)
            let _ = evani_procedural::studio::apply(&mut reg);
            g.recipe = false;
        }
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // Outdoors, mid-morning: a warm white sun from the player's left, the
        // sky's blue as the ambient and in the shadows (no studio panels).
        let (e, az) = (sun_el.to_radians(), (face + sun_az).to_radians());
        // The light's direction is towards the sun; headings are from -z
        // towards +x.
        set(&mut reg, "render.light.direction", ParamValue::Vec3([e.cos() * az.sin(), e.sin(), -e.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 0.92, 0.8]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(3.4));
        set(&mut reg, "render.ambient", ParamValue::Color([0.46, 0.55, 0.72]));
        set(&mut reg, "render.shadow_tint", ParamValue::Color([0.55, 0.66, 1.0]));
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        set(&mut reg, "render.sky.zenith", ParamValue::Color([0.3, 0.46, 0.85]));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.66, 0.76, 0.92]));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.3, 0.33, 0.24]));
        set(&mut reg, "render.sky.sun_glow", ParamValue::F32(0.0));
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.4));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.5));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.2));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.1));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.5));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        // The sky: the pale haze colour at the horizon (the backdrop the haze
        // fades the far field into); the sky pass deepens it to blue overhead
        // and lays fair-weather clouds on it.
        set(&mut reg, "render.clear_color", ParamValue::Color([0.52, 0.68, 0.95]));
        set(&mut reg, "kit.proc_field.lgrass_sky.on", ParamValue::Bool(true));
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(near));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(far));
        set(&mut reg, "render.camera.near", ParamValue::F32(0.12));
        set(&mut reg, "render.camera.far", ParamValue::F32(80_000.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(300.0));
        if GOTHIC {
            gothic_light(&mut reg, ink, line, depth);
        }
        drop(reg);
        g.lit_for = lit;
    }
    // The asset's recipe, as a game sets it: once, after the studio light
    // above (so a live change to any of its params afterwards stays).
    if !g.recipe {
        let mut reg = world.res_mut::<ParamRegistry>();
        for (name, v) in long_grass_recipe(STYLE) {
            set(&mut reg, name, v);
        }
        drop(reg);
        g.recipe = true;
    }
    // The field's patch with evani-grass, as a game hands it over; taken
    // away again while the asset is switched off.
    if let Some(gr) = world.try_res::<Grass>() {
        if on && !g.grass {
            gr.clear_patches();
            g.grass = gr.add_patch(long_grass_patch([0.0, 0.0], FIELD_HALF, 0.0)).is_some();
        } else if !on && g.grass {
            gr.clear_patches();
            g.grass = false;
        }
    } else if g.grass_wait <= 120 {
        // No grass module yet (or none in this build).
        g.grass_wait += 1;
    }
    *world.res_mut::<LongGrassScene>() = g;
    let eye = [0.0, 1.7, 0.0];
    let cam = match view as u32 {
        // The grass at the player's feet.
        1 => look(eye, face + 20.0, 50.0, 40.0),
        // Low along the ground, through the seed heads.
        2 => look([0.0, 0.8, 0.0], face - 6.0, 4.0, REF_FOV_Y),
        // From the air, as a free-flying camera sees the field.
        3 => look([0.0, 30.0, 0.0], face, 24.0, 50.0),
        _ => look(eye, face, pitch, fov),
    };
    let ground = RenderWorld::material(&world.res::<LookData>(), "grass");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // Past the field: a plain under the haze, in the far meadow's green.
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.3, 0.0]);
    f.scale = [120_000.0, 1.0, 120_000.0];
    f.material = ground;
    f.color = if GOTHIC { [0.035, 0.04, 0.055, 1.0] } else { [0.1, 0.17, 0.04, 1.0] };
    rw.draw_mesh(f);
}

/// The Gothic Hand-Drawn scene's light, over the outdoor one: a broad,
/// even, cold grey light (a wash drawing's) and a soft pale key from low on
/// the left (the seed heads and the leaves' edges catch it),
/// a slate ambient and shade, no sky (the haze and the ground beyond the
/// field a dark slate), a matt drawing's surfaces, and the ink outline:
/// near-black lines on the blades' edges where they step in depth.
fn gothic_light(reg: &mut ParamRegistry, ink: f32, line: f32, depth: f32) {
    set(reg, "render.light.color", ParamValue::Color([0.95, 0.96, 1.0]));
    set(reg, "render.light.intensity", ParamValue::F32(1.25));
    set(reg, "render.ambient", ParamValue::Color([0.62, 0.65, 0.72]));
    set(reg, "render.shadow_tint", ParamValue::Color([0.5, 0.58, 0.8]));
    set(reg, "render.shadow_tint_strength", ParamValue::F32(0.35));
    set(reg, "render.sky.zenith", ParamValue::Color([0.2, 0.23, 0.3]));
    set(reg, "render.sky.horizon", ParamValue::Color([0.26, 0.29, 0.36]));
    set(reg, "render.sky.ground", ParamValue::Color([0.12, 0.13, 0.17]));
    set(reg, "render.ao.strength", ParamValue::F32(0.6));
    set(reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.05));
    set(reg, "look.stylizedpbr.spec", ParamValue::F32(0.15));
    set(reg, "look.stylizedpbr.wrap", ParamValue::F32(0.2));
    set(reg, "render.ibl.strength", ParamValue::F32(0.35));
    set(reg, "render.ibl.specular", ParamValue::F32(0.05));
    // No sky in the reference view; the far field fades into slate.
    set(reg, "render.clear_color", ParamValue::Color([0.075, 0.085, 0.11]));
    set(reg, "kit.proc_field.lgrass_sky.on", ParamValue::Bool(false));
    // The ink.
    set(reg, "fx.outline.enabled", ParamValue::Bool(ink > 0.0));
    set(reg, "fx.outline.thickness", ParamValue::F32(line));
    set(reg, "fx.outline.strength", ParamValue::F32(ink));
    set(reg, "fx.outline.crease", ParamValue::F32(0.0));
    set(reg, "fx.outline.depth_sensitivity", ParamValue::F32(depth));
    set(reg, "fx.outline.color", ParamValue::Color([0.01, 0.012, 0.02]));
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_core::App;
    use evani_core::plugin::KitPlugin;
    use evani_procedural_lib::wrapped::{long_grass_field, long_grass_meadow};

    /// The long grass scene's parameters and sky pass alone.
    struct Scene;
    impl KitPlugin for Scene {
        fn name(&self) -> &'static str {
            "proc_field"
        }
        fn build(&self, kit: &mut PluginContext) -> Result<(), PluginError> {
            build(kit)
        }
    }

    /// The gate for a kit with game passes: the sky pass is accepted and its
    /// whole WGSL module compiles.
    #[test]
    fn lgrass_sky_pass_checks_clean() {
        let mut a = App::new("t").with_module(evani_render::RenderModule::new()).with_kit(Scene);
        a.start();
        assert_eq!(game_pass::check(&a.world), Ok(1));
    }

    /// The recipe names only params evani-grass registers, each once; its
    /// own part names only the meadow kind's, its field part none of a
    /// kind's; and the field's patch is one evani-grass accepts.
    #[test]
    fn meadow_recipe_names_real_params() {
        let names = evani_procedural_lib::evani_grass::params::names();
        let recipe = long_grass_recipe("WK24");
        for (i, (name, _)) in recipe.iter().enumerate() {
            assert!(names.iter().any(|n| n == name), "{name}");
            assert!(!recipe[..i].iter().any(|(n, _)| n == name), "{name} is set twice");
        }
        assert!(long_grass_meadow().iter().all(|(n, _)| n.starts_with("material.grass.meadow.")));
        assert!(long_grass_field().iter().all(|(n, _)| !n.starts_with("material.grass.meadow.") && !n.starts_with("material.grass.lawn.")));
        let g = Grass::default();
        assert_eq!(g.add_patch(long_grass_patch([0.0, 0.0], FIELD_HALF, 0.0)), Some(0));
    }

    /// The Gothic recipe names only the meadow kind's real params, each
    /// once, keeps the field-wide part, and has no green in it: every colour
    /// is a cold grey (blue at least as strong as green, green no stronger
    /// than red by more than a trace, 0.05).
    #[test]
    fn gothic_recipe_is_real_and_grey() {
        let names = evani_procedural_lib::evani_grass::params::names();
        let recipe = long_grass_recipe(evani_procedural_lib::wrapped::GOTHIC);
        for (i, (name, v)) in recipe.iter().enumerate() {
            assert!(names.iter().any(|n| n == name), "{name}");
            assert!(!recipe[..i].iter().any(|(n, _)| n == name), "{name} is set twice");
            if let ParamValue::Color([r, g, b]) = v {
                assert!(b >= g && g - r <= 0.05, "{name} is not a cold grey: {r} {g} {b}");
            }
        }
        assert!(long_grass_field().iter().all(|(n, _)| recipe.iter().any(|(m, _)| m == n)));
        assert_ne!(evani_procedural_lib::wrapped::long_grass_kind(evani_procedural_lib::wrapped::GOTHIC), long_grass_meadow());
    }

    /// The meadow's blades stay within the landscape budget at the High
    /// tier from any camera: every bucket full is at most 500,000 triangles
    /// (the carpet under them is two more).
    #[test]
    fn meadow_blades_fit_the_landscape_budget_at_high() {
        let recipe = long_grass_recipe("WK24");
        let f = |name: &str| match recipe.iter().find(|(n, _)| *n == name) {
            Some((_, ParamValue::F32(v))) => *v,
            _ => 1.0,
        };
        let high = evani_procedural_lib::evani_grass::plan::tier(3).scaled(f("material.grass.blades"), f("material.grass.segments"));
        assert!(high.max_triangles() + 2 <= 500_000, "{} triangles", high.max_triangles());
    }
}
