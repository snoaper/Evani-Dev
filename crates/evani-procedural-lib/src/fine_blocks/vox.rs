//! Fine blocks: every object is a grid of small cubes (voxels, [`VOX`] metres
//! a side, one art pixel wide in the game camera) filled from shapes defined
//! in code (signed distance functions), each cube carrying its material, a
//! shading bias from its surface pattern and the smooth normal of the shape
//! it came from (so round things shade in clean bands, not stair steps).
//!
//! Frame (written at the top of every object file too): metres, y up, the
//! ground at y = 0, the object's front facing +Z (toward the game camera),
//! x to the right.

use crate::pal::{Mat, EMPTY};

/// Edge of one voxel, metres (1 / [`crate::render::SCALE`]: one art pixel).
pub const VOX: f32 = 0.05;

pub type V3 = [f32; 3];

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: V3, s: f32) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn len(a: V3) -> f32 {
    dot(a, a).sqrt()
}
pub fn norm(a: V3) -> V3 {
    let l = len(a);
    if l < 1e-6 {
        [0.0, 1.0, 0.0]
    } else {
        mul(a, 1.0 / l)
    }
}

/// A small integer hash, for per-block and per-plank variation (deterministic).
pub fn hash(x: i32, y: i32, z: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ (z as u32).wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^ (h >> 15)
}

/// A hash in 0..1.
pub fn rnd(x: i32, y: i32, z: i32) -> f32 {
    (hash(x, y, z) & 0xffff) as f32 / 65535.0
}

/// One voxel: material, shading bias (-3..=3, from the surface pattern) and
/// the smooth surface normal (x127).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cell {
    pub mat: Mat,
    pub bias: i8,
    pub n: [i8; 3],
}

/// A local frame: an origin and three unit axes (for rotated parts).
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub o: V3,
    pub ax: [V3; 3],
}

impl Frame {
    pub fn at(o: V3) -> Self {
        Self { o, ax: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] }
    }
    /// Turned `a` radians about the vertical axis (y).
    pub fn rot_y(o: V3, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self { o, ax: [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]] }
    }
    /// Turned `a` radians about the front axis (z): in the front plane.
    pub fn rot_z(o: V3, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self { o, ax: [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]] }
    }
    /// Turned `a` radians about the side axis (x): tipping forward or back.
    pub fn rot_x(o: V3, a: f32) -> Self {
        let (s, c) = a.sin_cos();
        Self { o, ax: [[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]] }
    }
    pub fn local(&self, p: V3) -> V3 {
        let d = sub(p, self.o);
        [dot(d, self.ax[0]), dot(d, self.ax[1]), dot(d, self.ax[2])]
    }
    pub fn world(&self, l: V3) -> V3 {
        add(self.o, add(add(mul(self.ax[0], l[0]), mul(self.ax[1], l[1])), mul(self.ax[2], l[2])))
    }
}

/// A shape: its signed distance (negative inside) and a box that holds it.
pub trait Shape {
    fn sdf(&self, p: V3) -> f32;
    fn bounds(&self) -> (V3, V3);
}

fn fbounds(f: &Frame, h: V3) -> (V3, V3) {
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for i in 0..8 {
        let l = [if i & 1 == 0 { -h[0] } else { h[0] }, if i & 2 == 0 { -h[1] } else { h[1] }, if i & 4 == 0 { -h[2] } else { h[2] }];
        let w = f.world(l);
        for k in 0..3 {
            lo[k] = lo[k].min(w[k]);
            hi[k] = hi[k].max(w[k]);
        }
    }
    (lo, hi)
}

/// A box (optionally rounded, `r`) of half-size `h` in frame `f` (centred on its origin).
pub struct Cube {
    pub f: Frame,
    pub h: V3,
    pub r: f32,
}

impl Cube {
    /// An axis-aligned box from its low and high corners.
    pub fn span(lo: V3, hi: V3) -> Self {
        Self { f: Frame::at(mul(add(lo, hi), 0.5)), h: mul(sub(hi, lo), 0.5), r: 0.0 }
    }
    pub fn round(mut self, r: f32) -> Self {
        self.r = r;
        self
    }
    pub fn turned(c: V3, h: V3, f: Frame) -> Self {
        Self { f: Frame { o: c, ax: f.ax }, h, r: 0.0 }
    }
}

impl Shape for Cube {
    fn sdf(&self, p: V3) -> f32 {
        let l = self.f.local(p);
        let q = [l[0].abs() - self.h[0] + self.r, l[1].abs() - self.h[1] + self.r, l[2].abs() - self.h[2] + self.r];
        let o = len([q[0].max(0.0), q[1].max(0.0), q[2].max(0.0)]);
        o + q[0].max(q[1]).max(q[2]).min(0.0) - self.r
    }
    fn bounds(&self) -> (V3, V3) {
        fbounds(&self.f, self.h)
    }
}

/// A cylinder along the local y axis of `f`, from y0 to y1, radius `r`.
pub struct Cyl {
    pub f: Frame,
    pub r: f32,
    pub y0: f32,
    pub y1: f32,
}

impl Cyl {
    /// Upright, base centre `c`, radius `r`, height `h`.
    pub fn up(c: V3, r: f32, h: f32) -> Self {
        Self { f: Frame::at(c), r, y0: 0.0, y1: h }
    }
    /// Lying along x, centred on `c`, length `l`.
    pub fn along_x(c: V3, r: f32, l: f32) -> Self {
        Self { f: Frame::rot_z(c, -std::f32::consts::FRAC_PI_2), r, y0: -l / 2.0, y1: l / 2.0 }
    }
    /// Lying along z, centred on `c`, length `l`.
    pub fn along_z(c: V3, r: f32, l: f32) -> Self {
        Self { f: Frame::rot_x(c, std::f32::consts::FRAC_PI_2), r, y0: -l / 2.0, y1: l / 2.0 }
    }
}

impl Shape for Cyl {
    fn sdf(&self, p: V3) -> f32 {
        let l = self.f.local(p);
        let d_r = (l[0] * l[0] + l[2] * l[2]).sqrt() - self.r;
        let mid = (self.y0 + self.y1) * 0.5;
        let d_y = (l[1] - mid).abs() - (self.y1 - self.y0) * 0.5;
        let o = len([d_r.max(0.0), d_y.max(0.0), 0.0]);
        o + d_r.max(d_y).min(0.0)
    }
    fn bounds(&self) -> (V3, V3) {
        let mid = (self.y0 + self.y1) * 0.5;
        let f = Frame { o: self.f.world([0.0, mid, 0.0]), ax: self.f.ax };
        fbounds(&f, [self.r, (self.y1 - self.y0) * 0.5, self.r])
    }
}

/// A surface of revolution about the local y axis of `f`: `prof` is
/// (height, radius) pairs from the bottom up, joined by straight lines.
/// Cones, domes, barrels, pots and roofs.
pub struct Lathe {
    pub f: Frame,
    pub prof: Vec<(f32, f32)>,
}

impl Lathe {
    pub fn up(c: V3, prof: &[(f32, f32)]) -> Self {
        Self { f: Frame::at(c), prof: prof.to_vec() }
    }
    fn radius_at(&self, y: f32) -> Option<f32> {
        let p = &self.prof;
        if p.is_empty() || y < p[0].0 || y > p[p.len() - 1].0 {
            return None;
        }
        for w in p.windows(2) {
            let (y0, r0) = w[0];
            let (y1, r1) = w[1];
            if y >= y0 && y <= y1 {
                let t = if (y1 - y0).abs() < 1e-6 { 0.0 } else { (y - y0) / (y1 - y0) };
                return Some(r0 + (r1 - r0) * t);
            }
        }
        None
    }
}

impl Shape for Lathe {
    fn sdf(&self, p: V3) -> f32 {
        let l = self.f.local(p);
        let d = (l[0] * l[0] + l[2] * l[2]).sqrt();
        let y0 = self.prof[0].0;
        let y1 = self.prof[self.prof.len() - 1].0;
        match self.radius_at(l[1]) {
            Some(r) => {
                // Distance to the side, steep sides scaled by the slope, and to the caps.
                let side = d - r;
                let caps = (y0 - l[1]).max(l[1] - y1);
                side.max(caps) * 0.9
            }
            None => (y0 - l[1]).max(l[1] - y1).max(0.0) + 0.001,
        }
    }
    fn bounds(&self) -> (V3, V3) {
        let rmax = self.prof.iter().fold(0.0f32, |a, b| a.max(b.1));
        let y0 = self.prof[0].0;
        let y1 = self.prof[self.prof.len() - 1].0;
        let f = Frame { o: self.f.world([0.0, (y0 + y1) * 0.5, 0.0]), ax: self.f.ax };
        fbounds(&f, [rmax, (y1 - y0) * 0.5, rmax])
    }
}

/// An ellipsoid (a sphere when all radii match), centre `c`, radii `r` in frame `f`'s axes.
pub struct Blob {
    pub f: Frame,
    pub r: V3,
}

impl Blob {
    pub fn at(c: V3, r: V3) -> Self {
        Self { f: Frame::at(c), r }
    }
    pub fn ball(c: V3, r: f32) -> Self {
        Self::at(c, [r, r, r])
    }
}

impl Shape for Blob {
    fn sdf(&self, p: V3) -> f32 {
        let l = self.f.local(p);
        let q = [l[0] / self.r[0], l[1] / self.r[1], l[2] / self.r[2]];
        let k = len(q);
        let rm = self.r[0].min(self.r[1]).min(self.r[2]);
        (k - 1.0) * rm
    }
    fn bounds(&self) -> (V3, V3) {
        fbounds(&self.f, self.r)
    }
}

/// A rod with round ends from `a` to `b`, radius `r` (ropes, rails, braces, oars).
pub struct Rod {
    pub a: V3,
    pub b: V3,
    pub r: f32,
}

impl Shape for Rod {
    fn sdf(&self, p: V3) -> f32 {
        let pa = sub(p, self.a);
        let ba = sub(self.b, self.a);
        let h = (dot(pa, ba) / dot(ba, ba).max(1e-9)).clamp(0.0, 1.0);
        len(sub(pa, mul(ba, h))) - self.r
    }
    fn bounds(&self) -> (V3, V3) {
        let lo = [self.a[0].min(self.b[0]) - self.r, self.a[1].min(self.b[1]) - self.r, self.a[2].min(self.b[2]) - self.r];
        let hi = [self.a[0].max(self.b[0]) + self.r, self.a[1].max(self.b[1]) + self.r, self.a[2].max(self.b[2]) + self.r];
        (lo, hi)
    }
}

/// A ring (torus) in the local xz plane of `f`: major radius `rr`, tube radius `r`.
pub struct Ring {
    pub f: Frame,
    pub rr: f32,
    pub r: f32,
}

impl Shape for Ring {
    fn sdf(&self, p: V3) -> f32 {
        let l = self.f.local(p);
        let q = (l[0] * l[0] + l[2] * l[2]).sqrt() - self.rr;
        (q * q + l[1] * l[1]).sqrt() - self.r
    }
    fn bounds(&self) -> (V3, V3) {
        fbounds(&self.f, [self.rr + self.r, self.r, self.rr + self.r])
    }
}

/// Any shape clipped to a box (`lo`..`hi`, world): arches, halves, broken tops.
pub struct Clip<S: Shape> {
    pub s: S,
    pub lo: V3,
    pub hi: V3,
}

impl<S: Shape> Shape for Clip<S> {
    fn sdf(&self, p: V3) -> f32 {
        let c = Cube::span(self.lo, self.hi).sdf(p);
        self.s.sdf(p).max(c)
    }
    fn bounds(&self) -> (V3, V3) {
        let (a, b) = self.s.bounds();
        ([a[0].max(self.lo[0]), a[1].max(self.lo[1]), a[2].max(self.lo[2])], [b[0].min(self.hi[0]), b[1].min(self.hi[1]), b[2].min(self.hi[2])])
    }
}

/// How a shape's voxels are coloured: material and shading bias from the
/// world position and the surface normal.
pub type Paint<'a> = &'a dyn Fn(V3, V3) -> (Mat, i8);

/// A part-built object: the voxel grid plus the part being built (for the
/// parts catalogue: build with `only` set to draw one part alone).
pub struct Model {
    pub lo: V3,
    pub n: [usize; 3],
    pub cells: Vec<Cell>,
    pub part: &'static str,
    pub only: Option<&'static str>,
    pub parts: Vec<&'static str>,
    /// Uniform build scale: shapes are given at sheet size and drawn this
    /// many times larger (the griffin's landmark size). 1 = as given.
    pub scale: f32,
}

impl Model {
    /// An empty grid covering `lo`..`hi` (metres).
    pub fn new(lo: V3, hi: V3) -> Self {
        let n = [
            ((hi[0] - lo[0]) / VOX).ceil().max(1.0) as usize,
            ((hi[1] - lo[1]) / VOX).ceil().max(1.0) as usize,
            ((hi[2] - lo[2]) / VOX).ceil().max(1.0) as usize,
        ];
        Self { lo, n, cells: vec![Cell::default(); n[0] * n[1] * n[2]], part: "", only: None, parts: Vec::new(), scale: 1.0 }
    }

    pub fn hi(&self) -> V3 {
        [self.lo[0] + self.n[0] as f32 * VOX, self.lo[1] + self.n[1] as f32 * VOX, self.lo[2] + self.n[2] as f32 * VOX]
    }

    /// Start the part with plan code `code` (A01 ...).
    pub fn part(&mut self, code: &'static str) {
        self.part = code;
        if !self.parts.contains(&code) {
            self.parts.push(code);
        }
    }

    fn active(&self) -> bool {
        self.only.is_none_or(|o| o == self.part)
    }

    pub fn idx(&self, i: usize, j: usize, k: usize) -> usize {
        (k * self.n[1] + j) * self.n[0] + i
    }

    pub fn get(&self, i: i32, j: i32, k: i32) -> Option<&Cell> {
        if i < 0 || j < 0 || k < 0 || i as usize >= self.n[0] || j as usize >= self.n[1] || k as usize >= self.n[2] {
            return None;
        }
        Some(&self.cells[self.idx(i as usize, j as usize, k as usize)])
    }

    pub fn filled(&self, i: i32, j: i32, k: i32) -> bool {
        self.get(i, j, k).is_some_and(|c| c.mat != EMPTY)
    }

    /// Voxel centre in metres.
    pub fn centre(&self, i: usize, j: usize, k: usize) -> V3 {
        [self.lo[0] + (i as f32 + 0.5) * VOX, self.lo[1] + (j as f32 + 0.5) * VOX, self.lo[2] + (k as f32 + 0.5) * VOX]
    }

    fn range(&self, b: (V3, V3)) -> [(usize, usize); 3] {
        let b = (mul(b.0, self.scale), mul(b.1, self.scale));
        std::array::from_fn(|a| {
            let lo = ((b.0[a] - self.lo[a]) / VOX - 1.0).floor().max(0.0) as usize;
            let hi = (((b.1[a] - self.lo[a]) / VOX + 1.0).ceil().max(0.0) as usize).min(self.n[a]);
            (lo.min(self.n[a]), hi)
        })
    }

    /// Fill a shape with a paint.
    pub fn fill(&mut self, s: &dyn Shape, paint: Paint) {
        if !self.active() {
            return;
        }
        let r = self.range(s.bounds());
        let e = VOX * 0.5 / self.scale;
        for k in r[2].0..r[2].1 {
            for j in r[1].0..r[1].1 {
                for i in r[0].0..r[0].1 {
                    let p = mul(self.centre(i, j, k), 1.0 / self.scale);
                    if s.sdf(p) > 0.0 {
                        continue;
                    }
                    let g = [
                        s.sdf(add(p, [e, 0.0, 0.0])) - s.sdf(sub(p, [e, 0.0, 0.0])),
                        s.sdf(add(p, [0.0, e, 0.0])) - s.sdf(sub(p, [0.0, e, 0.0])),
                        s.sdf(add(p, [0.0, 0.0, e])) - s.sdf(sub(p, [0.0, 0.0, e])),
                    ];
                    let n = norm(g);
                    let (mat, bias) = paint(p, n);
                    if mat == EMPTY {
                        continue;
                    }
                    let id = self.idx(i, j, k);
                    self.cells[id] = Cell { mat, bias: bias.clamp(-3, 3), n: [(n[0] * 127.0) as i8, (n[1] * 127.0) as i8, (n[2] * 127.0) as i8] };
                }
            }
        }
    }

    /// Fill with one material.
    pub fn solid(&mut self, s: &dyn Shape, mat: Mat) {
        self.fill(s, &|_, _| (mat, 0));
    }

    /// Empty every voxel inside a shape (doors, windows, breaks). Cuts apply
    /// to every part, so a part drawn alone shows its own openings.
    pub fn cut(&mut self, s: &dyn Shape) {
        let r = self.range(s.bounds());
        for k in r[2].0..r[2].1 {
            for j in r[1].0..r[1].1 {
                for i in r[0].0..r[0].1 {
                    if s.sdf(mul(self.centre(i, j, k), 1.0 / self.scale)) <= 0.0 {
                        let id = self.idx(i, j, k);
                        self.cells[id] = Cell::default();
                    }
                }
            }
        }
    }

    /// Repaint voxels already filled inside a shape (cracks, scorch, moss).
    pub fn repaint(&mut self, s: &dyn Shape, paint: Paint) {
        let r = self.range(s.bounds());
        for k in r[2].0..r[2].1 {
            for j in r[1].0..r[1].1 {
                for i in r[0].0..r[0].1 {
                    let p = mul(self.centre(i, j, k), 1.0 / self.scale);
                    let id = self.idx(i, j, k);
                    if self.cells[id].mat != EMPTY && s.sdf(p) <= 0.0 {
                        let c = self.cells[id];
                        let n = [f32::from(c.n[0]) / 127.0, f32::from(c.n[1]) / 127.0, f32::from(c.n[2]) / 127.0];
                        let (m, b) = paint(p, n);
                        if m != EMPTY {
                            self.cells[id].mat = m;
                            self.cells[id].bias = b.clamp(-3, 3);
                        }
                    }
                }
            }
        }
    }

    /// How many voxels are filled.
    pub fn count(&self) -> usize {
        self.cells.iter().filter(|c| c.mat != EMPTY).count()
    }

    /// The box of the filled voxels (metres), if any.
    pub fn filled_bounds(&self) -> Option<(V3, V3)> {
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        let mut any = false;
        for k in 0..self.n[2] {
            for j in 0..self.n[1] {
                for i in 0..self.n[0] {
                    if self.cells[self.idx(i, j, k)].mat != EMPTY {
                        any = true;
                        let c = self.centre(i, j, k);
                        for a in 0..3 {
                            lo[a] = lo[a].min(c[a] - VOX / 2.0);
                            hi[a] = hi[a].max(c[a] + VOX / 2.0);
                        }
                    }
                }
            }
        }
        any.then_some((lo, hi))
    }

    /// Voxels that touch nothing (no face neighbour) and are off the ground:
    /// stray specks the geometry check rejects.
    pub fn floating_specks(&self) -> usize {
        let mut out = 0;
        for k in 0..self.n[2] as i32 {
            for j in 0..self.n[1] as i32 {
                for i in 0..self.n[0] as i32 {
                    if !self.filled(i, j, k) {
                        continue;
                    }
                    let on_ground = self.lo[1] + j as f32 * VOX <= 0.001;
                    let nb = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)]
                        .iter()
                        .any(|d| self.filled(i + d.0, j + d.1, k + d.2));
                    if !nb && !on_ground {
                        out += 1;
                    }
                }
            }
        }
        out
    }
}

// ---------- paints: surface patterns in the four light steps ----------

/// One material, no pattern.
pub fn plain(m: Mat) -> impl Fn(V3, V3) -> (Mat, i8) {
    move |_, _| (m, 0)
}

/// One material with a little per-voxel speckle (rough stone, soil, canvas).
pub fn speckle(m: Mat, amount: f32) -> impl Fn(V3, V3) -> (Mat, i8) {
    move |p, _| {
        let v = rnd((p[0] / VOX) as i32, (p[1] / VOX) as i32, (p[2] / VOX) as i32);
        (m, if v < amount * 0.5 { -1 } else if v > 1.0 - amount * 0.5 { 1 } else { 0 })
    }
}

/// Cut stone blocks in running bond: dark mortar joints, each block a little
/// lighter or darker, worn edges. `bw`, `bh` block width and height (m).
pub fn blocks(m: Mat, bw: f32, bh: f32) -> impl Fn(V3, V3) -> (Mat, i8) {
    move |p, n| {
        let row = (p[1] / bh).floor();
        let off = if (row as i32) & 1 == 0 { 0.0 } else { bw * 0.5 };
        // Along the face: x for front/back faces, z for side faces.
        let u = if n[0].abs() > n[2].abs() { p[2] } else { p[0] };
        let col = ((u + off) / bw).floor();
        let fu = (u + off) / bw - col;
        let fv = p[1] / bh - row;
        let top = n[1] > 0.7;
        let joint = if top {
            // Top faces (wall walks, steps): a grid in x and z.
            let a = (p[0] / bw).fract().abs();
            let b = (p[2] / bh).fract().abs();
            a < VOX / bw || b < VOX / bh
        } else {
            fu < VOX / bw * 1.01 || fv < VOX / bh * 1.01
        };
        if joint {
            return (m, -2);
        }
        let h = hash(col as i32, row as i32, (u.floor()) as i32 ^ 77);
        let b = match h % 7 {
            0 => -1,
            1 => 1,
            _ => 0,
        };
        // A light lip along the top of each block catches the sun.
        let lip = if !top && fv > 1.0 - VOX / bh * 1.2 { 1 } else { 0 };
        (m, b + lip)
    }
}

/// Planks: boards `w` wide along `axis` (0 x, 1 y, 2 z), dark gaps, grain streaks.
pub fn planks(m: Mat, w: f32, axis: usize) -> impl Fn(V3, V3) -> (Mat, i8) {
    move |p, _| {
        let c = p[axis];
        let board = (c / w).floor();
        let f = c / w - board;
        if f < VOX / w * 1.01 {
            return (m, -2);
        }
        let along = p[(axis + 1) % 3] + p[(axis + 2) % 3];
        let g = rnd(board as i32, (along / (VOX * 3.0)) as i32, 9);
        let base = match hash(board as i32, 3, 5) % 5 {
            0 => -1,
            1 => 1,
            _ => 0,
        };
        (m, base + if g > 0.86 { -1 } else { 0 })
    }
}

/// Clean round tiles for cone roofs: rows of slates, staggered.
pub fn slates(m: Mat, row_h: f32) -> impl Fn(V3, V3) -> (Mat, i8) {
    move |p, _| {
        let row = (p[1] / row_h).floor();
        let fv = p[1] / row_h - row;
        let ang = p[2].atan2(p[0]);
        let col = ((ang / 0.35) + if (row as i32) & 1 == 0 { 0.0 } else { 0.5 }).floor();
        if fv < 0.22 {
            return (m, -1);
        }
        (m, if hash(col as i32, row as i32, 1).is_multiple_of(5) { 1 } else { 0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pal::*;

    #[test]
    fn a_box_fills_its_volume() {
        let mut m = Model::new([-0.5, 0.0, -0.5], [0.5, 1.0, 0.5]);
        m.part("A01");
        m.solid(&Cube::span([-0.25, 0.0, -0.25], [0.25, 0.5, 0.25]), STONE);
        // 10 x 10 x 10 voxels.
        assert_eq!(m.count(), 1000);
        let b = m.filled_bounds().unwrap();
        assert!((b.1[1] - 0.5).abs() < 1e-4);
    }

    #[test]
    fn only_draws_the_asked_part() {
        let mut m = Model::new([-1.0, 0.0, -1.0], [1.0, 1.0, 1.0]);
        m.only = Some("B01");
        m.part("A01");
        m.solid(&Cube::span([-0.5, 0.0, -0.5], [0.0, 0.5, 0.0]), STONE);
        assert_eq!(m.count(), 0);
        m.part("B01");
        m.solid(&Cube::span([0.0, 0.0, 0.0], [0.5, 0.5, 0.5]), STONE);
        assert!(m.count() > 0);
    }

    #[test]
    fn normals_point_out_of_a_ball() {
        let mut m = Model::new([-1.0, 0.0, -1.0], [1.0, 2.0, 1.0]);
        m.part("A");
        m.solid(&Blob::ball([0.0, 1.0, 0.0], 0.6), STONE);
        for k in 0..m.n[2] {
            for j in 0..m.n[1] {
                for i in 0..m.n[0] {
                    let c = m.cells[m.idx(i, j, k)];
                    if c.mat == EMPTY {
                        continue;
                    }
                    let p = sub(m.centre(i, j, k), [0.0, 1.0, 0.0]);
                    if len(p) > 0.45 {
                        let n = [f32::from(c.n[0]), f32::from(c.n[1]), f32::from(c.n[2])];
                        assert!(dot(n, p) > 0.0);
                    }
                }
            }
        }
    }
}
