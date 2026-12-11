// evani-block mod: feature = "terrain-rolling-hills"
//! Rolling hills in Gothic Hand-Drawn (`WK16`, Evani.commons column 202,
//! 2026-12-04): the same land as the photoreal hills ([`crate::terrain::Hills`]:
//! the same seeded, weathered height field, the same square and the same
//! land running on past it), drawn bare, so the hills are made of their
//! blocks as blocks.json links them and nothing of a block is drawn here:
//!
//! * the Turf mix's dark loam (`material:ground.soil.loam`, its Gothic
//!   version, [`crate::soil::gothic::ground`]) dresses the bare land through
//!   the composition's surface link, and its short grass
//!   (`vegetation-short-grass`) grows on it, laid by evani-grass on the
//!   hills' own ground ([`lawn`]);
//! * the worn stony scars on the steeper banks are the Stony soil scar mix:
//!   the loam left bare where the grass is not laid ([`lawn`] leaves the
//!   hills' own scars out) and the Medium rocks block scattered there;
//! * the hedgerows, oak trees, sky dome and distance fog are the scene's
//!   copies and parts of their own blocks.
//!
//! Where nothing composes it (the Material library's viewer), the bare land
//! wears [`WASH`], the cold slate-grey of the style's wash, so it still reads
//! as the drawing's hills.

use crate::terrain::Hills;
use evani_procedural::land::soil_sides;
use evani_procedural::{Output, Part, Values};

/// Gothic Hand-Drawn's style id.
pub const STYLE: &str = "WK16";
/// The bare land's own tone where no block dresses it (linear): the
/// style's mid slate-grey wash (the reference's sunlit turf reads about
/// 120 to 140 of 255, a little blue).
pub const WASH: [f32; 3] = [0.17, 0.18, 0.2];
/// The cut soil sides of a plot standing alone (linear): a darker slate.
const SIDES: [f32; 3] = [0.06, 0.065, 0.075];

/// The hills in the Gothic style: the land's top surface (with the land
/// round it when `horizon` is set) as one bare part, and a plot's cut soil
/// sides as another, both for the hills' blocks to dress. The same triangles
/// as the land's grid (no rock geometry of its own: the scars' rocks are the
/// Medium rocks block).
pub fn generate(v: &Values, seed: u64) -> Output {
    let land = Hills::new(v, seed);
    let res = v.f("resolution").round().max(2.0) as u32;
    let mut parts = Vec::new();
    if land.depth > 0.0 && land.horizon <= 0.0 {
        parts.push(Part::new(soil_sides(&land.mesh, res, 0.0), SIDES));
    }
    let top = if land.horizon > 0.0 { land.far_mesh() } else { land.mesh.clone() };
    parts.push(Part::new(top, WASH));
    Output::Parts(parts)
}

/// The short grass on the hills between `min` and `max` (plan m, the
/// asset's own frame) for evani-grass: a lawn patch (the short grass's own
/// kind, drawn with its recipe) on the hills' ground as drawn, `n` x `n`
/// heights (at most 129, evani-grass's limit), the worn scars left bare
/// (their blades sunk out of sight, so the loam and the rocks show there). A
/// game hands it over with `Grass::add_patch_on(patch, n, &heights)`, the
/// placement's offset in `at`.
#[cfg(feature = "vegetation-short-grass")]
pub fn lawn(v: &Values, seed: u64, min: [f32; 2], max: [f32; 2], at: [f32; 3], n: usize) -> (evani_grass::Patch, usize, Vec<f32>) {
    let l = Hills::new(v, seed);
    let n = n.clamp(2, 129);
    let mut h = Vec::with_capacity(n * n);
    for j in 0..n {
        for i in 0..n {
            let x = min[0] + (max[0] - min[0]) * i as f32 / (n - 1) as f32;
            let z = min[1] + (max[1] - min[1]) * j as f32 / (n - 1) as f32;
            let g = l.ground(x, z);
            h.push(if l.scar_at(x, z) { g + at[1] - 3.0 } else { g + at[1] + 0.02 });
        }
    }
    let patch = evani_grass::Patch::new(evani_grass::Kind::Lawn, [at[0] + min[0], at[2] + min[1]], [at[0] + max[0], at[2] + max[1]]).feather(0.02);
    (patch, n, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_procedural::ProcAsset;

    fn values() -> Values {
        Values::defaults(crate::terrain::RollingHills.params())
    }

    /// The Gothic hills are the photoreal land, bare: the same top surface,
    /// every part unpainted (so the hills' blocks dress it), no rock of
    /// their own.
    #[test]
    fn the_gothic_hills_are_the_same_land_drawn_bare() {
        let v = values();
        let a = crate::terrain::RollingHills;
        assert!(a.styles().contains(&STYLE));
        let g = a.generate(&v, 7, STYLE);
        let Output::Parts(ps) = &g else { panic!("parts") };
        assert!(ps.iter().all(|p| p.surface.is_none()), "bare for its blocks");
        let land = Hills::new(&v, 7);
        assert!(ps.iter().any(|p| p.mesh.vertices.len() == land.mesh.vertices.len()), "the land's own grid");
        // Within the column's triangle budget at its defaults.
        assert!(g.triangles() < 100_000, "{}", g.triangles());
        // The photoreal hills are unchanged by it.
        let r = a.generate(&v, 7, evani_procedural::REALISM);
        let Output::Parts(rp) = &r else { panic!("parts") };
        assert!(rp.iter().all(|p| p.surface.is_some()));
    }

    /// The lawn patch stands on the drawn ground and leaves the scars bare.
    #[cfg(feature = "vegetation-short-grass")]
    #[test]
    fn the_lawn_stands_on_the_hills() {
        let mut v = values();
        v.set("scars", evani_procedural::Value::F32(0.55));
        let (_, n, h) = lawn(&v, 7, [-10.0, -10.0], [10.0, 10.0], [0.0; 3], 300);
        assert_eq!(n, 129);
        assert_eq!(h.len(), n * n);
        let l = Hills::new(&v, 7);
        let g = l.ground(-10.0, -10.0);
        assert!((h[0] - (g + 0.02)).abs() < 1e-3 || (h[0] - (g - 3.0)).abs() < 1e-3);
    }
}
