//! Apricot Coast uses the shared isles course and controller.
use evani_core::plugin::{KitPlugin, PluginContext, PluginError};
pub use evani_kit_bright_toon_isles::{Player, configure, configure_seeded, gallery};
pub struct WatercolourIslesKitPlugin;
impl KitPlugin for WatercolourIslesKitPlugin {
    fn name(&self) -> &'static str {
        "watercolour-isles"
    }
    fn version(&self) -> Option<&'static str> {
        Some(env!("CARGO_PKG_VERSION"))
    }
    fn build(&self, k: &mut PluginContext) -> Result<(), PluginError> {
        evani_kit_bright_toon_isles::BrightToonIslesKitPlugin.build(k)
    }
}
