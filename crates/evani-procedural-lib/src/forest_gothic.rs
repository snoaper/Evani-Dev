// evani-block mod: feature = "trees-dense-forest-clusters"
//! Dense forest clusters, Gothic Hand-Drawn (Evani.commons column 231, round
//! 1, 2026-12-04): the library's dense forest clusters
//! (`trees-dense-forest-clusters`) in art style WK16, as their reference
//! draws them: inside a stand of conifers, trunks at every depth on a plain,
//! even carpet of fallen needles, all in the style's cold blue-greys.
//!
//! Built from its block, never drawing it: the trees are the Pine trees
//! block in its Gothic version (`trees-pine-trees`, [`crate::pine_gothic`]),
//! scattered over the stand's floor by the engine's composition at the
//! link's density and scale range (`catalog/procedural/blocks.json`), exactly
//! as the photoreal stand ([`crate::forest`]) is. This asset draws only what
//! is the stand's own:
//!
//! - the floor: the photoreal stand's own round of ground
//!   ([`crate::forest::floor`]: a square grid pulled round, long low swells
//!   and hummocks, the rim sinking a few centimetres), kept because the
//!   reference's floor is the same plain, gently uneven carpet; it wears the
//!   foliage recipe's litter (variant 6) in the reference's tones: pale
//!   slate needles over a darker slate share and near-black older litter,
//!   so the lit patches read as pale strokes and the shade as ink;
//! - the fallen needles and twigs on it, as real geometry: thin slivers a
//!   hand's length to an arm's length long, lying every way just proud of the
//!   floor, a few to the square metre (more in loose drifts), pale on top
//!   and dark at their edges, the reference's scratchy hand-drawn litter.
//!
//! The photoreal stand is untouched: it is the asset in every other style
//! ([`Styled`]). The Gothic stand reads the asset's `radius`; its tones are
//! the style's, not the `color` param's (a photoreal litter colour).
//!
//! Learned from (ideas only, written fresh): pvigier's Vagabond forest
//! generation (classes of scattered things, each with its own spacing: the
//! litter loose and drifting, the trees sparse), the Delt06 URP toon forest
//! breakdown (a toon ramp, contact darkening and an outline pass) and a
//! sumi-e in 3D write-up (ink bands: a few flat tones rather than a smooth
//! ramp).

use evani_procedural::geo::{self, Mesh};
use evani_procedural::noise::{self, hash};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_procedural::{AssetInfo, FnAsset, Output, ParamSpec, Part, ProcAsset, REALISM, Values};

use crate::forest::{floor, floor_height};

/// The art style this is the dense forest's version in (Gothic Hand-Drawn).
pub const GOTHIC: &str = "WK16";

/// The litter's tones (sRGB): fallen needles, their darker share and the
/// older litter between them; the reference's pale slate strokes over ink.
pub const LITTER_A: [u8; 3] = [100, 104, 118];
pub const LITTER_B: [u8; 3] = [72, 75, 89];
pub const LITTER_C: [u8; 3] = [40, 42, 53];

/// The fallen twigs' tones (sRGB): their lit top and their inked edge.
pub const TWIG_TOP: [u8; 3] = [150, 154, 168];
pub const TWIG_EDGE: [u8; 3] = [34, 36, 46];

/// Fallen twigs and needle tufts per square metre, on average (drifts hold
/// more, the bare ground between them fewer).
pub const TWIGS_PER_M2: f32 = 1.3;

/// The dense forest in both its styles: Gothic Hand-Drawn here, every other
/// style the photoreal stand the asset was registered with.
pub struct Styled(pub FnAsset);

impl ProcAsset for Styled {
    fn info(&self) -> &AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[ParamSpec] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        &[REALISM, GOTHIC]
    }

    fn generate(&self, values: &Values, seed: u64, style: &str) -> Output {
        if style == GOTHIC {
            FnAsset { make, ..self.0 }.generate(values, seed, style)
        } else {
            self.0.generate(values, seed, style)
        }
    }
}

/// The Gothic litter's paint: the foliage recipe's litter (variant 6), thin
/// needles laid every way, in the reference's slate tones; a little more
/// variation and bare patches than the photoreal litter, so the floor breaks
/// into lit strokes and inky gaps.
pub fn litter(seed: u32) -> Surface {
    let lin = |c: [u8; 3]| c.map(srgb_to_linear);
    presets::GROUND_GRASS_MEADOW
        .variant(6)
        .extras(0b100)
        .set_colour(0, lin(LITTER_A))
        .set_colour(1, lin(LITTER_B))
        .set_colour(2, lin(LITTER_C))
        // variation, thickness (a needle's width), vein, gloss
        .number(0, 0.6)
        .number(1, 0.13)
        .number(2, 0.0)
        .number(3, 0.02)
        // edge dry, needles per metre ((x - 2) / 198: about 26), bare, underside
        .number(4, 0.1)
        .number(5, 0.12)
        .number(6, 0.15)
        .number(7, 0.0)
        .number(8, 0.0)
        .seed(seed)
        .tint(lin(LITTER_A))
}

/// A fallen twig's paint: the same litter recipe in one tone family (its
/// lit top pale, or its cut ends dark), so a twig reads as a drawn stroke
/// of the floor's own needles, never a flat colour.
pub fn twig_paint(tone: [u8; 3], seed: u32) -> Surface {
    let lin = |c: [u8; 3]| c.map(srgb_to_linear);
    let dim = |c: [u8; 3], f: f32| c.map(|v| (f32::from(v) * f) as u8);
    litter(seed)
        .set_colour(0, lin(tone))
        .set_colour(1, lin(dim(tone, 0.8)))
        .set_colour(2, lin(dim(tone, 0.6)))
        .number(6, 0.0)
        .tint(lin(tone))
}

/// A unit random number from a hash.
fn unit(h: u32) -> f32 {
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// The fallen twigs and needle tufts over a stand of radius `r`: thin
/// slivers lying on the floor, every way, in loose drifts. Two meshes: their
/// pale tops and their dark edges (each sliver a low ridge, two sloped faces
/// on top and two upright edges). Inside the stand's round, a little in from
/// its rim.
pub fn twigs(r: f32, seed: u32) -> (Mesh, Mesh) {
    let r = r.max(1.0);
    let area = std::f32::consts::PI * r * r;
    let tries = (area * TWIGS_PER_M2 * 1.6) as u32;
    let mut top = geo::MeshBuilder::new();
    let mut edge = geo::MeshBuilder::new();
    for k in 0..tries {
        let h = hash(seed ^ hash(k.wrapping_mul(0x9e37_79b9)));
        let (u, v) = (unit(h), unit(hash(h ^ 0x51)));
        // Even over the disc.
        let rad = 0.97 * r * u.sqrt();
        let ang = v * std::f32::consts::TAU;
        let (x, z) = (rad * ang.cos(), rad * ang.sin());
        // Loose drifts: kept where the drift noise is high.
        let drift = noise::value2(x / 3.5, z / 3.5, seed ^ 0x77);
        if unit(hash(h ^ 0x93)) > 0.25 + 0.75 * drift {
            continue;
        }
        let len = 0.18 + 0.5 * unit(hash(h ^ 0x1f)).powi(2);
        let wid = 0.012 + 0.016 * unit(hash(h ^ 0x2b));
        let rise = 0.008 + 0.01 * unit(hash(h ^ 0x3d));
        let yaw = unit(hash(h ^ 0x4c)) * std::f32::consts::TAU;
        let (dx, dz) = (yaw.cos(), yaw.sin());
        // Across the sliver.
        let (sx, sz) = (-dz, dx);
        let ends = [
            [x - dx * len * 0.5, z - dz * len * 0.5],
            [x + dx * len * 0.5, z + dz * len * 0.5],
        ];
        // The floor under each end, a hair above it.
        let y = |p: [f32; 2]| floor_height(r, seed, p[0], p[1]) + 0.004;
        let (y0, y1) = (y(ends[0]), y(ends[1]));
        let ridge = |p: [f32; 2], y: f32| [p[0], y + rise, p[1]];
        let side = |p: [f32; 2], y: f32, s: f32| [p[0] + sx * wid * s, y, p[1] + sz * wid * s];
        // The two sloped faces of the top.
        let nl = geo::normalize([-sx * rise, wid, -sz * rise]);
        let nr = geo::normalize([sx * rise, wid, sz * rise]);
        for (s, n) in [(-1.0f32, nl), (1.0, nr)] {
            let a = top.vertex(side(ends[0], y0, s), n);
            let b = top.vertex(side(ends[1], y1, s), n);
            let c = top.vertex(ridge(ends[1], y1), n);
            let d = top.vertex(ridge(ends[0], y0), n);
            // Counter-clockwise seen from above, on either side.
            if s < 0.0 {
                top.quad(a, d, c, b);
            } else {
                top.quad(a, b, c, d);
            }
        }
        // The two blunt ends, dark: a sliver's cut ends read as ink.
        for (p, y, out) in [(ends[0], y0, -1.0f32), (ends[1], y1, 1.0)] {
            let n = [dx * out, 0.0, dz * out];
            let a = edge.vertex(side(p, y, -1.0), n);
            let b = edge.vertex(side(p, y, 1.0), n);
            let c = edge.vertex(ridge(p, y), n);
            // Facing out of the sliver's end.
            if out < 0.0 {
                edge.tri(a, b, c);
            } else {
                edge.tri(a, c, b);
            }
        }
    }
    (top.finish(), edge.finish())
}

/// The Gothic stand: its needle floor and the fallen litter on it (its trees
/// are its Pine trees block, scattered over it by the composition).
pub fn make(v: &Values, s: u32) -> Output {
    let r = v.f("radius").max(1.0);
    let (top, edge) = twigs(r, s);
    Output::Parts(vec![
        Part::surfaced(floor(r, s), litter(s)),
        Part::surfaced(top, twig_paint(TWIG_TOP, s ^ 0x7a)),
        Part::surfaced(edge, twig_paint(TWIG_EDGE, s ^ 0x7b)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values() -> Values {
        let reg = evani_core::params::ParamRegistry::new();
        Values::read(&reg, "procedural.trees.dense_forest_clusters", &crate::forest::PARAMS)
    }

    fn parts(o: &Output) -> &[Part] {
        match o {
            Output::Parts(p) => p,
            _ => &[],
        }
    }

    /// The Gothic stand is its floor and its litter: three parts, low on the
    /// ground, inside the stand's round and well inside the budget.
    #[test]
    fn the_gothic_stand_is_a_floor_and_its_litter_inside_the_budget() {
        let o = make(&values(), 1);
        let ps = parts(&o);
        assert_eq!(ps.len(), 3);
        assert!(ps[0].surface.is_some(), "the floor wears its litter");
        let tris: u32 = ps.iter().map(|p| p.mesh.triangles()).sum();
        assert!(tris > 20_000 && tris < 90_000, "{tris} triangles");
        let twigs = ps[1].mesh.triangles() / 4;
        let area = std::f32::consts::PI * 36.0 * 36.0;
        assert!((twigs as f32) > 0.6 * area && (twigs as f32) < 2.0 * area, "{twigs} twigs on {area} m2");
        for p in ps {
            let (lo, hi) = geo::bounds(&p.mesh);
            assert!(lo[1] > -0.25 && hi[1] < 0.3, "y {lo:?} .. {hi:?}");
            for v in &p.mesh.vertices {
                assert!((v[0] * v[0] + v[2] * v[2]).sqrt() < 36.5);
            }
            assert!(p.mesh.indices.iter().all(|i| (*i as usize) < p.mesh.vertices.len()));
        }
        // The twigs' tops face up.
        assert!(ps[1].mesh.vertices.iter().all(|v| v[4] > 0.3));
    }

    /// The twigs lie on the floor: every twig vertex within a few
    /// centimetres above the floor under it.
    #[test]
    fn the_twigs_lie_on_the_floor() {
        let (top, _) = twigs(20.0, 7);
        for v in &top.vertices {
            let g = floor_height(20.0, 7, v[0], v[2]);
            assert!(v[1] >= g - 0.02 && v[1] <= g + 0.05, "{v:?} over {g}");
        }
    }

    /// The litter is the foliage recipe's litter in the Gothic tones.
    #[test]
    fn the_floor_wears_slate_needle_litter() {
        let s = litter(3);
        assert_eq!(s.block[0], presets::GROUND_GRASS_MEADOW.block[0], "the foliage recipe");
        assert_eq!(s.block[1], 6, "its litter variant");
        for (got, want) in s.block[4..7].iter().zip(LITTER_A) {
            assert!(got.abs_diff(want) <= 1, "colour A {:?}", &s.block[4..7]);
        }
    }

    /// Only the Gothic style draws the Gothic stand; the photoreal stand is
    /// the asset in every other style, unchanged.
    #[test]
    fn the_style_picks_the_stand() {
        let r = crate::registry();
        let mut reg = evani_core::params::ParamRegistry::default();
        assert!(r.register_params(&mut reg).is_ok());
        let Some(g) = r.generate(&reg, "trees-dense-forest-clusters", GOTHIC) else { panic!("compiled in") };
        assert_eq!(parts(&g.output).len(), 3);
        let Some(p) = r.generate(&reg, "trees-dense-forest-clusters", REALISM) else { panic!("compiled in") };
        assert_eq!(parts(&p.output).len(), 1, "the photoreal stand is its floor alone");
    }

    /// The same seed gives the same litter.
    #[test]
    fn the_seed_decides() {
        let a = twigs(15.0, 4).0;
        assert_eq!(a.vertices, twigs(15.0, 4).0.vertices);
        assert_ne!(a.vertices, twigs(15.0, 5).0.vertices);
    }

    /// Composed with its block compiled in, the Gothic stand is the Gothic
    /// Pine trees block scattered over its floor, nothing missing.
    #[cfg(all(feature = "compose", feature = "trees-pine-trees"))]
    #[test]
    fn the_gothic_stand_is_its_pine_trees_scattered_over_its_floor() {
        use evani_procedural::compose::Options;
        let r = crate::registry();
        let mut reg = evani_core::params::ParamRegistry::default();
        assert!(r.register_params(&mut reg).is_ok());
        let Some(g) = r.generate(&reg, "trees-dense-forest-clusters", GOTHIC) else { panic!("compiled in") };
        let a = crate::linked::assemble(&r, &reg, "trees-dense-forest-clusters", g.output, GOTHIC, &Options::default());
        assert!(a.missing.iter().all(|m| m.starts_with("scatter LOD")), "{:?}", a.missing);
        assert!(!a.instances.is_empty() && a.instances.iter().all(|i| i.block == "trees-pine-trees"));
    }
}
