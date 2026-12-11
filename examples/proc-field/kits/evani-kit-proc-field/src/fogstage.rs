//! The volumetric air effects' neutral staging (feature `fogstage`, the
//! Asset Studio distance fog session, column 74, and from 1.5.45 every air
//! effect on staging; docs/ASSET_STUDIO_GUIDE.md "Attribute assets: neutral
//! staging"). An air effect is an attribute, not a thing, so its reference
//! and its renders show it alone on the same plain staging
//! (catalog/procedural/ref_classes.json `assets.<asset>.staged`): flat,
//! featureless mid-grey ground to the horizon and plain matte grey boxes and
//! pillars at near, middle and far distance, from a standing player's eye
//! (1.7 m). Nothing in the frame but the effect changes from near to far, so
//! render and reference compare like for like.
//!
//! `kit.proc_field.fogstage_subject` picks the effect (`SUBJECTS`, the
//! catalogue's `staged.scene_subject`): 0 the distance fog (the default, as
//! before), 1 ground mist, 2 dust storms, 3 cloud layers, 4 volumetric-looking
//! clouds, 5 smoke, 6 steam, 7 dust clouds. Each has its own staging, laid out
//! to line up with its own stored reference picture (blocks solved from the
//! picture's outlines and the camera's tilt from its horizon), its own light
//! and sky, and the library asset placed where its picture shows it. The
//! app's `fogstage` feature builds the fog alone; `airstage` builds all eight
//! (an asset not built is simply not drawn).
//!
//! The distance fog (subject 0) is the procedural library's
//! `sky-distance-fog` alone (placed at the eye; its floor is the ground): a
//! depth-based height fog the library draws itself
//! (evani-procedural-lib's fog.rs, Asset Studio column 77), so the picture is
//! what a game that lists and places the asset gets. The look's own distance
//! haze is off for it (`HAZE_OFF`; `kit.proc_field.fogstage_haze_*` stay
//! live-tunable). Switching to another subject sets those three params to
//! that subject's starting haze and sky (they stay live-tunable). The
//! staging itself (blocks, ground, camera, light) is fixed: never add
//! terrain, grass, trees or textures to it.
//!
//! `kit.proc_field.fogstage_view`: 0 the reference's view, 1 the same
//! staging from 6 m up (how the effect thins with height).
//! `kit.proc_field.fogstage_asset`: 1 the library's effect on the staging
//! (the round's render), 0 the staging alone (a baseline; the fog's: no fog
//! at all).
//! `kit.proc_field.fogstage_style`: the fog's art style's number (24
//! Cinematic Realism, column 77's fog; 8 Voxel, column 86): the library's
//! recipe for that style (`evani_procedural_lib::fog::recipe`), set again
//! whenever it changes (the distance fog only). The Voxel fog has its own
//! staging, solved from its own reference picture ([`VOXEL_FOG`], column 86
//! round 3), and so has the Gothic Hand-Drawn fog (style 16, [`GOTHIC_FOG`],
//! Evani.commons column 180: its middle and far blocks stand corner-on, its
//! ground is a shade darker than its blocks, and its ink lines and corner
//! hatching are the fog recipe's own pen, drawn under the fog); every other
//! subject and style keeps its own.

use evani_core::camera::CameraPose;
// The staging's data above is read by the render app (feature `commons`) in
// every build; the live scene below (its params, its sky game pass, its draw)
// needs the render crate's `game-passes` and the library's distance fog, which
// only the `fogstage` feature turns on. Without this split every community
// scene failed to build (E0432: `evani_render::game_pass` is configured out).
#[cfg(feature = "fogstage")]
use evani_core::ecs::World;
#[cfg(feature = "fogstage")]
use evani_core::params::{F32Param, ParamDef, ParamRegistry, ParamValue, Vec3Param};
#[cfg(feature = "fogstage")]
use evani_core::plugin::{LookData, PluginContext, PluginError};
#[cfg(feature = "fogstage")]
use evani_procedural::ProcScene;
#[cfg(feature = "fogstage")]
use evani_render::game_pass::{self, GamePass, PassBlend, PassParam, Stage};
#[cfg(feature = "fogstage")]
use evani_render::{MeshId, MeshInstance, RenderWorld};

/// The asset the fog scene shows (subject 0).
pub const ASSET: &str = "sky-distance-fog";

/// The staging's one grey (linear), blocks and ground alike.
pub const GREY: [f32; 4] = [0.42, 0.42, 0.43, 1.0];

/// The distance fog's own staging grey (linear): a true mid-grey, as its
/// locked reference has it (column 77 round 4: the near ground about 117 and
/// the near cubes' tops about 122 of 255, their fronts about 79, a touch
/// cool). Under [`GREY`] the same light made them about 145, 149 and 98:
/// the fog had nothing dark to fade.
pub const FOG_GREY: [f32; 4] = [0.268, 0.268, 0.285, 1.0];

/// The colour behind the fog's staging (linear): a pale grey-white. The
/// library's fog covers the whole sky in its own colour, so this shows only
/// with the asset off.
pub const FOG: [f32; 3] = [0.80, 0.81, 0.83];

/// The look's distance haze switched off (it starts and ends beyond anything
/// the staging draws): the fog's picture is the library asset alone.
pub const HAZE_OFF: [f32; 2] = [20000.0, 120000.0];

/// The reference's camera: eye height (m) and the vertical field of view of
/// a 60 degree horizontal one at its 1672 x 941 aspect (36.0 degrees).
pub const EYE: f32 = 1.7;
pub const FOV_Y: f32 = 36.0;
/// The fog reference camera's tilt down (degrees): level. The locked
/// reference (e64908f3, 1651 x 953) puts the horizon on its middle row: the
/// near cubes' top faces (front edge 614 px, back edge 600.5 px, foot 761.5
/// px) meet a 60 degree view only with the horizon at 478 px, 1.5 px under
/// the centre, and the far pillars' tops close in on that row.
pub const PITCH_DEG: f32 = 0.0;
/// The fog's own picture: the locked reference's size (ref_classes.json
/// `ref_sizes`), and the vertical field of view of 60 degrees across at it.
pub const FOG_SIZE: [u32; 2] = [1651, 953];
pub const FOG_FOV_Y: f32 = 36.86;

/// One block of the staging: its centre on the ground (x, z; the camera
/// looks down -z), its size (x, y, z) and which row it belongs to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Block {
    pub x: f32,
    pub z: f32,
    pub size: [f32; 3],
    pub row: Row,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Row {
    Near,
    Middle,
    Far,
}

const fn b(x: f32, z: f32, size: [f32; 3], row: Row) -> Block {
    Block { x, z, size, row }
}

/// The fog's staging. The reference prompt (ref_classes.json `staged.show`) asks for a near pair of 1 m cubes
/// about 6 m away, left and right of centre; a middle group of a 2 m block
/// and a 4 m pillar about 30 m away; a far line of 6 m pillars from 80 m out
/// to 300 m. Laid out as the locked reference drew them (below).
pub fn blocks() -> Vec<Block> {
    FOG_BLOCKS.to_vec()
}

// Solved from the locked reference's own outlines (Evani.commons' distance
// fog, SHA-256 e64908f3..., 1651 x 953, generated-images/2026-11-11_1147_...;
// column 77 round 4: until then the staging was solved from an earlier
// picture, 2026-11-11_0708, with another layout), through the level camera
// at 1.7 m and 60 degrees across: each near and middle block from its ground
// line, left, right and top edges, each far pillar (6 m tall, as the wording)
// from its top and outline, its foot being lost in the ground fog. Near
// cubes 0.95 m wide and 0.88 m high, their fronts 8.5 m out; a 1.65 m block
// and a 0.8 m by 2.6 m pillar 31 m out; far pillars stepping back from 61 m
// on the left to 252 m on the right. Two of the picture's faint far pillars
// are left out or moved, so that no block hides another (the test's 2
// degrees): one straight behind the middle pillar (only its top 8 px show),
// and the one beside the middle block sits 12 px further left.
const FOG_BLOCKS: &[Block] = &[
    b(-2.23, -9.0, [0.95, 0.88, 0.95], Row::Near),
    b(2.47, -9.0, [0.95, 0.88, 0.95], Row::Near),
    b(-1.27, -31.72, [1.65, 1.0, 1.5], Row::Middle),
    b(1.0, -31.37, [0.8, 2.6, 0.8], Row::Middle),
    b(-28.5, -60.9, [1.76, 6.0, 1.76], Row::Far),
    b(-23.8, -75.4, [1.67, 6.0, 1.67], Row::Far),
    b(-16.4, -90.6, [1.7, 6.0, 1.7], Row::Far),
    b(-8.0, -105.9, [1.69, 6.0, 1.69], Row::Far),
    b(12.2, -139.2, [2.0, 6.0, 2.0], Row::Far),
    b(30.6, -169.6, [2.2, 6.0, 2.2], Row::Far),
    b(49.0, -203.0, [2.4, 6.0, 2.4], Row::Far),
    b(65.6, -225.0, [2.4, 6.0, 2.4], Row::Far),
    b(87.0, -252.0, [2.4, 6.0, 2.4], Row::Far),
];

/// The Voxel fog's camera tilt (degrees): its reference is level (the far
/// pillars' tops and feet meet on a horizon 467 px down a 941 px picture).
pub const VOXEL_PITCH_DEG: f32 = 0.14;

/// The Voxel fog's staging (Asset Studio column 86, round 3), solved the same
/// way from its own reference picture (Evani.commons' Voxel distance fog,
/// SHA-256 664a03f3..., 1672 x 941; a new picture with another layout than
/// the Realism one above): the camera level at 1.7 m, each near and middle
/// block from its ground line, left, right and top edges, and each far
/// pillar (6 m tall, as its wording) from its top and outline, its foot being
/// lost in the ground fog. Near cubes ~8 m, a block and a pillar ~28 m, six
/// far pillars stepping back from 50 m on the left to 210 m on the right.
const VOXEL_FOG_BLOCKS: &[Block] = &[
    b(-2.02, -8.0, [0.95, 0.85, 0.85], Row::Near),
    b(2.01, -8.0, [0.95, 0.85, 0.85], Row::Near),
    b(-0.82, -28.41, [1.68, 1.32, 1.5], Row::Middle),
    b(1.18, -27.89, [1.08, 2.70, 1.08], Row::Middle),
    b(-20.70, -50.70, [1.79, 6.0, 1.79], Row::Far),
    b(-13.73, -67.70, [1.48, 6.0, 1.48], Row::Far),
    b(-1.38, -89.60, [1.41, 6.0, 1.41], Row::Far),
    b(18.31, -116.0, [1.43, 6.0, 1.43], Row::Far),
    b(47.26, -152.70, [1.57, 6.0, 1.57], Row::Far),
    b(92.50, -208.40, [1.86, 6.0, 1.86], Row::Far),
];

/// The Voxel fog staging's grey (linear): the same plain grey, a touch
/// darker and cooler, as its picture's ground and blocks read (the look's
/// stone is warm: under the Realism grey the near ground came out warm).
pub const VOXEL_GREY: [f32; 4] = [0.334, 0.342, 0.393, 1.0];

/// The distance fog in the Voxel art style (`kit.proc_field.fogstage_style`
/// 8): the fog's subject on its own staging, camera, grey and light.
pub const VOXEL_FOG: Subject = Subject {
    pitch_deg: VOXEL_PITCH_DEG,
    fov_y: FOV_Y,
    size: [1672, 941],
    light: Light::Overhead,
    blocks: VOXEL_FOG_BLOCKS,
    grey: VOXEL_GREY,
    ..SUBJECTS[0]
};

/// The Gothic Hand-Drawn fog's staging (Evani.commons column 180), solved
/// the same way from its own locked reference picture (SHA-256 c0650208...,
/// 1672 x 941): the camera level at 1.7 m, 60 degrees across, the horizon on
/// the middle row. The near pair stands square to the eye: 0.94 m cubes,
/// 1.28 m deep, their fronts 7.15 m out (ground line, sides and top from the
/// picture's own lines). The middle pair and the far pillars are drawn
/// corner-on (two faces show), so each is a square box turned about its
/// upright ([`GOTHIC_FOG_TURNS`]), placed from its nearest corner: a 1.2 m
/// block and a 0.77 m by 2.33 m pillar ~20 m out (their ground lines), then
/// six 6 m pillars (as the wording; their feet are lost in the ground fog,
/// so each is placed from its top and outline) stepping back from 46 m on
/// the left to 800 m on the right. The last two are only faint shapes in the
/// picture, hundreds of metres out by their tops.
const GOTHIC_FOG_BLOCKS: &[Block] = &[
    b(-1.959, -7.786, [0.938, 0.9375, 1.28], Row::Near),
    b(1.952, -7.786, [0.938, 0.9375, 1.28], Row::Near),
    b(-0.873, -21.42, [1.19, 1.081, 1.19], Row::Middle),
    b(1.127, -20.14, [0.77, 2.33, 0.77], Row::Middle),
    b(-21.03, -46.99, [2.03, 6.0, 2.03], Row::Far),
    b(-18.51, -71.66, [2.06, 6.0, 2.06], Row::Far),
    b(-10.97, -102.5, [2.06, 6.0, 2.06], Row::Far),
    b(33.9, -196.4, [2.5, 6.0, 2.5], Row::Far),
    b(142.6, -463.9, [4.06, 6.0, 4.06], Row::Far),
    b(358.9, -804.4, [6.25, 6.0, 6.25], Row::Far),
];

/// How far each of the Gothic fog's blocks is turned about its upright
/// (degrees, from above: its front toward +x), in [`GOTHIC_FOG_BLOCKS`]'
/// order: the widths of the two faces each shows in the picture.
pub const GOTHIC_FOG_TURNS: [f32; 10] = [0.0, 0.0, -33.3, 39.3, -29.8, -19.3, -20.5, 40.0, 45.0, 45.0];

/// The Gothic fog staging's grey (linear): a cold blue-grey, as its picture's
/// blocks read (a near cube's top about 135, 141, 155 of 255, its front
/// about 96, 102, 114, the side turned from the light about 60, 65, 74).
pub const GOTHIC_FOG_GREY: [f32; 4] = [0.300, 0.340, 0.420, 1.0];
/// Its ground is the same grey a shade darker (the near ground reads about
/// 108, 114, 127 where a cube's top reads 135, 141, 155).
pub const GOTHIC_FOG_GROUND: [f32; 4] = [0.180, 0.205, 0.265, 1.0];

/// The distance fog in the Gothic Hand-Drawn art style
/// (`kit.proc_field.fogstage_style` 16): the fog's subject on its own
/// staging, camera, grey and light.
pub static GOTHIC_FOG: Subject = Subject {
    pitch_deg: 0.0,
    fov_y: FOV_Y,
    size: [1672, 941],
    light: Light::Pen,
    blocks: GOTHIC_FOG_BLOCKS,
    grey: GOTHIC_FOG_GREY,
    ..SUBJECTS[0]
};

/// The Gothic fog staging's light ([`Light::Pen`]): its direction, its
/// intensity and the ambient under it (linear).
pub const PEN_LIGHT: ([f32; 3], f32, [f32; 3]) = ([0.0, 0.936, 0.351], 1.8, [0.39, 0.41, 0.455]);

/// The staging drawn for a subject in a style: the Voxel fog and the Gothic
/// fog, cloud layers and ground mist have their own; every other pair is the
/// subject's.
pub fn staged(subject_value: f32, style: f32) -> &'static Subject {
    let s = subject(subject_value);
    if s.asset == ASSET && style.round() == 8.0 {
        &VOXEL_FOG
    } else if s.asset == ASSET && style.round() == 16.0 {
        &GOTHIC_FOG
    } else if s.asset == GOTHIC_LAYERS.asset && style.round() == 16.0 {
        &GOTHIC_LAYERS
    } else if s.asset == GOTHIC_MIST.asset && style.round() == 16.0 {
        &GOTHIC_MIST
    } else {
        s
    }
}

/// The Gothic Hand-Drawn cloud layers' staging (Evani.commons column 178),
/// solved from its own locked reference picture (SHA-256 7ba7e7e4...,
/// 1672 x 941, 75 degrees across): the horizon on row 749, so the camera is
/// tilted up 14.3 degrees. The near pair: 0.8 m blocks, 0.64 m high, their
/// fronts 15.9 m out and 5.8 m either side (their ground lines and sides);
/// the middle pair: 1.3 m by 3.7 m pillars 71 m out, 14.8 m either side; then
/// an avenue of far pillars, an outer line 300 m either side from 445 m to
/// 1.25 km and an inner one 150 m either side from 810 m to 2 km (their
/// bearings and their tops over the horizon; their feet are lost on it).
const GOTHIC_CLOUD_BLOCKS: &[Block] = &[
    b(-5.84, -16.25, [0.80, 0.64, 0.80], Row::Near),
    b(5.84, -16.25, [0.80, 0.64, 0.80], Row::Near),
    b(-14.82, -71.56, [1.32, 3.73, 1.32], Row::Middle),
    b(14.79, -71.56, [1.32, 3.73, 1.32], Row::Middle),
    b(-300.0, -445.0, [4.4, 20.0, 4.4], Row::Far),
    b(300.0, -445.0, [4.4, 20.0, 4.4], Row::Far),
    b(-300.0, -555.0, [4.0, 19.5, 4.0], Row::Far),
    b(300.0, -555.0, [4.0, 19.5, 4.0], Row::Far),
    b(-300.0, -673.0, [4.0, 18.0, 4.0], Row::Far),
    b(300.0, -673.0, [4.0, 18.0, 4.0], Row::Far),
    b(-300.0, -800.0, [4.0, 16.5, 4.0], Row::Far),
    b(300.0, -800.0, [4.0, 16.5, 4.0], Row::Far),
    b(-300.0, -936.0, [4.0, 15.0, 4.0], Row::Far),
    b(300.0, -936.0, [4.0, 15.0, 4.0], Row::Far),
    b(-300.0, -1089.0, [4.0, 13.0, 4.0], Row::Far),
    b(300.0, -1089.0, [4.0, 13.0, 4.0], Row::Far),
    b(-300.0, -1250.0, [4.0, 10.0, 4.0], Row::Far),
    b(300.0, -1250.0, [4.0, 10.0, 4.0], Row::Far),
    b(-150.0, -811.0, [3.0, 11.0, 3.0], Row::Far),
    b(150.0, -811.0, [3.0, 11.0, 3.0], Row::Far),
    b(-150.0, -1055.0, [3.0, 12.5, 3.0], Row::Far),
    b(150.0, -1055.0, [3.0, 12.5, 3.0], Row::Far),
    b(-150.0, -1432.0, [3.0, 15.0, 3.0], Row::Far),
    b(150.0, -1432.0, [3.0, 15.0, 3.0], Row::Far),
    b(-150.0, -2054.0, [3.0, 14.0, 3.0], Row::Far),
    b(150.0, -2054.0, [3.0, 14.0, 3.0], Row::Far),
];

/// The Gothic clouds staging's blocks (linear): a plain cool grey, their tops
/// paler than the ground as the picture's (a near block's top about 163 of
/// 255, its front about 112, the ground about 120).
pub const GOTHIC_CLOUD_GREY: [f32; 4] = [0.55, 0.56, 0.60, 1.0];
/// Its ground, a shade darker than the blocks.
pub const GOTHIC_CLOUD_GROUND: [f32; 4] = [0.30, 0.31, 0.375, 1.0];

/// The cloud layers in the Gothic Hand-Drawn style
/// (`kit.proc_field.fogstage_subject` 3, `fogstage_style` 16): the library's
/// cloud layers placed at the eye's foot at 125 times their size (their
/// `height` 8 m: a deck based 1 km up), so their clearing is overhead, on
/// their own staging, camera, sky and light; the scene's style is Gothic, so
/// the library draws them with its pass.
pub static GOTHIC_LAYERS: Subject = Subject {
    asset: "sky-cloud-layers",
    at: [0.0, 0.0, 0.0],
    scale: 125.0,
    pitch_deg: -14.34,
    fov_y: 46.71,
    size: [1672, 941],
    light: Light::Engraving,
    horizon: GOTHIC_LAYERS_SKY_HORIZON,
    zenith: GOTHIC_LAYERS_SKY_ZENITH,
    haze: [400.0, 30000.0],
    blocks: GOTHIC_CLOUD_BLOCKS,
    grey: GOTHIC_CLOUD_GREY,
};

/// The Gothic Hand-Drawn art style's id, as the scene's style.
pub const GOTHIC_STYLE: &str = "WK16";

/// The Gothic clouds' clear sky (linear): a muted blue-grey, pale along the
/// horizon (the picture's about 167, 176, 191) and a deeper grey-blue
/// overhead (about 97, 120, 149 at its top).
pub const GOTHIC_LAYERS_SKY_HORIZON: [f32; 3] = [0.54, 0.60, 0.73];
pub const GOTHIC_LAYERS_SKY_ZENITH: [f32; 3] = [0.10, 0.18, 0.34];
/// How fast each channel of that sky falls off upwards (per the sine of the
/// elevation; the staging's graded sky pass): red fastest, so it deepens to
/// the picture's grey-blue overhead (about 117, 139, 165 at 27 degrees up).
pub const GOTHIC_LAYERS_SKY_FALL: [f32; 3] = [0.55, 0.82, 1.25];

/// The Gothic clouds staging's light ([`Light::Engraving`]): high and behind
/// the eye, over a cool ambient (its direction, intensity, ambient).
pub const ENGRAVING_LIGHT: ([f32; 3], f32, [f32; 3]) = ([0.0, 0.951, 0.31], 1.6, [0.30, 0.32, 0.37]);

/// The Gothic ground mist's camera tilt (degrees down): its reference's
/// horizon (the far pillars' feet in the band) lies 410 px down a 941 px
/// picture, 60 px over the middle.
pub const GOTHIC_MIST_PITCH_DEG: f32 = 2.39;

/// The Gothic ground mist's staging (Evani.commons column 205, round 1),
/// solved from its locked reference (e29ecdad..., 1672 x 941) through a
/// camera at 1.7 m, 60 degrees across, tilted as above: each near cube and
/// the middle pair from its left and right edges and its top edge (the
/// middle block 2 m high and the pillar 4 m, as the wording), each far
/// pillar (6 m, as the wording) from its top and outline, its foot being
/// lost in the mist's band. Near cubes ~1 m at 7.7 m, a block at 29 m and a
/// pillar at 24 m, eight far pillars stepping back to the right from 67 m to
/// 370 m.
const GOTHIC_MIST_BLOCKS: &[Block] = &[
    b(-2.52, -8.21, [1.06, 1.06, 1.06], Row::Near),
    b(2.52, -8.21, [1.06, 1.06, 1.06], Row::Near),
    b(-4.2, -30.0, [2.6, 2.0, 2.0], Row::Middle),
    b(0.95, -24.15, [1.1, 4.0, 1.1], Row::Middle),
    b(12.43, -67.4, [1.79, 6.0, 1.79], Row::Far),
    b(25.05, -90.1, [1.66, 6.0, 1.66], Row::Far),
    b(39.55, -114.4, [1.64, 6.0, 1.64], Row::Far),
    b(58.2, -146.0, [1.5, 6.0, 1.5], Row::Far),
    b(80.9, -184.4, [1.52, 6.0, 1.52], Row::Far),
    b(109.2, -232.0, [1.59, 6.0, 1.59], Row::Far),
    b(148.1, -298.0, [1.43, 6.0, 1.43], Row::Far),
    b(190.0, -370.0, [1.5, 6.0, 1.5], Row::Far),
];

/// The Gothic ground mist staging's grey (linear): a cool ink-wash grey, as
/// its picture's blocks read; the ground is [`GOTHIC_MIST_GROUND`] of it.
pub const GOTHIC_MIST_GREY: [f32; 4] = [0.29, 0.315, 0.385, 1.0];
/// The ground a shade darker than the blocks (the picture's bare ground
/// under the thin mist reads darker than the cubes' tops).
pub const GOTHIC_MIST_GROUND: f32 = 0.46;

/// The ground mist in the Gothic Hand-Drawn art style
/// (`kit.proc_field.fogstage_style` 16): its own staging, camera, grey and a
/// pale, flat early-morning sky (no sun disc, no hard shadows).
pub static GOTHIC_MIST: Subject = Subject {
    pitch_deg: GOTHIC_MIST_PITCH_DEG,
    fov_y: FOV_Y,
    size: [1672, 941],
    light: Light::Wash,
    horizon: [0.78, 0.82, 0.93],
    zenith: [0.73, 0.77, 0.88],
    haze: [8.0, 220.0],
    blocks: GOTHIC_MIST_BLOCKS,
    grey: GOTHIC_MIST_GREY,
    ..SUBJECTS[1]
};

// The other effects' stagings (1.5.45), each solved the same way from its own
// stored reference (.evani/shots/air-effect-refs/ref-<asset>.png; generated-
// images/2026-11-11_094*): the camera's tilt from the picture's horizon, each
// near and middle block from its ground line, left, right and top edges, and
// a far pillar whose base is lost on the horizon from its known height
// (the wording's) and its outline. A block lower than the eye is sized from
// its back top edge, as the picture shows it.

/// Ground mist: the fog's rows (cubes ~10 m, a block and a pillar ~31 m, far
/// pillars 78 to 242 m), its picture's camera level.
const MIST: &[Block] = &[
    b(-2.69, -10.52, [1.22, 0.69, 1.22], Row::Near),
    b(2.73, -10.54, [1.10, 0.66, 1.10], Row::Near),
    b(-1.85, -31.75, [1.82, 1.00, 1.50], Row::Middle),
    b(1.04, -31.53, [1.13, 2.64, 1.13], Row::Middle),
    b(-30.70, -78.75, [1.50, 5.80, 1.50], Row::Far),
    b(23.20, -94.75, [1.50, 5.56, 1.50], Row::Far),
    b(60.00, -128.75, [1.50, 5.46, 1.50], Row::Far),
    b(-81.00, -167.75, [1.50, 5.70, 1.50], Row::Far),
    b(-39.70, -167.75, [1.50, 7.06, 1.50], Row::Far),
    b(25.20, -197.75, [1.50, 6.67, 1.50], Row::Far),
    b(-23.80, -241.75, [1.50, 7.90, 1.50], Row::Far),
];

/// Dust storms, at horizon scale: cubes ~16 m, a pair of tall pillars
/// ~150 m (their bases sit on the picture's horizon), and 25 m pillars
/// from 260 to 600 m behind the dust front (lost in it, as the picture).
const DUST_STORM: &[Block] = &[
    b(-3.99, -15.80, [1.29, 1.19, 1.29], Row::Near),
    b(4.34, -15.89, [1.08, 1.20, 1.08], Row::Near),
    b(-27.70, -151.35, [2.70, 16.20, 2.70], Row::Middle),
    b(28.10, -151.35, [2.70, 16.20, 2.70], Row::Middle),
    b(50.00, -261.50, [3.00, 25.00, 3.00], Row::Far),
    b(-120.00, -381.50, [3.00, 25.00, 3.00], Row::Far),
    b(160.00, -481.50, [3.00, 25.00, 3.00], Row::Far),
    b(-60.00, -601.50, [3.00, 25.00, 3.00], Row::Far),
];

/// Cloud layers, at sky scale (camera tilted up 19 degrees, the picture is
/// 1536 x 1024): cubes ~20 m, 3 m pillars ~76 m, 38 m pillars 680 m to 1 km.
const CLOUD_LAYERS: &[Block] = &[
    b(-5.28, -19.62, [0.91, 0.68, 0.91], Row::Near),
    b(5.31, -19.62, [0.90, 0.68, 0.90], Row::Near),
    b(-10.19, -75.75, [0.92, 3.12, 0.92], Row::Middle),
    b(10.30, -75.79, [0.99, 3.19, 0.99], Row::Middle),
    b(-435.26, -681.44, [5.77, 37.46, 5.77], Row::Far),
    b(447.65, -693.52, [6.52, 37.44, 6.52], Row::Far),
    b(-462.21, -955.47, [4.50, 37.90, 4.50], Row::Far),
    b(492.56, -1003.72, [5.67, 38.79, 5.67], Row::Far),
];

/// Volumetric-looking clouds, at sky scale (camera tilted up 16 degrees):
/// cubes ~23 m, 8 m pillars ~180 m, tall pillars 1.9 to 2.4 km (the farthest
/// brought in to the ground's edge with the same outline).
const CUMULUS: &[Block] = &[
    b(-7.44, -22.92, [1.08, 0.80, 1.08], Row::Near),
    b(7.43, -22.67, [1.05, 0.81, 1.05], Row::Near),
    b(-26.29, -175.64, [1.85, 7.99, 1.85], Row::Middle),
    b(28.38, -192.40, [2.19, 8.59, 2.19], Row::Middle),
    b(779.50, -1900.66, [11.72, 48.65, 11.72], Row::Far),
    b(-72.03, -2404.24, [8.47, 38.51, 8.47], Row::Far),
    b(131.34, -2404.24, [8.48, 36.46, 8.48], Row::Far),
    b(-1279.86, -2404.24, [8.48, 32.36, 8.48], Row::Far),
];

/// Smoke: cubes ~10 m; in the middle (~34 m) the source pillar (the smoke
/// leaves its top) and a tall pillar to its left; far pillars 72 to 171 m.
const SMOKE: &[Block] = &[
    b(-2.79, -9.86, [1.21, 1.03, 1.21], Row::Near),
    b(2.67, -9.85, [1.20, 1.12, 1.20], Row::Near),
    b(-3.12, -34.17, [1.47, 6.22, 1.47], Row::Middle),
    b(-0.59, -33.70, [1.40, 2.74, 1.40], Row::Middle),
    b(-34.13, -72.14, [1.86, 7.35, 1.86], Row::Far),
    b(28.01, -75.11, [1.69, 7.44, 1.69], Row::Far),
    b(22.60, -98.39, [1.54, 7.48, 1.54], Row::Far),
    b(-35.30, -118.21, [1.62, 7.76, 1.62], Row::Far),
    b(62.26, -123.34, [1.94, 7.76, 1.94], Row::Far),
    b(14.17, -150.46, [1.34, 7.78, 1.34], Row::Far),
    b(-30.59, -171.06, [1.41, 7.91, 1.41], Row::Far),
];

/// Steam: as the smoke's (its own picture): the source pillar ~33 m.
const STEAM: &[Block] = &[
    b(-3.27, -10.89, [1.27, 1.14, 1.27], Row::Near),
    b(3.05, -11.02, [1.25, 1.13, 1.25], Row::Near),
    b(-3.81, -36.51, [1.28, 7.08, 1.28], Row::Middle),
    b(-0.32, -33.15, [1.09, 2.95, 1.09], Row::Middle),
    b(-23.21, -47.84, [0.72, 7.49, 0.72], Row::Far),
    b(14.63, -52.09, [0.75, 7.46, 0.75], Row::Far),
    b(30.67, -58.79, [0.96, 7.42, 0.96], Row::Far),
    b(-23.62, -72.83, [0.85, 7.49, 0.85], Row::Far),
    b(12.72, -97.99, [0.74, 7.75, 0.74], Row::Far),
    b(44.82, -109.05, [0.90, 7.76, 0.90], Row::Far),
    b(-22.99, -126.30, [0.78, 7.76, 0.78], Row::Far),
    b(-58.34, -142.87, [0.88, 7.77, 0.88], Row::Far),
];

/// Dust clouds: cubes ~10 m; the source pillar (the dust bursts at its foot)
/// ~31 m and a tall pillar ~27 m (their bases hidden in the dust: placed from
/// their widths); far pillars 62 to 165 m.
const DUST_CLOUD: &[Block] = &[
    b(-3.18, -10.38, [1.14, 1.05, 1.14], Row::Near),
    b(3.11, -10.39, [1.17, 1.05, 1.17], Row::Near),
    b(-3.66, -26.70, [1.20, 7.47, 1.20], Row::Middle),
    b(-0.10, -30.50, [1.20, 3.73, 1.20], Row::Middle),
    b(-31.20, -62.60, [1.20, 6.00, 1.20], Row::Far),
    b(-26.90, -74.60, [1.20, 6.00, 1.20], Row::Far),
    b(-22.00, -84.60, [1.20, 6.00, 1.20], Row::Far),
    b(36.60, -124.60, [1.20, 6.00, 1.20], Row::Far),
    b(60.20, -145.60, [1.20, 6.00, 1.20], Row::Far),
    b(84.50, -164.60, [1.20, 6.00, 1.20], Row::Far),
];

/// Volumetric-looking clouds in the Voxel style (Asset Studio column 84,
/// round 4): its locked reference (1408 x 768) is laid out apart from the
/// Realism one, so it has its own staging, solved the same way from its
/// outlines (a 75 degree lens; the horizon 552 px down, so the camera is
/// tilted up 10.4 degrees): near cubes ~1.4 m at 18 and 21 m, two middle
/// blocks ~1.6 m wide, 2.9 and 4.3 m tall at ~29 m, and a far line of 31
/// thin 40 m pillars along the horizon's left half, 1.1 to 1.7 km out.
const VOXEL_CUMULUS: &[Block] = &[
    b(-4.57, -22.2, [1.3, 1.0, 1.3], Row::Near),
    b(4.43, -19.3, [1.4, 1.0, 1.4], Row::Near),
    b(-1.74, -29.4, [1.6, 2.9, 1.6], Row::Middle),
    b(3.16, -28.9, [1.6, 4.3, 1.6], Row::Middle),
    b(-809.6, -1100.0, [4.0, 40.0, 4.0], Row::Far),
    b(-796.1, -1120.0, [4.0, 40.0, 4.0], Row::Far),
    b(-781.0, -1140.0, [4.0, 40.0, 4.0], Row::Far),
    b(-766.7, -1160.0, [4.0, 40.0, 4.0], Row::Far),
    b(-751.5, -1180.0, [4.0, 40.0, 4.0], Row::Far),
    b(-735.3, -1200.0, [4.0, 40.0, 4.0], Row::Far),
    b(-720.1, -1220.0, [4.0, 40.0, 4.0], Row::Far),
    b(-703.9, -1240.0, [4.0, 40.0, 4.0], Row::Far),
    b(-686.9, -1260.0, [4.0, 40.0, 4.0], Row::Far),
    b(-658.0, -1280.0, [4.0, 40.0, 4.0], Row::Far),
    b(-639.7, -1300.0, [4.0, 40.0, 4.0], Row::Far),
    b(-621.3, -1320.0, [4.0, 40.0, 4.0], Row::Far),
    b(-602.7, -1340.0, [4.0, 40.0, 4.0], Row::Far),
    b(-584.0, -1360.0, [4.0, 40.0, 4.0], Row::Far),
    b(-553.3, -1380.0, [4.0, 40.0, 4.0], Row::Far),
    b(-532.8, -1400.0, [4.0, 40.0, 4.0], Row::Far),
    b(-513.8, -1420.0, [4.0, 40.0, 4.0], Row::Far),
    b(-494.0, -1440.0, [4.0, 40.0, 4.0], Row::Far),
    b(-472.7, -1460.0, [4.0, 40.0, 4.0], Row::Far),
    b(-452.2, -1480.0, [4.0, 40.0, 4.0], Row::Far),
    b(-431.0, -1500.0, [4.0, 40.0, 4.0], Row::Far),
    b(-398.4, -1520.0, [4.0, 40.0, 4.0], Row::Far),
    b(-376.4, -1540.0, [4.0, 40.0, 4.0], Row::Far),
    b(-353.7, -1560.0, [4.0, 40.0, 4.0], Row::Far),
    b(-330.3, -1580.0, [4.0, 40.0, 4.0], Row::Far),
    b(-307.1, -1600.0, [4.0, 40.0, 4.0], Row::Far),
    b(-282.2, -1620.0, [4.0, 40.0, 4.0], Row::Far),
    b(-259.3, -1640.0, [4.0, 40.0, 4.0], Row::Far),
    b(-235.8, -1660.0, [4.0, 40.0, 4.0], Row::Far),
    b(-210.7, -1680.0, [4.0, 40.0, 4.0], Row::Far),
    b(-185.9, -1700.0, [4.0, 40.0, 4.0], Row::Far),
];

/// The Voxel clouds' staging (see [`VOXEL_CUMULUS`]): the heap 1.5 km out,
/// 13 degrees right of the view's middle, the sun high, behind the camera
/// and to its left, a blue sky graded from the horizon up (`SKY_PASS`).
pub static VOXEL_STAGING: Subject = Subject {
    asset: "sky-volumetric-looking-clouds",
    at: [337.0, 0.0, -1462.0],
    scale: 125.0,
    pitch_deg: -10.38,
    fov_y: 45.42,
    size: [1408, 768],
    light: Light::SunLeft,
    horizon: [0.47, 0.6, 0.75],
    zenith: [0.03, 0.12, 0.42],
    haze: [300.0, 20000.0],
    blocks: VOXEL_CUMULUS,
    grey: GREY,
};

/// The Voxel clouds' sky (`SKY_PASS`): the horizon's light, falling off
/// upwards by exp(-sin(elevation) / fall) per channel (fitted to the
/// reference's sky: about 82, 124, 166 at the top of the frame, 33 degrees
/// up, and 165, 183, 197 at the horizon).
pub const VOXEL_SKY_FALL: [f32; 3] = [0.45, 0.75, 1.3];

/// Volumetric-looking clouds in the Gothic Hand-Drawn style (Evani.commons
/// column 204, style 16): its locked reference (1672 x 941, the same 75
/// degree lens and 16 degree upward tilt as the Realism one, the horizon 782
/// px down) solved from its outlines: near cubes ~1.2 m at 20 m, two middle
/// pillars ~2.9 m wide and 8.5 m tall at 112 m, and a far line of thin
/// pillars every ~70 m right across the horizon, 2 km out.
const fn gothic_cumulus() -> [Block; 53] {
    let mut a = [b(0.0, 0.0, [1.0; 3], Row::Far); 53];
    a[0] = b(-7.58, -20.34, [1.17, 0.92, 1.17], Row::Near);
    a[1] = b(7.65, -20.54, [1.19, 0.91, 1.19], Row::Near);
    a[2] = b(-24.87, -112.33, [2.8, 8.5, 2.8], Row::Middle);
    a[3] = b(24.77, -112.33, [2.9, 8.5, 2.9], Row::Middle);
    let mut i = 4;
    while i < 53 {
        a[i] = b(-1680.0 + (i - 4) as f32 * 70.0, -2000.0, [5.0, 60.0, 5.0], Row::Far);
        i += 1;
    }
    a
}
const GOTHIC_CUMULUS: &[Block] = &gothic_cumulus();

/// The Gothic staging's grey (linear): the reference's ground and blocks
/// are a cool blue-grey, not the neutral one.
pub const GOTHIC_GREY: [f32; 4] = [0.30, 0.32, 0.38, 1.0];

/// The Gothic clouds' staging (see [`GOTHIC_CUMULUS`]): the heap ~6 km out,
/// right of the view's middle, the sun behind the camera and to its right,
/// a slate-blue sky graded from a pale horizon (`SKY_PASS`).
pub static GOTHIC_STAGING: Subject = Subject {
    asset: "sky-volumetric-looking-clouds",
    at: [800.0, 0.0, -5800.0],
    scale: 637.0,
    pitch_deg: -15.96,
    fov_y: 46.71,
    size: [1672, 941],
    light: Light::Sun,
    horizon: [0.21, 0.28, 0.41],
    zenith: [0.06, 0.1, 0.17],
    haze: [300.0, 20000.0],
    blocks: GOTHIC_CUMULUS,
    grey: GOTHIC_GREY,
};

/// The Gothic clouds' sky (`SKY_PASS`), fitted to its reference: about 113,
/// 131, 155 just over the horizon and 62, 80, 103 at the top of the frame.
pub const GOTHIC_SKY_FALL: [f32; 3] = [0.62, 0.68, 0.7];

/// The Gothic clouds' recipe (Evani.commons column 204, on [`GOTHIC_STAGING`]):
/// a heap of round domes ~5 km wide on a base ~450 m up, its crown about
/// 0.75 of its width over it, drawn in ink and wash (`gothic`), a field of smaller
/// heaps on the same base out to the horizon, cirrus curls overhead.
pub const GOTHIC_CLOUDS: &[(&str, f32)] = &[
    ("procedural.sky.volumetric_looking_clouds.size", 8.0),
    ("procedural.sky.volumetric_looking_clouds.height", 0.7),
    ("procedural.sky.volumetric_looking_clouds.tower", 0.75),
    ("procedural.sky.volumetric_looking_clouds.voxel", 0.0),
    ("procedural.sky.volumetric_looking_clouds.gothic", 1.0),
    ("procedural.sky.volumetric_looking_clouds.field", 0.85),
    ("procedural.sky.volumetric_looking_clouds.field_size", 2.2),
];

/// The staging a subject and style get: the Voxel and the Gothic clouds
/// their own, the Voxel fog its own ([`staged`]), every other effect its
/// subject's.
pub fn staging(subject_v: f32, style: f32) -> &'static Subject {
    let s = subject(subject_v);
    if s.asset == VOXEL_STAGING.asset && style.round() == 8.0 {
        &VOXEL_STAGING
    } else if s.asset == GOTHIC_STAGING.asset && style.round() == 16.0 {
        &GOTHIC_STAGING
    } else {
        staged(subject_v, style)
    }
}

/// How a staging is lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    /// Soft overcast: light from high overhead, low, and a bright even
    /// ambient; faint shadows only (the fog's).
    Overcast,
    /// A dust storm's: a high sun dimmed and turned warm brown.
    Dust,
    /// A clear afternoon's: the sun behind the camera and to its right.
    Sun,
    /// A clear afternoon's: the sun behind the camera and to its left (the
    /// Voxel clouds' reference: its blocks lit on their left faces).
    SunLeft,
    /// Soft overcast from high overhead: the tops as light as the ground,
    /// the faces toward the eye well darker (the Voxel fog's).
    Overhead,
    /// A drawing's flat grey day: light from overhead and a little toward
    /// the eye over a low ambient, so a block shows three plain tones (top
    /// pale, the face toward the eye mid, the side dark) and casts next to no
    /// shadow (the Gothic Hand-Drawn fog's).
    Pen,
    /// An engraving's afternoon: the sun high behind the eye, the blocks'
    /// tops pale and their faces mid-grey, faint shadows (the Gothic cloud
    /// layers').
    Engraving,
    /// An early morning's soft, even wash: a bright ambient and a low light
    /// from over the eye's shoulder, so the faces toward it are only a few
    /// tones under the tops and no shadow is hard (the Gothic ground mist's).
    Wash,
}

/// One effect on the staging.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Subject {
    /// The library asset (its key: `<category>-<id>`).
    pub asset: &'static str,
    /// Where it is placed (its base).
    pub at: [f32; 3],
    /// Its placement's uniform scale, so the library asset at its own
    /// default size reads at the staging's scale as its picture shows it
    /// (a scene setting: the asset's recipe and params are its own).
    pub scale: f32,
    /// The reference camera's tilt down (degrees; negative looks up).
    pub pitch_deg: f32,
    /// The vertical field of view (degrees) of the reference's horizontal
    /// one at the reference picture's size.
    pub fov_y: f32,
    /// The reference picture's size (capture at it: `asset-shoot --size`).
    pub size: [u32; 2],
    pub light: Light,
    /// The sky at the horizon (and the haze's colour), linear.
    pub horizon: [f32; 3],
    /// The sky overhead, linear (the fog's sky is all its colour).
    pub zenith: [f32; 3],
    /// The look's distance haze: starts (m) and is the horizon's colour (m).
    pub haze: [f32; 2],
    pub blocks: &'static [Block],
    /// The staging's one grey (linear), blocks and ground alike.
    pub grey: [f32; 4],
}

/// The volumetric-looking clouds' voxel recipe (Asset Studio column 84; round
/// 4 for its locked reference, on [`VOXEL_STAGING`]): the heap of round
/// domes ~1.05 km wide on a base ~194 m up (placed 1.5 km out, so its flat
/// underside shows over the horizon and the crown stands high in the view),
/// built of ~12 m cubes, with a field of smaller voxel heaps of the same kind
/// on the same base, 2 to 7 km out, blue sky between them.
pub const VOXEL_CLOUDS: &[(&str, f32)] = &[
    ("procedural.sky.volumetric_looking_clouds.size", 8.4),
    ("procedural.sky.volumetric_looking_clouds.height", 1.55),
    ("procedural.sky.volumetric_looking_clouds.tower", 0.6),
    ("procedural.sky.volumetric_looking_clouds.voxel", 0.011),
    ("procedural.sky.volumetric_looking_clouds.field", 0.75),
    ("procedural.sky.volumetric_looking_clouds.field_size", 2.0),
    ("procedural.cloud_march.vreach", 20.0),
    ("procedural.cloud_march.vshadow", 1.0),
    ("procedural.cloud_march.sun", 0.75),
    ("procedural.cloud_march.sky", 0.72),
    ("procedural.cloud_march.vlam", 1.0),
];

/// Every staged effect, by `kit.proc_field.fogstage_subject` (= the
/// catalogue's `staged.scene_subject`).
pub const SUBJECTS: &[Subject] = &[
    Subject { asset: ASSET, at: [0.0, 0.0, 0.0], scale: 1.0, pitch_deg: PITCH_DEG, fov_y: FOG_FOV_Y, size: FOG_SIZE, light: Light::Overcast, horizon: FOG, zenith: FOG, haze: HAZE_OFF, blocks: FOG_BLOCKS, grey: FOG_GREY },
    Subject { asset: "sky-ground-mist", at: [0.0, 0.0, -60.0], scale: 15.0, pitch_deg: 0.0, fov_y: FOV_Y, size: [1672, 941], light: Light::Overcast, horizon: [0.80, 0.83, 0.88], zenith: [0.33, 0.45, 0.66], haze: [60.0, 3000.0], blocks: MIST, grey: GREY },
    Subject { asset: "sky-dust-storms", at: [0.0, 0.0, -200.0], scale: 30.0, pitch_deg: -5.35, fov_y: FOV_Y, size: [1672, 941], light: Light::Dust, horizon: [0.30, 0.17, 0.08], zenith: [0.12, 0.07, 0.04], haze: [10.0, 400.0], blocks: DUST_STORM, grey: GREY },
    Subject { asset: "sky-cloud-layers", at: [0.0, 0.0, -1300.0], scale: 62.5, pitch_deg: -19.07, fov_y: 54.18, size: [1536, 1024], light: Light::Sun, horizon: [0.55, 0.66, 0.82], zenith: [0.13, 0.27, 0.62], haze: [300.0, 20000.0], blocks: CLOUD_LAYERS, grey: GREY },
    Subject { asset: "sky-volumetric-looking-clouds", at: [300.0, 0.0, -1200.0], scale: 125.0, pitch_deg: -15.96, fov_y: 46.71, size: [1672, 941], light: Light::Sun, horizon: [0.45, 0.60, 0.82], zenith: [0.03, 0.12, 0.42], haze: [300.0, 20000.0], blocks: CUMULUS, grey: GREY },
    Subject { asset: "effects-smoke", at: [-0.59, 2.74, -33.70], scale: 3.5, pitch_deg: -4.99, fov_y: FOV_Y, size: [1672, 941], light: Light::Overcast, horizon: [0.45, 0.46, 0.49], zenith: [0.40, 0.41, 0.44], haze: [15.0, 600.0], blocks: SMOKE, grey: GREY },
    Subject { asset: "effects-steam", at: [-0.32, 2.95, -33.15], scale: 3.0, pitch_deg: -5.19, fov_y: FOV_Y, size: [1672, 941], light: Light::Overcast, horizon: [0.45, 0.46, 0.49], zenith: [0.40, 0.41, 0.44], haze: [15.0, 600.0], blocks: STEAM, grey: GREY },
    Subject { asset: "effects-dust-clouds", at: [-0.10, 0.0, -30.50], scale: 4.0, pitch_deg: -4.80, fov_y: FOV_Y, size: [1672, 941], light: Light::Overcast, horizon: [0.50, 0.51, 0.53], zenith: [0.45, 0.46, 0.48], haze: [15.0, 600.0], blocks: DUST_CLOUD, grey: GREY },
];

/// The subject a param value picks (rounded, clamped to the list).
pub fn subject(v: f32) -> &'static Subject {
    let i = if v.is_finite() { v.round().clamp(0.0, (SUBJECTS.len() - 1) as f32) as usize } else { 0 };
    &SUBJECTS[i]
}

#[cfg(feature = "fogstage")]
#[derive(Debug, Clone, Copy)]
pub struct FogStage {
    view: F32Param,
    asset: F32Param,
    subject: F32Param,
    style: F32Param,
    /// The fog style whose recipe was last set (NaN: none yet).
    style_for: f32,
    near: F32Param,
    far: F32Param,
    colour: Vec3Param,
    /// The (view, near, far, colour, subject, style) the scene was last set for (NaN: not yet).
    set_for: [f32; 8],
    /// The subject whose starting haze and sky were last written (NaN: none
    /// yet; the fog's are the params' own defaults).
    started: f32,
}

/// The Voxel clouds' sky pass (`kit.proc_field.fogstage_sky.*`): where
/// nothing was drawn, the horizon's light falling off upwards per channel,
/// so the blue deepens overhead as in the reference.
#[cfg(feature = "fogstage")]
pub const SKY_PASS: &str = "proc_field.fogstage_sky";
#[cfg(feature = "fogstage")]
const SKY_WGSL: &str = "
fn pass_main(uv: vec2<f32>, px: vec2<f32>) -> vec4<f32> {
    if (textureLoad(depth, vec2<i32>(px), 0) > 0.0) { return vec4<f32>(0.0); }
    let s = max(view_ray(uv).y, 0.0);
    return vec4<f32>(param_horizon() * exp(-s / max(param_fall(), vec3<f32>(1e-3))), 1.0);
}
";

#[cfg(feature = "fogstage")]
pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    let view = kit.param_f32(
        ParamDef::f32("kit.proc_field.fogstage_view", 0.0)
            .range(0.0, 1.0)
            .step(1.0)
            .describe("The fog staging's view: 0 the reference's (eye height), 1 the same staging from 6 m up"),
    )?;
    let asset = kit.param_f32(
        ParamDef::f32("kit.proc_field.fogstage_asset", 1.0)
            .range(0.0, 1.0)
            .step(1.0)
            .describe("1 the library's air effect on the staging (the round's render), 0 the staging alone (its baseline)"),
    )?;
    let subject = kit.param_f32(
        ParamDef::f32("kit.proc_field.fogstage_subject", 0.0)
            .range(0.0, (SUBJECTS.len() - 1) as f32)
            .step(1.0)
            .describe("The air effect on the staging: 0 distance fog, 1 ground mist, 2 dust storms, 3 cloud layers, 4 volumetric-looking clouds, 5 smoke, 6 steam, 7 dust clouds (each with its own staging, camera and light, lined up with its reference)"),
    )?;
    let style = kit.param_f32(
        ParamDef::f32("kit.proc_field.fogstage_style", 24.0)
            .range(1.0, 24.0)
            .step(1.0)
            .describe("The effect's art style: 24 Cinematic Realism, 8 Voxel, 16 Gothic Hand-Drawn (the library's recipe for it: the distance fog's, the ground mist's (column 205), the volumetric-looking clouds' voxel recipe, column 84, and Gothic recipe, column 204, and the cloud layers' Gothic decks, column 178)"),
    )?;
    let near = kit.param_f32(
        ParamDef::f32("kit.proc_field.fogstage_haze_near", HAZE_OFF[0])
            .range(0.0, 20000.0)
            .describe("Where the look's distance haze starts (m); off for the distance fog, whose fog is the library asset's own"),
    )?;
    let far = kit.param_f32(
        ParamDef::f32("kit.proc_field.fogstage_haze_far", HAZE_OFF[1])
            .range(1.0, 120000.0)
            .describe("Where the look's distance haze is the backdrop's colour (m)"),
    )?;
    let colour = kit.param_vec3(
        ParamDef::color("kit.proc_field.fogstage_colour", FOG)
            .range(0.0, 2.0)
            .describe("The backdrop's colour (linear): the sky behind the staging and the look's haze"),
    )?;
    // The Voxel clouds' graded sky (on only for their staging; every other
    // staging keeps its flat backdrop).
    game_pass::add(
        kit,
        GamePass::fullscreen(SKY_PASS, SKY_WGSL)
            .at(Stage::AfterOpaque)
            .order(5)
            .reads_depth("depth")
            .blend(PassBlend::Alpha)
            .param(
                PassParam::color("horizon", VOXEL_STAGING.horizon)
                    .describe("The sky's light at the horizon (the tone curve's input)"),
            )
            .param(
                PassParam::vec3("fall", VOXEL_SKY_FALL)
                    .describe("How fast each channel falls off upwards (per the sine of the elevation)"),
            ),
    )?;
    kit.resource(FogStage {
        view,
        asset,
        subject,
        style,
        style_for: f32::NAN,
        near,
        far,
        colour,
        set_for: [f32::NAN; 8],
        started: f32::NAN,
    });
    Ok(())
}

#[cfg(feature = "fogstage")]
fn set(reg: &mut ParamRegistry, name: &str, v: ParamValue) {
    if let Some(id) = reg.id(name)
        && let Some(v) = reg
            .value(id)
            .and_then(|like| evani_procedural::studio::coerce(like, v))
    {
        let _ = reg.set(id, v);
    }
}

/// The fog's camera for each view: looking down -z from the origin.
pub fn pose(view: f32) -> CameraPose {
    pose_for(&SUBJECTS[0], view)
}

/// A subject's camera for each view: 0 its reference's (eye height, its
/// tilt), 1 the same from 6 m up.
pub fn pose_for(s: &Subject, view: f32) -> CameraPose {
    let h = if view > 0.5 { 6.0 } else { EYE };
    // Tilted as the reference's camera (the fog's: its near cubes' and middle
    // block's outlines put it there; the others': their horizons).
    let drop = 100.0 * s.pitch_deg.to_radians().tan();
    CameraPose {
        eye: [0.0, h, 0.0],
        target: [0.0, h - drop, -100.0],
        up: [0.0, 1.0, 0.0],
        fov_y_deg: s.fov_y,
    }
}

#[cfg(feature = "fogstage")]
pub fn draw(world: &mut World) {
    let mut g = *world.res::<FogStage>();
    let sv = world.res::<ParamRegistry>().f32(g.subject).round();
    // The effect's art style (the Voxel clouds' and the Voxel fog's own
    // stagings: `staging`, `staged`).
    let style = world.res::<ParamRegistry>().f32(g.style).round();
    let sub = staging(sv, style);
    let voxel_sky = std::ptr::eq(sub, &VOXEL_STAGING);
    let gothic_sky = std::ptr::eq(sub, &GOTHIC_STAGING);
    // The Gothic cloud layers: their own staging, and the scene's style is
    // Gothic so the library draws them in it (its pass).
    let gothic_layers = std::ptr::eq(sub, &GOTHIC_LAYERS);
    // Which staging was started: the subject's number, the Voxel and the
    // Gothic clouds' own past them, the Gothic ground mist's past those, and
    // the Gothic cloud layers' past those.
    let key = if voxel_sky {
        100.0 + sv
    } else if gothic_sky {
        200.0 + sv
    } else if std::ptr::eq(sub, &GOTHIC_MIST) {
        300.0 + sv
    } else if gothic_layers {
        400.0 + sv
    } else {
        sv
    };
    // Another staging: its starting haze and sky into the live params (the
    // fog at start keeps the params' own defaults, as before).
    if key != g.started && !(g.started.is_nan() && key == 0.0) {
        let mut reg = world.res_mut::<ParamRegistry>();
        set(&mut reg, "kit.proc_field.fogstage_haze_near", ParamValue::F32(sub.haze[0]));
        set(&mut reg, "kit.proc_field.fogstage_haze_far", ParamValue::F32(sub.haze[1]));
        set(&mut reg, "kit.proc_field.fogstage_colour", ParamValue::Color(sub.horizon));
        // The graded sky's start: the Gothic clouds' own, the Gothic cloud
        // layers' own, else the Voxel's.
        let (sky_h, sky_f) = if gothic_sky {
            (GOTHIC_STAGING.horizon, GOTHIC_SKY_FALL)
        } else if gothic_layers {
            (GOTHIC_LAYERS_SKY_HORIZON, GOTHIC_LAYERS_SKY_FALL)
        } else {
            (VOXEL_STAGING.horizon, VOXEL_SKY_FALL)
        };
        set(&mut reg, "kit.proc_field.fogstage_sky.horizon", ParamValue::Color(sky_h));
        set(&mut reg, "kit.proc_field.fogstage_sky.fall", ParamValue::Vec3(sky_f));
        drop(reg);
        g.started = key;
    } else if g.started.is_nan() {
        g.started = key;
    }
    // The fog's (and the ground mist's) art style: its recipe from the
    // library, set once per change (the mist's keyed past the fog's).
    let recipe_key = if sv == 1.0 { 100.0 + style } else { style };
    if (sv == 0.0 || sv == 1.0) && recipe_key != g.style_for {
        let id = format!("WK{:02}", style.clamp(1.0, 24.0) as u32);
        let mut reg = world.res_mut::<ParamRegistry>();
        let list = if sv == 1.0 { evani_procedural_lib::mist_recipe(&id) } else { evani_procedural_lib::fog_recipe(&id) };
        for (name, v) in list {
            set(&mut reg, &name, v);
        }
        drop(reg);
        g.style_for = recipe_key;
    }
    let (view, near, far, colour) = {
        let reg = world.res::<ParamRegistry>();
        (
            reg.f32(g.view).round(),
            reg.f32(g.near),
            reg.f32(g.far),
            reg.vec3(g.colour),
        )
    };
    let now = [view, near, far, colour[0], colour[1], colour[2], sv, style];
    if now != g.set_for {
        let mut reg = world.res_mut::<ParamRegistry>();
        let _ = evani_procedural::studio::apply(&mut reg);
        // A reference picture holds every effect (dev scene only).
        set(&mut reg, "aq.enabled", ParamValue::Bool(false));
        let (dir, col, int, amb, shadow) = match sub.light {
            // Soft overcast: light from high overhead, low, and a bright even
            // ambient; faint shadows only.
            Light::Overcast => ([0.15, 0.97, 0.2], [1.0, 1.0, 1.0], 1.1, [0.62, 0.63, 0.65], 0.25),
            // A high sun ahead, dimmed and turned warm brown by the dust.
            Light::Dust => ([0.1, 0.95, -0.3], [1.0, 0.72, 0.45], 0.6, [0.40, 0.28, 0.18], 0.15),
            // Behind the camera and to its right (the cubes' shadows fall left).
            Light::Sun => ([0.45, 0.55, 0.70], [1.0, 0.97, 0.92], 2.2, [0.35, 0.42, 0.55], 0.6),
            // Behind the camera and to its left (the blocks lit on their left).
            Light::SunLeft => ([-0.35, 0.85, 0.4], [1.0, 0.94, 0.86], 2.2, [0.35, 0.42, 0.55], 0.6),
            // Overcast from high overhead, a little toward the eye: the faces
            // toward it about 0.45 of the tops, as the Voxel fog's picture has them.
            Light::Overhead => ([0.15, 0.98, 0.30], [1.0, 1.0, 1.0], 1.1, [0.62, 0.63, 0.65], 0.25),
            // Overhead and a third toward the eye, over a low cold ambient:
            // the Gothic fog picture's three tones (a side about a fifth of
            // a top, a front about half).
            Light::Pen => (PEN_LIGHT.0, [1.0, 1.0, 1.0], PEN_LIGHT.1, PEN_LIGHT.2, 0.1),
            // High behind the eye over a cool ambient (the Gothic clouds').
            Light::Engraving => (ENGRAVING_LIGHT.0, [1.0, 1.0, 1.0], ENGRAVING_LIGHT.1, ENGRAVING_LIGHT.2, 0.15),
            // An even morning wash: the faces toward the eye a few tones
            // under the tops, the faintest shadows.
            Light::Wash => ([0.0, 0.9, 0.44], [1.0, 1.0, 1.0], 1.0, [0.95, 0.97, 1.0], 0.1),
        };
        set(&mut reg, "kit.proc_field.fogstage_sky.on", ParamValue::Bool(voxel_sky || gothic_sky || gothic_layers));
        // The Gothic cloud layers' graded sky keeps its own colours (the
        // other graded skies are set once, when their staging starts).
        if gothic_layers {
            set(&mut reg, "kit.proc_field.fogstage_sky.horizon", ParamValue::Color(GOTHIC_LAYERS_SKY_HORIZON));
            set(&mut reg, "kit.proc_field.fogstage_sky.fall", ParamValue::Vec3(GOTHIC_LAYERS_SKY_FALL));
        }
        set(&mut reg, "render.light.direction", ParamValue::Vec3(dir));
        set(&mut reg, "render.light.color", ParamValue::Color(col));
        set(&mut reg, "render.light.intensity", ParamValue::F32(int));
        set(&mut reg, "render.ambient", ParamValue::Color(amb));
        set(&mut reg, "fx.shadows.strength", ParamValue::F32(shadow));
        set(
            &mut reg,
            "look.stylizedpbr.pcss_light_deg",
            ParamValue::F32(25.0),
        );
        set(&mut reg, "look.stylizedpbr.env_spec", ParamValue::F32(0.05));
        set(&mut reg, "render.exposure", ParamValue::F32(0.85));
        // The sky behind the staging is the haze's colour (the fog's: all of
        // it), and the distance haze fades the ground and blocks into it.
        set(&mut reg, "render.clear_color", ParamValue::Color(colour));
        set(&mut reg, "render.sky.horizon", ParamValue::Color(colour));
        set(&mut reg, "render.sky.ground", ParamValue::Color(colour));
        set(&mut reg, "render.fog.color", ParamValue::Color(colour));
        if sv != 0.0 || g.set_for[6] > 0.0 {
            // Another effect's sky overhead (back to the fog: its colour again).
            let z = if sv == 0.0 { colour } else { sub.zenith };
            set(&mut reg, "render.sky.zenith", ParamValue::Color(z));
        }
        set(
            &mut reg,
            "look.stylizedpbr.haze_near",
            ParamValue::F32(near),
        );
        set(
            &mut reg,
            "look.stylizedpbr.haze_far",
            ParamValue::F32(far.max(near + 1.0)),
        );
        set(&mut reg, "fx.shadows.distance", ParamValue::F32(60.0));
        // The style's recipe for the effect (the library's own params, as a
        // game sets them).
        let recipe: &[(&str, f32)] = match (sub.asset, style as i32) {
            ("sky-volumetric-looking-clouds", 8) => VOXEL_CLOUDS,
            ("sky-volumetric-looking-clouds", 16) => GOTHIC_CLOUDS,
            _ => &[],
        };
        // The Gothic switch is the Gothic recipe's alone.
        if sub.asset == GOTHIC_STAGING.asset && style as i32 != 16 {
            set(&mut reg, "procedural.sky.volumetric_looking_clouds.gothic", ParamValue::F32(0.0));
        }
        for &(name, v) in recipe {
            set(&mut reg, name, ParamValue::F32(v));
        }
        drop(reg);
        g.set_for = now;
    }
    *world.res_mut::<FogStage>() = g;
    let with_asset = world.res::<ParamRegistry>().f32(g.asset) > 0.5;
    if let Some(mut s) = world.try_res_mut::<ProcScene>() {
        // The Gothic clouds' style, and back to Realism after them (every
        // other staging draws in the scene's default style, as before).
        if gothic_layers && s.style != GOTHIC_STYLE {
            s.style = GOTHIC_STYLE.to_string();
        } else if !gothic_layers && s.style == GOTHIC_STYLE {
            s.style = evani_procedural::REALISM.to_string();
        }
        let placed = s.placements.len() == 1
            && s.placements[0].feature == sub.asset
            && s.placements[0].position == sub.at
            && s.placements[0].scale == sub.scale;
        if with_asset && !placed {
            s.placements.clear();
            let i = s.place(sub.asset, sub.at);
            s.placements[i].scale = sub.scale;
        } else if !with_asset && !s.placements.is_empty() {
            s.placements.clear();
        }
    }
    // The look's neutral "stone" (the studio floors' material), tinted the
    // staging's one grey: blocks and ground alike, no texture of their own.
    let grey = RenderWorld::material(&world.res::<LookData>(), "stone");
    let mut rw = world.res_mut::<RenderWorld>();
    rw.camera = pose_for(sub, view);
    // Flat, featureless grey ground to the horizon.
    let mut f = MeshInstance::new(MeshId::PLANE, [0.0, 0.0, -1000.0]);
    f.scale = [4000.0, 1.0, 4000.0];
    f.material = grey;
    // The Gothic fog's ground is a shade darker than its blocks, and its
    // middle and far blocks stand corner-on.
    let gothic = std::ptr::eq(sub, &GOTHIC_FOG);
    // The Gothic cloud layers' ground is a shade darker than their blocks.
    f.color = if gothic {
        GOTHIC_FOG_GROUND
    } else if gothic_layers {
        GOTHIC_CLOUD_GROUND
    } else {
        sub.grey
    };
    if std::ptr::eq(sub, &GOTHIC_MIST) {
        let k = GOTHIC_MIST_GROUND;
        f.color = [sub.grey[0] * k, sub.grey[1] * k, sub.grey[2] * k, sub.grey[3]];
    }
    rw.draw_mesh(f);
    for (i, b) in sub.blocks.iter().enumerate() {
        let mut m = MeshInstance::new(MeshId::CUBE, [b.x, b.size[1] * 0.5, b.z]);
        m.scale = b.size;
        m.material = grey;
        m.color = sub.grey;
        if gothic {
            let turn = GOTHIC_FOG_TURNS.get(i).copied().unwrap_or(0.0);
            m.rotation = evani_render::math::quat_axis_angle([0.0, 1.0, 0.0], turn.to_radians());
        }
        rw.draw_mesh(m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The staging matches its reference wording (ref_classes.json
    /// `staged.show`) as the locked picture drew it: near cubes about 9 m
    /// away, the middle pair about 31 m, far pillars stepping back from 60 m
    /// to 250 m, every block in front of the camera and inside the 60 degree
    /// view.
    #[test]
    fn the_staging_is_near_middle_and_far_grey_blocks_in_view() {
        let b = blocks();
        let dist = |r: Row| {
            b.iter()
                .filter(|x| x.row == r)
                .map(|x| -x.z)
                .collect::<Vec<_>>()
        };
        assert!(dist(Row::Near).iter().all(|d| (8.0..=10.0).contains(d)));
        assert!(dist(Row::Middle).iter().all(|d| (28.0..=35.0).contains(d)));
        let far = dist(Row::Far);
        assert!(far.windows(2).all(|w| w[1] > w[0]) && far.len() == 9);
        assert!(far.first().is_some_and(|d| *d >= 55.0) && far.last().is_some_and(|d| *d >= 240.0));
        let half = 30.0_f32.to_radians().tan();
        for x in &b {
            assert!(
                x.z < 0.0 && x.x.abs() + x.size[0] * 0.5 < -x.z * half + 0.5,
                "{x:?} is outside the view"
            );
        }
        // the near pair: cubes of about a metre (as the picture drew them, a little lower than wide)
        assert!(
            b.iter()
                .filter(|x| x.row == Row::Near)
                .all(|x| x.size[0] == x.size[2] && (0.8..=1.0).contains(&x.size[1]) && (0.9..=1.0).contains(&x.size[0]))
        );
        assert!(
            b.iter()
                .filter(|x| x.row == Row::Far)
                .all(|x| x.size[1] == 6.0)
        );
        // no block hides another: their bearings from the eye are at least 2 degrees apart beyond the near pair
        let mut bearings: Vec<f32> = b
            .iter()
            .filter(|x| x.row != Row::Near)
            .map(|x| (x.x / -x.z).atan().to_degrees())
            .collect();
        bearings.sort_by(f32::total_cmp);
        assert!(
            bearings.windows(2).all(|w| w[1] - w[0] >= 2.0),
            "{bearings:?}"
        );
    }

    #[test]
    fn the_reference_view_is_at_eye_height_tilted_as_the_picture() {
        let p = pose(0.0);
        assert_eq!(p.eye[1], EYE);
        let tilt = ((p.eye[1] - p.target[1]) / (p.eye[2] - p.target[2]))
            .atan()
            .to_degrees();
        assert!((tilt - PITCH_DEG).abs() < 0.01, "{tilt}");
        // 60 degrees across at the other stagings' 1672 x 941 and at the fog's own picture.
        for (fov, [w, hgt]) in [(FOV_Y, [1672_u32, 941]), (p.fov_y_deg, FOG_SIZE)] {
            let h = 2.0
                * ((fov * 0.5).to_radians().tan() * w as f32 / hgt as f32)
                    .atan()
                    .to_degrees();
            assert!((h - 60.0).abs() < 0.3, "{h}");
        }
        assert_eq!((subject(0.0).size, p.fov_y_deg), (FOG_SIZE, FOG_FOV_Y));
        assert!(pose(1.0).eye[1] > EYE);
    }

    /// The staging is the catalogue's: ref_classes.json names this scene for
    /// the staged asset, and its wording has the same three distances.
    #[test]
    fn the_catalogue_names_this_staging() {
        let rc = include_str!("../../../../../catalog/procedural/ref_classes.json");
        assert!(rc.contains("\"engine_scene\": \"fogstage\""));
        for words in [
            "1 m cubes about 6 m away",
            "about 30 m away",
            "from about 80 m out to 300 m",
        ] {
            assert!(
                rc.contains(words),
                "ref_classes.json staged.show lacks {words:?}"
            );
        }
    }

    /// The fog is subject 0 and its staging, camera and light are as before
    /// the other effects joined (1.5.44); since column 77 its fog is the
    /// library asset alone, the look's haze off.
    #[test]
    fn the_fog_is_subject_zero_unchanged() {
        let f = subject(0.0);
        assert_eq!(f.asset, ASSET);
        assert_eq!(f.blocks, blocks().as_slice());
        assert_eq!(f.light, Light::Overcast);
        assert_eq!(pose_for(f, 0.0), pose(0.0));
        assert_eq!((f.at, f.scale), ([0.0, 0.0, 0.0], 1.0));
        assert_eq!((f.horizon, f.haze), (FOG, HAZE_OFF));
        const { assert!(HAZE_OFF[0] > 3000.0 && HAZE_OFF[1] > HAZE_OFF[0], "beyond the staging's ground") };
        assert!(subject(f32::NAN) == f && subject(-3.0) == f);
        assert_eq!(subject(99.0).asset, "effects-dust-clouds");
    }

    /// Every staged asset in the catalogue has its subject here, at its
    /// `scene_subject`, and every subject is a staged asset with its
    /// capture line naming that number.
    #[test]
    fn every_staged_asset_has_its_subject() {
        let rc = include_str!("../../../../../catalog/procedural/ref_classes.json");
        let lib = include_str!("../../../../../catalog/procedural/library.json");
        assert_eq!(rc.matches("\"scene_subject\": ").count(), SUBJECTS.len());
        assert_eq!(lib.matches("\"staging\": \"isolated\"").count(), SUBJECTS.len());
        for (i, s) in SUBJECTS.iter().enumerate() {
            let at = rc
                .find(&format!("  \"{}\": {{", s.asset))
                .unwrap_or_else(|| panic!("{} is not in ref_classes.json", s.asset));
            let entry = &rc[at..at + rc[at..].find("\n  \"").unwrap_or(rc.len() - at)];
            assert!(entry.contains(&format!("\"scene_subject\": {i},")), "{} is not scene_subject {i}", s.asset);
            if i > 0 {
                assert!(entry.contains(&format!("kit.proc_field.fogstage_subject {i},")), "{}'s capture line", s.asset);
            }
        }
    }

    /// Each effect's staging: near, middle and far rows, every block in front
    /// of the camera and inside its view, near rows lower than the eye, far
    /// ones farther and taller than the middle ones, and its camera at eye
    /// height with its picture's tilt (sky effects look up).
    #[test]
    fn every_effects_staging_is_in_view_and_in_rows() {
        for s in SUBJECTS {
            let rows = |r: Row| s.blocks.iter().filter(|x| x.row == r).collect::<Vec<_>>();
            let (n, m, f) = (rows(Row::Near), rows(Row::Middle), rows(Row::Far));
            assert!(n.len() == 2 && m.len() == 2 && f.len() >= 4, "{}", s.asset);
            let max_d = |v: &Vec<&Block>| v.iter().map(|x| -x.z).fold(0.0, f32::max);
            let min_d = |v: &Vec<&Block>| v.iter().map(|x| -x.z).fold(f32::MAX, f32::min);
            assert!(max_d(&n) < min_d(&m) && max_d(&m) < min_d(&f), "{}: rows out of order", s.asset);
            assert!(n.iter().all(|x| x.size[1] < EYE), "{}", s.asset);
            assert!(min_d(&f) > 40.0 && max_d(&f) < 3000.0, "{}", s.asset);
            let aspect = s.size[0] as f32 / s.size[1] as f32;
            let half = (s.fov_y * 0.5).to_radians().tan() * aspect;
            for x in s.blocks {
                assert!(x.z < 0.0 && x.x.abs() + x.size[0] * 0.5 < -x.z * half, "{}: {x:?} is outside the view", s.asset);
            }
            let p = pose_for(s, 0.0);
            assert_eq!(p.eye[1], EYE);
            let up = s.asset.contains("cloud") && s.asset.starts_with("sky-");
            assert!(if up { s.pitch_deg < -10.0 } else { s.pitch_deg.abs() < 6.0 }, "{}", s.asset);
            assert!((20.0..=3000.0).contains(&-s.at[2]) || s.asset == ASSET, "{}: placed in front of the camera", s.asset);
            assert!((1.0..=200.0).contains(&s.scale), "{}", s.asset);
        }
        // a sky effect's horizon in the bottom quarter, as its picture: the tilt is (horizon - centre) / focal
        for s in SUBJECTS.iter().filter(|s| s.pitch_deg < -10.0) {
            let below = (-s.pitch_deg).to_radians().tan() / (s.fov_y * 0.5).to_radians().tan();
            assert!((0.6..0.75).contains(&below), "{}: horizon at {below}", s.asset);
        }
    }

    /// The Voxel clouds' own staging (column 84, round 4): picked by the
    /// clouds' subject in style 8 only (the fog keeps its own Voxel staging),
    /// a 75 degree lens at the reference's 1408 x 768, the horizon 28% up
    /// from the bottom (552 px down), every block in view and in rows, the
    /// heap well out in front.
    #[test]
    fn the_voxel_clouds_have_their_own_staging() {
        assert!(std::ptr::eq(staging(4.0, 8.0), &VOXEL_STAGING));
        assert_eq!(staging(4.0, 24.0), subject(4.0));
        assert_eq!(staging(0.0, 8.0), staged(0.0, 8.0));
        assert_eq!(staging(0.0, 24.0), subject(0.0));
        let s = &VOXEL_STAGING;
        let aspect = s.size[0] as f32 / s.size[1] as f32;
        let half_y = (s.fov_y * 0.5).to_radians().tan();
        let h = 2.0 * (half_y * aspect).atan().to_degrees();
        assert!((h - 75.0).abs() < 0.2, "{h}");
        let below = (-s.pitch_deg).to_radians().tan() / half_y;
        let row = (1.0 + below) * 0.5 * s.size[1] as f32;
        assert!((row - 552.0).abs() < 2.0, "horizon at row {row}");
        let rows = |r: Row| s.blocks.iter().filter(|x| x.row == r).collect::<Vec<_>>();
        let (n, m, f) = (rows(Row::Near), rows(Row::Middle), rows(Row::Far));
        assert!(n.len() == 2 && m.len() == 2 && f.len() >= 20);
        let max_d = |v: &Vec<&Block>| v.iter().map(|x| -x.z).fold(0.0, f32::max);
        let min_d = |v: &Vec<&Block>| v.iter().map(|x| -x.z).fold(f32::MAX, f32::min);
        assert!(max_d(&n) < min_d(&m) && max_d(&m) < min_d(&f));
        for x in s.blocks {
            assert!(x.z < 0.0 && x.x.abs() + x.size[0] * 0.5 < -x.z * half_y * aspect, "{x:?} is outside the view");
        }
        assert!(-s.at[2] > 1000.0 && s.at[0] > 0.0, "the heap right of the middle, well out");
        assert_eq!(s.light, Light::SunLeft);
    }

    /// The sky pass alone.
    #[cfg(feature = "fogstage")]
    struct Sky;
    #[cfg(feature = "fogstage")]
    impl evani_core::plugin::KitPlugin for Sky {
        fn name(&self) -> &'static str {
            "proc_field"
        }
        fn build(&self, kit: &mut PluginContext) -> Result<(), PluginError> {
            build(kit)
        }
    }

    /// The gate for a kit with game passes: the Voxel clouds' sky pass is
    /// accepted and its whole WGSL module compiles.
    #[cfg(feature = "fogstage")]
    #[test]
    fn the_sky_pass_checks_clean() {
        let mut a = evani_core::App::new("t")
            .with_module(evani_render::RenderModule::new())
            .with_kit(Sky);
        a.start();
        assert_eq!(game_pass::check(&a.world), Ok(1));
    }

    /// The Voxel fog has its own staging (its own picture's layout): the fog
    /// asset at the eye, level, near cubes ~8 m, the middle pair ~28 m and six
    /// 6 m pillars stepping back from 50 m to 210 m, all in view; every other
    /// subject and style keeps its staging.
    #[test]
    fn the_gothic_cloud_layers_have_their_own_staging() {
        // Subject 3 in style 16; every other pair keeps its staging.
        let g = staging(3.0, 16.0);
        assert!(std::ptr::eq(g, &GOTHIC_LAYERS) && std::ptr::eq(staged(3.0, 16.0), &GOTHIC_LAYERS));
        assert_eq!(staging(3.0, 24.0), subject(3.0));
        assert!(std::ptr::eq(staged(0.0, 16.0), &GOTHIC_FOG), "the Gothic fog has its own (column 180)");
        assert!(std::ptr::eq(staging(4.0, 8.0), &VOXEL_STAGING));
        assert_eq!((g.asset, g.size, g.light), ("sky-cloud-layers", [1672, 941], Light::Engraving));
        // A deck based ~1 km up (the asset's 8 m height at 125 times), over
        // the eye's foot so its clearing is overhead.
        assert!((8.0 * g.scale - 1000.0).abs() < 1.0 && g.at == [0.0; 3]);
        // 75 degrees across at the picture's size, the horizon on its row 749
        // of 941 (tilted up 14.3 degrees).
        let aspect = 1672.0 / 941.0;
        let fov_h = 2.0 * ((g.fov_y * 0.5).to_radians().tan() * aspect).atan().to_degrees();
        assert!((fov_h - 75.0).abs() < 0.2, "{fov_h}");
        let row = 470.5 + (-g.pitch_deg).to_radians().tan() * 470.5 / (g.fov_y * 0.5).to_radians().tan();
        assert!((row - 749.0).abs() < 2.0, "{row}");
        assert_eq!(pose_for(g, 0.0).eye[1], EYE);
        // Near cubes ~16 m, the middle pair ~71 m, far pillars 445 m to 2 km,
        // all in front, inside the view and below the clouds.
        let d = |r: Row| g.blocks.iter().filter(|x| x.row == r).map(|x| -x.z).collect::<Vec<_>>();
        assert!(d(Row::Near).len() == 2 && d(Row::Near).iter().all(|z| (15.0..18.0).contains(z)));
        assert!(d(Row::Middle).len() == 2 && d(Row::Middle).iter().all(|z| (65.0..80.0).contains(z)));
        assert!(d(Row::Far).iter().all(|z| (400.0..2100.0).contains(z)) && d(Row::Far).len() >= 14);
        let half = (fov_h * 0.5).to_radians().tan();
        for x in g.blocks {
            assert!(x.z < 0.0 && x.x.abs() + x.size[0] < -x.z * half && x.size[1] < 40.0, "{x:?}");
        }
        // The ground a shade darker than the blocks.
        const { assert!(GOTHIC_CLOUD_GROUND[1] < GOTHIC_CLOUD_GREY[1] && GOTHIC_LAYERS_SKY_HORIZON[0] > GOTHIC_LAYERS_SKY_ZENITH[0]) };
    }

    #[test]
    fn the_gothic_mist_has_its_own_staging() {
        let g = staging(1.0, 16.0);
        assert!(std::ptr::eq(g, &GOTHIC_MIST));
        assert_eq!((g.asset, g.size, g.fov_y), ("sky-ground-mist", [1672, 941], FOV_Y));
        assert_eq!(*staging(1.0, 24.0), SUBJECTS[1], "the ground mist keeps its staging in every other style");
        assert!(std::ptr::eq(staging(0.0, 16.0), &GOTHIC_FOG), "the fog keeps its own (its Gothic staging, column 180)");
        let rows = |r: Row| g.blocks.iter().filter(|b| b.row == r).count();
        assert_eq!((rows(Row::Near), rows(Row::Middle)), (2, 2));
        assert!(rows(Row::Far) >= 6);
        // The near cubes ~1 m about 6 to 9 m out; the middle pair 2 m and 4 m
        // about 24 to 30 m out; the far pillars 6 m, from ~70 m to ~370 m.
        for b in g.blocks {
            let d = -b.z;
            match b.row {
                Row::Near => assert!((6.0..10.0).contains(&d) && (b.size[1] - 1.0).abs() < 0.1, "{b:?}"),
                Row::Middle => assert!((22.0..32.0).contains(&d), "{b:?}"),
                Row::Far => assert!((60.0..400.0).contains(&d) && b.size[1] == 6.0, "{b:?}"),
            }
        }
        // Every block in view at the reference camera (inside 60 degrees across).
        for b in g.blocks {
            assert!((b.x / -b.z).abs() < (30f32).to_radians().tan(), "{b:?}");
        }
    }

    #[test]
    fn the_voxel_fog_has_its_own_staging() {
        let v = staged(0.0, 8.0);
        assert_eq!((v.asset, v.at, v.scale, v.haze), (ASSET, [0.0; 3], 1.0, HAZE_OFF));
        assert_eq!((v.size, v.fov_y, v.light), ([1672, 941], FOV_Y, Light::Overhead));
        assert!(v.pitch_deg.abs() < 0.5 && v.grey != GREY);
        assert_eq!(staged(0.0, 24.0), subject(0.0));
        assert_eq!(staged(4.0, 8.0), subject(4.0));
        let d = |r: Row| v.blocks.iter().filter(|x| x.row == r).map(|x| -x.z).collect::<Vec<_>>();
        assert!(d(Row::Near).len() == 2 && d(Row::Near).iter().all(|z| (7.0..9.0).contains(z)));
        assert!(d(Row::Middle).len() == 2 && d(Row::Middle).iter().all(|z| (25.0..32.0).contains(z)));
        let far = d(Row::Far);
        assert!(far.len() == 6 && far.windows(2).all(|w| w[1] > w[0]) && far[0] > 45.0 && far[5] > 200.0, "{far:?}");
        assert!(v.blocks.iter().filter(|x| x.row == Row::Far).all(|x| x.size[1] == 6.0));
        let half = (v.fov_y * 0.5).to_radians().tan() * 1672.0 / 941.0;
        for x in v.blocks {
            assert!(x.z < 0.0 && x.x.abs() + x.size[0] * 0.5 < -x.z * half, "{x:?} is outside the view");
        }
        assert_eq!(pose_for(v, 0.0).eye[1], EYE);
    }

    /// The Gothic fog has its own staging (its own picture's layout): the fog
    /// asset at the eye, level, 60 degrees across at 1672 x 941, near cubes
    /// ~7 m out and square to the eye, the middle pair ~20 m and six 6 m
    /// pillars stepping back from 46 m to 800 m, corner-on, all in view and
    /// none hiding another; every other subject and style keeps its staging.
    #[test]
    fn the_gothic_fog_has_its_own_staging() {
        let g = staged(0.0, 16.0);
        assert!(std::ptr::eq(g, &GOTHIC_FOG) && std::ptr::eq(staging(0.0, 16.0), &GOTHIC_FOG));
        assert_eq!((g.asset, g.at, g.scale, g.haze), (ASSET, [0.0; 3], 1.0, HAZE_OFF));
        assert_eq!((g.size, g.fov_y, g.light, g.pitch_deg), ([1672, 941], FOV_Y, Light::Pen, 0.0));
        assert_eq!(staged(0.0, 24.0), subject(0.0));
        assert_eq!(staged(0.0, 8.0), &VOXEL_FOG);
        assert_eq!(staged(4.0, 16.0), subject(4.0));
        assert_eq!(g.blocks.len(), GOTHIC_FOG_TURNS.len());
        let d = |r: Row| g.blocks.iter().filter(|x| x.row == r).map(|x| -x.z).collect::<Vec<_>>();
        assert!(d(Row::Near).len() == 2 && d(Row::Near).iter().all(|z| (7.0..9.0).contains(z)));
        assert!(d(Row::Middle).len() == 2 && d(Row::Middle).iter().all(|z| (19.0..23.0).contains(z)));
        let far = d(Row::Far);
        assert!(far.len() == 6 && far.windows(2).all(|w| w[1] > w[0]) && far[0] > 40.0 && far[5] > 300.0, "{far:?}");
        assert!(g.blocks.iter().filter(|x| x.row == Row::Far).all(|x| x.size[1] == 6.0));
        // The near pair square to the eye, lower than it; the rest corner-on.
        for (x, turn) in g.blocks.iter().zip(GOTHIC_FOG_TURNS) {
            assert_eq!(turn == 0.0, x.row == Row::Near, "{x:?}");
            assert!(turn.abs() <= 45.0 && (x.row != Row::Near || x.size[1] < EYE));
        }
        // In view (a turned box reaches half its diagonal), and no block
        // behind another: their bearings at least 2 degrees apart past the
        // near pair.
        let half = (g.fov_y * 0.5).to_radians().tan() * 1672.0 / 941.0;
        for x in g.blocks {
            assert!(x.z < 0.0 && x.x.abs() + x.size[0] * 0.71 < -x.z * half, "{x:?} is outside the view");
        }
        let mut bearings: Vec<f32> = g.blocks.iter().filter(|x| x.row != Row::Near).map(|x| (x.x / -x.z).atan().to_degrees()).collect();
        bearings.sort_by(f32::total_cmp);
        assert!(bearings.windows(2).all(|w| w[1] - w[0] >= 2.0), "{bearings:?}");
        assert_eq!(pose_for(g, 0.0).eye[1], EYE);
        // A cold grey, the ground a shade darker than the blocks.
        const { assert!(GOTHIC_FOG_GREY[2] > GOTHIC_FOG_GREY[0] && GOTHIC_FOG_GROUND[1] < GOTHIC_FOG_GREY[1]) };
        const { assert!(PEN_LIGHT.0[0] == 0.0 && PEN_LIGHT.0[1] > PEN_LIGHT.0[2] && PEN_LIGHT.0[2] > 0.0, "overhead, a little toward the eye, neither side favoured") };
    }

    /// Smoke and steam leave the top of the source pillar; the dust cloud
    /// bursts at its foot.
    #[test]
    fn plumes_start_at_the_source_pillar() {
        for s in SUBJECTS.iter().filter(|s| s.asset.starts_with("effects-")) {
            let src = s.blocks.iter().filter(|x| x.row == Row::Middle).min_by(|a, b| a.size[1].total_cmp(&b.size[1]));
            let src = src.copied().unwrap_or(s.blocks[0]);
            assert!((s.at[0] - src.x).abs() < 0.2 && (s.at[2] - src.z).abs() < 1.0, "{}", s.asset);
            let want = if s.asset == "effects-dust-clouds" { 0.0 } else { src.size[1] };
            assert!((s.at[1] - want).abs() < 0.01, "{}", s.asset);
        }
    }

    /// The Gothic clouds (style 16) get their own staging, solved from their
    /// own picture (near cubes ~20 m, middle pillars ~112 m, a far line right
    /// across the horizon 2 km out, all in view), and their recipe switches
    /// the library's Gothic ink-and-wash drawing on; every other style of the
    /// clouds keeps its own staging.
    #[test]
    fn the_gothic_clouds_have_their_own_staging_and_recipe() {
        assert!(std::ptr::eq(staging(4.0, 16.0), &GOTHIC_STAGING));
        assert!(std::ptr::eq(staging(4.0, 8.0), &VOXEL_STAGING));
        assert!(!std::ptr::eq(staging(4.0, 24.0), &GOTHIC_STAGING));
        assert!(!std::ptr::eq(staging(0.0, 16.0), &GOTHIC_STAGING));
        let s = &GOTHIC_STAGING;
        assert_eq!((s.asset, s.size), ("sky-volumetric-looking-clouds", [1672, 941]));
        let half = (s.fov_y * 0.5).to_radians().tan() * s.size[0] as f32 / s.size[1] as f32;
        // The near and middle blocks in view; the far line runs on past both
        // edges of the frame, as the picture's does.
        for b in s.blocks.iter().filter(|b| b.row != Row::Far) {
            assert!(b.z < 0.0 && b.x.abs() < -b.z * half, "{b:?} is outside the view");
        }
        let far_x = s.blocks.iter().filter(|b| b.row == Row::Far).map(|b| b.x / -b.z);
        assert!(far_x.clone().fold(f32::MAX, f32::min) < -half && far_x.fold(f32::MIN, f32::max) > half);
        let d = |r: Row| s.blocks.iter().filter(|b| b.row == r).map(|b| -b.z).collect::<Vec<_>>();
        assert!(d(Row::Near).len() == 2 && d(Row::Near).iter().all(|z| (18.0..24.0).contains(z)));
        assert!(d(Row::Middle).len() == 2 && d(Row::Middle).iter().all(|z| (100.0..200.0).contains(z)));
        assert!(d(Row::Far).len() > 40 && d(Row::Far).iter().all(|z| (*z - 2000.0).abs() < 1.0));
        let v = |n: &str| GOTHIC_CLOUDS.iter().find(|(k, _)| k.ends_with(n)).map(|(_, v)| *v);
        assert_eq!((v(".gothic"), v(".voxel")), (Some(1.0), Some(0.0)));
        assert!(v(".field").is_some_and(|f| f > 0.0));
    }
}
