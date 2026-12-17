//! Fine-cell joinery. All trades write into the same lattice. Cutting a
//! reveal, corbelling a corner or setting a tile replaces the previous
//! material, so joined pieces never leave two skins on a shared plane.
use super::{Dye, R};
use crate::{MeshInstance, Parts, day};
use evani_render::mesh::{Mesh, MeshLibrary};
use evani_voxel::mesh::{greedy, quad};
use evani_world_engram::style::linear;
use std::collections::{BTreeMap, VecDeque};

const START: [i32; 3] = [32, -2, 368];
const EXTENT: [usize; 3] = [368, 144, 320];
const UNIT: f32 = 1. / 16.;

pub(super) struct Yard {
    start: [i32; 3],
    extent: [usize; 3],
    step: [usize; 3],
    voxels: Vec<u8>,
    dyes: Vec<Dye>,
    lights: Vec<(usize, [f32; 3])>,
    pub(super) seed: u32,
}

impl Yard {
    pub(super) fn new(seed: u32) -> Self {
        Self::region(seed, START, EXTENT)
    }

    /// The roadside cottage uses exactly the same joinery, block ramps,
    /// light propagation and exposed-face merge as the market district.
    pub(super) fn roadside(seed: u32) -> Self {
        Self::region(seed, [-72, -2, -56], [144, 142, 112])
    }

    fn region(seed: u32, start: [i32; 3], extent: [usize; 3]) -> Self {
        let step = [1, extent[0], extent[0] * extent[1]];
        Self {
            start,
            extent,
            step,
            voxels: vec![0; step[2] * extent[2]],
            dyes: vec![super::AIR],
            lights: vec![],
            seed,
        }
    }

    /// Origin is the bottom middle of the run. Odd runs use the lower
    /// centre corner. Every exposed corner is a multiple of one Fine cell.
    pub(super) fn b(&mut self, dye: Dye, [x, y, z]: [i32; 3], [w, h, d]: [i32; 3]) {
        let start = [x - w / 2, y, z - d / 2];
        let size = [w, h, d];
        let mut lo = [0; 3];
        let mut hi = [0; 3];
        for i in 0..3 {
            lo[i] = (start[i] - self.start[i]).max(1) as usize;
            hi[i] =
                (start[i] + size[i] - self.start[i]).clamp(0, self.extent[i] as i32 - 1) as usize;
            if hi[i] <= lo[i] {
                return;
            }
        }
        let id = if dye.0 == R::Glow {
            let at = std::array::from_fn(|i| (start[i] as f32 + size[i] as f32 * 0.5) * UNIT);
            self.lights.push((self.dyes.len(), at));
            self.dyes.push(dye);
            self.dyes.len() - 1
        } else if let Some(id) = self.dyes.iter().position(|v| *v == dye) {
            id
        } else {
            self.dyes.push(dye);
            self.dyes.len() - 1
        };
        debug_assert!(u8::try_from(id).is_ok());
        for k in lo[2]..hi[2] {
            for j in lo[1]..hi[1] {
                let row = k * self.step[2] + j * self.step[1];
                self.voxels[row + lo[0]..row + hi[0]].fill(id as u8);
            }
        }
    }

    /// Diffuse firelight through open cells only. Frame posts, stone and
    /// shutters interrupt the flood. Far shop windows retain their pools
    /// even when the seven live lights follow the player out of the square.
    fn lanterns(&self) -> Vec<u8> {
        let mut field = vec![0; self.voxels.len()];
        let mut queue = VecDeque::new();
        for (i, &id) in self.voxels.iter().enumerate() {
            if id != 0 && self.dyes[id as usize].0 == R::Glow {
                field[i] = 42;
                queue.push_back(i);
            }
        }
        while let Some(i) = queue.pop_front() {
            let power = field[i] - 1;
            if power == 0 {
                continue;
            }
            for axis in 0..3 {
                let q = i / self.step[axis] % self.extent[axis];
                if q == 0 || q + 1 == self.extent[axis] {
                    continue;
                }
                for j in [i - self.step[axis], i + self.step[axis]] {
                    if self.voxels[j] == 0 && field[j] < power {
                        field[j] = power;
                        queue.push_back(j);
                    }
                }
            }
        }
        field
    }

    pub(super) fn finish(self, out: &mut Parts, lib: &mut MeshLibrary) -> bool {
        let field = self.lanterns();
        let mut groups = BTreeMap::<usize, Mesh>::new();
        // Sweep boundaries, keeping the air side, face direction, material,
        // lamp band and degree of enclosure in the greedy merge key.
        for axis in 0..3 {
            let u = (axis + 1) % 3;
            let v = (axis + 2) % 3;
            let mut mask = vec![0; self.extent[u] * self.extent[v]];
            for plane in 1..self.extent[axis] {
                for j in 1..self.extent[v] - 1 {
                    let row = j * self.step[v] + plane * self.step[axis];
                    for i in 1..self.extent[u] - 1 {
                        let after = row + i * self.step[u];
                        let before = after - self.step[axis];
                        let (a, b) = (self.voxels[before], self.voxels[after]);
                        if (a == 0) == (b == 0) {
                            continue;
                        }
                        let outside = if a == 0 { before } else { after };
                        let dye = a.max(b) as usize;
                        let mut key = dye * 16;
                        if self.dyes[dye].0 != R::Glow {
                            let blocked = [
                                outside + self.step[u],
                                outside - self.step[u],
                                outside + self.step[v],
                                outside - self.step[v],
                            ]
                            .iter()
                            .filter(|&&k| self.voxels[k] != 0)
                            .count();
                            let ground_contact = (u == 1 && i == 3) || (v == 1 && j == 3);
                            let shade = (blocked + usize::from(ground_contact)).min(3);
                            let heat = field[outside] as usize / 11;
                            key += heat * 4 + shade;
                        }
                        mask[j * self.extent[u] + i] = 2 * key + usize::from(a == 0);
                    }
                }
                greedy(
                    &mut mask,
                    self.extent[u],
                    self.extent[v],
                    |i, j, w, h, key| {
                        let mesh = groups.entry(key / 2).or_default();
                        let mut n = [0.; 3];
                        n[axis] = if key.is_multiple_of(2) { 1. } else { -1. };
                        let vertex = |x: usize, y: usize| {
                            let mut p = self.start;
                            p[axis] += plane as i32;
                            p[u] += x as i32;
                            p[v] += y as i32;
                            p.map(|a| a as f32 * UNIT)
                        };
                        quad(
                            &mut mesh.vertices,
                            &mut mesh.indices,
                            [
                                vertex(i, j),
                                vertex(i + w, j),
                                vertex(i + w, j + h),
                                vertex(i, j + h),
                            ],
                            n,
                        );
                    },
                );
            }
        }
        if groups.len() + lib.live_count() > evani_render::mesh::MAX_CUSTOM_MESHES {
            return false;
        }
        let palette = day().palette.map(linear);
        for (key, mut mesh) in groups {
            let id = key / 16;
            let Dye(role, rgb) = self.dyes[id];
            let mut at = [0.; 3];
            let color = if role == R::Glow {
                if let Some((_, pivot)) = self.lights.iter().find(|(k, _)| *k == id) {
                    at = *pivot;
                    for vertex in &mut mesh.vertices {
                        for i in 0..3 {
                            vertex[i] -= at[i];
                        }
                    }
                }
                [1.2, 1.05, 0.78, 1.]
            } else {
                let base = linear(rgb);
                // Warm red roof tiles and reflected cobble colour in the
                // shaded square. Retain the district's cool stone shadows.
                let tint = match role {
                    R::Roof => [1.54, 1.26, 1.02],
                    R::Wood => [1.4, 1.19, 1.03],
                    R::Cloth => [1.26, 1.08, 0.96],
                    R::Road => [1.22, 1.05, 0.93],
                    R::Wall => [1.25, 1.03, 0.91],
                    _ => [1.; 3],
                };
                let mut c = [1.; 4];
                let heat = [0., 0.19, 0.54, 1.][key / 4 % 4];
                let contact = [1., 0.89, 0.75, 0.61][key % 4];
                for i in 0..3 {
                    let bounce = [2.6, 1.03, 0.18][i] * heat;
                    c[i] = base[i] * tint[i] / palette[role as usize][i] * contact * (1. + bounce);
                }
                c
            };
            let Some(mesh_id) = lib.add(mesh) else {
                return false;
            };
            out.push(MeshInstance {
                material: role as u32,
                color,
                ..MeshInstance::new(mesh_id, at)
            });
        }
        true
    }
}
