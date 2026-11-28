//! Dense forest clusters, photoreal (category 5; Evani.commons column 99,
//! round 1, 2026-11-26): a stand of conifers seen from inside, as its
//! reference shows it, straight trunks at every depth on a plain, even
//! carpet of fallen needles.
//!
//! Built from its block, never drawing it: the trees are the Pine trees
//! block (`trees-pine-trees`, its folded version), scattered over the
//! stand's floor by the engine's composition (`catalog/procedural/blocks.json`:
//! "the mountain forest is made of conifers, tree by tree", a scatter link
//! with its density, scale range and slope band). This asset draws only
//! what is the stand's own: its floor, a round of ground `radius` metres
//! across whose area the scatter fills, so the radius decides how many trees
//! stand in it. A build without the Pine trees block draws the bare floor
//! and the composition reports the block as missing (never a stand-in tree).
//!
//! The floor: a disc of ground laid out as a square grid pulled round
//! (every cell about [`CELL`] across, so the scatter's sites spread evenly),
//! gently uneven (long low swells and small hummocks of a few centimetres),
//! its rim sinking a few centimetres so the stand sits into whatever ground
//! it is placed on. It wears the foliage recipe's litter (variant 6): thin
//! fallen needles, a few centimetres long, laid every way in rust and brown
//! over darker, older litter, as the reference's floor; the `color` param
//! tints it. The paint is the stand's own (no block of its own in the tree:
//! the needle litter is the floor of this forest, not a material block).

use evani_procedural::geo::{self, Mesh};
use evani_procedural::surface::{presets, srgb_to_linear, Surface};
use evani_procedural::{noise, Output, ParamSpec as P, Part, Values};

/// The floor's grid cell (m): fine enough for its swells, coarse enough to
/// stay a small part of the triangle budget.
pub const CELL: f32 = 0.75;

/// The litter's colours (sRGB): fallen needles, their darker share, and the
/// older litter between them.
pub const LITTER_A: [u8; 3] = [148, 84, 44];
pub const LITTER_B: [u8; 3] = [104, 60, 34];
pub const LITTER_C: [u8; 3] = [70, 44, 28];

/// The asset's params.
pub const PARAMS: [P; 2] = [
    P::num("radius", 36.0, 4.0, 80.0)
        .unit("m")
        .describe("The stand's radius (m): its needle floor, over which the Pine trees block is scattered at its link's density"),
    // LITTER_A in linear.
    P::color("color", [0.296, 0.089, 0.025]).describe("Needle litter colour"),
];

/// The floor's height (m) at (x, z) in a stand of radius `r`: long low swells
/// and small hummocks, sinking towards the rim.
pub fn floor_height(r: f32, seed: u32, x: f32, z: f32) -> f32 {
    let swell = noise::fbm2(x / 9.0, z / 9.0, seed, 3, 2.0, 0.5);
    let hummock = noise::value2(x / 1.6, z / 1.6, seed ^ 0x51) - 0.5;
    let d = (x * x + z * z).sqrt() / r.max(1.0);
    let rim = noise::smoothstep(0.9, 1.0, d);
    0.12 * swell + 0.035 * hummock - 0.05 * rim
}

/// The floor: a disc of radius `r` (a square grid of about [`CELL`] cells
/// pulled round, so every cell keeps about its area), its normals from the
/// height field.
pub fn floor(r: f32, seed: u32) -> Mesh {
    let r = r.max(1.0);
    let n = ((2.0 * r / CELL).round() as u32).clamp(4, 220);
    let mut b = geo::MeshBuilder::new();
    let e = 0.05;
    for j in 0..=n {
        for i in 0..=n {
            // The square [-1, 1]^2 onto the disc (the elliptical grid map).
            let u = 2.0 * i as f32 / n as f32 - 1.0;
            let v = 2.0 * j as f32 / n as f32 - 1.0;
            let x = r * u * (1.0 - 0.5 * v * v).max(0.0).sqrt();
            let z = r * v * (1.0 - 0.5 * u * u).max(0.0).sqrt();
            let y = floor_height(r, seed, x, z);
            let dx = floor_height(r, seed, x + e, z) - floor_height(r, seed, x - e, z);
            let dz = floor_height(r, seed, x, z + e) - floor_height(r, seed, x, z - e);
            b.vertex([x, y, z], geo::normalize([-dx, 2.0 * e, -dz]));
        }
    }
    let row = n + 1;
    for j in 0..n {
        for i in 0..n {
            let a = j * row + i;
            // Counter-clockwise seen from above (+y).
            b.quad(a, a + row, a + row + 1, a + 1);
        }
    }
    b.finish()
}

/// The litter's paint: the foliage recipe's litter (variant 6), thin needles
/// about 6 cm long laid every way, in the litter colours, with thinner
/// patches where the older litter shows; colour A tinted to `tint` (linear).
pub fn litter(tint: [f32; 3], seed: u32) -> Surface {
    let lin = |c: [u8; 3]| c.map(srgb_to_linear);
    presets::GROUND_GRASS_MEADOW
        .variant(6)
        .extras(0b100)
        .set_colour(0, lin(LITTER_A))
        .set_colour(1, lin(LITTER_B))
        .set_colour(2, lin(LITTER_C))
        // variation, thickness (a needle's width), vein, gloss
        .number(0, 0.7)
        .number(1, 0.22)
        .number(2, 0.0)
        .number(3, 0.06)
        // edge dry, needles per metre ((x - 2) / 198: about 13), bare, underside
        .number(4, 0.25)
        .number(5, 0.056)
        .number(6, 0.18)
        .number(7, 0.0)
        .number(8, 0.0)
        .seed(seed)
        .tint(tint)
}

/// The library asset: the stand's needle floor (its trees are its Pine trees
/// block, scattered over it by the composition).
pub fn make(v: &Values, s: u32) -> Output {
    let r = v.f("radius").max(1.0);
    Output::Parts(vec![Part::surfaced(floor(r, s), litter(v.color("color"), s))])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values() -> Values {
        let reg = evani_core::params::ParamRegistry::new();
        Values::read(&reg, "procedural.trees.dense_forest_clusters", &PARAMS)
    }

    fn parts(o: &Output) -> &[Part] {
        match o {
            Output::Parts(p) => p,
            _ => &[],
        }
    }

    /// The floor is one surfaced part: a round of ground about 72 m across,
    /// lying within a few centimetres of y = 0, well inside the budget.
    #[test]
    fn the_floor_is_a_low_round_of_ground_inside_its_budget() {
        let o = make(&values(), 1);
        let ps = parts(&o);
        assert_eq!(ps.len(), 1);
        let tris = ps[0].mesh.triangles();
        assert!(tris > 5_000 && tris < 60_000, "{tris} triangles");
        assert!(ps[0].surface.is_some(), "the floor wears its litter");
        let (lo, hi) = geo::bounds(&ps[0].mesh);
        assert!(lo[1] > -0.25 && hi[1] < 0.25, "floor y {lo:?} .. {hi:?}");
        assert!((hi[0] - 36.0).abs() < 0.5 && (lo[2] + 36.0).abs() < 0.5, "round {lo:?} .. {hi:?}");
        for v in &ps[0].mesh.vertices {
            assert!((v[0] * v[0] + v[2] * v[2]).sqrt() < 36.01);
            assert!(v[4] > 0.9, "the floor faces up");
        }
        assert!(ps[0].mesh.indices.iter().all(|i| (*i as usize) < ps[0].mesh.vertices.len()));
    }

    /// The litter is the foliage recipe's litter in the litter colours.
    #[test]
    fn the_floor_wears_needle_litter() {
        let s = litter(srgb_to_linear_rgb(LITTER_A), 3);
        assert_eq!(s.block[0], presets::GROUND_GRASS_MEADOW.block[0], "the foliage recipe");
        assert_eq!(s.block[1], 6, "its litter variant");
        for (got, want) in s.block[4..7].iter().zip(LITTER_A) {
            assert!(got.abs_diff(want) <= 1, "colour A {:?}", &s.block[4..7]);
        }
        // The param's default is colour A.
        let d = values().color("color");
        for (got, want) in d.iter().zip(srgb_to_linear_rgb(LITTER_A)) {
            assert!((got - want).abs() < 0.002, "default {d:?}");
        }
    }

    fn srgb_to_linear_rgb(c: [u8; 3]) -> [f32; 3] {
        c.map(srgb_to_linear)
    }

    /// The same seed gives the same floor.
    #[test]
    fn the_seed_decides() {
        let a = floor(20.0, 4);
        assert_eq!(a.vertices, floor(20.0, 4).vertices);
        assert_ne!(a.vertices, floor(20.0, 5).vertices);
    }

    /// Composed with its block compiled in, the stand is the Pine trees
    /// block scattered over its floor: copies at the link's density inside
    /// the round, nothing missing but the note that every copy is drawn at
    /// full detail.
    #[cfg(all(feature = "compose", feature = "trees-pine-trees"))]
    #[test]
    fn the_stand_is_its_pine_trees_scattered_over_its_floor() {
        use evani_procedural::compose::Options;
        let style = evani_procedural::style::REALISM;
        let r = crate::registry();
        let mut reg = evani_core::params::ParamRegistry::default();
        assert!(r.register_params(&mut reg).is_ok());
        let Some(g) = r.generate(&reg, "trees-dense-forest-clusters", style) else { panic!("compiled in") };
        let a = crate::linked::assemble(&r, &reg, "trees-dense-forest-clusters", g.output, style, &Options::default());
        assert!(a.missing.iter().all(|m| m.starts_with("scatter LOD")), "{:?}", a.missing);
        assert!(a.instances.iter().all(|i| i.block == "trees-pine-trees"));
        let area = std::f32::consts::PI * 36.0 * 36.0;
        let n = a.instances.len() as f32;
        assert!(n > 0.035 * area && n < 0.065 * area, "{n} copies on {area} m2");
        for i in &a.instances {
            assert!((i.position[0].powi(2) + i.position[2].powi(2)).sqrt() < 36.1);
            assert!(i.scale >= 0.8 && i.scale <= 1.25);
        }
    }
}
