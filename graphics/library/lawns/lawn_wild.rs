//! Coastal and wetland canopies in summer. Heights approximate the stand,
//! widths the leaves. Linear colours and growth angles are visual estimates.

use super::Profile;

pub(super) const TYPES: &[Profile] = &[
    // Ammophila breviligulata. Many narrow, folding leaves from each crown.
    // https://plants.usda.gov/DocumentLibrary/plantguide/pdf/pg_ambr.pdf
    Profile {
        name: "American beachgrass",
        height: 0.74,
        width: 0.007,
        root: [0.14, 0.205, 0.095],
        tip: [0.43, 0.49, 0.235],
        lean: 0.32,
        curl: 0.58,
        clump: 0.86,
        heads: 0.08,
        dryness: 0.24,
        variation: 0.34,
    },
    // Spartina patens. Fine wires bend together in low, sweeping patches.
    // https://www.nrcs.usda.gov/plantmaterials/njpmcrb12127.pdf
    // https://plants.sc.egov.usda.gov/DocumentLibrary/plantguide/pdf/pg_SPPA.pdf
    Profile {
        name: "Saltmeadow cordgrass",
        height: 0.58,
        width: 0.004,
        root: [0.065, 0.135, 0.032],
        tip: [0.31, 0.395, 0.095],
        lean: 0.75,
        curl: 1.18,
        clump: 0.78,
        heads: 0.05,
        dryness: 0.14,
        variation: 0.22,
    },
    // Deschampsia cespitosa. Dense basal tufts with a haze of fine heads.
    // https://plants.usda.gov/DocumentLibrary/plantguide/pdf/pg_deca18.pdf
    Profile {
        name: "Tufted hairgrass",
        height: 0.425,
        width: 0.0035,
        root: [0.052, 0.128, 0.052],
        tip: [0.26, 0.375, 0.115],
        lean: 0.42,
        curl: 0.91,
        clump: 0.98,
        heads: 0.23,
        dryness: 0.085,
        variation: 0.31,
    },
    // Phalaris arundinacea. Flat, broad leaves in a dense continuous stand.
    // https://www.nwcb.wa.gov/weeds/reed-canarygrass
    Profile {
        name: "Reed canary grass",
        height: 1.12,
        width: 0.015,
        root: [0.085, 0.175, 0.055],
        tip: [0.325, 0.455, 0.15],
        lean: 0.23,
        curl: 0.56,
        clump: 0.34,
        heads: 0.14,
        dryness: 0.075,
        variation: 0.21,
    },
    // Phragmites australis. A short stand within the renderer's 2 m limit.
    // The single-blade profile approximates culms and plumes at a distance.
    // https://ipm.cahnr.uconn.edu/invasive_plants_common_reed/
    // https://plant-directory.ifas.ufl.edu/plant-directory/phragmites-australis/
    Profile {
        name: "Common reed",
        height: 1.65,
        width: 0.032,
        root: [0.08, 0.145, 0.067],
        tip: [0.255, 0.365, 0.175],
        lean: 0.115,
        curl: 0.31,
        clump: 0.49,
        heads: 0.19,
        dryness: 0.115,
        variation: 0.24,
    },
];
