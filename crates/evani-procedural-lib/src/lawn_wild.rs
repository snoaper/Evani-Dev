//! Coastal and wetland canopies in summer. Heights approximate the stand,
//! widths the leaves. Linear colours and growth angles are visual estimates.

use super::Profile;

pub(super) const TYPES: &[Profile] = &[
    // Ammophila breviligulata. Many narrow, folding leaves from each crown.
    // https://plants.usda.gov/DocumentLibrary/plantguide/pdf/pg_ambr.pdf
    Profile {
        name: "American beachgrass",
        height: 0.74,
        width: 0.008,
        root: [0.073, 0.12, 0.028],
        tip: [0.33, 0.36, 0.135],
        lean: 0.27,
        curl: 0.69,
        clump: 0.97,
        heads: 0.11,
        dryness: 0.32,
        variation: 0.42,
    },
    // Spartina patens. Fine wires bend together in low, sweeping patches.
    // https://www.nrcs.usda.gov/plantmaterials/njpmcrb12127.pdf
    // https://plants.sc.egov.usda.gov/DocumentLibrary/plantguide/pdf/pg_SPPA.pdf
    Profile {
        name: "Saltmeadow cordgrass",
        height: 0.58,
        width: 0.005,
        root: [0.041, 0.098, 0.021],
        tip: [0.36, 0.46, 0.105],
        lean: 0.91,
        curl: 1.35,
        clump: 0.96,
        heads: 0.025,
        dryness: 0.1,
        variation: 0.32,
    },
    // Deschampsia cespitosa. Dense basal tufts with a haze of fine heads.
    // https://plants.usda.gov/DocumentLibrary/plantguide/pdf/pg_deca18.pdf
    Profile {
        name: "Tufted hairgrass",
        height: 0.425,
        width: 0.0045,
        root: [0.029, 0.103, 0.021],
        tip: [0.235, 0.445, 0.088],
        lean: 0.54,
        curl: 0.78,
        clump: 1.0,
        heads: 0.095,
        dryness: 0.065,
        variation: 0.33,
    },
    // Phalaris arundinacea. Flat, broad leaves in a dense continuous stand.
    // https://www.nwcb.wa.gov/weeds/reed-canarygrass
    Profile {
        name: "Reed canary grass",
        height: 1.12,
        width: 0.018,
        root: [0.034, 0.108, 0.032],
        tip: [0.17, 0.307, 0.078],
        lean: 0.265,
        curl: 0.77,
        clump: 0.46,
        heads: 0.105,
        dryness: 0.044,
        variation: 0.28,
    },
    // Phragmites australis. A short stand within the renderer's 2 m limit.
    // The single-blade profile approximates culms and plumes at a distance.
    // https://ipm.cahnr.uconn.edu/invasive_plants_common_reed/
    // https://plant-directory.ifas.ufl.edu/plant-directory/phragmites-australis/
    Profile {
        name: "Common reed",
        height: 1.65,
        width: 0.041,
        root: [0.029, 0.085, 0.029],
        tip: [0.169, 0.256, 0.089],
        lean: 0.074,
        curl: 0.47,
        clump: 0.37,
        heads: 0.135,
        dryness: 0.074,
        variation: 0.33,
    },
];
