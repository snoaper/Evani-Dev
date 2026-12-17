//! The last length of each island lane. These meshes meet the survey at
//! the retained shoreline and use the same height index as the existing island paving.
use super::*;
use crate::{ScenerySolids, finished_floor};
use survey::ease;
use terrain::{EDGING, LINE, ROAD, TRAIL, quad};

const LINKS: [([f32; 4], bool); 4] = [
    ([6., -36., 8., -21.76], false),
    ([20.5, 26.65, 22.5, 52.], false),
    ([-44., 11., -22., 13.], false),
    ([22.5, 24., 52., 26.], true),
];

/// Keep planted trees away from the four paths leading off the island.
pub fn footway(x: f32, z: f32) -> bool {
    LINKS.iter().any(|&(bounds, bend)| {
        let [a, b, c, d] = bounds;
        let (_, v) = Link { bounds, bend }.point(x, 0.);
        (a - 0.51..c + 0.51).contains(&x) && (b - 0.51..d + 0.51).contains(&(z - v))
    })
}

struct Link {
    bounds: [f32; 4],
    bend: bool,
}
impl Link {
    fn point(&self, x: f32, z: f32) -> (f32, f32) {
        if self.bend {
            (x, z + 2.42 * ease(50., 39., x))
        } else {
            (x, z)
        }
    }
    fn level(&self, world: &World, w: &Definition, x: f32, z: f32) -> Option<f32> {
        let h = finished_floor(world, Some(w), x, z)?;
        Some(h + 0.015)
    }
    fn smooth(&self, world: &World, w: &Definition, out: &mut Mesh) {
        let [x0, z0, x1, z1] = self.bounds;
        let width = ((x1 - x0) / 0.266).ceil() as usize;
        let length = ((z1 - z0) / 0.266).ceil() as usize;
        let index = out.vertices.len() as u32;
        for j in 0..=length {
            let z = z0 + (z1 - z0) * j as f32 / length as f32;
            for i in 0..=width {
                let x = x0 + (x1 - x0) * i as f32 / width as f32;
                let (x, z) = self.point(x, z);
                let floor = |u, v| self.level(world, w, u, v).unwrap_or(-1.);
                let h = floor(x, z);
                let dx = floor(x - 0.113, z) - floor(x + 0.113, z);
                let dz = floor(x, z - 0.113) - floor(x, z + 0.113);
                let inv = dx.hypot(0.226).hypot(dz).recip();
                let a = out.vertices.len() as u32;
                out.vertices
                    .push([x, h, z, dx * inv, 0.226 * inv, dz * inv]);
                if i != 0 && j != 0 {
                    let a0 = a - width as u32 - 2;
                    out.indices.extend([a0, a - 1, a0 + 1, a0 + 1, a - 1, a]);
                }
            }
        }
        debug_assert_eq!(
            out.vertices.len() as u32 - index,
            ((width + 1) * (length + 1)) as u32
        );
    }
    fn blocks(&self, world: &World, w: &Definition, out: &mut Mesh) {
        let [x0, z0, x1, z1] = self.bounds.map(|x| (x * 2.).round() as i32);
        for j in z0..z1 {
            for i in x0..x1 {
                let (x, z) = self.point(i as f32 * 0.5 + 0.25, j as f32 * 0.5 + 0.25);
                let z = (z * 2.).floor() * 0.5 + 0.25;
                let Some(level) = finished_floor(world, Some(w), x, z) else {
                    continue;
                };
                let y = (level * 16.).round() / 16. + 0.0625;
                let k = out.vertices.len() as u32;
                for (u, v) in [(-0.25, -0.25), (-0.25, 0.25), (0.25, 0.25), (0.25, -0.25)] {
                    out.vertices.push([x + u, y, z + v, 0., 1., 0.]);
                }
                out.indices.extend([k, k + 1, k + 2, k, k + 2, k + 3]);
                for (u, v) in [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)] {
                    let a = out.vertices.len() as u32;
                    let p =
                        |s: f32, h| [x + 0.25 * (u + s * v), h, z + 0.25 * (v - s * u), u, 0., v];
                    out.vertices.extend([
                        p(-1., y - 0.1875),
                        p(1., y - 0.1875),
                        p(1., y),
                        p(-1., y),
                    ]);
                    out.indices.extend([a, a + 1, a + 2, a, a + 2, a + 3]);
                }
            }
        }
    }
}

/// The retained course and its east shelf are level in every recipe.
/// A thin apron runs over the circuit's outer stripe and down to the
/// survey seam. Split the paint into the deck so the tyres and paint use
/// the same triangles. In the block look use whole Tiny cubes throughout.
fn outlet(blocks: bool) -> [Mesh; 3] {
    let mut deck = Mesh::default();
    let mut paint = Mesh::default();
    let mut shoulder = Mesh::default();
    let height = |x: f32| {
        let h = 1. + 2. * ease(52., 43., x);
        (if blocks { h.round() } else { h }) / 32.
    };
    let (inner, outer, edge, stripe) = if blocks {
        (3.25, 3.375, 4., 0.125)
    } else {
        (3.268, 3.371, 3.724, 0.083)
    };
    for i in 39..52 {
        let x = i as f32;
        let a = height(x);
        let next = height(x + 1.);
        let b = if blocks { a } else { next };
        let inv = (1. + (a - b).powi(2)).sqrt().recip();
        let strip = |mesh: &mut Mesh, z: f32, end: f32| {
            quad(
                mesh,
                [[x, a, z], [x, a, end], [x + 1., b, end], [x + 1., b, z]],
                [(a - b) * inv, inv, 0.],
            );
        };
        if i >= 42 && i % 6 < 3 {
            strip(&mut deck, -inner, -stripe);
            strip(&mut paint, -stripe, stripe);
            strip(&mut deck, stripe, inner);
        } else {
            strip(&mut deck, -inner, inner);
        }
        for side in [-1., 1.] {
            let band = |m: &mut Mesh, u: f32, v: f32| {
                if side < 0. {
                    strip(m, -v, -u);
                } else {
                    strip(m, u, v);
                }
            };
            band(if i >= 42 { &mut paint } else { &mut deck }, inner, outer);
            band(&mut deck, outer, 3.5);
            band(&mut shoulder, 3.5, edge);
            let z = edge * side;
            let mut wall = [[x, 0., z], [x + 1., 0., z], [x + 1., b, z], [x, a, z]];
            if side < 0. {
                wall.reverse();
            }
            quad(&mut shoulder, wall, [0., 0., side]);
        }
        let low = if i == 51 { 0. } else { next };
        if blocks && b > low {
            let u = x + 1.;
            quad(
                &mut shoulder,
                [[u, low, -edge], [u, b, -edge], [u, b, edge], [u, low, edge]],
                [1., 0., 0.],
            );
        }
    }
    let h = height(39.);
    quad(
        &mut shoulder,
        [
            [39., 0., edge],
            [39., h, edge],
            [39., h, -edge],
            [39., 0., -edge],
        ],
        [-1., 0., 0.],
    );
    [deck, paint, shoulder]
}

pub(super) fn build(
    world: &World,
    w: &Definition,
    lib: &mut MeshLibrary,
    palette: &Palette,
    blocks: bool,
) -> Result<Parts, String> {
    let mut path = Mesh::default();
    for (bounds, bend) in LINKS {
        let link = Link { bounds, bend };
        if blocks {
            link.blocks(world, w, &mut path);
        } else {
            link.smooth(world, w, &mut path);
        }
    }
    let [deck, paint, shoulder] = outlet(blocks);
    let mut parts = Vec::new();
    for (role, mesh) in [
        (TRAIL, path),
        (ROAD, deck),
        (LINE, paint),
        (EDGING, shoulder),
    ] {
        let (material, [r, g, b]) = palette[role];
        world
            .res_mut::<ScenerySolids>()
            .asphalt(&mesh.vertices, &mesh.indices);
        let id = lib.try_add(mesh).map_err(|e| e.to_string())?;
        parts.push(MeshInstance {
            material,
            color: [r, g, b, 1.],
            ..MeshInstance::new(id, [0.; 3])
        });
    }
    Ok(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn east_deck_paint_and_shoulder_provide_continuous_support() {
        for blocks in [false, true] {
            let mut solids = ScenerySolids::default();
            for mesh in outlet(blocks) {
                assert!(!mesh.indices.is_empty());
                if blocks {
                    for &[x, y, z, ..] in &mesh.vertices {
                        assert!([x, y, z].iter().all(|n| (n * 32.).fract() == 0.));
                    }
                }
                solids.asphalt(&mesh.vertices, &mesh.indices);
            }
            for j in -57..=57 {
                let z = j as f32 / 16.;
                let mut last = 0.08;
                for i in 0..=208 {
                    let x = 39. + i as f32 / 16.;
                    let h = solids.paving_height(x, z, 0.);
                    assert!((0.03124..=0.09376).contains(&h), "deck at {x},{z}: {h}");
                    assert!(
                        (h - last).abs() <= 0.03126,
                        "step at {x},{z}: {last} to {h}"
                    );
                    last = h;
                }
                assert!((last - 0.03125).abs() < 0.00001);
            }
        }
    }

    #[test]
    fn east_drive_stays_on_painted_cells_through_the_tile_boundary() {
        let w = Definition::parse(
            include_str!("../../../../apps/bright-toon-isles/world.json"),
            "WK01",
        )
        .unwrap();
        for w in [w.clone(), w.generated(7).unwrap(), w.generated(42).unwrap()] {
            let land = Expanse::new(w.seed);
            for blocks in [false, true] {
                let mut tiles = std::collections::BTreeMap::new();
                for lane in [-2.9, 0., 2.9] {
                    let mut last = 0.03125;
                    for j in 208..=352 {
                        let x = j as f64 * 0.25;
                        let z = lane + land.road_center(x) * ((x - 65.) / 17.).clamp(0., 1.);
                        let grid = tiles.entry(survey::key(x, z)).or_insert_with_key(|k| {
                            let mut g = Grid::blank(&w, *k, blocks);
                            assert!(g.extend(&w, land, usize::MAX));
                            g
                        });
                        let h = grid.surface(x, z);
                        assert!(
                            grid.road_distance(x, z) <= 0.,
                            "unpaved at {x},{z}, blocks={blocks}, seed={}",
                            w.seed
                        );
                        assert!(
                            (h - last).abs() <= if blocks { 0.25 } else { 0.05 },
                            "grade at {x},{z}"
                        );
                        last = h;
                    }
                }
            }
        }
    }

    #[test]
    fn east_deck_joins_ring_and_seeded_highway() {
        let recipes = [
            (
                "WK01",
                include_str!("../../../../apps/bright-toon-isles/world.json"),
            ),
            (
                "WK04",
                include_str!("../../../../apps/anime-isles/world.json"),
            ),
            (
                "WK08",
                include_str!("../../../../apps/voxel-isles/world.json"),
            ),
            (
                "WK14",
                include_str!("../../../../apps/watercolour-isles/world.json"),
            ),
            (
                "WK22",
                include_str!("../../../../apps/silhouette-isles/world.json"),
            ),
        ];
        for (style, source) in recipes {
            let base = Definition::parse(source, style).unwrap();
            for w in [
                base.clone(),
                base.generated(7).unwrap(),
                base.generated(42).unwrap(),
            ] {
                let land = Expanse::new(w.seed);
                for lane in [-3., 0., 3.] {
                    let mut last = 0.03125;
                    for i in 39..=256 {
                        let x = i as f64;
                        if i < 52 {
                            assert_eq!(crate::terrain_height(&w, x as f32, lane as f32), 0.);
                            continue;
                        }
                        // Drive a linear merge independent of the survey's eased curve.
                        let z = lane + land.road_center(x) * ((x - 65.) / 17.).clamp(0., 1.);
                        let ground = survey::field(&w, land, x, z);
                        assert!(
                            ground.road < 0.,
                            "{style} {} lost asphalt at {x},{z}",
                            w.seed
                        );
                        assert!(
                            (ground.height - last).abs() < 0.18,
                            "{style} {} at {x},{z}",
                            w.seed
                        );
                        if i == 52 {
                            assert!((ground.height - last).abs() < 0.00001);
                        }
                        last = ground.height;
                    }
                }
            }
        }
    }
}
