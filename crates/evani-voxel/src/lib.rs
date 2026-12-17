//! evani-voxel: voxel blocks for Evani.Dev games and Evani.commons
//! (docs/VOXEL_STYLE.md; the numbers: catalog/voxel-standard.json).
//!
//! - [`size`]: the four block sizes (F1): Large 1 m, Medium 25 cm, Fine
//!   6.25 cm, Tiny 3.125 cm, and the texel grids (S1).
//! - [`palette`]: the palette rules P1 to P5, the one copy `cargo xtask
//!   check` (a game's `voxel-blocks.json`) and the library's voxel blocks
//!   both use.
//! - [`block`]: a block kind as plain data (its four-step ramp, size, face
//!   looks, glow and light), what an Evani.commons voxel block item is.
//! - [`surface`]: what a texel of a block face shows (S2, S4): whose ramp,
//!   where on it and its glow, ported from Satoshi's Deep's surface code
//!   (all 24 families, lips, accents and the four overlays); built to a
//!   seed, re-seedable.
//! - [`mesh`]: the greedy rectangle mesher (one quad per largest rectangle
//!   of one colour) and the painted shell of a block, or of a box of blocks;
//!   [`mesh::grid_problem`] holds a shell to whole cubes of its size.
//! - [`record`]: a block's file is a plain block record of one of the four
//!   sizes, never scaled (`commons pack` refuses another: `voxel-size`).
//!
//! Plain Rust, no dependencies, deterministic (no clock, no randomness
//! beyond the seeded hash). A game downloads it only when it lists a voxel
//! block (evani-procedural-lib's `voxel-blocks`).

pub mod block;
pub mod mesh;
pub mod palette;
pub mod record;
pub mod size;
pub mod surface;

pub use block::{Block, Face, Family, Lip, Look, Other, Overlay, OverlayKind, Ramp};
pub use size::Size;
