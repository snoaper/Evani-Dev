//! Draws the same slopes that the walking controller samples.
#[cfg(any(not(feature = "bright-toon-geometry"), feature = "bright-toon-water"))]
use super::Mesh;
use super::art_direction::{bridge, jump_banks, mesa, stone};
use super::{
    Finish, MeshId, MeshInstance, MeshLibrary, TAU, ball, block, floor, line, mesh,
    quat_axis_angle, shape, tree,
};
use evani_kit_bright_toon_isles::{
    CROSSING_POOL_END, POOL_X, POOL_Z, ScenerySolids, local_height, overlook_height, world_floor,
};
use evani_world_engram::seeded::IslesPlan;

#[cfg(feature = "bright-toon-water")]
pub(super) const FALL_LIP: [f32; 3] = [-16.76, 4.21, -1.55];
#[cfg(feature = "bright-toon-water")]
pub(super) const FALL_WIDTH: f32 = 2.48;
#[cfg(feature = "bright-toon-water")]
pub(super) const FALL_DROP: f32 = 4.77;
#[cfg(feature = "bright-toon-water")]
pub(super) const FALL_REACH: f32 = 2.15;

const LAND: [[f32; 4]; 6] = [
    [-44., -36., POOL_X[0], 52.],
    [POOL_X[0], -36., -12., POOL_Z[0]],
    [POOL_X[0], POOL_Z[1], -12., 52.],
    [-2., -36., 52., 52.],
    [-12., 2.9, -2., 16.95],
    [-12., CROSSING_POOL_END, -2., 52.],
];

pub(super) struct Terrain {
    ground: Vec<MeshId>,
    pub(super) rock: Option<MeshId>,
    pub(super) cap: Option<MeshId>,
    trails: [Option<MeshId>; 5],
    grass: Vec<MeshId>,
    leaf: Option<MeshId>,
    stone: Option<MeshId>,
    distant: Option<[MeshId; 2]>,
    #[cfg(feature = "bright-toon-water")]
    waterfall: Option<MeshId>,
}

#[cfg(feature = "bright-toon-layering")]
pub(super) fn ground_shade(
    parts: &[MeshInstance],
    trees: Option<[MeshId; 2]>,
    t: &Terrain,
) -> evani_look_bright_toon::surface::GroundShade {
    use evani_look_bright_toon::surface::GroundShade;
    let mut shade = GroundShade::new([-31.0, -23.0], [48.0, 66.0], 384);
    for part in parts {
        let [x, _, z] = part.position;
        if [trees, t.distant]
            .into_iter()
            .flatten()
            .any(|ids| ids[0] == part.mesh)
        {
            let s = part.scale[0];
            shade.stamp([x, z], [s * 0.71, s * 0.72], 0.88);
            shade.stamp([x + 0.94 * s, z + 0.12 * s], [s * 2.00, s * 1.28], 0.77);
        } else if Some(part.mesh) == t.stone || Some(part.mesh) == t.leaf {
            let s = part.scale[0];
            shade.stamp([x + s * 0.14, z], [s * 0.77, s * 0.70], 0.88);
        } else if part.material == Finish::Foliage.slot() && part.scale[0] < 0.86 {
            shade.stamp([x, z], [part.scale[0] * 0.89, part.scale[2] * 0.91], 0.76);
        }
    }
    shade
}

#[cfg(feature = "bright-toon-geometry")]
fn ground_cover(library: &mut MeshLibrary, w: &Definition, plan: &IslesPlan) -> Vec<MeshId> {
    use evani_look_bright_toon::{geometry::render_mesh, meadow::grass_clumps};
    let mut random = Rand(w.stream("grass"));
    let mut groups: [Vec<[f32; 4]>; 3] = Default::default();
    for i in 0..(5900.0 * w.density) as usize {
        let (x, z, h) = if i < 3600 {
            (
                1.0 + random.unit() * 9.28,
                -20.4 + random.unit() * 11.2,
                0.046 + random.unit() * 0.093,
            )
        } else {
            (
                -1.25 + random.unit() * 13.22,
                -11.2 + random.unit() * 27.8,
                0.068 + random.unit() * 0.116,
            )
        };
        if plan.trail_distance(x, z) < 0.90 || (x - 5.9).hypot(z + 16.3) < 0.44 {
            continue;
        }
        let y = local_height(w, x, z);
        groups[i % 3].push([x, y, z, h]);
    }
    groups
        .into_iter()
        .filter_map(|roots| {
            library.add(terrain_mesh(
                render_mesh(grass_clumps(&roots, w.stream("blades"))),
                w,
            ))
        })
        .collect()
}

struct Rand(u32);
impl Rand {
    fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.0
    }
}

use evani_world_engram::Definition;
fn terrain_mesh(mut mesh: evani_render::mesh::Mesh, w: &Definition) -> evani_render::mesh::Mesh {
    for v in &mut mesh.vertices {
        v[0] = w.river.warp(v[0], v[2]);
        v[1] *= w.relief;
        v[4] /= w.relief;
    }
    mesh
}

pub(super) fn terrain(library: &mut MeshLibrary, w: &Definition, plan: &IslesPlan) -> Terrain {
    let height = |x, z| local_height(w, x, z);
    let mut land = LAND;
    land[4][3] = w.crossing_inlet.unwrap_or(16.95);
    #[cfg(feature = "bright-toon-geometry")]
    {
        use evani_look_bright_toon::{
            geometry::{render_mesh, terrace},
            grove::{blade, orchard_tree, river_stone},
            meadow::{hillside, trail},
        };
        let [rock, cap] = terrace(705, 36);
        let [trunk, crown] = if w.generator.is_some() {
            orchard_tree(u64::from(w.stream("ridge-canopy")), 3.32, 1.65, 11)
        } else {
            orchard_tree(912, 3.32, 1.65, 6)
        };
        let distant = library
            .add(render_mesh(trunk))
            .zip(library.add(render_mesh(crown)))
            .map(|(a, b)| [a, b]);
        let ground = land
            .into_iter()
            .filter_map(|[x0, z0, x1, z1]| {
                let spacing: f32 = if x0 == -2.0 {
                    0.24
                } else if z0 >= 50.0 {
                    0.67
                } else {
                    0.38
                };
                let cells = [
                    ((x1 - x0) / spacing).ceil() as u32,
                    ((z1 - z0) / spacing).ceil() as u32,
                ];
                library.add(terrain_mesh(
                    render_mesh(hillside([x0, z0], [x1, z1], cells, height)),
                    w,
                ))
            })
            .collect();
        let mut trails = [None; 5];
        for (i, points) in plan.trails.iter().enumerate() {
            let points: Vec<_> = points.iter().map(|&[x, z]| [x, height(x, z), z]).collect();
            let width = [1.01, 1.39, 1.31, 1.58, 1.06][i]
                * if w.detail.landscape >= 1 && (i == 0 || i == 4) {
                    0.83
                } else {
                    1.0
                };
            trails[i] = library.add(terrain_mesh(
                render_mesh(trail(&points, width, 25, height)),
                w,
            ));
        }
        Terrain {
            ground,
            rock: library.add(render_mesh(rock)),
            cap: library.add(render_mesh(cap)),
            trails,
            grass: ground_cover(library, w, plan),
            leaf: library.add(render_mesh(blade(0.64, 9))),
            stone: library.add(render_mesh(river_stone(121, [1.0; 3]))),
            distant,
            #[cfg(feature = "bright-toon-water")]
            waterfall: library.add(fall_mesh(w)),
        }
    }
    #[cfg(not(feature = "bright-toon-geometry"))]
    {
        let _ = plan;
        let mut ground = Vec::new();
        for [x0, z0, x1, z1] in land {
            let mut m = Mesh::default();
            let count = 64u32;
            for j in 0..=count {
                for i in 0..=count {
                    let x = x0 + (x1 - x0) * i as f32 / count as f32;
                    let z = z0 + (z1 - z0) * j as f32 / count as f32;
                    m.vertices.push([x, height(x, z), z, 0.0, 1.0, 0.0]);
                    if i < count && j < count {
                        let a = j * (count + 1) + i;
                        let b = a + count + 1;
                        m.indices.extend_from_slice(&[a, b, a + 1, a + 1, b, b + 1]);
                    }
                }
            }
            if let Some(id) = library.add(terrain_mesh(m, w)) {
                ground.push(id);
            }
        }
        Terrain {
            ground,
            rock: None,
            cap: None,
            trails: [None; 5],
            grass: Vec::new(),
            leaf: None,
            stone: None,
            distant: None,
            #[cfg(feature = "bright-toon-water")]
            waterfall: None,
        }
    }
}

fn paving(out: &mut Vec<MeshInstance>, terrain: &Terrain, plan: &IslesPlan, w: &Definition) {
    for (points, ribbon) in plan.trails.iter().zip(terrain.trails) {
        let ochre = [0.83, 0.50, 0.39, 1.0];
        if let Some(id) = ribbon {
            out.push(mesh(id, Finish::Plaster, [0.0; 3], [1.0; 3], ochre));
        } else {
            for segment in points.windows(2) {
                let at = |[x, z]: [f32; 2]| {
                    [
                        w.river.warp(x, z),
                        local_height(w, x, z) * w.relief + 0.029,
                        z,
                    ]
                };
                let mut piece = line(
                    at(segment[0]),
                    at(segment[1]),
                    [1.52, 0.05],
                    Finish::Plaster,
                );
                piece.color = ochre;
                out.push(piece);
            }
        }
    }
}

fn plant(out: &mut Vec<MeshInstance>, t: &Terrain, p: [f32; 3], s: f32, turn: f32) {
    let [x, y, z] = p;
    for i in 0..8 {
        let a = turn + i as f32 * TAU / 8.0;
        let size = s * (0.78 + 0.23 * (i as f32 * 4.3 + turn).cos());
        if let Some(leaf) = t.leaf {
            let tint = if i % 3 == 0 {
                [1.37, 1.36, 0.63, 1.0]
            } else {
                [0.95, 0.78, 0.52, 1.0]
            };
            let mut part = mesh(
                leaf,
                Finish::Foliage,
                p,
                [size * 0.68, size * (1.17 + 0.31 * (i % 2) as f32), size],
                tint,
            );
            part.rotation = quat_axis_angle([0.0, 1.0, 0.0], a);
            out.push(part);
        } else {
            let (sine, cosine) = a.sin_cos();
            let mut part = line(
                p,
                [
                    x + sine * size * 0.5,
                    y + size * 0.62,
                    z + cosine * size * 0.5,
                ],
                [size * 0.24, size * 0.12],
                Finish::Foliage,
            );
            part.mesh = MeshId::SPHERE;
            out.push(part);
        }
    }
}

fn bloom(out: &mut Vec<MeshInstance>, [x, y, z]: [f32; 3], s: f32, twist: f32) {
    let h = y + 0.42 * s;
    for i in 0..5 {
        let (sin, cos) = (TAU * i as f32 / 5.0 + twist).sin_cos();
        let mut petal = mesh(
            MeshId::SPHERE,
            Finish::Lacquer,
            [x + sin * s * 0.29, h + cos * s * 0.24, z + cos * s * 0.18],
            [s * 0.43, s * 0.43, s * 0.31],
            [1.25, 1.46, 2.06, 1.0],
        );
        petal.rotation = quat_axis_angle([1.0, 0.0, 0.0], 0.46);
        out.push(petal);
    }
    ball(
        out,
        Finish::Gold,
        [x, h + 0.054 * s, z - 0.119 * s],
        [0.298 * s; 3],
    );
    for sign in [-1.0, 1.0] {
        let mut petal = mesh(
            MeshId::SPHERE,
            Finish::Foliage,
            [x + sign * 0.192 * s, y + 0.092 * s, z + 0.119 * s],
            [0.51 * s, 0.19 * s, 0.27 * s],
            [0.76, 0.83, 0.76, 1.0],
        );
        petal.rotation = quat_axis_angle([0.0, 0.0, 1.0], sign * 0.31);
        out.push(petal);
    }
}

fn boulder(out: &mut Vec<MeshInstance>, t: &Terrain, [x, y, z]: [f32; 3], s: f32, turn: f32) {
    if let Some(id) = t.stone {
        let mut piece = mesh(
            id,
            Finish::WetStone,
            [x, y - s * 0.17, z],
            [s * 1.14, s * 0.92, s],
            [0.247, 0.26, 0.405, 1.0],
        );
        piece.rotation = quat_axis_angle([0.0, 1.0, 0.0], turn);
        out.push(piece);
    } else {
        stone(out, [x, y + s * 0.20, z], [s, s * 0.9, s], turn);
    }
}

fn grove(
    out: &mut Vec<MeshInstance>,
    at: [f32; 3],
    s: f32,
    ids: Option<[MeshId; 2]>,
    leaf_color: [f32; 4],
) {
    if let Some([a, b]) = ids {
        let rot = quat_axis_angle([0.0, 1.0, 0.0], at[0] * 2.53 + at[2] * 1.55);
        let mut trunk = mesh(a, Finish::Bark, at, [s; 3], [1.17, 1.11, 0.86, 1.0]);
        trunk.rotation = rot;
        out.push(trunk);
        let mut crown = mesh(b, Finish::Foliage, at, [s; 3], leaf_color);
        crown.rotation = rot;
        out.push(crown);
    } else {
        tree(out, at, s, None);
    }
}

fn orchard(
    out: &mut Vec<MeshInstance>,
    t: &Terrain,
    trees: Option<[MeshId; 2]>,
    w: &Definition,
    plan: &IslesPlan,
    solids: &mut ScenerySolids,
) {
    let bough = |a, b, thickness| {
        let mut branch = line(a, b, [thickness, thickness], Finish::Bark);
        branch.mesh = MeshId::SPHERE;
        branch.scale[2] *= 1.35;
        branch.color = [1.31, 0.93, 0.87, 1.0];
        branch
    };
    // A lower fork overhangs the overlook. Its lit outside faces are
    // separated enough to show sky between the wood and the crown.
    out.push(bough([8.76, 5.57, -13.27], [8.52, 7.88, -13.55], 0.65));
    out.push(bough([8.87, 6.1, -13.1], [8.65, 7.86, -13.33], 0.63));
    out.push(bough([8.67, 7.57, -13.33], [8.12, 8.35, -13.98], 0.51));
    out.push(bough([8.15, 8.14, -13.97], [7.24, 8.73, -14.20], 0.38));
    for (i, [x, y, z, s]) in [
        [8.44, 9.445, -14.59, 1.40],
        [7.81, 9.38, -14.40, 1.28],
        [7.28, 9.04, -14.24, 1.30],
        [6.79, 9.02, -14.13, 1.16],
        [6.41, 9.51, -14.03, 1.12],
        [7.87, 9.65, -14.94, 1.42],
        [6.97, 9.45, -14.67, 1.42],
        [8.92, 9.31, -14.57, 1.14],
    ]
    .into_iter()
    .enumerate()
    {
        let amount = (i % 3) as f32 * 0.21;
        out.push(mesh(
            MeshId::SPHERE,
            Finish::Foliage,
            [x, y, z],
            [s, s * 0.96, s],
            [1.37 + amount, 1.38 + amount, 0.63, 1.0],
        ));
    }
    // Tall shade tree by the overlook, then the first two orchard rows.
    for (i, (x, z, s)) in [
        (8.85, -12.91, 1.93),
        (10.02, 4.62, 1.02),
        (9.99, 8.48, 0.87),
        (7.82, -5.31, 1.06),
        (11.15, -7.52, 0.77),
        (7.55, -0.11, 0.85),
        (5.63, 1.92, 0.57),
        (1.54, 2.18, 0.71),
        (1.91, 5.55, 0.46),
        (8.3, 8.2, 0.6),
        (0.13, -15.17, 0.324),
        (-11.53, 12.22, 0.49),
        (4.1, 11.9, 0.56),
        (-13.84, 2.29, 0.43),
        (-11.55, 3.85, 0.56),
        (-18.9, -10.75, 0.77),
        (8.3, 18.9, 0.84),
    ]
    .into_iter()
    .enumerate()
    {
        // The first tree supports the overhanging bough above. The other
        // authored rows are supplied by the rolled grove on generated maps.
        if w.generator.is_some() && i > 0 {
            break;
        }
        let y = floor(x, z).unwrap_or(0.0);
        grove(out, [x, y - 0.04, z], s, trees, [0.91, 1.16, 0.69, 1.0]);
    }
    let mut random = Rand(w.seed);
    for i in 0..(405.0 * w.density) as usize {
        let z = 4.1 + random.unit() * 61.0;
        let x = -54.0 + random.unit() * 76.0;
        if x > 10.9 && z < 19.2
            || x > 4.5 && (21.9..40.0).contains(&z)
            || (x > -13.2 && x < 1.6 && (16.5..22.2).contains(&z))
            || (x < -12.0 && z < 11.0)
            || (w.generator.is_some() && x >= -31. && z <= 39.)
            || plan.trail_distance(x, z) < 1.63
            || (z > 43.5 && (-49.0..-13.0).contains(&x))
        {
            continue;
        }
        let y = overlook_height(x, z);
        let s = 0.25 + 0.49 * random.unit();
        let hue = random.unit();
        // Keep the landing, its low orchard approach and the pool clear.
        // Consume the same size and hue draws as the rest of the orchard.
        if (-13.25..0.25).contains(&x) && (15.9..CROSSING_POOL_END + 0.93).contains(&z)
            || (-8.8..1.4).contains(&x) && (3.0..15.9).contains(&z)
        {
            continue;
        }
        if x < -42. || z > 50. || evani_kit_bright_toon_isles::frontier::footway(x, z) {
            continue;
        }
        if x < -31. || z > 39. {
            solids.round(
                [
                    w.river.warp(x, z),
                    local_height(w, x, z) * w.relief - 0.113,
                    z,
                ],
                0.204 * s,
                3.1 * s,
            );
        }
        let at = [x, y - 0.045, z];
        grove(
            out,
            at,
            s,
            t.distant.or(trees),
            [0.65 + 0.83 * hue, 0.61 + hue * 0.74, 0.85 + hue * 0.32, 1.0],
        );
        let mut bush = mesh(
            MeshId::LOW_SPHERE,
            Finish::Foliage,
            [x + 0.52 * s, y + 0.13 * s, z - 0.09],
            [0.91 * s, 0.73 * s, 0.82 * s],
            [0.69, 0.73, 0.60, 1.0],
        );
        out.push(bush);
        if z < 40.0 {
            for dx in [-0.73, 0.84] {
                let bx = x + dx * s;
                let bz = z + s * (0.5 + 0.46 * dx);
                let by = overlook_height(bx, bz);
                out.push(mesh(
                    MeshId::LOW_SPHERE,
                    Finish::Foliage,
                    [bx, by + 0.13, bz],
                    [0.46 * s, 0.46 * s, 0.5 * s],
                    [0.92, 1.05, 0.64, 1.0],
                ));
                if i % 2 == 0 {
                    ball(
                        out,
                        Finish::Lacquer,
                        [bx + 0.10, by + 0.22, bz - 0.18],
                        [0.14; 3],
                    );
                }
            }
        }
        if i % 3 == 0 {
            bush.position = [x + 0.19, y + 0.13, z - 0.29];
            bush.scale = [0.195, 0.184, 0.173];
            bush.material = Finish::Lacquer.slot();
            out.push(bush);
        }
    }
    // Fill the view between tree groups with flowering shrubs in clusters.
    for i in 0..218 {
        let x = -37.0 + random.unit() * 47.0;
        let z = 1.66 + random.unit() * 40.6;
        if floor(x, z).is_none()
            || plan.trail_distance(x, z) < 0.94
            || (x > 4.5 && z > 21.0)
            || ((-13.6..2.0).contains(&x) && (15.9..CROSSING_POOL_END + 0.75).contains(&z))
        {
            continue;
        }
        let size = 0.25 + random.unit() * 0.49;
        for j in 0..3 {
            let px = x + 0.52 * size * j as f32;
            let pz = z + 0.31 * size * (j % 2) as f32;
            let y = overlook_height(px, pz);
            let h = size * (0.39 + 0.19 * random.unit());
            out.push(mesh(
                MeshId::LOW_SPHERE,
                Finish::Foliage,
                [px, y + h * 0.35, pz],
                [size, h * 1.32, size * 0.93],
                [0.69, 0.71 + 0.36 * random.unit(), 0.55, 1.0],
            ));
            if (i + j) % 3 == 0 {
                ball(
                    out,
                    Finish::Lacquer,
                    [px, y + h * 0.97, pz - 0.19 * size],
                    [0.184; 3],
                );
            }
        }
    }
}

fn rims(out: &mut Vec<MeshInstance>, t: &Terrain, trees: Option<[MeshId; 2]>) {
    for (index, (at, size)) in [
        ([-18.99, -0.83, 1.52], [10.35, 5.01, 8.0]),
        ([-32.15, -0.76, 6.51], [10.68, 4.94, 12.58]),
    ]
    .into_iter()
    .enumerate()
    {
        mesa(out, t, at, size, [0.93, 0.94, 1.16, 1.0]);
        let [x, y, z] = at;
        let [w, h, d] = size;
        for i in 0..11 {
            let a = TAU * (i as f32 / 11.0 + 0.037 * index as f32);
            let (s, c) = a.sin_cos();
            let mut stone = mesh(
                MeshId::BEVEL_CUBE,
                Finish::Soil,
                [x + w * 0.386 * s, y + h * 0.47, z + d * 0.382 * c],
                [w * 0.247, h * (0.876 + 0.075 * s), d * 0.227],
                [1.32 + 0.31 * c, 1.22 + 0.21 * s, 1.01, 1.0],
            );
            stone.rotation = quat_axis_angle([0.0, 1.0, 0.0], a);
            out.push(stone);
            ball(
                out,
                Finish::Grass,
                [x + w * 0.40 * s, y + h * 0.933, z + d * 0.386 * c],
                [w * 0.244, h * 0.19, d * 0.23],
            );
        }
        for (u, v, scale) in [
            (-0.24, -0.07, 0.71),
            (0.14, 0.05, 0.86),
            (-0.07, 0.19, 0.52),
            (0.22, -0.12, 0.49),
        ] {
            grove(
                out,
                [x + w * u, y + h - 0.044, z + d * v],
                scale,
                trees,
                [1.07, 1.12, 0.77, 1.0],
            );
        }
    }
}

fn foreground(out: &mut Vec<MeshInstance>, t: &Terrain, plan: &IslesPlan) {
    // Authoring anchors can land in the middle of a freshly surveyed path.
    // Replant close by on either verge, retaining the actual hillside grade.
    let verge = |x: f32, z: f32, size: f32| {
        let clearance = 0.98 + size * 0.41;
        for radius in [0., 0.4, 0.8, 1.2, 1.6, 2., 2.4] {
            for arm in 0..12 {
                let (s, c) = (2.4 * arm as f32).sin_cos();
                let (u, v) = (x + radius * c, z + radius * s);
                if plan.trail_distance(u, v) >= clearance
                    && (u - 5.9).hypot(v + 16.3) > 1.12
                    && floor(u, v).is_some()
                {
                    return Some((u, v));
                }
            }
        }
        None
    };
    for (i, (x, z, size)) in [
        (7.76, -16.82, 1.41),
        (7.63, -16.03, 0.71),
        (7.23, -15.86, 0.55),
        (5.15, -18.63, 0.96),
        (4.63, -18.33, 1.08),
        (4.46, -17.52, 0.46),
        (1.53, -17.49, 1.66),
        (0.55, -17.13, 1.94),
        (2.09, -13.11, 0.56),
        (7.68, -12.52, 0.55),
        (9.05, -10.85, 0.76),
        (7.11, -9.64, 0.53),
        (6.70, -7.09, 0.47),
        (1.04, -2.7, 0.57),
    ]
    .into_iter()
    .enumerate()
    {
        let Some((x, z)) = verge(x, z, size) else {
            continue;
        };
        plant(out, t, [x, overlook_height(x, z), z], size, i as f32 * 0.87);
    }
    for (x, z, size) in [
        (7.02, -17.24, 0.48),
        (6.47, -17.92, 0.385),
        (7.60, -15.57, 0.23),
        (5.53, -14.22, 0.31),
        (7.58, -12.69, 0.34),
        (2.68, -12.4, 0.31),
    ] {
        let Some((x, z)) = verge(x, z, size) else {
            continue;
        };
        bloom(out, [x, overlook_height(x, z) + 0.024, z], size, x + z);
    }
    for (x, z, size) in [
        (7.26, -18.69, 0.93),
        (7.82, -14.45, 0.89),
        (8.26, -13.7, 1.04),
        (4.61, -15.63, 0.34),
    ] {
        let Some((x, z)) = verge(x, z, size) else {
            continue;
        };
        boulder(out, t, [x, overlook_height(x, z), z], size, x * 1.5);
    }
    let mut random = Rand(27167);
    for i in 0..257 {
        let x = -1.52 + random.unit() * 13.5;
        let z = -11.48 + random.unit() * 26.53;
        if plan.trail_distance(x, z) < 1.15 {
            continue;
        }
        let y = overlook_height(x, z);
        let scale = 0.13 + 0.31 * random.unit();
        let mut shrub = mesh(
            MeshId::LOW_SPHERE,
            Finish::Foliage,
            [x, y + 0.131, z],
            [scale * 1.7, scale, scale * 1.46],
            [0.78, 0.83 + 0.46 * random.unit(), 0.53, 1.0],
        );
        out.push(shrub);
        if i % 2 == 0 {
            shrub.position[1] += scale * 0.41;
            shrub.scale = [scale * 0.55; 3];
            shrub.material = Finish::Lacquer.slot();
            out.push(shrub);
        }
    }
    for (x, z, scale) in [
        (0.35, -15.7, 0.44),
        (0.14, -15.41, 0.55),
        (1.2, -16.11, 0.62),
        (4.68, -17.2, 0.28),
        (7.13, -13.7, 0.42),
        (-1.36, -1.69, 0.69),
    ] {
        let Some((x, z)) = verge(x, z, scale) else {
            continue;
        };
        let y = overlook_height(x, z);
        plant(out, t, [x, y, z], scale, x * 0.49);
        bloom(out, [x + 0.15, y + 0.13, z - 0.11], scale * 0.5, x * 0.73);
    }
}

#[cfg(not(feature = "bright-toon-textures"))]
fn sky(out: &mut Vec<MeshInstance>) {
    // Backlit clouds above the island. The regional survey owns the horizon.
    for (x, y, z, w) in [
        (-14.8, 16.1, 72.0, 14.7),
        (-57.3, 14.2, 91.6, 7.48),
        (-92.3, 18.3, 76.4, 21.0),
        (39.65, 16.38, 70.2, 10.5),
        (-34.2, 13.1, -58.1, 11.6),
        (14.6, 18.9, -65.1, 17.4),
    ] {
        for [dx, dy, s] in [
            [-0.64, -0.09, 0.46],
            [-0.36, 0.028, 0.51],
            [-0.065, 0.13, 0.69],
            [0.24, 0.002, 0.63],
            [0.54, -0.065, 0.43],
            [0.70, -0.117, 0.27],
        ] {
            let size = s * w;
            out.push(mesh(
                MeshId::SPHERE,
                Finish::Plaster,
                [x + w * dx, y + w * dy, z + dx * w * 0.18],
                [size, size * 0.77, size * 0.69],
                [1.94, 2.44, 4.19, 1.0],
            ));
        }
        out.push(mesh(
            MeshId::SPHERE,
            Finish::Plaster,
            [x, y - 0.156 * w, z + 0.13 * w],
            [w * 1.74, w * 0.145, w * 0.53],
            [1.64, 2.11, 3.85, 1.0],
        ));
    }
}

#[cfg(feature = "bright-toon-water")]
pub(super) fn stream(w: &Definition, side: f32, t: f32) -> [f32; 3] {
    let mut p = evani_look_bright_toon::water::curtain(
        FALL_LIP,
        [0.81, -0.59],
        FALL_WIDTH * if w.detail.landscape >= 3 { 1.19 } else { 1.0 },
        FALL_DROP,
        FALL_REACH,
        side,
        t,
    );
    p[0] = w.river.warp(p[0], p[2]);
    p
}

#[cfg(all(feature = "bright-toon-geometry", feature = "bright-toon-water"))]
fn fall_mesh(w: &Definition) -> Mesh {
    let mut m = Mesh::default();
    for i in 0..=25 {
        let t = i as f32 / 25.0;
        for j in 0..=15 {
            let u = j as f32 / 15.0 - 0.5;
            let [x, y, z] = stream(w, u, t);
            let a = stream(w, u, (t - 0.02).max(0.0));
            let b = stream(w, u, (t + 0.02).min(1.0));
            let drop = a[1] - b[1];
            let run = (b[0] - a[0]).hypot(b[2] - a[2]);
            let len = drop.hypot(run).max(0.001);
            m.vertices
                .push([x, y, z, drop * 0.81 / len, run / len, -drop * 0.59 / len]);
            if i < 25 && j < 15 {
                let a = i * 16 + j;
                m.indices.extend_from_slice(&[
                    a,
                    a + 16,
                    a + 1,
                    a + 1,
                    a + 16,
                    a + 17,
                    a,
                    a + 1,
                    a + 16,
                    a + 1,
                    a + 17,
                    a + 16,
                ]);
            }
        }
    }
    m
}

pub(super) fn landscape(
    out: &mut Vec<MeshInstance>,
    terrain: &Terrain,
    trees: Option<[MeshId; 2]>,
    w: &Definition,
    plan: &IslesPlan,
    solids: &mut ScenerySolids,
) {
    for &id in &terrain.ground {
        shape(out, id, Finish::Grass, [0.0; 3], [1.0; 3]);
    }
    for (i, &id) in terrain.grass.iter().enumerate() {
        let shade = [
            [0.60, 0.66, 0.63, 1.0],
            [1.53, 1.51, 0.74, 1.0],
            [1.19, 1.29, 0.85, 1.0],
        ][i];
        out.push(mesh(id, Finish::Grass, [0.0; 3], [1.0; 3], shade));
    }
    if w.generator.is_some() {
        for (center, size) in evani_kit_bright_toon_isles::bank_walls(w) {
            block(out, Finish::Soil, center, size);
        }
    }
    let begin = out.len();
    if w.generator.is_none() {
        // Bank walls and the two connected pools. The downstream shore meets a
        // rising hill. Fit the wall to that height instead of leaving a gap.
        let opening = w.crossing_inlet.unwrap_or(16.95);
        let pool_depth = CROSSING_POOL_END - opening;
        for bank in [-12.01, -1.94] {
            for i in 0..24 {
                let z = opening + (i as f32 + 0.5) * pool_depth / 24.0;
                let y = overlook_height(bank, z);
                block(
                    out,
                    Finish::Soil,
                    [bank, (y - 1.11) * 0.5, z],
                    [0.20, y + 1.11, pool_depth / 24.0 + 0.022],
                );
            }
        }
        for i in 0..24 {
            let x = -12.0 + (i as f32 + 0.5) * 10.0 / 24.0;
            let y = overlook_height(x, CROSSING_POOL_END);
            block(
                out,
                Finish::Soil,
                [x, (y - 1.11) * 0.5, CROSSING_POOL_END + 0.07],
                [0.45, y + 1.11, 0.28],
            );
        }
        for (x, z, d) in [(-1.94, -16.52, 38.84), (-12.03, -23.2, 25.60)] {
            block(out, Finish::Soil, [x, -0.56, z], [0.20, 1.10, d]);
        }
        for (x, z, w) in [
            (-7.0, 2.975, 10.5),
            (-7.0, opening - 0.07, 10.0),
            (-16.1, -1.44, 8.8),
            (-16.1, -10.49, 8.8),
        ] {
            block(out, Finish::Soil, [x, -0.56, z], [w, 1.11, 0.45]);
        }
    }
    shape(
        out,
        MeshId::PLANE,
        Finish::Water,
        [-7.0, -0.591, (CROSSING_POOL_END - 36.35) * 0.5],
        [10.29, 1.0, CROSSING_POOL_END + 36.55],
    );
    shape(
        out,
        MeshId::PLANE,
        Finish::Water,
        [-16.21, -0.59, -5.95],
        [8.74, 1.0, 9.35],
    );
    let paving_start = out.len();
    paving(out, terrain, plan, w);
    let paving_end = out.len();
    let rolled = w.generator.is_some();
    for (x, width) in [(-11.92, 4.52), (-1.92, 3.15)] {
        // The generated slab below spans the exact footing. Retain the
        // rounded support underneath, clear of the actual deck surface.
        mesa(
            out,
            terrain,
            [x, if rolled { -0.98 } else { -0.87 }, 0.0],
            [width, 1.04, 4.1],
            [1.04, 0.84, 0.76, 1.0],
        );
        block(
            out,
            Finish::Grass,
            [x, if rolled { 0.016 } else { 0.057 }, 0.0],
            [width * 0.94, 0.16, 2.89],
        );
        if !rolled {
            block(
                out,
                Finish::Plaster,
                [x, 0.139, 0.0],
                [width * 0.94, 0.034, 1.49],
            );
        }
        for i in 0..6 {
            let tx = x - 0.35 * width + i as f32 * width * 0.133;
            ball(out, Finish::Grass, [tx, -0.047, -1.48], [0.74, 0.36, 0.61]);
            if i % 2 == 0 {
                plant(out, terrain, [tx, 0.048, -1.49], 0.55, i as f32);
            }
        }
    }
    let end = out.len();
    let crossing = w.crossing();
    bridge(out, crossing, w.detail.landscape);
    if w.generator.is_some() {
        for [end, bank] in crossing.landings(w.river) {
            block(
                out,
                Finish::Plaster,
                [(end + bank) * 0.5, 0.10, 0.],
                [(end - bank).abs() + 0.16, 0.06, w.bridge.width],
            );
        }
    }
    let foliage = out.len();
    jump_banks(out, trees, w.detail.crossing, solids);
    #[cfg(not(feature = "bright-toon-textures"))]
    sky(out);
    orchard(out, terrain, trees, w, plan, solids);
    rims(out, terrain, trees);
    foreground(out, terrain, plan);
    #[cfg(feature = "bright-toon-water")]
    if let Some(curtain) = terrain.waterfall {
        out.push(mesh(
            curtain,
            Finish::Water,
            [0.0; 3],
            [1.0; 3],
            [0.74, 0.98, 1.30, 1.0],
        ));
    }
    for (i, (x, z, s)) in [
        (-17.57, -3.42, 1.39),
        (-17.88, -4.47, 1.25),
        (-19.62, -2.14, 1.54),
        (-18.64, -2.37, 1.13),
        (-14.35, -2.39, 1.51),
        (-13.49, -2.68, 1.13),
        (-13.31, -3.51, 0.91),
        (-14.49, -5.30, 1.66),
        (-13.50, -5.84, 1.1),
        (-11.6, -1.76, 0.67),
        (-10.52, -2.32, 0.93),
        (-10.08, -1.45, 0.68),
    ]
    .into_iter()
    .enumerate()
    {
        boulder(out, terrain, [x, -0.61, z], s, i as f32 * 1.19);
    }
    // A grassy outcrop between the bend in the path and the bridge.
    mesa(
        out,
        terrain,
        [-2.51, -0.72, -5.84],
        [4.3, 1.94, 4.24],
        [1.07, 0.79, 0.68, 1.0],
    );
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0;
        let (s, c) = a.sin_cos();
        ball(
            out,
            Finish::Grass,
            [-2.51 + 1.75 * s, 1.03, -5.84 + 1.78 * c],
            [1.28, 0.48, 1.18],
        );
    }
    plant(out, terrain, [-2.1, 1.21, -6.14], 1.08, -0.30);
    bloom(out, [-2.54, 1.36, -6.36], 0.44, 0.72);
    for (x, z, r) in [
        (-10.52, -2.32, 0.91),
        (-14.49, -5.3, 1.32),
        (-17.88, -4.47, 1.09),
    ] {
        for k in 0..23 {
            if k % 8 == 0 {
                continue;
            }
            let at = |i| {
                let a = TAU * i as f32 / 23.0;
                [x + r * a.sin(), -0.558, z + r * a.cos() * 0.78]
            };
            let mut glimmer = line(at(k), at(k + 1), [0.075, 0.035], Finish::Glow);
            glimmer.color = [0.49, 1.13, 2.4, 1.0];
            out.push(glimmer);
        }
    }
    // Columns of different heights give the fall a recessed channel.
    for (i, (x, z, h, w)) in [
        (-13.96, -1.89, 3.54, 1.46),
        (-14.66, -1.18, 3.99, 1.1),
        (-18.91, -2.36, 3.97, 1.71),
        (-14.33, -0.82, 3.8, 1.34),
        (-15.13, -0.81, 4.24, 1.39),
        (-18.26, -1.75, 4.29, 1.51),
        (-19.42, -2.61, 3.28, 1.27),
        (-13.86, -0.88, 2.52, 1.35),
        (-15.18, -0.90, 1.64, 1.24),
    ]
    .into_iter()
    .enumerate()
    {
        let mut side = mesh(
            MeshId::BEVEL_CUBE,
            Finish::Soil,
            [x, h * 0.5 - 0.43, z],
            [w, h + 0.66, w * 1.18],
            [1.48 + 0.25 * (i % 3) as f32, 1.53, 1.12, 1.0],
        );
        side.rotation = quat_axis_angle([0.0, 0.0, 1.0], -0.10 + 0.058 * (i % 4) as f32);
        out.push(side);
        if i < 7 {
            ball(
                out,
                Finish::Grass,
                [x, h - 0.15, z],
                [1.24 * w, 0.73, 1.31 * w],
            );
            ball(
                out,
                Finish::Foliage,
                [x - 0.35, h - 0.31, z - 0.53 * w],
                [0.68, 0.82, 0.72],
            );
        }
    }
    for (x, z, h) in [
        (-12.31, -0.98, 0.28),
        (-13.23, -1.08, 0.26),
        (-13.67, -1.41, 0.30),
        (-13.92, -1.53, 0.26),
        (-13.56, -2.01, 0.12),
        (-18.64, -2.57, 0.33),
        (-19.03, -3.18, 0.23),
    ] {
        ball(out, Finish::Grass, [x, h, z], [1.42, 0.82, 1.31]);
        plant(out, terrain, [x, h + 0.20, z], 0.67, x);
        bloom(out, [x + 0.26, h + 0.48, z - 0.18], 0.35, x);
    }

    let finish = out.len();
    for (i, p) in out.iter_mut().enumerate().take(finish).skip(begin) {
        if (end..foliage).contains(&i) || (paving_start..paving_end).contains(&i) {
            continue;
        }
        #[cfg(feature = "bright-toon-water")]
        if terrain.waterfall == Some(p.mesh) {
            continue;
        }
        let [x, y, z] = p.position;
        if p.mesh == MeshId::PLANE && p.material == Finish::Water.slot() {
            if i < end && (w.river.banks(0.0) != [-12.0, -2.0] || w.river.drift != 0.0) {
                p.scale[0] += 7.0;
            }
            continue;
        }
        let base = overlook_height(x, z);
        if y >= -0.1 {
            p.position[1] += w.landform(x, z, base) * w.relief - base;
        }
        p.position[0] = w.river.warp(x, z);
        if w.detail.landscape >= 1 && p.material == Finish::Foliage.slot() && z > 10.0 && y > 0.0 {
            p.color[0] *= 1.19;
            p.color[1] *= 1.07;
        }
        if w.detail.landscape >= 2 && p.material == Finish::Soil.slot() && z > 27.0 {
            p.color = [1.43, 1.14, 0.93, 1.0];
        }
    }
    // These anchors are already in world space. Keep the hero orchard
    // mesh for every reachable tree, independent of the viewing distance.
    for tree in &plan.trees {
        let [x, z] = tree.at;
        if let Some(y) = world_floor(w, x, z) {
            let index = out.len();
            grove(
                out,
                [x, y - 0.045, z],
                tree.size,
                trees,
                [0.91, 1.16, 0.69, 1.],
            );
            // Open the crown along narrow paths. The trunk and matching
            // collider retain their original diameter and ground contact.
            let clearance = plan.trail_distance(w.river.unwarp(x, z), z);
            let spread = ((clearance - 0.87) / (tree.size * 1.78)).clamp(0.58, 1.);
            if trees.is_some()
                && let Some(crown) = out.get_mut(index + 1)
            {
                crown.scale[0] *= spread;
                crown.scale[2] *= spread;
            }
        }
    }
    solids.round(
        [8.85, local_height(w, 8.85, -12.91) * w.relief - 0.1, -12.91],
        0.34,
        4.0,
    );
    for [x, z, r] in [[-18.99, 1.52, 4.36], [-32.15, 6.51, 4.88]] {
        solids.round([w.river.warp(x, z), -0.83, z], r, 5.1);
    }
    if w.detail.landscape >= 2 {
        for i in 0..32 {
            let z = 1.35 + (i % 7) as f32 * 0.75;
            let x = 6.9 + (i as f32 * 2.35).sin() * 3.2;
            let y = local_height(w, x, z) * w.relief;
            bloom(
                out,
                [w.river.warp(x, z), y + 0.05, z],
                0.26 + 0.04 * (i % 3) as f32,
                x,
            );
        }
    }
}
