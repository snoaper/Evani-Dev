// evani-block slot: mountain 22200
// evani-block feature: gmountains
// evani-block beats: mountains

use evani_core::plugin::{PluginContext, PluginError};

pub fn build(kit: &mut PluginContext) -> Result<(), PluginError> {
    super::mountains::build_styled(kit, true)
}

pub use super::mountains::draw;
