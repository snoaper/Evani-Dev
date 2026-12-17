//! Cut the road, verge and paving from each terrain triangle. Clipped
//! points interpolate the source plane, so markings do not change grade.
use super::survey::{CELLS, Grid, N, hub};
use super::{Mesh, P, Palette, TILE};
use evani_world_engram::expanse::Ground;
use std::collections::BTreeMap;

mod horizon;
pub(super) mod ridges;
pub(super) use horizon::Horizon;

const GRASS: usize = 0;
const MEADOW: usize = 1;
pub(super) const ROAD: usize = 2;
pub(super) const TRAIL: usize = 3;
const PAVING: usize = 4;
const BANK: usize = 5;
pub(super) const LINE: usize = 6;
pub(super) const EDGING: usize = 7;

#[derive(Clone, Copy, Default)]
struct Point {
    p: P,
    n: P,
    d: [f32; 5],
}
impl Point {
    fn layers(v: Ground, up: f32) -> [f32; 5] {
        [
            v.road,
            v.path,
            v.pavement,
            up - 0.776,
            0.691 - v.field - 0.32 * v.moisture - 0.16 * v.woods,
        ]
    }

    fn cover(&self) -> usize {
        if self.d[3] < 0. {
            BANK
        } else if self.d[4] < 0. {
            GRASS
        } else {
            MEADOW
        }
    }

    fn at(g: &Grid, x: usize, z: usize) -> Self {
        let v = g.node(x, z);
        let n = g.normal(x, z);
        Self {
            p: [x as f32, v.height, z as f32],
            n,
            d: Self::layers(v, n[1]),
        }
    }
    fn mix(self, other: Self, u: f32) -> Self {
        let blend = |a: P, b: P| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u);
        let mut n = blend(self.n, other.n);
        let inv = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().recip();
        for a in &mut n {
            *a *= inv;
        }
        Self {
            p: blend(self.p, other.p),
            n,
            d: std::array::from_fn(|i| self.d[i] + (other.d[i] - self.d[i]) * u),
        }
    }
    fn push(self, m: &mut Mesh) -> u32 {
        let id = m.vertices.len() as u32;
        m.vertices.push([
            self.p[0], self.p[1], self.p[2], self.n[0], self.n[1], self.n[2],
        ]);
        id
    }
}

/// A triangle cut by five half-spaces. The convex remainder gains at
/// most one vertex per cut. Keep it on the stack, including road stripes.
#[derive(Clone, Copy, Default)]
struct Piece {
    p: [Point; 16],
    len: usize,
}
impl Piece {
    fn push(&mut self, p: Point) {
        self.p[self.len] = p;
        self.len += 1;
    }
    fn split(&mut self, axis: usize, level: f32) -> Self {
        let mut take = Self::default();
        if self.len == 0 {
            return take;
        }
        let mut rest = Self::default();
        let mut a = self.p[self.len - 1];
        for &d in &self.p[..self.len] {
            let u = a.d[axis] - level;
            let v = d.d[axis] - level;
            if (u < 0. && v > 0.) || (u > 0. && v < 0.) {
                let t = a.mix(d, u / (u - v));
                take.push(t);
                rest.push(t);
            }
            if v <= 0. {
                take.push(d);
            }
            if v >= 0. {
                rest.push(d);
            }
            a = d;
        }
        *self = rest;
        take
    }
    fn emit(&self, m: &mut Mesh) {
        if self.len < 3 {
            return;
        }
        let base = m.vertices.len() as u32;
        for &v in &self.p[..self.len] {
            v.push(m);
        }
        for i in 2..self.len as u32 {
            let [a, b, c] = [self.p[0].p, self.p[i as usize - 1].p, self.p[i as usize].p];
            let det = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
            if det > 1.0e-8 {
                m.indices.extend([base, base + i - 1, base + i]);
            }
        }
    }
}

type Layers = [Mesh; 8];
fn cut(mesh: &mut Layers, tri: [Point; 3], dash: bool) {
    let mut p = Piece::default();
    for q in tri {
        p.push(q);
    }
    if tri.iter().any(|q| q.d[0] <= 0.24) {
        if dash {
            p.split(0, -3.583).emit(&mut mesh[ROAD]);
            p.split(0, -3.417).emit(&mut mesh[LINE]);
        }
        p.split(0, -0.232).emit(&mut mesh[ROAD]);
        p.split(0, -0.129).emit(&mut mesh[LINE]);
        p.split(0, 0.).emit(&mut mesh[ROAD]);
        p.split(0, 0.224).emit(&mut mesh[EDGING]);
    }
    if tri.iter().any(|q| q.d[1] <= 0.) {
        p.split(1, 0.).emit(&mut mesh[TRAIL]);
    }
    if tri.iter().any(|q| q.d[2] <= 0.) {
        p.split(2, 0.).emit(&mut mesh[PAVING]);
    }
    // Trace the cap of each rock face and the colour breaks across the
    // same triangle, instead of painting square patches of hillside.
    if tri.iter().any(|q| q.d[3] < 0.) {
        p.split(3, 0.).emit(&mut mesh[BANK]);
    }
    if tri.iter().any(|q| q.d[4] < 0.) {
        p.split(4, 0.).emit(&mut mesh[GRASS]);
    }
    p.emit(&mut mesh[MEADOW]);
}

fn smooth(g: &Grid, out: &mut Layers) {
    let mut cache = vec![(usize::MAX, 0); (N + 1) * (N + 1)];
    for j in 0..N {
        for i in 0..N {
            let x = g.local[0] + i as f64;
            let z = g.local[1] + j as f64;
            if hub(x + 0.5, z + 0.5) {
                continue;
            }
            let k = i + j * (N + 1);
            let shape = [
                (i, j, k),
                (i, j + 1, k + N + 1),
                (i + 1, j, k + 1),
                (i + 1, j + 1, k + N + 2),
            ];
            let points = shape.map(|(i, j, _)| Point::at(g, i, j));
            let plain = points[0].cover();
            if points
                .iter()
                .all(|p| p.d[0] > 0.224 && p.d[1] > 0. && p.d[2] > 0. && p.cover() == plain)
            {
                let m = &mut out[plain];
                let [a, b, c, d] = std::array::from_fn(|index| {
                    let k = shape[index].2;
                    if cache[k].0 != plain {
                        cache[k] = (plain, points[index].push(m));
                    }
                    cache[k].1
                });
                m.indices.extend([a, b, c, c, b, d]);
            } else {
                let [a, b, c, d] = points;
                let dash = (x + z).rem_euclid(6.) < 3.;
                cut(out, [a, b, c], dash);
                cut(out, [c, b, d], dash);
            }
        }
    }
}

pub(super) fn quad(m: &mut Mesh, points: [P; 4], n: P) {
    let a = m.vertices.len() as u32;
    for [x, y, z] in points {
        m.vertices.push([x, y, z, n[0], n[1], n[2]]);
    }
    m.indices.extend([a, a + 1, a + 2, a, a + 2, a + 3]);
}

fn voxel_kind(g: Ground, x: i32, z: i32) -> usize {
    if g.road <= 0. {
        if (g.road + 3.5).abs() < 0.24 && (x + z).rem_euclid(12) < 6 {
            LINE
        } else {
            ROAD
        }
    } else if g.path <= 0. {
        TRAIL
    } else if g.pavement <= 0. {
        PAVING
    } else if g.road < 0.5 {
        EDGING
    } else if Point::layers(g, 1.)[4] < 0. {
        GRASS
    } else {
        MEADOW
    }
}

fn blocks(g: &Grid, m: &mut Layers) {
    let cell = |x: usize, z: usize| g.cell(x as i32, z as i32);
    for j in 0..CELLS {
        let z = j as f32 * 0.5;
        let mut i = 0;
        while i < CELLS {
            let x = i as f32 * 0.5;
            if hub(g.local[0] + x as f64, g.local[1] + z as f64) {
                i += 1;
                continue;
            }
            let (y, s) = cell(i, j);
            let kind = voxel_kind(s, i as i32, j as i32);
            let mut end = i + 1;
            while end < CELLS && !hub(g.local[0] + end as f64 * 0.5, g.local[1] + z as f64) {
                let (h, next) = cell(end, j);
                if h != y || voxel_kind(next, end as i32, j as i32) != kind {
                    break;
                }
                end += 1;
            }
            let e = end as f32 * 0.5;
            quad(
                &mut m[kind],
                [[x, y, z], [x, y, z + 0.5], [e, y, z + 0.5], [e, y, z]],
                [0., 1., 0.],
            );
            for k in i..end {
                let x = k as f32 * 0.5;
                for (u, v) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let low = g.cell(k as i32 + u, j as i32 + v).0;
                    if low >= y {
                        continue;
                    }
                    let (u, v) = (u as f32, v as f32);
                    let cx = x + 0.25 + 0.25 * u;
                    let cz = z + 0.25 + 0.25 * v;
                    let a = |s: f32, h| [cx + s * v * 0.25, h, cz - s * u * 0.25];
                    quad(
                        &mut m[BANK],
                        [a(-1., low), a(1., low), a(1., y), a(-1., y)],
                        [u, 0., v],
                    );
                }
            }
            i = end;
        }
    }
}

fn abutment(g: &Grid, m: &mut Mesh) {
    // Close the vertical river bank and the joins against the retained
    // tessellation. Continue the narrow sill under both adjacent surfaces.
    for (a, d) in [
        ([-44., -36.], [52., -36.]),
        ([52., -36.], [52., 52.]),
        ([52., 52.], [-44., 52.]),
        ([-44., 52.], [-44., -36.]),
    ] {
        let dx: f64 = d[0] - a[0];
        let dz: f64 = d[1] - a[1];
        let span = dx.abs() + dz.abs();
        for n in 0..span as usize {
            let x = a[0] + dx * n as f64 / span;
            let z = a[1] + dz * n as f64 / span;
            let u = dx / span;
            let v = dz / span;
            let mx = x + 0.5 * (u + v);
            let mz = z + 0.5 * (v - u);
            if !(0. ..TILE).contains(&(mx - g.local[0]))
                || !(0. ..TILE).contains(&(mz - g.local[1]))
            {
                continue;
            }
            let normal = [v as f32, 0., -u as f32];
            if g.blocks {
                // Two half-metre cells per interval. Both ends of a
                // vertical step have the same height and grid alignment.
                for t in [0.25, 0.75] {
                    let cx = x + t * u;
                    let cz = z + t * v;
                    let top = g
                        .surface(cx + v * 0.25, cz - u * 0.25)
                        .max(g.surface(cx - v * 0.25, cz + u * 0.25));
                    let p = |s: f64, h| {
                        [
                            (cx + u * s - g.local[0]) as f32,
                            h,
                            (cz + v * s - g.local[1]) as f32,
                        ]
                    };
                    quad(
                        m,
                        [
                            p(-0.25, top - 1.),
                            p(-0.25, top),
                            p(0.25, top),
                            p(0.25, top - 1.),
                        ],
                        normal,
                    );
                }
            } else {
                let post = |x: f64, z: f64, offset: f32| {
                    [
                        (x - g.local[0]) as f32,
                        g.surface(x, z) + offset,
                        (z - g.local[1]) as f32,
                    ]
                };
                // At the paved east exit both decks share their vertices.
                // Keep the retaining wall completely below the tyres.
                let lip = if x == 52. && z.abs() <= 4. { 0. } else { 0.023 };
                quad(
                    m,
                    [
                        post(x, z, -1.),
                        post(x, z, lip),
                        post(x + u, z + v, lip),
                        post(x + u, z + v, -1.),
                    ],
                    normal,
                );
            }
        }
    }
}

pub(super) fn build(g: &Grid, inks: &Palette) -> BTreeMap<usize, Mesh> {
    let mut layers: Layers = std::array::from_fn(|_| Mesh::default());
    if g.blocks {
        blocks(g, &mut layers);
    } else {
        smooth(g, &mut layers);
    }
    abutment(g, &mut layers[BANK]);
    layers
        .into_iter()
        .chain(super::flora::scatter(g))
        .enumerate()
        .filter(|(k, m)| *k < inks.len() && !m.indices.is_empty())
        .collect()
}
