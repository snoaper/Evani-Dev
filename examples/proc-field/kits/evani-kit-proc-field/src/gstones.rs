// evani-block slot: pebbles 22800
// evani-block feature: gstones
// evani-block beats: gboulders
// The Gothic small stones' scene (feature `gstones`, Evani.commons column
// 228, Gothic Hand-Drawn; it turns on `gboulders` to reuse its grey rock
// studio set, and is drawn in its place).

//! The Gothic small stones' live scene (feature `gstones`, Evani.commons
//! column 228, Gothic Hand-Drawn): the procedural library's small-stone
//! scatter (`rocks-small-stones`) on the Gothic boulders' grey rock studio
//! set. The boulders' scene (src/gboulders.rs) draws it: with `gstones` on it
//! loads the small stones instead of the boulders and frames them closer.
//! `kit.proc_field.gboulders_view` picks the view, as for the boulders.

use evani_core::ecs::World;
use evani_core::plugin::{PluginContext, PluginError};

/// Builds the boulders' scene, which loads the small stones under `gstones`.
pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    crate::gboulders::build(kit)
}

/// Draws the boulders' scene with the small stones.
pub fn draw(world: &mut World) {
    crate::gboulders::draw(world);
}
