//! The paints the two pine material blocks lend what is built from them
//! (Evani.commons column 98, Pine trees, 2026-11-25): the pine bark block
//! (`material:bark.pine`, column 96, [`crate::pine_bark`]) and the pine
//! needles block (`material:needle.pine`, column 108,
//! [`crate::pine_needles`]), each exactly as its folded version paints its
//! own studio piece. Nothing here draws a block or changes its paint: the
//! bark slab's paints are read from the slab itself, the needles' from the
//! twig's own paint functions, so a tree (or a forest of them) wears the
//! blocks' current versions and changes when they do.
//!
//! [`crate::linked::surface`] gives these to the engine's composition (a
//! `surface` link to either block resolves to its paint here), and
//! [`crate::pine`] dresses its trunk, boughs and needle tufts in them.

#[cfg(feature = "material-bark-pine")]
use std::sync::OnceLock;

#[cfg(any(feature = "material-bark-pine", feature = "material-needles-pine"))]
use evani_procedural::surface::{Surface, srgb_to_linear};

/// Colour A of the bark slab's paint a trunk wears: the weathered grey-tan
/// top flakes of an old pine's plates, in their dry crackle (sRGB bytes; the
/// slab's "GREY" tone, picked by its colour so the slab's own part order
/// never matters).
#[cfg(feature = "material-bark-pine")]
pub const BARK_TRUNK: [u8; 3] = [160, 142, 128];

/// Every paint of the pine bark slab (its folded version at its own seed),
/// read once from the slab itself.
#[cfg(feature = "material-bark-pine")]
pub fn bark_paints() -> &'static [Surface] {
    static PAINTS: OnceLock<Vec<Surface>> = OnceLock::new();
    PAINTS.get_or_init(|| {
        crate::pine_bark::piece(crate::pine_bark::SEED, 0.25)
            .into_iter()
            .filter_map(|p| p.surface)
            .collect()
    })
}

/// The slab's paint whose colour A is nearest `srgb`.
#[cfg(feature = "material-bark-pine")]
pub fn bark_tone(srgb: [u8; 3]) -> Option<Surface> {
    let want = srgb.map(srgb_to_linear);
    let gap = |s: &Surface| {
        let a = s.base_rgb();
        (0..3).map(|k| (a[k] - want[k]).powi(2)).sum::<f32>()
    };
    bark_paints()
        .iter()
        .copied()
        .min_by(|a, b| gap(a).total_cmp(&gap(b)))
}

/// The pine bark block's paint for a trunk ([`BARK_TRUNK`]): what a
/// `surface` link to `material:bark.pine` dresses.
#[cfg(feature = "material-bark-pine")]
pub fn bark_trunk() -> Option<Surface> {
    bark_tone(BARK_TRUNK)
}

/// The pine needles block's paint for its needles (the twig's own,
/// [`crate::pine_needles::needles`] at the twig's seed): what a `surface`
/// link to `material:needle.pine` dresses.
#[cfg(feature = "material-needles-pine")]
pub fn needles() -> Surface {
    crate::pine_needles::needles(crate::pine_needles::SEED)
}

/// The block's young needles near a shoot's tip, made as the twig makes
/// them: its needle paint in the twig's young colours.
#[cfg(feature = "material-needles-pine")]
pub fn young() -> Surface {
    let s = crate::pine_needles::needles(crate::pine_needles::SEED ^ 0x3c);
    let lin = |c: [u8; 3]| c.map(srgb_to_linear);
    s.set_colour(0, lin(crate::pine_needles::YOUNG_A))
        .set_colour(1, lin(crate::pine_needles::YOUNG_B))
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "material-bark-pine")]
    #[test]
    fn the_bark_slab_lends_its_trunk_paint() {
        let all = super::bark_paints();
        assert!(all.len() >= 6, "{} paints", all.len());
        let trunk = super::bark_trunk();
        assert!(trunk.is_some());
        // Exactly one of the slab's own paints, not a copy made here.
        assert!(all.iter().any(|s| Some(*s) == trunk));
    }

    #[cfg(feature = "material-needles-pine")]
    #[test]
    fn the_needles_are_the_twigs_own_paint() {
        assert_eq!(
            super::needles().block,
            crate::pine_needles::needles(crate::pine_needles::SEED).block
        );
        assert_ne!(super::young().base_rgb(), super::needles().base_rgb());
    }
}
