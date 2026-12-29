//! Summer prairie stands. Height represents foliage, with flowering stems
//! extending above it. Pigments and head fractions are artistic estimates.
//! The shared seed head shader only approximates species-specific flowers.

use super::Profile;

pub(super) const TYPES: &[Profile] = &[
    // Panicum virgatum. Cool green columns with a haze of fine flowering stems.
    // https://plants.ces.ncsu.edu/plants/panicum-virgatum/
    Profile {
        name: "Switchgrass",
        height: 1.08,
        width: 0.017,
        root: [0.032, 0.092, 0.034],
        tip: [0.205, 0.362, 0.148],
        lean: 0.21,
        curl: 1.16,
        clump: 0.86,
        heads: 0.065,
        dryness: 0.085,
        variation: 0.36,
    },
    // Andropogon gerardii. Tall, upright blue-green bunches with broad blades.
    // https://plants.ces.ncsu.edu/plants/andropogon-gerardi/common-name/big-bluestem/
    Profile {
        name: "Big bluestem",
        height: 1.45,
        width: 0.012,
        root: [0.035, 0.081, 0.046],
        tip: [0.18, 0.285, 0.147],
        lean: 0.11,
        curl: 0.79,
        clump: 0.89,
        heads: 0.07,
        dryness: 0.14,
        variation: 0.41,
    },
    // Schizachyrium scoparium. Slimmer, bluer tussocks with arching ends.
    // https://plants.ces.ncsu.edu/plants/schizachyrium-scoparium/
    Profile {
        name: "Little bluestem",
        height: 0.76,
        width: 0.006,
        root: [0.051, 0.096, 0.072],
        tip: [0.264, 0.38, 0.279],
        lean: 0.33,
        curl: 0.66,
        clump: 0.98,
        heads: 0.038,
        dryness: 0.077,
        variation: 0.43,
    },
    // Sporobolus heterolepis. Fine, fountain-shaped crowns with scattered stems.
    // https://hort.extension.wisc.edu/articles/prairie-dropseed-sporobolus-heterolepis/
    Profile {
        name: "Prairie dropseed",
        height: 0.68,
        width: 0.004,
        root: [0.037, 0.112, 0.043],
        tip: [0.255, 0.402, 0.171],
        lean: 0.49,
        curl: 1.74,
        clump: 1.0,
        heads: 0.034,
        dryness: 0.068,
        variation: 0.36,
    },
    // Bouteloua gracilis. Low, fine-textured shortgrass on dry ground.
    // https://extension.colostate.edu/resource/native-grasses-for-use-in-colorado-landscapes/
    Profile {
        name: "Blue grama",
        height: 0.21,
        width: 0.0035,
        root: [0.116, 0.132, 0.061],
        tip: [0.365, 0.37, 0.167],
        lean: 0.57,
        curl: 1.03,
        clump: 0.82,
        heads: 0.063,
        dryness: 0.39,
        variation: 0.44,
    },
];
