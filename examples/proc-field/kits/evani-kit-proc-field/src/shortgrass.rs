// evani-block slot: mountain 60
// evani-block feature: sgrass
// evani-block run: all(feature = "sgrass", not(any(feature = "cave", feature = "flat")))
// evani-block draw: all(feature = "sgrass", not(any(feature = "cave", feature = "flat", feature = "turf", feature = "turf-photoreal", feature = "ameadow")))
// The short grass's scene (feature `sgrass`, the Asset Studio short grass
// session, column 68): in the rolling hills scene's slot (its sky pass).

//! The short grass's live scene (feature `sgrass`, Asset Studio column 68,
//! 2026-11-10): the procedural library's short grass (`vegetation-short-grass`,
//! evani-grass's lawn kind) as a grazed pasture, as a game shows it, from a
//! player standing in the field, under the reference's camera and light: a
//! standing eye (1.7 m), a 60 degree view at 16:9, the horizon on the upper
//! third, a mid-morning sun from the left and a little behind, a light haze
//! in the distance. A scene, not a studio: one level field of the grass's own
//! patch (`wrapped::short_grass_patch`) with its pasture recipe
//! (`wrapped::short_grass_pasture`), the blades round the player and the
//! module's carpet on to the horizon, a plain under the haze past it. It
//! rides in the rolling hills scene's slot (its modules, its sky pass).
//!
//! `kit.proc_field.sgrass_view`: 0 the reference view, 1 the ground at the
//! player's feet (looking down), 2 low along the ground, 3 from the air.
//! `kit.proc_field.sgrass_eye`: 0 uses each view's automatic camera height.
//! Set 0.3 to 5 metres to override the height while keeping its aim.
//! `kit.proc_field.sgrass_style`: the art style's number (24 Cinematic
//! Realism, the pasture; 8 Voxel, column 82; 16 Gothic Hand-Drawn, column
//! 182): the library's recipe for that style (`wrapped::short_grass_recipe`),
//! set again whenever it changes.
//! `kit.proc_field.sgrass_lawn`: in Cinematic Realism, 0 grazed pasture,
//! 1 freshly mown lawn, 2 overgrown lawn, then the remaining numbered
//! variants from `wrapped::lawn_recipe`. The lawn selection persists
//! while another art style is on, without changing that style's grass.
//!
//! Feature `gsgrass` (Evani.commons column 182, 2026-12-03): the same scene
//! in Gothic Hand-Drawn by default, from the reference's cover view (the
//! block shown alone: a standing eye pitched 20 degrees down, 60 degrees
//! across at 16:9, the grass from about 2 m to 50 m and no sky, as column
//! 100 framed the photoreal grass), under a drawing's light: a cold, soft
//! slate key from the left, a broad blue-grey fill, slate shadows and ink
//! outlines on the blades (evani-fx's `outline`, as the Gothic town).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_core::tiers::Tiers;
use evani_procedural_lib::evani_grass::Grass;
use evani_procedural_lib::wrapped::{LAWN_COUNT, lawn_recipe, short_grass_patch, short_grass_recipe};
use evani_render::game_pass::{self, GamePass, PassParam, Stage};
use evani_render::{MeshId, MeshInstance, RenderWorld};

/// The asset's on/off switch (the library's, read by the host).
const ON: &str = "procedural.vegetation.short_grass.on";
/// The field: half its width (m). Its far edge lies a pixel under the
/// horizon from a standing eye.
const FIELD_HALF: f32 = 1500.0;
/// A 60 degree horizontal view at 16:9 as a vertical field of view.
const FOV_Y: f32 = 36.0;
/// The style the scene opens in, and how far its reference view looks down
/// (degrees): Gothic Hand-Drawn's cover view with `gsgrass`, else the
/// pasture's player view with the horizon on the upper third.
#[cfg(feature = "gsgrass")]
const OPEN: (f32, f32) = (16.0, 20.0);
#[cfg(not(feature = "gsgrass"))]
const OPEN: (f32, f32) = (24.0, 4.85);
/// Gothic Hand-Drawn's style number.
const GOTHIC: f32 = 16.0;

#[derive(Debug, Clone, Copy)]
pub struct ShortGrassScene {
    view: F32Param,
    eye: F32Param,
    heading: F32Param,
    pitch: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    exposure: F32Param,
    haze_near: F32Param,
    haze_far: F32Param,
    style: F32Param,
    lawn: F32Param,
    fov: F32Param,
    /// The last applied style and effective lawn, so live tuning persists.
    recipe_for: Option<(f32, usize)>,
    /// The light the scene was last set up for (NaN: not yet).
    lit_for: [f32; 8],
    /// Frames left to set the light again (a tier change puts the effects,
    /// the ink among them, back to the tier's own list).
    again: u32,
    /// Whether the field's patch is with evani-grass, and the frames spent
    /// waiting for its resource.
    grass: bool,
    grass_wait: u32,
}

const SKY_PASS: &str = "proc_field.sgrass_sky";

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| ParamDef::f32(&format!("kit.proc_field.sgrass_{name}"), v).range(lo, hi).describe(what);
    let view = kit.param_f32(p("view", 0.0, 0.0, 3.0, "0 the reference view (a standing player in the field), 1 the ground at the player's feet, 2 low along the ground, 3 from the air").step(1.0))?;
    let eye = kit.param_f32(p("eye", 0.0, 0.0, 5.0, "Camera height in metres, 0 for automatic or 0.3 to 5 to override the current view"))?;
    let heading = kit.param_f32(p("heading", 0.0, -180.0, 180.0, "The player's heading (degrees from -z towards +x)"))?;
    let pitch = kit.param_f32(p("pitch", OPEN.1, -30.0, 60.0, "How far the player looks down (degrees; 4.85: the horizon on the upper third; 20: the cover view, the grass from about 2 m to 50 m with the horizon above the frame)"))?;
    let sun_az = kit.param_f32(p("sun_az", -112.0, -180.0, 180.0, "The sun's bearing from the player's heading (degrees; negative: from the left)"))?;
    let sun_el = kit.param_f32(p("sun_el", 30.0, 5.0, 89.0, "The sun's elevation (degrees; mid-morning)"))?;
    let exposure = kit.param_f32(p("exposure", 0.66, 0.05, 4.0, "The picture's exposure"))?;
    let haze_near = kit.param_f32(p("haze_near", 200.0, 0.0, 20000.0, "Where the distance haze begins (m)"))?;
    let haze_far = kit.param_f32(p("haze_far", 9000.0, 100.0, 100000.0, "Where the haze has hidden the land in the sky's colour (m)"))?;
    let fov = kit.param_f32(p("fov", FOV_Y, 10.0, 90.0, "The reference view's vertical field of view (degrees; 36: 60 degrees across at 16:9, 42: at 3:2)"))?;
    let style = kit.param_f32(p("style", OPEN.0, 1.0, 24.0, "The art style's number: 24 Cinematic Realism (the pasture), 8 Voxel (square columns on a voxel grid), 16 Gothic Hand-Drawn (slate ink and wash, under its own light); any other falls back to Realism").step(1.0))?;
    let lawn = kit.param_f32(p("lawn", 0.0, 0.0, LAWN_COUNT as f32, "Cinematic Realism only: 0 grazed pasture, 1 mown lawn, 2 overgrown lawn, higher numbers select additional lawn recipes").step(1.0))?;
    // The rolling hills scene's sky: clear, deeper blue overhead, brighter
    // towards the sun, fair-weather clouds.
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
    kit.resource(ShortGrassScene { view, eye, heading, pitch, sun_az, sun_el, exposure, haze_near, haze_far, style, lawn, fov, recipe_for: None, lit_for: [f32::NAN; 8], again: 0, grass: false, grass_wait: 0 });
    Ok(())
}

fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(v) = reg.value(id).and_then(|like| evani_procedural::studio::coerce(like, v))
    {
        let _ = reg.set(id, v);
    }
}

/// The style id of an art style's number (8 -> `WK08`).
fn style_id(n: f32) -> String {
    format!("WK{:02}", n.clamp(1.0, 24.0) as u32)
}

/// A camera at `eye` looking `pitch` degrees down on heading `yaw` (degrees
/// from -z towards +x), a vertical field of view `fov`.
fn look(eye: [f32; 3], yaw: f32, pitch: f32, fov: f32) -> CameraPose {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    let d = [y.sin() * p.cos(), -p.sin(), -y.cos() * p.cos()];
    CameraPose { eye, target: [eye[0] + d[0] * 100.0, eye[1] + d[1] * 100.0, eye[2] + d[2] * 100.0], up: [0.0, 1.0, 0.0], fov_y_deg: fov }
}

/// Gothic Hand-Drawn's light (style 16), set over the outdoor light: a cold,
/// soft white key from bearing `az` (degrees from -z towards +x) at
/// elevation `el`, a broad blue-grey fill so the shade between the blades is
/// a slate wash and never black, no sky glow, a slate haze far off, and ink
/// outlines on the near side of the blades' edges.
fn gothic_light(reg: &mut ParamRegistry, az: f32, el: f32, exposure: f32) {
    let (e, a) = (el.to_radians(), az.to_radians());
    set(reg, "render.light.direction", ParamValue::Vec3([e.cos() * a.sin(), e.sin(), -e.cos() * a.cos()]));
    set(reg, "render.light.color", ParamValue::Color([0.9, 0.93, 1.0]));
    set(reg, "render.light.intensity", ParamValue::F32(1.8));
    set(reg, "render.ambient", ParamValue::Color([0.64, 0.68, 0.75]));
    set(reg, "render.shadow_tint", ParamValue::Color([0.7, 0.75, 0.85]));
    set(reg, "render.shadow_tint_strength", ParamValue::F32(0.6));
    set(reg, "render.sky.zenith", ParamValue::Color([0.36, 0.4, 0.47]));
    set(reg, "render.sky.horizon", ParamValue::Color([0.42, 0.46, 0.52]));
    set(reg, "render.sky.ground", ParamValue::Color([0.2, 0.22, 0.26]));
    set(reg, "render.ibl.strength", ParamValue::F32(0.6));
    set(reg, "render.ibl.specular", ParamValue::F32(0.0));
    set(reg, "render.saturation", ParamValue::F32(0.85));
    // A drawing's paper is lighter than the outdoor pasture's exposure.
    set(reg, "render.exposure", ParamValue::F32(exposure * 1.3));
    set(reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.0));
    set(reg, "look.stylizedpbr.spec", ParamValue::F32(0.0));
    set(reg, "look.stylizedpbr.wrap", ParamValue::F32(0.3));
    set(reg, "look.stylizedpbr.fill", ParamValue::F32(0.15));
    set(reg, "render.clear_color", ParamValue::Color([0.4, 0.43, 0.48]));
    set(reg, "kit.proc_field.sgrass_sky.on", ParamValue::Bool(false));
    set(reg, "look.stylizedpbr.haze_near", ParamValue::F32(25.0));
    set(reg, "look.stylizedpbr.haze_far", ParamValue::F32(400.0));
    set(reg, "fx.shadows.distance", ParamValue::F32(60.0));
    // The ink: the near side of every blade's edge, a dark blue-black.
    set(reg, "fx.outline.enabled", ParamValue::Bool(true));
    set(reg, "fx.outline.thickness", ParamValue::F32(1.2));
    set(reg, "fx.outline.strength", ParamValue::F32(0.45));
    set(reg, "fx.outline.crease", ParamValue::F32(0.0));
    set(reg, "fx.outline.depth_sensitivity", ParamValue::F32(3.0));
    set(reg, "fx.outline.color", ParamValue::Color([0.02, 0.024, 0.035]));
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<ShortGrassScene>();
    let (view, eye_height, face, pitch, sun_az, sun_el, exposure, near, far, on, style, lawn, fov) = {
        let reg = world.res::<ParamRegistry>();
        let on = !matches!(reg.id(ON).and_then(|id| reg.value(id)), Some(ParamValue::Bool(false)));
        (reg.f32(g.view).round().clamp(0.0, 3.0), reg.f32(g.eye), reg.f32(g.heading), reg.f32(g.pitch), reg.f32(g.sun_az), reg.f32(g.sun_el), reg.f32(g.exposure), reg.f32(g.haze_near), reg.f32(g.haze_far), on, reg.f32(g.style).round(), reg.f32(g.lawn), reg.f32(g.fov))
    };
    let gothic = style == GOTHIC;
    // A tier change puts the effects back to the tier's own list (the ink
    // off), so the light is set again after one.
    let tier = world.try_res::<Tiers>().map_or(0.0, |t| t.active_index() as f32);
    let lit = [face, sun_az, sun_el, exposure, near, far, style, tier];
    if lit != g.lit_for {
        g.again = 4;
    }
    if g.again > 0 {
        g.again -= 1;
        let mut reg = world.res_mut::<ParamRegistry>();
        if g.lit_for[0].is_nan() {
            let _ = evani_procedural::studio::apply(&mut reg);
            // (The studio is the Material library's: it also sets the
            // library's grass reach and turns the grass's own carpet off.
            // The asset's recipe, set below after it, puts both back as a
            // game has them: column 100's fix.)
            g.recipe_for = None;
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
        set(&mut reg, "kit.proc_field.sgrass_sky.on", ParamValue::Bool(true));
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(near));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(far));
        set(&mut reg, "render.camera.near", ParamValue::F32(0.12));
        set(&mut reg, "render.camera.far", ParamValue::F32(80_000.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(300.0));
        set(&mut reg, "fx.outline.enabled", ParamValue::Bool(false));
        if gothic {
            gothic_light(&mut reg, face + sun_az, sun_el, exposure);
        }
        drop(reg);
        g.lit_for = lit;
    }
    // Apply once after studio setup, then only when a different recipe
    // is requested. In other styles the lawn selector is dormant.
    let lawn = if style == 24.0 { lawn.round() as usize } else { 0 };
    if g.recipe_for != Some((style, lawn)) {
        let recipe = if (1..=LAWN_COUNT).contains(&lawn) {
            lawn_recipe(lawn)
        } else {
            short_grass_recipe(&style_id(style))
        };
        let mut reg = world.res_mut::<ParamRegistry>();
        for (name, v) in recipe {
            set(&mut reg, name, v);
        }
        g.recipe_for = Some((style, lawn));
    }
    // The field's patch with evani-grass, as a game hands it over; taken
    // away again while the asset is switched off.
    if let Some(gr) = world.try_res::<Grass>() {
        if on && !g.grass {
            gr.clear_patches();
            g.grass = gr.add_patch(short_grass_patch([0.0, 0.0], FIELD_HALF, 0.0)).is_some();
        } else if !on && g.grass {
            gr.clear_patches();
            g.grass = false;
        }
    } else if g.grass_wait <= 120 {
        // No grass module yet (or none in this build).
        g.grass_wait += 1;
    }
    *world.res_mut::<ShortGrassScene>() = g;
    let at_height = |automatic| {
        let height = if (0.3..=5.0).contains(&eye_height) { eye_height } else { automatic };
        [0.0, height, 0.0]
    };
    let eye = at_height(1.7 + evani_procedural_lib::wrapped::lawn_camera_lift(lawn));
    let cam = match view as u32 {
        // The ground at the player's feet.
        1 => look(eye, face + 20.0, 50.0, 40.0),
        // Low along the ground.
        2 => look(at_height(0.45), face - 6.0, 1.0, FOV_Y),
        // From the air, as a free-flying camera sees the field.
        3 => look(at_height(30.0), face, 24.0, 50.0),
        _ => look(eye, face, pitch, fov),
    };
    let ground = RenderWorld::material(&world.res::<LookData>(), "grass");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // Past the field: a plain under the haze, in the far sward's green.
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.3, 0.0]);
    f.scale = [120_000.0, 1.0, 120_000.0];
    f.material = ground;
    f.color = if gothic { [0.05, 0.056, 0.068, 1.0] } else { [0.1, 0.17, 0.04, 1.0] };
    rw.draw_mesh(f);
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_core::App;
    use evani_core::plugin::KitPlugin;
    use evani_procedural_lib::wrapped::{short_grass_mown, short_grass_overgrown, short_grass_pasture};

    /// The short grass scene's parameters and sky pass alone.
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
    fn sgrass_sky_pass_checks_clean() {
        let mut a = App::new("t").with_module(evani_render::RenderModule::new()).with_kit(Scene);
        a.start();
        assert_eq!(game_pass::check(&a.world), Ok(1));
    }

    #[test]
    fn eye_override_keeps_pitch_and_returns_to_automatic() {
        let mut app = App::new("t").with_module(evani_render::RenderModule::new()).with_kit(Scene);
        app.start();
        let world = &mut app.world;
        draw(world);
        let original = world.res::<RenderWorld>().camera;
        for (eye, expected) in [(0.3, 0.3), (5.0, 5.0), (0.0, original.eye[1])] {
            world.res_mut::<ParamRegistry>().set_by_name("kit.proc_field.sgrass_eye", ParamValue::F32(eye)).unwrap();
            draw(world);
            let cam = world.res::<RenderWorld>().camera;
            assert_eq!(cam.eye[1], expected);
            let pitch_delta = (cam.target[1] - cam.eye[1]) - (original.target[1] - original.eye[1]);
            assert!(pitch_delta.abs() < 1e-5);
        }
    }

    #[test]
    fn lawn_switches_live_and_preserves_manual_edits_between_switches() {
        const STYLE: &str = "kit.proc_field.sgrass_style";
        const LAWN: &str = "kit.proc_field.sgrass_lawn";
        const HEIGHT: &str = "material.grass.lawn.height";
        let mut app = App::new("t")
            .with_module(evani_render::RenderModule::new())
            .with_module(evani_procedural_lib::evani_grass::GrassModule::new())
            .with_kit(Scene);
        app.start();
        let step = |world: &mut World, name: &str, value: f32| {
            world.res_mut::<ParamRegistry>().set_by_name(name, ParamValue::F32(value)).unwrap();
            draw(world);
            let reg = world.res::<ParamRegistry>();
            reg.value(reg.id(HEIGHT).unwrap()).unwrap()
        };
        let height = |recipe: Vec<(&str, ParamValue)>| recipe.into_iter().find(|(name, _)| *name == HEIGHT).unwrap().1;
        let w = &mut app.world;
        assert_eq!(step(w, STYLE, 24.0), height(short_grass_pasture()));
        assert_eq!(step(w, LAWN, 1.0), height(short_grass_mown()));
        assert_eq!(step(w, HEIGHT, 0.15), ParamValue::F32(0.15));
        assert_eq!(step(w, LAWN, 2.0), height(short_grass_overgrown()));
        assert_eq!(step(w, LAWN, LAWN_COUNT as f32), height(lawn_recipe(LAWN_COUNT)));
        assert_eq!(step(w, STYLE, 8.0), height(short_grass_recipe("WK08")));
        assert_eq!(step(w, HEIGHT, 0.2), ParamValue::F32(0.2));
        assert_eq!(step(w, LAWN, 1.0), ParamValue::F32(0.2));
        assert_eq!(step(w, STYLE, 24.0), height(short_grass_mown()));
        assert_eq!(step(w, LAWN, 0.0), height(short_grass_pasture()));
    }

    /// The pasture recipe names only params evani-grass registers, and the
    /// field's patch is one evani-grass accepts.
    #[test]
    fn pasture_recipe_names_real_params() {
        let names = evani_procedural_lib::evani_grass::params::names();
        for (name, _) in short_grass_pasture() {
            assert!(names.iter().any(|n| n == name), "{name}");
        }
        let g = Grass::default();
        assert_eq!(g.add_patch(short_grass_patch([0.0, 0.0], FIELD_HALF, 0.0)), Some(0));
    }

    /// The voxel recipe names only params evani-grass registers, and the
    /// style numbers name the library's style ids.
    #[test]
    fn voxel_recipe_names_real_params() {
        let names = evani_procedural_lib::evani_grass::params::names();
        for (name, _) in short_grass_recipe("WK08") {
            assert!(names.iter().any(|n| n == name), "{name}");
        }
        assert_eq!(style_id(8.0), "WK08");
        assert_eq!(style_id(24.0), "WK24");
        assert_eq!(short_grass_recipe("WK24"), short_grass_pasture());
    }

    /// The Gothic recipe names only params evani-grass registers, sets every
    /// name the pasture sets (so switching styles leaves nothing behind),
    /// draws no green, and its blades stay within the pasture's budget.
    #[test]
    fn gothic_recipe_names_real_params() {
        let names = evani_procedural_lib::evani_grass::params::names();
        let gothic = short_grass_recipe("WK16");
        for (name, _) in &gothic {
            assert!(names.iter().any(|n| n == name), "{name}");
        }
        let pasture: Vec<&str> = short_grass_pasture().iter().map(|(n, _)| *n).collect();
        assert_eq!(gothic.iter().map(|(n, _)| *n).collect::<Vec<_>>(), pasture);
        assert_ne!(gothic, short_grass_pasture());
        assert_eq!(style_id(GOTHIC), "WK16");
        for (name, v) in &gothic {
            if let ParamValue::Color([r, g, b]) = *v
                && (name.ends_with(".root") || name.ends_with(".tip") || name.ends_with(".soil"))
            {
                assert!(g <= b && g <= r + 0.03, "{name} is slate, not green: {r} {g} {b}");
            }
        }
        let f = |name: &str| match gothic.iter().find(|(n, _)| *n == name) {
            Some((_, ParamValue::F32(v))) => *v,
            _ => 1.0,
        };
        let high = evani_procedural_lib::evani_grass::plan::tier(3).scaled(f("material.grass.blades"), f("material.grass.segments"));
        assert!(high.max_triangles() + 2 <= 500_000, "{} triangles", high.max_triangles());
    }

    /// The voxel columns stay within the landscape budget at the High tier
    /// from any camera: a near or middle column is 7 triangles (the 9
    /// vertices of its strip), a far one 2 (its top).
    #[test]
    fn voxel_columns_fit_the_landscape_budget_at_high() {
        let recipe = short_grass_recipe("WK08");
        let f = |name: &str| match recipe.iter().find(|(n, _)| *n == name) {
            Some((_, ParamValue::F32(v))) => *v,
            _ => 1.0,
        };
        let high = evani_procedural_lib::evani_grass::plan::tier(3).scaled(f("material.grass.blades"), f("material.grass.segments"));
        assert!(high.segs[0] >= 4 && high.segs[1] >= 4, "near and middle columns are whole boxes: {:?}", high.segs);
        let tris = u64::from(high.caps[0]) * 7 + u64::from(high.caps[1]) * 7 + u64::from(high.caps[2]) * 2;
        assert!(tris + 2 <= 500_000, "{tris} triangles");
    }

    /// The pasture's blades stay within the landscape budget at the High
    /// tier from any camera: every bucket full is at most 500,000 triangles
    /// (the carpet under them is two more).
    #[test]
    fn pasture_blades_fit_the_landscape_budget_at_high() {
        let recipe = short_grass_pasture();
        let f = |name: &str| match recipe.iter().find(|(n, _)| *n == name) {
            Some((_, ParamValue::F32(v))) => *v,
            _ => 1.0,
        };
        let high = evani_procedural_lib::evani_grass::plan::tier(3).scaled(f("material.grass.blades"), f("material.grass.segments"));
        assert!(high.max_triangles() + 2 <= 500_000, "{} triangles", high.max_triangles());
    }
}
