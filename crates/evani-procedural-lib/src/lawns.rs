//! Species-inspired stands. Dimensions are metres, colours linear RGB.
use super::{short_grass_mown, short_grass_overgrown, short_grass_pasture};
use evani_core::params::ParamValue;
#[path = "lawn_cool.rs"]
mod cool;
#[path = "lawn_meadow.rs"]
mod meadow;
#[path = "lawn_prairie.rs"]
mod prairie;
#[path = "lawn_warm.rs"]
mod warm;
#[path = "lawn_wild.rs"]
mod wild;
struct Profile {
    name: &'static str,
    height: f32,
    width: f32,
    root: [f32; 3],
    tip: [f32; 3],
    lean: f32,
    curl: f32,
    clump: f32,
    heads: f32,
    dryness: f32,
    variation: f32,
}
const GROUPS: [&[Profile]; 5] = [
    cool::TYPES,
    warm::TYPES,
    prairie::TYPES,
    meadow::TYPES,
    wild::TYPES,
];
/// Highest selectable ID. Zero is the original pasture.
pub const LAWN_COUNT: usize = 2
    + cool::TYPES.len()
    + warm::TYPES.len()
    + prairie::TYPES.len()
    + meadow::TYPES.len()
    + wild::TYPES.len();
fn profile(id: usize) -> Option<&'static Profile> {
    GROUPS.into_iter().flatten().nth(id.checked_sub(3)?)
}
/// Extra metres of clearance for photographing mature stands.
pub fn lawn_camera_lift(id: usize) -> f32 {
    profile(id).map_or(0., |p| (p.height - 0.55).max(0.))
}
/// Display label for a valid selection.
pub fn lawn_name(id: usize) -> Option<&'static str> {
    match id {
        0 => Some("Grazed pasture"),
        1 => Some("Mown lawn"),
        2 => Some("Overgrown lawn"),
        _ => profile(id).map(|p| p.name),
    }
}
/// Complete replacement for the pasture settings. Unknown IDs restore pasture.
pub fn lawn_recipe(id: usize) -> Vec<(&'static str, ParamValue)> {
    use ParamValue::{Color, F32};
    let Some(p) = profile(id) else {
        return match id {
            1 => short_grass_mown(),
            2 => short_grass_overgrown(),
            _ => short_grass_pasture(),
        };
    };
    let mut recipe = short_grass_mown();
    let tall = p.height > 0.16;
    for (key, v) in &mut recipe {
        *v = match key.strip_prefix("material.grass.lawn.") {
            // Reserve enough rows for ears even on Medium. Trade stalk count for curvature.
            None if tall && *key == "material.grass.segments" => F32(0.70),
            None if tall && *key == "material.grass.blades" => F32(0.24),
            Some("height") => F32(p.height),
            Some("width") => F32(p.width),
            Some("root") => Color(p.root),
            Some("tip") => Color(p.tip),
            Some("lean") => F32(p.lean),
            Some("curl") => F32(p.curl),
            Some("clump") => F32(p.clump),
            Some("heads") => F32(p.heads),
            Some("dryness") => F32(p.dryness),
            Some("variation") => F32(p.variation),
            // Loose panicles, compact spikes and reeds use different silhouettes.
            // The shared dry pigment also colours ripe florets. Preserve
            // greener leaves underneath the redtop and bluestem flowers.
            Some("dry") if tall => Color(match id {
                16 | 24 => [0.34, 0.115, 0.083],
                17 | 25 => [0.52, 0.43, 0.26],
                19 => [0.35, 0.23, 0.105],
                29 => [0.36, 0.245, 0.17],
                _ => [0.425, 0.338, 0.155],
            }),
            Some("head_form") => F32(match id {
                16 => 1.0,
                19 => 2.0,
                _ => 0.0,
            }),
            Some("ear_width") => F32(match id {
                16 => 0.042,
                19 => 0.015,
                15 | 18 | 21 | 24 | 27 | 28 => 0.024,
                29 => 0.047,
                _ => 0.0,
            }),
            Some("mottle") if tall => F32(0.38),
            Some("patch_light") if tall => F32(0.32),
            Some("clump_tone") if tall => F32(0.76),
            Some("fine") if tall => F32(0.),
            Some("stiffness") if tall => F32(0.8),
            Some("height_var") if tall => F32(0.23),
            Some("uneven") if tall => F32(0.14),
            Some("tuft") if tall => F32(p.clump * 0.78),
            Some("density") if id == 19 => F32(1950.0),
            Some("density") if tall => F32(650.),
            _ => continue,
        };
    }
    recipe
}
