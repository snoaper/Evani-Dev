//! Bright Toon is a 3D Evani look with optional procedural styling modules.

mod daylight;
#[cfg(feature = "geometry")]
mod frontage;
#[cfg(feature = "geometry")]
pub use frontage::frontage;
#[cfg(feature = "effects")]
pub mod effects;
#[cfg(feature = "geometry")]
pub mod geometry;
#[cfg(feature = "geometry")]
pub mod grove;
#[cfg(feature = "geometry")]
pub mod meadow;
mod recipes;
#[cfg(feature = "finish")]
mod specular;
#[cfg(any(feature = "textures", feature = "layering"))]
pub mod surface;
#[cfg(feature = "water")]
pub mod water;

use evani_core::effects::StyleClasses;
use evani_core::plugin::{LookContext, LookPlugin, PluginError};

pub use recipes::{Finish, Recipe, country_palette};

pub const ID: &str = "bright-toon";

/// A sunny candy-colour look for Evani's forward renderer.
#[derive(Debug, Clone, Copy, Default)]
pub struct BrightToonLook;

impl LookPlugin for BrightToonLook {
    fn name(&self) -> &'static str {
        ID
    }

    fn version(&self) -> Option<&'static str> {
        Some(env!("CARGO_PKG_VERSION"))
    }

    fn points(&self) -> u32 {
        2
    }

    fn styles(&self) -> StyleClasses {
        StyleClasses::THREE_D
    }

    fn build(&self, look: &mut LookContext) -> Result<(), PluginError> {
        look.palette(ID, &Finish::ALL.map(|finish| finish.recipe().color));
        for finish in Finish::ALL {
            look.material(finish.material());
        }

        look.shader_slot("toon_ramp", daylight::RAMP)?;
        look.shader_slot("rim", daylight::RIM)?;
        look.shader_slot("tonemap", evani_look_toon::TONEMAP_BODY)?;
        #[cfg(feature = "finish")]
        look.shader_slot("mesh_finish", specular::BODY)?;

        look.post_effect("shadows", true);
        look.post_effect("bloom", true);
        daylight::install(look)?;
        Ok(())
    }
}
