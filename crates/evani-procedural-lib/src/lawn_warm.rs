//! Warm-season turf in active growth. Height follows a typical mowing
//! range in metres. Width describes the rendered tiller (a spray of
//! leaves). Colour and bend are art direction for the lawn shader.
//!
//! Mowing heights and relative textures:
//! <https://edis.ifas.ufl.edu/publication/LH005/pdf#page=4>
//! <https://extension.uga.edu/content/dam/extension-county-offices/whitfield-county/ANR/Lawns%20in%20Georgia_%20Selection%20and%20Species.pdf#page=8>
//! Growth habit, colour and seed heads:
//! <https://edis.ifas.ufl.edu/publication/EP646>
//! <https://edis.ifas.ufl.edu/publication/LH006>
//! <https://extension.okstate.edu/fact-sheets/selecting-a-lawn-grass-for-oklahoma>

use super::Profile;

pub(super) const TYPES: &[Profile] = &[
    // Fine, closely cut hybrid Bermuda with a cool cast.
    Profile {
        name: "Bermuda",
        height: 0.045,
        width: 0.0065,
        root: [0.095, 0.155, 0.07],
        tip: [0.255, 0.385, 0.165],
        lean: 0.53,
        curl: 0.58,
        clump: 0.35,
        heads: 0.0,
        dryness: 0.066,
        variation: 0.25,
    },
    // Broad, arching leaves over a dark stolon mat.
    Profile {
        name: "St. Augustine",
        height: 0.076,
        width: 0.019,
        root: [0.068, 0.155, 0.065],
        tip: [0.245, 0.405, 0.165],
        lean: 0.74,
        curl: 0.82,
        clump: 0.5,
        heads: 0.0,
        dryness: 0.034,
        variation: 0.29,
    },
    // Stiff, upright and tightly knitted.
    Profile {
        name: "Zoysia",
        height: 0.049,
        width: 0.009,
        root: [0.078, 0.185, 0.076],
        tip: [0.245, 0.445, 0.205],
        lean: 0.25,
        curl: 0.27,
        clump: 0.29,
        heads: 0.0,
        dryness: 0.026,
        variation: 0.23,
    },
    // Light apple green and a low, spreading growth habit.
    Profile {
        name: "Centipede",
        height: 0.05,
        width: 0.0105,
        root: [0.095, 0.18, 0.032],
        tip: [0.3, 0.49, 0.085],
        lean: 0.69,
        curl: 0.48,
        clump: 0.55,
        heads: 0.0,
        dryness: 0.036,
        variation: 0.28,
    },
    // A taller, coarser stand between cuts, with visible seed stems.
    Profile {
        name: "Bahia",
        height: 0.1,
        width: 0.011,
        root: [0.113, 0.185, 0.041],
        tip: [0.345, 0.505, 0.102],
        lean: 0.47,
        curl: 0.82,
        clump: 0.79,
        heads: 0.028,
        dryness: 0.11,
        variation: 0.42,
    },
    // North American buffalograss. Fine, grey-green and softly curved.
    Profile {
        name: "Buffalo",
        height: 0.084,
        width: 0.006,
        root: [0.06, 0.15, 0.105],
        tip: [0.235, 0.375, 0.24],
        lean: 0.48,
        curl: 0.87,
        clump: 0.64,
        heads: 0.03,
        dryness: 0.09,
        variation: 0.34,
    },
    // Dense, deep green coastal turf.
    Profile {
        name: "Seashore paspalum",
        height: 0.041,
        width: 0.0075,
        root: [0.09, 0.167, 0.069],
        tip: [0.225, 0.36, 0.14],
        lean: 0.38,
        curl: 0.51,
        clump: 0.16,
        heads: 0.0,
        dryness: 0.035,
        variation: 0.21,
    },
];
