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
        width: 0.009,
        root: [0.042, 0.113, 0.055],
        tip: [0.188, 0.342, 0.163],
        lean: 0.13,
        curl: 0.29,
        clump: 0.61,
        heads: 0.11,
        dryness: 0.04,
        variation: 0.28,
    },
    // Dactylis glomerata: dense bunches with long, folded, arching leaves.
    // https://gobotany.nativeplanttrust.org/species/dactylis/glomerata/
    // https://www.illinoiswildflowers.info/grasses/plants/orchard_grass.htm
    Profile {
        name: "Orchardgrass",
        height: 0.92,
        width: 0.010,
        root: [0.023, 0.092, 0.067],
        tip: [0.102, 0.284, 0.171],
        lean: 0.24,
        curl: 0.57,
        clump: 0.78,
        heads: 0.09,
        dryness: 0.045,
        variation: 0.31,
    },
    // Alopecurus pratensis: a fresh spring stand with diffuse, upright culms.
    // https://gobotany.nativeplanttrust.org/species/alopecurus/pratensis/
    // https://conditions.illinoiswildflowers.info/grasses/plants/mdw_fxtail.htm
    Profile {
        name: "Meadow foxtail",
        height: 0.58,
        width: 0.0075,
        root: [0.036, 0.119, 0.039],
        tip: [0.142, 0.314, 0.105],
        lean: 0.22,
        curl: 0.48,
        clump: 0.41,
        heads: 0.13,
        dryness: 0.021,
        variation: 0.26,
    },
    // Anthoxanthum odoratum: a low, finer stand with maturing golden heads.
    // https://gobotany.nativeplanttrust.org/species/anthoxanthum/odoratum/
    // https://gobotany.nativeplanttrust.org/dkey/anthoxanthum/
    Profile {
        name: "Sweet vernal grass",
        height: 0.37,
        width: 0.0055,
        root: [0.078, 0.155, 0.038],
        tip: [0.314, 0.398, 0.103],
        lean: 0.18,
        curl: 0.38,
        clump: 0.64,
        heads: 0.15,
        dryness: 0.13,
        variation: 0.29,
    },
    // Agrostis gigantea: clustered stems, green leaves below the open panicle.
    // https://gobotany.nativeplanttrust.org/species/agrostis/gigantea/
    // https://gobotany.nativeplanttrust.org/dkey/agrostis/
    Profile {
        name: "Redtop",
        height: 0.67,
        width: 0.006,
        root: [0.035, 0.124, 0.052],
        tip: [0.178, 0.369, 0.125],
        lean: 0.17,
        curl: 0.33,
        clump: 0.72,
        heads: 0.14,
        dryness: 0.055,
        variation: 0.31,
    },
];
