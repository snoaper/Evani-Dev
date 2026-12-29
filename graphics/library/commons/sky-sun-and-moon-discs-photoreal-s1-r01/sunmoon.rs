//! The sun and moon discs' photoreal recipe (Asset Studio column 38,
//! 2026-11-08): evani-material-proc's sky dome with its `sky-discs` part
//! (which this asset turns on): the sun as a small limb-darkened disc at its
//! true size (0.53 degrees) with the haze's bright aureole round it, and the
//! moon at its true size (0.52 degrees) lit by the sun, so its phase follows
//! from where the two stand (a thin pale crescent close to a low sun).
//!
//! The recipe's sky is a clear golden hour just before sunset: warm orange
//! at the horizon under the sun, fading through a pale band to a soft blue
//! overhead, no clouds. A game that lists `sky-sun-and-moon-discs` and
//! installs the dome (`evani_material_proc::ProcWorld::sky_only` for the
//! dome alone, or any scene with the look's `sky` material) starts it with
//! [`photoreal_sky`] and [`photoreal`], or applies the recipe to the live
//! params with [`apply_photoreal`]. The moon's place is the game's: set
//! `sky.moon_elevation` / `sky.moon_azimuth` (or [`moon_above_sun`]).
//! Nothing here is viewer-only: these are the dome's own `sky.*` params.

use evani_core::params::{ParamRegistry, ParamValue};
use evani_material_proc::SkyDiscs;
use evani_material_proc::sky::{CloudHorizon, CloudVolume, SkyGlow, SkyParams};

/// The golden-hour clear sky the discs are shown in. Fitted to the
/// reference photograph's colours (round 2: 230 boxes from the zenith to
/// the skyline through the dome's own model, the discs' part and the
/// photoreal look's daylight tone curve and grade, then measured in the
/// rendered scene: 7 levels RMS over 190 sky boxes (round 3: the tint's
/// blue down as the warmth became a narrow band; round 1: 13); the
/// dome's default params blow out to white round a low sun): a hazy sky
/// (turbidity 8) with no aerosol glow of the model's own, a blue scattered
/// light deepening towards the zenith, the orange carried by the discs'
/// aureole and the low sun's warmth (`photoreal`).
///
/// Column 73 (2026-11-11): fitted again with the discs' new parts, by a
/// damped least-squares fit on real captures of the scene (27 values, 652
/// boxes: the whole sky, the band along the skyline and a fan round the
/// sun) under the recipe's own grade ([`GRADE_SATURATION`]): 3.3 levels
/// RMS over the 190 sky boxes, measured on round 1's picture (6.7 before).
///
/// Column 73's new run (2026-11-11): fitted once more with the horizon's
/// haze on (28 values, 849 boxes: the same three sets and the lowest two
/// and a half degrees of the sky in fine rows): 2.7 levels RMS over the 190
/// sky boxes, the row along the skyline 3.5 (7.3 before).
///
/// Column 114 (2026-11-25, the locked reference, 800 x 450): fitted again
/// with [`photoreal`] by two damped least-squares passes on real captures
/// (17 values: 800 sky boxes, 296 along the skyline, a 192-point fan round
/// the sun and the 13 bands from the zenith down): the sky's red tint a
/// little lower and its zenith a little less deep, the glow under the sun
/// keeping more of the sun's own colour, a touch less haze on the skyline.
/// 2.89 levels RMS over the sky boxes (2.98 before) and 5.9 over the fan
/// round the sun (6.8).
pub fn photoreal_sky() -> SkyParams {
    SkyParams {
        turbidity: 8.85,
        rayleigh: 2.084,
        mie_coefficient: 0.0,
        mie_directional_g: 0.37,
        cloud_coverage: 0.0,
        cloud_density: 0.0,
        brightness: 2.797,
        sun_disc: true,
        horizon: CloudHorizon {
            tint: [1.149, 0.828, 1.143],
            deep: 0.922,
            volume: CloudVolume { on: false, ..CloudVolume::default() },
            ..CloudHorizon::default()
        },
        ..SkyParams::default()
    }
}

/// The discs: true sizes, a gently limb-darkened sun a few times brighter
/// than white (`disc_bright` 0.01; round 4) whose middle burns out white
/// (`core`) and whose soft edge runs through yellow into the haze's aureole (fitted with the sky: its core
/// falling off over 0.8 degrees, its skirt, 20 percent of it, over 2.9: round 4, the glow gathered at the sun),
/// the low sun's full warmth along the skyline under the sun, a bell over
/// the lowest dozen degrees, and to about a third 30 degrees round from
/// the sun (blue gone, green to 65 percent: an orange band along the
/// skyline, deepest at the sun, no yellow lobe over it; round 3), a pale
/// moon about as bright as the sky round it (round 4: 2.0, a faint arc), faint maria and a trace of earthshine (its dark side lost in the
/// daylight, as a real daytime moon's), sampled over a 60 degree view's
/// pixel on a 1672 wide picture (a game sets `sky.disc_pixel` to its own).
///
/// Column 73: the sun a clean white disc about 0.7 of its size across
/// with a thin soft yellow edge, no yellow ring (a dim disc, `disc_bright`
/// 0.002, under a strong white core); its aureole a flattened oval of the
/// low sun's own deep orange (`skirt_flat`, `glow_sun`) with a faint broad
/// lobe a dozen degrees wide (`broad`); a fifth of the warmth all round
/// the skyline (`warmth_round`: a dull orange horizon away from the sun,
/// not the dome's mauve); the moon drawn by its lit strip's exact share of
/// each pixel, a crisp thin arc (`moon_soft` 0.85) whose horns fade a
/// little early (`moon_horns`), its dark side all but lost in the
/// daylight; a fine grain (`grain`) in place of the gradients' bands.
///
/// Column 73's new run: the horizon's haze is on (`haze`, a bell under two
/// degrees tall): the lowest sky is no longer the darkest and most
/// saturated, it dulls to a dusky mauve-grey band over the land away from
/// the sun (`haze_tint`) and a rose red one under it (`haze_sun`, within a
/// few degrees of the sun: the dust lit from behind), apart from the orange
/// glow above; the glow keeps a share of the sun's own colour below the
/// sun too (`glow_low`); the warmth and glow are a little uneven from
/// bearing to bearing (`uneven`: slow swells, so the broad gradients are
/// not quite regular, a little more glow to the right of the sun in the
/// recipe's own view); the crescent's horns reach nearly to the ends of
/// its limb (`moon_horns` 0.1, was 0.4: its tips were short).
///
/// Column 114: the sun's white middle a little smaller and fading into the
/// rim over half the radius either side (`core_size` 0.45, `core_soft`
/// 0.5): white, then cream, pale yellow and orange, as the reference's
/// burnt-out sun, where it was a white disc with a yellow ring (the disc's
/// 13 x 13 boxes at the reference's scale 10.9 levels RMS against it, 15.1
/// before); the glow and warmth fitted again with [`photoreal_sky`].
pub fn photoreal() -> SkyDiscs {
    SkyDiscs {
        on: true,
        sun_size: 0.53,
        limb: 0.6,
        glow: 21.22,
        glow_width: 1.148,
        skirt: 2.5,
        skirt_share: 0.248,
        skirt_flat: 2.28,
        glow_sun: 0.6,
        pixel: 0.036,
        core: 0.3,
        core_size: 0.45,
        disc_bright: 0.002,
        warmth: 1.0,
        warmth_height: 0.123,
        warmth_sun: 1.0,
        warmth_round: 0.203,
        warm_green: 0.575,
        warm_blue: 0.0,
        grain: 0.05,
        moon: true,
        moon_elevation: 25.0,
        moon_azimuth: 0.0,
        moon_size: 0.52,
        moon_bright: 2.8,
        earthshine: 0.001,
        maria: 0.25,
        moon_tilt: 0.0,
        moon_phase: 0.0,
        moon_soft: 0.85,
        moon_horns: 0.1,
        haze: 0.506,
        haze_height: 0.0284,
        haze_tint: [0.175, 0.108, 0.089],
        broad: 0.0096,
        broad_width: 11.77,
        glow_low: 0.524,
        uneven: 0.25,
        haze_sun: [1.9, 0.07, 0.0],
        haze_sun_width: 2.45,
        voxel: 0.0,
        moon_tint: [1.0; 3],
        glow_tint: [1.0; 3],
        core_soft: PHOTOREAL_CORE_SOFT,
    }
}

/// The photoreal sun's white core fades into its yellow rim over this much
/// of the radius either side (`sky.disc_core_soft`; column 114, 2026-11-25:
/// the reference's burnt-out middle runs into the rim through cream and
/// pale yellow, where an eighth drew a white disc with a yellow ring).
pub const PHOTOREAL_CORE_SOFT: f32 = 0.5;

/// `(elevation, azimuth)` in degrees of a moon `elongation` degrees from the
/// sun, straight above it on the sky (the evening crescent's place).
pub fn moon_above_sun(sun_elevation: f32, sun_azimuth: f32, elongation: f32) -> (f32, f32) {
    ((sun_elevation + elongation).min(90.0), sun_azimuth)
}

/// The Voxel art style's sky (Asset Studio column 85, 2026-11-22): the
/// same clear golden hour as [`photoreal_sky`], its reference a cleaner,
/// evener gradient (orange along the whole skyline, a soft blue overhead)
/// with no dusky haze band. Only the discs differ in substance ([`voxel`]).
///
/// Round 3 (2026-11-24, the column's locked reference): fitted by a damped
/// least-squares fit on real captures of the scene (27 values, 384 sky
/// boxes and a 50-point fan round the sun, two passes) to the reference's
/// clean gradient: a periwinkle blue overhead (less deepening at the
/// zenith, a little more blue scattering), a soft mauve through the
/// middle and an even orange along the skyline: 11.8 levels RMS over the
/// sky boxes (round 2's sky: 26.6).
pub fn voxel_sky() -> SkyParams {
    SkyParams {
        rayleigh: 2.266,
        brightness: 2.739,
        horizon: CloudHorizon {
            tint: [1.296, 0.73, 1.062],
            deep: 0.868,
            volume: CloudVolume { on: false, ..CloudVolume::default() },
            // The sky deepening away from the sun as the recipe was fitted
            // and drawn (column 114): until then the dome read its glow
            // record from the discs' voxel record, so this sky deepened by
            // its block size (2) on the side away from the sun. Set here it
            // draws the same, now that the record is read where it lies.
            glow: SkyGlow { away: VOXEL_BLOCK, ..SkyGlow::default() },
            ..CloudHorizon::default()
        },
        ..photoreal_sky()
    }
}

/// The Voxel art style's discs (Asset Studio column 85, 2026-11-22): a
/// small clean sun at its true size, a white middle with a pale cream rim
/// (no burnt-out white blot), its glow a tight bright yellow-orange halo
/// fading into a broad warm aureole that lights the sky round it; the moon
/// a thin, crisp, pale crescent high up, lit on its right with its horns
/// pointing up-left, a little larger than the real moon as the style's
/// reference draws it, and no dusky haze band along the skyline (the
/// style's sky is a clean gradient). The dome's own `sky.*` params, as
/// [`photoreal`]'s.
///
/// Round 3 (the column's locked reference): the sun drawn as the reference
/// draws it, a cream-white stepped disc about a degree across in a round,
/// wide yellow-to-orange glow (the glow's skirt flatter and more of the low
/// sun's own colour, no yellow column over it; fitted with the sky, the
/// glow 14.9 levels RMS over the fan round the sun, round 2's: 58.5); the
/// moon a warm cream crescent in 2 pixel blocks, larger and thicker, lit on
/// its lower right; a thin warm band of haze over the skyline. (Round 3 also
/// tried a switch drawing each of the moon's blocks wholly lit or dark, kept
/// in the last slot of the discs' last record: any value but 0 there changed
/// the whole sky's warmth and dropped the skyline haze on the GPU, even with
/// the blocks off (cause not found), so it was dropped. Column 114 found
/// it: the dome read its glow and low band records from the discs' last two
/// records, and that slot was the low band's height. The dome now reads its
/// own records, and the slot is the sun's core fade, 0 here.)
pub fn voxel() -> SkyDiscs {
    SkyDiscs {
        sun_size: VOXEL_SUN_SIZE,
        core: 0.8,
        core_size: 0.85,
        limb: 0.35,
        glow: 55.26,
        glow_width: 0.522,
        skirt: 2.987,
        skirt_share: 0.133,
        skirt_flat: 2.521,
        glow_sun: 0.321,
        broad: 0.0105,
        broad_width: 14.82,
        warmth: 0.749,
        warmth_height: 0.209,
        warmth_sun: 0.9825,
        warmth_round: 0.273,
        warm_green: 0.832,
        warm_blue: 0.0415,
        haze: 0.124,
        haze_height: 0.03,
        haze_tint: [0.45, 0.17, 0.08],
        glow_low: 0.169,
        uneven: 0.093,
        moon_size: VOXEL_MOON_SIZE,
        moon_bright: 1.4,
        moon_soft: 0.7,
        moon_horns: 0.25,
        voxel: VOXEL_BLOCK,
        moon_tint: [1.27, 0.91, 0.98],
        glow_tint: [1.0, 1.639, 1.854],
        // The core's fade as it was fitted (an eighth of the radius).
        core_soft: 0.0,
        ..photoreal()
    }
}

/// The Voxel reference's sun disc (degrees): the locked reference draws a
/// 27 pixel cream-white disc on a 60 degree view (0.97 degrees, about twice
/// the real sun), so the style's sun is drawn at that size.
pub const VOXEL_SUN_SIZE: f32 = 0.97;
/// The Voxel reference's crescent: its horns 34 pixels apart on a 60
/// degree view (1.22 degrees); 1.4 draws it at the picture's size once
/// its horns fade (best overlap with the reference's crescent of 1.15,
/// 1.25, 1.35, 1.4 and 1.5).
pub const VOXEL_MOON_SIZE: f32 = 1.4;
/// Its crescent's lit side, turned from the true sun direction (the sun
/// low to its lower left) to its lower right, and its thickness (degrees,
/// `sky.moon_tilt` / `sky.moon_phase`; chosen from -100, -108 and -116 by
/// 45 to 70 on the crescent's overlap with the reference's).
pub const VOXEL_MOON_TILT: f32 = -108.0;
pub const VOXEL_MOON_PHASE: f32 = 55.0;
/// The Voxel recipe's block size (pixels): the discs' outlines and the
/// crescent's horns step in 2 pixel squares, as the style draws its edges.
pub const VOXEL_BLOCK: f32 = 2.0;
/// The sun's elevation the Voxel recipe was fitted at (degrees): its
/// reference's sun stands 1.8 degrees over the skyline.
pub const VOXEL_SUN_ELEVATION: f32 = 1.84;

/// The Voxel recipe as `(param, value)` pairs (the dome's `sky.*` params).
pub fn voxel_params() -> Vec<(&'static str, ParamValue)> {
    params_of(&voxel_sky(), &voxel())
}

/// Set the dome's live params to the Voxel recipe (the moon's place is left
/// as it is). Returns the params this build doesn't have.
pub fn apply_voxel(reg: &mut ParamRegistry) -> Vec<&'static str> {
    apply_pairs(reg, voxel_params())
}

/// The recipe as `(param, value)` pairs (the dome's `sky.*` params).
pub fn photoreal_params() -> Vec<(&'static str, ParamValue)> {
    params_of(&photoreal_sky(), &photoreal())
}

/// A sky and its discs as `(param, value)` pairs (the dome's `sky.*` params).
fn params_of(s: &SkyParams, d: &SkyDiscs) -> Vec<(&'static str, ParamValue)> {
    let f = s.floats();
    let names = [
        "sky.turbidity",
        "sky.rayleigh",
        "sky.mie_coefficient",
        "sky.mie_directional_g",
        "sky.cloud_scale",
        "sky.cloud_speed",
        "sky.cloud_coverage",
        "sky.cloud_density",
        "sky.cloud_elevation",
        "sky.brightness",
    ];
    let mut out: Vec<(&'static str, ParamValue)> = names.into_iter().zip(f).map(|(n, v)| (n, ParamValue::F32(v))).collect();
    out.push(("sky.sun_disc", ParamValue::Bool(s.sun_disc)));
    out.push(("sky.tint", ParamValue::Color(s.horizon.tint)));
    out.push(("sky.zenith_deep", ParamValue::F32(s.horizon.deep)));
    out.push(("sky.away_deep", ParamValue::F32(s.horizon.glow.away)));
    out.push(("sky.cloud_volume", ParamValue::Bool(s.horizon.volume.on)));
    out.push(("sky.discs", ParamValue::Bool(d.on)));
    out.push(("sky.moon", ParamValue::Bool(d.moon)));
    out.push(("sky.disc_size", ParamValue::F32(d.sun_size)));
    out.push(("sky.disc_limb", ParamValue::F32(d.limb)));
    out.push(("sky.disc_glow", ParamValue::F32(d.glow)));
    out.push(("sky.disc_glow_width", ParamValue::F32(d.glow_width)));
    out.push(("sky.disc_skirt", ParamValue::F32(d.skirt)));
    out.push(("sky.disc_skirt_share", ParamValue::F32(d.skirt_share)));
    out.push(("sky.disc_skirt_flat", ParamValue::F32(d.skirt_flat)));
    out.push(("sky.disc_glow_sun", ParamValue::F32(d.glow_sun)));
    out.push(("sky.disc_pixel", ParamValue::F32(d.pixel)));
    out.push(("sky.disc_core", ParamValue::F32(d.core)));
    out.push(("sky.disc_core_size", ParamValue::F32(d.core_size)));
    out.push(("sky.disc_bright", ParamValue::F32(d.disc_bright)));
    out.push(("sky.horizon_warmth", ParamValue::F32(d.warmth)));
    out.push(("sky.horizon_warmth_height", ParamValue::F32(d.warmth_height)));
    out.push(("sky.horizon_warmth_sun", ParamValue::F32(d.warmth_sun)));
    out.push(("sky.horizon_warmth_round", ParamValue::F32(d.warmth_round)));
    out.push(("sky.horizon_warm_green", ParamValue::F32(d.warm_green)));
    out.push(("sky.horizon_warm_blue", ParamValue::F32(d.warm_blue)));
    out.push(("sky.grain", ParamValue::F32(d.grain)));
    out.push(("sky.moon_tilt", ParamValue::F32(d.moon_tilt)));
    out.push(("sky.moon_phase", ParamValue::F32(d.moon_phase)));
    out.push(("sky.moon_soft", ParamValue::F32(d.moon_soft)));
    out.push(("sky.moon_horns", ParamValue::F32(d.moon_horns)));
    out.push(("sky.horizon_haze", ParamValue::F32(d.haze)));
    out.push(("sky.horizon_haze_height", ParamValue::F32(d.haze_height)));
    out.push(("sky.horizon_haze_red", ParamValue::F32(d.haze_tint[0])));
    out.push(("sky.horizon_haze_green", ParamValue::F32(d.haze_tint[1])));
    out.push(("sky.horizon_haze_blue", ParamValue::F32(d.haze_tint[2])));
    out.push(("sky.disc_broad", ParamValue::F32(d.broad)));
    out.push(("sky.disc_broad_width", ParamValue::F32(d.broad_width)));
    out.push(("sky.disc_glow_low", ParamValue::F32(d.glow_low)));
    out.push(("sky.uneven", ParamValue::F32(d.uneven)));
    out.push(("sky.horizon_haze_sun_red", ParamValue::F32(d.haze_sun[0])));
    out.push(("sky.horizon_haze_sun_green", ParamValue::F32(d.haze_sun[1])));
    out.push(("sky.horizon_haze_sun_blue", ParamValue::F32(d.haze_sun[2])));
    out.push(("sky.horizon_haze_sun_width", ParamValue::F32(d.haze_sun_width)));
    out.push(("sky.disc_voxel", ParamValue::F32(d.voxel)));
    out.push(("sky.moon_tint_red", ParamValue::F32(d.moon_tint[0])));
    out.push(("sky.moon_tint_green", ParamValue::F32(d.moon_tint[1])));
    out.push(("sky.moon_tint_blue", ParamValue::F32(d.moon_tint[2])));
    out.push(("sky.disc_glow_tint_red", ParamValue::F32(d.glow_tint[0])));
    out.push(("sky.disc_glow_tint_green", ParamValue::F32(d.glow_tint[1])));
    out.push(("sky.disc_glow_tint_blue", ParamValue::F32(d.glow_tint[2])));
    out.push(("sky.disc_core_soft", ParamValue::F32(d.core_soft)));
    out.push(("sky.moon_size", ParamValue::F32(d.moon_size)));
    out.push(("sky.moon_bright", ParamValue::F32(d.moon_bright)));
    out.push(("sky.moon_earthshine", ParamValue::F32(d.earthshine)));
    out.push(("sky.moon_maria", ParamValue::F32(d.maria)));
    out
}

/// Set the dome's live params to the recipe (the moon's place is left as
/// it is). Returns the params this build doesn't have (none when the dome
/// is installed).
pub fn apply_photoreal(reg: &mut ParamRegistry) -> Vec<&'static str> {
    apply_pairs(reg, photoreal_params())
}

/// Set each `(param, value)`; returns the names the registry lacks.
fn apply_pairs(reg: &mut ParamRegistry, pairs: Vec<(&'static str, ParamValue)>) -> Vec<&'static str> {
    let mut missing = Vec::new();
    for (name, v) in pairs {
        match reg.id(name) {
            Some(id) => {
                let _ = reg.set(id, v);
            }
            None => missing.push(name),
        }
    }
    missing
}

/// The colour saturation the recipe's sky is fitted under, on the
/// photoreal look's grade (column 73): the look's daylight grade (0.88)
/// puts about an eighth of the brightness into every colour, which lifts
/// the blue of the orange round a low sun to a quarter of white (a pale
/// orange); at 0.955 it sits at a sixth, the deep orange of a photographed
/// sunset, and the blue overhead stays soft.
pub const GRADE_SATURATION: f32 = 0.955;

/// Set the game's grade to the recipe's saturation ([`GRADE_SATURATION`])
/// where its look has the photoreal grade (`look.photoreal.grade.saturation`).
/// Returns whether it was set; a game with another look leaves its own
/// grade alone and gets the recipe's sky a little paler or deeper.
pub fn apply_photoreal_grade(reg: &mut ParamRegistry) -> bool {
    match reg.id(GRADE_PARAM) {
        Some(id) => reg.set(id, ParamValue::F32(GRADE_SATURATION)).is_ok(),
        None => false,
    }
}

/// The sun's elevation (degrees) the recipe was fitted at: the reference's
/// sun, 1.9 degrees over the skyline (column 73; kit src/sunmoon.rs
/// `SUN_EL`). Its warmth bell, haze band and glow are measured against that
/// sun: a render that wants the recipe's look stands the sun there (the
/// Evani.commons render app does, at the server's bearing).
pub const PHOTOREAL_SUN_ELEVATION: f32 = 1.9;

/// The scene the recipe was fitted in (column 73's golden hour; kit
/// src/sunmoon.rs): the moon's art-directed crescent (`sky.moon_tilt`,
/// `moon_phase`, `moon_size`), the low sun's warm weak light, the dim dusk
/// ambient and the hazy purple-grey distance. Values only; [`apply_photoreal_scene`]
/// sets them.
pub const PHOTOREAL_MOON_TILT: f32 = -36.0;
pub const PHOTOREAL_MOON_PHASE: f32 = 22.0;
pub const PHOTOREAL_MOON_SIZE: f32 = 0.56;
pub const PHOTOREAL_LIGHT_COLOR: [f32; 3] = [1.0, 0.6, 0.32];
pub const PHOTOREAL_LIGHT: f32 = 0.5;
pub const PHOTOREAL_AMBIENT: [f32; 3] = [0.22, 0.2, 0.23];
pub const PHOTOREAL_HAZE: [f32; 3] = [0.06, 0.048, 0.065];
/// The land under the recipe's sky, for a render that has no land of its
/// own (a plain ground plane): the reference's dark olive-brown fields at
/// dusk, a colour multiplier on the ground's material: the reference's
/// warm near-black field (about 29, 18, 12 of 255; [0.17, 0.15, 0.11] showed
/// a neutral 49, 43, 41 under the recipe's light, so each channel is scaled
/// by the reference's linear share of it).
pub const PHOTOREAL_LAND: [f32; 3] = [0.066, 0.038, 0.019];

/// The grade param the recipe sets ([`apply_photoreal_grade`]).
pub const GRADE_PARAM: &str = "look.photoreal.grade.saturation";

/// The scene values [`apply_photoreal_scene`] sets besides the grade.
pub const PHOTOREAL_SCENE: [(&str, ParamValue); 7] = [
    ("sky.moon_tilt", ParamValue::F32(PHOTOREAL_MOON_TILT)),
    ("sky.moon_phase", ParamValue::F32(PHOTOREAL_MOON_PHASE)),
    ("sky.moon_size", ParamValue::F32(PHOTOREAL_MOON_SIZE)),
    ("render.light.color", ParamValue::Color(PHOTOREAL_LIGHT_COLOR)),
    ("render.light.intensity", ParamValue::F32(PHOTOREAL_LIGHT)),
    ("render.ambient", ParamValue::Color(PHOTOREAL_AMBIENT)),
    ("render.clear_color", ParamValue::Color(PHOTOREAL_HAZE)),
];

/// Every param [`apply_photoreal_scene`] sets: the grade and the scene's
/// light, haze and crescent. A render that leaves the recipe out puts these
/// back (the Evani.commons render app's picture without the asset).
pub fn photoreal_scene_params() -> impl Iterator<Item = &'static str> {
    std::iter::once(GRADE_PARAM).chain(PHOTOREAL_SCENE.iter().map(|(n, _)| *n))
}

/// Light a scene as the recipe's own (its grade, [`apply_photoreal_grade`],
/// and the values above), for a render that shows the recipe alone in place
/// of its own scene's light. Returns the names it could not set (a param
/// the build doesn't register).
pub fn apply_photoreal_scene(reg: &mut ParamRegistry) -> Vec<&'static str> {
    let mut missing = vec![];
    if !apply_photoreal_grade(reg) {
        missing.push(GRADE_PARAM);
    }
    for (name, v) in PHOTOREAL_SCENE {
        let ok = reg.id(name).is_some_and(|id| reg.set(id, v).is_ok());
        if !ok {
            missing.push(name);
        }
    }
    missing
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_material_proc::{DiscHandles, SkyHandles};

    /// The recipe's scene sets the discs' crescent from the registered
    /// params and names what a build doesn't register (no look, no render).
    #[test]
    fn the_recipe_scene_sets_the_crescent() {
        let mut reg = ParamRegistry::default();
        assert!(DiscHandles::register(&mut reg, &SkyDiscs::default()).is_ok());
        let missing = apply_photoreal_scene(&mut reg);
        assert!(!missing.contains(&"sky.moon_tilt") && !missing.contains(&"sky.moon_size"), "{missing:?}");
        assert!(missing.contains(&"render.light.color"), "{missing:?}");
        assert_eq!(reg.id("sky.moon_phase").and_then(|i| reg.value(i)), Some(ParamValue::F32(PHOTOREAL_MOON_PHASE)));
    }

    /// The recipe sets every param it names, inside its range, and the
    /// registry reads back the recipe's sky and discs.
    #[test]
    fn the_recipe_sets_its_params_in_range() {
        let mut reg = ParamRegistry::default();
        let sky = SkyHandles::register(&mut reg, &SkyParams::default());
        let discs = DiscHandles::register(&mut reg, &SkyDiscs::default());
        assert!(sky.is_ok() && discs.is_ok());
        let missing = apply_photoreal(&mut reg);
        assert!(missing.is_empty(), "{missing:?}");
        let (Ok(sky), Ok(discs)) = (sky, discs) else { return };
        assert_eq!(sky.read(&reg), photoreal_sky());
        let mut want = photoreal();
        let start = SkyDiscs::default();
        want.moon_elevation = start.moon_elevation;
        want.moon_azimuth = start.moon_azimuth;
        assert_eq!(discs.read(&reg), want);
    }

    /// The Voxel recipe sets every param it names and reads back as itself.
    #[test]
    fn the_voxel_recipe_sets_its_params_in_range() {
        let mut reg = ParamRegistry::default();
        let sky = SkyHandles::register(&mut reg, &SkyParams::default());
        let discs = DiscHandles::register(&mut reg, &SkyDiscs::default());
        assert!(sky.is_ok() && discs.is_ok());
        let missing = apply_voxel(&mut reg);
        assert!(missing.is_empty(), "{missing:?}");
        let (Ok(sky), Ok(discs)) = (sky, discs) else { return };
        assert_eq!(sky.read(&reg), voxel_sky());
        let mut want = voxel();
        let start = SkyDiscs::default();
        want.moon_elevation = start.moon_elevation;
        want.moon_azimuth = start.moon_azimuth;
        assert_eq!(discs.read(&reg), want);
        assert!((0.9..1.05).contains(&want.sun_size), "the sun as the Voxel reference draws it, about a degree");
        assert!(want.voxel > 0.0, "voxel blocks");
    }

    /// Both discs are drawn at their true apparent size.
    #[test]
    fn the_discs_are_true_size() {
        let d = photoreal();
        assert!((d.sun_size - 0.53).abs() < 0.01 && (d.moon_size - 0.52).abs() < 0.01);
        assert_eq!(moon_above_sun(2.0, 180.0, 23.0), (25.0, 180.0));
    }
}
