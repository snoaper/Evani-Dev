//! The palette: every pixel of every scene is one of these four-step ramps
//! (WK10 "fine blocks with four light steps"), dark to light, sRGB.
//!
//! The four WK10 anchors are kept as the second step of their ramps:
//! Cobble 89,84,77 (`COBBLE[1]`), Timber 82,51,26 (`TIMBER[1]`),
//! Water 20,64,102 (`WATER[1]`), Lantern 255,158,51 (`LANTERN[1]`).
//! Shadows lean cool violet and lights lean warm orange (sunset).

/// A material: its id (index into [`RAMPS`]) and name.
pub type Mat = u8;

pub const EMPTY: Mat = 0;
pub const COBBLE: Mat = 1;
pub const STONE: Mat = 2;
pub const LIMESTONE: Mat = 3;
pub const TIMBER: Mat = 4;
pub const DARKWOOD: Mat = 5;
pub const IRON: Mat = 6;
pub const SLATE: Mat = 7;
pub const RED: Mat = 8;
pub const CREAM: Mat = 9;
pub const IVY: Mat = 10;
pub const PINK: Mat = 11;
pub const GOLD: Mat = 12;
pub const LANTERN: Mat = 13;
pub const WATER: Mat = 14;
pub const SOIL: Mat = 15;
pub const ROPE: Mat = 16;
pub const BURLAP: Mat = 17;
pub const TEAL: Mat = 18;
pub const PURPLE: Mat = 19;
pub const ROCK: Mat = 20;
pub const LEAF: Mat = 21;
pub const FIRE: Mat = 22;
pub const MOSS: Mat = 23;
pub const SKY: Mat = 24;
pub const DUSK: Mat = 25;
pub const SUN: Mat = 26;

pub const COUNT: usize = 27;

/// Ramps, dark (0) to light (3), sRGB 0xRRGGBB.
pub const RAMPS: [[u32; 4]; COUNT] = [
    [0, 0, 0, 0],                                 // EMPTY
    [0x3a_3038, 0x59_544d, 0x86_7a6a, 0xb7_a184], // COBBLE (WK10 Cobble 89,84,77)
    [0x50_3f45, 0x80_6b5e, 0xae_927a, 0xdd_bf98], // STONE: wall blocks (warm)
    [0x6a_5852, 0x9c_8471, 0xca_ae8c, 0xf0_d9b2], // LIMESTONE: statue
    [0x33_1d16, 0x52_331a, 0x88_552b, 0xbe_8242], // TIMBER (WK10 Timber 82,51,26)
    [0x29_1611, 0x45_2316, 0x6a_3720, 0x96_5631], // DARKWOOD
    [0x22_1e29, 0x3b_3540, 0x5e_5560, 0x8e_8187], // IRON
    [0x22_1e37, 0x36_3358, 0x53_4e7a, 0x7d_759e], // SLATE roof
    [0x48_1020, 0x7a_1b2a, 0xa6_2f2e, 0xd4_583d], // RED banner
    [0x87_6b58, 0xbd_a081, 0xe5_cda4, 0xfe_efca], // CREAM canvas, crest, sail
    [0x1d_3323, 0x2e_542f, 0x4e_7e35, 0x84_ac47], // IVY
    [0x78_2f45, 0xb6_4d63, 0xde_7983, 0xfe_afa6], // PINK flowers
    [0x69_3e14, 0xa6_691c, 0xdf_9f2f, 0xfe_d679], // GOLD brass
    [0xb6_591a, 0xff_9e33, 0xff_c75f, 0xff_efaf], // LANTERN glow (WK10 Lantern 255,158,51)
    [0x0e_2340, 0x14_4066, 0x29_698a, 0x6e_afb7], // WATER (WK10 Water 20,64,102)
    [0x23_150f, 0x39_2316, 0x54_3520, 0x73_4f2b], // SOIL
    [0x59_3f23, 0x89_6939, 0xb7_9459, 0xdb_bf89], // ROPE
    [0x5d_4933, 0x89_6f4f, 0xb4_996f, 0xdb_c69b], // BURLAP sack
    [0x0b_4357, 0x13_8393, 0x33_c1b3, 0x8b_f3db], // TEAL potion
    [0x39_1d59, 0x5d_318f, 0x89_51bf, 0xbf_89e7], // PURPLE potion
    [0x39_2d3d, 0x5b_4951, 0x85_6f69, 0xb3_9987], // ROCK cliffs
    [0x1f_3a33, 0x2f_5a3c, 0x4c_7f43, 0x8a_ad57], // LEAF trees
    [0x9e_2a1c, 0xe8_5a1e, 0xff_a335, 0xff_e38a], // FIRE
    [0x2a_3a26, 0x41_5b2f, 0x66_7f3a, 0x9a_a64e], // MOSS on stone
    [0x5c_4a8a, 0x8a_6aa6, 0xc8_88a8, 0xf2_b8a0], // SKY: violet to rose
    [0x2e_2650, 0x45_3a6e, 0x6a_5585, 0x93_7298], // DUSK: far haze, distant silhouettes
    [0xff_8a3d, 0xff_b45a, 0xff_d68a, 0xff_f4cf], // SUN disc and glow
];

/// Names, for docs and the palette check.
pub const NAMES: [&str; COUNT] = [
    "empty", "cobble", "stone", "limestone", "timber", "darkwood", "iron", "slate", "red", "cream", "ivy", "pink",
    "gold", "lantern", "water", "soil", "rope", "burlap", "teal", "purple", "rock", "leaf", "fire", "moss", "sky",
    "dusk", "sun",
];

/// Materials that glow: drawn at their own light, never shaded by the sun.
pub fn emissive(m: Mat) -> bool {
    matches!(m, LANTERN | FIRE | SUN)
}

/// The colour of `m` at `shade` (clamped to 0..=3) as RGBA.
pub fn rgba(m: Mat, shade: i32) -> [u8; 4] {
    let v = RAMPS[usize::from(m).min(COUNT - 1)][shade.clamp(0, 3) as usize];
    [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]
}

/// The translucent cast-shadow colour on the ground (cool violet).
pub const SHADOW: [u8; 4] = [0x2a, 0x1c, 0x3c, 110];

/// Every colour a scene may use (the four shades of each ramp and the shadow
/// colour), for the palette-lock test.
pub fn all_colours() -> Vec<[u8; 3]> {
    let mut out = Vec::new();
    for (i, r) in RAMPS.iter().enumerate().skip(1) {
        let _ = i;
        for v in r {
            out.push([(v >> 16) as u8, (v >> 8) as u8, *v as u8]);
        }
    }
    out.push([SHADOW[0], SHADOW[1], SHADOW[2]]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wk10_anchor_colours_are_in_their_ramps() {
        assert_eq!(rgba(COBBLE, 1), [89, 84, 77, 255]);
        assert_eq!(rgba(TIMBER, 1), [82, 51, 26, 255]);
        assert_eq!(rgba(WATER, 1), [20, 64, 102, 255]);
        assert_eq!(rgba(LANTERN, 1), [255, 158, 51, 255]);
    }

    #[test]
    fn every_ramp_gets_lighter() {
        for r in RAMPS.iter().skip(1) {
            let lum = |v: u32| ((v >> 16) & 255) * 3 + ((v >> 8) & 255) * 6 + (v & 255);
            for s in 0..3 {
                assert!(lum(r[s]) < lum(r[s + 1]), "{r:x?}");
            }
        }
    }
}
