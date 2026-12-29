//! Cool-season turf in active growth. The presets represent maintained stands
//! with no flowering stems. Heights are cuts in metres. Width is the shader's
//! root width before taper and pixel filtering. Linear RGB, lean and curl are
//! visual choices, not measurements of particular cultivars.
//!
//! Growth habits and texture:
//! <https://extension.psu.edu/the-cool-season-turfgrasses-identification>
//! <https://bookstore.ksre.ksu.edu/pubs/turfgrass-identification-professional-series_MF2031.pdf>
//! <https://publications.mgcafe.uky.edu/sites/publications.ca.uky.edu/files/AGR206.pdf>

use super::Profile;

pub(super) const TYPES: &[Profile] = &[
    // Dense spreading sod with dark, cool green blades.
    // https://turf.caes.uga.edu/turfgrass-species/cool-season-turfgrass/kentucky-bluegrass.html
    Profile {
        name: "Kentucky bluegrass",
        height: 0.065,
        width: 0.004,
        root: [0.057, 0.164, 0.067],
        tip: [0.196, 0.378, 0.137],
        lean: 0.38,
        curl: 0.51,
        clump: 0.19,
        heads: 0.0,
        dryness: 0.02,
        variation: 0.19,
    },
    // Bunches with a brighter range of greens on the turning leaves.
    Profile {
        name: "Perennial ryegrass",
        height: 0.055,
        width: 0.005,
        root: [0.044, 0.143, 0.039],
        tip: [0.225, 0.441, 0.103],
        lean: 0.45,
        curl: 0.62,
        clump: 0.56,
        heads: 0.0,
        dryness: 0.025,
        variation: 0.27,
    },
    // Coarse, broad leaves in upright bunches.
    Profile {
        name: "Tall fescue",
        height: 0.085,
        width: 0.0075,
        root: [0.069, 0.151, 0.038],
        tip: [0.274, 0.416, 0.112],
        lean: 0.32,
        curl: 0.45,
        clump: 0.74,
        heads: 0.0,
        dryness: 0.05,
        variation: 0.31,
    },
    // Fine fescue spans several species. This is a soft, arching red fescue.
    Profile {
        name: "Fine fescue",
        height: 0.075,
        width: 0.0015,
        root: [0.083, 0.161, 0.058],
        tip: [0.31, 0.439, 0.153],
        lean: 0.63,
        curl: 1.05,
        clump: 0.41,
        heads: 0.0,
        dryness: 0.06,
        variation: 0.24,
    },
    // Low, close-cut, stolon-forming turf at fairway scale.
    // https://www.turffiles.ncsu.edu/grasses/creeping-bentgrass/
    // https://www.k-state.edu/turf/resources/lawn-problem-solver/problem-solver/weeds/grassy/creeping-bentgrass/
    Profile {
        name: "Creeping bentgrass",
        height: 0.015,
        width: 0.0025,
        root: [0.109, 0.218, 0.089],
        tip: [0.292, 0.47, 0.192],
        lean: 0.59,
        curl: 0.29,
        clump: 0.09,
        heads: 0.0,
        dryness: 0.01,
        variation: 0.14,
    },
];
