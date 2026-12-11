//! The dynamic sky dome's photoreal recipe (Asset Studio column 21,
//! 2026-11-07): the library's settings for evani-material-proc's Preetham
//! dome (wrapped as it is, crate::wrapped) for a clear mid-morning sky seen
//! from the ground: pale, hazy blue-white at the horizon deepening to a deep
//! blue overhead, the sun's glow on one side, and a few scattered
//! fair-weather cumulus in the middle sky, down to a few degrees over the
//! horizon (the dome's `sky-horizon` part, which this asset turns on).
//! Since round 2 the cumulus are the part's cloud volume
//! ([`evani_material_proc::sky::CloudVolume`]): heaps with flat grey bases
//! and sunlit billowing crowns, lit through themselves, the low ones melting
//! into the horizon haze, faint cirrus behind.
//! Column 78 (2026-11-13) fitted the recipe to its own reference: the sun's
//! glow wide and bright on one side of the sky, a bluer low sky, a deeper
//! top, and the cumulus as a few flat-based heaps in the middle sky over
//! many small ones down to the horizon, their billows in relief.
//! Its round 2 fitted the recipe to the item's locked catalogue picture
//! (`apps/material-view/assets/proc-refs/sky-dynamic-sky-dome.jpg`), which
//! the item is scored against: a narrower glow, a clearer blue, and the
//! cumulus as one main heap left of the middle with a long low one to its
//! right, a cluster at the right edge and faint small ones in the haze.
//! Its round 3 (the review's blocker: smooth, cotton-like clouds): the heaps'
//! margins torn into fine, partly transparent wisps (`sky.cloud_bite` 1.6,
//! `sky.cloud_edge` 0.32 on the cloud volume), flatter bases and lower
//! billows, feathered cirrus patches on the sun's side instead of streaks,
//! far heaps greyer in a bluer haze, the sun's glow steeper beside the
//! frame's edge (a lower sun, a more forward glow), and the heaps arranged
//! again (a new seed, the view turned over the field).
//!
//! A game that lists `sky-dynamic-sky-dome` and installs the dome (any
//! scene: `evani_material_proc::ProcWorld::sky_only` for the dome alone)
//! starts it with [`photoreal`] or applies the recipe to the live params
//! with [`apply_photoreal`]. Nothing here is viewer-only: these are the
//! dome's own `sky.*` params.

use evani_core::params::{ParamRegistry, ParamValue};
use evani_material_proc::sky::{CloudHorizon, CloudVolume, SkyGlow, SkyParams};

/// The photoreal sky: the dome's look as the recipe sets it. The clear
/// sky's numbers were fitted to the reference photograph's measured colours
/// (13 boxes from the horizon to the top of the frame, on both sides of the
/// sun) through the dome's own model and the photoreal look's daylight tone
/// curve and grade: a deeper, less cyan blue than the model's default
/// (tint), darkening towards the zenith (deep), the sun's glow wide.
/// Column 78: fitted again to its reference (55 boxes, five columns from
/// the sun's side to the far side, eleven rows from the top of the frame to
/// the horizon; 11 levels RMS before, 8 after): a stronger, more forward
/// glow (mie 0.014, g 0.8), a bluer sky all the way down (tint) with a
/// deeper top (deep 0.7) under a little more light (brightness 0.5).
/// Column 78 round 2: fitted to the locked catalogue picture by captures
/// (a grid of clear-sky boxes over the frame, 6.5 levels off on average
/// when the fit ended; in the reviewer's own boxes the glow's side then
/// measured 159 against 160, the upper sky 93 against 94, the haze band
/// 176 against 177): a narrower, weaker glow (mie 0.0113,
/// g 0.71) in clearer air (rayleigh 2.07, turbidity 2.7), the tint a purer
/// blue, the top less deep (0.46), a little less light (0.45).
pub fn photoreal() -> SkyParams {
    // Column 78 round 3: the glow's SLOPE matched too (round 2 matched each
    // box's value and left the glow half as steep as the reference's beside
    // the frame's left edge): the sun lower and nearer the frame (the scene:
    // 62 degrees left, 20 up), the glow more forward and weaker (g 0.85,
    // mie 0.005) in a little clearer air, the tint less red (the low haze
    // read violet: blue minus red 8 levels under the reference's, now 5).
    // Column 78 round 4: fitted again, in the server's render app at the
    // item's own set-up (the picture the round is scored on), with the
    // dome's new glow and low band (`GLOW`): 200 clear-sky boxes, 8.8
    // levels RMS before, 6.1 after. The sun 64.7 degrees left of the view
    // and 23.2 up (the round's set-up carries it), the glow a little
    // stronger and less forward under a broad second lobe, hazier air,
    // the tint a purer blue with less green, the zenith deepening mostly
    // on the side away from the sun (0.28 all round, 0.72 more there).
    SkyParams {
        turbidity: 2.782,
        rayleigh: 2.169,
        mie_coefficient: 0.0066,
        mie_directional_g: 0.825,
        cloud_scale: 0.003,
        cloud_speed: 0.00002,
        // Column 78: 0.35 with the smaller field below (see the volume).
        // Round 2: 0.45 with the domed heaps (a heap's height keeps rising
        // to 0.45 past its rim), and thinner cloud (density 0.5), so the
        // margins are translucent and the outlines soft.
        // Round 3: 0.35 with the new arrangement and the wisps (they eat
        // into every heap's margin).
        // Round 4: 0.33 with the flatter, shorter heaps (see the volume).
        cloud_coverage: 0.33,
        cloud_density: 0.5,
        cloud_elevation: 0.5,
        brightness: 0.444,
        sun_disc: true,
        visible: true,
        open_below: false,
        horizon: CloudHorizon {
            // The volume's clouds thin out over the last seven degrees and
            // the air hides half of a heap about 6 km off, so the low ones
            // melt into the blue-grey horizon haze (round 2).
            // Column 78: the heaps show from 4.6 degrees up (0.08; 0.12
            // before) and the air hides half of one about 4.7 km off
            // (0.9), so the far rows thin out into the horizon's haze.
            // Column 78 round 2: the heaps come in between 4 and 9 degrees
            // up (0.07 to 0.16), so the last rows are faint in the haze and
            // none sits on the skyline; the air takes half of a heap's
            // light 7 km off (0.6), the far ones greyer than the near.
            fade_low: 0.07,
            fade_high: 0.16,
            curve: 1.0,
            // Round 3: 0.9 (the review: far heaps too bright and too
            // sharply drawn), half of a heap's light gone 4.7 km off.
            haze: 0.9,
            // Broad, photographic shading (no scaly lobes), crisp outlines
            // with cauliflower lobes, white against the darker sky.
            // Round 3, on the cloud volume: the heaps' margins torn into
            // wisps (bite 1.6) over a thinner, wider skin (edge 0.32).
            lobe_shade: 0.15,
            edge: 0.32,
            bite: 1.6,
            gain: 3.0,
            tint: [0.618, 0.587, 1.003],
            deep: 0.276,
            // Lit crowns, grey bases: the lit side leans towards the eye
            // (the upper side on screen of a cloud seen from the ground).
            // Column 78: 2.0 with the volume on is the billows' relief
            // at full (sunward sides bright, far sides and creases grey).
            // Round 2: 1.8, soft grey creases under bright bumps (at 2.0
            // the shade was bluer and blotchier than the reference's).
            up_bias: -1.2,
            body_shade: 1.8,
            // Round 2: the clouds as a real volume (heaps with flat grey
            // bases and sunlit billowing crowns, lit through themselves),
            // a field about 1.4 km up whose seed puts one main heap in the
            // middle-left sky of the reference's view, the sky above it
            // open, smaller heaps low down melting into the haze, faint
            // cirrus streaks behind.
            // Column 78: of 5,400 arrangements (900 seeds, three field
            // sizes, two bases) scored on the CPU against the reference's
            // cloud map, the one with a broad heap right of the middle, a
            // smaller one in the middle and rows of small ones under them,
            // the top of the sky clear: a 2.6 km field with its base 1.3 km
            // up. The heaps wider than tall (0.5 km deep) with lumpy crowns
            // (billows 1.5), a crisp skin (0.05), lighter bases (0.35) and
            // a bright sunlit skin (powder 0.1): the relief brings the shade.
            // Column 78 round 2, against the locked picture: of 15,200
            // arrangements scored on the CPU (1,900 seeds, two phases, four
            // field sizes), the best 32 captured and ranked by their own
            // cloud maps, then the best three tuned by captures: a 2.5 km
            // field 1.4 km up whose main heap sits left of the middle (the
            // reference's is at 37 percent across, 47 down; this one at 36,
            // 42), a long low heap to its right, a cluster at the right
            // edge, a small one to the left, the top of the sky open. The
            // heaps domed and tall (1.2 km layer), their billows a little
            // higher (1.6), the skin soft (0.14), the bases darker (0.1)
            // under a sunlit skin that dims as the module's default (0.25).
            // Column 78 round 3: searched again with the view's turn over
            // the field free (170,000 arrangements on the CPU: 2,500 seeds,
            // 17 turns, four field sizes, a mirror of the shader's heaps
            // calibrated on round 2's own picture), the best captured and
            // ranked by their own cloud maps: seed 522.33, a 2.5 km field, the
            // scene turned 10 degrees over it. Lower billows (1.4), a
            // little more cirrus (0.25) now that it is feathered patches.
            // Column 78 round 4 (the review's blocker: the main heap too
            // tall and diagonal, the banks too long with upright turrets):
            // the same arrangement, flatter and more compact: a thinner
            // layer (0.8 km) under lower billows (1.0), its base a little
            // higher (1.5 km: the main heap sits higher in the sky), the
            // heaps a fifth shorter along the wind (the shader: the banks
            // shorter, the far bank in separate groups with clear sky
            // between) and the cirrus fainter (0.14) and more diffuse.
            volume: CloudVolume {
                on: true,
                seed: 522.33,
                base: 1.5,
                depth: 0.8,
                size: 2.5,
                cirrus: 0.14,
                billow: 1.0,
                soft: 0.14,
                base_shade: 0.1,
                powder: 0.25,
            },
            glow: GLOW,
        },
    }
}

/// Column 78 round 4: the clear sky's glow and low band (the dome's
/// [`SkyGlow`]), fitted to the locked picture in the server's render app
/// (the review: the right sky too pale, the horizon band a dull grey): the
/// sky deepens high up on the side away from the sun (the reference's top
/// right is a third darker than its top left's blue), nearly four tenths of
/// the glow lies in a broad lobe (the whole left third brightens, not only
/// the frame's edge), and the low band loses a sixth of its red (a clean
/// pale blue-white haze instead of a lavender grey).
const GLOW: SkyGlow = SkyGlow { away: 0.717, spread: 0.377, wide_g: 0.444, low_tint: [0.835, 1.046, 1.075], low_height: 0.202, floor: 0.0 };

/// The Gothic Hand-Drawn art style's sky dome (Evani.commons column 179,
/// 2026-12-03): the same clear mid-morning as [`photoreal`], drawn as the
/// style draws its skies (WK16: dark hand-drawn shapes, pale highlights,
/// gloomy depth): a greyed slate blue overhead (about 45, 63, 87 of 255 at
/// the top of its locked reference) through a muted steel blue in the middle
/// sky to a pale, milky blue-white band along the horizon (about 160, 178,
/// 206), the side towards the sun (out of frame, upper left) a pale wash
/// brighter than the far side. Its own cloud volume is off: the clouds are
/// its linked Gothic block, `sky-volumetric-looking-clouds` (inked, washed
/// heaps and cirrus curls, [`GOTHIC_CLOUDS`] laid by [`GOTHIC_HEAPS`]), and
/// the sun and its hand-drawn strokes over the whole sky are its linked
/// Gothic `sky-sun-and-moon-discs` (`crate::sunmoon::gothic`, see
/// [`gothic_discs`]).
/// Round 2 (the review: a near-black zenith, a muddy grey-brown glow, a
/// lavender low band, a clean saturated gradient): the dome's deepening now
/// levels off at a floor (`SkyGlow::floor`), so the sky is the same slate
/// from the top of the reference's frame to straight overhead; the tint a
/// greyer slate with no light of the air's own round the sun (the sun-side
/// wash is the discs block's glow, tinted cool, [`GOTHIC_WASH`]); the low
/// band a cool milky blue-white.
pub fn gothic() -> SkyParams {
    let p = photoreal();
    SkyParams {
        turbidity: GOTHIC_AIR[0],
        rayleigh: GOTHIC_AIR[1],
        mie_coefficient: GOTHIC_AIR[2],
        mie_directional_g: GOTHIC_AIR[3],
        cloud_coverage: 0.0,
        brightness: GOTHIC_SKY[0],
        horizon: CloudHorizon {
            tint: [GOTHIC_SKY[1], GOTHIC_SKY[2], GOTHIC_SKY[3]],
            deep: GOTHIC_SKY[4],
            volume: CloudVolume { on: false, cirrus: 0.0, ..p.horizon.volume },
            glow: SkyGlow {
                away: GOTHIC_GLOW[0],
                spread: GOTHIC_GLOW[1],
                wide_g: GOTHIC_GLOW[2],
                low_tint: [GOTHIC_GLOW[3], GOTHIC_GLOW[4], GOTHIC_GLOW[5]],
                low_height: GOTHIC_GLOW[6],
                floor: GOTHIC_GLOW[7],
            },
            ..p.horizon
        },
        ..p
    }
}

/// The Gothic Hand-Drawn style's id.
pub const GOTHIC: &str = "WK16";

/// The Gothic sky's air: turbidity, rayleigh, mie and its forward lobe (a
/// weak, broad glow: the sun's own glow is the discs block's).
///
/// The values below were fitted on captures of the dev scene (`gskydome`,
/// under its exposure 2.4) against the locked reference, 45 clear-sky boxes
/// (five columns, nine rows from the top of the frame to the skyline, the
/// clouds hidden): 95.8 levels RMS at the start, 12.4 at the end.
/// Round 2: fitted again by captures in two steps, the gradient on the
/// frame's right two thirds (seven columns, twelve rows, finer near the
/// skyline, the boxes the reference's heaps cover left out) together with
/// twelve boxes high overhead (the second view, held at the reference's top
/// slate, about 41, 58, 81): 13.2 levels at the start, 5.7 at the end; then
/// the sun-side wash on the left third. No aerosol light of the air's own.
pub const GOTHIC_AIR: [f32; 4] = [2.7, 1.297, 0.0, 0.7];
/// The Gothic sky's light: brightness, the tint (rgb: greyed, a little
/// warm, so the blue reads slate rather than cyan) and the zenith's
/// deepening.
pub const GOTHIC_SKY: [f32; 5] = [0.0606, 1.468, 0.855, 0.614, 0.95];
/// The Gothic sky's glow and low band: the deepening away from the sun, the
/// broad lobe's share and its forward lobe, the low band's tint (rgb: a pale
/// milky blue, no warm haze) and its height, and the deepening's floor
/// (round 2: the share of its light the sky keeps overhead, so the zenith
/// is the top of the frame's slate, not black).
pub const GOTHIC_GLOW: [f32; 8] = [0.0, 0.0, 0.44, 0.518, 0.86, 2.0, 0.177, 0.555];
/// The sun the Gothic recipe was fitted with: its bearing left of the view
/// and its elevation (degrees): out of frame, upper left, where the linked
/// discs block's glow brightens that corner of the sky as the reference's.
/// Round 2: nearer the frame (about 13 degrees past its top left corner),
/// so the wash falls off inside the frame as the reference's does.
pub const GOTHIC_SUN: [f32; 2] = [68.0, 46.0];
/// The sun-side wash, laid with the linked discs block's glow (the link's
/// params, round 2): its strength (a morning sun 46 degrees up sends some
/// thirty times the light of the block's own evening sun, so the block's
/// own glow of 14 burnt the sky white), the core's width (degrees), the
/// skirt (times the core's) and its share, the broad lobe's share and width
/// (degrees), and the wash's tint (rgb, on all of it): a pale blue-white,
/// never the low sun's cream.
pub const GOTHIC_WASH: [f32; 9] = [0.419, 2.06, 4.78, 0.99, 0.438, 9.95, 0.8, 1.03, 1.7];
/// The hand-drawn sky, with the discs block's grain and strokes (the link's
/// params, round 2: the review read a clean CG gradient): the fine grain,
/// and the strokes' share, spacing (degrees) and a dab's length (degrees).
pub const GOTHIC_HAND: [f32; 4] = [0.07, 0.09, 0.3, 3.5];

/// The Gothic dome's sun and its hand-drawn strokes: the linked Gothic sun
/// and moon discs block (`crate::sunmoon::gothic`, its folded version) as it
/// is, but for the parts of it that colour the skyline, which belong to the
/// dome's own sky at this hour (the block's are its low evening sun's: a
/// salmon veil and a warm band along the horizon, none in a mid-morning sky).
#[cfg(feature = "sky-sun-and-moon-discs")]
pub fn gothic_discs() -> evani_material_proc::discs::SkyDiscs {
    let (w, h) = (GOTHIC_WASH, GOTHIC_HAND);
    evani_material_proc::discs::SkyDiscs {
        haze: 0.0,
        warmth: 0.0,
        moon: false,
        glow: w[0],
        glow_width: w[1],
        skirt: w[2],
        skirt_share: w[3],
        skirt_flat: 1.0,
        glow_sun: 0.0,
        broad: w[4],
        broad_width: w[5],
        glow_tint: [w[6], w[7], w[8]],
        glow_tint_reach: 1.0,
        grain: h[0],
        strokes: h[1],
        stroke_size: h[2],
        stroke_length: h[3],
        ..crate::sunmoon::gothic()
    }
}

/// The linked Gothic clouds block's own recipe (Evani.commons column 204's
/// folded version, as its staging sets it: inked heaps of round domes with a
/// field of smaller ones on the same base and cirrus curls; the library's
/// params of `sky-volumetric-looking-clouds`).
pub const GOTHIC_CLOUDS: [(&str, f32); 7] = [
    ("procedural.sky.volumetric_looking_clouds.size", 8.0),
    ("procedural.sky.volumetric_looking_clouds.height", 0.7),
    ("procedural.sky.volumetric_looking_clouds.tower", 0.6),
    ("procedural.sky.volumetric_looking_clouds.voxel", 0.0),
    ("procedural.sky.volumetric_looking_clouds.gothic", 1.0),
    ("procedural.sky.volumetric_looking_clouds.field", 0.85),
    ("procedural.sky.volumetric_looking_clouds.field_size", 0.8),
];

/// How the Gothic dome lays the clouds block's field and curls (the link's
/// params on the block's own pass, round 2): the field's small heaps reach
/// 7 km out and no farther (none stand on the skyline), the air pales the
/// far ones sooner, and the cirrus curls fill the high sky.
pub const GOTHIC_LAYING: [(&str, f32); 3] = [("procedural.cloud_march.vreach", 20.0), ("procedural.cloud_march.gair", 25000.0), ("procedural.cloud_march.gcirrus", 1.0)];

/// How the Gothic dome lays its clouds block (the link's params, not the
/// block's look): `(bearing from the view's heading in degrees, right
/// positive; elevation of the heap's base in degrees; distance m; scale)`.
/// A few fair-weather heaps in the middle sky, as the reference draws them
/// (round 2: placed from its picture, each heap's base where the reference
/// has it): the largest right of the middle (its base 25 degrees up), one to
/// the left (20), a smaller one lower in the middle (16, not 7: its flat
/// base is no longer seen edge on) and one at the right edge (17), 3 km out.
/// The last is a small heap low to the right, outside the reference's
/// view: the block cuts its lowest heap flat and hangs its field on that
/// base, so this one takes the cut and the heaps in view keep their billowed
/// undersides.
pub const GOTHIC_HEAPS: [(f32, f32, f32, f32); 5] = [(23.4, 22.7, 3000.0, 170.0), (-35.5, 18.3, 3000.0, 115.0), (-13.6, 14.7, 3000.0, 105.0), (46.0, 15.0, 3000.0, 115.0), (62.0, 8.0, 3000.0, 60.0)];
/// How much of the sky round the heaps holds the clouds block's smaller
/// heaps (its `field` param, as the dome lays them): about half its own
/// staging's, so the sky shows between the heaps and only a light bank of
/// small ones sits along the horizon.
/// Round 2 (the review: a dense wall of repeated heaps along the horizon):
/// a fifth of the sky, so the low sky is open, a few small heaps in it.
pub const GOTHIC_FIELD: f32 = 0.2;

/// Where each of [`GOTHIC_HEAPS`] sits for a view heading `heading` degrees
/// (from +z towards +x) at eye `eye`: its position and scale.
pub fn gothic_heap_places(heading: f32, eye: [f32; 3]) -> Vec<([f32; 3], f32)> {
    GOTHIC_HEAPS
        .iter()
        .map(|&(bearing, elev, dist, scale)| {
            let b = (heading - bearing).to_radians();
            let up = dist * elev.to_radians().tan();
            ([eye[0] + b.sin() * dist, eye[1] + up, eye[2] + b.cos() * dist], scale)
        })
        .collect()
}

/// The Gothic recipe as `(param, value)` pairs (the dome's `sky.*` params).
pub fn gothic_params() -> Vec<(&'static str, ParamValue)> {
    params_of(&gothic())
}

/// Set the dome's live params to the Gothic recipe. Returns the params this
/// build doesn't have (none when the dome is installed).
pub fn apply_gothic(reg: &mut ParamRegistry) -> Vec<&'static str> {
    apply_pairs(reg, gothic_params())
}

/// The recipe as `(param, value)` pairs (the dome's `sky.*` params).
pub fn photoreal_params() -> Vec<(&'static str, ParamValue)> {
    params_of(&photoreal())
}

/// A sky's `(param, value)` pairs (the dome's `sky.*` params).
fn params_of(s: &SkyParams) -> Vec<(&'static str, ParamValue)> {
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
    out.push(("sky.cloud_horizon_low", ParamValue::F32(s.horizon.fade_low)));
    out.push(("sky.cloud_horizon_high", ParamValue::F32(s.horizon.fade_high)));
    out.push(("sky.cloud_horizon_curve", ParamValue::F32(s.horizon.curve)));
    out.push(("sky.cloud_horizon_haze", ParamValue::F32(s.horizon.haze)));
    out.push(("sky.cloud_lobe_shade", ParamValue::F32(s.horizon.lobe_shade)));
    out.push(("sky.cloud_edge", ParamValue::F32(s.horizon.edge)));
    out.push(("sky.cloud_bite", ParamValue::F32(s.horizon.bite)));
    out.push(("sky.cloud_gain", ParamValue::F32(s.horizon.gain)));
    out.push(("sky.tint", ParamValue::Color(s.horizon.tint)));
    out.push(("sky.zenith_deep", ParamValue::F32(s.horizon.deep)));
    out.push(("sky.cloud_up_bias", ParamValue::F32(s.horizon.up_bias)));
    out.push(("sky.cloud_body_shade", ParamValue::F32(s.horizon.body_shade)));
    let v = s.horizon.volume;
    out.push(("sky.cloud_volume", ParamValue::Bool(v.on)));
    out.push(("sky.cloud_seed", ParamValue::F32(v.seed)));
    out.push(("sky.cloud_base", ParamValue::F32(v.base)));
    out.push(("sky.cloud_depth", ParamValue::F32(v.depth)));
    out.push(("sky.cloud_size", ParamValue::F32(v.size)));
    out.push(("sky.cirrus", ParamValue::F32(v.cirrus)));
    out.push(("sky.cloud_billow", ParamValue::F32(v.billow)));
    out.push(("sky.cloud_soft", ParamValue::F32(v.soft)));
    out.push(("sky.cloud_base_shade", ParamValue::F32(v.base_shade)));
    out.push(("sky.cloud_powder", ParamValue::F32(v.powder)));
    let g = s.horizon.glow;
    out.push(("sky.away_deep", ParamValue::F32(g.away)));
    out.push(("sky.glow_spread", ParamValue::F32(g.spread)));
    out.push(("sky.glow_wide_g", ParamValue::F32(g.wide_g)));
    out.push(("sky.low_tint", ParamValue::Color(g.low_tint)));
    out.push(("sky.low_height", ParamValue::F32(g.low_height)));
    out.push(("sky.zenith_floor", ParamValue::F32(g.floor)));
    out
}

/// Set the dome's live params to the recipe. Returns the params this build
/// doesn't have (none when the dome is installed).
pub fn apply_photoreal(reg: &mut ParamRegistry) -> Vec<&'static str> {
    apply_pairs(reg, photoreal_params())
}

/// Set `pairs` in `reg`; the names this build doesn't have.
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The recipe sets every float param of the dome, inside its range.
    #[test]
    fn the_recipe_sets_every_sky_param_in_range() {
        let mut reg = ParamRegistry::default();
        let h = evani_material_proc::SkyHandles::register(&mut reg, &SkyParams::default());
        assert!(h.is_ok());
        let missing = apply_photoreal(&mut reg);
        assert!(missing.is_empty(), "{missing:?}");
        let Ok(h) = h else { return };
        assert_eq!(h.read(&reg), photoreal());
    }

    /// The Gothic recipe sets the dome exactly too, its own clouds off (the
    /// clouds are the linked block's), and its heaps sit in the middle sky.
    #[test]
    fn the_gothic_recipe_round_trips_and_leaves_the_clouds_to_its_block() {
        let mut reg = ParamRegistry::default();
        let h = evani_material_proc::SkyHandles::register(&mut reg, &SkyParams::default());
        assert!(h.is_ok());
        assert!(apply_gothic(&mut reg).is_empty());
        let Ok(h) = h else { return };
        let g = gothic();
        assert_eq!(h.read(&reg), g);
        assert!(!g.horizon.volume.on);
        assert_eq!(g.cloud_coverage, 0.0);
        for (at, scale) in gothic_heap_places(180.0, [0.0, 1.7, 0.0]) {
            let el = (at[1] - 1.7).atan2(at[0].hypot(at[2])).to_degrees();
            assert!((5.0..60.0).contains(&el), "{el}");
            assert!(scale > 0.0);
        }
    }
}
