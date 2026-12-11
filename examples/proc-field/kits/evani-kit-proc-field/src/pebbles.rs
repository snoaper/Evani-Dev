// evani-block slot: pebbles 0
// evani-block feature: pebbles
// evani-block run: all(feature = "pebbles", not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak", feature = "foam", feature = "hedgerow", feature = "scar", feature = "croad", feature = "sandbeach", feature = "dgrate", feature = "steelrail", feature = "epoles", feature = "bicycle", feature = "bollards", feature = "asphaltcracked", feature = "flowerbed", feature = "vines", feature = "gwall", feature = "flagstonepaving", feature = "gleafoak", feature = "gboulders", feature = "concretesmoothg", feature = "mossg", feature = "gcastle", feature = "gcolumns", feature = "gkerb", feature = "leaflitter", feature = "packeddirt", feature = "leafoak", feature = "wildflowers")))
// evani-block draw: not(any(feature = "mrocks", feature = "jrocks", feature = "rrocks", feature = "rpiles", feature = "loam", feature = "snowpowder", feature = "shrubs", feature = "moss", feature = "needlepine", feature = "barkpine", feature = "barkoak", feature = "foam", feature = "hedgerow", feature = "scar", feature = "croad", feature = "sandbeach", feature = "dgrate", feature = "steelrail", feature = "epoles", feature = "bicycle", feature = "bollards", feature = "asphaltcracked", feature = "flowerbed", feature = "vines", feature = "gwall", feature = "flagstonepaving", feature = "gleafoak", feature = "gboulders", feature = "concretesmoothg", feature = "mossg", feature = "gcastle", feature = "gcolumns", feature = "gkerb", feature = "leaflitter", feature = "packeddirt", feature = "leafoak", feature = "wildflowers"))
// The pebbles' scene (feature `pebbles`, the Asset Studio pebbles session;
// it turns on `facet` for its floor pass).

//! The pebbles' live scene (feature `pebbles`, the Asset Studio pebbles
//! session, 2026-11-05): the procedural library's pebbles (`rocks-pebbles`)
//! in the engine's realism studio under their reference picture's camera
//! and light (best.png: a studio group of a dozen mixed stones, a
//! three-quarter view from a little above, a soft key light from the upper
//! left, soft shadows going right, a neutral grey sweep behind), so they can
//! be tuned and shot beside the reference.
//!
//! `kit.proc_field.pebbles_view`: 0 the reference's view, 1 a close-up of
//! the big cobble and its neighbours (the dents, chips and crack), 2 low
//! along the ground (where the stones meet the floor).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::ProcScene;
use evani_render::game_pass::{self, Format, GamePass, GameTarget, PassParam, Stage};
use evani_render::{MeshId, MeshInstance, RenderWorld};

#[derive(Debug, Clone, Copy)]
pub struct Pebbles {
    view: F32Param,
    yaw: F32Param,
    aim: F32Param,
    el: F32Param,
    floor: Vec3Param,
    /// The view the scene was last set up for (NaN: not yet).
    set_for: f32,
}

/// The floor's colour by default (drawn at twice it): a neutral studio grey
/// (column 7 round 3: 4% lighter, the review's 4 levels). Column 71 round 2:
/// a fifth darker under the stronger key, so the floor draws as before.
/// Round 3: for the lower key and stronger fill, the floor again as before.
const FLOOR: [f32; 3] = [0.2075, 0.2134, 0.2299];

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.pebbles_view", 0.0)
            .range(0.0, 2.0)
            .step(1.0)
            .describe("0 the pebbles' reference view (best.png's camera and light), 1 a close-up of the big cobble, 2 low along the ground"),
    )?;
    let yaw = kit.param_f32(
        ParamDef::f32("kit.proc_field.pebbles_yaw", YAW)
            .range(-180.0, 180.0)
            .describe("The camera's heading round the group (degrees from +z towards +x)"),
    )?;
    let aim = kit.param_f32(
        ParamDef::f32("kit.proc_field.pebbles_aim", AIM)
            .range(0.0, 0.3)
            .unit("m")
            .describe("The reference view's aim: the height the camera looks at (m)"),
    )?;
    let el = kit.param_f32(
        ParamDef::f32("kit.proc_field.pebbles_el", EL)
            .range(0.0, 60.0)
            .describe("The reference view's elevation (degrees above the floor)"),
    )?;
    let floor = kit.param_vec3(ParamDef::color("kit.proc_field.pebbles_floor", FLOOR).describe("The studio floor's colour under the pebbles"))?;
    // Column 7 round 6: the stones' contact with the floor (see OCCL_WGSL and
    // CONTACT_WGSL); round 7: measured, then smoothed, in two passes.
    game_pass::add_target(kit, GameTarget::screen(OCCL_PASS, Format::Rgba16Float, 1.0))?;
    game_pass::add(
        kit,
        GamePass::fullscreen(OCCL_PASS, OCCL_WGSL)
            .at(Stage::BeforeTonemap)
            .reads_depth("depth")
            .writes(OCCL_PASS)
            .order(85)
            .param(PassParam::f32("reach", CONTACT.1, 0.005, 0.3).describe("How far from a stone's surface the floor darkens (m)"))
            .param(PassParam::f32("height", CONTACT.2, 0.0, 1.0).describe("How much a tall stone darkens more than a low one beside it (0: only how close it stands)"))
            .param(PassParam::f32("sharp", CONTACT.5, 1.0, 6.0).describe("How quickly the darkening fades with distance from the stone (1: evenly over the reach)"))
            .param(PassParam::f32("crease", CREASE.0, 0.005, 0.1).describe("How far in front of a stone's foot the dark crease under its overhang reaches (m)")),
    )?;
    game_pass::add(
        kit,
        GamePass::fullscreen(CONTACT_PASS, CONTACT_WGSL)
            .at(Stage::BeforeTonemap)
            .reads("scene", "hdr")
            .reads("occl", OCCL_PASS)
            .param(PassParam::f32("strength", CONTACT.0, 0.0, 1.0).describe("How much light the floor loses where a stone stands close above it"))
            .param(PassParam::f32("soft", CONTACT.3, 0.5, 5.0).describe("The smoothing's radius on the floor (pixels)"))
            .param(PassParam::f32("gain", CONTACT.4, 1.0, 20.0).describe("How fast the darkening saturates as more stone stands over the floor (the contact's dark core)"))
            .param(PassParam::f32("core", CREASE.1, 0.0, 2.0).describe("How dark the crease under each stone's overhang is"))
            .param(PassParam::f32("grain", CREASE.2, 0.0, 0.2).describe("The photograph's fine grain on the floor (a fraction of its light; best.png's floor about 1 level)"))
            .param(PassParam::f32("foot", CREASE.3, 0.0, 0.05).describe("How high up a stone the floor's darkening beside it reaches (m): its foot and its outline's edge pixels")),
    )?;
    kit.resource(Pebbles { view, yaw, aim, el, floor, set_for: f32::NAN });
    Ok(())
}

/// The stones' contact with the floor (column 7 rounds 6-7; the round 5
/// review: with the engine's screen-space AO off, several stones read as
/// suspended, the floor under the front grey stone 143 against best.png's
/// 101). Two passes at full resolution, the floor alone (the stones keep
/// their own shading; the engine's half-resolution AO drew stepped ghost
/// copies of the outlines beside the stones, rounds 3-4):
/// `kit.proc_field.pebbles_occl.*` measures, for each floor pixel, how much
/// stone stands close above it; `kit.proc_field.pebbles_contact.*` smooths
/// that over the floor and darkens it.
const OCCL_PASS: &str = "proc_field.pebbles_occl";
const CONTACT_PASS: &str = "proc_field.pebbles_contact";
/// Strength, reach (m), height, soft (pixels), gain and sharp (round 7:
/// chosen from a sweep against best.png's floor under the grey stone and
/// the small granite, row by row). Column 71 round 2 (the review: contact
/// bands harder than best.png's): a longer reach, a slower fade and a wider
/// smoothing.
const CONTACT: (f32, f32, f32, f32, f32, f32) = (0.85, 0.06, 0.5, 3.2, 8.0, 2.2);
/// The crease: its reach (m) and weight; the floor's grain; the foot (m).
/// Round 8: the crease lighter (the review: heavy dark lips under some
/// feet) and shorter (the small granite's floor 9 levels too dark).
/// Column 71 round 3: the foot half as high (at 2.5 cm it joined the stones'
/// dark lower bands).
const CREASE: (f32, f32, f32, f32) = (0.024, 0.75, 0.03, 0.012);
/// The measure: 32 points on the floor in a disc `reach` across round the
/// pixel (a golden-angle spiral, turned per pixel by interleaved gradient
/// noise), each projected into the frame; the surface the camera sees there
/// counts by how close it stands (in metres, so the shadow reaches as far
/// sideways as front to back: round 6's disc in pixels reached a quarter as
/// far sideways) and by how steeply it rises above the pixel (`height`).
/// Round 6 drew this straight onto the floor: the turned discs left a
/// regular grain (the review: fine RMS 6.5 on the floor under the grey
/// stone against best.png's 1.3); a fixed disc drew stepped outlines.
/// The floor seen just below a stone's outline lies under its overhang,
/// where no sample sees the stone above it (it measured lighter than the
/// floor a centimetre out): the crease walks 8 steps back along the floor,
/// away from the camera, and counts how soon the floor passes out of sight
/// under a stone (`crease`, in green).
const OCCL_WGSL: &str = "
fn pass_main(uv: vec2<f32>, px: vec2<f32>) -> vec4<f32> {
    let d = textureLoad(depth, vec2<i32>(px), 0);
    let w = world_at(uv, max(d, 1e-6));
    let sz = vec2<f32>(textureDimensions(depth));
    let reach = param_reach();
    let ign = fract(52.9829189 * fract(dot(px, vec2<f32>(0.06711056, 0.00583715))));
    var o = 0.0;
    for (var i = 0; i < 32; i = i + 1) {
        let a = f32(i) * 2.39996 + ign * 6.2832;
        let q = w + vec3<f32>(cos(a), 0.0, sin(a)) * sqrt((f32(i) + ign) / 32.0) * reach;
        let h = frame.view_proj * vec4<f32>(q, 1.0);
        let pq = clamp(vec2<f32>(h.x / h.w * 0.5 + 0.5, 0.5 - h.y / h.w * 0.5) * sz, vec2<f32>(0.5), sz - 0.5);
        let ds = textureLoad(depth, vec2<i32>(pq), 0);
        let v = world_at(pq / sz, max(ds, 1e-6)) - w;
        let up = clamp(v.y / max(length(v), 1e-4) * 2.0, 0.0, 1.0);
        o = o + select(0.0, pow(1.0 - smoothstep(0.0, reach, length(v.xz)), param_sharp()) * smoothstep(0.001, 0.006, v.y) * mix(1.0, up, param_height()), ds > 0.0);
    }
    let cam = frame.camera.xyz;
    let ad = normalize(vec3<f32>(w.x - cam.x, 0.0, w.z - cam.z) + vec3<f32>(1e-6, 0.0, 0.0));
    var cr = 0.0;
    for (var j = 0; j < 8; j = j + 1) {
        let q = w + ad * ((f32(j) + ign) / 8.0 * param_crease());
        let h = frame.view_proj * vec4<f32>(q, 1.0);
        let pq = clamp(vec2<f32>(h.x / h.w * 0.5 + 0.5, 0.5 - h.y / h.w * 0.5) * sz, vec2<f32>(0.5), sz - 0.5);
        let ds = textureLoad(depth, vec2<i32>(pq), 0);
        let s = world_at(pq / sz, max(ds, 1e-6));
        let hid = ds > 0.0 && s.y > 0.003 && length(s - cam) < length(q - cam) - 0.002;
        cr = max(cr, select(0.0, 1.0 - (f32(j) + ign) / 8.0, hid));
    }
    // Only within the studio's few metres: far off, the depth's precision
    // lifts the floor's own points over the stone test (round 7's first
    // crease drew a dark line where the floor met the backdrop).
    let near = 1.0 - smoothstep(2.5, 3.5, length(w - cam));
    return vec4<f32>(o / 32.0 * near, cr * cr * near, select(1.0, w.y, d > 0.0), select(0.0, 1.0, d > 0.0 && w.y < 0.004));
}
";
/// The smoothing: a Gaussian `soft` pixels across over the floor's pixels
/// only (each weighted by the measure's floor mark), so the grain goes and
/// the darkening still stops exactly at each stone's outline. Then a fixed
/// per-pixel grain on the floor, as the reference photograph's (its floor
/// strips measure about 1 level of fine grain; ours measured 0.2).
const CONTACT_WGSL: &str = "
fn pass_main(uv: vec2<f32>, px: vec2<f32>) -> vec4<f32> {
    let c = textureSample(scene, samp, uv).rgb;
    let sz = vec2<i32>(textureDimensions(occl)) - vec2<i32>(1);
    let p = vec2<i32>(px);
    let g = 0.5 / (param_soft() * param_soft());
    var a = 0.0;
    var n = 1e-4;
    for (var y = -6; y <= 6; y = y + 1) {
        for (var x = -6; x <= 6; x = x + 1) {
            let s = textureLoad(occl, clamp(p + vec2<i32>(x, y), vec2<i32>(0), sz), 0);
            let k = exp(-f32(x * x + y * y) * g) * s.a;
            a = a + (s.r + s.g * param_core()) * k;
            n = n + k;
        }
    }
    let me = textureLoad(occl, p, 0);
    let kf = param_strength() * (1.0 - exp(-a / n * param_gain()));
    // A stone's own pixels within `foot` of the floor take the darkening of
    // the floor round them: its foot, and the outline's edge pixels, whose
    // colour is part floor but whose depth is the stone's (round 7 left them
    // undarkened: a bright stippled rim along the grey stone's underside).
    let k = select(kf * (1.0 - smoothstep(0.0, param_foot(), me.b)), kf, me.a > 0.5);
    let gr = select(0.0, (fract(sin(dot(px, vec2<f32>(12.9898, 78.233))) * 43758.547) - 0.5) * 2.0 * param_grain(), me.a > 0.5);
    return vec4<f32>(c * (1.0 - k) * (1.0 + gr), 1.0);
}
";

fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(v) = reg
            .value(id)
            .and_then(|like| evani_procedural::studio::coerce(like, v))
    {
        let _ = reg.set(id, v);
    }
}

/// The default heading: the library lays its first ten stones out as
/// best.png's group seen from +z (the big cobble at the back left).
const YAW: f32 = 0.0;

/// The reference view's aim height (m) and elevation (degrees): the group
/// sits where best.png's does (column 7 round 1: 1.6 cm lower aim than the
/// first try, whose stones sat 30-80 px low).
const AIM: f32 = 0.104;
const EL: f32 = 14.0;

/// A camera `dist` off at `el` degrees up, heading `yaw`, on `target`.
fn orbit(yaw: f32, el: f32, dist: f32, target: [f32; 3], fov: f32) -> CameraPose {
    let (y, e) = (yaw.to_radians(), el.to_radians());
    CameraPose {
        eye: [target[0] + dist * e.cos() * y.sin(), target[1] + dist * e.sin(), target[2] + dist * e.cos() * y.cos()],
        target,
        up: [0.0, 1.0, 0.0],
        fov_y_deg: fov,
    }
}

pub fn draw(world: &mut World) {
    let mut g = *world.res::<Pebbles>();
    let (view, yaw, aim, el) = {
        let reg = world.res::<ParamRegistry>();
        (reg.f32(g.view).round().clamp(0.0, 2.0), reg.f32(g.yaw), reg.f32(g.aim), reg.f32(g.el))
    };
    // best.png: about 14 degrees up through a long lens (20 degrees tall),
    // the group's foot a fifth of the frame below its centre.
    let cam = match view as u32 {
        1 => orbit(yaw - 15.0, 22.0, 0.8, [-0.06, 0.08, -0.04], 20.0),
        2 => orbit(yaw + 10.0, 5.0, 1.0, [0.0, 0.05, 0.0], 22.0),
        _ => orbit(yaw, el, 1.39, [0.0, aim, 0.0], 20.0),
    };
    if view != g.set_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        // A soft key from the camera's upper left (best.png's shadows fall
        // right and a little back), a broad neutral fill.
        // Column 71 round 2 (best.png's stones fall from 130 on top to 40
        // near the floor; ours from 115 to 75): the key higher and stronger,
        // the even fill down, the whole sky light's shape.
        // Round 3 (the review: near-black lower bands, abrupt terminators):
        // the key a little lower and gentler, more fill (a key above 60
        // degrees, or one from the side, drew hard dark wedges on the stones'
        // lower right; sweeps against best.png's stones, top to foot).
        let (el, az) = (55f32.to_radians(), (yaw - 55.0).to_radians());
        set(&mut reg, "render.light.direction", ParamValue::Vec3([el.cos() * az.sin(), el.sin(), el.cos() * az.cos()]));
        set(&mut reg, "render.light.color", ParamValue::Color([1.0, 1.0, 1.0]));
        set(&mut reg, "render.light.intensity", ParamValue::F32(2.8));
        set(&mut reg, "render.ambient", ParamValue::Color([0.55, 0.5555, 0.5734]));
        // Contact shading (column 7 round 3: under the soft key the stones
        // read as hovering): the ambient occlusion at full strength and a
        // tight reach, so it darkens only where a stone meets the floor or
        // its neighbour, never as a broad shadow (round 4: at 14 cm its
        // outer edge drew faint stepped outlines on the floor).
        // Round 5: off. At any reach (14 or 6 cm, High or Ultra) it drew
        // stepped ghost copies of each stone's outline on the floor beside
        // it (captures with it on and off: the contours come and go with it,
        // not with the shadow or the floor pass); the shadow map grounds
        // the stones instead.
        set(&mut reg, "render.ao.strength", ParamValue::F32(0.0));
        set(&mut reg, "render.ao.radius", ParamValue::F32(0.06));
        set(&mut reg, "render.sky.horizon", ParamValue::Color([0.8, 0.8, 0.8]));
        set(&mut reg, "render.sky.ground", ParamValue::Color([0.7, 0.7, 0.7]));
        set(&mut reg, "render.shadow_tint_strength", ParamValue::F32(0.0));
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.3));
        set(&mut reg, "look.stylizedpbr.fill", ParamValue::F32(0.15));
        set(&mut reg, "render.ibl.strength", ParamValue::F32(1.0));
        set(&mut reg, "render.exposure", ParamValue::F32(0.5));
        set(&mut reg, "render.clear_color", ParamValue::Color([0.52, 0.515, 0.515]));
        // The seamless sweep: the floor fades into the backdrop behind.
        set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(2.4));
        set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(6.0));
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(3.0));
        // A broad soft studio light (column 7 round 2: hard, near-black
        // shadows under the big cobble and beside the slate): an 8 degree
        // sun at little more than half its strength, a wide blocker search,
        // a wrapped terminator and a strong even ambient.
        // Round 5 (no ambient occlusion): a 5 degree sun and a 16-texel
        // search, so the shadow tightens and darkens where a stone meets the
        // floor while staying soft away from it.
        // Column 71 round 2: the widest sun and search the look has (the
        // review: cast-shadow edges harder than best.png's).
        set(&mut reg, "look.stylizedpbr.pcss_light_deg", ParamValue::F32(8.0));
        set(&mut reg, "look.stylizedpbr.pcss_search", ParamValue::F32(24.0));
        set(&mut reg, "look.stylizedpbr.wrap", ParamValue::F32(0.75));
        // No stylised rim: it lit a pale strip along the big cobble's top.
        set(&mut reg, "look.stylizedpbr.rim", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.on", ParamValue::Bool(true));
        set(&mut reg, "kit.proc_field.pebbles_occl.on", ParamValue::Bool(true));
        set(&mut reg, "kit.proc_field.pebbles_contact.on", ParamValue::Bool(true));
        set(&mut reg, "kit.proc_field.facet_floor.broad", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.fine", ParamValue::F32(0.05));
        set(&mut reg, "kit.proc_field.facet_floor.contact", ParamValue::F32(0.0));
        set(&mut reg, "kit.proc_field.facet_floor.far", ParamValue::F32(0.0));
        drop(reg);
        if let Some(mut s) = world.try_res_mut::<ProcScene>() {
            s.clear();
        }
        g.set_for = view;
        *world.res_mut::<Pebbles>() = g;
    }
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && s.placements.is_empty()
    {
        // 2 mm into the floor (the library sets each stone's lowest point at
        // 0 and the floor is drawn 2 mm lower: round 6's check of each
        // stone's clearance found that gap under every stone).
        s.place("rocks-pebbles", [0.0, -0.004, 0.0]);
    }
    let rgb = world.res::<ParamRegistry>().vec3(g.floor);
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
    use super::build;
    use evani_core::App;
    use evani_core::plugin::{KitPlugin, PluginContext, PluginError};
    use evani_render::game_pass;

    struct Scene;
    impl KitPlugin for Scene {
        fn name(&self) -> &'static str {
            "proc_field"
        }
        fn build(&self, kit: &mut PluginContext) -> Result<(), PluginError> {
            build(kit)
        }
    }

    /// The gate for a kit with game passes: the contact passes are accepted
    /// and each whole WGSL module compiles.
    #[test]
    fn pebbles_contact_pass_checks_clean() {
        let mut a = App::new("t").with_module(evani_render::RenderModule::new()).with_kit(Scene);
        a.start();
        assert_eq!(game_pass::check(&a.world), Ok(2));
    }
}
