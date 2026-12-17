//! Instanced exterior kit for the roads and villages of the Expanse.
//! All templates use metres, +Y up, +Z at the front. A root is the
//! rebased point at grade, never an absolute double cast to a float.
use crate::atelier::*;
use crate::overlook::{TreeKind, plant_tree};
use evani_world_engram::expanse::{Kind, Site};
use std::f32::consts::{PI, TAU};
mod masonry;
mod planting;
mod roofs;
#[cfg(test)]
mod tests;

const UP: P = [0., 1., 0.];
const EAST: P = [1., 0., 0.];
const SOUTH: P = [0., 0., 1.];
const COTTAGE: [f32; 2] = [6.4, 5.8];
const CAMPANILE: f32 = 4.;
const TREE_AGES: [f32; 3] = [1.82, 2.88, 4.35];
const SPECIES: [TreeKind; 5] = [
    TreeKind::Olive,
    TreeKind::Coppice,
    TreeKind::Fir,
    TreeKind::Holm,
    TreeKind::Orchard,
];

fn hash(mut v: u32) -> u32 {
    v = (v ^ (v >> 16)).wrapping_mul(0x7feb_352d);
    v = (v ^ (v >> 15)).wrapping_mul(0x846c_a68b);
    v ^ (v >> 16)
}

fn vertex(mesh: &mut Mesh, point: P, normal: P) -> u32 {
    let i = mesh.vertices.len() as u32;
    mesh.vertices.push([
        point[0], point[1], point[2], normal[0], normal[1], normal[2],
    ]);
    i
}

/// Round timber, ironwork or turned metal. Profile radii are never zero.
/// Caps are flat fans without duplicate polar vertices.
fn spindle(mesh: &mut Mesh, base: P, axis: P, profile: &[(f32, f32)], sides: usize) {
    let direction = unit(axis);
    let x = unit(cross(
        if direction[1].abs() > 0.93 { EAST } else { UP },
        direction,
    ));
    let y = cross(direction, x);
    let first = mesh.vertices.len() as u32;
    for (j, &(depth, radius)) in profile.iter().enumerate() {
        let (a, r0) = profile[j.saturating_sub(1)];
        let (c, r1) = profile[(j + 1).min(profile.len() - 1)];
        let taper = (r0 - r1) / (c - a).max(0.00001);
        let ring = add(base, mul(direction, depth));
        for k in 0..sides {
            let (s, c) = (k as f32 * TAU / sides as f32).sin_cos();
            let out = add(mul(x, c), mul(y, s));
            let i = vertex(
                mesh,
                add(ring, mul(out, radius)),
                unit(add(out, mul(direction, taper))),
            );
            if j > 0 {
                let w = sides as u32;
                let next = first + (j * sides + (k + 1) % sides) as u32;
                mesh.indices.extend([i - w, next - w, i, i, next - w, next]);
            }
        }
    }
    let top = mesh.vertices.len() as u32 - sides as u32;
    for k in 1..sides as u32 - 1 {
        mesh.indices
            .extend([first, first + k + 1, first + k, top, top + k, top + k + 1]);
    }
}

struct Tree {
    canopy: Parts,
    distant: Parts,
}

/// One immutable library is shared across all streamed tiles. No new mesh is
/// registered during placement or when a tile leaves and re-enters the scene.
pub struct Specimens {
    trees: Vec<Tree>,
    houses: Vec<Parts>,
    towers: Vec<Parts>,
    herbs: Vec<Parts>,
}

impl Specimens {
    pub fn grow(lib: &mut MeshLibrary, seed: u32) -> Result<Self, String> {
        let mut trees = Vec::new();
        for (i, &height) in TREE_AGES.iter().enumerate() {
            for (j, &kind) in SPECIES.iter().enumerate() {
                let mut tree = Batch::new();
                let mut genes = Rng(hash(seed ^ 0xa5bc_7902 ^ ((i * SPECIES.len() + j) as u32)));
                plant_tree(&mut tree, &mut genes, [0.; 3], height, kind);
                trees.push(tree);
            }
        }
        let houses: Vec<_> = (0..6)
            .map(|k| masonry::cottage(hash(seed ^ 0x418c_4611 ^ k), k as usize))
            .collect();
        let towers: Vec<_> = (0..2)
            .map(|k| masonry::tower(hash(seed ^ 0x8ac3_f47d ^ k), k))
            .collect();
        let herbs: Vec<_> = (0..9)
            .map(|k| planting::meadow(hash(seed ^ 0x483d_60ac ^ k), k))
            .collect();
        // The outer canopy uses two leaf pigments and the retained scaffold.
        // Preflight every slot before mutating the scene library.
        let required = trees
            .iter()
            .chain(&houses)
            .chain(&towers)
            .chain(&herbs)
            .map(Batch::len)
            .sum::<usize>()
            + trees.len() * 3;
        let free = evani_render::mesh::MAX_CUSTOM_MESHES - lib.live_count();
        if required > free {
            return Err(format!(
                "countryside needs {required} mesh slots, {free} free"
            ));
        }
        let mut models = Vec::with_capacity(trees.len());
        for (i, tree) in trees.into_iter().enumerate() {
            let canopy = tree.install(lib)?;
            let h = TREE_AGES[i / SPECIES.len()];
            let far = planting::distant(lib, &canopy, h, hash(seed ^ i as u32));
            let distant = far.install(lib)?;
            models.push(Tree { canopy, distant });
        }
        let mut install = |groups: Vec<Batch>| {
            groups
                .into_iter()
                .map(|g| g.install(lib))
                .collect::<Result<Vec<_>, _>>()
        };
        Ok(Self {
            trees: models,
            houses: install(houses)?,
            towers: install(towers)?,
            herbs: install(herbs)?,
        })
    }

    /// The caller supplies site.y through the already-rebased root. Use this
    /// form for every approachable tile, including the driving corridor.
    pub fn place(&self, out: &mut Parts, site: &Site, root: P) {
        self.emit(out, site, root, false);
    }

    /// Optional outer ring for sites beyond 200 m. Building footprints,
    /// rooflines, openings and tree trunks use exactly the same geometry.
    pub fn place_far(&self, out: &mut Parts, site: &Site, root: P) {
        self.emit(out, site, root, true);
    }

    fn emit(&self, out: &mut Parts, site: &Site, root: P, far: bool) {
        let index = hash(site.variant) as usize;
        let (shape, scale) = match site.kind {
            Kind::Tree => {
                let age = if site.scale < 2.34 {
                    0
                } else if site.scale < 3.65 {
                    1
                } else {
                    2
                };
                let key = age * SPECIES.len() + index % SPECIES.len();
                let form = &self.trees[key];
                let size = site.scale / TREE_AGES[age];
                let width = 0.89 + 0.21 * ((index >> 8) & 255) as f32 / 255.;
                let depth = 0.91 + 0.22 * ((index >> 16) & 255) as f32 / 255.;
                (
                    if far { &form.distant } else { &form.canopy },
                    [size * width, size, size * depth],
                )
            }
            Kind::House => (
                &self.houses[index % self.houses.len()],
                [site.width / COTTAGE[0], site.scale, site.depth / COTTAGE[1]],
            ),
            Kind::Tower => (
                &self.towers[index % self.towers.len()],
                [site.width / CAMPANILE, site.scale, site.depth / CAMPANILE],
            ),
        };
        let bias = [0.89, 0.94, 1., 1.04, 1.10][(index >> 12) % 5];
        let warmth = [0.87, 0.959, 1., 1.035, 1.09][(index >> 7) % 5];
        let roof = [0.73, 0.87, 0.988, 1.11, 1.22][(index >> 19) % 5];
        let rotation = evani_render::math::quat_axis_angle(UP, site.yaw);
        for &piece in shape {
            let [r, g, b, a] = piece.color;
            let col = match piece.material {
                m if m == Mat::Tile.slot() => [r * roof, g * roof * warmth, b * roof, a],
                m if m == Mat::Plaster.slot() => {
                    [r * bias * warmth, g * bias, b * bias / warmth, a]
                }
                m if m == Mat::Leaf.slot() => [r * bias * warmth, g * bias, b / warmth, a],
                _ => [r, g, b, a],
            };
            out.push(MeshInstance {
                position: root,
                rotation,
                scale,
                color: col,
                ..piece
            });
        }
    }

    /// A deterministic tussock, low herb or flower group anchored slightly
    /// below the soil. All axes are local and the scale is dimensionless.
    pub fn grass(&self, out: &mut Parts, root: P, variant: u32, scale: f32) {
        if scale <= 0. || !scale.is_finite() {
            return;
        }
        let id = hash(variant);
        let stand = &self.herbs[id as usize % self.herbs.len()];
        let rotation =
            evani_render::math::quat_axis_angle(UP, TAU * ((id >> 8) as f32 / 16777216.));
        let size = [
            scale * (0.78 + 0.41 * (id & 255) as f32 / 255.),
            scale,
            scale,
        ];
        for &source in stand {
            out.push(MeshInstance {
                position: root,
                rotation,
                scale: size,
                ..source
            });
        }
    }
}
