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
const GLOW: SkyGlow = SkyGlow { away: 0.717, spread: 0.377, wide_g: 0.444, low_tint: [0.835, 1.046, 1.075], low_height: 0.202 };

/// The recipe as `(param, value)` pairs (the dome's `sky.*` params).
pub fn photoreal_params() -> Vec<(&'static str, ParamValue)> {
    let s = photoreal();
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
    out
}

/// Set the dome's live params to the recipe. Returns the params this build
/// doesn't have (none when the dome is installed).
pub fn apply_photoreal(reg: &mut ParamRegistry) -> Vec<&'static str> {
    let mut missing = Vec::new();
    for (name, v) in photoreal_params() {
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
}
