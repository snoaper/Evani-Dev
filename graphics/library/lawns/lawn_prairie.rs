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
        width: 0.012,
        root: [0.064, 0.155, 0.072],
        tip: [0.255, 0.416, 0.187],
        lean: 0.19,
        curl: 0.54,
        clump: 0.68,
        heads: 0.11,
        dryness: 0.06,
        variation: 0.23,
    },
    // Andropogon gerardii. Tall, upright blue-green bunches with broad blades.
    // https://plants.ces.ncsu.edu/plants/andropogon-gerardi/common-name/big-bluestem/
    Profile {
        name: "Big bluestem",
        height: 1.45,
        width: 0.0095,
        root: [0.051, 0.131, 0.072],
        tip: [0.203, 0.354, 0.181],
        lean: 0.15,
        curl: 0.43,
        clump: 0.82,
        heads: 0.045,
        dryness: 0.09,
        variation: 0.31,
    },
    // Schizachyrium scoparium. Slimmer, bluer tussocks with arching ends.
    // https://plants.ces.ncsu.edu/plants/schizachyrium-scoparium/
    Profile {
        name: "Little bluestem",
        height: 0.76,
        width: 0.005,
        root: [0.081, 0.146, 0.102],
        tip: [0.245, 0.362, 0.235],
        lean: 0.24,
        curl: 0.85,
        clump: 0.91,
        heads: 0.07,
        dryness: 0.16,
        variation: 0.35,
    },
    // Sporobolus heterolepis. Fine, fountain-shaped crowns with scattered stems.
    // https://hort.extension.wisc.edu/articles/prairie-dropseed-sporobolus-heterolepis/
    Profile {
        name: "Prairie dropseed",
        height: 0.68,
        width: 0.0025,
        root: [0.086, 0.161, 0.032],
        tip: [0.31, 0.44, 0.092],
        lean: 0.44,
        curl: 1.46,
        clump: 0.96,
        heads: 0.025,
        dryness: 0.11,
        variation: 0.24,
    },
    // Bouteloua gracilis. Low, fine-textured shortgrass on dry ground.
    // https://extension.colostate.edu/resource/native-grasses-for-use-in-colorado-landscapes/
    Profile {
        name: "Blue grama",
        height: 0.21,
        width: 0.002,
        root: [0.123, 0.174, 0.069],
        tip: [0.365, 0.424, 0.159],
        lean: 0.47,
        curl: 0.82,
        clump: 0.76,
        heads: 0.085,
        dryness: 0.24,
        variation: 0.32,
    },
];
