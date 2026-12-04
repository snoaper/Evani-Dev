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
pub fn photoreal_sky() -> SkyParams {
    SkyParams {
        turbidity: 8.85,
        rayleigh: 2.086,
        mie_coefficient: 0.0,
        mie_directional_g: 0.37,
        cloud_coverage: 0.0,
        cloud_density: 0.0,
        brightness: 2.84,
        sun_disc: true,
        horizon: CloudHorizon {
            tint: [1.188, 0.827, 1.122],
            deep: 0.95,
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
pub fn photoreal() -> SkyDiscs {
    SkyDiscs {
        on: true,
        sun_size: 0.53,
        limb: 0.6,
        glow: 21.0,
        glow_width: 1.14,
        skirt: 2.5,
        skirt_share: 0.254,
        skirt_flat: 2.28,
        glow_sun: 0.58,
        pixel: 0.036,
        core: 0.3,
        core_size: 0.72,
        disc_bright: 0.002,
        warmth: 1.0,
        warmth_height: 0.118,
        warmth_sun: 1.0,
        warmth_round: 0.219,
        warm_green: 0.562,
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
        haze: 0.625,
        haze_height: 0.0284,
        haze_tint: [0.175, 0.108, 0.089],
        broad: 0.0069,
        broad_width: 11.77,
        glow_low: 0.159,
        uneven: 0.25,
        haze_sun: [1.9, 0.07, 0.0],
        haze_sun_width: 2.45,
        voxel: 0.0,
        voxel_angle: 0.0,
        moon_tint: [1.0; 3],
        glow_tint: [1.0; 3],
        glow_tint_reach: 0.0,
        voxel_view: 0.0,
        voxel_view_elevation: 0.0,
        voxel_view_azimuth: 0.0,
        moon_flat: 0.0,
        rim: 0.0,
        rim_width: 0.3,
        rim_tint: [1.0; 2],
        strokes: 0.0,
        stroke_size: 0.25,
        stroke_angle: 20.0,
        stroke_length: 2.5,
    }
}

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
///
/// Round 4 (2026-11-26): fitted again after the glow and low band records
/// were read from their own places (they had been reading the discs' voxel
/// block size and moon tint, which deepened the sky high up away from the
/// sun and left the low band off), three damped least-squares passes on
/// real captures (33 values: the 384 sky boxes, the fan round the sun and,
/// new, the ten rows over the skyline in 24 boxes): a paler, bluer zenith
/// (far less deepening), a redder, pinker middle and a low band tinted a
/// little brighter and bluer over the lowest few degrees, so the salmon
/// reaches down to the orange skyline. 5.4 levels RMS over the sky boxes
/// (round 3's: 12.4), the rows over the skyline 5.5 (30.8).
///
/// Round 5: one more pass with the review's rings round the sun (200 to 350
/// pixels out) scored too: the zenith barely deepened at all and the low
/// band a little bluer and lower, the rings 3.5 levels RMS (5.9), the sky
/// boxes 4.6 (5.4).
pub fn voxel_sky() -> SkyParams {
    SkyParams {
        rayleigh: 2.239,
        brightness: 2.883,
        horizon: CloudHorizon {
            tint: [1.45, 0.6625, 1.0909],
            deep: 0.011,
            volume: CloudVolume { on: false, ..CloudVolume::default() },
            glow: SkyGlow { low_tint: [1.109, 1.231, 1.3], low_height: 0.0608, ..SkyGlow::default() },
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
/// the blocks off (cause not found), so it was dropped; that slot stays 0.)
/// That slot was read as the sky's glow record: the cause, fixed in round 4.
///
/// Round 4 (2026-11-26): the glow fitted with the sky (above) and the
/// aureole's gold tint reaching its skirt and broad lobe too
/// (`glow_tint_reach`): a wide, round warm halo, the sun's own colour kept
/// below its height down to the skyline (`glow_low`), so the horizon under
/// the sun stays its brightest orange instead of sinking to dark red; the
/// fan round the sun 8.0 levels RMS (round 3's: 24.2). The sun a larger,
/// dimmer, flatter disc (`disc_bright` 0.0005, `limb` 0.1) whose white core
/// covers nine tenths of it: a cream stepped disc about 28 pixels across,
/// no longer burnt out to pure white, with the reference's pale gold rim
/// and no pink fringe. The moon an even, warmer cream (no maria, less blue)
/// and a fuller crescent ([`VOXEL_MOON_PHASE`]).
///
/// Round 5 (2026-11-26): both discs built of hard blocks fixed on the sky
/// ([`VOXEL_BLOCK_ANGLE`], `voxel_angle`): the sun a stepped octagon of 14
/// blocks across with flat sides and no soft fringe, its white core out to
/// its edge (`core_size` 1); the moon's blocks wholly lit or dark, a thinner
/// crescent turned a little ([`VOXEL_MOON_TILT`], [`VOXEL_MOON_PHASE`]) and
/// dimmer (`moon_bright` 1.1: its brightest block near the reference's
/// 229); a long lens shows the blocks larger, as the style's built discs.
/// The glow refitted with the sky (above): a little rounder, redder and
/// shorter-reaching, as the reference's pinker halo.
///
/// Round 6 (2026-11-26): the blocks laid square on the view's picture
/// (`voxel_view`, set by the game to its camera; the staging does), 2
/// pixels there ([`VOXEL_BLOCK_ANGLE`]) with each disc's grid at its own
/// centre, so they fall on the pixel grid: the sun a clean, symmetric
/// stepped octagon (rows of 6, 8, 10, 12 and 14 blocks, no stray pixels),
/// a circle on the picture ([`VOXEL_SUN_SIZE`]). A thin pale rim round
/// it before the yellow glare ([`VOXEL_RIM`]: the reference's blue 16 to
/// 30 pixels out within 3 levels, round 5's up to 23 short). The crescent
/// one even cream, every lit block the same light ([`VOXEL_MOON_FLAT`]:
/// no dimmer mauve inner band), smaller, thinner and turned further
/// ([`VOXEL_MOON_SIZE`], [`VOXEL_MOON_TILT`], [`VOXEL_MOON_PHASE`]: 192
/// pixels over half its brightness, the reference's 194; overlap 0.70,
/// round 5's 0.64), a little less blue. The glow refitted with the rings
/// round the sun: a shorter, stronger broad lobe and a little less green
/// low by the sun (rings 2.2 levels RMS, round 5's 3.4; the sky boxes,
/// fan, skyline and rings together 4.0, round 5's 5.15).
pub fn voxel() -> SkyDiscs {
    SkyDiscs {
        sun_size: VOXEL_SUN_SIZE,
        disc_bright: 0.0005,
        core: 0.8,
        core_size: 1.0,
        limb: 0.1,
        glow: 75.36,
        glow_width: 0.6948,
        skirt: 3.696,
        skirt_share: 0.2433,
        skirt_flat: 2.605,
        glow_sun: 0.8055,
        broad: 0.02534,
        broad_width: 7.32,
        warmth: 0.7323,
        warmth_height: 0.4126,
        warmth_sun: 0.3547,
        warmth_round: 0.0959,
        warm_green: 0.67,
        warm_blue: 0.1165,
        haze: 0.2605,
        haze_height: 0.03,
        haze_tint: [0.45, 0.17, 0.08],
        glow_low: 0.9115,
        uneven: 0.0,
        moon_size: VOXEL_MOON_SIZE,
        moon_bright: 1.0,
        moon_soft: 0.6,
        moon_horns: 0.25,
        maria: 0.0,
        voxel: VOXEL_BLOCK,
        voxel_angle: VOXEL_BLOCK_ANGLE,
        moon_tint: [1.6, 0.96, 0.68],
        glow_tint: [1.444, 2.039, 2.206],
        glow_tint_reach: 0.4485,
        moon_flat: VOXEL_MOON_FLAT,
        rim: VOXEL_RIM,
        rim_width: VOXEL_RIM_WIDTH,
        rim_tint: VOXEL_RIM_TINT,
        ..photoreal()
    }
}

/// The Voxel reference's sun disc (degrees): the locked reference draws a
/// 27 pixel cream-white disc on a 60 degree view (0.97 degrees, about twice
/// the real sun). Round 4: 1.17, as the dimmer, flatter disc's bright part
/// ends a little inside its edge (28 pixels over the brightest level, the
/// reference's 580 pixels; round 3's 0.97 drew 464). Round 5: 1.06, in hard
/// blocks of [`VOXEL_BLOCK_ANGLE`]: 7.07 blocks of radius, so the disc is
/// 14 blocks (28 pixels) across, its top and sides flat for 6 blocks and
/// stepping one block a row between, the reference's stepped octagon (1.17
/// drew 30 by 30 pixels, the reference 28 by 28; 1.04 a one-block nub on
/// its top; 1.08 a two-block step under its top). Round 6: 1.1134, a circle
/// on the picture's plane of 7.035 blocks' radius (between 6.96 and 7.11
/// every row is whole: 6, 8, 10, 12 and 14 blocks, clean 45 degree steps).
pub const VOXEL_SUN_SIZE: f32 = 1.1134;
/// The Voxel reference's crescent: its horns 34 pixels apart on a 60
/// degree view (1.22 degrees); 1.4 draws it at the picture's size once
/// its horns fade (best overlap with the reference's crescent of 1.15,
/// 1.25, 1.35, 1.4 and 1.5). Round 6, an even crescent on the picture's
/// blocks: 1.3, its C tighter (best overlap of 1.2 to 1.5).
pub const VOXEL_MOON_SIZE: f32 = 1.3;
/// Its crescent's lit side, turned from the true sun direction (the sun
/// low to its lower left) to its lower right, and its thickness (degrees,
/// `sky.moon_tilt` / `sky.moon_phase`; chosen from -100, -108 and -116 by
/// 45 to 70 on the crescent's overlap with the reference's; round 4: 62,
/// a fifth thicker; round 5, in hard blocks: -116 and 56, the reference's
/// thin sliver, 199 pixels over half its brightness against the
/// reference's 194, round 4's 258; the best overlap of -100, -108, -116
/// and 52 to 62); round 6, smaller and even: -122 and 50 (the best overlap
/// of -110 to -128 and 44 to 54).
pub const VOXEL_MOON_TILT: f32 = -122.0;
pub const VOXEL_MOON_PHASE: f32 = 50.0;
/// The Voxel recipe's block size (pixels): the discs' outlines and the
/// crescent's horns step in 2 pixel squares, as the style draws its edges.
pub const VOXEL_BLOCK: f32 = 2.0;
/// Round 5: the blocks fixed on the sky instead (degrees; `voxel_angle`,
/// drawn hard), 2 pixels at the reference's view by the sun and the moon,
/// so a long lens shows the same blocks larger instead of smooth discs.
/// Round 6: 0.079135, exactly 2 pixels on the reference view's picture
/// plane (1448.05 pixels per unit: 470.5 over tan 18 degrees), where the
/// blocks now lie (`voxel_view`).
pub const VOXEL_BLOCK_ANGLE: f32 = 0.079135;
/// Round 6: every lit block of the crescent the same light (`moon_flat`).
pub const VOXEL_MOON_FLAT: f32 = 1.0;
/// Round 6: the sun's thin pale rim (`rim`, `rim_width` degrees, its green
/// and blue): the reference's cream-white fringe, its blue 104 levels just
/// outside the disc falling to 82 by 30 pixels out (0.22 to 0.55 and 0.12
/// to 0.25 degrees tried).
pub const VOXEL_RIM: f32 = 0.24;
pub const VOXEL_RIM_WIDTH: f32 = 0.2;
pub const VOXEL_RIM_TINT: [f32; 2] = [0.8, 1.0];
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

/// The Gothic Hand-Drawn art style's sky (Evani.commons column 208,
/// 2026-12-03): the same clear evening as [`photoreal_sky`], drawn as the
/// style draws its skies: a gloomy, greyed slate blue overhead (about 54,
/// 61, 75 of 255 at the top of the reference), through a dull mauve-grey
/// middle to a muted salmon-orange along the skyline, brightest round the
/// sun; little saturation anywhere (the style's "dark hand-drawn shapes,
/// pale highlights and gloomy depth"), fitted on real captures of the
/// scene to the column's locked reference: five sweeps of the tint, the
/// skyline's veil ([`GOTHIC_HAZE`]), the low band and the glow, 45 sky
/// boxes from the zenith to the skyline 8.7 levels RMS (the first try's
/// 34.4) and the fan round the sun 9.7 (57.1).
pub fn gothic_sky() -> SkyParams {
    SkyParams {
        rayleigh: GOTHIC_SKY[0],
        brightness: GOTHIC_SKY[1],
        horizon: CloudHorizon {
            tint: [GOTHIC_SKY[2], GOTHIC_SKY[3], GOTHIC_SKY[4]],
            deep: GOTHIC_SKY[5],
            volume: CloudVolume { on: false, ..CloudVolume::default() },
            glow: SkyGlow { low_tint: [GOTHIC_SKY[6], GOTHIC_SKY[7], GOTHIC_SKY[8]], low_height: GOTHIC_SKY[9], ..SkyGlow::default() },
            ..CloudHorizon::default()
        },
        ..photoreal_sky()
    }
}

/// The Gothic sky's fitted values: rayleigh, brightness, the tint (rgb),
/// the zenith's deepening, the low band's tint (rgb) and its height.
pub const GOTHIC_SKY: [f32; 10] = [2.239, 2.0, 0.77, 0.44, 0.40, 0.3, 1.0, 1.25, 2.0, 0.3];

/// The Gothic Hand-Drawn art style's discs (Evani.commons column 208): the
/// sun a small, flat, pale cream disc (the style's pale highlight: no
/// burnt-out white blot and no limb darkening), a little larger than the
/// real sun as the reference draws it, in a soft warm glow that spreads
/// along the skyline; the moon a thin, crisp, pale cream crescent high up,
/// lit on its lower right with its horns at about one and seven o'clock;
/// the skyline veiled in a muted salmon. Over the whole sky the style's hand-drawn strokes
/// (`strokes`): thin painted strokes a quarter of a degree apart rising
/// gently to the right, a few levels lighter or darker than the wash, as
/// the reference's brushed sky (a game that wants the clean disc and wash
/// alone sets `sky.strokes` to 0). The dome's own `sky.*` params, as
/// [`photoreal`]'s.
pub fn gothic() -> SkyDiscs {
    SkyDiscs {
        sun_size: GOTHIC_SUN_SIZE,
        disc_bright: GOTHIC_DISC_BRIGHT,
        core: 0.8,
        core_size: 1.0,
        limb: 0.0,
        glow: GOTHIC_GLOW[0],
        glow_width: GOTHIC_GLOW[1],
        skirt: GOTHIC_GLOW[2],
        skirt_share: GOTHIC_GLOW[3],
        skirt_flat: GOTHIC_GLOW[4],
        glow_sun: GOTHIC_GLOW[5],
        broad: GOTHIC_GLOW[6],
        broad_width: GOTHIC_GLOW[7],
        warmth: GOTHIC_WARM[0],
        warmth_height: GOTHIC_WARM[1],
        warmth_sun: GOTHIC_WARM[2],
        warmth_round: GOTHIC_WARM[3],
        warm_green: GOTHIC_WARM[4],
        warm_blue: GOTHIC_WARM[5],
        haze: GOTHIC_HAZE[0],
        haze_height: GOTHIC_HAZE[1],
        haze_tint: [GOTHIC_HAZE[2], GOTHIC_HAZE[3], GOTHIC_HAZE[4]],
        haze_sun: [GOTHIC_HAZE[5], GOTHIC_HAZE[6], GOTHIC_HAZE[7]],
        haze_sun_width: GOTHIC_HAZE[8],
        glow_low: 0.9,
        uneven: 0.0,
        grain: 0.03,
        moon_size: GOTHIC_MOON_SIZE,
        moon_bright: GOTHIC_MOON_BRIGHT,
        moon_soft: 0.9,
        moon_horns: 0.3,
        maria: 0.0,
        earthshine: 0.0,
        moon_tint: GOTHIC_MOON_TINT,
        glow_tint: [1.0, 1.25, 1.3],
        glow_tint_reach: 0.3,
        rim: 0.0,
        strokes: GOTHIC_STROKES[0],
        stroke_size: GOTHIC_STROKES[1],
        stroke_angle: GOTHIC_STROKES[2],
        stroke_length: GOTHIC_STROKES[3],
        ..photoreal()
    }
}

/// The Gothic glow: strength, core width, skirt (times the core's), skirt
/// share, skirt flattening, the sun line's colour share, the broad lobe and
/// its width (degrees).
pub const GOTHIC_GLOW: [f32; 8] = [14.0, 1.0, 4.0, 0.3, 2.5, 0.6, 0.01, 14.0];
/// The Gothic skyline's veil: its share on the skyline, the height it fades
/// over, its light all round (rgb, the sky's units), its light towards the
/// sun (rgb) and the angle it gives way over (degrees). The dome's own air
/// reddens the lowest sky to a deep sunset red; the style's reference keeps
/// a muted salmon there (about 155, 110, 95 away from the sun, 207, 140, 94
/// under it), so the veil carries the skyline's colour.
pub const GOTHIC_HAZE: [f32; 9] = [0.85, 0.1, 0.36, 0.16, 0.12, 1.2, 0.37, 0.13, 12.0];
/// The sun's brightness under the veil: a cream disc 18 pixels across, as
/// bright as the reference's (its middle about 253, 237, 215).
pub const GOTHIC_DISC_BRIGHT: f32 = 0.008;
/// The Gothic warmth: strength, height, its gathering towards the sun, its
/// share all round, its green and blue.
pub const GOTHIC_WARM: [f32; 6] = [0.15, 0.25, 0.4, 0.35, 0.62, 0.15];
/// The Gothic reference's sun: an 18 pixel cream disc on a 60 degree view
/// of 1672 pixels (about 0.69 degrees across its soft edge).
pub const GOTHIC_SUN_SIZE: f32 = 0.66;
/// The Gothic reference's crescent: its horns about 38 pixels apart (1.4
/// degrees), larger than the real moon as the style draws it.
pub const GOTHIC_MOON_SIZE: f32 = 1.4;
/// Its brightness and warm cream tint (the reference's brightest crescent
/// pixel 220, 198, 182).
pub const GOTHIC_MOON_BRIGHT: f32 = 1.85;
pub const GOTHIC_MOON_TINT: [f32; 3] = [1.25, 1.05, 0.95];
/// Its crescent's lit side (lower right) and thickness (degrees,
/// `sky.moon_tilt` / `sky.moon_phase`).
pub const GOTHIC_MOON_TILT: f32 = -36.0;
pub const GOTHIC_MOON_PHASE: f32 = 30.0;
/// The hand-drawn strokes: their share, spacing (degrees), angle (degrees
/// up from the horizontal, rising to the right) and a dab's length
/// (degrees): the reference's strokes about 6 pixels apart, rising about
/// 20 degrees, in dabs 40 to 80 pixels long.
pub const GOTHIC_STROKES: [f32; 4] = [0.05, 0.24, 20.0, 2.4];
/// The sun's elevation the Gothic recipe was fitted at (degrees): its
/// reference's sun sits just under a degree over the skyline.
pub const GOTHIC_SUN_ELEVATION: f32 = 0.9;

/// The Gothic recipe as `(param, value)` pairs (the dome's `sky.*` params).
pub fn gothic_params() -> Vec<(&'static str, ParamValue)> {
    params_of(&gothic_sky(), &gothic())
}

/// Set the dome's live params to the Gothic recipe (the moon's place is
/// left as it is). Returns the params this build doesn't have.
pub fn apply_gothic(reg: &mut ParamRegistry) -> Vec<&'static str> {
    apply_pairs(reg, gothic_params())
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
    out.push(("sky.cloud_volume", ParamValue::Bool(s.horizon.volume.on)));
    // The clear sky's glow and low band (round 4: read from their own
    // records again, so the Voxel sky sets them; the photoreal recipe keeps
    // their defaults, which leave its sky as it was).
    let g = s.horizon.glow;
    out.push(("sky.away_deep", ParamValue::F32(g.away)));
    out.push(("sky.glow_spread", ParamValue::F32(g.spread)));
    out.push(("sky.glow_wide_g", ParamValue::F32(g.wide_g)));
    out.push(("sky.low_height", ParamValue::F32(g.low_height)));
    out.push(("sky.low_tint", ParamValue::Color(g.low_tint)));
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
    out.push(("sky.disc_glow_tint_reach", ParamValue::F32(d.glow_tint_reach)));
    out.push(("sky.disc_voxel_angle", ParamValue::F32(d.voxel_angle)));
    out.push(("sky.moon_flat", ParamValue::F32(d.moon_flat)));
    out.push(("sky.disc_rim", ParamValue::F32(d.rim)));
    out.push(("sky.disc_rim_width", ParamValue::F32(d.rim_width)));
    out.push(("sky.disc_rim_green", ParamValue::F32(d.rim_tint[0])));
    out.push(("sky.disc_rim_blue", ParamValue::F32(d.rim_tint[1])));
    out.push(("sky.moon_size", ParamValue::F32(d.moon_size)));
    out.push(("sky.moon_bright", ParamValue::F32(d.moon_bright)));
    out.push(("sky.moon_earthshine", ParamValue::F32(d.earthshine)));
    out.push(("sky.moon_maria", ParamValue::F32(d.maria)));
    out.push(("sky.strokes", ParamValue::F32(d.strokes)));
    out.push(("sky.stroke_size", ParamValue::F32(d.stroke_size)));
    out.push(("sky.stroke_angle", ParamValue::F32(d.stroke_angle)));
    out.push(("sky.stroke_length", ParamValue::F32(d.stroke_length)));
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
        // Round 6: 1.11 on the picture's plane (the sun 19 degrees off the
        // view's middle shows a tenth smaller there than on the sky).
        assert!((0.9..1.2).contains(&want.sun_size), "the sun as the Voxel reference draws it, about a degree");
        assert!(want.voxel > 0.0, "voxel blocks");
    }

    /// The Gothic recipe sets every param it names and reads back as itself,
    /// with its hand-drawn strokes on (the other recipes' off).
    #[test]
    fn the_gothic_recipe_sets_its_params_in_range() {
        let mut reg = ParamRegistry::default();
        let sky = SkyHandles::register(&mut reg, &SkyParams::default());
        let discs = DiscHandles::register(&mut reg, &SkyDiscs::default());
        assert!(sky.is_ok() && discs.is_ok());
        let missing = apply_gothic(&mut reg);
        assert!(missing.is_empty(), "{missing:?}");
        let (Ok(sky), Ok(discs)) = (sky, discs) else { return };
        assert_eq!(sky.read(&reg), gothic_sky());
        let mut want = gothic();
        let start = SkyDiscs::default();
        want.moon_elevation = start.moon_elevation;
        want.moon_azimuth = start.moon_azimuth;
        assert_eq!(discs.read(&reg), want);
        assert!(want.strokes > 0.0 && want.voxel == 0.0 && want.voxel_angle == 0.0);
        assert!(photoreal().strokes == 0.0 && voxel().strokes == 0.0, "only the Gothic recipe draws strokes");
        // Back to the photoreal recipe: the strokes go off again.
        let _ = apply_photoreal(&mut reg);
        assert_eq!(discs.read(&reg).strokes, 0.0);
    }

    /// Both discs are drawn at their true apparent size.
    #[test]
    fn the_discs_are_true_size() {
        let d = photoreal();
        assert!((d.sun_size - 0.53).abs() < 0.01 && (d.moon_size - 0.52).abs() < 0.01);
        assert_eq!(moon_above_sun(2.0, 180.0, 23.0), (25.0, 180.0));
    }
}
