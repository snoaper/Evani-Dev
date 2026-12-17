//! Ornament is modelled in the same space as the walkable ledges. The rider
//! is built in her sagittal plane, then turned into the engine's +Z frame.
use super::{MeshInstance, Parts, Point, R, between, style};
use evani_render::{
    math::normalize,
    mesh::{MAX_CUSTOM_MESHES, Mesh, MeshLibrary},
};
use evani_world_engram::contour::{lathe, rounded_box, sweep};
use std::{
    collections::BTreeMap,
    f32::consts::{FRAC_PI_2, PI, TAU},
};

mod isles;
mod traveller;

const LIT: u32 = 1 << 24; // sunlight on small glints and distant cloud tops
const INK: u32 = 0x291733;
const PEARL: u32 = 0xfffaff;
const GOLD: u32 = 0xffbf4f;
const LIGHT: u32 = LIT | 0xffecab;
const AMBER: u32 = 0x955025;
const VIOLET: u32 = 0x7240ad;
const LILAC: u32 = 0xc58cfb;

pub(super) fn actor(o: &mut Parts, lib: &mut MeshLibrary, jump: f32) -> bool {
    let mut group = Carving::default();
    traveller::pose(&mut group, jump.clamp(0., 1.));
    let first = o.len();
    let ok = group.install(o, lib);
    style::transform(&mut o[first..], [0.; 3], -FRAC_PI_2, 1.);
    ok
}
pub(super) fn crossing(
    o: &mut Parts,
    lib: &mut MeshLibrary,
    seed: u32,
    contacts: &mut Vec<evani_world_engram::style::Contact>,
) -> bool {
    let mut group = Carving::default();
    isles::garden(&mut group, seed, contacts);
    group.install(o, lib)
}

fn add(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] + b[i])
}
fn sub(a: Point, b: Point) -> Point {
    std::array::from_fn(|i| a[i] - b[i])
}
fn mul(a: Point, t: f32) -> Point {
    a.map(|x| x * t)
}
fn cross([a, b, c]: Point, [x, y, z]: Point) -> Point {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}
fn station(p: Point, r: f32, d: f32) -> [f32; 5] {
    [p[0], p[1], p[2], r, d]
}

/// Keep contiguous submeshes for each enamel or textile shade, retaining the
/// local normals (including faceted cut stone) and all the fine inlaid work.
#[derive(Default)]
struct Carving(BTreeMap<u32, Mesh>);
impl Carving {
    fn install(self, o: &mut Parts, lib: &mut MeshLibrary) -> bool {
        if lib.live_count() + self.0.len() > MAX_CUSTOM_MESHES {
            return false;
        }
        for (shade, mesh) in self.0 {
            let glint = shade & LIT != 0;
            let role = match shade {
                _ if glint => R::Mist,
                GOLD | AMBER => R::Trim,
                0xffbb95 | 0xffdfbf => R::Skin,
                0xfff1de => R::Wall,
                0x938abb => R::Rock,
                0x7d9c35 | 0xc6db4c => R::Leaf,
                0x493151 => R::Wood,
                _ => R::Cloth,
            };
            // Preserve the artist's tint while selecting the matching finish.
            let palette = super::day().palette;
            let source = style::linear(shade & 0xffffff);
            let tint = style::linear(palette[role as usize]);
            let [r, g, b] = std::array::from_fn(|i| {
                source[i] * if glint { 1.05 } else { 1.7 } / tint[i].max(0.001)
            });
            if let Some(id) = lib.add(mesh) {
                o.push(MeshInstance {
                    material: role as u32,
                    color: [r, g, b, 1.],
                    ..MeshInstance::new(id, [0.; 3])
                });
            }
        }
        true
    }
    fn put(&mut self, shade: u32, mesh: Mesh, at: Point, size: Point) {
        let dst = self.0.entry(shade).or_default();
        let base = dst.vertices.len() as u32;
        dst.vertices
            .extend(mesh.vertices.into_iter().map(|[x, y, z, i, j, k]| {
                let [nx, ny, nz] = normalize([i / size[0], j / size[1], k / size[2]]);
                [
                    x * size[0] + at[0],
                    y * size[1] + at[1],
                    z * size[2] + at[2],
                    nx,
                    ny,
                    nz,
                ]
            }));
        dst.indices
            .extend(mesh.indices.into_iter().map(|i| i + base));
    }
    fn ball(&mut self, c: u32, at: Point, radii: Point) {
        self.put(c, evani_render::mesh::sphere(22, 14), at, mul(radii, 2.));
    }
    fn bead(&mut self, c: u32, path: &[(Point, f32)]) {
        self.put(c, sweep(path, 12), [0.; 3], [1.; 3]);
    }

    /// Interpolate separately designed plan and elevation profiles. The
    /// short axis follows the bend, allowing a swept lock to curl to a tip.
    fn form(&mut self, c: u32, nodes: &[[f32; 5]]) {
        let mut rows = Vec::new();
        for i in 0..nodes.len() - 1 {
            let a = nodes[i.saturating_sub(1)];
            let b = nodes[i];
            let d = nodes[i + 1];
            let e = nodes[(i + 2).min(nodes.len() - 1)];
            for j in 0..5 {
                let t = j as f32 / 5.;
                rows.push(std::array::from_fn::<_, 5, _>(|k| {
                    let m = (d[k] - a[k]) * 0.5;
                    let n = (e[k] - b[k]) * 0.5;
                    let q = b[k]
                        + (d[k] - b[k]) * t * t * (3. - 2. * t)
                        + t * (1. - t) * (m * (1. - t) - n * t);
                    if k >= 3 {
                        q.clamp(b[k].min(d[k]), b[k].max(d[k]))
                    } else {
                        q
                    }
                }));
            }
        }
        rows.push(nodes[nodes.len() - 1]);
        let dst = self.0.entry(c).or_default();
        let base = dst.vertices.len() as u32;
        let pos = |i: usize| [rows[i][0], rows[i][1], rows[i][2]];
        const N: usize = 24;
        let last = rows.len() - 1;
        let mut surface = Vec::new();
        for (i, p) in rows.iter().enumerate() {
            let axis = normalize(sub(pos((i + 1).min(last)), pos(i.saturating_sub(1))));
            let side = normalize([-axis[1], axis[0], 0.]);
            let depth = cross(axis, side);
            for j in 0..N {
                let (s, t) = (TAU * j as f32 / N as f32).sin_cos();
                surface.push(add(pos(i), add(mul(side, p[3] * t), mul(depth, p[4] * s))));
            }
        }
        for i in 0..=last {
            for j in 0..N {
                let k = i * N + j;
                let next = i * N + (j + 1) % N;
                let around = sub(surface[next], surface[i * N + (j + N - 1) % N]);
                let along = sub(
                    surface[(i + 1).min(last) * N + j],
                    surface[i.saturating_sub(1) * N + j],
                );
                let [x, y, z] = surface[k];
                let [u, v, w] = normalize(cross(around, along));
                dst.vertices.push([x, y, z, u, v, w]);
                if i < last {
                    let a = base + k as u32;
                    let b = base + next as u32;
                    let n = N as u32;
                    dst.indices.extend([a, b, a + n, b, b + n, a + n]);
                }
            }
        }
        for j in 1..N as u32 - 1 {
            let top = base + (last * N) as u32;
            dst.indices
                .extend([base, base + j + 1, base + j, top, top + j, top + j + 1]);
        }
    }
}
