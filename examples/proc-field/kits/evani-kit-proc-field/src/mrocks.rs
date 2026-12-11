// evani-block slot: pebbles 10
// evani-block feature: mrocks
// evani-block run: all(feature = "mrocks", not(feature = "jrocks"))
// The medium rocks' scene (feature `mrocks`, the Asset Studio medium rocks
// session, column 23; it turns on `pebbles` and with it the floor pass).

//! The medium rocks' live scene (feature `mrocks`, the Asset Studio medium
//! rocks session, column 23, 2026-11-07): the procedural library's medium
//! rocks (`rocks-medium-rocks`) in the engine's realism studio under their
//! reference picture's camera and light (a studio group of five broken
//! rocks of different stone, a three-quarter view from above, a soft key
//! light from the upper left, soft shadows going right, a neutral grey sweep
//! behind), so they can be tuned and shot beside the reference. Adapted
//! from the pebbles' scene (src/pebbles.rs), whose floor pass it shares.
//!
//! `kit.proc_field.mrocks_view`: 0 the reference's view, 1 a close-up of
//! the sandstone and the quartz (the stepped bedding, the breaks), 2 low
//! along the ground (where the rocks meet the floor).
//!
//! The floor's contact shadow and its smooth sweep are this scene's own game
//! pass (`kit.proc_field.mrocks_floor.*`, see FLOOR_WGSL).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_render::game_pass::{self, GamePass, PassParam, Stage};
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct MediumRocks {
    view: F32Param,
    yaw: F32Param,
    aim: F32Param,
    el: F32Param,
    dist: F32Param,
    fov: F32Param,
    sun: F32Param,
    floor: Vec3Param,
    gothic: F32Param,
    /// The view the scene was last set up for (NaN: not yet).
    set_for: f32,
}

/// The floor's colour by default (drawn at twice it): a neutral studio grey.
const FLOOR: [f32; 3] = [0.32, 0.315, 0.334];

/// The reference view: heading (degrees from +z towards +x), aim height
/// (m), elevation (degrees), distance (m), vertical field of view
/// (degrees) and the key light's heading off the camera's (degrees).
const YAW: f32 = 0.0;
const AIM: f32 = 0.24;
const EL: f32 = 30.0;
const DIST: f32 = 4.6;
const FOV: f32 = 14.0;
const SUN: f32 = -62.0;
/// The shadow box's half width (m; `fx.shadows.distance`), see `draw`.
const SHADOW_BOX: f32 = 22.0;
/// Round 4 (review: "the sunk contact discs do not establish convincing
/// contact ... floating discs or detached shadows"): no discs. One pass
/// after the 3D (BeforeTonemap, on the HDR picture) that finds the floor
/// from the depth and, for each floor pixel, looks out along 16 directions
/// on the screen for rock within `reach` of it on the floor: the light the
/// floor loses is how high the nearest rock rises over it (the sine of its
/// angle above the floor), faded by its distance, so the floor darkens
/// tightly and continuously where each rock's own foot meets it, whatever
/// its outline (the engine's screen-space occlusion drew stepped rings at
/// every reach, round 3: only rock counts here, never the floor itself, and
/// every step's distance is measured, so nothing steps). The rock's own
/// lowest centimetres darken towards the floor too (`foot`). The floor's
/// colour is also averaged over about a centimetre of floor (`smooth`,
/// floor pixels only): round 3's review saw "coarse mottling absent from the
/// reference's smooth sweep".
const FLOOR_PASS: &str = "proc_field.mrocks_floor";
/// The floor's loss at the contact, its reach (m), the rock foot's loss and
/// the floor's averaging radius (m).
const FLOOR_CONTACT: (f32, f32, f32, f32) = (1.3, 0.05, 0.35, 0.012);
const FLOOR_WGSL: &str = "
fn mr_world(q: vec2<i32>, dims: vec2<f32>) -> vec4<f32> {
    let d = textureLoad(depth, q, 0);
    return vec4<f32>(world_at((vec2<f32>(q) + 0.5) / dims, max(d, 1e-6)), d);
}
fn pass_main(uv: vec2<f32>, px: vec2<f32>) -> vec4<f32> {
    let c0 = textureSampleLevel(scene, samp, uv, 0.0).rgb;
    let di = vec2<i32>(textureDimensions(depth));
    let dims = vec2<f32>(di);
    let here = mr_world(vec2<i32>(px), dims);
    let w = here.xyz;
    // Nothing past 12 m (no rocks there; the far floor's depth is too coarse
    // to tell a few millimetres of height, round 4's first try drew a dark
    // band across it).
    if (here.w <= 0.0 || length(w - frame.camera.xyz) > 12.0) {
        return vec4<f32>(c0, 1.0);
    }
    // Metres a pixel spans here, across the screen.
    let mpp = max(length(world_at(uv + vec2<f32>(1.0 / dims.x, 0.0), max(here.w, 1e-6)) - w), 1e-5);
    if (w.y > 0.003) {
        // The rock's own foot.
        let f = param_foot() * (1.0 - smoothstep(0.0, 0.03, w.y));
        return vec4<f32>(c0 * (1.0 - f), 1.0);
    }
    let reach = max(param_reach(), 1e-3);
    let rp = reach / mpp;
    var occ = 0.0;
    for (var i = 0; i < 16; i = i + 1) {
        let a = f32(i) * 0.392699 + 0.19;
        let dir = vec2<f32>(cos(a), sin(a));
        var best = 0.0;
        for (var j = 1; j <= 14; j = j + 1) {
            let t = f32(j) / 14.0;
            let q = vec2<i32>(px + dir * max(rp * t * t, f32(j)));
            if (q.x < 0 || q.y < 0 || q.x >= di.x || q.y >= di.y) {
                break;
            }
            let p = mr_world(q, dims);
            if (p.w > 0.0 && p.y > 0.003) {
                let v = p.xyz - w;
                let fall = 1.0 - smoothstep(0.0, reach, length(v.xz));
                best = max(best, p.y / max(length(v), 1e-4) * fall * fall);
            }
        }
        occ = occ + best;
    }
    occ = occ / 16.0;
    // The floor's colour averaged over its own pixels about `smooth` round.
    let sp = param_smooth() / mpp;
    var sum = c0;
    var n = 1.0;
    for (var i = 0; i < 12; i = i + 1) {
        let a = f32(i) * 2.399963;
        let r = sp * sqrt((f32(i) + 0.5) / 12.0);
        let o = vec2<f32>(cos(a), sin(a)) * r;
        let q = vec2<i32>(px + o);
        if (q.x < 0 || q.y < 0 || q.x >= di.x || q.y >= di.y) {
            continue;
        }
        let p = mr_world(q, dims);
        if (p.w > 0.0 && p.y <= 0.003) {
            sum = sum + textureSampleLevel(scene, samp, (vec2<f32>(q) + 0.5) / dims, 0.0).rgb;
            n = n + 1.0;
        }
    }
    let k = clamp(param_contact() * occ, 0.0, 0.85);
    return vec4<f32>(sum / n * (1.0 - k), 1.0);
}
";

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.mrocks_view", 0.0)
            .range(0.0, 2.0)
            .step(1.0)
            .describe("0 the medium rocks' reference view, 1 a close-up of the sandstone and quartz, 2 low along the ground"),
    )?;
    let yaw = kit.param_f32(
        ParamDef::f32("kit.proc_field.mrocks_yaw", YAW)
            .range(-180.0, 180.0)
            .describe("The camera's heading round the group (degrees from +z towards +x)"),
    )?;
    let aim = kit.param_f32(
        ParamDef::f32("kit.proc_field.mrocks_aim", AIM)
            .range(-0.3, 0.6)
            .unit("m")
            .describe("The reference view's aim: the height the camera looks at (m)"),
    )?;
    let el = kit.param_f32(
        ParamDef::f32("kit.proc_field.mrocks_el", EL)
            .range(0.0, 80.0)
            .describe("The reference view's elevation (degrees above the floor)"),
    )?;
    let dist = kit.param_f32(
        ParamDef::f32("kit.proc_field.mrocks_dist", DIST)
            .range(0.5, 20.0)
            .unit("m")
            .describe("The reference view's distance from its aim (m)"),
    )?;
    let fov = kit.param_f32(
        ParamDef::f32("kit.proc_field.mrocks_fov", FOV)
            .range(5.0, 60.0)
            .describe("The reference view's vertical field of view (degrees)"),
    )?;
    let sun = kit.param_f32(
        ParamDef::f32("kit.proc_field.mrocks_sun", SUN)
            .range(-180.0, 180.0)
            .describe("The key light's heading off the camera's (degrees; negative from the left)"),
    )?;
    let floor = kit.param_vec3(
        ParamDef::color("kit.proc_field.mrocks_floor", FLOOR)
            .describe("The studio floor's colour under the rocks"),
    )?;
    let gothic = kit.param_f32(
        ParamDef::f32("kit.proc_field.mrocks_gothic", 0.0)
            .range(0.0, 1.0)
            .step(1.0)
            .describe("1: draw the Gothic Hand-Drawn slate group"),
    )?;
    game_pass::add(
        kit,
        GamePass::fullscreen(FLOOR_PASS, FLOOR_WGSL)
            .at(Stage::BeforeTonemap)
            .reads("scene", "hdr")
            .reads_depth("depth")
            .param(
                PassParam::f32("contact", FLOOR_CONTACT.0, 0.0, 3.0)
                    .describe("How much light the floor loses where a rock rises right beside it"),
            )
            .param(
                PassParam::f32("reach", FLOOR_CONTACT.1, 0.005, 0.3)
                    .describe("How far out from a rock's foot the floor loses light (m)"),
            )
            .param(
                PassParam::f32("foot", FLOOR_CONTACT.2, 0.0, 1.0)
                    .describe("How much light a rock's lowest 3 cm lose towards the floor"),
            )
            .param(
                PassParam::f32("smooth", FLOOR_CONTACT.3, 0.0, 0.05)
                    .describe("The radius the floor's colour is averaged over (m; 0 none)"),
            ),
    )?;
    kit.resource(MediumRocks {
        view,
        yaw,
        aim,
        el,
        dist,
        fov,
        sun,
        floor,
        gothic,
        set_for: f32::NAN,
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

/// A camera `dist` off at `el` degrees up, heading `yaw`, on `target`.
fn orbit(yaw: f32, el: f32, dist: f32, target: [f32; 3], fov: f32) -> CameraPose {
    let (y, e) = (yaw.to_radians(), el.to_radians());
    CameraPose {
        eye: [
            target[0] + dist * e.cos() * y.sin(),
            target[1] + dist * e.sin(),
            target[2] + dist * e.cos() * y.cos(),
        ],
        target,
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov,
    }
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<MediumRocks>();
    let (view, yaw, aim, el, dist, fov, sun, gothic) = {
        let reg = world.res::<ParamRegistry>();
        (
            reg.f32(g.view).round().clamp(0.0, 2.0),
            reg.f32(g.yaw),
            reg.f32(g.aim),
            reg.f32(g.el),
            reg.f32(g.dist),
            reg.f32(g.fov),
            reg.f32(g.sun),
            reg.f32(g.gothic) >= 0.5,
        )
    };
    let cam = match view as u32 {
        1 if gothic => orbit(yaw - 12.0, 25.0, 1.71, [-0.15, 0.38, 0.0], 24.0),
        2 if gothic => orbit(yaw + 11.0, 10.0, 2.8, [0.0, 0.2, 0.0], 23.0),
        1 => orbit(yaw - 20.0, 26.0, 1.9, [-0.2, 0.1, 0.1], 18.0),
        2 => orbit(yaw + 8.0, 6.0, 3.2, [0.0, 0.1, 0.0], 16.0),
        _ => orbit(yaw, el, dist, [0.03, aim, -0.02], fov),
    };
    // Set up each time the view, or the light's heading, changes.
    let key = view * 1000.0 + sun + dist * 0.001 + if gothic { 3000.0 } else { 0.0 };
    if key != g.set_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key from the camera's upper left (the reference's shadows
        // fall right and a little back), a broad neutral fill.
        let (el, az) = (46f32.to_radians(), (yaw + sun).to_radians());
        set(
            &mut reg,
            "render.light.direction",
            ParamValue::Vec3([el.cos() * az.sin(), el.sin(), el.cos() * az.cos()]),
        );
        set(
            &mut reg,
            "render.light.color",
            ParamValue::Color([1.0, 1.0, 1.0]),
        );
        // Round 5 (review: "light/contact contrast remains weak ... cast
        // shadows are faint ... overall relief is less washed out" in the
        // reference): a stronger key against a weaker ambient and fill and
        // half the wrap, so the faces' relief and the cast shadows read.
        set(&mut reg, "render.light.intensity", ParamValue::F32(2.7));
        set(
            &mut reg,
            "render.ambient",
            ParamValue::Color([0.62, 0.63, 0.65]),
        );
        // Round 3: no screen-space occlusion. Its floor drew stepped rings
        // round every rock at any reach (isolated captures, round 3: rings
        // with the shadows off and the occlusion on at 3, 5 and 10 cm, none
        // with it off); the contact discs below ground the rocks instead.
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.0));
        set(
            &mut reg,
            "render.sky.horizon",
            ParamValue::Color([0.8, 0.8, 0.8]),
        );
        set(
            &mut reg,
            "render.sky.ground",
            ParamValue::Color([0.7, 0.7, 0.7]),
        );
        set(
            &mut reg,
            "render.shadow_tint_strength",
            ParamValue::F32(0.0),
        );
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.3));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.1));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(0.45));
        set(&mut reg, "render.exposure", ParamValue::F32(0.5));
        set(
            &mut reg,
            "render.clear_color",
            ParamValue::Color(if gothic {
                [0.405, 0.415, 0.449]
            } else {
                [0.47, 0.458, 0.458]
            }),
        );
        // The seamless sweep: the floor fades into the backdrop behind.
        set(
            &mut reg,
            "look.stylizedpbr.haze_near",
            ParamValue::F32(dist + 0.9),
        );
        set(
            &mut reg,
            "look.stylizedpbr.haze_far",
            ParamValue::F32(dist + 2.8),
        );
        // Round 3: a wide shadow box, so a shadow texel is about 17 mm and
        // the soft shadow's 16 fixed taps (pcss-stable) land about a texel
        // apart and blend smoothly; in a 6.6 m box they lay 3 to 4 texels
        // apart and the penumbra showed as stacked copies of each rock's
        // outline. The engine's own bias and normal offset (round 1's larger
        // ones, against acne, lifted the shadow off the contact).
        set(
            &mut reg,
            "fx.shadows.distance",
            ParamValue::F32(if gothic { 5.0 } else { SHADOW_BOX }),
        );
        set(&mut reg, "fx.shadows.bias", ParamValue::F32(0.0001));
        set(
            &mut reg,
            "fx.shadows.normal_offset",
            ParamValue::F32(if gothic { 0.016 } else { 0.06 }),
        );
        // A broad soft studio light: a wide sun, a wide blocker search, a
        // wrapped terminator and a strong even ambient.
        set(
            &mut reg,
            "look.stylizedpbr.pcss_light_deg",
            ParamValue::F32(8.0),
        );
        set(
            &mut reg,
            "look.stylizedpbr.pcss_search",
            ParamValue::F32(24.0),
        );
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.35));
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(
            &mut reg,
            "kit.proc_field.facet_floor.on",
            ParamValue::Bool(true),
        );
        set(
            &mut reg,
            "kit.proc_field.facet_floor.broad",
            ParamValue::F32(0.0),
        );
        set(
            &mut reg,
            "kit.proc_field.facet_floor.fine",
            ParamValue::F32(0.3),
        );
        set(
            &mut reg,
            "kit.proc_field.facet_floor.contact",
            ParamValue::F32(0.0),
        );
        set(
            &mut reg,
            "kit.proc_field.facet_floor.far",
            ParamValue::F32(0.0),
        );
        drop(reg);
        if g.set_for.is_nan()
            && let Some(mut s) = world.try_res_mut::<ProcScene>()
        {
            s.clear();
        }
        g.set_for = key;
        *world.res_mut::<MediumRocks>() = g;
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>() {
        let style = if gothic {
            "WK16"
        } else {
            evani_procedural::REALISM
        };
        if s.style != style {
            s.clear();
            s.style = style.to_owned();
        }
        if s.placements.is_empty() {
            s.place("rocks-medium-rocks", [0.0, 0.0, 0.0]);
        }
    }
    let rgb = if gothic {
        [0.183, 0.190, 0.212]
    } else {
        world.res::<ParamRegistry>().vec3(g.floor)
    };
    let floor = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = cam;
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, -0.002, 0.0]);
    f.scale = [400.0, 1.0, 400.0];
    f.material = floor;
    f.color = [rgb[0] * 2.0, rgb[1] * 2.0, rgb[2] * 2.0, 1.0];
    rw.draw_mesh(f);
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_core::App;
    use evani_core::plugin::KitPlugin;

    /// The medium rocks scene's parameters and floor pass alone.
    struct Scene;
    impl KitPlugin for Scene {
        fn name(&self) -> &'static str {
            "proc_field"
        }
        fn build(&self, kit: &mut PluginContext) -> Result<(), PluginError> {
            build(kit)
        }
    }

    /// The gate for a kit with game passes: the floor pass is accepted and
    /// its whole WGSL module compiles.
    #[test]
    fn mrocks_floor_pass_checks_clean() {
        let mut a = App::new("t")
            .with_module(evani_render::RenderModule::new())
            .with_kit(Scene);
        a.start();
        assert_eq!(game_pass::check(&a.world), Ok(1));
    }
}
