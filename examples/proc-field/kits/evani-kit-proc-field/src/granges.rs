// evani-block slot: mountain 21200
// evani-block feature: granges
// evani-block beats: ranges, mountains

//! Gothic mountain ranges (feature `granges`, Evani.commons column 212,
//! round 1): the range scene (src/ranges.rs) in the Gothic Hand-Drawn style
//! (WK16): the range's own Gothic land, the Gothic Mountains massif merged in
//! with its own blocks, the dome's Gothic sky and the fog's ink haze, under
//! the reference's two cameras.

use evani_core::plugin::{PluginContext, PluginError};

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    super::ranges::build_styled(kit, true)
}

pub use super::ranges::draw;
