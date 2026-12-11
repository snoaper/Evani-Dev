// evani-block slot: mountain 30
// evani-block feature: scree
// evani-block run: all(feature = "scree", not(any(feature = "hills", feature = "cave")))
// The scree slopes' scene (feature `scree`, the Asset Studio scree slopes
// session, column 27): in the mountains scene's slot (it turns `mountain`
// on for its modules), its own camera, light and placements.

//! The scree slopes' live scene (feature `scree`, the Asset Studio scree
//! slopes session, column 27, 2026-11-08; Evani.commons column 95,
//! 2026-11-25): the procedural library's scree slope (`rocks-scree-slopes`)
//! as a game shows it, from a player standing on it, under its locked
//! reference picture's framing: the scree alone (no sky, skyline, wall or
//! plants), a standing eye (1.7 m) on the lower slope looking up the fall
//! line and pitched 20 degrees down from along the slope, a 60 degree view,
//! so the scree fills the frame from about 2 m at its foot to about 40 m at
//! its top; a mid-morning sun from one side, hard shadows in the gaps.
//!
//! Its block, Medium rocks (`catalog/procedural/blocks.json`: "a scree slope
//! is a talus of broken rock blocks", a scatter link), is laid over the
//! slope by the engine's composition (`linked::assemble`) in its folded
//! version, never drawn here; a block this build lacks is reported, never
//! faked. It rides in the mountains scene's slot (`scree` turns `mountain`
//! on for its modules and the camera's raised far plane).
//!
//! Evani.commons column 186, round 1 (2026-12-01): the player looks a
//! little across the slope (heading -10: the fall line rises to the left of
//! the view, so the far scree is furthest at the top right, as in the
//! reference), from the upper edge of the run-out of big blocks at the toe;
//! the library draws its stones in a 76 degree wedge round that heading; the
//! camera's target is 13 m ahead so the shadow box holds the near and middle
//! scree; the sun stands behind the player's left shoulder. Medium rocks are
//! scattered over the slope's bed (its ground), not over the stones on it.
//!
//! `kit.proc_field.scree_view`: 0 the reference view, 1 the stones at the
//! player's feet (looking down), 2 low along the slope, 3 a plan from
//! overhead (the layout).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::compose::Options;
use evani_procedural::{ProcScene, Registry};
use evani_procedural_lib::linked;
use evani_procedural_lib::scree::Slope;
use evani_render::game_pass::{self, GamePass, PassParam, Stage};
use evani_render::{MeshId, MeshInstance, RenderWorld};

const KEY: &str = "rocks-scree-slopes";
const PREFIX: &str = "procedural.rocks.scree_slopes";

/// The scene's slope: width along its foot, its run from the head to the
/// toe and its apron (m): long enough that the player, low on it and
/// looking up it, sees only scree to the top of the frame.
const SIZE: f32 = 120.0;
const LENGTH: f32 = 80.0;
const APRON: f32 = 10.0;

#[derive(Debug, Clone, Copy)]
pub struct Scree {
    view: F32Param,
    gothic: F32Param,
    stand_u: F32Param,
    stand_z: F32Param,
    heading: F32Param,
    pitch: F32Param,
    sun_az: F32Param,
    sun_el: F32Param,
    exposure: F32Param,
    ahead: F32Param,
    radius: F32Param,
    blocks_seed: F32Param,
    /// The view and stand the scene was last set up for, and the light
    /// (NaN: not yet).
    set_for: [f32; 5],
    lit_for: [f32; 4],
    /// The player's eye, and the slope's angle up the player's heading
    /// (degrees).
    eye: [f32; 3],
    rise: f32,
    /// Frames to wait after the slope's params change before placing it,
    /// so the library makes it once, with the player's point already set.
    wait: u32,
}

/// The sky pass (the mountains scene's, column 19): where nothing was
/// drawn, a clear mid-morning sky. The reference view shows none (the scree
/// fills the frame); it stays for the other views.
const SKY_PASS: &str = "proc_field.scree_sky";
const SKY_WGSL: &str = "
fn pass_main(uv: vec2<f32>, px: vec2<f32>) -> vec4<f32> {
    let c = textureSample(scene, samp, uv).rgb;
    let d = textureLoad(depth, vec2<i32>(px), 0);
    if (d > 0.0) { return vec4<f32>(c, 1.0); }
    let r = view_ray(uv);
    let hz = frame.background.rgb;
    let e = clamp(r.y, 0.0, 1.0);
    let t = 1.0 - pow(1.0 - e, param_curve());
    var s = mix(hz, hz * param_zenith(), t);
    let g = max(dot(r, normalize(frame.sun.xyz)), 0.0);
    s = s * (1.0 + param_glow() * pow(g, 5.0) * (1.0 - 0.5 * t));
    return vec4<f32>(s, 1.0);
}
";

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let p = |name: &str, v: f32, lo: f32, hi: f32, what: &str| {
        ParamDef::f32(&format!("kit.proc_field.scree_{name}"), v)
            .range(lo, hi)
            .describe(what)
    };
    let view = kit.param_f32(p("view", 0.0, 0.0, 3.0, "0 the reference view (a standing player on the slope), 1 the stones at the player's feet, 2 low along the slope, 3 a plan from overhead (the layout)").step(1.0))?;
    let gothic = kit.param_f32(p("gothic", 0.0, 0.0, 1.0, "1: draw the Gothic Hand-Drawn slate scree").step(1.0))?;
    let stand_u = kit.param_f32(p(
        "stand_u",
        75.5,
        1.0,
        120.0,
        "How far down from the slope's head the player stands (m, level)",
    ))?;
    let stand_z = kit.param_f32(p(
        "stand_z",
        0.0,
        -60.0,
        60.0,
        "Where along the slope's foot the player stands (m from its middle)",
    ))?;
    let heading = kit.param_f32(p(
        "heading",
        -10.0,
        -90.0,
        90.0,
        "The player's heading off straight up the fall line (degrees; positive: towards +z, the player's left)",
    ))?;
    let pitch = kit.param_f32(p("pitch", 20.0, -30.0, 80.0, "How far the player looks down from along the slope's surface (degrees; 20: the reference's)"))?;
    let sun_az = kit.param_f32(p(
        "sun_az",
        -125.0,
        -180.0,
        180.0,
        "The sun's bearing from the player's heading (degrees; negative: from the left)",
    ))?;
    let sun_el = kit.param_f32(p(
        "sun_el",
        42.0,
        5.0,
        89.0,
        "The sun's elevation (degrees; mid-morning)",
    ))?;
    let exposure = kit.param_f32(p("exposure", 0.54, 0.05, 4.0, "The picture's exposure"))?;
    let ahead = kit.param_f32(p(
        "ahead",
        0.0,
        -20.0,
        40.0,
        "How far up the slope from the player the library's detail is centred (m)",
    ))?;
    let radius = kit.param_f32(p(
        "radius",
        14.0,
        4.0,
        80.0,
        "The library's detail radius round that point (m, the asset's `focus_radius`)",
    ))?;
    let blocks_seed = kit.param_f32(
        p(
            "blocks_seed",
            1.0,
            1.0,
            999.0,
            "The seed the engine's composition scatters the slope's blocks (Medium rocks) with",
        )
        .step(1.0),
    )?;
    game_pass::add(
        kit,
        GamePass::fullscreen(SKY_PASS, SKY_WGSL)
            .at(Stage::AfterOpaque)
            .order(5)
            .reads("scene", "hdr")
            .reads_depth("depth")
            .param(
                PassParam::color("zenith", [0.4, 0.62, 1.0])
                    .describe("The sky overhead as a share of its colour at the horizon"),
            )
            .param(
                PassParam::f32("curve", 2.2, 0.5, 8.0)
                    .describe("How quickly the sky deepens from the horizon up"),
            )
            .param(
                PassParam::f32("glow", 0.25, 0.0, 3.0)
                    .describe("How much brighter the sky is towards the sun"),
            ),
    )?;
    kit.resource(Scree {
        view,
        gothic,
        stand_u,
        stand_z,
        heading,
        pitch,
        sun_az,
        sun_el,
        exposure,
        ahead,
        radius,
        blocks_seed,
        set_for: [f32::NAN; 5],
        lit_for: [f32::NAN; 4],
        eye: [0.0, 30.0, 40.0],
        rise: 0.0,
        wait: 0,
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

/// A camera at `eye` looking `pitch` degrees down on heading `yaw` (degrees
/// from -z towards +x), a vertical field of view `fov`. Its target is
/// [`AIM`] m ahead: the shadow box is centred there, so the stones from the
/// player's feet to the middle distance cast and take sharp shadows.
fn look(eye: [f32; 3], yaw: f32, pitch: f32, fov: f32) -> CameraPose {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    let d = [y.sin() * p.cos(), -p.sin(), -y.cos() * p.cos()];
    CameraPose {
        eye,
        target: [
            eye[0] + d[0] * AIM,
            eye[1] + d[1] * AIM,
            eye[2] + d[2] * AIM,
        ],
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov,
    }
}

/// The slope as the scene sets it (the asset's own layout, for the stand).
fn slope(world: &World) -> Option<Slope> {
    let r = world.try_res::<Registry>()?;
    let reg = world.try_res::<ParamRegistry>()?;
    let (v, seed) = r.values(&reg, KEY)?;
    Some(Slope::new(&v, seed as u32))
}

/// A 60 degree horizontal view at the reference's 1651:953 as a vertical
/// field of view.
const FOV_Y: f32 = 36.87;

/// The heading straight up the fall line (the slope falls towards +x), as
/// [`look`]'s yaw.
const UPHILL: f32 = -90.0;

/// The width of the wedge round the player's heading the library draws its
/// stones in (degrees): the 60 degree view and a margin (the wedge opens
/// from 3 m behind the player).
const CONE: f32 = 76.0;

/// How far ahead of the eye the camera's target is (m): the middle of the
/// shadow box.
const AIM: f32 = 13.0;

/// The scree's block placements (the engine's composition of its links),
/// added once after the slope itself is placed.
fn place_blocks(world: &mut World, seed: u32) {
    let style = world
        .try_res::<ProcScene>()
        .map(|s| s.style.clone())
        .unwrap_or_default();
    let a = {
        let (Some(r), Some(reg)) = (
            world.try_res::<Registry>(),
            world.try_res::<ParamRegistry>(),
        ) else {
            return;
        };
        // Over the slope's ground (its bed, the lattice the library draws):
        // the link's density is per square metre of ground, and the stones
        // lying on the bed are not more ground.
        let Some((v, s)) = r.values(&reg, KEY) else {
            return;
        };
        let bed = evani_procedural::Output::Mesh(Slope::new(&v, s as u32).grid());
        linked::assemble(
            &r,
            &reg,
            KEY,
            bed,
            &style,
            &Options {
                seed,
                ..Options::default()
            },
        )
    };
    if !a.missing.is_empty()
        && let Some(mut log) = world.try_res_mut::<evani_core::overlay::ErrorLog>()
    {
        for line in &a.missing {
            log.error(format!("scree slopes' blocks: {line}"));
        }
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>() {
        a.place(&mut s, [0.0, 0.0, 0.0]);
    }
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<Scree>();
    let (view, gothic, u, z, heading, pitch, sun_az, sun_el, exposure, ahead, radius, blocks) = {
        let reg = world.res::<ParamRegistry>();
        (
            reg.f32(g.view).round().clamp(0.0, 3.0),
            reg.f32(g.gothic),
            reg.f32(g.stand_u),
            reg.f32(g.stand_z),
            reg.f32(g.heading),
            reg.f32(g.pitch),
            reg.f32(g.sun_az),
            reg.f32(g.sun_el),
            reg.f32(g.exposure),
            reg.f32(g.ahead),
            reg.f32(g.radius),
            reg.f32(g.blocks_seed).round().max(1.0),
        )
    };
    // The camera's yaw: positive headings turn towards +z (the player's left).
    let yaw = UPHILL - heading;
    // The heading moves the library's wedge of stones too.
    let key = [u, z, ahead + blocks * 100.0, radius + heading * 1000.0, gothic];
    let gothic = gothic >= 0.5;
    let lit = [heading, sun_az, sun_el, exposure];
    if key != g.set_for || lit != g.lit_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, &format!("{PREFIX}.size"), ParamValue::F32(SIZE));
        set(
            &mut reg,
            &format!("{PREFIX}.length"),
            ParamValue::F32(LENGTH),
        );
        set(&mut reg, &format!("{PREFIX}.apron"), ParamValue::F32(APRON));
        set(&mut reg, &format!("{PREFIX}.curve"), ParamValue::F32(0.0));
        drop(reg);
        // The stand: `u` m down from the head, `z` along the slope; the
        // library's own player focus `ahead` m up the slope from it (every
        // stone drawn round it). Until the library can say where the slope
        // lies, try again next frame.
        let Some(sl) = slope(world) else { return };
        let x = sl.head().0 + u;
        g.eye = [x, sl.ground(x, z) + 1.7, z];
        // The slope's rise up the player's heading, over a few metres ahead.
        let h = yaw.to_radians();
        let (dx, dz) = (h.sin(), -h.cos());
        let run = 6.0;
        g.rise = ((sl.ground(x + dx * run, z + dz * run) - sl.ground(x, z)) / run)
            .atan()
            .to_degrees();
        let mut reg = world.res_mut::<ParamRegistry>();
        set(
            &mut reg,
            &format!("{PREFIX}.focus_x"),
            ParamValue::F32(x - ahead),
        );
        set(&mut reg, &format!("{PREFIX}.focus_z"), ParamValue::F32(z));
        set(
            &mut reg,
            &format!("{PREFIX}.focus_radius"),
            ParamValue::F32(radius),
        );
        // The stones in the wedge the player looks into.
        set(
            &mut reg,
            &format!("{PREFIX}.focus_heading"),
            ParamValue::F32(heading),
        );
        set(
            &mut reg,
            &format!("{PREFIX}.focus_cone"),
            ParamValue::F32(CONE),
        );
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // Outdoors, mid-morning: a white sun from one side, the sky's cool
        // light as the ambient and in the shadows (no studio panels).
        let (e, az) = (sun_el.to_radians(), (yaw + sun_az).to_radians());
        // The light's direction is towards the sun; the camera's heading is
        // from -z towards +x.
        set(
            &mut reg,
            "render.light.direction",
            ParamValue::Vec3([e.cos() * az.sin(), e.sin(), -e.cos() * az.cos()]),
        );
        set(
            &mut reg,
            "render.light.color",
            ParamValue::Color([1.0, 0.98, 0.95]),
        );
        set(&mut reg, "render.light.intensity", ParamValue::F32(3.4));
        set(
            &mut reg,
            "render.ambient",
            ParamValue::Color(if gothic { [0.24, 0.27, 0.33] } else { [0.5, 0.55, 0.64] }),
        );
        set(
            &mut reg,
            "render.shadow_tint",
            ParamValue::Color([0.62, 0.68, 0.9]),
        );
        set(&mut reg, "render.sky.studio", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.studio", ParamValue::F32(0.0));
        set(
            &mut reg,
            "render.sky.zenith",
            ParamValue::Color([0.3, 0.46, 0.85]),
        );
        set(
            &mut reg,
            "render.sky.horizon",
            ParamValue::Color([0.66, 0.76, 0.92]),
        );
        set(
            &mut reg,
            "render.sky.ground",
            ParamValue::Color([0.3, 0.3, 0.3]),
        );
        set(&mut reg, "render.sky.sun_glow", ParamValue::F32(0.0));
        set(&mut reg, "render.ao.strength", ParamValue::F32(1.0));
        set(
            &mut reg,
            "render.shadow_tint_strength",
            ParamValue::F32(0.4),
        );
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.2));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.05));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.45));
        set(&mut reg, "render.exposure", ParamValue::F32(exposure));
        set(
            &mut reg,
            "render.clear_color",
            ParamValue::Color(if gothic { [0.09, 0.105, 0.13] } else { [0.6, 0.8, 1.1] }),
        );
        set(
            &mut reg,
            "kit.proc_field.scree_sky.on",
            ParamValue::Bool(!gothic),
        );
        // Hard shadows in the gaps: a small sun and a short, sharp shadow map.
        set(
            &mut reg,
            "look.stylizedpbr.pcss_light_deg",
            ParamValue::F32(0.3),
        );
        set(
            &mut reg,
            "look.stylizedpbr.pcss_search",
            ParamValue::F32(2.0),
        );
        set(
            &mut reg,
            "look.stylizedpbr.haze_near",
            ParamValue::F32(400.0),
        );
        set(
            &mut reg,
            "look.stylizedpbr.haze_far",
            ParamValue::F32(20000.0),
        );
        set(&mut reg, "render.camera.near", ParamValue::F32(0.15));
        set(&mut reg, "render.camera.far", ParamValue::F32(4000.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(26.0));
        drop(reg);
        if key != g.set_for {
            if let Some(mut s) = world.try_res_mut::<ProcScene>() {
                s.clear();
            }
            g.wait = 3;
        }
        g.set_for = key;
        g.lit_for = lit;
        *world.res_mut::<Scree>() = g;
    }
    if g.wait > 0 {
        g.wait -= 1;
        *world.res_mut::<Scree>() = g;
    } else if world
        .try_res::<ProcScene>()
        .is_some_and(|s| s.placements.is_empty())
    {
        // One straight slope, and its blocks over it.
        if let Some(mut s) = world.try_res_mut::<ProcScene>() {
            s.style = if gothic { "WK16" } else { evani_procedural::REALISM }.to_owned();
            s.place(KEY, [0.0, 0.0, 0.0]);
        }
        // The Gothic generator already places the linked slate at scree scale.
        if !gothic {
            place_blocks(world, blocks as u32);
        }
    }
    let cam = match view as u32 {
        // The stones at the player's feet.
        1 => look(g.eye, yaw + 25.0, 48.0, 38.0),
        // Low along the slope.
        2 => look(
            [g.eye[0], g.eye[1] - 1.1, g.eye[2]],
            yaw - 4.0,
            2.0 - g.rise,
            FOV_Y,
        ),
        // A plan from overhead: the layout round the player's stand.
        3 => CameraPose {
            eye: [g.eye[0], g.eye[1] + 30.0, g.eye[2]],
            target: [g.eye[0], g.eye[1], g.eye[2] - 0.01],
            up: [0.0, 0.0, -1.0],
            fov_y_deg: 50.0,
        },
        // Pitched down from along the slope as it rises ahead.
        _ => look(g.eye, yaw, pitch - g.rise, FOV_Y),
    };
    let ground = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    // The ground on past the slope's toe, just under it.
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.05, 0.0]);
    f.scale = [8_000.0, 1.0, 8_000.0];
    f.material = ground;
    f.color = [0.2, 0.2, 0.2, 1.0];
    rw.draw_mesh(f);
    if view == 3.0 {
        // The stand, marked.
        let mut m = MeshInstance::new(MeshId::CUBE, g.eye);
        m.scale = [1.5, 6.0, 1.5];
        m.color = [1.0, 0.0, 0.8, 1.0];
        rw.draw_mesh(m);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use evani_core::App;
    use evani_core::plugin::KitPlugin;

    /// The scree scene's parameters and sky pass alone.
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
    fn scree_sky_pass_checks_clean() {
        let mut a = App::new("t")
            .with_module(evani_render::RenderModule::new())
            .with_kit(Scene);
        a.start();
        assert_eq!(game_pass::check(&a.world), Ok(1));
    }
}
