//! The mill race, local to the playable crossing. Units are metres.
//! Both collision lips are kept distinct from the rough edges below them.
use crate::atelier::*;
use std::f32::consts::{PI, TAU};

mod green;
mod race;
mod ravine;
mod tailrace;
mod timber;

pub use race::spray;
pub use tailrace::tailrace;
pub use timber::wheel;

pub const WHEEL: P = [-5.38, 0.70, -2.16];
pub const LANTERN: P = [3.76, 1.97, -1.56];

const UP: P = [0., 1., 0.];
const EAST: P = [1., 0., 0.];
const FRONT: P = [0., 0., 1.];

pub fn build(b: &mut Batch, seed: u32) {
    // Split random streams so that adding foliage never moves a structural joint.
    ravine::gorge(b, &mut Rng(seed ^ 0x375b_a127));
    race::water(b, &mut Rng(seed ^ 0x81d2_79ab));
    timber::mill(b, &mut Rng(seed ^ 0x3e51_892d));
    green::banks(b, &mut Rng(seed ^ 0x7ed2_d9b7));
}

fn length(v: P) -> f32 {
    dot(v, v).sqrt()
}

/// A compact grid with area-weighted normals. Rows follow v, columns follow u.
/// A finite patch keeps the two edges distinct. A sleeve welds its last column
/// to the first, which also lets each rock keep a continuous weathered surface.
fn patch(
    b: &mut Batch,
    mat: Mat,
    color: u32,
    cells: [usize; 2],
    wrap: bool,
    point: impl Fn(f32, f32) -> P,
) {
    let dst = b.mesh(mat, color);
    let base = dst.vertices.len();
    let [nx, ny] = cells;
    let stride = nx + usize::from(!wrap);
    dst.vertices.reserve(stride * (1 + ny));
    dst.indices.reserve(nx * ny * 6);
    for y in 0..=ny {
        for x in 0..stride {
            let [a, h, z] = point(x as f32 / nx as f32, y as f32 / ny as f32);
            dst.vertices.push([a, h, z, 0., 0., 0.]);
        }
    }
    for y in 0..ny {
        let start = base + y * stride;
        for x in 0..nx {
            let i = start + x;
            let j = start + (x + 1) % stride;
            for face in [[i, j, j + stride], [i, j + stride, i + stride]] {
                let [a, c, d] = face.map(|k| {
                    let p = dst.vertices[k];
                    [p[0], p[1], p[2]]
                });
                let n = cross(sub(c, a), sub(d, a));
                for idx in face {
                    let v = &mut dst.vertices[idx];
                    v[3] += n[0];
                    v[4] += n[1];
                    v[5] += n[2];
                    dst.indices.push(idx as u32);
                }
            }
        }
    }
    for v in &mut dst.vertices[base..] {
        let n = unit([v[3], v[4], v[5]]);
        v[3..].copy_from_slice(&n);
    }
}
