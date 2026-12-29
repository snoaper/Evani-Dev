//! Temperate hay meadows. Heights represent stands near flowering, widths
//! individual blades in metres. Colour and habit are rendering choices.
//! The shared head shader approximates each species' flower structure.

use super::Profile;

pub(super) const TYPES: &[Profile] = &[
    // Phleum pratense: upright, cool green, small groups of flowering stems.
    // https://gobotany.nativeplanttrust.org/species/phleum/pratense/
    // https://conditions.illinoiswildflowers.info/grasses/plants/timothy.htm
    Profile {
        name: "Timothy",
        height: 0.76,
        width: 0.0075,
        root: [0.115, 0.205, 0.083],
        tip: [0.345, 0.47, 0.215],
        lean: 0.25,
        curl: 0.36,
        clump: 0.52,
        heads: 0.18,
        dryness: 0.09,
        variation: 0.22,
    },
    // Dactylis glomerata: dense bunches with long, folded, arching leaves.
    // https://gobotany.nativeplanttrust.org/species/dactylis/glomerata/
    // https://www.illinoiswildflowers.info/grasses/plants/orchard_grass.htm
    Profile {
        name: "Orchardgrass",
        height: 0.92,
        width: 0.0095,
        root: [0.08, 0.185, 0.095],
        tip: [0.265, 0.41, 0.225],
        lean: 0.52,
        curl: 0.94,
        clump: 0.89,
        heads: 0.105,
        dryness: 0.11,
        variation: 0.34,
    },
    // Alopecurus pratensis: a fresh spring stand with diffuse, upright culms.
    // https://gobotany.nativeplanttrust.org/species/alopecurus/pratensis/
    // https://conditions.illinoiswildflowers.info/grasses/plants/mdw_fxtail.htm
    Profile {
        name: "Meadow foxtail",
        height: 0.58,
        width: 0.006,
        root: [0.095, 0.22, 0.055],
        tip: [0.315, 0.485, 0.14],
        lean: 0.21,
        curl: 0.55,
        clump: 0.34,
        heads: 0.24,
        dryness: 0.035,
        variation: 0.19,
    },
    // Anthoxanthum odoratum: a low, finer stand with maturing golden heads.
    // https://gobotany.nativeplanttrust.org/species/anthoxanthum/odoratum/
    // https://gobotany.nativeplanttrust.org/dkey/anthoxanthum/
    Profile {
        name: "Sweet vernal grass",
        height: 0.34,
        width: 0.004,
        root: [0.16, 0.22, 0.055],
        tip: [0.465, 0.485, 0.17],
        lean: 0.37,
        curl: 0.64,
        clump: 0.46,
        heads: 0.21,
        dryness: 0.27,
        variation: 0.31,
    },
    // Agrostis gigantea: clustered stems, warm tips suggest the red panicle.
    // https://gobotany.nativeplanttrust.org/species/agrostis/gigantea/
    // https://gobotany.nativeplanttrust.org/dkey/agrostis/
    Profile {
        name: "Redtop",
        height: 0.67,
        width: 0.005,
        root: [0.125, 0.205, 0.08],
        tip: [0.48, 0.365, 0.215],
        lean: 0.29,
        curl: 0.46,
        clump: 0.63,
        heads: 0.29,
        dryness: 0.145,
        variation: 0.37,
    },
];
