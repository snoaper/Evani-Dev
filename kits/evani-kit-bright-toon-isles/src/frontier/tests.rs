//! Independent checks on the meshes handed to the renderer. These query
//! construction data directly, without staging or moving a player.
use super::*;

fn recipe(seed: u32) -> Definition {
    Definition::parse(
        include_str!("../../../../apps/bright-toon-isles/world.json"),
        "WK01",
    )
    .and_then(|d| d.generated(seed))
    .unwrap()
}

pub(super) fn plane(seed: u32, key: Key, blocks: bool, rows: usize) -> Grid {
    let w = recipe(seed);
    let land = Expanse::new(seed);
    let mut tile = Grid::blank(&w, key, blocks);
    while !tile.extend(&w, land, rows) {}
    tile
}

#[test]
fn distant_tiles_have_stable_relief_and_identical_shared_edges() {
    let key = [-16_777_249, 16_777_273];
    let a = plane(7, key, false, 12);
    let b = plane(7, [key[0] + 1, key[1]], false, 23);
    let c = plane(7, [key[0], key[1] + 1], false, 67);
    for j in 0..=survey::N {
        assert_eq!(a.node(survey::N, j), b.node(0, j));
        assert_eq!(a.node(j, survey::N), c.node(j, 0));
        assert_eq!(a.normal(survey::N, j), b.normal(0, j));
        assert_eq!(a.normal(j, survey::N), c.normal(j, 0));
    }
    for k in 0..128 {
        assert_eq!(a.cell(128, k), b.cell(0, k));
        assert_eq!(a.cell(k, 128), c.cell(k, 0));
    }
    let different = plane(42, key, false, 11);
    assert_ne!(a.nodes, different.nodes);
    let repeat = plane(7, key, false, usize::MAX);
    assert_eq!(a.nodes, repeat.nodes);
    let palette = [(0, [1.; 3]); 11];
    let first = terrain::build(&a, &palette);
    let last = terrain::build(&repeat, &palette);
    assert!(first == last);
}

#[test]
fn submitted_surfaces_fill_the_tile_and_match_collision() {
    for blocks in [false, true] {
        for (seed, key) in [
            (7, [0, 0]),
            (42, [1, 1]),
            (u32::MAX, [-17_002_173, 18_009_083]),
        ] {
            let g = plane(seed, key, blocks, 9);
            let mut covered = 0.;
            for (layer, m) in terrain::build(&g, &[(0, [1.; 3]); 11]) {
                assert!(m.indices.len().is_multiple_of(3));
                for &[x, y, z, u, v, w] in &m.vertices {
                    assert!([x, y, z].iter().all(|t| t.is_finite()));
                    assert!(
                        (u * u + v * v + w * w - 1.).abs() < 0.001,
                        "non-unit normal {u} {v} {w}"
                    );
                    if blocks {
                        for n in [x, y, z] {
                            assert!(
                                (n * 32. - (n * 32.).round()).abs() < 0.0001,
                                "off grid {n} in layer {layer}"
                            );
                        }
                    }
                }
                for indices in m.indices.as_chunks::<3>().0 {
                    let [a, b, c] = indices.map(|k| m.vertices[k as usize]);
                    let area = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
                    // Vertical retaining faces and grass do not carry feet.
                    if layer >= 8 || area.abs() < 1.0e-8 {
                        continue;
                    }
                    assert!(area > 0., "downward face in layer {layer}");
                    let x = g.local[0] + f64::from((a[0] + b[0] + c[0]) / 3.);
                    let z = g.local[1] + f64::from((a[2] + b[2] + c[2]) / 3.);
                    let y = (a[1] + b[1] + c[1]) / 3.;
                    let support = g.surface(x, z);
                    assert!(
                        (y - support).abs() < 0.00015,
                        "{key:?} layer {layer}: visible {y}, walk {support}"
                    );
                    covered += f64::from(area) * 0.5;
                }
            }
            let expected = if key == [0, 0] {
                64. * 64. - 52. * 52.
            } else {
                64. * 64.
            };
            assert!(
                (covered - expected).abs() < 0.006,
                "surface area {covered} vs {expected}"
            );
        }
    }
}

#[test]
fn loop_meets_the_country_highway_and_original_trail_exits() {
    for seed in [0, 7, 42, u32::MAX] {
        let w = recipe(seed);
        let path = Expanse::new(seed);
        for sign in [-1., 1.] {
            for i in 0..=257 {
                let x = if sign < 0. { -57. } else { 65. } + sign * i as f64;
                let z = path.road_center(x);
                let t = survey::field(&w, path, x, z);
                assert!(t.road < 0., "disconnected highway at {x},{z}");
                assert!(t.height.is_finite());
            }
        }
        for i in 0..=13 {
            let step = i as f64;
            for (x, z) in [
                (7., -36. - step),
                (21.5, 52. + step),
                (-44. - step, 12.),
                (52. + step, 25.),
            ] {
                let g = survey::field(&w, path, x, z);
                assert!(g.road.min(g.path) <= 0., "no path at {x},{z}");
            }
        }
    }
}
