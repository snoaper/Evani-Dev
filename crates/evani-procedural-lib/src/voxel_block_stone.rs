// evani-block mod: feature = "voxel-block-stone"
// evani-block voxel: voxel_block_stone::BLOCK
//! Stone (voxel block, the Voxel style WK08): mauve grey, never neutral
//! grey, the host rock of the ores. From Satoshi's Deep (block kind 2,
//! `STONE`, batch B1; its record `blocks/002-stone.json`, its draft
//! `commons/blocks/voxel-block-stone@voxel`), MIT.
//!
//! A 1 m block on the 16-texel grid, the Mottle look on every face: soft
//! blotches, each block's own tone, a lighter upper-left edge and a darker
//! lower-right seam, some blocks split into four smaller stones. Its
//! default seed is the game's kind id, so the default build has the game's
//! texels exactly; another seed is a new variation in the same style.

use evani_voxel::{Block, Look, Size};

/// The block.
pub const BLOCK: Block = Block {
    key: "voxel-block-stone",
    id: "block-stone",
    name: "Stone",
    seed: 2,
    ramp: [0x6f5f73, 0x877486, 0x9c8794, 0xb59fa7],
    size: Size::Large,
    looks: [Look::MOTTLE, Look::MOTTLE, Look::MOTTLE],
    glow: 0.0,
    light: 0,
    dark: false,
    host: None,
    lip: None,
};
