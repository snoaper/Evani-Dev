//! Fine blocks to a mesh: every voxel face open to the air, merged into the
//! largest rectangles of one colour (greedy meshing), one part per material
//! and shade. The voxels stay whole cubes ([`super::vox::VOX`] = 5 cm), so
//! the 3D object reads as the same fine blocks the pixel bakes are drawn
//! from (Evani Cinematic Pixel, WK10).
//!
//! Colours: in WK10 each face is one of its material's four palette steps
//! (the cell's step 2, lifted or lowered by its surface pattern's bias:
//! mortar joints a step or two down, the lit lips of blocks a step up), the
//! palette-locked look; in Realism the same cubes take smooth tones between
//! the steps (no hard four-step banding). The scene's light does the rest.

use super::pal::{self, EMPTY, Mat};
use super::vox::{Model, V3, VOX};
use evani_procedural::geo::Mesh;
use evani_procedural::{Part, REALISM};

/// Shading biases a cell can carry (-3..=3).
const BIASES: usize = 7;

/// A cell's colour bin: its material and bias.
fn key(mat: Mat, bias: i8) -> usize {
    usize::from(mat) * BIASES + (i32::from(bias).clamp(-3, 3) + 3) as usize
}

/// Every bin's faces, gathered over the placed models.
pub struct Blocks {
    bins: Vec<Mesh>,
}

impl Default for Blocks {
    fn default() -> Self {
        Self { bins: (0..pal::COUNT * BIASES).map(|_| Mesh::default()).collect() }
    }
}

fn quad(m: &mut Mesh, p: [V3; 4], n: V3) {
    let e1 = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
    let e2 = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
    let c = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
    let out = c[0] * n[0] + c[1] * n[1] + c[2] * n[2] >= 0.0;
    let base = m.vertices.len() as u32;
    for q in p {
        m.vertices.push([q[0], q[1], q[2], n[0], n[1], n[2]]);
    }
    if out {
        m.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    } else {
        m.indices.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
    }
}

impl Blocks {
    /// Add model `m` placed with its origin at `at` (metres). Bottom faces
    /// at or under the ground (y = 0) are left out.
    pub fn add(&mut self, m: &Model, at: V3) {
        let n = m.n;
        for axis in 0..3 {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            for sign in [1i32, -1] {
                let mut mask = vec![0usize; n[u] * n[v]];
                for d in 0..n[axis] {
                    // A bottom face on the ground or under it is never seen.
                    if axis == 1 && sign < 0 && m.lo[1] + d as f32 * VOX + at[1] <= 1e-3 {
                        continue;
                    }
                    // Which faces in this slice are open, and their bins (+1).
                    for iv in 0..n[v] {
                        for iu in 0..n[u] {
                            let mut c = [0i32; 3];
                            c[axis] = d as i32;
                            c[u] = iu as i32;
                            c[v] = iv as i32;
                            let k = match m.get(c[0], c[1], c[2]) {
                                Some(cell) if cell.mat != EMPTY => {
                                    let mut o = c;
                                    o[axis] += sign;
                                    if m.filled(o[0], o[1], o[2]) { 0 } else { key(cell.mat, cell.bias) + 1 }
                                }
                                _ => 0,
                            };
                            mask[iv * n[u] + iu] = k;
                        }
                    }
                    // The largest rectangles of one bin.
                    let plane = m.lo[axis] + (d as f32 + if sign > 0 { 1.0 } else { 0.0 }) * VOX + at[axis];
                    let mut normal = [0.0; 3];
                    normal[axis] = sign as f32;
                    for iv in 0..n[v] {
                        let mut iu = 0;
                        while iu < n[u] {
                            let k = mask[iv * n[u] + iu];
                            if k == 0 {
                                iu += 1;
                                continue;
                            }
                            let mut w = 1;
                            while iu + w < n[u] && mask[iv * n[u] + iu + w] == k {
                                w += 1;
                            }
                            let mut h = 1;
                            'grow: while iv + h < n[v] {
                                for x in 0..w {
                                    if mask[(iv + h) * n[u] + iu + x] != k {
                                        break 'grow;
                                    }
                                }
                                h += 1;
                            }
                            for y in 0..h {
                                for x in 0..w {
                                    mask[(iv + y) * n[u] + iu + x] = 0;
                                }
                            }
                            let corner = |a: usize, b: usize| -> V3 {
                                let mut p = [0.0; 3];
                                p[axis] = plane;
                                p[u] = m.lo[u] + a as f32 * VOX + at[u];
                                p[v] = m.lo[v] + b as f32 * VOX + at[v];
                                p
                            };
                            let p = [corner(iu, iv), corner(iu + w, iv), corner(iu + w, iv + h), corner(iu, iv + h)];
                            quad(&mut self.bins[k - 1], p, normal);
                            iu += w;
                        }
                    }
                }
            }
        }
    }

    /// Triangles so far.
    pub fn triangles(&self) -> usize {
        self.bins.iter().map(|b| b.indices.len() / 3).sum()
    }

    /// The parts in `style` (WK10 or Realism), lifted so the lowest face
    /// stands on y = 0.
    pub fn parts(self, style: &str) -> Vec<Part> {
        let low = self.bins.iter().flat_map(|b| b.vertices.iter()).map(|v| v[1]).fold(f32::MAX, f32::min);
        let lift = if low.is_finite() { -low } else { 0.0 };
        let wk10 = style != REALISM;
        self.bins
            .into_iter()
            .enumerate()
            .filter(|(_, b)| !b.indices.is_empty())
            .map(|(i, mut b)| {
                for v in &mut b.vertices {
                    v[1] += lift;
                }
                let mat = (i / BIASES) as Mat;
                let bias = (i % BIASES) as i32 - 3;
                let part = Part::new(b, colour(mat, bias, wk10));
                if pal::emissive(mat) { part.material("glow") } else { part }
            })
            .collect()
    }
}

fn lin(c: u32) -> f32 {
    let s = c as f32 / 255.0;
    if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
}

fn ramp(mat: Mat, step: usize) -> [f32; 3] {
    let v = pal::RAMPS[usize::from(mat).min(pal::COUNT - 1)][step.min(3)];
    [lin((v >> 16) & 255), lin((v >> 8) & 255), lin(v & 255)]
}

/// A cell's linear albedo: WK10 a palette step, Realism a smooth tone.
pub fn colour(mat: Mat, bias: i32, wk10: bool) -> [f32; 3] {
    if pal::emissive(mat) {
        return ramp(mat, (2 + bias.signum().max(0)) as usize);
    }
    if wk10 {
        return ramp(mat, (2 + bias).clamp(0, 3) as usize);
    }
    let t = (1.5 + bias as f32 * 0.4).clamp(0.0, 3.0);
    let (a, f) = (t.floor() as usize, t.fract());
    let (lo, hi) = (ramp(mat, a), ramp(mat, a + 1));
    std::array::from_fn(|k| lo[k] + (hi[k] - lo[k]) * f)
}
