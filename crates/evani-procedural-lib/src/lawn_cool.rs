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
        height: 0.07,
        width: 0.004,
        root: [0.046, 0.134, 0.052],
        tip: [0.189, 0.406, 0.145],
        lean: 0.56,
        curl: 0.64,
        clump: 0.16,
        heads: 0.0,
        dryness: 0.019,
        variation: 0.28,
    },
    // Bunches with a brighter range of greens on the turning leaves.
    Profile {
        name: "Perennial ryegrass",
        height: 0.065,
        width: 0.0045,
        root: [0.036, 0.125, 0.042],
        tip: [0.206, 0.45, 0.128],
        lean: 0.27,
        curl: 0.39,
        clump: 0.61,
        heads: 0.0,
        dryness: 0.014,
        variation: 0.34,
    },
    // Coarse, broad leaves in upright bunches.
    Profile {
        name: "Tall fescue",
        height: 0.085,
        width: 0.0075,
        root: [0.063, 0.148, 0.045],
        tip: [0.23, 0.411, 0.117],
        lean: 0.26,
        curl: 0.34,
        clump: 0.68,
        heads: 0.0,
        dryness: 0.035,
        variation: 0.28,
    },
    // Fine fescue spans several species. This is a soft, arching red fescue.
    Profile {
        name: "Fine fescue",
        height: 0.08,
        width: 0.002,
        root: [0.058, 0.151, 0.054],
        tip: [0.234, 0.422, 0.135],
        lean: 0.81,
        curl: 0.82,
        clump: 0.67,
        heads: 0.0,
        dryness: 0.05,
        variation: 0.32,
    },
    // Low, close-cut, stolon-forming turf at fairway scale.
    // https://www.turffiles.ncsu.edu/grasses/creeping-bentgrass/
    // https://www.k-state.edu/turf/resources/lawn-problem-solver/problem-solver/weeds/grassy/creeping-bentgrass/
    Profile {
        name: "Creeping bentgrass",
        height: 0.015,
        width: 0.0035,
        root: [0.098, 0.214, 0.084],
        tip: [0.302, 0.481, 0.178],
        lean: 0.82,
        curl: 0.23,
        clump: 0.12,
        heads: 0.0,
        dryness: 0.026,
        variation: 0.23,
    },
];
