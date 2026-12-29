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
        height: 0.03,
        width: 0.005,
        root: [0.055, 0.175, 0.065],
        tip: [0.205, 0.395, 0.145],
        lean: 0.41,
        curl: 0.38,
        clump: 0.21,
        heads: 0.0,
        dryness: 0.024,
        variation: 0.18,
    },
    // Broad, arching leaves over a dark stolon mat.
    Profile {
        name: "St. Augustine",
        height: 0.076,
        width: 0.015,
        root: [0.065, 0.17, 0.055],
        tip: [0.225, 0.415, 0.115],
        lean: 0.55,
        curl: 0.77,
        clump: 0.42,
        heads: 0.0,
        dryness: 0.025,
        variation: 0.28,
    },
    // Stiff, upright and tightly knitted.
    Profile {
        name: "Zoysia",
        height: 0.04,
        width: 0.008,
        root: [0.1, 0.19, 0.035],
        tip: [0.285, 0.435, 0.075],
        lean: 0.19,
        curl: 0.21,
        clump: 0.24,
        heads: 0.0,
        dryness: 0.045,
        variation: 0.19,
    },
    // Light apple green and a low, spreading growth habit.
    Profile {
        name: "Centipede",
        height: 0.046,
        width: 0.0095,
        root: [0.135, 0.23, 0.055],
        tip: [0.36, 0.51, 0.135],
        lean: 0.61,
        curl: 0.53,
        clump: 0.47,
        heads: 0.0,
        dryness: 0.035,
        variation: 0.24,
    },
    // A taller, coarser stand between cuts, with visible seed stems.
    Profile {
        name: "Bahia",
        height: 0.095,
        width: 0.012,
        root: [0.12, 0.2, 0.052],
        tip: [0.325, 0.45, 0.115],
        lean: 0.37,
        curl: 0.67,
        clump: 0.66,
        heads: 0.035,
        dryness: 0.095,
        variation: 0.38,
    },
    // North American buffalograss. Fine, grey-green and softly curved.
    Profile {
        name: "Buffalo",
        height: 0.068,
        width: 0.0055,
        root: [0.13, 0.19, 0.095],
        tip: [0.33, 0.43, 0.235],
        lean: 0.65,
        curl: 1.04,
        clump: 0.55,
        heads: 0.018,
        dryness: 0.08,
        variation: 0.32,
    },
    // Dense, deep green coastal turf.
    Profile {
        name: "Seashore paspalum",
        height: 0.034,
        width: 0.007,
        root: [0.042, 0.135, 0.048],
        tip: [0.15, 0.345, 0.115],
        lean: 0.32,
        curl: 0.47,
        clump: 0.18,
        heads: 0.0,
        dryness: 0.012,
        variation: 0.16,
    },
];
