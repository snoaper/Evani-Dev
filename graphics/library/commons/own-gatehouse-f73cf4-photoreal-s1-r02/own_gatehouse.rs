// evani-block mod: feature = "own-gatehouse-f73cf4"
// evani-block material: own-gatehouse-f73cf4 24400
// evani-block seed: own_gatehouse::SEED
// evani-block heap: own_gatehouse::parts(seed, 1.0)

//! The gatehouse (`own-gatehouse-f73cf4`, Evani.commons column 244,
//! photoreal, 2026-12-10): a small honey limestone gatehouse. A pointed
//! archway opens in each gable under a steep slate roof. The front half of
//! the way through is a vaulted passage; the back half is an open bay with
//! a second, smaller arch in the left wall, so daylight falls across the
//! far end of the passage. The front gable carries a slim raked coping and
//! a small apex stone, a squat red brick stack stands on the ridge at the
//! back, the long walls have slit windows in dressed surrounds, and the
//! ground is paved with setts.
//!
//! Everything is real geometry in the catalogue's stone recipe. Every
//! walling stone is hewn: its edges are pitched to the joint line, its
//! corners broken back, and its face stands rough within them, cut in flat
//! facets with chips and hollows a finger or two deep. The walling is
//! coursed rubble: two thin courses to each quoin, with a tall stone
//! through both now and then. Quoins, jambs and window surrounds are built
//! into the courses, not laid over them. Every voussoir, slate, brick and
//! sett is a piece of its own. Stones are sorted into a few close tones
//! (each its own part): honey for the most part, grey and brown under the
//! eaves and the coping, damp and grey at the walls' feet, and darker the
//! further a stone lies from daylight inside.
//!
//! The front gable faces +z; the building stands on y = 0 round the origin.

use evani_procedural::Part;
use evani_procedural::build as b;
use evani_procedural::geo::{self, Mesh, MeshBuilder};
use evani_procedural::shapes as sh;
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use std::f32::consts::PI;

/// The default seed: what studio and Evani.commons captures build.
pub const SEED: u32 = 244;
/// Width (x), length (z) and the eaves' height (m).
pub const W: f32 = 4.6;
pub const L: f32 = 6.7;
pub const EAVE: f32 = 3.55;
/// The roof's pitch (degrees).
const PITCH: f32 = 52.0;
/// The walls' thickness.
const T: f32 = 0.5;
/// The gateway: span, springing height and the ring's width (its arcs are
/// struck from the opposite springing points: an equilateral arch).
const SPAN: f32 = 2.1;
const SPRING: f32 = 1.3;
const RING: f32 = 0.32;
/// The chamfer of an arch's inner order.
const CHAM: f32 = 0.07;
/// Half the passage's width behind the gateway.
const PASS: f32 = SPAN * 0.5 + 0.1;
/// Where the vaulted passage ends and the open bay begins (z), and the
/// bay's ceiling.
const BAY_Z: f32 = 0.35;
const CEIL: f32 = 3.3;
/// The side arch in the bay's left wall: its middle (z), span, springing
/// and ring.
const SIDE_Z: f32 = -1.935;
const SIDE_SPAN: f32 = 1.73;
const SIDE_SPRING: f32 = 1.0;
const SIDE_RING: f32 = 0.22;
/// The joints' width and the mortar's depth behind the walls' face.
const JOINT: f32 = 0.005;
const BED: f32 = -0.013;
/// The eaves' overhang, and the slates' past the back gable.
const OV: f32 = 0.11;
const VERGE: f32 = 0.3;
/// The front coping: its depth over the wall, its face up the rake and how
/// far it stands above the slates.
const COPE: f32 = 0.33;
const COPE_W: f32 = 0.2;
const COPE_UP: f32 = 0.06;
/// Half a slit window's width.
const SLIT: f32 = 0.085;

type P2 = [f32; 2];

fn ridge() -> f32 {
    EAVE + W * 0.5 * PITCH.to_radians().tan()
}

/// A flat frame: a point `u` along `t`, `v` along `up`, `d` out along `n`
/// (`t` x `up` = `n`, so a polygon counter-clockwise in (u, v) faces out).
#[derive(Clone, Copy)]
struct Frame {
    o: [f32; 3],
    t: [f32; 3],
    up: [f32; 3],
    n: [f32; 3],
}

impl Frame {
    fn wall(o: [f32; 3], t: [f32; 3], n: [f32; 3]) -> Self {
        Self { o, t, up: [0.0, 1.0, 0.0], n }
    }

    fn at(&self, u: f32, v: f32, d: f32) -> [f32; 3] {
        std::array::from_fn(|k| self.o[k] + self.t[k] * u + self.up[k] * v + self.n[k] * d)
    }

    fn on(&self, q: P2, d: f32) -> [f32; 3] {
        self.at(q[0], q[1], d)
    }
}

fn area(p: &[P2]) -> f32 {
    let mut a = 0.0;
    for i in 0..p.len() {
        let (q, r) = (p[i], p[(i + 1) % p.len()]);
        a += q[0] * r[1] - r[0] * q[1];
    }
    a * 0.5
}

fn mid(p: &[P2]) -> P2 {
    let k = 1.0 / p.len().max(1) as f32;
    p.iter().fold([0.0, 0.0], |m, q| [m[0] + q[0] * k, m[1] + q[1] * k])
}

/// `p` without repeated points.
fn tidy(p: &[P2]) -> Vec<P2> {
    let near = |a: &P2, c: &P2| (a[0] - c[0]).abs() + (a[1] - c[1]).abs() < 2e-4;
    let mut out: Vec<P2> = Vec::with_capacity(p.len());
    for q in p {
        if out.last().is_none_or(|l| !near(l, q)) {
            out.push(*q);
        }
    }
    while out.len() > 1 && near(&out[0], &out[out.len() - 1]) {
        out.pop();
    }
    out
}

fn left(a: P2, c: P2) -> P2 {
    let (x, y) = (c[0] - a[0], c[1] - a[1]);
    let l = (x * x + y * y).sqrt().max(1e-9);
    [-y / l, x / l]
}

/// `p` (counter-clockwise) with every edge moved `d` inwards.
fn inset(p: &[P2], d: f32) -> Vec<P2> {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, c, e) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
            let (n0, n1) = (left(a, c), left(c, e));
            let k = (1.0 + n0[0] * n1[0] + n0[1] * n1[1]).max(0.3);
            [c[0] + d * (n0[0] + n1[0]) / k, c[1] + d * (n0[1] + n1[1]) / k]
        })
        .collect()
}

/// `p` with every edge moved `d` inwards where that leaves a sound outline
/// (no edge turned round, a fair share of the area left); a sliver is drawn
/// in towards its middle instead.
fn bedded(p: &[P2], d: f32) -> Vec<P2> {
    let p = tidy(p);
    if p.len() < 3 {
        return Vec::new();
    }
    let q = inset(&p, d);
    let n = p.len();
    let sound = (0..n).all(|i| {
        let j = (i + 1) % n;
        (p[j][0] - p[i][0]) * (q[j][0] - q[i][0]) + (p[j][1] - p[i][1]) * (q[j][1] - q[i][1]) > 0.0
    });
    if sound && area(&q) > 0.25 * area(&p) {
        return q;
    }
    let m = mid(&p);
    let k = (2.0 * d / area(&p).max(1e-6).sqrt()).min(0.45);
    p.iter().map(|v| [v[0] + (m[0] - v[0]) * k, v[1] + (m[1] - v[1]) * k]).collect()
}

/// The part of `p` on the left of the line from `a` to `c`.
fn clip(p: &[P2], a: P2, c: P2) -> Vec<P2> {
    let side = |q: P2| (c[0] - a[0]) * (q[1] - a[1]) - (c[1] - a[1]) * (q[0] - a[0]);
    let mut out = Vec::new();
    for i in 0..p.len() {
        let (q, e) = (p[i], p[(i + 1) % p.len()]);
        let (sq, se) = (side(q), side(e));
        if sq >= 0.0 {
            out.push(q);
        }
        if (sq >= 0.0) != (se >= 0.0) {
            let k = sq / (sq - se);
            out.push([q[0] + (e[0] - q[0]) * k, q[1] + (e[1] - q[1]) * k]);
        }
    }
    out
}

/// `p` mirrored about u = `c` (still counter-clockwise).
fn flip(p: &[P2], c: f32) -> Vec<P2> {
    p.iter().rev().map(|q| [2.0 * c - q[0], q[1]]).collect()
}

fn rect(u: [f32; 2], v: [f32; 2]) -> Vec<P2> {
    vec![[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]]
}

fn sub(a: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    [a[0] - c[0], a[1] - c[1], a[2] - c[2]]
}

fn cross(a: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    [a[1] * c[2] - a[2] * c[1], a[2] * c[0] - a[0] * c[2], a[0] * c[1] - a[1] * c[0]]
}

fn dot(a: [f32; 3], c: [f32; 3]) -> f32 {
    a[0] * c[0] + a[1] * c[1] + a[2] * c[2]
}

/// A flat four-cornered face, wound to look towards `want` (nothing where
/// its corners fall together).
fn face(out: &mut Mesh, p: [[f32; 3]; 4], want: [f32; 3]) {
    let n = cross(sub(p[2], p[0]), sub(p[3], p[1]));
    if dot(n, n) < 1e-16 {
        return;
    }
    let flipped = dot(n, want) < 0.0;
    let n = geo::normalize(if flipped { [-n[0], -n[1], -n[2]] } else { n });
    let mut m = MeshBuilder::new();
    let i: [u32; 4] = std::array::from_fn(|k| m.vertex(p[k], n));
    if flipped {
        m.quad(i[0], i[3], i[2], i[1]);
    } else {
        m.quad(i[0], i[1], i[2], i[3]);
    }
    geo::merge(out, &m.finish());
}

/// Flat facets: every triangle its own corners under its own light (none
/// where its corners fall in a row).
fn facets(out: &mut Mesh, tris: &[[[f32; 3]; 3]]) {
    let mut m = MeshBuilder::new();
    for t in tris {
        let n = cross(sub(t[1], t[0]), sub(t[2], t[0]));
        if dot(n, n) < 1e-18 {
            continue;
        }
        let n = geo::normalize(n);
        let i = m.vertex(t[0], n);
        m.vertex(t[1], n);
        m.vertex(t[2], n);
        m.tri(i, i + 1, i + 2);
    }
    geo::merge(out, &m.finish());
}

/// A pointed arch in a wall's frame: its middle (u), span, springing and
/// the width of its ring. Each side is an arc struck from the opposite
/// springing point; `grow` names the arc that far outside the opening.
#[derive(Clone, Copy)]
struct Arch {
    c: f32,
    span: f32,
    spring: f32,
    ring: f32,
}

impl Arch {
    /// The left edge at height `v`.
    fn edge(&self, v: f32, grow: f32) -> f32 {
        let r = self.span + grow;
        let dy = (v - self.spring).max(0.0);
        if dy >= r { self.c } else { (self.c + self.span * 0.5 - (r * r - dy * dy).sqrt()).min(self.c) }
    }

    /// The arc's height over `u` (the springing outside it).
    fn sill(&self, u: f32, grow: f32) -> f32 {
        let r = self.span + grow;
        let dx = self.span * 0.5 + (u - self.c).abs();
        self.spring + (r * r - dx * dx).max(0.0).sqrt()
    }

    /// The angle at which the left arc meets the middle.
    fn end(&self, grow: f32) -> f32 {
        (-(self.span * 0.5) / (self.span + grow)).acos()
    }

    /// The point `t` of the way up the left arc (0 the springing, 1 the
    /// point of the arch).
    fn pt(&self, t: f32, grow: f32) -> P2 {
        let a = PI - (PI - self.end(grow)) * t;
        [self.c + self.span * 0.5 + (self.span + grow) * a.cos(), self.spring + (self.span + grow) * a.sin()]
    }

    /// What is left of the block `u` by `v` outside the arc.
    fn cut(&self, u: [f32; 2], v: [f32; 2], grow: f32) -> Vec<Vec<P2>> {
        let r = self.span + grow;
        let top = self.spring + (r * r - self.span * self.span * 0.25).sqrt();
        let half = self.span * 0.5 + grow;
        if v[0] >= top || u[1] <= self.c - half || u[0] >= self.c + half {
            return vec![rect(u, v)];
        }
        let mut out = Vec::new();
        let (a, c) = ([self.edge(v[0], grow), v[0]], [self.edge(v[1], grow), v[1]]);
        if u[0] < self.c {
            out.push(clip(&rect([u[0], u[1].min(self.c)], v), a, c));
        }
        if u[1] > self.c {
            out.push(flip(&clip(&flip(&rect([u[0].max(self.c), u[1]], v), self.c), a, c), self.c));
        }
        out
    }
}

/// How a stone is hewn: its face's level and how rough it is, the depth of
/// its pitched edge, its back (for one whose sides show), the size of its
/// facets and how far its corners are broken.
#[derive(Clone, Copy)]
struct Hew {
    front: f32,
    relief: f32,
    arris: f32,
    back: f32,
    sides: bool,
    cell: f32,
    chip: f32,
}

/// One hewn stone over the outline `poly` (counter-clockwise in the
/// frame). Its edge is pitched to the joint line at the depth `arris`, each
/// corner broken back a little (one now and then well back); inside a
/// narrow margin its face swells out rough and uneven, with chips and
/// hollows a finger or two deep, under one soft light (a worn stone has no
/// sharp facets).
fn hewn(out: &mut Mesh, f: &Frame, poly: &[P2], h: Hew, seed: u32) {
    let p = tidy(poly);
    let a = area(&p);
    let n = p.len();
    if n < 3 || a < 3e-3 {
        return;
    }
    let m = mid(&p);
    let line: Vec<P2> = p
        .iter()
        .enumerate()
        .map(|(i, q)| {
            let r = sh::rnd(seed, i as u32, 31);
            let k = h.chip * if r < 0.08 { sh::range(seed, i as u32, 32, 0.06, 0.14) } else { r * 0.04 };
            [q[0] + (m[0] - q[0]) * k, q[1] + (m[1] - q[1]) * k]
        })
        .collect();
    let rim = bedded(&line, (a.sqrt() * 0.08).min(0.012));
    if rim.len() != n {
        return;
    }
    let floor = h.arris + 0.002;
    // A point's height: `swell` of the way up the face's swell (0 on the rim).
    let high = |id: u32, swell: f32| {
        let nz = sh::range(seed, id, 41, -1.0, 1.0);
        if swell <= 0.0 {
            return (h.front + h.relief * (-0.35 + 0.3 * nz)).max(floor);
        }
        let chip = if sh::rnd(seed, id, 42) < 0.14 { sh::range(seed, id, 43, 0.8, 1.8) } else { 0.0 };
        (h.front + h.relief * (0.9 * swell + 0.7 * nz - chip)).max(floor)
    };
    let mut mb = MeshBuilder::new();
    for q in &line {
        mb.vertex(f.on(*q, h.arris), f.n);
    }
    let base = n as u32;
    let square = n == 4 && (p[0][1] - p[1][1]).abs() < 1e-4 && (p[1][0] - p[2][0]).abs() < 1e-4 && (p[2][1] - p[3][1]).abs() < 1e-4 && (p[3][0] - p[0][0]).abs() < 1e-4;
    if square {
        // A squared stone: a small grid of points, pushed about.
        let (w, hh) = ((p[1][0] - p[0][0]).abs(), (p[3][1] - p[0][1]).abs());
        let nx = ((w / h.cell).ceil() as u32).clamp(1, 7);
        let ny = ((hh / h.cell).ceil() as u32).clamp(1, 4);
        for j in 0..=ny {
            for i in 0..=nx {
                let id = j * 8 + i;
                let s = i as f32 / nx as f32 + if i == 0 || i == nx { 0.0 } else { sh::range(seed, id, 44, -0.3, 0.3) / nx as f32 };
                let v = j as f32 / ny as f32 + if j == 0 || j == ny { 0.0 } else { sh::range(seed, id, 45, -0.3, 0.3) / ny as f32 };
                let q: P2 = std::array::from_fn(|c| (1.0 - s) * (1.0 - v) * rim[0][c] + s * (1.0 - v) * rim[1][c] + s * v * rim[2][c] + (1.0 - s) * v * rim[3][c]);
                let edge = (2.0 * s - 1.0).abs().max((2.0 * v - 1.0).abs());
                let swell = if i == 0 || i == nx || j == 0 || j == ny { 0.0 } else { (1.0 - edge * edge).max(0.25) };
                mb.vertex(f.on(q, high(id, swell)), f.n);
            }
        }
        let g = |i: u32, j: u32| base + j * (nx + 1) + i;
        for j in 0..ny {
            for i in 0..nx {
                if sh::rnd(seed, j * 8 + i, 46) < 0.5 {
                    mb.quad(g(i, j), g(i + 1, j), g(i + 1, j + 1), g(i, j + 1));
                } else {
                    mb.tri(g(i, j), g(i + 1, j), g(i, j + 1));
                    mb.tri(g(i + 1, j), g(i + 1, j + 1), g(i, j + 1));
                }
            }
        }
        // The pitched edge: from the joint line up to the face's rim.
        for s in 0..4u32 {
            let cnt = if s.is_multiple_of(2) { nx } else { ny };
            let r = |k: u32| match s {
                0 => g(k, 0),
                1 => g(nx, k),
                2 => g(nx - k, ny),
                _ => g(0, ny - k),
            };
            let (o0, o1) = (s, (s + 1) % 4);
            let half = cnt / 2;
            for k in 0..cnt {
                mb.tri(if k < half { o0 } else { o1 }, r(k + 1), r(k));
            }
            mb.tri(o0, o1, r(half));
        }
    } else {
        // A cut stone (against an arch or a rake): points round its middle.
        let c = mid(&rim);
        for (i, q) in rim.iter().enumerate() {
            mb.vertex(f.on(*q, high(i as u32, 0.0)), f.n);
        }
        let big = a > 5.0 * h.cell * h.cell;
        if big {
            for (i, q) in rim.iter().enumerate() {
                let k = sh::range(seed, i as u32, 47, 0.4, 0.65);
                mb.vertex(f.at(q[0] + (c[0] - q[0]) * k, q[1] + (c[1] - q[1]) * k, high(50 + i as u32, 0.6)), f.n);
            }
        }
        let cz = mb.vertex(f.on(c, high(99, 1.0)), f.n);
        let nn = n as u32;
        for i in 0..nn {
            let j = (i + 1) % nn;
            if big {
                mb.quad(base + i, base + j, base + nn + j, base + nn + i);
                mb.tri(base + nn + i, base + nn + j, cz);
            } else {
                mb.tri(base + i, base + j, cz);
            }
            mb.quad(i, j, base + j, base + i);
        }
    }
    let mut mesh = mb.finish();
    geo::smooth_normals(&mut mesh);
    geo::merge(out, &mesh);
    if h.sides {
        let mut t: Vec<[[f32; 3]; 3]> = Vec::new();
        for i in 0..n {
            let (s, e) = (line[i], line[(i + 1) % n]);
            t.push([f.on(s, h.arris), f.on(s, h.back), f.on(e, h.back)]);
            t.push([f.on(s, h.arris), f.on(e, h.back), f.on(e, h.arris)]);
        }
        facets(out, &t);
    }
}

/// A four-cornered piece of a curved face, each corner under its own
/// normal (a vault's course).
fn curved(out: &mut Mesh, p: [[f32; 3]; 4], n: [[f32; 3]; 4]) {
    let c = cross(sub(p[2], p[0]), sub(p[3], p[1]));
    let mut m = MeshBuilder::new();
    let i: [u32; 4] = std::array::from_fn(|k| m.vertex(p[k], n[k]));
    if dot(c, n[0]) < 0.0 {
        m.quad(i[0], i[3], i[2], i[1]);
    } else {
        m.quad(i[0], i[1], i[2], i[3]);
    }
    geo::merge(out, &m.finish());
}

/// The back of a stone that is seen from behind (a coping above the
/// slates): its outline `poly` at depth `d`, looking the frame's other way.
fn back(out: &mut Mesh, f: &Frame, poly: &[P2], d: f32) {
    let mut mb = MeshBuilder::new();
    let n = [-f.n[0], -f.n[1], -f.n[2]];
    for v in poly {
        mb.vertex(f.at(v[0], v[1], d), n);
    }
    for i in 1..poly.len().saturating_sub(1) as u32 {
        mb.tri(0, i + 1, i);
    }
    geo::merge(out, &mb.finish());
}

struct Blk {
    u: [f32; 2],
    v: [f32; 2],
    id: u32,
}

/// The lifts of a wall from `v0` up to `v1`, each `lo` to `hi` high.
fn bands(seed: u32, v0: f32, v1: f32, lo: f32, hi: f32) -> Vec<[f32; 2]> {
    let n = (((v1 - v0) / ((lo + hi) * 0.5)).round() as u32).max(1);
    let w: Vec<f32> = (0..n).map(|i| sh::range(seed, i, 1, lo, hi)).collect();
    let k = (v1 - v0) / w.iter().sum::<f32>();
    let mut y = v0;
    w.iter()
        .map(|h| {
            let a = y;
            y += h * k;
            [a, y]
        })
        .collect()
}

/// Coursed rubble over `span` of the lift `band` (number `bi`): stones `w`
/// long; a lift `two` high or more is laid in two courses, with a tall
/// stone through both now and then (`jump`: how often).
fn lay(seed: u32, band: [f32; 2], bi: u32, span: [f32; 2], w: [f32; 2], jump: f32, two: f32) -> Vec<Blk> {
    let mut out = Vec::new();
    let h = band[1] - band[0];
    let double = h >= two;
    let split = band[0] + h * sh::range(seed, bi, 2, 0.42, 0.58);
    let (mut x, mut i) = (span[0], 0u32);
    while x < span[1] - 1e-3 {
        let id = bi.wrapping_mul(1009).wrapping_add(i * 64);
        let rest = span[1] - x;
        if double && sh::rnd(seed, id, 3) < jump && rest > 0.55 {
            let ww = sh::range(seed, id, 4, 0.17, 0.3);
            out.push(Blk { u: [x, x + ww], v: band, id });
            x += ww;
        } else {
            let mut run = if double { sh::range(seed, id, 5, 0.5, 1.3) } else { rest };
            if rest - run < 0.45 {
                run = rest;
            }
            let rows: &[[f32; 2]] = if double { &[[band[0], split], [split, band[1]]] } else { &[band] };
            for (ri, v) in rows.iter().enumerate() {
                let (mut y, mut j) = (x, 0u32);
                while y < x + run - 1e-3 {
                    let sid = id.wrapping_mul(31).wrapping_add(ri as u32 * 4001 + j + 1);
                    let mut ww = sh::range(seed, sid, 6, w[0], w[1]);
                    if x + run - (y + ww) < w[0] * 0.7 {
                        ww = x + run - y;
                    }
                    out.push(Blk { u: [y, y + ww], v: *v, id: sid });
                    y += ww;
                    j += 1;
                }
            }
            x += run;
        }
        i += 1;
    }
    out
}

/// `span` without the parts of the blocks in `keep` (u0, u1, v0, v1) that
/// the lift `band` meets.
fn open(span: [f32; 2], band: [f32; 2], keep: &[[f32; 4]]) -> Vec<[f32; 2]> {
    let mut cuts: Vec<[f32; 2]> = keep.iter().filter(|r| r[2] < band[1] - 1e-3 && r[3] > band[0] + 1e-3).map(|r| [r[0], r[1]]).collect();
    cuts.sort_by(|a, c| a[0].total_cmp(&c[0]));
    let mut out = Vec::new();
    let mut x = span[0];
    for c in cuts {
        if c[0] > x + 0.02 {
            out.push([x, c[0].min(span[1])]);
        }
        x = x.max(c[1]);
    }
    if span[1] > x + 0.02 {
        out.push([x, span[1]]);
    }
    out
}

/// The meshes, one per material.
#[derive(Default)]
struct Kit {
    /// How fine the stones' facets are cut (1: the High tier).
    fine: f32,
    /// Walling stone: three honey tones, pale, weathered brown, lichen
    /// grey, damp.
    stone: [Mesh; 7],
    /// Dressed stone: the rings, jambs, quoins and surrounds.
    dress: [Mesh; 3],
    /// The coping, the apex stone and the ridge: weathered grey.
    cope: [Mesh; 2],
    mortar: Mesh,
    slate: [Mesh; 3],
    /// The slates' worn tails.
    tail: Mesh,
    brick: [Mesh; 3],
    /// The stack's mortar.
    grout: Mesh,
    pave: [Mesh; 3],
    /// The slates' deck, the eaves' boards, the bay's ceiling and the
    /// slits' depth.
    dark: Mesh,
    /// The stone inside: three depths from daylight, two tones each.
    deep: [Mesh; 6],
    deep_mortar: Mesh,
    deep_pave: [Mesh; 3],
}

/// A walling stone's tone at height `v`: honey for the most part; damp and
/// grey at the wall's foot (`damp`: how far up), grey or brown where the
/// weather gets at it (`grime`).
fn tone(seed: u32, id: u32, v: f32, damp: f32, grime: f32) -> usize {
    let foot = damp * (1.0 - v / 0.95).clamp(0.0, 1.0).powf(1.2);
    let r = sh::rnd(seed, id, 8);
    if r < foot {
        return 6;
    }
    if r < foot * 1.8 + grime {
        return if sh::rnd(seed, id, 6) < 0.5 { 4 } else { 5 };
    }
    match sh::rnd(seed, id, 7) {
        r if r < 0.4 => 0,
        r if r < 0.66 => 1,
        r if r < 0.82 => 2,
        r if r < 0.92 => 3,
        r if r < 0.975 => 4,
        _ => 5,
    }
}

/// One of the three dressed tones for piece `id`.
fn pick(seed: u32, id: u32) -> usize {
    (seed.wrapping_add(id) % 3) as usize
}

/// How deep inside a point of the floor plan lies: 0 by an opening, 2 out
/// of daylight's reach.
fn depth(x: f32, z: f32) -> usize {
    let hl = L * 0.5;
    let by = SIDE_SPAN * 0.5 + 0.3;
    let side = if (z - SIDE_Z).abs() < by { (x + W * 0.5).abs() } else { 9.0 };
    let d = (hl - z).min(z + hl).min(side);
    if d < 1.1 {
        0
    } else if d < 2.3 {
        1
    } else {
        2
    }
}

/// A walling stone's cut: hewn rough, its face a little in or out of the
/// wall's plane.
fn rough(k: &Kit, seed: u32, id: u32) -> Hew {
    Hew { front: sh::range(seed, id, 9, -0.004, 0.008), relief: 0.024, arris: -0.008, back: BED, sides: false, cell: 0.075 / k.fine, chip: 1.0 }
}

/// A quoin's cut: squarer and flatter than the walling, in its plane.
fn squared(k: &Kit, seed: u32, id: u32) -> Hew {
    Hew { front: 0.004 + sh::range(seed, id, 9, 0.0, 0.006), relief: 0.011, arris: -0.007, back: BED, sides: false, cell: 0.09 / k.fine, chip: 0.6 }
}

/// The quoin of corner `c` (0 front left, 1 front right, 2 back right,
/// 3 back left) in lift `j`: its length on the wall that ends at the corner
/// and on the wall that starts there, long and short in turn.
fn quoin(seed: u32, c: u32, j: u32) -> [f32; 2] {
    let id = c * 64 + j;
    let (a, e) = if (c + j).is_multiple_of(2) { (0.46, 0.26) } else { (0.26, 0.46) };
    [a + sh::range(seed, id, 61, -0.04, 0.05), e + sh::range(seed, id, 62, -0.04, 0.05)]
}

/// The mortar bed of a wall `len` long at depth `d`, up to `top`, open
/// under the arch and at the `holes` (u0, u1, v0, v1); `kinks`: where
/// `top` bends.
#[allow(clippy::too_many_arguments)]
fn bed(out: &mut Mesh, f: &Frame, len: f32, top: &dyn Fn(f32) -> f32, arch: Option<(Arch, f32)>, holes: &[[f32; 4]], kinks: &[f32], d: f32) {
    let mut cuts = vec![0.0, len];
    cuts.extend_from_slice(kinks);
    for h in holes {
        cuts.push(h[0]);
        cuts.push(h[1]);
    }
    if let Some((a, g)) = arch {
        let half = a.span * 0.5 + g;
        for i in 0..=20 {
            cuts.push(a.c - half + 2.0 * half * i as f32 / 20.0);
        }
    }
    cuts.retain(|c| *c >= 0.0 && *c <= len);
    cuts.sort_by(f32::total_cmp);
    for c in cuts.windows(2) {
        if c[1] - c[0] < 1e-4 {
            continue;
        }
        let m = (c[0] + c[1]) * 0.5;
        let low = |u: f32| match arch {
            Some((a, g)) if (m - a.c).abs() < a.span * 0.5 + g => a.sill(u, g).min(top(u)),
            _ => 0.0,
        };
        let mut put = |v0: [f32; 2], v1: [f32; 2]| face(out, [f.at(c[0], v0[0], d), f.at(c[1], v0[1], d), f.at(c[1], v1[1], d), f.at(c[0], v1[0], d)], f.n);
        match holes.iter().find(|h| m > h[0] && m < h[1]) {
            Some(h) => {
                put([low(c[0]), low(c[1])], [h[2], h[2]]);
                put([h[3], h[3]], [top(c[0]), top(c[1])]);
            }
            None => put([low(c[0]), low(c[1])], [top(c[0]), top(c[1])]),
        }
    }
}

/// An arch's dressed stones in the wall of frame `f`: `nv` voussoirs a
/// side, the jambs under them (one side or both), the chamfered inner
/// order and the stones' run through the wall (`lit`: in the stone's own
/// tone, for an arch daylight falls through; otherwise in the shade
/// inside).
fn ring(k: &mut Kit, f: &Frame, a: &Arch, nv: u32, jambs: [bool; 2], lit: bool, seed: u32) {
    let front = 0.028;
    let fine = k.fine;
    let dressed = |id: u32, proud: f32| Hew { front: front + proud + sh::range(seed, id, 3, 0.0, 0.005), relief: 0.007, arris: front + proud - 0.012, back: BED, sides: true, cell: 0.1 / fine, chip: 0.5 };
    let aim = f.at(a.c, a.spring * 0.5, -T * 0.5);
    let inward = |q: P2| sub(aim, f.on(q, -T * 0.5));
    for i in 0..nv {
        let (t0, t1) = (i as f32 / nv as f32, (i + 1) as f32 / nv as f32);
        let tm = (t0 + t1) * 0.5;
        let poly = inset(&[a.pt(t0, CHAM), a.pt(tm, CHAM), a.pt(t1, CHAM), a.pt(t1, a.ring), a.pt(tm, a.ring), a.pt(t0, a.ring)], 0.003);
        for side in 0..2u32 {
            let id = i * 2 + side;
            let x = |q: P2| if side == 0 { q } else { [2.0 * a.c - q[0], q[1]] };
            let p = if side == 0 { poly.clone() } else { flip(&poly, a.c) };
            hewn(&mut k.dress[pick(seed, id)], f, &p, dressed(id, 0.0), seed.wrapping_add(id));
            for (ta, tb) in [(t0, tm), (tm, t1)] {
                let (c0, c1, s0, s1) = (x(a.pt(ta, CHAM)), x(a.pt(tb, CHAM)), x(a.pt(ta, 0.0)), x(a.pt(tb, 0.0)));
                let w = inward(s0);
                face(&mut k.dress[pick(seed, id)], [f.on(c0, front - 0.008), f.on(c1, front - 0.008), f.on(s1, -CHAM), f.on(s0, -CHAM)], [w[0] + f.n[0], w[1] + f.n[1], w[2] + f.n[2]]);
                let m = if lit { &mut k.dress[pick(seed, id)] } else { &mut k.deep[(id & 1) as usize] };
                face(m, [f.on(s0, -CHAM), f.on(s1, -CHAM), f.on(s1, -T), f.on(s0, -T)], w);
            }
        }
    }
    // The jambs: a base stone, then stones up to the springing.
    let nj = ((a.spring / 0.34).round() as u32).max(2);
    let e = a.c - a.span * 0.5;
    for side in 0..2u32 {
        let x = |u: f32| if side == 0 { u } else { 2.0 * a.c - u };
        for j in 0..nj {
            let (v0, v1) = (a.spring * j as f32 / nj as f32, a.spring * (j + 1) as f32 / nj as f32);
            let id = 40 + j * 2 + side;
            let proud = if j == 0 && jambs[side as usize] { 0.018 } else { 0.0 };
            if jambs[side as usize] {
                let (u0, u1) = (x(e - a.ring), x(e - CHAM));
                hewn(&mut k.dress[pick(seed, id)], f, &rect([u0.min(u1), u0.max(u1)], [v0 + 0.003, v1 - 0.003]), dressed(id, proud), seed.wrapping_add(id));
            }
            let w = inward([x(e), v0]);
            let d = front + proud - 0.008;
            face(&mut k.dress[pick(seed, id)], [f.at(x(e - CHAM), v0, d), f.at(x(e), v0, -CHAM), f.at(x(e), v1, -CHAM), f.at(x(e - CHAM), v1, d)], [w[0] + f.n[0], w[1] + f.n[1], w[2] + f.n[2]]);
            let m = if lit { &mut k.dress[pick(seed, id)] } else { &mut k.deep[(id & 1) as usize] };
            face(m, [f.at(x(e), v0, -CHAM), f.at(x(e), v0, -T), f.at(x(e), v1, -T), f.at(x(e), v1, -CHAM)], w);
        }
    }
}

/// A gable wall: coursed rubble round the gateway, its quoins, the ring
/// and jambs, the mortar behind them and (the front one) the coping.
fn gable(k: &mut Kit, f: &Frame, wi: u32, lifts: &[[f32; 2]], seed: u32, qseed: u32, front: bool) {
    let (cx, top) = (W * 0.5, ridge());
    let arch = Arch { c: cx, span: SPAN, spring: SPRING, ring: RING };
    let rake = |u: f32| EAVE + (top - EAVE) * (1.0 - (u - cx).abs() / cx);
    // Under a coping the stone weathers grey.
    let grime = |bl: &Blk| if front { 0.4 * (1.0 - (rake((bl.u[0] + bl.u[1]) * 0.5) - bl.v[1]) / 0.45).clamp(0.0, 1.0) } else { 0.1 };
    for (bi, band) in lifts.iter().enumerate() {
        let bi = bi as u32;
        let (q0, q1) = (quoin(qseed, wi, bi)[1], quoin(qseed, (wi + 1) % 4, bi)[0]);
        let (w, two) = if bi == 0 { ([0.34, 0.7], 9.0) } else { ([0.2, 0.5], 0.25) };
        for bl in lay(seed, *band, bi, [q0, W - q1], w, 0.2, two) {
            let t = tone(seed, bl.id, bl.v[0], 0.3, grime(&bl));
            for piece in arch.cut(bl.u, bl.v, RING - 0.012) {
                let cut = rough(k, seed, bl.id);
                hewn(&mut k.stone[t], f, &bedded(&piece, JOINT * 0.5), cut, seed.wrapping_add(bl.id));
            }
        }
        for (u, id) in [([-0.014, q0], bi * 2 + 700), ([W - q1, W + 0.014], bi * 2 + 701)] {
            let cut = squared(k, seed, id);
            hewn(&mut k.dress[pick(seed, id)], f, &inset(&rect(u, *band), JOINT * 0.5), cut, seed.wrapping_add(id));
        }
    }
    // The gable above the eaves, cut to the rakes.
    for (bi, band) in bands(seed ^ 0x51, EAVE, top - 0.2, 0.3, 0.44).iter().enumerate() {
        let bi = bi as u32 + 40;
        let u0 = (band[0] - EAVE) / (top - EAVE) * cx;
        for bl in lay(seed ^ 0x51, *band, bi, [u0, W - u0], [0.2, 0.5], 0.2, 0.25) {
            let piece = clip(&clip(&rect(bl.u, bl.v), [cx, top - 0.03], [0.0, EAVE - 0.03]), [W, EAVE - 0.03], [cx, top - 0.03]);
            let cut = rough(k, seed, bl.id);
            hewn(&mut k.stone[tone(seed, bl.id, 9.0, 0.0, grime(&bl))], f, &bedded(&piece, JOINT * 0.5), cut, seed.wrapping_add(bl.id));
        }
    }
    ring(k, f, &arch, 7, [true, true], false, seed ^ 0x99);
    bed(&mut k.mortar, f, W, &rake, Some((arch, 0.012)), &[], &[cx], BED);
    if !front {
        return;
    }
    // The coping: a slim band of long stones up each rake, a little proud
    // of the gable and above the slates.
    let p = PITCH.to_radians();
    let len = cx / p.cos();
    let n = ((len + 0.14) / 0.62).round().max(1.0) as u32;
    let at = |s: f32, h: f32| [p.cos() * s - p.sin() * h, EAVE + p.sin() * s + p.cos() * h];
    let (lo, hi) = (COPE_UP - COPE_W, COPE_UP);
    for i in 0..n {
        let s0 = -0.14 + (len + 0.3) * i as f32 / n as f32 + 0.002;
        let s1 = -0.14 + (len + 0.3) * (i + 1) as f32 / n as f32 - 0.002;
        let poly = tidy(&clip(&[at(s0, lo), at(s1, lo), at(s1, hi), at(s0, hi)], [cx, 0.0], [cx, 10.0]));
        for (side, poly) in [(0u32, poly.clone()), (1, flip(&poly, cx))] {
            let id = 40 + i * 2 + side;
            let cut = Hew { front: 0.05, relief: 0.007, arris: 0.042, back: 0.05 - COPE, sides: true, cell: 0.2, chip: 0.35 };
            hewn(&mut k.cope[(id % 2) as usize], f, &poly, cut, seed.wrapping_add(id));
            back(&mut k.cope[(id % 2) as usize], f, &poly, 0.05 - COPE);
        }
    }
    // The apex stone: a short neck where the copings meet and one small
    // chamfered block on it.
    let z = L * 0.5 + 0.05 - COPE * 0.5;
    geo::merge(&mut k.cope[(seed % 2) as usize], &b::rounded_box([0.33, 0.3, COPE], 0.016, 2, [0.0, top - 0.07, z]));
    geo::merge(&mut k.cope[((seed + 1) % 2) as usize], &b::rounded_box([0.45, 0.15, COPE + 0.09], 0.04, 2, [0.0, top + 0.23, z]));
}

/// A slit window's lifts: the one its sill stone lies in and the one its
/// lintel lies in.
fn slit_lifts(lifts: &[[f32; 2]]) -> (usize, usize) {
    let last = lifts.len().saturating_sub(1);
    let s = lifts.iter().position(|l| l[1] > 2.0).unwrap_or(0).min(last);
    let h = (s + 1..lifts.len()).find(|i| lifts[*i][0] - lifts[s][1] >= 0.62).unwrap_or(last);
    (s, h)
}

/// A long wall: coursed rubble, its quoins, slit windows in dressed
/// surrounds and (the left one) the side arch.
#[allow(clippy::too_many_arguments)]
fn side(k: &mut Kit, f: &Frame, wi: u32, lifts: &[[f32; 2]], slits: &[f32], arch: Option<Arch>, seed: u32, qseed: u32) {
    let (is, ih) = slit_lifts(lifts);
    let (sill, head) = (lifts[is][1], lifts[ih][0]);
    let keep: Vec<[f32; 4]> = slits.iter().map(|c| [c - 0.2, c + 0.2, lifts[is][0], lifts[ih][1]]).collect();
    for (bi, band) in lifts.iter().enumerate() {
        let bi = bi as u32;
        let (mut q0, q1) = (quoin(qseed, wi, bi)[1], quoin(qseed, (wi + 1) % 4, bi)[0]);
        // By the side arch the corner's stones are the arch's jamb.
        if let Some(a) = arch {
            let e = a.c - a.span * 0.5;
            q0 = if band[0] < a.spring - 0.05 { e - CHAM } else { q0.min(a.edge((band[0] + band[1]) * 0.5, a.ring) - 0.02) };
        }
        let (w, two) = if bi == 0 { ([0.34, 0.7], 9.0) } else { ([0.2, 0.46], 0.25) };
        for span in open([q0, L - q1], *band, &keep) {
            for bl in lay(seed ^ (span[0] * 64.0) as u32, *band, bi, span, w, 0.18, two) {
                // The far end's foot is the dampest; under the eaves the stone is grimed.
                let damp = 0.4 + 1.0 * bl.u[0] / L;
                let grime = 0.3 * (1.0 - (EAVE - bl.v[1]) / 0.4).clamp(0.0, 1.0);
                let t = tone(seed, bl.id, bl.v[0], damp, grime);
                let pieces = match arch {
                    Some(a) => a.cut(bl.u, bl.v, a.ring - 0.012),
                    None => vec![rect(bl.u, bl.v)],
                };
                for piece in pieces {
                    let cut = rough(k, seed, bl.id);
                    hewn(&mut k.stone[t], f, &bedded(&piece, JOINT * 0.5), cut, seed.wrapping_add(bl.id));
                }
            }
        }
        for (u, id) in [([-0.014, q0], bi * 2 + 700), ([L - q1, L + 0.014], bi * 2 + 701)] {
            let cut = squared(k, seed, id);
            hewn(&mut k.dress[pick(seed, id)], f, &inset(&rect(u, *band), JOINT * 0.5), cut, seed.wrapping_add(id));
        }
    }
    // The slit windows: sill, lintel and jamb stones standing proud, a
    // chamfer round the slit, the slit itself a dark shaft.
    let front = 0.02;
    let fine = k.fine;
    for (si, c) in slits.iter().enumerate() {
        let id = 900 + si as u32 * 31;
        let cut = |j: u32| Hew { front: front + sh::range(seed, id + j, 3, 0.0, 0.004), relief: 0.006, arris: front - 0.011, back: BED, sides: true, cell: 0.1 / fine, chip: 0.5 };
        let e = SLIT + 0.03;
        hewn(&mut k.dress[pick(seed, id)], f, &inset(&rect([c - 0.2, c + 0.2], lifts[is]), 0.004), cut(0), seed.wrapping_add(id));
        hewn(&mut k.dress[pick(seed, id + 1)], f, &inset(&rect([c - 0.2, c + 0.2], lifts[ih]), 0.004), cut(1), seed.wrapping_add(id + 1));
        for (j, l) in lifts.iter().enumerate().take(ih).skip(is + 1) {
            let j = 2 + j as u32 * 2;
            hewn(&mut k.dress[pick(seed, id + j)], f, &inset(&rect([c - 0.2, c - e], *l), 0.004), cut(j), seed.wrapping_add(id + j));
            hewn(&mut k.dress[pick(seed, id + j + 1)], f, &inset(&rect([c + e, c + 0.2], *l), 0.004), cut(j + 1), seed.wrapping_add(id + j + 1));
        }
        let (d0, d1, d2) = (front - 0.008, -0.012, -0.3);
        let outer = [[c - e, sill], [c + e, sill], [c + e, head], [c - e, head]];
        let inner = [[c - SLIT, sill + 0.03], [c + SLIT, sill + 0.03], [c + SLIT, head - 0.03], [c - SLIT, head - 0.03]];
        let aim = f.at(*c, (sill + head) * 0.5, 0.0);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let w = sub(aim, f.on(inner[i], 0.0));
            face(&mut k.dress[pick(seed, id + i as u32)], [f.on(outer[i], d0), f.on(outer[j], d0), f.on(inner[j], d1), f.on(inner[i], d1)], [w[0] + f.n[0], w[1] + f.n[1], w[2] + f.n[2]]);
            face(&mut k.dark, [f.on(inner[i], d1), f.on(inner[j], d1), f.on(inner[j], d2), f.on(inner[i], d2)], w);
        }
        face(&mut k.dark, [f.on(inner[0], d2), f.on(inner[1], d2), f.on(inner[2], d2), f.on(inner[3], d2)], f.n);
    }
    let holes: Vec<[f32; 4]> = slits.iter().map(|c| [c - SLIT - 0.03, c + SLIT + 0.03, sill, head]).collect();
    let flat = |_: f32| EAVE;
    bed(&mut k.mortar, f, L, &flat, arch.map(|a| (a, 0.012)), &holes, &[], BED);
    if let Some(a) = arch {
        ring(k, f, &a, 5, [false, true], true, seed ^ 0x99);
    }
}

/// An inside wall `len` long and `high` high: coarser coursed stone over a
/// dark bed, darker the further it lies from daylight.
fn inner(k: &mut Kit, f: &Frame, len: f32, high: f32, arch: Option<(Arch, f32)>, seed: u32) {
    for (bi, band) in bands(seed, 0.0, high, 0.17, 0.27).iter().enumerate() {
        for bl in lay(seed, *band, bi as u32, [0.0, len], [0.22, 0.48], 0.0, 9.0) {
            let w = f.at((bl.u[0] + bl.u[1]) * 0.5, 0.0, 0.0);
            let m = depth(w[0], w[2]) * 2 + (bl.id & 1) as usize;
            let pieces = match arch {
                Some((a, g)) => a.cut(bl.u, bl.v, g),
                None => vec![rect(bl.u, bl.v)],
            };
            for piece in pieces {
                let cut = Hew { front: sh::range(seed, bl.id, 9, -0.003, 0.006), relief: 0.015, arris: -0.007, back: BED, sides: false, cell: 0.13 / k.fine, chip: 1.0 };
                hewn(&mut k.deep[m], f, &bedded(&piece, JOINT * 0.5), cut, seed.wrapping_add(bl.id));
            }
        }
    }
    let flat = |_: f32| high;
    bed(&mut k.deep_mortar, f, len, &flat, arch, &[], &[], BED);
}

/// The way through: the vaulted passage behind the front gateway, the open
/// bay behind it and the paving.
fn passage(k: &mut Kit, seed: u32) {
    let (hw, hl, g) = (W * 0.5, L * 0.5, PASS - SPAN * 0.5);
    let (z0, len) = (hl - T, hl - T - BAY_Z);
    let bay = BAY_Z + hl - T;
    let gate = |c: f32| Arch { c, span: SPAN, spring: SPRING, ring: 0.0 };
    // The passage's two walls, and the bay's right wall beyond them.
    inner(k, &Frame::wall([-PASS, 0.0, z0], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]), len, SPRING, None, seed);
    inner(k, &Frame::wall([PASS, 0.0, BAY_Z], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]), len, SPRING, None, seed ^ 0x101);
    inner(k, &Frame::wall([PASS, 0.0, -z0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]), bay, CEIL, None, seed ^ 0x202);
    // The bay's left wall with the side arch, the back gable's inside, and
    // the wall the vault ends in.
    let by = Arch { c: BAY_Z - SIDE_Z, span: SIDE_SPAN, spring: SIDE_SPRING, ring: 0.0 };
    inner(k, &Frame::wall([T - hw, 0.0, BAY_Z], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]), bay, CEIL, Some((by, 0.0)), seed ^ 0x303);
    inner(k, &Frame::wall([T - hw, 0.0, -z0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]), hw - T + PASS, CEIL, Some((gate(hw - T), 0.0)), seed ^ 0x404);
    inner(k, &Frame::wall([PASS, 0.0, BAY_Z], [-1.0, 0.0, 0.0], [0.0, 0.0, -1.0]), PASS + hw - T, CEIL, Some((gate(PASS), g)), seed ^ 0x505);
    face(&mut k.dark, [[T - hw, CEIL, -z0], [PASS, CEIL, -z0], [PASS, CEIL, BAY_Z], [T - hw, CEIL, BAY_Z]], [0.0, -1.0, 0.0]);
    // The pointed vault: courses of long stones flush to the curve.
    let a = gate(0.0);
    let rows = 14u32;
    for side in 0..2u32 {
        let sx = if side == 0 { 1.0 } else { -1.0 };
        for j in 0..rows {
            let pt = |t: f32| {
                let q = a.pt(t, g);
                [sx * q[0], q[1]]
            };
            let (p0, p1) = (pt(j as f32 / rows as f32), pt((j + 1) as f32 / rows as f32));
            let ch = ((p1[0] - p0[0]).powi(2) + (p1[1] - p0[1]).powi(2)).sqrt();
            let up = [(p1[0] - p0[0]) / ch, (p1[1] - p0[1]) / ch, 0.0];
            let fr = Frame { o: [p0[0], p0[1], if side == 0 { z0 } else { BAY_Z }], t: [0.0, 0.0, -sx], up, n: [sx * up[1], -sx * up[0], 0.0] };
            let s = seed ^ (j * 31 + side * 977 + 5);
            // Each course lies on the curve: its corners look to the arc's middle.
            let to = |q: [f32; 2]| geo::normalize([-sx * SPAN * 0.5 - q[0], SPRING - q[1], 0.0]);
            let (n0, n1) = (to(p0), to(p1));
            let (mut x, mut i) = (0.0, 0u32);
            while x < len - 1e-3 {
                let mut w = sh::range(s, i, 2, 0.3, 0.62);
                if len - (x + w) < 0.2 {
                    w = len - x;
                }
                let zc = fr.at(x + w * 0.5, 0.0, 0.0)[2];
                let m = &mut k.deep[depth(0.0, zc) * 2 + (sh::rnd(s, i, 3) * 2.0) as usize % 2];
                curved(m, [fr.at(x + 0.003, 0.003, 0.0), fr.at(x + w - 0.003, 0.003, 0.0), fr.at(x + w - 0.003, ch - 0.003, 0.0), fr.at(x + 0.003, ch - 0.003, 0.0)], [n0, n0, n1, n1]);
                x += w;
                i += 1;
            }
            face(&mut k.deep_mortar, [fr.at(0.0, 0.0, -0.004), fr.at(len, 0.0, -0.004), fr.at(len, ch, -0.004), fr.at(0.0, ch, -0.004)], fr.n);
            // The step between the gateway's ring and the vault.
            let q = |t: f32| {
                let q = a.pt(t, 0.0);
                [sx * q[0], q[1]]
            };
            let (q0, q1) = (q(j as f32 / rows as f32), q((j + 1) as f32 / rows as f32));
            face(&mut k.deep_mortar, [[p0[0], p0[1], z0], [p1[0], p1[1], z0], [q1[0], q1[1], z0], [q0[0], q0[1], z0]], [0.0, 0.0, -1.0]);
        }
        face(&mut k.deep_mortar, [[-sx * PASS, 0.0, z0], [-sx * PASS, SPRING, z0], [-sx * SPAN * 0.5, SPRING, z0], [-sx * SPAN * 0.5, 0.0, z0]], [0.0, 0.0, -1.0]);
    }
    // The setts: through the gateways with an apron at each end, across
    // the bay and out under the side arch.
    setts(k, [-PASS, 0.0, hl + 0.14], 2.0 * PASS, L + 0.28, seed ^ 0xabc);
    setts(k, [T - hw, 0.0, BAY_Z], hw - T - PASS, bay, seed ^ 0xabd);
    setts(k, [-hw - 0.3, 0.0, SIDE_Z + SIDE_SPAN * 0.5], T + 0.3, SIDE_SPAN, seed ^ 0xabe);
}

/// Setts over a patch of ground `w` wide (x) from the corner `o` back
/// `far` (towards -z), laid in rows across it over a dark bed.
fn setts(k: &mut Kit, o: [f32; 3], w: f32, far: f32, seed: u32) {
    let f = Frame { o, t: [1.0, 0.0, 0.0], up: [0.0, 0.0, -1.0], n: [0.0, 1.0, 0.0] };
    for (bi, band) in bands(seed, 0.0, far, 0.15, 0.21).iter().enumerate() {
        for bl in lay(seed, *band, bi as u32, [0.0, w], [0.2, 0.38], 0.0, 9.0) {
            let c = f.at((bl.u[0] + bl.u[1]) * 0.5, (bl.v[0] + bl.v[1]) * 0.5, 0.0);
            let inside = c[2].abs() < L * 0.5 - 0.1 && c[0] > 0.1 - W * 0.5;
            let m = if inside { &mut k.deep_pave[depth(c[0], c[2])] } else { &mut k.pave[(sh::rnd(seed, bl.id, 5) * 3.0) as usize % 3] };
            let cut = Hew { front: 0.036 + sh::range(seed, bl.id, 4, 0.0, 0.006), relief: 0.005, arris: 0.027, back: 0.02, sides: false, cell: 0.5, chip: 1.0 };
            hewn(m, &f, &inset(&rect(bl.u, bl.v), 0.006), cut, seed.wrapping_add(bl.id));
        }
    }
    let y = 0.022;
    face(&mut k.deep_mortar, [f.at(0.0, 0.0, y), f.at(w, 0.0, y), f.at(w, far, y), f.at(0.0, far, y)], f.n);
    for (a, c, want) in [([0.0, 0.0], [w, 0.0], [0.0, 0.0, 1.0]), ([0.0, far], [w, far], [0.0, 0.0, -1.0]), ([0.0, 0.0], [0.0, far], [-1.0, 0.0, 0.0]), ([w, 0.0], [w, far], [1.0, 0.0, 0.0])] {
        face(&mut k.pave[1], [f.at(a[0], a[1], 0.0), f.at(c[0], c[1], 0.0), f.at(c[0], c[1], y), f.at(a[0], a[1], y)], want);
    }
}

/// The stack's place on the ridge: its middle (x, z), half its width and
/// its foot.
fn stack() -> ([f32; 2], f32, f32) {
    ([0.1, 0.42 - L * 0.5], 0.31, ridge() - 0.66)
}

/// The roof: small slates laid one by one in courses on both slopes, each
/// with its own ragged, worn tail; the eaves' boards, the back verge and
/// the stone ridge.
fn roof(k: &mut Kit, seed: u32) {
    let (p, top, hl) = (PITCH.to_radians(), ridge(), L * 0.5);
    let (zf, zb) = (hl - COPE + 0.06, -hl - VERGE);
    let (run, sl) = (zf - zb, (W * 0.5 + OV) / p.cos());
    let courses = (sl / 0.14).round().max(1.0) as u32;
    let e = sl / courses as f32;
    let (sc, sh2, _) = stack();
    for side in 0..2u32 {
        let sx = if side == 0 { 1.0 } else { -1.0 };
        let f = Frame { o: [sx * (W * 0.5 + OV), EAVE - OV * p.tan(), if side == 0 { zf } else { zb }], t: [0.0, 0.0, -sx], up: [-sx * p.cos(), p.sin(), 0.0], n: [sx * p.sin(), p.cos(), 0.0] };
        face(&mut k.dark, [f.at(0.0, 0.0, 0.002), f.at(run, 0.0, 0.002), f.at(run, sl, 0.002), f.at(0.0, sl, 0.002)], f.n);
        let s = seed.wrapping_add(side * 4099);
        for c in 0..courses {
            let (mut x, mut i) = (-sh::range(s, c, 7, 0.0, 0.1), 0u32);
            while x < run - 1e-3 {
                let id = c * 409 + i;
                let mut w = sh::range(s, id, 8, 0.115, 0.175);
                if run - (x + w) < 0.07 {
                    w = run - x;
                }
                let (u0, u1) = (x.max(0.0) + 0.003, x + w - 0.003);
                x += w;
                i += 1;
                let j = |ch: u32, amp: f32| sh::range(s, id, ch, -amp, amp);
                let (v0, v1) = (c as f32 * e - if c == 0 { 0.03 } else { 0.0 } + j(1, 0.009), ((c + 1) as f32 * e + 0.035).min(sl));
                // Nothing where the stack comes through.
                let mid = f.at((u0 + u1) * 0.5, (v0 + v1) * 0.5, 0.0);
                if (mid[0] - sc[0]).abs() < sh2 - 0.02 && (mid[2] - sc[1]).abs() < sh2 - 0.02 {
                    continue;
                }
                let (tail, head, skew) = (0.016 + j(2, 0.003), 0.004, j(3, 0.006));
                // A tail is never square: it runs a little askew, and now
                // and then a corner is gone.
                let gone = if sh::rnd(s, id, 4) < 0.1 { sh::range(s, id, 5, 0.012, 0.03) } else { 0.0 };
                let (a0, a1) = (v0 + skew + gone, v0 - skew);
                let lip = 0.028 + j(6, 0.008);
                let dz = |v: f32, v0: f32| tail + (head - tail) * ((v - v0) / (v1 - v0)).clamp(0.0, 1.0);
                let (b0, b1) = (a0 + lip, a1 + lip);
                face(&mut k.tail, [f.at(u0, a0, tail), f.at(u1, a1, tail), f.at(u1, b1, dz(b1, a1)), f.at(u0, b0, dz(b0, a0))], f.n);
                let m = &mut k.slate[(sh::rnd(s, id, 9) * 3.0) as usize % 3];
                face(m, [f.at(u0, b0, dz(b0, a0)), f.at(u1, b1, dz(b1, a1)), f.at(u1, v1, head), f.at(u0, v1, head)], f.n);
            }
        }
        // The eaves: a board under the slates' tails and one closing to the wall.
        let (x0, x1, y) = (W * 0.5, W * 0.5 + OV - 0.03, EAVE - OV * p.tan());
        geo::merge(&mut k.dark, &b::cbox([0.02, 0.04, run], [sx * x1, y, (zf + zb) * 0.5]));
        geo::merge(&mut k.dark, &b::cbox([x1 - x0, 0.02, run], [sx * (x0 + x1) * 0.5, y - 0.03, (zf + zb) * 0.5]));
        // The back verge: a board under the slates' edge and the soffit
        // between it and the gable.
        let (lo, hi) = ([sx * (W * 0.5 + OV), EAVE - OV * p.tan()], [0.0, top]);
        let drop = |q: [f32; 2], d: f32| [q[0] - sx * p.sin() * d, q[1] - p.cos() * d];
        let (l1, h1) = (drop(lo, 0.1), drop(hi, 0.1));
        face(&mut k.dark, [[lo[0], lo[1], zb], [hi[0], hi[1], zb], [h1[0], h1[1], zb], [l1[0], l1[1], zb]], [0.0, 0.0, -1.0]);
        face(&mut k.dark, [[l1[0], l1[1], zb], [h1[0], h1[1], zb], [h1[0], h1[1], -hl], [l1[0], l1[1], -hl]], [-sx * p.sin(), -p.cos(), 0.0]);
    }
    // The ridge: stone pieces saddling the top, either side of the stack.
    let y0 = top - 0.11 * p.tan() + 0.028;
    let poly = [[-0.11, y0], [0.11, y0], [0.04, top + 0.055], [0.0, top + 0.065], [-0.04, top + 0.055]];
    for (from, to) in [(zf, sc[1] + sh2), (sc[1] - sh2, zb)] {
        let n = ((from - to) / 0.45).round().max(1.0) as u32;
        for i in 0..n {
            let (z0, z1) = (from - (from - to) * i as f32 / n as f32 - 0.004, from - (from - to) * (i + 1) as f32 / n as f32 + 0.004);
            let m = b::extrude_axes(&poly, z1, z0, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
            geo::merge(&mut k.cope[(i as usize + seed as usize) % 2], &m);
        }
    }
}

/// The brick stack on the ridge at the back: squat, of large worn bricks
/// in recessed mortar, an oversailing band of two courses under its top
/// course.
fn chimney(k: &mut Kit, seed: u32) {
    let (c, half, y0) = stack();
    let (rows, ch) = (15u32, 0.105);
    for j in 0..rows {
        let h = half + if j + 3 == rows || j + 2 == rows { 0.03 } else { 0.0 };
        let s = 2.0 * h;
        let faces = [
            Frame::wall([c[0] - h, y0, c[1] + h], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            Frame::wall([c[0] + h, y0, c[1] + h], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]),
            Frame::wall([c[0] + h, y0, c[1] - h], [-1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
            Frame::wall([c[0] - h, y0, c[1] - h], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]),
        ];
        for (fi, f) in faces.iter().enumerate() {
            // Stretchers, with a header at each end of every other course.
            let even: &[[f32; 2]] = &[[0.0, 0.333], [0.333, 0.667], [0.667, 1.0]];
            let odd: &[[f32; 2]] = &[[0.0, 0.167], [0.167, 0.5], [0.5, 0.833], [0.833, 1.0]];
            for (bi, u) in (if (j as usize + fi).is_multiple_of(2) { even } else { odd }).iter().enumerate() {
                let id = j * 64 + fi as u32 * 8 + bi as u32;
                let poly = rect([u[0] * s + 0.005, u[1] * s - 0.005], [j as f32 * ch + 0.006, (j + 1) as f32 * ch - 0.006]);
                let cut = Hew { front: sh::range(seed, id, 1, -0.002, 0.003), relief: 0.004, arris: -0.008, back: -0.013, sides: false, cell: 0.5, chip: 1.6 };
                hewn(&mut k.brick[(sh::rnd(seed, id, 2) * 3.0) as usize % 3], f, &poly, cut, seed.wrapping_add(id));
            }
        }
        geo::merge(&mut k.grout, &b::cbox([s - 0.026, ch, s - 0.026], [c[0], y0 + (j as f32 + 0.5) * ch, c[1]]));
    }
}

fn lin(rgb: [u8; 3]) -> [f32; 3] {
    rgb.map(srgb_to_linear)
}

/// The limestone in the colour `rgb` (sRGB): the catalogue's limestone,
/// pitted (small dark hollows a thumb's width apart, `pits`: how many)
/// over a fine grain, mottled with the same stone weathered: `grey` of the
/// way to grey and a shade darker. (Seen from across a yard the recipe draws
/// its pitted stone about a quarter darker than its colour, so the colour
/// is lifted to bring the stone out at `rgb`.)
fn limestone(rgb: [u8; 3], grey: f32, pits: f32, seed: u32) -> Surface {
    let c = lin(rgb).map(|v| (v * 1.2).min(1.0));
    let g = (c[0] + c[1] + c[2]) / 3.0;
    let w = [(c[0] + (g * 1.04 - c[0]) * grey) * 0.9, (c[1] + (g - c[1]) * grey) * 0.9, (c[2] + (g * 0.96 - c[2]) * grey) * 0.9];
    presets::ROCK_LIMESTONE.tint(c).set_colour(1, w).number(2, 0.62).number(3, 0.5).number(7, pits).seed(seed)
}

/// The walling stone's surface in tone `i` (0..7): honey limestone, pale,
/// weathered brown, lichen grey, damp.
pub fn stone_surface(i: usize, seed: u32) -> Surface {
    const TONES: [[u8; 3]; 7] = [[202, 158, 104], [194, 150, 98], [208, 166, 114], [208, 174, 128], [182, 148, 108], [176, 158, 132], [146, 130, 112]];
    limestone(TONES[i.min(6)], 0.3, 0.45, seed.wrapping_add(i as u32))
}

/// The gatehouse built to `seed` ([`SEED`] by default) at mesh density
/// `dens` (1: the High tier).
pub fn parts(seed: u32, dens: f32) -> Vec<Part> {
    let mut k = Kit { fine: dens.clamp(0.4, 1.0), ..Kit::default() };
    let (hw, hl) = (W * 0.5, L * 0.5);
    let lifts = bands(seed ^ 0x6b, 0.0, EAVE, 0.3, 0.44);
    let arch = Arch { c: hl + SIDE_Z, span: SIDE_SPAN, spring: SIDE_SPRING, ring: SIDE_RING };
    gable(&mut k, &Frame::wall([-hw, 0.0, hl], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]), 0, &lifts, seed, seed, true);
    side(&mut k, &Frame::wall([hw, 0.0, hl], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]), 1, &lifts, &[0.305 * L, 0.7 * L], None, seed ^ 0x1234, seed);
    gable(&mut k, &Frame::wall([hw, 0.0, -hl], [-1.0, 0.0, 0.0], [0.0, 0.0, -1.0]), 2, &lifts, seed ^ 0x5bd1, seed, false);
    side(&mut k, &Frame::wall([-hw, 0.0, -hl], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]), 3, &lifts, &[0.7 * L], Some(arch), seed ^ 0x4321, seed);
    passage(&mut k, seed ^ 0x777);
    roof(&mut k, seed ^ 0x2222);
    chimney(&mut k, seed ^ 0x3333);
    let mut out = Vec::new();
    let mut add = |m: Mesh, s: Surface| {
        if !m.indices.is_empty() {
            out.push(Part::surfaced(m, s));
        }
    };
    for (i, m) in k.stone.into_iter().enumerate() {
        add(m, stone_surface(i, seed));
    }
    for (i, (m, c)) in k.dress.into_iter().zip([[204, 166, 118], [198, 160, 112], [196, 164, 122]]).enumerate() {
        add(m, limestone(c, 0.3, 0.2, seed.wrapping_add(10 + i as u32)));
    }
    for (i, (m, c)) in k.cope.into_iter().zip([[186, 160, 124], [176, 156, 126]]).enumerate() {
        add(m, limestone(c, 0.6, 0.12, seed.wrapping_add(60 + i as u32)));
    }
    add(k.mortar, limestone([138, 116, 88], 0.4, 0.0, seed));
    for (i, (m, c)) in k.slate.into_iter().zip([[104, 101, 104], [110, 106, 108], [98, 96, 100]]).enumerate() {
        add(m, presets::ROCK_SLATE.tint(lin(c)).number(2, 0.8).number(4, 0.45).number(5, 0.0).seed(seed.wrapping_add(20 + i as u32)));
    }
    add(k.tail, presets::ROCK_SLATE.tint(lin([140, 134, 130])).number(2, 0.8).number(4, 0.45).number(5, 0.0).seed(seed.wrapping_add(24)));
    for (i, (m, c)) in k.brick.into_iter().zip([[114, 52, 38], [100, 46, 34], [126, 64, 44]]).enumerate() {
        add(m, presets::ROCK_SANDSTONE_RED.tint(lin(c)).number(4, 0.0).seed(seed.wrapping_add(30 + i as u32)));
    }
    add(k.grout, limestone([126, 116, 102], 0.6, 0.0, seed.wrapping_add(33)));
    for (i, (m, c)) in k.pave.into_iter().zip([[140, 128, 116], [124, 114, 104], [152, 140, 128]]).enumerate() {
        add(m, limestone(c, 0.6, 0.3, seed.wrapping_add(40 + i as u32)));
    }
    add(k.dark, presets::ROCK_BASALT.tint(lin([50, 42, 36])).seed(seed));
    for (i, (m, c)) in k.deep.into_iter().zip([[132, 112, 96], [126, 106, 90], [106, 90, 78], [100, 85, 73], [88, 75, 65], [83, 71, 61]]).enumerate() {
        add(m, limestone(c, 0.5, 0.4, seed.wrapping_add(50 + i as u32)));
    }
    add(k.deep_mortar, limestone([62, 52, 42], 0.6, 0.0, seed.wrapping_add(56)));
    for (i, (m, c)) in k.deep_pave.into_iter().zip([[168, 156, 144], [146, 135, 125], [126, 116, 107]]).enumerate() {
        add(m, limestone(c, 0.6, 0.3, seed.wrapping_add(57 + i as u32)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gatehouse_is_whole_and_within_the_budget() {
        let parts = parts(SEED, 1.0);
        let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        println!("{tris} triangles: {:?}", parts.iter().map(|p| p.mesh.triangles()).collect::<Vec<_>>());
        assert!((20_000..100_000).contains(&tris), "{tris} triangles");
        for p in &parts {
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())));
            assert!(p.mesh.indices.iter().all(|i| (*i as usize) < p.mesh.vertices.len()));
        }
        let top = parts.iter().flat_map(|p| p.mesh.vertices.iter()).map(|v| v[1]).fold(0.0f32, f32::max);
        assert!(top > ridge() + 0.8 && top < ridge() + 1.3, "the stack's top at {top}");
        assert_ne!(parts, super::parts(SEED + 1, 1.0), "another seed, another wall");
    }

    #[test]
    fn daylight_falls_through_the_side_arch() {
        // The side arch lies in the bay, clear of the back gable and of the
        // vaulted passage.
        let (lo, hi) = (SIDE_Z - SIDE_SPAN * 0.5, SIDE_Z + SIDE_SPAN * 0.5);
        assert!(lo > T - L * 0.5 && hi < BAY_Z, "the side arch from {lo} to {hi}");
        assert_eq!(depth(1.0 - W * 0.5, SIDE_Z), 0);
        assert_eq!(depth(0.0, 0.0), 2);
    }
}
