//! Morrow Mist uses the shared isles course and controller.
use evani_core::plugin::{KitPlugin, PluginContext, PluginError};
pub use evani_kit_bright_toon_isles::{Player, configure, configure_seeded, gallery};
pub struct SilhouetteIslesKitPlugin;
impl KitPlugin for SilhouetteIslesKitPlugin {
    fn name(&self) -> &'static str {
        "silhouette-isles"
    }
    fn version(&self) -> Option<&'static str> {
        Some(env!("CARGO_PKG_VERSION"))
    }
    fn build(&self, k: &mut PluginContext) -> Result<(), PluginError> {
        evani_kit_bright_toon_isles::BrightToonIslesKitPlugin.build(k)
    }
}
