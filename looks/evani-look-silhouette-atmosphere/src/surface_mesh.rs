//! Grid patches share vertices and area-weighted normals across adjacent quads.
use super::{Parts, R, place};
use evani_render::mesh::{Mesh, MeshLibrary};
pub type P = [f32; 3];

pub fn add(p: P, q: P) -> P {
    std::array::from_fn(|i| p[i] + q[i])
}
pub fn mul(p: P, s: f32) -> P {
    p.map(|x| x * s)
}
pub fn mix(p: P, q: P, t: f32) -> P {
    add(mul(p, 1. - t), mul(q, t))
}
pub fn cross([x, y, z]: P, [a, b, c]: P) -> P {
    [y * c - z * b, z * a - x * c, x * b - y * a]
}
pub fn unit(p: P) -> P {
    mul(p, 1. / p[0].hypot(p[1]).hypot(p[2]).max(1e-10))
}
pub fn merge(a: &mut Mesh, m: Mesh, p: P) {
    let start = a.vertices.len() as u32;
    a.vertices.extend(
        m.vertices
            .into_iter()
            .map(|[x, y, z, i, j, k]| [x + p[0], y + p[1], z + p[2], i, j, k]),
    );
    a.indices.extend(m.indices.into_iter().map(|i| start + i));
}
pub fn patch(m: &mut Mesh, nx: usize, ny: usize, flip: bool, point: impl Fn(f32, f32) -> P) {
    let base = m.vertices.len();
    let stride = nx + 1;
    for j in 0..=ny {
        for i in 0..=nx {
            let [x, y, z] = point(i as f32 / nx as f32, j as f32 / ny as f32);
            m.vertices.push([x, y, z, 0., 0., 0.]);
            if i == 0 || j == 0 {
                continue;
            }
            let d = base + j * stride + i;
            let (a, b, c) = (d - stride - 1, d - stride, d - 1);
            for [i, j, k] in [[a, b, d], [a, d, c]] {
                let (j, k) = if flip { (k, j) } else { (j, k) };
                let delta = |t: usize| std::array::from_fn(|l| m.vertices[t][l] - m.vertices[i][l]);
                let n = cross(delta(j), delta(k));
                for idx in [i, j, k] {
                    for (l, component) in n.iter().enumerate() {
                        m.vertices[idx][3 + l] += component;
                    }
                    m.indices.push(idx as u32);
                }
            }
        }
    }
    for v in &mut m.vertices[base..] {
        let n = unit([v[3], v[4], v[5]]);
        v[3..].copy_from_slice(&n);
    }
}
pub fn submit(o: &mut Parts, lib: &mut MeshLibrary, groups: Vec<(Mesh, R, f32)>) -> bool {
    let start = o.len();
    for (m, role, shade) in groups {
        if let Some(id) = lib.add(m) {
            place(o, id, role, [0.; 3], [1.; 3], shade);
        } else {
            for part in o.drain(start..) {
                lib.remove(part.mesh);
            }
            return false;
        }
    }
    true
}
