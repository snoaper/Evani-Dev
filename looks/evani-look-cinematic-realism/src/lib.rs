//! Cinematic Realism, driven by WK24.
pub mod assembly;
pub mod atelier;
#[cfg(feature = "sculpt")]
pub mod bend;
#[cfg(feature = "bounce")]
pub mod bounce;
pub mod connections;
#[cfg(feature = "sculpt")]
pub mod countryside;
#[cfg(feature = "sculpt")]
pub mod coupe;
pub mod daylight;
#[cfg(feature = "sculpt")]
pub mod mill;
#[cfg(feature = "sculpt")]
pub mod overlook;
#[cfg(feature = "sculpt")]
pub mod seam;
#[cfg(feature = "shutter")]
pub mod shutter;
#[cfg(feature="river")]
pub mod river;
#[cfg(feature = "surface")]
pub mod surface;
#[cfg(feature = "sculpt")]
pub mod village;
#[cfg(feature = "sculpt")]
pub mod walker;
use evani_core::{
    effects::StyleClasses,
    plugin::{LookContext, LookPlugin, PluginError},
};
pub const ID: &str = "cinematic-realism";
#[derive(Default, Debug, Clone, Copy)]
pub struct CinematicRealismLook;
impl LookPlugin for CinematicRealismLook {
    fn name(&self) -> &'static str {
        ID
    }
    fn version(&self) -> Option<&'static str> {
        Some(env!("CARGO_PKG_VERSION"))
    }
    fn points(&self) -> u32 {
        5
    }
    fn styles(&self) -> StyleClasses {
        StyleClasses::THREE_D
    }
    fn build(&self, look: &mut LookContext) -> Result<(), PluginError> {
        daylight::register(look)
    }
}
