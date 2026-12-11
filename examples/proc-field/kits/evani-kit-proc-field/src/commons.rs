//! The render service's own views of the plain field (kit feature `commons`,
//! turned on only by the separate app `examples/proc-field/apps/commons-render`,
//! never by the proof game or a scene). Evani.App's server renders a shared
//! Evani.commons version (docs/EVANI_COMMONS.md) under the engine's realism
//! studio, with cameras and a sun of its own choosing, once more without the
//! asset (its mask), and reads the asset's mesh stats. It judges each asset by
//! its reference kind: a studio object from the orbit camera, a scene from a
//! player standing in it (`cam_free` 2), a large landform from above and from
//! inside (`view_preset`), and a behaviour asset by its effect on a standard
//! test scene (`test_scene`, `time_s`, `pose`) with the scene's own measures
//! (`measure`; src/scenes.rs). Every default leaves the field as it was:
//! `cam_free`, `sun_free`, `subject_off`, `stats`, `view_preset`,
//! `time_free`, `test_scene` and `measure` are 0.
//!
//! The same set-up always gives the same picture (2026-11-14): effects that
//! drift with time (the sky dome's clouds, the distance fog's wisps) stand
//! still at `anim_time_s` while `anim_hold` is 1 (the default; a test scene
//! with `time_free` holds them at its `time_s`), so a picture never depends
//! on how long the page ran before the shot. `anim_hold` 0 lets them drift.
//!
//! Staging (`staging`, 2026-11-11): an object is shot as its reference is
//! made, alone on a seamless neutral grey studio sweep under a soft even key
//! light (catalog/procedural/ref_classes.json class `object`: "neutral grey
//! backdrop, soft key light"); scenes, landforms and test scenes keep the
//! studio sky over the field. `staging` 0 (auto, the default) picks the sweep
//! for the server's object views (the orbit camera, `cam_free` 1, with no
//! `view_preset` and no `test_scene`), 1 always the sweep, 2 always the sky.
//! The orbit camera's lens is `cam_lens_deg` (vertical, default 50); the
//! framing distance follows it, so the asset fills the frame the same.
//!
//! A submitted scene set-up (2026-11-14, Evani.App docs/evani-commons.md 2.4
//! `staging.setup`; the owner: "this information should come from the
//! submission so the server knows how to setup the scene") adds the scene's
//! open-air stagings and its exposure, honoured in every view whatever the
//! camera, the sun (`sun_free`) and the recipe:
//! `stage_set` 1 (backdrop `isolated`): the air effects' neutral staging,
//! flat featureless grey ground to the horizon and plain grey blocks and
//! pillars at near, middle and far distance in front of the camera
//! (src/fogstage.rs's layout for this build's air effect, else the fog's),
//! under its sky colour and haze; 2 (backdrop `skyfield`): the sky over a
//! thin, flat, featureless dark ground strip to the horizon (a sky recipe with
//! its own land, the sun and moon discs', keeps that land and its tree line:
//! its picture is the one it was scored on); 0 (the default) neither. A test
//! scene keeps its own. `exposure` multiplies whatever exposure the look, the
//! staging or the recipe set (1, the default, changes nothing).
//!
//! Where the player stands (`cam_free` 2, 2026-11-14, src/stand.rs): on the
//! asset's own surface (a `cam_stand` of 1 or less is kept on it, so 1 is its
//! edge, not the bounds' corner radius out on the bare floor), the eye
//! `cam_eye_m` over the highest drawn surface under the player; a sky item is
//! never ground, and one in the air (a cloud) is drawn at its own altitude
//! ahead of the player, wholly in the picture, never round the eye. While
//! `stats` is on, an `evani-field-eye` line says where the eye stands
//! (tools/studio/asset-pair-check.mjs checks it).

use evani_core::camera::CameraPose;
use evani_core::ecs::World;
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
use evani_core::plugin::{LookData, PluginContext, PluginError};
use evani_procedural::{Path, ProcScene, Registry, SpecKind, Value, Values};
use evani_render::{MeshId, MeshInstance, RenderWorld};

use crate::scenes;
use crate::stand::{self, Ground};

/// The field's fixed camera (lib.rs), which `cam_free` 0 keeps.
const EYE: [f32; 3] = [0.0, 16.0, 34.0];
const TARGET: [f32; 3] = [0.0, 1.0, 0.0];
const FOV: f32 = 50.0;
/// The grey studio sweep (object staging, after the pebbles' dev scene,
/// pebbles.rs): the backdrop's grey, the floor's (drawn by lib.rs) and the
/// soft, even, neutral key and fill over the realism studio.
/// Matched to the Pebbles reference (an object reference's studio, ref_classes.json class `object`) by
/// measuring view 0 against it (2026-11-11, .evani/shots/object-staging): backdrop and floor both about
/// 136 (8-bit luminance) against the reference's 134 and 142, saturation 1 against 2. The backdrop is
/// the clear colour (`render.clear_color`, which the look's haze also fades the floor into) and is set
/// to the grey the lit floor renders at, so the floor's far edge never draws a line under it (the haze
/// only reaches the floor in some builds, so the sweep can't rely on it).
pub const SWEEP_BACKDROP: [f32; 3] = [0.317, 0.314, 0.314];
pub const SWEEP_FLOOR: [f32; 4] = [0.257, 0.265, 0.283, 1.0];
pub const SWEEP_FOG: [f32; 3] = SWEEP_BACKDROP;
const SWEEP: [(&str, ParamValue); 19] = [
    ("render.light.color", ParamValue::Color([1.0, 1.0, 1.0])),
    ("render.light.intensity", ParamValue::F32(2.1)),
    ("render.ambient", ParamValue::Color([0.92, 0.93, 0.96])),
    ("render.ao.strength", ParamValue::F32(0.6)),
    ("render.shadow_tint_strength", ParamValue::F32(0.0)),
    ("render.ibl.strength", ParamValue::F32(0.6)),
    ("render.exposure", ParamValue::F32(0.9)),
    ("look.stylizedpbr.env_spec", ParamValue::F32(0.3)),
    ("look.stylizedpbr.fill", ParamValue::F32(0.15)),
    ("look.stylizedpbr.wrap", ParamValue::F32(0.75)),
    ("look.stylizedpbr.rim", ParamValue::F32(0.0)),
    ("look.stylizedpbr.pcss_light_deg", ParamValue::F32(8.0)),
    ("look.stylizedpbr.pcss_search", ParamValue::F32(24.0)),
    ("render.sky.sun_glow", ParamValue::F32(0.0)),
    ("render.sky.zenith", ParamValue::Color(SWEEP_BACKDROP)),
    ("render.sky.horizon", ParamValue::Color(SWEEP_BACKDROP)),
    ("render.sky.ground", ParamValue::Color(SWEEP_BACKDROP)),
    ("render.clear_color", ParamValue::Color(SWEEP_FOG)),
    // The floor rises into the backdrop evenly down the picture (film.rs).
    ("look.stylizedpbr.haze_curve", ParamValue::F32(1.0)),
];
/// The sweep's exposure (`render.exposure` in [`SWEEP`]).
const SWEEP_EXPOSURE: f32 = 0.9;
/// How a sweep colour shows in the picture (8-bit sRGB of `GAIN * c - OFFSET`,
/// linear): the exposure, and the film tonemap's black offset below its knee.
/// Measured on renders of the sweep (2026-11-11, .evani/shots/object-staging-exact).
const SHOW_GAIN: f32 = SWEEP_EXPOSURE;
const SHOW_OFFSET: f32 = 0.04;
/// The lit floor's gain over its colour for a sun `p` above the horizon:
/// `FLOOR_SUN * sin(p) + FLOOR_SKY` (the key's share and the ambient, image
/// light and fill's), fitted to renders of the sweep's floor at a sun 20, 45
/// and 75 degrees up (gains 1.14, 1.32, 1.43; the backdrop's grey changes
/// none of them).
const FLOOR_SUN: f32 = 0.47;
const FLOOR_SKY: f32 = 0.975;

/// An 8-bit sRGB value as linear.
fn lin8(v: f32) -> f32 {
    let c = (v / 255.0).clamp(0.0, 1.0);
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

/// The linear colour that shows as `grey` (8-bit sRGB luminance) with
/// `warmth` red minus blue, before the light and the film (`gain` 1 for the
/// backdrop, which is drawn as it is; the floor's light gain otherwise).
pub fn studio_colour(grey: f32, warmth: f32, gain: f32) -> [f32; 3] {
    // Red up and blue down by half the warmth each; all three down by the
    // luminance that adds (0.2126 - 0.0722) / 2 of it, so the grey stays.
    let g = grey - warmth * 0.0702;
    [g + warmth * 0.5, g, g - warmth * 0.5].map(|c| ((lin8(c) + SHOW_OFFSET) / SHOW_GAIN / gain.max(0.05)).max(0.0))
}

/// The floor's light gain for a sun `elevation` (radians) above the horizon.
pub fn floor_gain(elevation: f32) -> f32 {
    FLOOR_SUN * elevation.sin().max(0.0) + FLOOR_SKY
}

/// The sweep's params the realism studio doesn't set: put back to the
/// studio's when the sky staging returns ([`put_back`]).
const SWEEP_ONLY: [&str; 8] = ["render.sky.zenith", "render.sky.horizon", "render.sky.ground", "render.clear_color", "look.stylizedpbr.haze_near", "look.stylizedpbr.haze_far", "look.stylizedpbr.haze_curve", "fx.shadows.distance"];
/// Every scene param a staging writes and the realism studio doesn't set
/// ([`SWEEP_ONLY`] and [`ISOLATED_ONLY`]): their values once the studio is
/// staged ([`stage`]) are what a staging's take-down puts back.
const STUDIO_BASE: [&str; 9] = ["render.clear_color", "render.sky.zenith", "render.sky.horizon", "render.sky.ground", "render.fog.color", "look.stylizedpbr.haze_near", "look.stylizedpbr.haze_far", "look.stylizedpbr.haze_curve", "fx.shadows.distance"];

/// Put `names` back to the studio's values (`base`, kept by [`stage`]).
/// 2026-11-14 (staging-lost): a take-down used to `reset` them to their
/// registered defaults, which are the engine's, not the look's: the film
/// look sets `render.clear_color` (its sky) at start with `post_param`, which
/// changes the value only, so after the grey sweep had been up once, a sky
/// view showed the engine's near-black clear colour with no haze. A name
/// the studio never had (not in this build) keeps the old reset.
fn put_back(reg: &mut ParamRegistry, base: &[(&'static str, ParamValue)], names: &[&str]) {
    for name in names {
        let Some(id) = reg.id(name) else { continue };
        match base.iter().find(|(n, _)| n == name) {
            Some((_, v)) => {
                let _ = reg.set(id, *v);
            }
            None => {
                let _ = reg.reset(id);
            }
        }
    }
}

/// The studio's values of [`STUDIO_BASE`] in this registry.
fn studio_base(reg: &ParamRegistry) -> Vec<(&'static str, ParamValue)> {
    STUDIO_BASE.iter().filter_map(|n| reg.id(n).and_then(|id| reg.value(id)).map(|v| (*n, v))).collect()
}
/// The fixed camera's pitch above its target: atan(15 / 34) in degrees.
const PITCH0: f32 = 23.81;
/// The player camera's preset (ref_classes.json viewpoint `player-inside`):
/// eye height and horizontal field of view.
const EYE_M: f32 = 1.7;
const FOV_H: f32 = 60.0;
/// The two-view landform preset (viewpoints `aerial-overview` and
/// `player-inside`, layout `two-panel`): the overview 30 degrees off the
/// long axis, 45 degrees down; the inside view 0.3 of the radius from the
/// centre, facing along the long axis.
const OVERVIEW_YAW: f32 = 30.0;
const OVERVIEW_PITCH: f32 = 45.0;
const INSIDE_STAND: f32 = 0.3;
/// A ground asset at least this many times longer across x than across z is
/// a strip (a road, a boardwalk, a pavement): the player camera (`cam_free`
/// 2) faces along it, as the two-view inside view does, so its yaw turns 90
/// degrees ([`along`]). 2026-11-15: a boardwalk shot across from its edge
/// had its deck below the picture, which showed nothing of it.
const STRIP_RATIO: f32 = 3.0;

/// The yaw (deg) added to the player camera's on a strip lying along x
/// (half sizes `h`), so it faces along the strip; 0 for anything else (a
/// strip along z is already faced along at yaw 0).
pub fn along(h: [f32; 3]) -> f32 {
    if h[2] > 0.0 && h[0] >= STRIP_RATIO * h[2] { 90.0 } else { 0.0 }
}

#[derive(Debug, Clone, Copy)]
struct Knobs {
    cam_free: F32Param,
    yaw: F32Param,
    pitch: F32Param,
    dist: F32Param,
    stand: F32Param,
    eye: F32Param,
    fov: F32Param,
    preset: F32Param,
    sun_free: F32Param,
    sun_yaw: F32Param,
    sun_pitch: F32Param,
    subject_off: F32Param,
    stats: F32Param,
    time_free: F32Param,
    time_s: F32Param,
    scene: F32Param,
    pose: F32Param,
    measure: F32Param,
    staging: F32Param,
    lens: F32Param,
    floor: Vec3Param,
    aim: F32Param,
    backdrop: F32Param,
    floor_grey: F32Param,
    warmth: F32Param,
    stage_set: F32Param,
    exposure: F32Param,
    anim_hold: F32Param,
    anim_time: F32Param,
    only: F32Param,
    style: F32Param,
}

/// The open-air stagings' ground: half its width (m), wide enough to run to
/// the horizon, and the far plane it needs.
const OPEN_HALF: f32 = 4000.0;
const OPEN_FAR: f32 = 6000.0;
/// The skyfield's thin, flat, featureless dark ground strip (linear).
pub const SKYFIELD_GROUND: [f32; 4] = [0.035, 0.035, 0.04, 1.0];
/// The scene params the neutral staging sets (its sky, haze and fog colour),
/// put back when it ends.
const ISOLATED_ONLY: [&str; 7] = ["render.clear_color", "render.sky.horizon", "render.sky.ground", "render.sky.zenith", "render.fog.color", "look.stylizedpbr.haze_near", "look.stylizedpbr.haze_far"];
/// The neutral staging's light colour and ambient (src/fogstage.rs's
/// overcast ambient): neutral, so its grey ground and blocks show grey.
pub const ISOLATED_LIGHT: [f32; 3] = [1.0, 1.0, 1.0];
pub const ISOLATED_AMBIENT: [f32; 3] = [0.62, 0.63, 0.65];
/// `kit.proc_field.exposure`'s range: Evani.App's `light.exposure`.
pub const EXPOSURE_RANGE: (f32, f32) = (0.25, 4.0);
/// The moment the drifting effects stand at by default (`anim_time_s`, s):
/// about when the shoots' pictures used to land after their warm-up wait, so
/// the held picture is the kind they showed (clouds and wisps where they were).
pub const ANIM_TIME_S: f32 = 24.0;

/// The drifting effects' clock (crate evani-procedural-lib `clock`): a test
/// scene's own `time_s` while `time_free` (its frames show the drift), else
/// `anim_time_s` while `anim_hold` (the default: a picture is a pure function
/// of its params), else none (they drift with the clock).
pub fn anim_clock(time_free: f32, time_s: f32, anim_hold: f32, anim_time_s: f32) -> Option<f64> {
    if time_free >= 0.5 {
        Some(f64::from(time_s))
    } else if anim_hold >= 0.5 {
        Some(f64::from(anim_time_s))
    } else {
        None
    }
}

/// The open-air staging for a `stage_set` value: 1 the neutral grey blocks
/// (`isolated`), 2 the sky over a thin dark strip (`skyfield`), else 0. A
/// test scene (`scene` 1..4) keeps its own.
pub fn stage_set_for(v: f32, scene: u32) -> u32 {
    if scene >= 1 || !v.is_finite() { 0 } else { v.round().clamp(0.0, 2.0) as u32 }
}

/// The exposure for a multiplier `m` on the exposure `base` that the look,
/// staging or recipe set (`m` clamped to [`EXPOSURE_RANGE`]; 1 leaves it).
pub fn exposed(base: f32, m: f32) -> f32 {
    if !m.is_finite() || m == 1.0 { base } else { base * m.clamp(EXPOSURE_RANGE.0, EXPOSURE_RANGE.1) }
}

/// The neutral staging's layout for this build: the src/fogstage.rs subject
/// whose asset this build has (each lined up with its own reference), else
/// the distance fog's.
fn open_subject(world: &World) -> &'static crate::fogstage::Subject {
    let has = |f: &str| world.try_res::<Registry>().is_some_and(|r| r.assets().any(|a| a.info().feature() == f));
    crate::fogstage::SUBJECTS.iter().find(|s| has(s.asset)).unwrap_or(&crate::fogstage::SUBJECTS[0])
}

/// The neutral staging's blocks in front of a camera at `eye` looking along
/// the horizontal `fwd` (x, z): each laid out as src/fogstage.rs places it
/// in front of its reference's camera (x right, -z ahead), standing on the
/// ground (y 0), turned to face the camera.
pub fn open_blocks(blocks: &[crate::fogstage::Block], eye: [f32; 3], fwd: [f32; 2], material: u32) -> Vec<MeshInstance> {
    let l = (fwd[0] * fwd[0] + fwd[1] * fwd[1]).sqrt();
    let f = if l > 1e-4 { [fwd[0] / l, fwd[1] / l] } else { [0.0, -1.0] };
    let right = [-f[1], f[0]];
    let rot = evani_render::math::quat_axis_angle([0.0, 1.0, 0.0], (-f[0]).atan2(-f[1]));
    blocks
        .iter()
        .map(|b| {
            let (x, z) = (eye[0] + right[0] * b.x - f[0] * b.z, eye[2] + right[1] * b.x - f[1] * b.z);
            let mut m = MeshInstance::new(MeshId::CUBE, [x, b.size[1] * 0.5 - 0.01, z]);
            m.scale = b.size;
            m.rotation = rot;
            m.material = material;
            m.color = crate::fogstage::GREY;
            m
        })
        .collect()
}

/// One placement as measured: whether it is a sky item (in the air: never
/// ground) and its bounds where lib.rs placed it.
#[derive(Debug, Clone, Copy)]
struct Part {
    air: bool,
    bounds: Option<([f32; 3], [f32; 3])>,
}

/// What the field measured and staged (once per placement set).
#[derive(Debug, Default)]
struct Field {
    staged: bool,
    key: String,
    bounds: Option<([f32; 3], [f32; 3])>,
    /// The placed assets' upward-facing triangles (world, where lib.rs
    /// placed them), for the ground under the player camera (src/stand.rs).
    ground: Ground,
    /// Each placement as measured (same order as `ProcScene::placements`).
    parts: Vec<Part>,
    /// The last `evani-field-eye` line written.
    eye_sent: String,
    /// Each placement [`place_air`] moved: where to, and where from (home).
    moved: Vec<Option<([f32; 3], [f32; 3])>>,
    /// How far it moved the volumes in the air this frame, and which.
    air_off: [f32; 3],
    lifted: Vec<bool>,
    triangles: u64,
    vertices: u64,
    assets: usize,
    sun_saved: Option<ParamValue>,
    sun_set: Option<(f32, f32)>,
    stats_sent: bool,
    /// The staging in force: Some(true) the grey sweep, Some(false) the sky.
    sweep: Option<bool>,
    /// The sweep's haze (near, far) and shadow reach last set.
    sweep_reach: Option<(f32, f32, f32)>,
    /// The sweep's backdrop colour last set (linear).
    sweep_back: Option<[f32; 3]>,
    /// The open-air staging in force (`stage_set` 0, 1 or 2) and this
    /// frame's camera (its eye and horizontal facing), where it stands.
    open: Option<u32>,
    open_at: Option<([f32; 3], [f32; 2])>,
    /// The exposure the look, staging or recipe set, and the one written
    /// over it for `exposure` (to tell their later changes from ours).
    exposure: Option<(f32, f32)>,
    /// The studio's values of the scene params a staging writes, kept when
    /// the studio is first staged: what a staging's take-down puts back.
    studio_base: Vec<(&'static str, ParamValue)>,
}

/// The test scene's state: the asset params a pose overrode (to put back),
/// the measure line sent, and the drawn proxies of the last step.
#[derive(Debug, Default)]
pub struct Staging {
    saved: Vec<(String, ParamValue)>,
    sent: Option<u32>,
    /// The last measure line (also written to the console on the web).
    pub line: Option<String>,
    /// The last `evani-field-eye` line (the player camera's, while the
    /// stats are asked for).
    pub eye: Option<String>,
    drawn: Option<(u32, u64, u64)>,
    pub instances: Vec<MeshInstance>,
}

fn knob(kit: &mut PluginContext, name: &str, d: f32, lo: f32, hi: f32, unit: &str, what: &str) -> Result<F32Param, PluginError> {
    let mut def = ParamDef::f32(name, d).range(lo, hi).describe(what);
    if !unit.is_empty() {
        def = def.unit(unit);
    }
    Ok(kit.param_f32(def)?)
}

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let k = Knobs {
        cam_free: knob(kit, "kit.proc_field.cam_free", 0.0, 0.0, 3.0, "", "1: the camera orbits the asset, framed on its bounds (cam_yaw_deg, cam_pitch_deg, cam_dist_scale); 2: a player standing at cam_stand (cam_eye_m, cam_pitch_deg, cam_fov_deg); 3: the orbit with cam_fov_deg across and framed for any picture shape (the aerial overview); 0: the field's fixed camera")?,
        yaw: knob(kit, "kit.proc_field.cam_yaw_deg", 0.0, -360.0, 360.0, "deg", "Free camera: the angle round the asset from +z (the fixed camera's side) towards +x; the player stands on that side, facing the centre's direction")?,
        pitch: knob(kit, "kit.proc_field.cam_pitch_deg", PITCH0, -89.0, 89.0, "deg", "Orbit: the angle above the asset's centre; player camera (cam_free 2): the look up (+) or down (-) from level, so set 0 for a level view")?,
        dist: knob(kit, "kit.proc_field.cam_dist_scale", 1.0, 0.1, 10.0, "", "Orbit: the distance as a share of the one that frames the whole asset")?,
        stand: knob(kit, "kit.proc_field.cam_stand", 0.0, 0.0, 5.0, "", "Player camera (cam_free 2): where the player stands, as a share of the asset's horizontal bounds radius from its centre (0 the centre, 1 the edge, over 1 outside), on the side cam_yaw_deg faces from")?,
        eye: knob(kit, "kit.proc_field.cam_eye_m", EYE_M, 0.1, 100.0, "m", "Player camera: eye height above the ground under the player (the asset's own surface there, else the floor)")?,
        fov: knob(kit, "kit.proc_field.cam_fov_deg", FOV_H, 10.0, 140.0, "deg", "Player and overview cameras (cam_free 2 and 3): the horizontal field of view")?,
        preset: knob(kit, "kit.proc_field.view_preset", 0.0, 0.0, 2.0, "", "Two-view landform panels: 1 the aerial overview (left panel: 45 degrees down, 60 degrees across, the whole landform in frame, 30 degrees off its long axis), 2 the player inside it (right panel: eye 1.7 m, level, 60 degrees, 0.3 of the radius from the centre, facing along the long axis); cam_yaw_deg turns both round; 0 off")?,
        sun_free: knob(kit, "kit.proc_field.sun_free", 0.0, 0.0, 1.0, "", "1: the sun comes from sun_yaw_deg and sun_pitch_deg; 0: the studio's own (restored)")?,
        sun_yaw: knob(kit, "kit.proc_field.sun_yaw_deg", 135.0, -360.0, 360.0, "deg", "Sun azimuth from +z towards +x")?,
        sun_pitch: knob(kit, "kit.proc_field.sun_pitch_deg", 35.0, 1.0, 89.0, "deg", "Sun elevation")?,
        subject_off: knob(kit, "kit.proc_field.subject_off", 0.0, 0.0, 1.0, "", "1: the field without its asset (floor and backdrop only), for a render's asset mask")?,
        stats: knob(kit, "kit.proc_field.stats", 0.0, 0.0, 1.0, "", "1: write the placed asset's mesh stats once to the console as `evani-field-stats {json}` (asset-shoot.mjs --stats)")?,
        time_free: knob(kit, "kit.proc_field.time_free", 0.0, 0.0, 1.0, "", "1: the test scene stands at time_s (deterministic frames); 0: it runs with the sim clock")?,
        time_s: knob(kit, "kit.proc_field.time_s", 0.0, 0.0, 600.0, "s", "The test scene's sim time while time_free is 1 (behaviour frames: t0, +0.5, +1.0, +1.5 s)")?,
        scene: knob(kit, "kit.proc_field.test_scene", 0.0, 0.0, 4.0, "", "The behaviour test scene (ref_classes.json test_scenes): 1 wind-field, 2 current-channel, 3 pose-set, 4 expression-set; 0 the plain field")?,
        pose: knob(kit, "kit.proc_field.pose", 0.0, 0.0, 3.0, "", "Pose-set and expression-set: the frame's pose 0..3 (rest, stride, crouch, reach; neutral, smile, surprise, blink)")?,
        measure: knob(kit, "kit.proc_field.measure", 0.0, 0.0, 1.0, "", "1: run the test scene's own probes and write `evani-field-measure {\"<spec id>\": number|null}` once to the console (asset-shoot.mjs --measure)")?,
        staging: knob(kit, "kit.proc_field.staging", 0.0, 0.0, 2.0, "", "0 auto: the grey studio sweep for an object's orbit views (cam_free 1, no view_preset, no test_scene), else the studio sky; 1 always the grey studio sweep (seamless grey floor and backdrop, soft even key); 2 always the studio sky over the field")?,
        floor: kit.param_vec3(ParamDef::color("kit.proc_field.sweep_floor", [SWEEP_FLOOR[0], SWEEP_FLOOR[1], SWEEP_FLOOR[2]]).describe("The grey studio sweep's floor colour (the backdrop is render.sky.* and render.clear_color, which the floor fades into)"))?,
        lens: knob(kit, "kit.proc_field.cam_lens_deg", FOV, 10.0, 90.0, "deg", "Orbit camera (cam_free 1): the vertical field of view; the framing distance follows it, so the asset fills the frame the same (a longer lens, a flatter perspective)")?,
        aim: knob(kit, "kit.proc_field.cam_aim_y", 0.0, -1.0, 1.0, "", "Orbit camera (cam_free 1): where it aims, above (+) or below (-) the asset's centre as a share of its bounds radius (a reference camera's `cam_aim_y`: the asset sits lower in the frame for +, higher for -)")?,
        backdrop: knob(kit, "kit.proc_field.studio_backdrop", 0.0, 0.0, 255.0, "", "Grey studio sweep: the backdrop's grey as the picture shows it (8-bit sRGB luminance, a reference's `studio.backdrop_grey`); 0 the sweep's own")?,
        floor_grey: knob(kit, "kit.proc_field.studio_floor", 0.0, 0.0, 255.0, "", "Grey studio sweep: the lit floor's grey in front of the asset as the picture shows it (8-bit, `studio.floor_grey`), whatever the sun's height; 0 the sweep_floor colour")?,
        warmth: knob(kit, "kit.proc_field.studio_warmth", 0.0, -40.0, 40.0, "", "Grey studio sweep: the backdrop's and floor's red minus blue (8-bit, `studio.warmth`; + warm, - cool, 0 neutral grey)")?,
        // A submitted scene set-up's open-air staging and exposure (Evani.App
        // finds them by these words in the build: keep them literal).
        stage_set: knob(kit, "kit.proc_field.stage_set", 0.0, 0.0, 2.0, "", "A scene set-up's open-air staging: 1 the air effects' neutral staging (flat grey ground to the horizon, plain grey blocks and pillars near, middle and far ahead; backdrop `isolated`), 2 the sky over a thin flat dark ground strip (backdrop `skyfield`); 0 neither (the default). Wins over `staging`; a test scene keeps its own")?,
        exposure: knob(kit, "kit.proc_field.exposure", 1.0, EXPOSURE_RANGE.0, EXPOSURE_RANGE.1, "", "A scene set-up's exposure: a multiplier on the look's, staging's or recipe's own exposure (1 leaves it)")?,
        // The same set-up always gives the same picture (2026-11-14: the sky
        // dome's clouds and the distance fog's wisps drifted on with the real
        // time a page had run, so two shots of one view differed).
        anim_hold: knob(kit, "kit.proc_field.anim_hold", 1.0, 0.0, 1.0, "", "1 (the default): effects that drift with time (the sky dome's clouds, the distance fog's wisps) stand still at anim_time_s, so a picture depends only on its params; 0: they drift with the clock (a test scene with time_free 1 holds them at its time_s)")?,
        anim_time: knob(kit, "kit.proc_field.anim_time_s", ANIM_TIME_S, 0.0, 600.0, "s", "The moment the drifting effects stand at while anim_hold is 1")?,
        // A build of many assets (the engine's own sweeps) shows one at a time,
        // as the server's one-asset build does (2026-11-15: a whole row framed
        // by the orbit camera showed none of them).
        only: knob(kit, "kit.proc_field.only", 0.0, 0.0, ONLY_MAX, "", "0 (the default): every asset the build lists; k: only the k-th of them (the stats line's `items`, in that order), placed alone at the centre as a one-asset build places it, for a sweep over a many-asset build")?,
        // The art style the library's CPU assets are made in (2026-11-25, the
        // fine-block courtyard scenes: Cinematic Pixel, WK10).
        style: knob(kit, "kit.proc_field.style", 0.0, 0.0, 24.0, "", "The art style the build's CPU assets are generated in: 0 (the default) Cinematic Realism (WK24), k the style WKk (10 Cinematic Pixel); an asset that does not build it natively falls back to Realism")?,
    };
    kit.resource(k);
    kit.resource(Field::default());
    kit.resource(Staging::default());
    // The engine modules that draw this build's asset (the sky dome, with the
    // asset's own recipe), installed as a game does: without them a
    // module-drawn asset shows nothing, or its CPU stand-in (2026-11-13).
    let installed = evani_procedural_lib::hosts::install(kit, &evani_procedural_lib::registry()).map_err(|e| PluginError(format!("commons: the asset's engine module: {e}")))?;
    // A module-drawn asset this app can't draw (a hand-made package; the
    // export refuses one at pack): said plainly at render time, on the
    // overlay, in the console (`evani-field-refused`) and in the stats line,
    // never left as an empty picture without a reason.
    // A community scene's grass is drawn by the module the procedural module
    // hosts (it lays each ground's grass itself, community.rs): not missing there.
    #[cfg(feature = "community")]
    let missing: Vec<(String, &'static str)> = if kit.world.try_res::<crate::community::CommunityScene>().is_some() {
        installed.missing.iter().filter(|(_, h)| !evani_procedural_lib::hosts::drawn_here(kit.world, h)).cloned().collect()
    } else {
        installed.missing.clone()
    };
    #[cfg(not(feature = "community"))]
    let missing = installed.missing.clone();
    // A load plan's build (composition on: an item with its blocks, a
    // scene's fly build) hands each module-drawn block to the module the
    // procedural module hosts (`hand_over`, which says loudly what doesn't
    // show): not missing there. The server's one-asset check has no
    // composition, so its refusal is unchanged.
    let missing: Vec<(String, &'static str)> = if kit.world.try_res::<evani_procedural::compose::Composition>().is_some() {
        missing.into_iter().filter(|(_, h)| !evani_procedural_lib::hosts::drawn_here(kit.world, h)).collect()
    } else {
        missing
    };
    if let Some(why) = evani_procedural_lib::hosts::undrawable_reason(&missing) {
        if let Some(mut log) = kit.world.try_res_mut::<evani_core::overlay::ErrorLog>() {
            log.error(format!("Evani.commons render app: {why}."));
        }
        #[cfg(target_arch = "wasm32")]
        evani_core::web::console_log(true, &refused_line(&why));
    }
    kit.resource(Hosts { installed, ..Hosts::default() });
    Ok(())
}

/// The engine modules installed for this build's asset ([`build`]).
#[derive(Debug, Default)]
pub struct Hosts {
    pub installed: evani_procedural_lib::hosts::Installed,
    /// The (vertical fov, rows, sun elevation, sun azimuth) the dome's
    /// discs were last set for.
    sky_for: Option<[f32; 4]>,
    /// Whether the installed sky module shows (its dome and recipe: the
    /// picture with the asset) or is left out (the picture without it).
    sky_shown: Option<bool>,
    /// The values the sky recipe's scene params had before the recipe first
    /// set them (the studio's): what the picture without the asset puts back.
    before_recipe: Vec<(&'static str, ParamValue)>,
}

/// The `evani-field-refused` console line for an asset the app can't draw
/// (written on the web only).
#[cfg(any(target_arch = "wasm32", test))]
pub fn refused_line(why: &str) -> String {
    format!("evani-field-refused {{\"reason\":\"{}\"}}", why.replace(['"', '\\'], "'"))
}

/// The blocks of a placed load plan (an Evani.commons item with every block
/// under it, a scene's fly build) that an engine module draws, gathered as
/// the field places its top items (lib.rs `place`) and handed over by
/// [`hand_over`]: without it the turf's grass of a flown landscape was
/// scattered as copies no module drew (2026-12-08).
#[derive(Debug, Clone, Default)]
pub struct HandOver {
    /// Grounds with a grass cover (evani-grass lays it on their own ground):
    /// `(ground, its cover's block, where the ground is placed)`.
    pub covers: Vec<(String, String, [f32; 3])>,
    /// Each cover's band on its ground (its link's slope band, and whether
    /// it keeps out of the water), in [`Self::covers`]' order.
    pub bands: Vec<([f32; 2], bool)>,
    /// Each ground's up-facing triangles as the field draws it (its
    /// assembly: its own parts with every merged block), for the library's
    /// ground grass call (hosts.rs `lay_cover_on`).
    pub grounds: Vec<(String, Vec<evani_procedural_lib::ground_grass::Tri>)>,
    /// Module-drawn blocks handed to their module where they stand.
    pub blocks: Vec<(String, [f32; 3])>,
}

impl HandOver {
    /// What `a` (top item `root`'s assembly, placed at `at`) asks of the
    /// engine modules: its grass covers and its module-drawn parts.
    pub fn add(&mut self, lib: &Registry, root: &str, at: [f32; 3], a: &evani_procedural::compose::Assembly) {
        let gpu = |f: &str| matches!(lib.get(f).map(|x| x.info().path), Some(Path::Gpu { .. }));
        for c in &a.covers {
            if gpu(c.block) && !self.covers.iter().any(|(g, b, _)| g == root && b == c.block) {
                self.covers.push((root.to_string(), c.block.to_string(), at));
                self.bands.push((c.scatter.slope, c.scatter.avoid_water));
            }
        }
        if !a.covers.is_empty() && !self.grounds.iter().any(|(g, _)| g == root) {
            let meshes = a.output.meshes();
            let tris = evani_procedural_lib::ground_grass::up_tris(meshes.iter().map(|m| (&m.vertices[..], &m.indices[..])), at, 0.0, 1.0);
            self.grounds.push((root.to_string(), tris));
        }
        for p in &a.parts {
            if gpu(p) && !self.blocks.iter().any(|(f, _)| f == p) {
                self.blocks.push((p.to_string(), at));
            }
        }
    }

    /// The grass covers of `a`'s parts (top item `root`, placed at `at`):
    /// the composition places a part as its own plain mesh and never reads
    /// its links, so the grass a part carries in its own planned mixes (a
    /// stream's riverbank, the rain's roadside meadow, a plateau's flat top's
    /// turf) was left undrawn (2026-12-08: ten of the grounds `commons fly`
    /// listed). Each is laid on the part's own upward surface as drawn, or,
    /// for a part in the air (the rain), on the top item's ground. A part an
    /// engine module draws (a lake) has no surface of its own: its covers
    /// stay named as undrawn.
    pub fn add_parts(&mut self, lib: &Registry, graph: &evani_procedural::compose::Graph, reg: &ParamRegistry, style: &str, (root, at): (&str, [f32; 3]), a: &evani_procedural::compose::Assembly) {
        let gpu = |f: &str| matches!(lib.get(f).map(|x| x.info().path), Some(Path::Gpu { .. }));
        for part in &a.parts {
            if gpu(part) {
                continue;
            }
            let mut covers = Vec::new();
            part_covers(graph, part, &gpu, &mut covers, 0);
            if covers.is_empty() {
                continue;
            }
            let air = lib.get(part).is_some_and(|x| x.info().category == "sky");
            let ground = if air { root } else { part };
            if !self.grounds.iter().any(|(g, _)| g == ground) {
                let tris = if air {
                    let meshes = a.output.meshes();
                    evani_procedural_lib::ground_grass::up_tris(meshes.iter().map(|m| (&m.vertices[..], &m.indices[..])), at, 0.0, 1.0)
                } else {
                    let Some(g) = lib.generate(reg, part, style) else { continue };
                    let meshes = g.output.meshes();
                    evani_procedural_lib::ground_grass::up_tris(meshes.iter().map(|m| (&m.vertices[..], &m.indices[..])), at, 0.0, 1.0)
                };
                self.grounds.push((ground.to_string(), tris));
            }
            for (block, s) in covers {
                if !self.covers.iter().any(|(g, b, _)| g == ground && b == block) {
                    self.covers.push((ground.to_string(), block.to_string(), at));
                    self.bands.push((s.slope, s.avoid_water));
                }
            }
        }
    }
}

/// The module-drawn grass scattered by `id` itself or through its planned
/// mixes (the links the field would dress it with): `(block, its scatter)`.
fn part_covers(graph: &evani_procedural::compose::Graph, id: &str, module: &dyn Fn(&str) -> bool, out: &mut Vec<(&'static str, evani_procedural::compose::Scatter)>, depth: usize) {
    if depth > 8 {
        return;
    }
    for e in graph.edges(id) {
        match e.kind.scatter() {
            Some(s) if module(e.block) => {
                if !out.iter().any(|(b, _)| *b == e.block) {
                    out.push((e.block, s));
                }
            }
            _ if e.block.starts_with("planned:") => part_covers(graph, e.block, module, out, depth + 1),
            _ => {}
        }
    }
}

/// What the field handed to the engine modules, and what of it shows: one
/// `(block, what)` per block handed over, and `(block, why)` per block
/// nothing of which shows (each logged as an error, never left quiet).
#[derive(Debug, Clone, Default)]
pub struct Handed {
    pub done: bool,
    /// The art style the grass was laid in (laid again in a new one).
    pub style: String,
    pub handed: Vec<(String, String)>,
    pub undrawn: Vec<(String, String)>,
}

/// Whether the field has handed its module-drawn blocks over.
pub fn handed(world: &World) -> bool {
    world.try_res::<Handed>().is_some_and(|h| h.done)
}

/// Whether the field handed its blocks over in another art style than
/// `style` (the page set `kit.proc_field.style` after the first frame): the
/// item is placed and handed over again.
pub fn handed_stale(world: &World, style: &str) -> bool {
    world.try_res::<Handed>().is_some_and(|h| h.done && h.style != style)
}

/// Measure the placed scene again next frame (its land changed under the
/// same placements: scenefly.rs `apply_land`).
#[cfg(feature = "fly")]
pub fn remeasure(world: &mut World) {
    if let Some(mut f) = world.try_res_mut::<Field>() {
        f.key.clear();
    }
}

/// Take back what [`hand_over`] laid (the picture without the asset).
pub fn clear_handed(world: &mut World) {
    if world.try_res::<Handed>().is_some_and(|h| h.done) {
        evani_procedural_lib::hosts::clear_grass(world);
        world.insert_resource(Handed::default());
    }
}

/// Hand every module-drawn block of the placed item to its engine module,
/// as a game does (evani-procedural-lib `hosts`): each grass cover laid by
/// the library's own call for its ground in the field's art style, each
/// module-drawn part or top item handed where it stands (the sea, a lake,
/// a grass patch; the sky dome is the installed sky module's); then every
/// module-drawn block this build compiles in is checked: one its module
/// draws nothing for is an error on the overlay and an
/// `evani-field-undrawn {json}` console line, never an empty picture
/// without a reason.
pub fn hand_over(world: &mut World, mut hand: HandOver, style: &str) {
    use evani_procedural_lib::hosts;
    // Grass is laid afresh each time the field places its item.
    hosts::clear_grass(world);
    let mut out = Handed { done: true, style: style.to_string(), ..Handed::default() };
    // Oceans draws the ocean waves merged into its own sea (one sea).
    if hand.blocks.iter().any(|(f, _)| f == "water-oceans") {
        hand.blocks.retain(|(f, _)| f != "water-ocean-waves");
    }
    // A water block handed over keeps a cover that avoids water out of it
    // (the lake's, the pond's surface stands at its point's height).
    let water = hand.blocks.iter().find(|(f, _)| f.starts_with("water-")).map(|(_, at)| at[1]);
    let n = hand.covers.len().max(1);
    for (i, (ground, cover, at)) in hand.covers.iter().enumerate() {
        // A ground with a grass call of its own (GRASS_COVERS) keeps it;
        // every other one gets the library's ground grass call on its
        // surface as the field draws it (2026-12-08).
        let own = cover == "vegetation-short-grass" && hosts::GRASS_COVERS.iter().any(|(g, c, _)| g == ground && c == cover);
        let tris = hand.grounds.iter().find(|(g, _)| g == ground).map(|(_, t)| &t[..]).unwrap_or(&[]);
        // A flown round's land running on to a horizon is grassed on its
        // square (scenefly.rs `land_square`), never kilometres thin, and its
        // start view stands over that ground.
        #[cfg(feature = "fly")]
        let tris = &crate::scenelook::on_square(tris, *at, crate::scenefly::land_square(world))[..];
        #[cfg(feature = "fly")]
        crate::scenefly::keep_square_ground(world, tris);
        let laid = if own {
            hosts::lay_grass(world, ground, *at, 0.0, 1.0, style)
        } else {
            let (slope, dry) = hand.bands.get(i).copied().unwrap_or(([0.0, 40.0], false));
            let band = hosts::CoverBand { slope, water: if dry { water } else { None } };
            // The patches left shared by the covers still to lay.
            hosts::lay_cover_on(world, cover, tris, band, style, 1.0 / (n - i) as f32)
        };
        match laid {
            Ok(k) => out.handed.push((cover.clone(), format!("evani-grass lays it on {ground} ({k} patches)"))),
            Err(why) => out.undrawn.push((cover.clone(), format!("its cover on {ground}: {why}"))),
        }
    }
    for (f, at) in &hand.blocks {
        match hosts::hand(world, f, *at, 0.0, 1.0, style) {
            Ok(h) => {
                for line in &h.missing {
                    world.res_mut::<evani_core::overlay::ErrorLog>().note(format!("{f}: {line}"));
                }
                if let Some(mut s) = world.try_res_mut::<ProcScene>() {
                    for p in &h.parts {
                        let k = s.place(p.feature, p.at);
                        if let Some(pl) = s.placements.get_mut(k) {
                            pl.yaw = p.yaw;
                            pl.normal = p.normal;
                        }
                    }
                }
                out.handed.push((f.clone(), h.what));
            }
            Err(why) => out.undrawn.push((f.clone(), why)),
        }
    }
    // Every module-drawn block compiled in must show (a stand-in part, the
    // sun and moon discs, is the installed sky dome's).
    let drawn = world.try_res::<Registry>().map(|r| hosts::module_drawn(&r)).unwrap_or_default();
    for (f, h) in drawn {
        if hosts::is_stand_in(&f) || out.undrawn.iter().any(|(b, _)| *b == f) {
            continue;
        }
        if !hosts::drawing(world, &f) {
            let why = if out.handed.iter().any(|(b, _)| *b == f) { format!("it was handed to the engine's `{h}` module, which draws nothing for it") } else { format!("nothing in the item places it for the engine's `{h}` module (no grass call for its ground, or no hand-over for it)") };
            out.undrawn.push((f, why));
        }
    }
    for (f, why) in &out.undrawn {
        world.res_mut::<evani_core::overlay::ErrorLog>().error(format!("Evani.commons render app: {f} is compiled in but nothing of it shows: {why}"));
        #[cfg(target_arch = "wasm32")]
        evani_core::web::console_log(true, &undrawn_line(f, why));
    }
    world.insert_resource(out);
}

/// The `evani-field-undrawn` console line for a module-drawn block the
/// field couldn't show (written on the web only).
#[cfg(any(target_arch = "wasm32", test))]
pub fn undrawn_line(block: &str, why: &str) -> String {
    let q = |s: &str| s.replace(['"', '\\'], "'");
    format!("evani-field-undrawn {{\"block\":\"{}\",\"reason\":\"{}\"}}", q(block), q(why))
}

/// Whether this build installed the sky module.
fn sky_installed(world: &World) -> bool {
    world.try_res::<Hosts>().is_some_and(|h| h.installed.hosts.contains(&"sky"))
}

/// The picture without the asset, for a module-drawn one (2026-11-14: the
/// server's mask pass hid only placed meshes, so a sky item's sky was in both
/// pictures, they matched and every sky round was refused as "shows almost
/// nothing of the asset"). The asset is all its module adds: with
/// `subject_off` the sky module is left out as if it weren't installed: the
/// dome (and the discs it draws) off, the recipe's grade, light, ambient and
/// haze put back to the studio's, and (in [`sky_floor`] and [`recipe_sun`])
/// its dusk land, tree line and own sun gone. Turned back on, the dome shows
/// and [`module_sky`] lights it with its recipe again. Runs before the sweep,
/// which then re-stages the grey studio if this frame wants it.
fn module_off(world: &mut World) {
    if !sky_installed(world) {
        return;
    }
    let show = !subject_off(world);
    if world.res::<Hosts>().sky_shown == Some(show) {
        return;
    }
    let before = world.res::<Hosts>().before_recipe.clone();
    {
        let mut reg = world.res_mut::<ParamRegistry>();
        if show {
            if let Some(id) = reg.id("sky.visible") {
                let _ = reg.reset(id);
            }
        } else {
            set(&mut reg, "sky.visible", ParamValue::Bool(false));
            // The scene as it was before the recipe lit it (the studio's
            // light, ambient, haze and grade), exactly as if the module had
            // never been installed.
            for (name, v) in before.iter().cloned() {
                if let Some(id) = reg.id(name) {
                    let _ = reg.set(id, v);
                }
            }
        }
    }
    {
        let mut h = world.res_mut::<Hosts>();
        h.sky_shown = Some(show);
        // The recipe is lit again on the way back.
        h.sky_for = None;
    }
    if !show {
        // The studio was put back: the sweep re-stages itself if wanted.
        let mut f = world.res_mut::<Field>();
        f.sweep = None;
        f.sweep_reach = None;
        f.sweep_back = None;
        // ...and the open-air staging its sky.
        f.open = None;
    }
}

/// The moon's distance from the sun on the sky (degrees) when the render
/// app places it: straight above the sun, as the sun and moon discs'
/// reference (a thin evening crescent 23.2 degrees over a low sun; measured
/// in the `sunmoon` scene, kit src/sunmoon.rs: 25.14 - 1.9).
pub const MOON_ELONGATION: f32 = 23.2;

/// Whether `feature`'s CPU mesh is only a stand-in for a module this build
/// installed (the field never places it).
pub fn hosted(world: &World, feature: &str) -> bool {
    evani_procedural_lib::hosts::is_stand_in(feature)
        && world.try_res::<Hosts>().is_some_and(|h| {
            let hs = &h.installed.hosts;
            evani_procedural_lib::hosts::MODULE_PARTS.iter().any(|(f, host)| *f == feature && hs.contains(host))
        })
}

/// The installed sky dome follows the render service's sun, its discs are
/// sampled over this view's pixel, and the moon stands over the sun, as a
/// game tells them (src/sunmoon.rs does the same for its reference view).
fn module_sky(world: &mut World, pose: Option<&CameraPose>) {
    let Some((on, was)) = world.try_res::<Hosts>().map(|h| (h.installed.hosts.contains(&"sky"), h.sky_for)) else { return };
    if !on || subject_off(world) {
        return;
    }
    let (rows, fov) = world.try_res::<RenderWorld>().map_or((1024.0, FOV), |r| (if r.viewport_css[1] > 0.0 { r.viewport_css[1] } else { 1024.0 }, pose.map_or(r.camera.fov_y_deg, |p| p.fov_y_deg)));
    let sun = {
        let reg = world.res::<ParamRegistry>();
        reg.id("render.light.direction").and_then(|id| reg.value(id)).and_then(|v| match v {
            ParamValue::Vec3(d) | ParamValue::Color(d) => Some(d),
            _ => None,
        })
    };
    let Some(sun) = sun else { return };
    let el = sun[1].clamp(-1.0, 1.0).asin().to_degrees();
    let az = sun[0].atan2(sun[2]).to_degrees();
    let now = [fov, rows, el, az];
    if was == Some(now) {
        return;
    }
    let (mel, maz) = moon_over_sun(el, az);
    let keep = world.try_res::<Hosts>().is_some_and(|h| h.before_recipe.is_empty());
    #[cfg(feature = "fly")]
    let flown_sky = crate::scenefly::sky_params(world);
    // A community scene's time of day: the golden-hour recipe lights only its
    // dawn and dusk; its other times keep the studio's daylight.
    #[cfg(feature = "community")]
    let time = crate::community::light(world);
    #[cfg(not(feature = "community"))]
    let time: Option<()> = None;
    {
        let mut reg = world.res_mut::<ParamRegistry>();
        set(&mut reg, "sky.follow_light", ParamValue::Bool(true));
        set(&mut reg, "sky.disc_pixel", ParamValue::F32(fov / rows.max(1.0)));
        set(&mut reg, "sky.moon_elevation", ParamValue::F32(mel));
        set(&mut reg, "sky.moon_azimuth", ParamValue::F32(maz));
        // What the recipe overrides, kept once for the picture without the
        // asset ([`module_off`]).
        let before: Vec<(&'static str, ParamValue)> = if keep {
            evani_procedural_lib::hosts::sky_recipe_params().into_iter().filter_map(|n| reg.id(n).and_then(|id| reg.value(id)).map(|v| (n, v))).collect()
        } else {
            vec![]
        };
        match &time {
            #[cfg(feature = "community")]
            Some(l) => {
                if l.golden() {
                    evani_procedural_lib::hosts::apply_sky_recipe(&mut reg);
                } else {
                    // The dome's own clear-day sky, not the golden hour's
                    // (tuned to a sun on the skyline, white under a high one).
                    for (name, v) in evani_procedural_lib::hosts::day_sky_params() {
                        set(&mut reg, name, v);
                    }
                }
                for (name, v) in crate::community::time_params(l) {
                    set(&mut reg, name, v);
                }
            }
            _ => {
                // A flown scene by day: its style's daytime dome, not the
                // golden hour's (scenelook.rs); else the installed recipe.
                #[cfg(feature = "fly")]
                let day = flown_sky.clone();
                #[cfg(not(feature = "fly"))]
                let day: Option<Vec<(&'static str, ParamValue)>> = None;
                match day {
                    Some(list) => {
                        for (name, v) in list {
                            set(&mut reg, name, v);
                        }
                    }
                    None => {
                        evani_procedural_lib::hosts::apply_sky_recipe(&mut reg);
                    }
                }
            }
        }
        drop(reg);
        if keep && let Some(mut h) = world.try_res_mut::<Hosts>() {
            h.before_recipe = before;
        }
    }
    if let Some(mut h) = world.try_res_mut::<Hosts>() {
        h.sky_for = Some(now);
    }
}

/// The sun for this frame (`(yaw, pitch)` degrees): the service's when it
/// passes one (`sun_free`), at its height too, so its light-change view
/// really changes the light; else the installed sky recipe's own elevation
/// when it has one (the sun and moon discs: their low golden-hour sun, which
/// their colours are fitted to and wash out above), at `yaw`; else the
/// studio's (`None`). 2026-11-14: the server's view 0 passes the reference's
/// sun (about 2 degrees for the discs, ref_classes.json), so the scored look
/// holds; the recipe's 1.9 used to override every view, the light change
/// included. Without the asset ([`module_off`]) the recipe has no say.
fn recipe_sun(world: &World, sun: Option<(f32, f32)>, yaw: f32) -> Option<(f32, f32)> {
    // A community scene is lit at its own time of day (community.rs `Light`).
    #[cfg(feature = "community")]
    if let Some(s) = crate::community::sun(world) {
        return Some(s);
    }
    let recipe = (sky_installed(world) && !subject_off(world)).then(evani_procedural_lib::hosts::recipe_sun_elevation).flatten();
    sun_for(sun, recipe, yaw)
}

/// The one rule for the sun: the passed sun (`sun_free` 1: yaw and pitch)
/// whenever there is one, a sky recipe's included; else the recipe's own
/// elevation (`recipe`) at `yaw`; else none (the studio's).
pub fn sun_for(passed: Option<(f32, f32)>, recipe: Option<f32>, yaw: f32) -> Option<(f32, f32)> {
    passed.or_else(|| recipe.map(|el| (yaw, el)))
}

/// The floor's colour under an installed sky recipe that has its own land
/// (the discs' dark dusk fields), else `None` (the studio's stone floor).
/// Without the asset ([`subject_off`]) it is `None`: the land and its tree
/// line exist only for the recipe, so they go with it.
pub fn sky_floor(world: &World) -> Option<[f32; 4]> {
    // A community scene's land by day and by night (its dawn and dusk keep
    // the recipe's dusk fields below).
    #[cfg(feature = "community")]
    if let Some(l) = crate::community::light(world).filter(|l| !l.golden()) {
        return Some(if l.night() { crate::community::NIGHT_LAND } else { crate::community::DAY_LAND });
    }
    let sky = sky_installed(world) && !subject_off(world);
    let c = sky.then(evani_procedural_lib::hosts::recipe_land).flatten()?;
    Some([c[0], c[1], c[2], 1.0])
}

/// The distant tree line on a sky recipe's land: the render app's staging
/// for a sky item has the land a player stands on, as the column's own
/// scene (kit src/sunmoon.rs) and the reference have: wide, flat, dark
/// crowns all round at 160 to 190 m (inside the 400 m floor, whose edge is
/// the land's skyline), in woods with field gaps (about 80 percent covered).
/// A wood shows 0.3 to 0.8 degrees over that skyline (the reference's far
/// woods: a thin, ragged band), a few tall stands 1.2 to 1.6; its crowns are
/// flattened and overlap into a noisy top, and their bases sink 0.5 m.
const TREE_RING: f32 = 175.0;
/// The woods' colour: near black against the dusk sky (the reference's
/// woods are about 8 of 255).
const TREE_COLOUR: [f32; 3] = [0.03, 0.03, 0.04];
/// The dusk haze the farthest crowns lean toward (the skyline's warm grey).
const TREE_HAZE: [f32; 3] = [0.30, 0.16, 0.13];
/// The eye's height over the land (the website's player camera).
const TREE_EYE: f32 = 1.7;
/// Half the floor's width (lib.rs draws it 400 m across).
const FLOOR_HALF: f32 = 200.0;

/// Draw the tree line and the land's darker patches round the field when an
/// installed sky recipe has its own land ([`sky_floor`]); nothing otherwise.
/// `material` is the floor's.
pub fn draw_sky_land(world: &mut World, material: u32) {
    // The dusk tree line and patches belong to the golden-hour recipe only.
    // ...and to the field's floor they stand on: a scene without its floor
    // (a sea over the ground) has no land for them.
    #[cfg(feature = "community")]
    if crate::community::light(world).is_some_and(|l| !l.golden()) || !crate::community::ground(world) {
        return;
    }
    let Some(land) = sky_floor(world) else { return };
    let mut rw = world.res_mut::<RenderWorld>();
    for m in land_patches(material, [land[0], land[1], land[2]]).into_iter().chain(tree_line(material)) {
        rw.draw_mesh(m);
    }
}

/// The land's skyline at `bearing` (radians): the floor's edge seen from the
/// eye, in degrees under the horizontal (negative).
fn skyline_deg(bearing: f32) -> f32 {
    let edge = FLOOR_HALF / bearing.sin().abs().max(bearing.cos().abs());
    -(TREE_EYE / edge).atan().to_degrees()
}

/// The tree line's meshes (fixed: the same every frame and every run).
/// Woods 3 to 25 degrees long with field gaps of 0.5 to 6 between them
/// (about 80 percent covered); each wood a row of overlapping, flattened
/// crowns whose heights wander (a noisy top), lower at the wood's ends; about
/// one wood in eight holds a tall stand.
pub fn tree_line(material: u32) -> Vec<MeshInstance> {
    let mut out = vec![];
    let (mut bearing, mut wood) = (0.0f32, 0u32);
    while bearing < 360.0 {
        wood += 1;
        let r = |k: u32| hash01(wood, 900 + k);
        let (from, to) = (bearing, (bearing + 3.0 + 22.0 * r(1) * r(1)).min(360.0));
        bearing = to + 0.5 + 5.5 * r(2) * r(2);
        let d0 = TREE_RING + (r(3) - 0.5) * 24.0;
        // The wood's usual height over the land's skyline, in degrees.
        let usual = 0.35 + 0.35 * r(4);
        // A tall stand: a mound 5 degrees across, peaking 1.2 to 1.6.
        let stand = (r(5) < 0.125).then(|| (from + (to - from) * (0.2 + 0.6 * r(6)), 1.2 + 0.4 * r(7)));
        let (mut at_deg, mut i) = (from, 0u32);
        while at_deg < to {
            i += 1;
            let g = |k: u32| hash01(wood * 4096 + i, 1200 + k);
            let edge = ((at_deg - from).min(to - at_deg) / 1.5).clamp(0.0, 1.0);
            let mut shows = usual * (0.55 + 0.45 * edge) * (0.8 + 0.4 * g(1));
            if let Some((at, peak)) = stand {
                let x = ((at_deg - at) / 2.5).clamp(-1.0, 1.0);
                shows = shows.max(peak * (1.0 - x * x).sqrt() * (0.8 + 0.2 * g(2)));
            }
            let d = d0 + (g(3) - 0.5) * 6.0;
            let vh = d * shows.to_radians().tan();
            let w = vh * (1.6 + 0.8 * g(4));
            let b = at_deg.to_radians();
            let top = TREE_EYE + d * (skyline_deg(b) + shows).to_radians().tan();
            let (at, side) = ([b.sin() * d, 0.0, b.cos() * d], [b.cos(), -b.sin()]);
            let rot = evani_render::math::quat_axis_angle([0.0, 1.0, 0.0], -side[1].atan2(side[0]));
            // Far crowns lean a little toward the dusk haze.
            let far = ((d - 160.0) / 30.0).clamp(0.0, 1.0) * 0.12;
            let tint = |v: f32| {
                let c = |k: usize| (TREE_COLOUR[k] + (TREE_HAZE[k] - TREE_COLOUR[k]) * far) * v;
                [c(0), c(1), c(2), 1.0]
            };
            let piece = |mesh: MeshId, y: f32, scale: [f32; 3], v: f32| {
                let mut m = MeshInstance::new(mesh, [at[0], y, at[2]]);
                m.scale = scale;
                m.rotation = rot;
                m.material = material;
                m.color = tint(v);
                m
            };
            // The crown: a flattened lens whose top is the tree's top.
            out.push(piece(MeshId::LOW_SPHERE, top - vh * 0.5, [w, vh, w * 0.8], 0.85 + 0.3 * g(6)));
            // Underwood: the tree's base sinks 0.5 m into the land.
            let fill = (top - vh * 0.5 + 0.5).max(0.1);
            out.push(piece(MeshId::CUBE, -0.5 + fill * 0.5, [w * 0.8, fill, w * 0.4], 0.9));
            // Crowns overlap more where they are tall, so a stand stays ragged.
            let step = if shows > 0.9 { 0.25 } else { 0.45 };
            at_deg += (w * (step + 0.2 * g(5)) / d).to_degrees();
        }
    }
    out
}

/// A few large, flat, darker patches on the land (the reference's fields are
/// not one flat colour): seeded, 15 to 45 m across, between 20 and 150 m out,
/// a hair over the floor. `land` is the floor's colour.
pub fn land_patches(material: u32, land: [f32; 3]) -> Vec<MeshInstance> {
    (0..48u32)
        .map(|i| {
            let h = |k: u32| hash01(i, 700 + k);
            let (b, d) = (h(1) * std::f32::consts::TAU, 20.0 + 130.0 * h(2).sqrt());
            let size = 15.0 + 30.0 * h(3);
            let mut m = MeshInstance::new(MeshId::PLANE, [b.sin() * d, 0.02 + 0.01 * (i % 4) as f32, b.cos() * d]);
            m.scale = [size, 1.0, size * (0.4 + 0.5 * h(4))];
            m.rotation = evani_render::math::quat_axis_angle([0.0, 1.0, 0.0], h(5) * std::f32::consts::PI);
            m.material = material;
            let v = 0.6 + 0.3 * h(6);
            m.color = [land[0] * v, land[1] * v * (0.95 + 0.1 * h(7)), land[2] * v, 1.0];
            m
        })
        .collect()
}

/// The moon's (elevation, azimuth) for a sun at (`el`, `az`) degrees.
pub fn moon_over_sun(el: f32, az: f32) -> (f32, f32) {
    ((el + MOON_ELONGATION).min(89.0), az)
}

fn scene_of(world: &World) -> u32 {
    let Some(k) = world.try_res::<Knobs>().map(|k| *k) else { return 0 };
    world.res::<ParamRegistry>().f32(k.scene).round().clamp(0.0, 4.0) as u32
}

/// `kit.proc_field.style`'s value as a style id: 0 (or anything outside
/// 1..=24) Cinematic Realism, k `WKk` (two digits).
pub fn style_id(v: f32) -> String {
    let k = if v.is_finite() { v.round() as i32 } else { 0 };
    if (1..=24).contains(&k) { format!("WK{k:02}") } else { evani_procedural::REALISM.to_string() }
}

/// The highest `only` (a build lists fewer assets than this).
pub const ONLY_MAX: f32 = 512.0;

/// The build's CPU assets the field places, in order (not those an engine
/// module draws): what `kit.proc_field.only` counts and the stats line's
/// `items` names.
pub fn items(world: &World) -> Vec<String> {
    match world.try_res::<Registry>() {
        Some(r) => r.assets().filter(|a| a.info().path == Path::Cpu).map(|a| a.info().feature()).filter(|f| !hosted(world, f)).collect(),
        None => Vec::new(),
    }
}

/// The placed assets' measured box (`lo`, `hi`), once measured.
#[cfg(all(feature = "fly", test))]
pub fn field_bounds(world: &World) -> Option<([f32; 3], [f32; 3])> {
    world.try_res::<Field>().and_then(|f| f.bounds)
}

/// The box of the scene's geometry, without the parts in the air (the sky,
/// the distance fog's bank, a cloud volume): what a flown scene's start view
/// frames. The whole box when every part is in the air (a sky item alone).
#[cfg(feature = "fly")]
fn ground_bounds(f: &Field) -> Option<([f32; 3], [f32; 3])> {
    solid_bounds(f.parts.iter().map(|p| (p.air, p.bounds))).or(f.bounds)
}

/// The union of the boxes of the parts not in the air (`(air, box)` each).
pub fn solid_bounds(parts: impl Iterator<Item = (bool, Option<([f32; 3], [f32; 3])>)>) -> Option<([f32; 3], [f32; 3])> {
    parts.filter(|(air, _)| !air).filter_map(|(_, b)| b).reduce(|(a, b), (lo, hi)| (std::array::from_fn(|i| a[i].min(lo[i])), std::array::from_fn(|i| b[i].max(hi[i]))))
}

/// `kit.proc_field.only`: 0 every asset, else the 1-based place of the one
/// asset to show (clamped to the last).
pub fn only(world: &World) -> usize {
    let Some(k) = world.try_res::<Knobs>().map(|k| *k) else { return 0 };
    pick_index(world.res::<ParamRegistry>().f32(k.only))
}

/// `only`'s value as a 1-based place (0: every asset).
pub fn pick_index(v: f32) -> usize {
    if v.is_finite() && v >= 0.5 { v.round().min(ONLY_MAX) as usize } else { 0 }
}

/// The assets to place for `only` (`k` 1-based, 0 all): the k-th alone
/// (the last when k is past the end), else all of them.
pub fn pick(features: Vec<String>, k: usize) -> Vec<String> {
    if k == 0 || features.len() <= 1 {
        return features;
    }
    let i = k.min(features.len()) - 1;
    features.into_iter().nth(i).into_iter().collect()
}

/// True while the field should draw no asset: the mask pass, and the wind
/// and current scenes (their asset acts only through its field).
pub fn subject_off(world: &World) -> bool {
    let Some(k) = world.try_res::<Knobs>().map(|k| *k) else { return false };
    world.res::<ParamRegistry>().f32(k.subject_off) >= 0.5 || matches!(scene_of(world), 1 | 2)
}

fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(v) = reg.value(id).and_then(|like| evani_procedural::studio::coerce(like, v))
    {
        let _ = reg.set(id, v);
    }
}

/// The camera mode: `cam_free` rounded (0..3).
fn mode(v: f32) -> u32 {
    if v < 0.5 {
        0
    } else if v < 1.5 {
        1
    } else if v < 2.5 {
        2
    } else {
        3
    }
}

/// The vertical field of view (deg) for `fov_h` across a picture of
/// `aspect` (width / height).
fn fov_y(fov_h: f32, aspect: f32) -> f32 {
    (2.0 * ((fov_h * 0.5).to_radians().tan() / aspect.max(0.05)).atan()).to_degrees()
}

/// An orbit pose round `t` at `d` along yaw and pitch (deg).
fn orbit(t: [f32; 3], d: f32, yaw: f32, pitch: f32, fov_y_deg: f32) -> CameraPose {
    let (y, p) = (yaw.to_radians(), pitch.to_radians());
    CameraPose { eye: [t[0] + d * p.cos() * y.sin(), t[1] + d * p.sin(), t[2] + d * p.cos() * y.cos()], target: t, up: [0.0, 1.0, 0.0], fov_y_deg }
}

/// What the cameras frame: the centre, the 3D and horizontal bounds radius
/// and the half sizes; a test scene's own extent for the wind and current
/// scenes.
fn framing(world: &World, scene: u32) -> ([f32; 3], f32, f32, [f32; 3]) {
    let b = match scene {
        1 => Some(([-scenes::MEADOW_HALF, 0.0, -scenes::MEADOW_HALF], [scenes::MEADOW_HALF, scenes::TREE_H, scenes::MEADOW_HALF])),
        2 => Some(([-scenes::CHANNEL_HALF_LEN, -0.3, -3.0], [scenes::CHANNEL_HALF_LEN, 0.5, 3.0])),
        _ => world.res::<Field>().bounds,
    };
    match b {
        Some((lo, hi)) => {
            let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
            let h = [(hi[0] - lo[0]) * 0.5, (hi[1] - lo[1]) * 0.5, (hi[2] - lo[2]) * 0.5];
            let r = (h[0] * h[0] + h[1] * h[1] + h[2] * h[2]).sqrt().max(0.05);
            (c, r, (h[0] * h[0] + h[2] * h[2]).sqrt().max(0.05), h)
        }
        None => (TARGET, 0.0, 0.05, [0.0; 3]),
    }
}

/// Stage the studio once, move or restore the sun, measure and report the
/// asset when asked, stage the test scene; the free camera for this frame,
/// or `None` for the field's own.
pub fn update(world: &mut World) -> Option<CameraPose> {
    let k = *world.try_res::<Knobs>()?;
    let (m, yaw, pitch, dist, sun, stats, sun_yaw) = {
        let r = world.res::<ParamRegistry>();
        let sun = (r.f32(k.sun_free) >= 0.5).then(|| (r.f32(k.sun_yaw), r.f32(k.sun_pitch)));
        (mode(r.f32(k.cam_free)), r.f32(k.yaw), r.f32(k.pitch), r.f32(k.dist), sun, r.f32(k.stats) >= 0.5, r.f32(k.sun_yaw))
    };
    let (stand, eye_m, fov_h, preset, staging, lens, aim) = {
        let r = world.res::<ParamRegistry>();
        (r.f32(k.stand), r.f32(k.eye), r.f32(k.fov), r.f32(k.preset).round() as u32, r.f32(k.staging).round() as u32, r.f32(k.lens).clamp(10.0, 90.0), r.f32(k.aim).clamp(-1.0, 1.0))
    };
    let scene = scene_of(world);
    let (open, exposure) = {
        let r = world.res::<ParamRegistry>();
        (stage_set_for(r.f32(k.stage_set), scene), r.f32(k.exposure))
    };
    let held = {
        let r = world.res::<ParamRegistry>();
        anim_clock(r.f32(k.time_free), r.f32(k.time_s), r.f32(k.anim_hold), r.f32(k.anim_time))
    };
    evani_procedural_lib::clock::hold(world, held);
    let style = style_id(world.res::<ParamRegistry>().f32(k.style));
    // A flown scene is drawn in its round's style (scenelook.rs), unless the
    // page set one.
    #[cfg(feature = "fly")]
    let style = crate::scenefly::look_style(world, world.res::<ParamRegistry>().f32(k.style)).unwrap_or(style);
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && s.style != style
    {
        s.style = style;
    }
    let passed = sun.is_some();
    let sun = recipe_sun(world, sun, sun_yaw);
    // A flown scene's sun is its round's, stood from the start view
    // (scenelook.rs), unless the page passes one or a studio camera has the
    // view (the server's views keep theirs).
    #[cfg(feature = "fly")]
    let sun = if passed || m >= 1 || preset >= 1 || scene >= 1 { sun } else { crate::scenefly::look_sun(world).or(sun) };
    #[cfg(not(feature = "fly"))]
    let _ = passed;
    stage(world, sun);
    // A scene build flies free unless a studio camera is asked for
    // (scenefly.rs): the server's views and the round pictures set one.
    #[cfg(feature = "fly")]
    let flying = {
        let off = world.res::<ParamRegistry>().f32(k.subject_off) >= 0.5;
        crate::scenefly::installed(world) && crate::scenefly::engage(world, m >= 1 || preset >= 1 || scene >= 1 || off)
    };
    #[cfg(not(feature = "fly"))]
    let flying = false;
    if m >= 1 || stats || preset >= 1 || scene >= 1 || flying {
        measure(world);
    }
    report(world, stats);
    test_scene(world, k, scene);
    let aspect = world.try_res::<RenderWorld>().map(|r| r.viewport_css).filter(|v| v[0] > 0.0 && v[1] > 0.0).map_or(1.5, |v| v[0] / v[1]);
    // The two-view preset, round the landform's long axis.
    let (m, yaw, pitch, dist, stand, eye_m, fov_h) = match preset {
        1 | 2 => {
            let (_, _, _, h) = framing(world, scene);
            let long = if h[0] >= h[2] { 90.0 } else { 0.0 };
            if preset == 1 { (3, long + OVERVIEW_YAW + yaw, OVERVIEW_PITCH, 1.0, stand, eye_m, FOV_H) } else { (2, long + yaw, 0.0, dist, INSIDE_STAND, EYE_M, FOV_H) }
        }
        // The player on a strip faces along it (never for a volume in the air).
        _ if m == 2 && scene == 0 && !world.res::<Field>().parts.iter().any(|p| p.air) => {
            let (_, _, _, h) = framing(world, scene);
            (m, yaw + along(h), pitch, dist, stand, eye_m, fov_h)
        }
        _ => (m, yaw, pitch, dist, stand, eye_m, fov_h),
    };
    let pose = free_camera(world, scene, aspect, (m, yaw, pitch, dist, stand, eye_m, fov_h, lens, aim));
    // The free-fly camera, framed on the scene's bounds (its start view while
    // nobody has flown, and its far plane's reach).
    #[cfg(feature = "fly")]
    let pose = if flying {
        // Framed on the scene's geometry, never its air: the distance fog's
        // bank is as wide as the fog sees, so a fog set to see kilometres
        // would frame the start view kilometres out (2026-12-08).
        let ground = ground_bounds(&world.res::<Field>());
        // A round's land running on to a horizon is framed on its square,
        // and the far plane reaches its horizon (scenefly.rs `apply_land`).
        let b = crate::scenefly::framed_box(world, ground);
        crate::scenefly::reach_horizon(world, ground);
        crate::scenefly::fit_sky(world);
        crate::scenefly::frame(world, b, aspect);
        if let Some((lo, hi)) = b {
            crate::scenefly::light(world, lo, hi);
        }
        crate::scenefly::camera(world)
    } else {
        pose
    };
    place_air(world, if m == 2 && scene == 0 { pose.as_ref() } else { None }, yaw, pitch, aspect);
    eye_report(world, stats && m == 2 && scene == 0, pose.as_ref(), [stand, eye_m, yaw, pitch, fov_h]);
    // The free-fly camera sets its own far plane (evani-core `fly::camera`);
    // two owners would change it every frame.
    let own_far = flying;
    if !own_far {
        reach(world, scene, pose.as_ref(), open);
    }
    module_off(world);
    open_air(world, open, pose.as_ref());
    sweep(world, open == 0 && sweep_wanted(staging, m, preset, scene), scene, pose.as_ref());
    module_sky(world, pose.as_ref());
    expose(world, exposure);
    shot_report(world);
    pose
}

/// The staging this frame stages (the word a shot script finds in
/// `readyState().notes.staging`): `sweep` (the grey studio sweep), `sky` (the
/// studio sky), `isolated` (`stage_set` 1) or `skyfield` (`stage_set` 2).
pub fn staging_word(open: Option<u32>, sweep: Option<bool>) -> &'static str {
    match (open, sweep) {
        (Some(1), _) => "isolated",
        (Some(2), _) => "skyfield",
        (_, Some(true)) => "sweep",
        _ => "sky",
    }
}

/// What a shot script sees beside the ready answer (evani-render
/// shot_ready.rs, docs/EVANI_COMMONS.md "Ready to shoot"): the staging this
/// frame stages, its backdrop (`render.clear_color`, linear) and the look's
/// haze (near,far), and a wait while the asset isn't placed yet. Only where
/// the renderer reads it (its `hooks`).
fn shot_report(world: &mut World) {
    if world.try_res::<evani_render::ShotHold>().is_none() {
        return;
    }
    let staging = {
        let f = world.res::<Field>();
        staging_word(f.open, f.sweep)
    };
    let (backdrop, haze) = {
        let reg = world.res::<ParamRegistry>();
        let get = |n: &str| reg.id(n).and_then(|id| reg.value(id));
        let backdrop = match get("render.clear_color") {
            Some(ParamValue::Color(c)) => Some(format!("{:.4},{:.4},{:.4}", c[0], c[1], c[2])),
            _ => None,
        };
        // The look's haze in force (the sweep fades its floor into the backdrop with it).
        let haze = match (get("look.stylizedpbr.haze_near"), get("look.stylizedpbr.haze_far")) {
            (Some(ParamValue::F32(n)), Some(ParamValue::F32(f))) => Some(format!("{n},{f}")),
            _ => None,
        };
        (backdrop, haze)
    };
    // A CPU asset to place (not one a module draws) and none placed yet.
    let unplaced = !subject_off(world)
        && world.try_res::<ProcScene>().is_some_and(|s| s.placements.is_empty())
        && world.try_res::<Registry>().is_some_and(|r| r.assets().any(|a| a.info().path == Path::Cpu && !hosted(world, &a.info().feature())));
    let mut h = world.res_mut::<evani_render::ShotHold>();
    h.note("staging", staging);
    if let Some(b) = backdrop {
        h.note("backdrop", b);
    }
    if let Some(z) = haze {
        h.note("haze", z);
    }
    if unplaced {
        h.wait("the asset isn't placed yet");
    }
}

/// Where a placement sits at home: where lib.rs placed it, before
/// [`place_air`] moved it (`moved[i]`: where it moved it to, and from).
fn home_of(moved: &[Option<([f32; 3], [f32; 3])>], i: usize, at: [f32; 3]) -> [f32; 3] {
    match moved.get(i) {
        Some(Some((to, home))) if *to == at => *home,
        _ => at,
    }
}

/// A volume in the air for the player camera `pose` (cam_free 2; `None`
/// for every other view): every sky item whose box lies wholly above the
/// eye is moved level, its altitude kept, to where the player looks at it
/// (src/stand.rs [`stand::air_offset`]): never drawn round the eye. Any
/// other view puts it back where lib.rs placed it.
fn place_air(world: &mut World, pose: Option<&CameraPose>, yaw: f32, pitch: f32, aspect: f32) {
    let (parts, mut moved) = {
        let f = world.res::<Field>();
        (f.parts.clone(), f.moved.clone())
    };
    let lifted: Vec<bool> = parts.iter().map(|p| pose.is_some_and(|c| p.air && p.bounds.is_some_and(|(lo, _)| lo[1] > c.eye[1]))).collect();
    let mut b: Option<([f32; 3], [f32; 3])> = None;
    for (p, _) in parts.iter().zip(&lifted).filter(|(_, l)| **l) {
        if let Some((lo, hi)) = p.bounds {
            b = Some(b.map_or((lo, hi), |(a, c)| (std::array::from_fn(|i| a[i].min(lo[i])), std::array::from_fn(|i| c[i].max(hi[i])))));
        }
    }
    let off = match (pose, b) {
        (Some(c), Some((lo, hi))) => stand::air_offset(lo, hi, c.eye, yaw, pitch, c.fov_y_deg, aspect),
        _ => [0.0; 3],
    };
    if let Some(mut s) = world.try_res_mut::<ProcScene>()
        && s.placements.len() == parts.len()
    {
        moved.resize(parts.len(), None);
        for (i, p) in s.placements.iter_mut().enumerate() {
            let home = home_of(&moved, i, p.position);
            let to = if lifted[i] { [home[0] + off[0], home[1] + off[1], home[2] + off[2]] } else { home };
            if p.position != to {
                p.position = to;
            }
            moved[i] = (to != home).then_some((to, home));
        }
    }
    let mut f = world.res_mut::<Field>();
    f.moved = moved;
    f.air_off = off;
    f.lifted = lifted;
}

/// The `evani-field-eye` line (src/stand.rs [`stand::eye_line`]) for the
/// player camera while `on` (the stats are asked for), measured on what is
/// drawn: written to the console again whenever it changes and kept in
/// [`Staging::eye`]; tools/studio/asset-pair-check.mjs reads it.
fn eye_report(world: &mut World, on: bool, pose: Option<&CameraPose>, params: [f32; 5]) {
    let line = match (on, pose) {
        (true, Some(p)) => {
            let f = world.res::<Field>();
            let (parts, lifted, o) = (&f.parts, &f.lifted, f.air_off);
            let air = |i: u32| parts.get(i as usize).is_some_and(|p| p.air);
            let up = |i: u32| lifted.get(i as usize).copied().unwrap_or(false);
            let (x, z) = (p.eye[0], p.eye[2]);
            // Every asset where it is drawn: a lifted volume `o` along.
            let surface = match (f.ground.top(x, z, |i| !up(i)), f.ground.top(x - o[0], z - o[2], up)) {
                (Some(a), Some(b)) => Some(a.max(b + o[1])),
                (a, b) => a.or(b.map(|b| b + o[1])),
            };
            let ground = f.ground.under(x, z, stand::FOOT_M, |i| !air(i));
            let standable = f.ground.any(|i| !air(i));
            let shift = |i: usize| if up(i as u32) { o } else { [0.0; 3] };
            let vols: Vec<([f32; 3], [f32; 3])> = parts
                .iter()
                .enumerate()
                .filter(|(_, p)| p.air)
                .filter_map(|(i, p)| p.bounds.map(|(a, b)| (std::array::from_fn(|k| a[k] + shift(i)[k]), std::array::from_fn(|k| b[k] + shift(i)[k]))))
                .collect();
            stand::eye_line(p.eye, p.target, params, surface, ground, standable, &vols)
        }
        _ => String::new(),
    };
    if world.res::<Field>().eye_sent == line {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    if !line.is_empty() {
        evani_core::web::console_log(false, &line);
    }
    if let Some(mut s) = world.try_res_mut::<Staging>() {
        s.eye = (!line.is_empty()).then(|| line.clone());
    }
    world.res_mut::<Field>().eye_sent = line;
}

/// Stage the open-air staging `kind` (0 none, 1 the neutral grey blocks, 2
/// the skyfield's dark strip): the neutral staging's sky and haze when it
/// starts (the grey studio sweep taken down first, so the sweep's own
/// switch finds nothing to undo), the realism studio's back when it ends
/// (the sweep and the sky recipe then re-stage themselves if wanted); and
/// where this frame's camera stands, for the ground and blocks
/// ([`open_floor`], [`draw_open_air`]). The skyfield changes no light or
/// sky: only the ground.
fn open_air(world: &mut World, kind: u32, pose: Option<&CameraPose>) {
    let at = pose.map(|p| (p.eye, [p.target[0] - p.eye[0], p.target[2] - p.eye[2]])).unwrap_or(([EYE[0], EYE[1], EYE[2]], [TARGET[0] - EYE[0], TARGET[2] - EYE[2]]));
    let (was, swept) = {
        let mut f = world.res_mut::<Field>();
        f.open_at = (kind > 0).then_some(at);
        (f.open, f.sweep)
    };
    if was == Some(kind) {
        return;
    }
    let sub = (kind == 1).then(|| open_subject(world));
    let base = world.res::<Field>().studio_base.clone();
    {
        let mut reg = world.res_mut::<ParamRegistry>();
        let studio = |reg: &mut ParamRegistry, names: &[&str]| {
            let _ = evani_procedural::studio::apply(reg);
            set(reg, "aq.enabled", ParamValue::Bool(false));
            put_back(reg, &base, names);
        };
        if was == Some(1) {
            studio(&mut reg, &ISOLATED_ONLY);
        }
        if let Some(s) = sub {
            if swept == Some(true) {
                studio(&mut reg, &SWEEP_ONLY);
            }
            for name in ["render.clear_color", "render.sky.horizon", "render.sky.ground", "render.fog.color"] {
                set(&mut reg, name, ParamValue::Color(s.horizon));
            }
            set(&mut reg, "render.sky.zenith", ParamValue::Color(s.zenith));
            // Neutral light (the studio's key is warm: its grey ground read
            // brown), from the passed sun's direction as ever.
            set(&mut reg, "render.light.color", ParamValue::Color(ISOLATED_LIGHT));
            set(&mut reg, "render.ambient", ParamValue::Color(ISOLATED_AMBIENT));
            set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(s.haze[0]));
            set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(s.haze[1].max(s.haze[0] + 1.0)));
        }
    }
    let mut f = world.res_mut::<Field>();
    f.open = Some(kind);
    if was == Some(1) || (sub.is_some() && swept == Some(true)) {
        f.sweep = if sub.is_some() { Some(false) } else { None };
        f.sweep_reach = None;
        f.sweep_back = None;
        drop(f);
        if was == Some(1)
            && let Some(mut h) = world.try_res_mut::<Hosts>()
        {
            h.sky_for = None;
        }
    }
}

/// The open-air staging's ground in place of the floor: its centre (under
/// the camera), width and colour; `None` for the floor as it is (no open-air
/// staging, or a skyfield over a sky recipe's own land: [`sky_floor`]).
pub fn open_floor(world: &World) -> Option<([f32; 3], f32, [f32; 4])> {
    let f = world.try_res::<Field>()?;
    let (eye, _) = f.open_at?;
    let colour = match f.open? {
        1 => crate::fogstage::GREY,
        2 if sky_floor(world).is_none() => SKYFIELD_GROUND,
        _ => return None,
    };
    Some(([eye[0], -0.01, eye[2]], OPEN_HALF * 2.0, colour))
}

/// The neutral staging's grey blocks (`stage_set` 1), in front of this
/// frame's camera; nothing otherwise.
pub fn draw_open_air(world: &mut World, material: u32) {
    let Some((eye, fwd)) = world.try_res::<Field>().filter(|f| f.open == Some(1)).and_then(|f| f.open_at) else { return };
    let blocks = open_blocks(open_subject(world).blocks, eye, fwd, material);
    let mut rw = world.res_mut::<RenderWorld>();
    for m in blocks {
        rw.draw_mesh(m);
    }
}

/// `exposure` over the exposure the look, staging or recipe set this frame:
/// a change of theirs (the value isn't the one last written) becomes the new
/// base. At 1 nothing is written.
fn expose(world: &mut World, m: f32) {
    let last = world.res::<Field>().exposure;
    let now = {
        let mut reg = world.res_mut::<ParamRegistry>();
        let Some(id) = reg.id("render.exposure") else { return };
        let Some(ParamValue::F32(cur)) = reg.value(id) else { return };
        let base = match last {
            Some((base, written)) if written == cur => base,
            _ => cur,
        };
        let want = exposed(base, m);
        if want != cur {
            let _ = reg.set(id, ParamValue::F32(want));
        }
        (base, want)
    };
    world.res_mut::<Field>().exposure = Some(now);
}

/// Whether the grey studio sweep stages this frame: `staging` 1 always, 2
/// never, 0 (auto) for the server's object views: the orbit camera
/// (`cam_free` 1) with no landform preset and no test scene. Scenes (the
/// player camera, the overview), landforms and behaviours keep the sky.
pub fn sweep_wanted(staging: u32, cam_mode: u32, preset: u32, scene: u32) -> bool {
    match staging {
        1 => true,
        2 => false,
        _ => cam_mode == 1 && preset == 0 && scene == 0,
    }
}

/// The sweep's floor colour while the grey studio sweep is staged (lib.rs
/// draws its floor in it), else `None`.
pub fn sweep_floor(world: &World) -> Option<[f32; 4]> {
    let k = *world.try_res::<Knobs>()?;
    world.try_res::<Field>().filter(|f| f.sweep == Some(true))?;
    let reg = world.res::<ParamRegistry>();
    let grey = reg.f32(k.floor_grey);
    let c = if grey > 0.0 {
        // The per-object floor: the grey it shows whatever the sun's height.
        let up = reg.id("render.light.direction").and_then(|i| reg.value(i)).map_or(0.64, |v| match v {
            ParamValue::Vec3(d) => d[1] / (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6),
            _ => 0.64,
        });
        studio_colour(grey, reg.f32(k.warmth), floor_gain(up.clamp(-1.0, 1.0).asin()))
    } else {
        reg.vec3(k.floor)
    };
    Some([c[0], c[1], c[2], 1.0])
}

/// The backdrop colour (linear) the sweep draws: the per-object grey
/// (`studio_backdrop` over 0, with its warmth), else the sweep's own.
fn sweep_backdrop(reg: &ParamRegistry, k: Knobs) -> [f32; 3] {
    let grey = reg.f32(k.backdrop);
    if grey > 0.0 { studio_colour(grey, reg.f32(k.warmth), 1.0) } else { SWEEP_BACKDROP }
}

/// Two significant figures: the haze is compiled into the look's shader, so
/// it changes only when the framing really does.
fn sig2(v: f32) -> f32 {
    if v <= 0.0 {
        return 0.0;
    }
    let p = 10f32.powf(v.log10().floor() - 1.0);
    (v / p).round() * p
}

/// The sweep's reach for a camera `cam_d` from what it frames (radius `r`):
/// the floor fades into the backdrop from just behind the subject (haze
/// near) evenly down the picture to the horizon (`haze_curve` 1: all of it
/// by 30 times as far, where the floor is a sliver under the horizon), and
/// the shadows reach past the subject.
pub fn sweep_reach(cam_d: f32, r: f32) -> (f32, f32, f32) {
    let near = sig2(cam_d + 1.5 * r);
    let far = sig2(near * 30.0);
    let shadow = sig2(2.2 * (cam_d + r));
    (near, far, shadow)
}

/// Switch the staging between the grey studio sweep and the studio sky
/// (the realism studio again, the sweep's own params back to their
/// defaults), and keep the sweep's haze and shadow reach on the framing.
fn sweep(world: &mut World, on: bool, scene: u32, pose: Option<&CameraPose>) {
    let (was, reach_was, back_was) = {
        let f = world.res::<Field>();
        (f.sweep, f.sweep_reach, f.sweep_back)
    };
    let reach = if on {
        let (c, r, _, _) = framing(world, scene);
        let r = r.max(0.05);
        let d = pose.map_or(r * 2.6, |p| ((p.eye[0] - c[0]).powi(2) + (p.eye[1] - c[1]).powi(2) + (p.eye[2] - c[2]).powi(2)).sqrt());
        Some(sweep_reach(d, r))
    } else {
        None
    };
    let back = match world.try_res::<Knobs>() {
        Some(k) if on => Some(sweep_backdrop(&world.res::<ParamRegistry>(), *k)),
        _ => None,
    };
    if was == Some(on) && reach == reach_was && back == back_was {
        return;
    }
    let taken_down = was == Some(true) && !on;
    {
        let base = world.res::<Field>().studio_base.clone();
        let mut reg = world.res_mut::<ParamRegistry>();
        if was != Some(on) {
            if on {
                for (name, v) in SWEEP {
                    set(&mut reg, name, v);
                }
            } else if was.is_some() {
                let _ = evani_procedural::studio::apply(&mut reg);
                set(&mut reg, "aq.enabled", ParamValue::Bool(false));
                put_back(&mut reg, &base, &SWEEP_ONLY);
            }
        }
        if let Some((near, far, shadow)) = reach {
            set(&mut reg, "look.stylizedpbr.haze_near", ParamValue::F32(near));
            set(&mut reg, "look.stylizedpbr.haze_far", ParamValue::F32(far));
            set(&mut reg, "fx.shadows.distance", ParamValue::F32(shadow));
        }
        // The backdrop (the clear colour the floor's haze fades to, and the
        // studio sky drawn in it), per object when its studio says so.
        if let Some(c) = back {
            for name in ["render.sky.zenith", "render.sky.horizon", "render.sky.ground", "render.clear_color"] {
                set(&mut reg, name, ParamValue::Color(c));
            }
        }
    }
    let mut f = world.res_mut::<Field>();
    f.sweep = Some(on);
    f.sweep_reach = reach;
    f.sweep_back = back;
    drop(f);
    // The studio is back: a sky recipe lights it again ([`module_sky`]).
    if taken_down && let Some(mut h) = world.try_res_mut::<Hosts>() {
        h.sky_for = None;
    }
}

/// The far plane a pose needs to see all of what it frames: from the eye to
/// the far side of the asset's bounds, never nearer than the engine's own
/// 1 km (an object's pictures stay as they were) and at most its 100 km.
/// Mountains r12 (2026-11-08): a 5.2 km massif with 26 km of land round it
/// was framed from about 30 km away and cut off at 1 km, so the server's
/// reference view showed almost nothing of it.
pub fn far_for(eye: [f32; 3], centre: [f32; 3], radius: f32) -> f32 {
    let d = ((eye[0] - centre[0]).powi(2) + (eye[1] - centre[1]).powi(2) + (eye[2] - centre[2]).powi(2)).sqrt();
    ((d + radius) * 1.1 + 10.0).clamp(1000.0, 100_000.0)
}

/// Sets `render.camera.far` (the render app's `camera-range`) for this
/// frame's free camera; the field's own camera keeps the engine's planes
/// (out to [`OPEN_FAR`] under an open-air staging, whose ground runs to the
/// horizon).
fn reach(world: &mut World, scene: u32, pose: Option<&CameraPose>, open: u32) {
    let (c, r, _, _) = framing(world, scene);
    // A volume moved out in front of the player (`place_air`) is reached too.
    let o = world.res::<Field>().air_off;
    let far = pose.map_or(1000.0, |p| far_for(p.eye, c, r).max(far_for(p.eye, [c[0] + o[0], c[1] + o[1], c[2] + o[2]], r)));
    // The open-air staging's ground runs to the horizon.
    let far = if open > 0 { far.max(OPEN_FAR) } else { far };
    let mut reg = world.res_mut::<ParamRegistry>();
    let Some(id) = reg.id("render.camera.far") else { return };
    if !matches!(reg.value(id), Some(ParamValue::F32(v)) if (v - far).abs() <= far * 0.01) {
        set(&mut reg, "render.camera.far", ParamValue::F32(far));
    }
}

type Free = (u32, f32, f32, f32, f32, f32, f32, f32, f32);

/// The orbit's target `aim` bounds radii above the centre `t` (the radius
/// back from the framing distance `d0` the lens gave it).
fn aimed(t: [f32; 3], d0: f32, lens: f32, aim: f32) -> [f32; 3] {
    let r = d0 / 1.1 * (lens * 0.5).to_radians().sin();
    [t[0], t[1] + aim * r, t[2]]
}

/// The free camera's pose for this frame, or `None` for the field's own.
fn free_camera(world: &World, scene: u32, aspect: f32, (m, yaw, pitch, dist, stand, eye_m, fov_h, lens, aim): Free) -> Option<CameraPose> {
    match m {
        0 => scene_camera(world, scene, aspect),
        1 => {
            let bounds = world.res::<Field>().bounds;
            let (t, d0) = match bounds {
                Some((lo, hi)) => {
                    let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
                    let h = [(hi[0] - lo[0]) * 0.5, (hi[1] - lo[1]) * 0.5, (hi[2] - lo[2]) * 0.5];
                    let r = (h[0] * h[0] + h[1] * h[1] + h[2] * h[2]).sqrt().max(0.05);
                    (c, r / (lens * 0.5).to_radians().sin() * 1.1)
                }
                None => {
                    let d = [EYE[0] - TARGET[0], EYE[1] - TARGET[1], EYE[2] - TARGET[2]];
                    (TARGET, (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt())
                }
            };
            let (t, d0) = if matches!(scene, 1 | 2) {
                let (c, r, _, _) = framing(world, scene);
                (c, r / (lens * 0.5).to_radians().sin() * 1.1)
            } else {
                (t, d0)
            };
            let t = if matches!(scene, 1 | 2) { t } else { aimed(t, d0, lens, aim) };
            Some(orbit(t, d0 * dist.max(0.05), yaw, pitch, lens))
        }
        2 => {
            let (c, _, rh, _) = framing(world, scene);
            let y = yaw.to_radians();
            let (px, pz) = (c[0] + stand * rh * y.sin(), c[2] + stand * rh * y.cos());
            let ((px, pz), g) = match scene {
                1 => ((px, pz), 0.0),
                2 => ((px, pz), if pz.abs() > 2.0 { 0.25 } else { 0.0 }),
                // On the asset's own surface (its edge for stand 1), the eye
                // over the highest drawn surface there; a sky item is never
                // ground (src/stand.rs).
                _ => {
                    let f = world.res::<Field>();
                    let parts = &f.parts;
                    let ([x, z], g) = stand::stand_on(&f.ground, |i| parts.get(i as usize).is_some_and(|p| !p.air), c, rh, yaw, stand);
                    ((x, z), g)
                }
            };
            let p = pitch.to_radians();
            let eye = [px, g + eye_m, pz];
            let dir = [-y.sin() * p.cos(), p.sin(), -y.cos() * p.cos()];
            Some(CameraPose { eye, target: [eye[0] + dir[0], eye[1] + dir[1], eye[2] + dir[2]], up: [0.0, 1.0, 0.0], fov_y_deg: fov_y(fov_h, aspect) })
        }
        _ => {
            let (c, r, _, _) = framing(world, scene);
            let fy = fov_y(fov_h, aspect);
            let d0 = r.max(0.05) / (fy.min(fov_h) * 0.5).to_radians().sin() * 1.1;
            Some(orbit(c, d0 * dist.max(0.05), yaw, pitch, fy))
        }
    }
}

/// A test scene's own fixed camera (`cam_free` 0), or the field's.
fn scene_camera(world: &World, scene: u32, aspect: f32) -> Option<CameraPose> {
    let fy = fov_y(FOV_H, aspect);
    match scene {
        // From the meadow's edge at eye height, nearly level.
        1 => Some(CameraPose { eye: [0.0, EYE_M, scenes::MEADOW_HALF + 2.0], target: [0.0, 1.2, 0.0], up: [0.0, 1.0, 0.0], fov_y_deg: fy }),
        // From the bank, looking down over the water to the rock.
        2 => Some(CameraPose { eye: [-1.0, 0.25 + EYE_M, 3.4], target: [0.6, 0.0, -0.4], up: [0.0, 1.0, 0.0], fov_y_deg: fy }),
        // The body from the front three-quarter, the head from the front.
        3 | 4 => {
            let (c, r, _, _) = framing(world, scene);
            (r > 0.0).then(|| orbit(c, r / (FOV * 0.5).to_radians().sin() * 1.1, if scene == 3 { 35.0 } else { 0.0 }, if scene == 3 { 8.0 } else { 0.0 }, FOV))
        }
        _ => None,
    }
}

/// The engine's realism studio, fixed quality (every render compares like
/// with like), and the sun when `sun_free` is on; turning it off puts the
/// studio's sun back.
fn stage(world: &mut World, sun: Option<(f32, f32)>) {
    let (staged, prev, saved) = {
        let f = world.res::<Field>();
        (f.staged, f.sun_set, f.sun_saved)
    };
    if staged && prev == sun {
        return;
    }
    let mut base = None;
    let keep = {
        let mut reg = world.res_mut::<ParamRegistry>();
        if !staged {
            let _ = evani_procedural::studio::apply(&mut reg);
            set(&mut reg, "aq.enabled", ParamValue::Bool(false));
            // The studio as staged (the look's sky and haze under the
            // realism studio): what every staging's take-down puts back.
            base = Some(studio_base(&reg));
        }
        let id = reg.id("render.light.direction");
        match sun {
            Some((yaw, pitch)) => {
                let keep = if prev.is_none() { id.and_then(|i| reg.value(i)) } else { saved };
                let (el, az) = (pitch.to_radians(), yaw.to_radians());
                set(&mut reg, "render.light.direction", ParamValue::Vec3([el.cos() * az.sin(), el.sin(), el.cos() * az.cos()]));
                keep
            }
            None => {
                if let (Some(i), Some(v)) = (id, saved) {
                    let _ = reg.set(i, v);
                }
                None
            }
        }
    };
    let mut f = world.res_mut::<Field>();
    f.staged = true;
    f.sun_set = sun;
    f.sun_saved = keep;
    if let Some(b) = base {
        f.studio_base = b;
    }
}

/// The placed assets' bounds and mesh sizes, generated once per placement
/// set. An empty set (the mask pass) keeps the last bounds, so the camera
/// doesn't move between a view and its mask. A volume [`place_air`] moved
/// counts where lib.rs placed it (its home), so moving it never re-measures.
fn measure(world: &mut World) {
    let moved = world.res::<Field>().moved.clone();
    let places: Vec<(String, [f32; 3], f32)> = match world.try_res::<ProcScene>() {
        Some(s) => s.placements.iter().enumerate().map(|(i, p)| (p.feature.clone(), home_of(&moved, i, p.position), p.scale)).collect(),
        None => return,
    };
    if places.is_empty() {
        return;
    }
    let key = places.iter().map(|(f, p, s)| format!("{f}@{:?}x{s}", p)).collect::<Vec<_>>().join(";");
    if world.res::<Field>().key == key {
        return;
    }
    let style = world.try_res::<ProcScene>().map(|s| s.style.clone()).unwrap_or_default();
    let (mut bounds, mut tri, mut ver) = (None::<([f32; 3], [f32; 3])>, 0u64, 0u64);
    let (mut ground, mut owner, mut parts) = (Vec::new(), Vec::new(), Vec::new());
    let (mut shapes, mut copies) = (Vec::new(), Vec::new());
    if let Some(lib) = world.try_res::<Registry>() {
        let reg = world.res::<ParamRegistry>();
        // Each block is generated once however many copies of it are placed
        // (its mesh doesn't depend on where it stands), and a block with
        // several copies, each at a positive scale, is one shared shape of
        // ground its copies point at (stand.rs `Ground::with_copies`).
        // 2026-12-08: the flown rivers generated each of their 4,100 copies
        // again (minutes of a frame; the mountains never got ready) and
        // copied every upward face of every oak into 2.4 GB of ground, past
        // a web page's memory ("capacity overflow"). A block placed once is
        // measured exactly as before.
        let mut generated: std::collections::HashMap<&str, Option<_>> = std::collections::HashMap::new();
        // Per block: its copies' count and whether every one is at a
        // positive scale; then its shape (u32::MAX until made).
        let mut count: std::collections::HashMap<&str, (usize, bool)> = std::collections::HashMap::new();
        for (feature, _, scale) in &places {
            let e = count.entry(feature.as_str()).or_insert((0, true));
            e.0 += 1;
            e.1 &= scale.is_finite() && *scale > 0.0;
        }
        let mut shared: std::collections::HashMap<&str, u32> = count.into_iter().filter(|(_, (n, ok))| *n > 1 && *ok).map(|(f, _)| (f, u32::MAX)).collect();
        for (k, (feature, pos, scale)) in places.iter().enumerate() {
            // A sky item is in the air: never ground (nobody stands on a cloud).
            let air = lib.assets().find(|a| a.info().feature() == *feature).map_or(feature.starts_with("sky-"), |a| a.info().category == "sky");
            let Some(g) = generated.entry(feature.as_str()).or_insert_with(|| lib.generate(&reg, feature, &style)).as_ref() else {
                parts.push(Part { air, bounds: None });
                continue;
            };
            tri += u64::from(g.output.triangles());
            ver += g.output.meshes().iter().map(|m| m.vertices.len() as u64).sum::<u64>();
            let own = g.output.bounds().map(|(lo, hi)| (std::array::from_fn(|i| lo[i] * scale + pos[i]), std::array::from_fn(|i| hi[i] * scale + pos[i])));
            parts.push(Part { air, bounds: own });
            if let Some((lo, hi)) = own {
                bounds = Some(match bounds {
                    Some((a, b)) => (std::array::from_fn(|i| f32::min(a[i], lo[i])), std::array::from_fn(|i| f32::max(b[i], hi[i]))),
                    None => (lo, hi),
                });
            }
            if let Some(shape) = shared.get_mut(feature.as_str()) {
                if *shape == u32::MAX {
                    let mut up = Vec::new();
                    for m in g.output.meshes() {
                        let at = |i: u32| m.vertices.get(i as usize).map(|v| [v[0], v[1], v[2]]);
                        for t in m.indices.as_chunks::<3>().0 {
                            let (Some(a), Some(b), Some(c)) = (at(t[0]), at(t[1]), at(t[2])) else { continue };
                            if stand::faces_up(&[a, b, c]) {
                                up.push([a, b, c]);
                            }
                        }
                    }
                    *shape = shapes.len() as u32;
                    shapes.push(up);
                }
                copies.push(stand::Placed { shape: *shape, at: *pos, scale: *scale, part: k as u32 });
                continue;
            }
            for m in g.output.meshes() {
                let at = |i: u32| m.vertices.get(i as usize).map(|v| [v[0] * scale + pos[0], v[1] * scale + pos[1], v[2] * scale + pos[2]]);
                for t in m.indices.as_chunks::<3>().0 {
                    let (Some(a), Some(b), Some(c)) = (at(t[0]), at(t[1]), at(t[2])) else { continue };
                    if stand::faces_up(&[a, b, c]) {
                        ground.push([a, b, c]);
                        owner.push(k as u32);
                    }
                }
            }
        }
    }
    let mut f = world.res_mut::<Field>();
    f.key = key;
    f.bounds = bounds;
    f.ground = if copies.is_empty() { Ground::new(ground, owner) } else { Ground::with_copies(ground, owner, shapes, &copies) };
    f.parts = parts;
    f.triangles = tri;
    f.vertices = ver;
    f.assets = places.len();
    f.stats_sent = false;
}

/// The field's measured ground: the upward triangles it keeps in memory and
/// the ones it stands on (every copy of a shared block counted), stand.rs
/// [`Ground::held`] and [`Ground::len`].
#[cfg(test)]
pub fn ground_size(world: &World) -> (usize, usize) {
    let f = world.res::<Field>();
    (f.ground.held(), f.ground.len())
}

/// One console line with the stats while `stats` is on (again after a new
/// placement set or after it was turned off and on).
fn report(world: &mut World, stats: bool) {
    // A module-drawn asset (the sky dome, the discs) places no CPU mesh: its
    // build still reports, with the modules that draw it, so the shoot's
    // stats step finds its line (2026-11-14: it waited 30 s for none).
    let hosts: Vec<&'static str> = world.try_res::<Hosts>().map(|h| h.installed.hosts.clone()).unwrap_or_default();
    let refused = world.try_res::<Hosts>().and_then(|h| evani_procedural_lib::hosts::undrawable_reason(&h.installed.missing));
    let (listed, picked) = if stats { (items(world), only(world)) } else { (Vec::new(), 0) };
    let mut f = world.res_mut::<Field>();
    if !stats {
        f.stats_sent = false;
        return;
    }
    if f.stats_sent || (f.key.is_empty() && hosts.is_empty() && refused.is_none()) {
        return;
    }
    f.stats_sent = true;
    let line = with_items(stats_line(&f, &hosts, refused.as_deref()), &listed, picked);
    #[cfg(target_arch = "wasm32")]
    evani_core::web::console_log(false, &line);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = line;
}

/// The `evani-field-stats` console line: the placed meshes' stats, plus
/// `hosts` (the engine modules that draw the asset) when there are any and
/// `refused` (why a module-drawn asset can't be drawn) when there is one; a
/// CPU-only build's line is unchanged.
fn stats_line(f: &Field, hosts: &[&str], refused: Option<&str>) -> String {
    let (lo, hi) = f.bounds.unwrap_or(([0.0; 3], [0.0; 3]));
    let hosts = if hosts.is_empty() {
        String::new()
    } else {
        format!(",\"hosts\":[{}]", hosts.iter().map(|h| format!("\"{h}\"")).collect::<Vec<_>>().join(","))
    };
    let refused = refused.map_or(String::new(), |r| format!(",\"refused\":\"{}\"", r.replace(['"', '\\'], "'")));
    format!(
        "evani-field-stats {{\"triangles\":{},\"vertices\":{},\"assets\":{},\"bbox_min\":[{},{},{}],\"bbox_max\":[{},{},{}]{hosts}{refused}}}",
        f.triangles, f.vertices, f.assets, lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]
    )
}

/// The stats line of a many-asset build with its list (`only` counts in it)
/// and the one shown: `,"items":[...],"only":k` before its closing brace. A
/// one-asset build's line (the server's) is left as it is.
fn with_items(mut line: String, items: &[String], only: usize) -> String {
    if items.len() <= 1 || !line.ends_with('}') {
        return line;
    }
    let list = items.iter().map(|f| format!("\"{}\"", f.replace(['"', '\\'], ""))).collect::<Vec<_>>().join(",");
    line.pop();
    line.push_str(&format!(",\"items\":[{list}],\"only\":{only}}}"));
    line
}

#[cfg(test)]
mod stats_tests {
    use super::*;

    /// A CPU build's line is what it was; a module-drawn build's names its
    /// hosts and stays valid JSON.
    #[test]
    fn the_stats_line_names_the_modules() {
        let f = Field { triangles: 12, vertices: 8, assets: 1, ..Field::default() };
        assert_eq!(stats_line(&f, &[], None), "evani-field-stats {\"triangles\":12,\"vertices\":8,\"assets\":1,\"bbox_min\":[0,0,0],\"bbox_max\":[0,0,0]}");
        let sky = stats_line(&Field::default(), &["sky"], None);
        assert!(sky.ends_with(",\"hosts\":[\"sky\"]}"), "{sky}");
        assert!(sky.starts_with("evani-field-stats {\"triangles\":0,"), "{sky}");
        // An asset the app can't draw says why, quotes made safe.
        let no = stats_line(&Field::default(), &[], Some("grass \"x\" can't"));
        assert!(no.ends_with(",\"refused\":\"grass 'x' can't\"}"), "{no}");
        assert_eq!(refused_line("a \"b\""), "evani-field-refused {\"reason\":\"a 'b'\"}");
    }

    /// `only` (2026-11-15): 0 places every asset; k the k-th alone (the last
    /// past the end); a one-asset build (the server's) is the same for any k,
    /// and its stats line has no list.
    #[test]
    fn the_style_knob_names_a_style_and_zero_is_realism() {
        assert_eq!(style_id(0.0), evani_procedural::REALISM);
        assert_eq!(style_id(10.0), "WK10");
        assert_eq!(style_id(8.2), "WK08");
        assert_eq!(style_id(31.0), evani_procedural::REALISM);
        assert_eq!(style_id(f32::NAN), evani_procedural::REALISM);
    }

    #[test]
    fn only_picks_one_asset_and_a_one_asset_build_is_unchanged() {
        let three = || vec!["a".to_string(), "b".to_string(), "c".to_string()];
        assert_eq!(pick(three(), 0), three());
        assert_eq!(pick(three(), 2), vec!["b".to_string()]);
        assert_eq!(pick(three(), 9), vec!["c".to_string()]);
        assert_eq!(pick(vec!["x".to_string()], 3), vec!["x".to_string()]);
        assert_eq!((pick_index(0.0), pick_index(0.4), pick_index(1.0), pick_index(2.6), pick_index(f32::NAN), pick_index(-3.0)), (0, 0, 1, 3, 0, 0));
        let one = stats_line(&Field { assets: 1, ..Field::default() }, &[], None);
        assert_eq!(with_items(one.clone(), &["x".to_string()], 0), one);
        let many = with_items(stats_line(&Field::default(), &[], None), &three(), 2);
        assert!(many.ends_with(",\"items\":[\"a\",\"b\",\"c\"],\"only\":2}"), "{many}");
        assert!(many.starts_with("evani-field-stats {\"triangles\":0,"), "{many}");
    }

    /// The tree line stands all round inside the floor, low over the
    /// skyline (under 2.5 degrees from the eye), the same every time, with gaps.
    #[test]
    fn the_tree_line_rings_the_field_low_and_broken() {
        let t = tree_line(7);
        assert_eq!(t.len(), tree_line(7).len());
        assert!(t.len() > 300, "{}", t.len());
        let mut quarters = [0u32; 4];
        let mut over = vec![];
        for m in &t {
            let d = (m.position[0] * m.position[0] + m.position[2] * m.position[2]).sqrt();
            assert!((150.0..200.0).contains(&d), "{d}");
            let top = m.position[1] + m.scale[1] * 0.5;
            assert!(((top - 1.7) / d).atan().to_degrees() < 2.5, "{top} at {d}");
            let a = m.position[0].atan2(m.position[2]).rem_euclid(std::f32::consts::TAU);
            quarters[(a / std::f32::consts::FRAC_PI_2) as usize % 4] += 1;
            // How far each piece's top shows over the land's skyline.
            over.push(((top - TREE_EYE) / d).atan().to_degrees() - skyline_deg(a));
        }
        assert!(quarters.iter().all(|q| *q > 30), "{quarters:?}");
        // A thin band (8 to 15 rows at the website's 24 rows a degree): the
        // pieces' tops mostly under 0.8 degrees, a few clumps to 1.6.
        over.sort_by(f32::total_cmp);
        let at = |q: f32| over[((over.len() - 1) as f32 * q) as usize];
        assert!((0.15..0.65).contains(&at(0.75)), "75th percentile {}", at(0.75));
        assert!(at(1.0) > 1.1 && at(1.0) < 1.7, "highest {}", at(1.0));
        let tall = over.iter().filter(|o| **o > 1.0).count() as f32 / over.len() as f32;
        assert!(tall > 0.005 && tall < 0.08, "share over a degree {tall}");
    }

    /// The passed sun wins, its height too, over a sky recipe's own (so the
    /// server's light-change view moves the light); the recipe's 1.9 only
    /// when none is passed; neither, the studio's.
    #[test]
    fn a_passed_sun_height_wins_over_the_recipes() {
        assert_eq!(sun_for(Some((180.0, 2.0)), Some(1.9), 135.0), Some((180.0, 2.0)));
        assert_eq!(sun_for(Some((300.0, 35.0)), Some(1.9), 135.0), Some((300.0, 35.0)));
        assert_ne!(sun_for(Some((300.0, 35.0)), Some(1.9), 135.0), sun_for(Some((180.0, 2.0)), Some(1.9), 135.0));
        assert_eq!(sun_for(None, Some(1.9), 135.0), Some((135.0, 1.9)));
        assert_eq!(sun_for(None, None, 135.0), None);
    }

    /// The server's light view of a sky recipe (view 0's sun moved 90 to
    /// 150 degrees round and up to 20 to 50: drawPlan's `light`) lights it
    /// from another sun than view 0 (the discs' reference sun about 2 degrees
    /// up in front of the player), for every recipe: the passed sun wins.
    #[test]
    fn the_light_view_moves_a_sky_recipes_sun() {
        for recipe in [Some(1.9), None] {
            let view0 = sun_for(Some((180.0, 2.0)), recipe, 135.0);
            for (dy, p) in [(90.0, 20.0), (120.0, 35.0), (150.0, 50.0)] {
                let light = sun_for(Some((180.0 + dy, p)), recipe, 135.0);
                assert_ne!(light, view0);
                assert_eq!(light, Some((180.0 + dy, p)));
            }
        }
    }

    /// The crowns are flattened: every lens at least 1.6 times as wide as tall.
    #[test]
    fn the_crowns_are_wide_and_flat() {
        for m in tree_line(7).iter().filter(|m| m.mesh == MeshId::LOW_SPHERE) {
            assert!(m.scale[0] >= m.scale[1] * 1.59, "{:?}", m.scale);
        }
    }

    /// The land's patches lie flat a hair over the floor, darker than it.
    #[test]
    fn the_land_patches_lie_low_and_darker() {
        let p = land_patches(7, [0.1, 0.08, 0.06]);
        assert_eq!(p.len(), 48);
        for m in &p {
            assert!((0.015..0.06).contains(&m.position[1]), "{:?}", m.position);
            assert!(m.color[0] < 0.1 && m.color[0] > 0.05, "{:?}", m.color);
            let d = (m.position[0] * m.position[0] + m.position[2] * m.position[2]).sqrt();
            assert!(d < 151.0, "{d}");
        }
    }
}

// ------------------------------------------------------------ test scenes

/// The first CPU asset this build carries (the one the render app lists).
fn subject(lib: &Registry) -> Option<&dyn evani_procedural::ProcAsset> {
    lib.assets().find(|a| a.info().path == Path::Cpu)
}

/// The params pose `pose` of `scene` sets on asset `a`: its own `pose`
/// param when it has one, else the scene's table; clamped to each range.
fn pose_values(a: &dyn evani_procedural::ProcAsset, scene: u32, pose: u32) -> Vec<(&'static str, f32)> {
    let specs = Registry::specs(a);
    let range = |name: &str| {
        specs.iter().find(|s| s.name == name).and_then(|s| match s.kind {
            SpecKind::Num { min, max, .. } => Some((s.name, min, max)),
            _ => None,
        })
    };
    if let Some((n, lo, hi)) = range("pose") {
        return vec![(n, (pose as f32).clamp(lo, hi))];
    }
    let table: &[(&str, [f32; 4])] = if scene == 3 { &scenes::POSE_TABLE } else { &scenes::EXPRESSION_TABLE };
    table.iter().filter_map(|(name, v)| range(name).map(|(n, lo, hi)| (n, v[pose.min(3) as usize].clamp(lo, hi)))).collect()
}

/// The scene's sim step: `time_s` while `time_free`, else the sim clock.
fn step_now(world: &World, k: Knobs) -> u64 {
    let r = world.res::<ParamRegistry>();
    let t = if r.f32(k.time_free) >= 0.5 { f64::from(r.f32(k.time_s)) } else { world.try_res::<evani_core::time::Time>().map_or(0.0, |t| t.sim_seconds) };
    (t.max(0.0) / f64::from(scenes::DT)).round() as u64
}

/// The asset's wind (scene 1) as a closure, or none.
type WindBox = Box<scenes::WindField<'static>>;
type FlowBox = Box<scenes::FlowField<'static>>;

fn wind_of(lib: &Registry, reg: &ParamRegistry) -> WindBox {
    let b = lib.behaviours();
    for f in b.wind_features() {
        if let (Some(w), Some((v, seed)), true) = (b.wind(f), lib.values(reg, f), lib.is_on(reg, f)) {
            return Box::new(move |p, t| w(&v, seed, p, t));
        }
    }
    Box::new(|_, _| [0.0; 3])
}

fn flow_of(lib: &Registry, reg: &ParamRegistry) -> FlowBox {
    let b = lib.behaviours();
    for f in b.flow_features() {
        if let (Some(w), Some((v, seed)), true) = (b.flow(f), lib.values(reg, f), lib.is_on(reg, f)) {
            return Box::new(move |c, p, t| w(&v, seed, c, p, t));
        }
    }
    Box::new(|_, _, _| [0.0; 2])
}

/// The asset's meshes (local, its own parts) at poses 0..3 of `scene`.
fn posed_meshes(lib: &Registry, reg: &ParamRegistry, scene: u32) -> Vec<scenes::MeshSet> {
    let Some(a) = subject(lib) else { return Vec::new() };
    let f = a.info().feature();
    let Some((base, seed)) = lib.values(reg, &f) else { return Vec::new() };
    (0..4)
        .map(|p| {
            let mut v: Values = base.clone();
            for (n, x) in pose_values(a, scene, p) {
                v.set(n, Value::F32(x));
            }
            a.generate(&v, seed, evani_procedural::REALISM).meshes().iter().map(|m| (m.vertices.clone(), m.indices.clone())).collect()
        })
        .collect()
}

/// Pose the asset (scenes 3 and 4), put its params back after, and write
/// the measure line once while `measure` is on.
fn test_scene(world: &mut World, k: Knobs, scene: u32) {
    let (pose, on) = {
        let r = world.res::<ParamRegistry>();
        (r.f32(k.pose).round().clamp(0.0, 3.0) as u32, r.f32(k.measure) >= 0.5)
    };
    // The pose's params, written only when they differ (each write would
    // regenerate the asset).
    let want: Vec<(String, f32)> = match (scene, world.try_res::<Registry>()) {
        (3 | 4, Some(lib)) => subject(&lib).map(|a| {
            let p = a.info().prefix();
            pose_values(a, scene, pose).into_iter().map(|(n, x)| (format!("{p}.{n}"), x)).collect()
        }).unwrap_or_default(),
        _ => Vec::new(),
    };
    {
        let mut st = world.res_mut::<Staging>();
        let mut reg = world.res_mut::<ParamRegistry>();
        // Put back what this pose no longer sets.
        let saved = std::mem::take(&mut st.saved);
        for (n, v) in saved {
            if want.iter().any(|(w, _)| *w == n) {
                st.saved.push((n, v));
            } else if let Some(id) = reg.id(&n) {
                let _ = reg.set(id, v);
            }
        }
        for (n, x) in &want {
            let Some(id) = reg.id(n) else { continue };
            let cur = reg.value(id);
            if !st.saved.iter().any(|(s, _)| s == n)
                && let Some(c) = cur
            {
                st.saved.push((n.clone(), c));
            }
            if !matches!(cur, Some(ParamValue::F32(c)) if (c - x).abs() < 1e-6) {
                let _ = reg.set(id, ParamValue::F32(*x));
            }
        }
    }
    // The measure line.
    let sent = world.res::<Staging>().sent;
    if !on {
        world.res_mut::<Staging>().sent = None;
        return;
    }
    if sent == Some(scene) {
        return;
    }
    let m = {
        let Some(lib) = world.try_res::<Registry>() else { return };
        let reg = world.res::<ParamRegistry>();
        match scene {
            1 => scenes::wind_measures(&*wind_of(&lib, &reg)),
            2 => scenes::current_measures(&*flow_of(&lib, &reg)),
            3 => scenes::pose_measures(&posed_meshes(&lib, &reg, 3)),
            4 => scenes::expression_measures(&posed_meshes(&lib, &reg, 4)),
            _ => Vec::new(),
        }
    };
    let line = scenes::measure_line(&m);
    #[cfg(target_arch = "wasm32")]
    evani_core::web::console_log(false, &line);
    let mut st = world.res_mut::<Staging>();
    st.sent = Some(scene);
    st.line = Some(line);
}

fn inst(mesh: MeshId, pos: [f32; 3], scale: [f32; 3], rot: [f32; 4], mat: u32, rgb: [f32; 3]) -> MeshInstance {
    let mut m = MeshInstance::new(mesh, pos);
    m.scale = scale;
    m.rotation = rot;
    m.material = mat;
    m.color = [rgb[0], rgb[1], rgb[2], 1.0];
    m
}

/// A piece of height `h` standing at `base`, leaning by `d` (its top's
/// offset): its centre and rotation.
fn lean(base: [f32; 3], h: f32, d: [f32; 2]) -> ([f32; 3], [f32; 4]) {
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
    if l < 1e-6 {
        return ([base[0], base[1] + h * 0.5, base[2]], [0.0, 0.0, 0.0, 1.0]);
    }
    let th = (l / h).atan();
    let (s, c) = th.sin_cos();
    let q = evani_render::math::quat_axis_angle([d[1] / l, 0.0, -d[0] / l], th);
    ([base[0] + d[0] / l * s * h * 0.5, base[1] + c * h * 0.5, base[2] + d[1] / l * s * h * 0.5], q)
}

/// A small seeded number in [0, 1) (the scene's own, no rand).
fn hash01(i: u32, k: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9e37_79b9) ^ k.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

/// The wind meadow's and the stream's proxies at the scene's step (made
/// once per step and param revision, then drawn every frame).
pub fn draw_scene(world: &mut World) {
    let Some(k) = world.try_res::<Knobs>().map(|k| *k) else { return };
    let scene = scene_of(world);
    if !matches!(scene, 1 | 2) {
        return;
    }
    let n = step_now(world, k);
    let rev = world.res::<ParamRegistry>().revision();
    let fresh = world.res::<Staging>().drawn == Some((scene, n, rev));
    if !fresh {
        let mat = RenderWorld::material(&world.res::<LookData>(), "stone");
        let out = {
            let Some(lib) = world.try_res::<Registry>() else { return };
            let reg = world.res::<ParamRegistry>();
            if scene == 1 { meadow(&*wind_of(&lib, &reg), n, mat) } else { stream(&*flow_of(&lib, &reg), n, mat) }
        };
        let mut st = world.res_mut::<Staging>();
        st.instances = out;
        st.drawn = Some((scene, n, rev));
    }
    let list = world.res::<Staging>().instances.clone();
    let mut rw = world.res_mut::<RenderWorld>();
    for m in list {
        rw.draw_mesh(m);
    }
}

const ID: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// The wind-field: the meadow, its grass, two young trees and the flag.
pub fn meadow(wind: &scenes::WindField<'_>, n: u64, mat: u32) -> Vec<MeshInstance> {
    let h = scenes::MEADOW_HALF;
    let mut out = vec![inst(MeshId::PLANE, [0.0, 0.02, 0.0], [2.0 * h + 1.0, 1.0, 2.0 * h + 1.0], ID, mat, [0.32, 0.4, 0.2])];
    // Knee-high grass: 48 x 48 tufts.
    let g = 48u32;
    for i in 0..g * g {
        let (x, z) = ((i % g) as f32 + hash01(i, 1), (i / g) as f32 + hash01(i, 2));
        let p = [-h + 2.0 * h * x / g as f32, -h + 2.0 * h * z / g as f32];
        let ht = scenes::GRASS_H * (0.75 + 0.5 * hash01(i, 3));
        let d = scenes::grass_at(wind, p, n);
        let (c, q) = lean([p[0], 0.02, p[1]], ht, [d[0] * ht / scenes::GRASS_H, d[1] * ht / scenes::GRASS_H]);
        let tint = 0.8 + 0.4 * hash01(i, 4);
        out.push(inst(MeshId::CONE, c, [0.13, ht, 0.13], q, mat, [0.28 * tint, 0.46 * tint, 0.16 * tint]));
    }
    // Two young broadleaf trees: a trunk and a crown of three clumps, all
    // leaning with the crown's sway.
    for p in scenes::TREES {
        let d = scenes::tree_at(wind, p, n);
        let th = scenes::TREE_H;
        let (c, q) = lean([p[0], 0.0, p[1]], th * 0.62, [d[0] * 0.62, d[1] * 0.62]);
        out.push(inst(MeshId::CYLINDER, c, [0.22, th * 0.62, 0.22], q, mat, [0.32, 0.25, 0.18]));
        for (j, (y, r)) in [(0.66f32, 1.25f32), (0.8, 1.05), (0.93, 0.7)].into_iter().enumerate() {
            let s = y * y;
            let jx = 0.25 * (hash01(j as u32, 9) - 0.5);
            out.push(inst(MeshId::LOW_SPHERE, [p[0] + d[0] * s + jx, th * y, p[1] + d[1] * s], [2.0 * r, 1.7 * r, 2.0 * r], ID, mat, [0.22, 0.38, 0.14]));
        }
    }
    // The flag on its pole: six strips along the line, the flap's wave
    // running out to the free edge.
    let fp = scenes::FLAG_POLE;
    out.push(inst(MeshId::CYLINDER, [fp[0], scenes::POLE_H * 0.5, fp[1]], [0.07, scenes::POLE_H, 0.07], ID, mat, [0.75, 0.75, 0.72]));
    let f = scenes::flag_at(wind, n);
    let e = f.extend.max(0.1);
    let (sa, ca) = f.azimuth.sin_cos();
    let q = evani_render::math::quat_axis_angle([0.0, 1.0, 0.0], -f.azimuth);
    let seg = 6;
    for j in 0..seg {
        let u = (j as f32 + 0.5) / seg as f32;
        let lat = 0.12 * e * u * (f.phase - 1.6 * std::f32::consts::PI * (1.0 - u)).sin();
        let r = scenes::FLAG_L * e * u;
        let y = scenes::POLE_H - 0.3 - scenes::FLAG_L * 0.8 * (1.0 - e) * u;
        out.push(inst(MeshId::CUBE, [fp[0] + ca * r - sa * lat, y, fp[1] + sa * r + ca * lat], [scenes::FLAG_L * e / seg as f32 + 0.01, 0.6, 0.02], q, mat, [0.7, 0.12, 0.1]));
    }
    out
}

/// The current-channel: the water, its banks, the rock and the leaves.
pub fn stream(flow: &scenes::FlowField<'_>, n: u64, mat: u32) -> Vec<MeshInstance> {
    let l = scenes::CHANNEL_HALF_LEN;
    let c = scenes::channel();
    let ([rx, rz], r) = scenes::ROCK;
    let mut out = vec![
        inst(MeshId::PLANE, [0.0, 0.0, 0.0], [2.0 * l, 1.0, 2.0 * c.half_width], ID, mat, [0.07, 0.2, 0.22]),
        inst(MeshId::CUBE, [0.0, 0.0, c.half_width + 2.0], [2.0 * l + 0.4, 0.5, 4.0], ID, mat, [0.3, 0.4, 0.18]),
        inst(MeshId::CUBE, [0.0, 0.0, -c.half_width - 2.0], [2.0 * l + 0.4, 0.5, 4.0], ID, mat, [0.3, 0.4, 0.18]),
        inst(MeshId::LOW_SPHERE, [rx, 0.05, rz], [2.1 * r, 1.4 * r, 2.0 * r], ID, mat, [0.42, 0.41, 0.38]),
    ];
    for (i, p) in scenes::leaves_at(flow, n).into_iter().enumerate() {
        let u = flow(&c, [p[0], 0.0, p[1]], n as f32 * scenes::DT);
        let q = evani_render::math::quat_axis_angle([0.0, 1.0, 0.0], -u[1].atan2(u[0]) + 0.6 * hash01(i as u32, 5));
        let tint = 0.8 + 0.4 * hash01(i as u32, 6);
        out.push(inst(MeshId::CUBE, [p[0], 0.015, p[1]], [0.13, 0.012, 0.08], q, mat, [0.75 * tint, 0.42 * tint, 0.12]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_free_camera_at_its_defaults_without_an_asset_is_the_fixed_one() {
        let d = [EYE[0] - TARGET[0], EYE[1] - TARGET[1], EYE[2] - TARGET[2]];
        let pitch = (d[1] / (d[0] * d[0] + d[2] * d[2]).sqrt()).atan().to_degrees();
        assert!((pitch - PITCH0).abs() < 0.01, "{pitch}");
    }

    #[test]
    fn the_far_plane_reaches_past_a_landform_kilometres_across() {
        // An object a metre across keeps the engine's 1 km.
        assert_eq!(super::far_for([0.0, 1.0, 3.0], [0.0, 0.5, 0.0], 0.8), 1000.0);
        // Mountains r12: 26 km of land (radius about 18.4 km) seen from about 32 km away.
        let far = super::far_for([0.0, 22_600.0, 22_600.0], [0.0, 600.0, 0.0], 18_400.0);
        assert!(far > 32_000.0 + 18_400.0 && far <= 100_000.0, "{far}");
        assert_eq!(super::far_for([0.0, 0.0, 900_000.0], [0.0; 3], 1.0), 100_000.0);
    }

    #[test]
    fn objects_get_the_grey_sweep_and_scenes_and_behaviours_keep_the_sky() {
        // Auto: the server's object views (orbit, no preset, no test scene).
        assert!(sweep_wanted(0, 1, 0, 0));
        // Its scene views: the player camera, the overview, the landform panels.
        assert!(!sweep_wanted(0, 2, 0, 0));
        assert!(!sweep_wanted(0, 3, 0, 0));
        assert!(!sweep_wanted(0, 1, 1, 0));
        assert!(!sweep_wanted(0, 1, 2, 0));
        // Behaviour frames (test scenes) and the field's fixed camera.
        for scene in 1..=4 {
            assert!(!sweep_wanted(0, 1, 0, scene));
            assert!(!sweep_wanted(0, 0, 0, scene));
        }
        assert!(!sweep_wanted(0, 0, 0, 0));
        // The switch: 1 always the sweep, 2 always the sky.
        assert!(sweep_wanted(1, 2, 1, 3) && !sweep_wanted(2, 1, 0, 0));
    }

    #[test]
    fn the_sweep_fades_the_floor_behind_the_subject_and_its_shadows_reach_it() {
        for (cam_d, r) in [(0.64, 0.45), (2.6, 1.0), (40.0, 15.0)] {
            let (near, far, shadow) = sweep_reach(cam_d, r);
            assert!(near > cam_d + r, "the fade starts behind the subject: {near} vs {}", cam_d + r);
            assert!(far > near * 1.5, "{far} vs {near}");
            assert!(shadow > cam_d + r, "{shadow}");
        }
        // Rounded to two figures, so a shader rebuild only follows a real change.
        assert_eq!(sweep_reach(0.64, 0.45), sweep_reach(0.641, 0.451));
        assert!((sig2(1.3149) - 1.3).abs() < 1e-5);
        assert_eq!(sig2(0.0), 0.0);
    }

    #[test]
    fn the_sweep_is_neutral_grey() {
        let grey = |c: [f32; 3]| (c[0] - c[1]).abs() < 0.05 && (c[1] - c[2]).abs() < 0.05 && (0.2..0.7).contains(&c[1]);
        assert!(grey(SWEEP_BACKDROP) && grey(SWEEP_FOG));
        assert!(grey([SWEEP_FLOOR[0], SWEEP_FLOOR[1], SWEEP_FLOOR[2]]));
        for name in SWEEP_ONLY {
            assert!(name == "look.stylizedpbr.haze_near" || name == "look.stylizedpbr.haze_far" || name == "fx.shadows.distance" || SWEEP.iter().any(|(n, _)| *n == name), "{name}");
        }
    }

    /// The 8-bit sRGB luminance a linear colour shows as after the sweep's
    /// exposure and the film's black offset (the inverse of studio_colour).
    fn shows(c: [f32; 3], gain: f32) -> f32 {
        let s = |l: f32| {
            let v = (SHOW_GAIN * gain * l - SHOW_OFFSET).max(0.0);
            255.0 * if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
        };
        0.2126 * s(c[0]) + 0.7152 * s(c[1]) + 0.0722 * s(c[2])
    }

    #[test]
    fn a_studio_grey_shows_as_that_grey_with_its_warmth() {
        for grey in [60.0, 112.0, 134.5, 153.5, 170.8, 220.0] {
            let c = studio_colour(grey, 0.0, 1.0);
            assert!((c[0] - c[1]).abs() < 1e-6 && (c[1] - c[2]).abs() < 1e-6, "neutral: {c:?}");
            assert!((shows(c, 1.0) - grey).abs() < 0.6, "{grey}: {}", shows(c, 1.0));
            // The floor's colour under its light gain shows the same grey.
            let g = floor_gain(40f32.to_radians());
            assert!((shows(studio_colour(grey, 0.0, g), g) - grey).abs() < 0.6);
        }
        // Warm: red over blue by about the warmth, the grey kept.
        let w = studio_colour(150.0, 20.0, 1.0);
        assert!(w[0] > w[1] && w[1] > w[2], "{w:?}");
        assert!((shows(w, 1.0) - 150.0).abs() < 1.5, "{}", shows(w, 1.0));
        let cool = studio_colour(150.0, -10.0, 1.0);
        assert!(cool[2] > cool[0]);
    }

    #[test]
    fn the_floor_takes_more_light_the_higher_the_sun() {
        let g = |deg: f32| floor_gain(deg.to_radians());
        assert!(g(20.0) < g(45.0) && g(45.0) < g(75.0));
        // The measured gains (renders of the sweep's floor, 2026-11-11).
        for (deg, want) in [(20.0, 1.136), (45.0, 1.32), (75.0, 1.43)] {
            assert!((g(deg) - want).abs() < 0.03, "{deg}: {} vs {want}", g(deg));
        }
        assert!((g(-10.0) - FLOOR_SKY).abs() < 1e-6, "a sun below the floor adds nothing");
    }

    /// Evani.App's server finds what the render app can draw by its param
    /// words in the build, the packer by the same words in this source at
    /// the engine commit: every word a set-up needs is a literal here.
    #[test]
    fn every_set_up_word_is_literal_in_the_source() {
        let src = include_str!("commons.rs");
        for w in ["staging", "stage_set", "exposure", "studio_backdrop", "cam_aim_y", "cam_lens_deg", "cam_eye_m", "cam_fov_deg", "cam_stand", "cam_free", "sun_free", "sun_yaw_deg", "sun_pitch_deg", "cam_dist_scale", "studio_floor", "studio_warmth"] {
            assert!(src.contains(&format!("knob(kit, \"kit.proc_field.{w}\"")), "{w}");
        }
    }

    /// A strip along x (a boardwalk 16 m long, 1.6 m wide) turns the player to
    /// face along it; a square, a strip along z and a 2.5:1 field don't turn.
    #[test]
    fn the_player_faces_along_a_strip_not_across_it() {
        assert_eq!(along([8.0, 0.3, 0.8]), 90.0);
        assert_eq!(along([6.0, 0.3, 2.0]), 90.0);
        assert_eq!(along([5.0, 2.0, 5.0]), 0.0);
        assert_eq!(along([0.8, 0.3, 8.0]), 0.0);
        assert_eq!(along([5.0, 1.0, 2.0]), 0.0);
        assert_eq!(along([5.0, 1.0, 0.0]), 0.0);
    }

    /// The same set-up always gives the same picture: by default the
    /// drifting effects stand at a fixed moment, whatever the clock (no
    /// shooter has to set anything); a test scene's frames stand at its own
    /// time; only `anim_hold` 0 lets them drift (2026-11-14, the sky dome and
    /// the distance fog, shot twice the same way, differed).
    #[test]
    fn the_drifting_effects_stand_still_by_default() {
        assert_eq!(anim_clock(0.0, 0.0, 1.0, ANIM_TIME_S), Some(f64::from(ANIM_TIME_S)));
        assert_eq!(anim_clock(1.0, 1.5, 1.0, ANIM_TIME_S), Some(1.5), "a test scene's frame");
        assert_eq!(anim_clock(1.0, 2.0, 0.0, ANIM_TIME_S), Some(2.0));
        assert_eq!(anim_clock(0.0, 0.0, 0.0, ANIM_TIME_S), None, "drifting with the clock");
        let src = include_str!("commons.rs");
        assert!(src.contains("knob(kit, \"kit.proc_field.anim_hold\", 1.0,"), "held by default");
        assert!(src.contains("knob(kit, \"kit.proc_field.anim_time_s\", ANIM_TIME_S,"));
        assert!(src.contains("evani_procedural_lib::clock::hold(world, held);"), "held every frame");
    }

    /// `stage_set`: 0, 1 and 2 as sent (rounded, clamped), a test scene
    /// keeps its own staging.
    #[test]
    fn stage_set_picks_the_open_air_staging_and_a_test_scene_keeps_its_own() {
        assert_eq!([0.0, 1.0, 2.0, 0.4, 1.6, 7.0, -1.0, f32::NAN].map(|v| stage_set_for(v, 0)), [0, 1, 2, 0, 2, 2, 0, 0]);
        for scene in 1..=4 {
            assert_eq!(stage_set_for(1.0, scene), 0);
            assert_eq!(stage_set_for(2.0, scene), 0);
        }
    }

    /// `exposure` 1 leaves the look's own exactly; else a multiplier within
    /// Evani.App's 0.25 to 4.
    #[test]
    fn exposure_multiplies_and_one_changes_nothing() {
        for base in [0.62f32, 0.9, 1.0, 0.85] {
            assert_eq!(exposed(base, 1.0).to_bits(), base.to_bits());
            assert!((exposed(base, 2.0) - 2.0 * base).abs() < 1e-6);
            assert!((exposed(base, 0.5) - 0.5 * base).abs() < 1e-6);
            assert!((exposed(base, 10.0) - 4.0 * base).abs() < 1e-6 && (exposed(base, 0.01) - 0.25 * base).abs() < 1e-6);
            assert_eq!(exposed(base, f32::NAN), base);
        }
        assert_eq!(EXPOSURE_RANGE, (0.25, 4.0));
    }

    /// The neutral staging's blocks stand in front of the camera as
    /// src/fogstage.rs lays them out in front of its reference's: looking
    /// down -z from the origin they are exactly its blocks; turned, they turn
    /// with the camera and keep their distances.
    #[test]
    fn the_neutral_blocks_stand_ahead_of_the_camera_as_laid_out() {
        let blocks = crate::fogstage::SUBJECTS[0].blocks;
        let ms = open_blocks(blocks, [0.0, 1.7, 0.0], [0.0, -1.0], 7);
        assert_eq!(ms.len(), blocks.len());
        for (m, b) in ms.iter().zip(blocks) {
            assert!((m.position[0] - b.x).abs() < 1e-4 && (m.position[2] - b.z).abs() < 1e-4, "{:?} vs {b:?}", m.position);
            assert!((m.position[1] - (b.size[1] * 0.5 - 0.01)).abs() < 1e-5 && m.scale == b.size && m.material == 7);
            assert_eq!(m.color, crate::fogstage::GREY);
        }
        // From x = 10 facing -x: a block straight ahead at 8 m is at x = 2.
        let ms = open_blocks(&[crate::fogstage::Block { x: 0.0, z: -8.0, size: [1.0; 3], row: crate::fogstage::Row::Near }], [10.0, 1.7, 0.0], [-3.0, 0.0], 0);
        assert!((ms[0].position[0] - 2.0).abs() < 1e-4 && ms[0].position[2].abs() < 1e-4, "{:?}", ms[0].position);
        // Right of the camera (x +) is -z when it faces -x.
        let ms = open_blocks(&[crate::fogstage::Block { x: 3.0, z: -8.0, size: [1.0; 3], row: crate::fogstage::Row::Near }], [10.0, 1.7, 0.0], [-1.0, 0.0], 0);
        assert!((ms[0].position[2] + 3.0).abs() < 1e-4, "{:?}", ms[0].position);
        // Looking straight down (no horizontal facing): laid out down -z.
        let ms = open_blocks(blocks, [0.0, 1.7, 0.0], [0.0, 0.0], 0);
        assert!((ms[0].position[2] - blocks[0].z).abs() < 1e-4);
        // Every layout's blocks are ahead (the reference's view) and grey.
        for s in crate::fogstage::SUBJECTS {
            assert!(s.blocks.iter().all(|b| b.z < -1.0), "{}", s.asset);
        }
        assert!(SKYFIELD_GROUND[..3].iter().all(|v| *v < 0.1), "the skyfield strip is dark");
    }

    #[test]
    fn the_aim_moves_the_target_up_or_down_by_bounds_radii() {
        // A radius-1 asset framed at 50 degrees: d0 = 1 / sin(25) * 1.1.
        let d0 = 1.0 / 25f32.to_radians().sin() * 1.1;
        assert_eq!(aimed([1.0, 2.0, 3.0], d0, 50.0, 0.0), [1.0, 2.0, 3.0]);
        let up = aimed([1.0, 2.0, 3.0], d0, 50.0, 0.5);
        assert!((up[1] - 2.5).abs() < 1e-5 && up[0] == 1.0 && up[2] == 3.0, "{up:?}");
        let down = aimed([0.0; 3], d0, 50.0, -1.0);
        assert!((down[1] + 1.0).abs() < 1e-5, "{down:?}");
    }
}
