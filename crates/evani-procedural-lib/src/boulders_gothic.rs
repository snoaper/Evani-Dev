//! Large boulders, Gothic Hand-Drawn (rocks-large-boulders; Evani.commons
//! column 194): a heap of big broken boulders as its reference draws one.
//! The group stands on the ground round the origin, its front to +z.
//!
//! The heap: a tall slab at the back with a lower shoulder on its left, a
//! second big slab leaning against it on the right, a squat block in front
//! on the left, a long low slab in front on the right with a cluster of
//! pale crystals growing out of the seam above it, three small blocks round
//! the foot and a ring of rubble on the ground.
//!
//! Every boulder is hewn, not blown up: a box cut again and again by flat
//! planes (each plane tangent to the stone as it is at that cut, sunk a
//! seeded depth into it), so each one is a convex block of big flat broken
//! faces with crisp arrises, the way the reference's slabs are drawn; the
//! ground is the last cut. The engine's ink outline finds those edges.
//!
//! The style is in the shapes and the tones: each face is laid in one of four
//! near tones of a cold blue-grey by how it faces the studio's key light
//! (the shade side, the faces, the lit faces, the tops), and the hand's marks
//! are real, thin geometry on the faces: dark hatching down each face
//! (closer on the shade side), dark cracks that break the faces into plates,
//! pale rubbed strokes under the lit arrises, small dark pits, pale lichen
//! in clusters on the tops, pale blue quartz veins slanting across the big
//! slabs (each vein the line where one plane meets the stone's faces) and
//! short dark strokes on the ground round the foot. In a game without the
//! recipe stage the painted parts draw flat in their tones.
//!
//! Written fresh for Evani.Dev. The plane-cut hewing is the long-standing
//! way of making faceted rock (a convex block clipped by tangent planes);
//! the face, stroke and wash helpers are this library's Gothic wall's
//! (column 175), copied so the module stands alone.
//!
//! `photoreal` 1 gives the plain boulder (the asset before this column) at
//! its own defaults instead.

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, ParamSpec as P, Part, Values, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the tallest boulder's height (m), the rock's colour
/// (linear) and the veins' and crystals' colour.
pub const SIZE: f32 = 3.0;
pub const COLOR: V3 = [0.07, 0.076, 0.104];
pub const VEIN: V3 = [0.3, 0.48, 0.78];

pub const PARAMS: [P; 9] = [
    P::num("size", SIZE, 1.0, 15.0).unit("m").describe("The tallest boulder's height (m); the heap is about one and a half times as wide"),
    P::num("roughness", 0.5, 0.0, 1.0).describe("Smooth to craggy: how deep the broken facets cut into each boulder"),
    P::color("color", COLOR).describe("Rock colour"),
    P::color("vein", VEIN).describe("The quartz veins' and the crystals' colour"),
    P::num("veins", 1.0, 0.0, 2.0).describe("Pale quartz veins across the big slabs and the crystal cluster (0: none)"),
    P::num("lichen", 1.0, 0.0, 2.0).describe("Pale lichen on the tops (0: none)"),
    P::num("rubble", 1.0, 0.0, 2.0).describe("Broken stones round the foot (0: none)"),
    P::num("hatch", 1.0, 0.0, 2.0).describe("The ink: hatching, cracks and pits drawn on the faces (0: none)"),
    P::num("photoreal", 0.0, 0.0, 1.0).step(1.0).describe("1: the plain boulder (its own defaults) instead of the Gothic drawing"),
];

/// The plain boulder's own params (the asset before column 194).
const PLAIN: [P; 3] = [P::num("size", 3.0, 1.0, 15.0), P::num("roughness", 0.5, 0.0, 1.0), P::color("color", [0.32, 0.3, 0.27])];

/// The ink of cracks and ground strokes, the hatching's ink and the pale
/// lichen.
const INK: V3 = [0.006, 0.007, 0.011];
const HATCH: V3 = [0.022, 0.025, 0.037];
const LICHEN: V3 = [0.4, 0.43, 0.5];
/// The stone's four tones over its colour (shade side, faces, lit faces,
/// tops) and the pale rubbed strokes over it.
pub const STONES: [f32; 4] = [0.5, 0.85, 1.1, 1.5];
const RUBBED: f32 = 3.2;
/// How far a mark stands off its face (in heap units: 1 is the size).
const LIFT: f32 = 0.0012;
/// The studio's key light (from above on the left, in front), for the
/// tones.
const KEY: V3 = [-0.45, 0.8, 0.4];
const UP: V3 = [0.0, 1.0, 0.0];
const X: V3 = [1.0, 0.0, 0.0];

/// The meshes the heap is laid into, by tone.
#[derive(Default)]
struct Kit {
    /// Dark ink: cracks and the strokes on the ground.
    ink: MeshBuilder,
    /// The hatching and pits.
    hatch: MeshBuilder,
    /// The stone in its four tones.
    stone: [MeshBuilder; 4],
    /// Pale rubbed strokes under the lit arrises.
    rub: MeshBuilder,
    lichen: MeshBuilder,
    /// The veins and the crystals' shaded faces; their pale cores and lit
    /// faces.
    vein: MeshBuilder,
    core: MeshBuilder,
    /// The mesh density and the marks' amounts: hatching, lichen, veins.
    d: f32,
    hatching: f32,
    moss: f32,
    veins: f32,
}

/// How many meshes the heap is laid into.
pub const PARTS: usize = 10;

impl Kit {
    fn parts(self) -> [MeshBuilder; PARTS] {
        let [s0, s1, s2, s3] = self.stone;
        [self.ink, self.hatch, s0, s1, s2, s3, self.rub, self.lichen, self.vein, self.core]
    }
}

fn add(a: V3, c: V3) -> V3 {
    [a[0] + c[0], a[1] + c[1], a[2] + c[2]]
}

fn sub(a: V3, c: V3) -> V3 {
    [a[0] - c[0], a[1] - c[1], a[2] - c[2]]
}

fn mul(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn cross(a: V3, c: V3) -> V3 {
    [a[1] * c[2] - a[2] * c[1], a[2] * c[0] - a[0] * c[2], a[0] * c[1] - a[1] * c[0]]
}

fn dot(a: V3, c: V3) -> f32 {
    a[0] * c[0] + a[1] * c[1] + a[2] * c[2]
}

fn tint(c: V3, k: f32) -> V3 {
    [c[0] * k, c[1] * k, c[2] * k]
}

fn mean(pts: &[V3]) -> V3 {
    let n = pts.len().max(1) as f32;
    mul(pts.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / n)
}

fn len(a: V3) -> f32 {
    dot(a, a).sqrt()
}

/// A polygon's area-weighted normal (Newell's method; its length is twice
/// the area).
fn newell(pts: &[V3]) -> V3 {
    let mut n = [0.0f32; 3];
    for (i, p) in pts.iter().enumerate() {
        let q = pts[(i + 1) % pts.len()];
        n[0] += (p[1] - q[1]) * (p[2] + q[2]);
        n[1] += (p[2] - q[2]) * (p[0] + q[0]);
        n[2] += (p[0] - q[0]) * (p[1] + q[1]);
    }
    n
}

/// A flat polygon (a fan from its first point), its normal away from
/// `inside`.
fn face(m: &mut MeshBuilder, pts: &[V3], inside: V3) {
    if pts.len() < 3 {
        return;
    }
    let n = newell(pts);
    if dot(n, n) < 1e-16 {
        return;
    }
    let mut n = normalize(n);
    if dot(n, sub(mean(pts), inside)) < 0.0 {
        n = mul(n, -1.0);
    }
    let base = m.vertex(pts[0], n);
    for p in &pts[1..] {
        m.vertex(*p, n);
    }
    for i in 1..pts.len() as u32 - 1 {
        m.tri(base, base + i, base + i + 1);
    }
}

/// A flat frame on a face: the point (u, v) is `o` + u·`u` + v·`v`, `n` out
/// of it.
#[derive(Clone, Copy)]
struct Frame {
    o: V3,
    u: V3,
    v: V3,
    n: V3,
}

impl Frame {
    fn at(&self, p: P2) -> V3 {
        add(self.o, add(mul(self.u, p[0]), mul(self.v, p[1])))
    }

    fn all(&self, ps: &[P2]) -> Vec<V3> {
        ps.iter().map(|p| self.at(*p)).collect()
    }

    fn lift(&self, h: f32) -> Self {
        Self { o: add(self.o, mul(self.n, h)), ..*self }
    }

    /// The frame on a face through `o` with outward normal `n`: u level
    /// along the face (or along x on a level face), v up the face.
    fn on(o: V3, n: V3) -> Self {
        let u = if n[1].abs() > 0.95 { normalize(cross(n, [0.0, 0.0, 1.0])) } else { normalize(cross(UP, n)) };
        let v = cross(n, u);
        Self { o, u, v, n }
    }

    fn flat(&self, p: V3) -> P2 {
        let d = sub(p, self.o);
        [dot(d, self.u), dot(d, self.v)]
    }
}

/// A pen or brush stroke: a thin lens from `a` to `c` on frame `f`, `w`
/// wide at its middle.
fn stroke(m: &mut MeshBuilder, f: &Frame, a: P2, c: P2, w: f32) {
    let mid = [(a[0] + c[0]) * 0.5, (a[1] + c[1]) * 0.5];
    let (dx, dy) = (c[0] - a[0], c[1] - a[1]);
    let l = (dx * dx + dy * dy).sqrt().max(1e-6);
    let off = [-dy / l * w * 0.5, dx / l * w * 0.5];
    let q = |t: f32, k: f32| [a[0] + dx * t + off[0] * k, a[1] + dy * t + off[1] * k];
    let pts = f.all(&[a, q(0.3, -1.0), [mid[0] - off[0], mid[1] - off[1]], q(0.7, -1.0), c, q(0.7, 1.0), [mid[0] + off[0], mid[1] + off[1]], q(0.3, 1.0)]);
    face(m, &pts, sub(f.o, f.n));
}

/// A small flat blob of `k` points round `c` on frame `f`, its radius
/// jittered by the seed.
fn blob(m: &mut MeshBuilder, f: &Frame, c: P2, r: f32, k: u32, seed: u32, id: u32) {
    let pts: Vec<P2> = (0..k)
        .map(|i| {
            let a = i as f32 / k as f32 * sh::TAU;
            let rr = r * sh::range(seed, id.wrapping_mul(31).wrapping_add(i), 5, 0.6, 1.0);
            [c[0] + rr * a.cos(), c[1] + rr * a.sin()]
        })
        .collect();
    face(m, &f.all(&pts), sub(f.o, f.n));
}

/// A convex polygon in a frame's plane (its points round its middle, which
/// is inside it): is `p` at least `margin` inside every edge?
fn inside(poly: &[P2], p: P2, margin: f32) -> bool {
    edges(poly).all(|(a, n)| (p[0] - a[0]) * n[0] + (p[1] - a[1]) * n[1] >= margin)
}

/// Each edge of a convex polygon round the origin: a point on it and its
/// unit normal pointing in.
fn edges(poly: &[P2]) -> impl Iterator<Item = (P2, P2)> + '_ {
    (0..poly.len()).filter_map(move |i| {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = (dx * dx + dy * dy).sqrt();
        if l < 1e-7 {
            return None;
        }
        let mut n = [-dy / l, dx / l];
        if -a[0] * n[0] - a[1] * n[1] < 0.0 {
            n = [-n[0], -n[1]];
        }
        Some((a, n))
    })
}

/// The part of the segment `a`-`c` at least `margin` inside a convex
/// polygon round the origin (Cyrus-Beck).
fn clip(poly: &[P2], a: P2, c: P2, margin: f32) -> Option<(P2, P2)> {
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    let dv = [c[0] - a[0], c[1] - a[1]];
    for (e, n) in edges(poly) {
        let num = (a[0] - e[0]) * n[0] + (a[1] - e[1]) * n[1] - margin;
        let den = dv[0] * n[0] + dv[1] * n[1];
        if den.abs() < 1e-9 {
            if num < 0.0 {
                return None;
            }
        } else {
            let t = -num / den;
            if den > 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
        }
        if t0 > t1 {
            return None;
        }
    }
    Some(([a[0] + dv[0] * t0, a[1] + dv[1] * t0], [a[0] + dv[0] * t1, a[1] + dv[1] * t1]))
}

/// Points closer than this are one (heap units).
const EPS: f32 = 1e-5;

/// A convex block as its faces (each a loop of points).
#[derive(Clone, Debug)]
struct Solid {
    faces: Vec<Vec<V3>>,
}

impl Solid {
    /// A box of half sizes `h` round the origin.
    fn cuboid(h: V3) -> Self {
        let c = |i: u32| [if i & 1 == 0 { -h[0] } else { h[0] }, if i & 2 == 0 { -h[1] } else { h[1] }, if i & 4 == 0 { -h[2] } else { h[2] }];
        let quad = |a: u32, b: u32, d: u32, e: u32| vec![c(a), c(b), c(d), c(e)];
        Self { faces: vec![quad(0, 1, 3, 2), quad(4, 6, 7, 5), quad(0, 4, 5, 1), quad(2, 3, 7, 6), quad(0, 2, 6, 4), quad(1, 5, 7, 3)] }
    }

    fn centre(&self) -> V3 {
        let pts: Vec<V3> = self.faces.iter().flatten().copied().collect();
        mean(&pts)
    }

    /// How far the block reaches along `n`.
    fn support(&self, n: V3) -> f32 {
        self.faces.iter().flatten().map(|p| dot(*p, n)).fold(f32::MIN, f32::max)
    }

    /// Cuts the block by a plane, keeping the side where p·`n` <= `d`.
    fn cut(&mut self, n: V3, d: f32) {
        if d >= self.support(n) - EPS || d <= -self.support(mul(n, -1.0)) + EPS {
            return;
        }
        let mut faces = Vec::with_capacity(self.faces.len() + 1);
        let mut cap: Vec<V3> = Vec::new();
        for f in &self.faces {
            let mut out: Vec<V3> = Vec::with_capacity(f.len() + 1);
            for i in 0..f.len() {
                let (a, b) = (f[i], f[(i + 1) % f.len()]);
                let (da, db) = (dot(a, n) - d, dot(b, n) - d);
                if da <= 0.0 {
                    out.push(a);
                }
                if (da <= 0.0) != (db <= 0.0) {
                    let t = da / (da - db);
                    let p = add(a, mul(sub(b, a), t));
                    out.push(p);
                    cap.push(p);
                }
            }
            let out = unique(out);
            if out.len() >= 3 {
                faces.push(out);
            }
        }
        let mut cap = unique_all(cap);
        if cap.len() >= 3 {
            let c = mean(&cap);
            let u = normalize(sub(cap[0], c));
            let v = cross(n, u);
            cap.sort_by(|p, q| {
                let (a, b) = (sub(*p, c), sub(*q, c));
                dot(a, v).atan2(dot(a, u)).total_cmp(&dot(b, v).atan2(dot(b, u)))
            });
            faces.push(cap);
        }
        if faces.len() >= 4 {
            self.faces = faces;
        }
    }

    fn map(&mut self, f: impl Fn(V3) -> V3) {
        for face in &mut self.faces {
            for p in face.iter_mut() {
                *p = f(*p);
            }
        }
    }

    /// The top of the block over (x, z), if it stands there.
    fn top(&self, x: f32, z: f32) -> Option<f32> {
        let c = self.centre();
        let (mut lo, mut hi) = (f32::MIN, f32::MAX);
        for f in &self.faces {
            let mut n = newell(f);
            if dot(n, sub(mean(f), c)) < 0.0 {
                n = mul(n, -1.0);
            }
            let l = len(n);
            // A sliver's direction is noise: the faces round it bound the
            // block there.
            if l < 1e-6 {
                continue;
            }
            let n = mul(n, 1.0 / l);
            let k = dot(n, f[0]) - n[0] * x - n[2] * z;
            if n[1] > 1e-4 {
                hi = hi.min(k / n[1]);
            } else if n[1] < -1e-4 {
                lo = lo.max(k / n[1]);
            } else if k < 0.0 {
                return None;
            }
        }
        (hi > lo && hi < f32::MAX).then_some(hi)
    }
}

/// A loop without its repeated points.
fn unique(pts: Vec<V3>) -> Vec<V3> {
    let mut out: Vec<V3> = Vec::with_capacity(pts.len());
    for p in pts {
        if out.last().is_none_or(|q| len(sub(p, *q)) > EPS) {
            out.push(p);
        }
    }
    while out.len() > 1 && out.first().zip(out.last()).is_some_and(|(a, b)| len(sub(*a, *b)) <= EPS) {
        out.pop();
    }
    out
}

/// Points without any repeated one.
fn unique_all(pts: Vec<V3>) -> Vec<V3> {
    let mut out: Vec<V3> = Vec::with_capacity(pts.len());
    for p in pts {
        if out.iter().all(|q| len(sub(p, *q)) > EPS) {
            out.push(p);
        }
    }
    out
}

/// Turns a point by `roll` round z, `pitch` round x and `yaw` round y.
fn turn(p: V3, yaw: f32, pitch: f32, roll: f32) -> V3 {
    let (s, c) = roll.sin_cos();
    let p = [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]];
    let (s, c) = pitch.sin_cos();
    let p = [p[0], p[1] * c - p[2] * s, p[1] * s + p[2] * c];
    let (s, c) = yaw.sin_cos();
    [p[0] * c + p[2] * s, p[1], -p[0] * s + p[2] * c]
}

/// One boulder of the heap: where it stands, its half sizes, its turns
/// (yaw, pitch, roll), how many planes hew it and whether its faces carry
/// veins (a plane's slant, or none).
struct Stone {
    at: V3,
    half: V3,
    turn: V3,
    cuts: u32,
    vein: Option<V3>,
}

/// The heap at size 1, as the reference lays it out.
const HEAP: [Stone; 8] = [
    // The tall slab at the back, its top falling to the right and the front.
    Stone { at: [-0.06, 0.5, -0.26], half: [0.42, 0.52, 0.32], turn: [0.18, -0.06, -0.1], cuts: 16, vein: Some([0.5, 1.0, 0.32]) },
    // Its lower shoulder on the left.
    Stone { at: [-0.44, 0.34, -0.14], half: [0.25, 0.36, 0.27], turn: [-0.22, 0.04, 0.18], cuts: 12, vein: None },
    // The big slab leaning in on the right, highest at its right end.
    Stone { at: [0.32, 0.36, -0.02], half: [0.36, 0.41, 0.27], turn: [-0.38, 0.1, 0.2], cuts: 15, vein: Some([-0.35, 1.0, 0.45]) },
    // The squat block in front on the left.
    Stone { at: [-0.42, 0.2, 0.24], half: [0.28, 0.22, 0.25], turn: [0.32, -0.04, 0.1], cuts: 13, vein: Some([0.8, 1.0, -0.2]) },
    // The long low slab in front on the right.
    Stone { at: [0.27, 0.15, 0.36], half: [0.38, 0.16, 0.19], turn: [-0.16, 0.05, -0.07], cuts: 13, vein: None },
    // The small blocks: far right, front middle and right in front.
    Stone { at: [0.74, 0.13, 0.08], half: [0.14, 0.15, 0.15], turn: [0.5, 0.0, -0.15], cuts: 9, vein: None },
    Stone { at: [-0.06, 0.08, 0.6], half: [0.17, 0.1, 0.12], turn: [0.26, 0.05, 0.06], cuts: 9, vein: None },
    Stone { at: [0.62, 0.08, 0.44], half: [0.15, 0.09, 0.12], turn: [-0.4, 0.0, 0.08], cuts: 8, vein: None },
];

/// The long slab that the crystals grow out of the seam above.
const CRADLE: usize = 4;

/// Hews block `id` of the heap: the box cut by `cuts` planes, each tangent
/// to the block as it is and sunk a seeded share of its depth into it,
/// turned and set in place, the ground the last cut.
fn hew(st: &Stone, rough: f32, seed: u32, id: u32) -> Solid {
    let j = |k: u32, a: f32, b: f32| sh::range(seed, id * 7 + 1, k, a, b);
    let half = [st.half[0] * j(1, 0.92, 1.08), st.half[1] * j(2, 0.94, 1.06), st.half[2] * j(3, 0.92, 1.08)];
    let mut s = Solid::cuboid(half);
    for i in 0..st.cuts + 8 {
        let k = id * 97 + i;
        // A direction on the sphere, never straight down (the ground cuts
        // the foot).
        let y = sh::range(seed, k, 11, -0.3, 0.95);
        let a = sh::range(seed, k, 12, 0.0, sh::TAU);
        let r = (1.0 - y * y).max(0.0).sqrt();
        let n = [r * a.cos(), y, r * a.sin()];
        let (hi, lo) = (s.support(n), -s.support(mul(n, -1.0)));
        let depth = sh::range(seed, k, 13, 0.05, 0.1 + 0.24 * rough);
        s.cut(n, hi - depth * (hi - lo));
    }
    let [yaw, pitch, roll] = st.turn;
    let yaw = yaw + j(4, -0.08, 0.08);
    s.map(|p| add(turn(p, yaw, pitch, roll), st.at));
    s.cut([0.0, -1.0, 0.0], 0.0);
    s
}

/// A face's tone by how it faces the key light: 0 the shade side, 1 the
/// faces, 2 the lit faces, 3 the tops.
fn tone(n: V3) -> usize {
    let lit = dot(n, normalize(KEY));
    if n[1] > 0.62 {
        3
    } else if lit > 0.42 {
        2
    } else if lit > -0.05 {
        1
    } else {
        0
    }
}

/// Lays a solid's faces into the kit by tone, with the hand's marks on
/// them when `marks`.
fn lay(k: &mut Kit, s: &Solid, seed: u32, id: u32, marks: bool) {
    let c = s.centre();
    for (fi, f) in s.faces.iter().enumerate() {
        let mut n = newell(f);
        if dot(n, sub(mean(f), c)) < 0.0 {
            n = mul(n, -1.0);
        }
        let area = len(n) * 0.5;
        if area < 1e-9 {
            continue;
        }
        let n = normalize(n);
        let t = tone(n);
        face(&mut k.stone[t], f, c);
        // No marks under the stone or on a sliver.
        if marks && n[1] > -0.5 && area > 4e-4 {
            draw(k, f, n, area, t, seed, id.wrapping_mul(131).wrapping_add(fi as u32));
        }
    }
}

/// The hand's marks on one face.
fn draw(k: &mut Kit, f: &[V3], n: V3, area: f32, t: usize, seed: u32, id: u32) {
    let fr = Frame::on(mean(f), n).lift(LIFT);
    let poly: Vec<P2> = f.iter().map(|p| fr.flat(*p)).collect();
    let reach = poly.iter().map(|p| (p[0] * p[0] + p[1] * p[1]).sqrt()).fold(0.0f32, f32::max);
    let d = k.d;
    // Hatching: lines down the face, a little aslant, closer on the shade
    // side, broken into dashes.
    if k.hatching > 0.0 {
        let gap = [0.011, 0.016, 0.026, 0.05][t] / (k.hatching * d.sqrt()).max(0.05);
        // Along the face's longest edge, as a hand follows the facet.
        let mut b = 0.0f32;
        let mut most = 0.0f32;
        for (i, w) in poly.iter().enumerate() {
            let e = poly[(i + 1) % poly.len()];
            let l = (e[0] - w[0]).hypot(e[1] - w[1]);
            if l > most {
                most = l;
                b = (e[1] - w[1]).atan2(e[0] - w[0]);
            }
        }
        let a = b + std::f32::consts::FRAC_PI_2 + sh::range(seed, id, 1, -0.18, 0.18);
        let (dir, across) = ([a.sin(), -a.cos()], [a.cos(), a.sin()]);
        let mut off = -reach + gap * sh::rnd(seed, id, 2);
        let mut i = 0u32;
        while off < reach && i < 400 {
            let o = [across[0] * off, across[1] * off];
            let (p, q) = ([o[0] - dir[0] * reach, o[1] - dir[1] * reach], [o[0] + dir[0] * reach, o[1] + dir[1] * reach]);
            if let Some((p, q)) = clip(&poly, p, q, 0.008) {
                let l = ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)).sqrt();
                let mut s = sh::range(seed, id ^ 0x55, i, 0.0, 0.05);
                let mut j = 0u32;
                while s < l && j < 40 {
                    let dash = sh::range(seed, id.wrapping_add(i * 41 + j), 3, 0.018, 0.06);
                    let e = (s + dash).min(l);
                    if e - s > 0.01 {
                        let at = |u: f32| [p[0] + (q[0] - p[0]) * u / l, p[1] + (q[1] - p[1]) * u / l];
                        stroke(&mut k.hatch, &fr, at(s), at(e), sh::range(seed, id.wrapping_add(i * 41 + j), 4, 0.0018, 0.0032));
                    }
                    s = e + sh::range(seed, id.wrapping_add(i * 41 + j), 5, 0.008, 0.03);
                    j += 1;
                }
            }
            off += gap * sh::range(seed, id.wrapping_add(i), 6, 0.75, 1.25);
            i += 1;
        }
        // Cracks: zigzags across the bigger faces, breaking them into
        // plates.
        let cracks = ((area * 16.0 * k.hatching).min(6.0) + sh::rnd(seed, id, 7) - 0.3).floor().max(0.0) as u32;
        for c in 0..cracks {
            let kc = id.wrapping_mul(13).wrapping_add(c);
            let mut p = [sh::range(seed, kc, 8, -0.5, 0.5) * reach, sh::range(seed, kc, 9, -0.5, 0.5) * reach];
            let mut a = sh::range(seed, kc, 10, 0.0, sh::TAU);
            for s in 0..9u32 {
                a += sh::range(seed, kc, 20 + s, -0.6, 0.6);
                let step = sh::range(seed, kc, 30 + s, 0.03, 0.08);
                let q = [p[0] + a.cos() * step, p[1] + a.sin() * step];
                if let Some((x, y)) = clip(&poly, p, q, 0.006) {
                    stroke(&mut k.ink, &fr.lift(LIFT), x, y, sh::range(seed, kc, 40 + s, 0.006, 0.011));
                }
                p = q;
            }
        }
        // Pits: small dark flecks.
        let pits = (area * 70.0 * d * k.hatching) as u32;
        for i in 0..pits.min(60) {
            let p = [sh::range(seed, id, 100 + i, -1.0, 1.0) * reach, sh::range(seed, id, 200 + i, -1.0, 1.0) * reach];
            if inside(&poly, p, 0.012) {
                blob(&mut k.hatch, &fr, p, sh::range(seed, id, 300 + i, 0.003, 0.007), 4, seed, id.wrapping_add(i));
            }
        }
    }
    // Pale rubbed strokes just inside the lit faces' upper edges.
    if t >= 2 {
        for (i, w) in poly.iter().enumerate() {
            let e = poly[(i + 1) % poly.len()];
            let (dx, dy) = (e[0] - w[0], e[1] - w[1]);
            let l = (dx * dx + dy * dy).sqrt();
            if l < 0.08 || (w[1] + e[1]) * 0.5 < 0.0 {
                continue;
            }
            let ni = [-dy / l, dx / l];
            let ni = if -w[0] * ni[0] - w[1] * ni[1] < 0.0 { [-ni[0], -ni[1]] } else { ni };
            let inset = 0.012;
            let a = sh::range(seed, id.wrapping_add(i as u32), 50, 0.08, 0.3);
            let b = sh::range(seed, id.wrapping_add(i as u32), 51, 0.62, 0.92);
            let at = |u: f32| [w[0] + dx * u + ni[0] * inset, w[1] + dy * u + ni[1] * inset];
            if let Some((p, q)) = clip(&poly, at(a), at(b), 0.004) {
                stroke(&mut k.rub, &fr.lift(LIFT * 1.5), p, q, 0.006);
            }
        }
    }
    // Lichen: pale clusters on the tops and the upward faces.
    if k.moss > 0.0 && (n[1] > 0.2 || sh::rnd(seed, id, 60) < 0.4) {
        let clusters = (area * 40.0 * k.moss * n[1].max(0.35) + sh::rnd(seed, id, 61)).floor() as u32;
        for c in 0..clusters.min(16) {
            let kc = id.wrapping_mul(17).wrapping_add(c);
            let r = sh::range(seed, kc, 62, 0.022, 0.07);
            let at = [sh::range(seed, kc, 63, -0.8, 0.8) * reach, sh::range(seed, kc, 64, -0.8, 0.8) * reach];
            if !inside(&poly, at, r) {
                continue;
            }
            blob(&mut k.lichen, &fr.lift(LIFT * 0.5), at, r, 9, seed, kc);
            for s in 0..6u32 {
                let a = sh::range(seed, kc, 70 + s, 0.0, sh::TAU);
                let dd = r * sh::range(seed, kc, 80 + s, 0.7, 1.7);
                let p = [at[0] + a.cos() * dd, at[1] + a.sin() * dd];
                let rr = r * sh::range(seed, kc, 90 + s, 0.25, 0.55);
                if inside(&poly, p, rr) {
                    blob(&mut k.lichen, &fr.lift(LIFT * 0.5), p, rr, 6, seed, kc.wrapping_add(s + 1));
                }
            }
        }
    }
}

/// A quartz vein: where the plane through `at` with normal `n` meets the
/// solid's faces, a pale band with a paler core, its edges wavering.
fn vein(k: &mut Kit, s: &Solid, plane: V3, at: V3, seed: u32, id: u32) {
    let n = normalize(plane);
    let d = dot(n, at);
    let c = s.centre();
    let w0 = 0.017 * k.veins.sqrt();
    for (fi, f) in s.faces.iter().enumerate() {
        let mut fnrm = newell(f);
        if dot(fnrm, sub(mean(f), c)) < 0.0 {
            fnrm = mul(fnrm, -1.0);
        }
        if len(fnrm) < 1e-8 {
            continue;
        }
        let fnrm = normalize(fnrm);
        if fnrm[1] < -0.5 {
            continue;
        }
        let mut hits: Vec<V3> = Vec::new();
        for i in 0..f.len() {
            let (a, b) = (f[i], f[(i + 1) % f.len()]);
            let (da, db) = (dot(a, n) - d, dot(b, n) - d);
            if (da <= 0.0) != (db <= 0.0) {
                hits.push(add(a, mul(sub(b, a), da / (da - db))));
            }
        }
        let [p, q] = match hits.as_slice() {
            [p, q, ..] => [*p, *q],
            _ => continue,
        };
        let fr = Frame::on(mean(f), fnrm);
        let poly: Vec<P2> = f.iter().map(|x| fr.flat(*x)).collect();
        let Some((p, q)) = clip(&poly, fr.flat(p), fr.flat(q), w0 * 0.6) else { continue };
        let l = ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)).sqrt();
        if l < 0.02 {
            continue;
        }
        let steps = ((l / 0.03).ceil() as u32).clamp(2, 40);
        let side = [-(q[1] - p[1]) / l, (q[0] - p[0]) / l];
        let kid = id.wrapping_mul(53).wrapping_add(fi as u32);
        let wob = |i: u32| sh::range(seed, kid, 100 + i, -0.006, 0.006);
        let width = |i: u32| w0 * sh::range(seed, kid, 200 + i, 0.45, 1.1);
        for (m, lift, share) in [(&mut k.vein, 2.0, 1.0), (&mut k.core, 3.0, 0.35)] {
            let fl = fr.lift(LIFT * lift);
            for i in 0..steps {
                let (u0, u1) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
                let mid = |u: f32, j: u32| {
                    let o = wob(j);
                    [p[0] + (q[0] - p[0]) * u + side[0] * o, p[1] + (q[1] - p[1]) * u + side[1] * o]
                };
                let (a, b) = (mid(u0, i), mid(u1, i + 1));
                let (wa, wb) = (width(i) * share * 0.5, width(i + 1) * share * 0.5);
                let pts = [
                    [a[0] - side[0] * wa, a[1] - side[1] * wa],
                    [b[0] - side[0] * wb, b[1] - side[1] * wb],
                    [b[0] + side[0] * wb, b[1] + side[1] * wb],
                    [a[0] + side[0] * wa, a[1] + side[1] * wa],
                ];
                face(m, &fl.all(&pts), sub(fl.o, fl.n));
            }
        }
    }
}

/// The cluster of crystals growing out of the seam above the long slab at
/// `at`: six-sided prisms with pointed tips, fanned up and out to the front
/// and left; their faces towards the light pale, the others the vein's
/// blue.
fn crystals(k: &mut Kit, at: V3, seed: u32) {
    let key = normalize(KEY);
    let n = (7.0 * k.veins.min(1.4)).round() as u32;
    for i in 0..n {
        let a = sh::range(seed, i, 1, -1.2, 1.6);
        let lean = sh::range(seed, i, 2, 0.25, 0.75);
        let axis = normalize([-a.cos() * lean, 1.0, a.sin().abs() * lean + 0.25]);
        let l = sh::range(seed, i, 3, 0.11, 0.25) * if i == 0 { 1.25 } else { 1.0 };
        let r = sh::range(seed, i, 4, 0.017, 0.029);
        let base = add(at, [sh::range(seed, i, 5, -0.03, 0.03), -0.05, sh::range(seed, i, 6, -0.015, 0.015)]);
        let u = normalize(cross(axis, X));
        let v = cross(axis, u);
        let ring = |h: f32, rr: f32| -> Vec<V3> {
            (0..6).map(|j| {
                let t = j as f32 / 6.0 * sh::TAU + 0.3;
                add(add(base, mul(axis, h)), add(mul(u, rr * t.cos()), mul(v, rr * t.sin())))
            }).collect()
        };
        let (lo, hi) = (ring(0.0, r), ring(l * 0.78, r));
        let tip = add(base, mul(axis, l));
        let mid = add(base, mul(axis, l * 0.5));
        for j in 0..6 {
            let j1 = (j + 1) % 6;
            for pts in [vec![lo[j], lo[j1], hi[j1], hi[j]], vec![hi[j], hi[j1], tip]] {
                let nn = newell(&pts);
                let lit = dot(nn, sub(mean(&pts), mid)).signum() * dot(normalize(nn), key);
                let m = if lit > -0.2 { &mut k.core } else { &mut k.vein };
                face(m, &pts, mid);
            }
        }
    }
}

/// Short dark strokes on the ground round the foot, outside every block.
fn ground(k: &mut Kit, solids: &[Solid], seed: u32) {
    let fr = Frame { o: [0.0, LIFT, 0.0], u: X, v: [0.0, 0.0, 1.0], n: UP };
    let n = (90.0 * k.d * k.hatching).round() as u32;
    for i in 0..n {
        let a = sh::range(seed, i, 1, 0.0, sh::TAU);
        let r = sh::range(seed, i, 2, 0.8, 1.12);
        let c = [0.06 + a.cos() * 0.86 * r, 0.14 + a.sin() * 0.6 * r];
        if solids.iter().any(|s| s.top(c[0], c[1]).is_some()) {
            continue;
        }
        let ang = sh::range(seed, i, 3, -0.25, 0.25);
        let l = sh::range(seed, i, 4, 0.03, 0.09);
        let d = [ang.cos() * l * 0.5, ang.sin() * l * 0.5];
        stroke(&mut k.ink, &fr, [c[0] - d[0], c[1] - d[1]], [c[0] + d[0], c[1] + d[1]], sh::range(seed, i, 5, 0.003, 0.006));
    }
}

/// The rubble round the foot: small hewn stones in a ring, each where no
/// boulder stands.
fn rubble(k: &mut Kit, solids: &[Solid], amount: f32, rough: f32, seed: u32) {
    let n = (44.0 * amount * k.d.max(0.4)).round() as u32;
    for i in 0..n {
        let big = i % 7 == 0;
        let s0 = if big { sh::range(seed, i, 1, 0.07, 0.12) } else { sh::range(seed, i, 1, 0.018, 0.055) };
        let a = sh::range(seed, i, 2, 0.0, sh::TAU);
        let mut r = sh::range(seed, i, 3, 0.74, 1.0);
        let mut spot = None;
        for _ in 0..4 {
            let c = [0.06 + a.cos() * 0.86 * r, 0.14 + a.sin() * 0.6 * r];
            if solids.iter().all(|s| s.top(c[0], c[1]).is_none_or(|y| y < s0 * 0.3)) {
                spot = Some(c);
                break;
            }
            r += 0.08;
        }
        let Some(c) = spot else { continue };
        let st = Stone { at: [c[0], s0 * 0.28, c[1]], half: [s0, s0 * 0.62, s0 * 0.8], turn: [sh::range(seed, i, 4, 0.0, sh::TAU), sh::range(seed, i, 5, -0.2, 0.2), sh::range(seed, i, 6, -0.25, 0.25)], cuts: 6, vein: None };
        let s = hew(&st, rough.max(0.4), seed ^ 0x2545_f491, 100 + i);
        lay(k, &s, seed, 5000 + i, false);
    }
}

/// A painted tone `rgb`: the catalogue's layered concrete surface, aged
/// and tinted, so it draws as a matt wash with a soft mottle and a fine
/// grain (the Gothic wall's, column 175; `rough` is how far the cast
/// shows).
fn wash(rgb: V3, rough: f32, seed: u32) -> Surface {
    surface::concrete_preset(presets::CONCRETE_SMOOTH, 2)
        .tint(rgb)
        .extras(32)
        .set_colour(1, [rgb[0] * 0.7, rgb[1] * 0.71, rgb[2] * 0.76])
        .set_colour(2, [rgb[0] * 1.4, rgb[1] * 1.42, rgb[2] * 1.45])
        .number(0, 0.9)
        .number(1, 0.45)
        .number(2, 0.35)
        .number(5, 0.3)
        .number(6, 0.45)
        .number(7, 0.1)
        .number(8, rough)
        .number(9, 0.45)
        .seed(seed)
        .scale(0.6)
}

fn done(m: MeshBuilder) -> Mesh {
    let mut m = m.finish();
    sh::fix_winding(&mut m);
    m
}

/// The plain boulder (the asset before column 194): a big noise-pushed
/// rock with two smaller ones settled against it.
fn plain(v: &Values, s: u32) -> Output {
    let k = v.f("size");
    let mut m = sh::rock([k, k * 0.72, k * 0.9], s, v.f("roughness"), false);
    for i in 0..2u32 {
        let a = sh::range(s, i, 4, 0.0, sh::TAU);
        let r = sh::rock([k * 0.35, k * 0.25, k * 0.3], s.wrapping_add(i + 5), v.f("roughness"), false);
        geo::merge(&mut m, &sh::place(&r, 1.0, a, 0.0, [a.cos() * k * 0.55, 0.0, a.sin() * k * 0.5]));
    }
    Output::Mesh(m)
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain(&Values::defaults(&PLAIN), seed);
    }
    let d = v.density().clamp(0.25, 1.0);
    let size = v.f("size").clamp(0.5, 30.0);
    let rough = v.f("roughness").clamp(0.0, 1.0);
    let (stone, tone_vein) = (v.color("color"), v.color("vein"));
    let mut k = Kit { d, hatching: v.f("hatch").clamp(0.0, 2.0), moss: v.f("lichen").clamp(0.0, 2.0), veins: v.f("veins").clamp(0.0, 2.0), ..Kit::default() };
    let solids: Vec<Solid> = HEAP.iter().enumerate().map(|(i, st)| hew(st, rough, seed, i as u32)).collect();
    for (i, s) in solids.iter().enumerate() {
        lay(&mut k, s, seed, i as u32, true);
        if k.veins > 0.0
            && let Some(plane) = HEAP[i].vein
        {
            let at = add(s.centre(), [0.0, sh::range(seed, i as u32, 70, -0.08, 0.06), 0.0]);
            vein(&mut k, s, plane, at, seed, i as u32);
            // A second, thinner vein beside the first on the tall slab.
            if i == 0 {
                vein(&mut k, s, plane, add(at, [0.0, 0.2, 0.0]), seed, 40);
            }
        }
    }
    if k.veins > 0.0 {
        let st = &HEAP[CRADLE];
        let (x, z) = (st.at[0] - st.half[0] * 0.35, st.at[2] - st.half[2] * 0.1);
        let y = solids[CRADLE].top(x, z).unwrap_or(st.at[1] + st.half[1]);
        crystals(&mut k, [x, y, z], seed);
    }
    rubble(&mut k, &solids, v.f("rubble").clamp(0.0, 2.0), rough, seed);
    ground(&mut k, &solids, seed);
    let [ink, hatch, s0, s1, s2, s3, rub, lichen, vn, core] = k.parts().map(|m| {
        let mut m = done(m);
        geo::transform(&mut m, [size; 3], [0.0; 3]);
        m
    });
    let bright = [(tone_vein[0] * 1.7).min(1.0), (tone_vein[1] * 1.55).min(1.0), (tone_vein[2] * 1.25).min(1.0)];
    let mut parts = vec![
        Part::new(ink, INK).material("stone"),
        Part::new(hatch, HATCH).material("stone"),
        Part::surfaced(s0, wash(tint(stone, STONES[0]), 0.3, seed ^ 0x1)),
        Part::surfaced(s1, wash(tint(stone, STONES[1]), 0.3, seed ^ 0x2)),
        Part::surfaced(s2, wash(tint(stone, STONES[2]), 0.3, seed ^ 0x3)),
        Part::surfaced(s3, wash(tint(stone, STONES[3]), 0.3, seed ^ 0x4)),
        Part::new(rub, tint(stone, RUBBED)).material("stone"),
        Part::new(lichen, LICHEN).material("stone"),
        Part::new(vn, tone_vein).material("stone"),
        Part::new(core, bright).material("stone"),
    ];
    parts.retain(|p| !p.mesh.indices.is_empty());
    Output::Parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(parts: &[Part]) -> usize {
        parts.iter().map(|x| x.mesh.indices.len() / 3).sum()
    }

    fn made(set: &[(&str, f32)], seed: u32, density: f32) -> Vec<Part> {
        let reg = crate::registry();
        let Some(a) = reg.get("rocks-large-boulders") else { panic!("the asset is not in this build") };
        let specs = evani_procedural::Registry::specs(a);
        let mut v = Values::defaults(&specs).with_density(density);
        for (name, x) in set {
            v.set(name, evani_procedural::Value::F32(*x));
        }
        match a.generate(&v, u64::from(seed), evani_procedural::REALISM) {
            Output::Parts(p) => p,
            Output::Mesh(m) => vec![Part::new(m, [0.5; 3])],
            _ => panic!("parts expected"),
        }
    }

    fn bounds(parts: &[Part]) -> (V3, V3) {
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for v in parts.iter().flat_map(|p| p.mesh.vertices.iter()) {
            for c in 0..3 {
                lo[c] = lo[c].min(v[c]);
                hi[c] = hi[c].max(v[c]);
            }
        }
        (lo, hi)
    }

    /// The heap stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more, it stands on the
    /// ground about as tall as its size and one and a half times as wide,
    /// every part is sound and the stone's four tones are painted.
    #[test]
    fn the_heap_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("rocks-large-boulders: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 10_000 && th < 90_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(high.len(), PARTS, "a part is empty");
        assert_eq!(high.iter().filter(|p| p.surface.is_some()).count(), 4, "the painted parts");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= -1e-4), "under the ground");
            assert!(p.mesh.vertices.iter().all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-2), "a normal is not a unit");
        }
        let (lo, hi) = bounds(&high);
        assert!(lo[1].abs() < 1e-3, "the foot at {}", lo[1]);
        assert!(hi[1] > SIZE * 0.8 && hi[1] < SIZE * 1.1, "{} high", hi[1]);
        let (w, deep) = (hi[0] - lo[0], hi[2] - lo[2]);
        assert!(w > SIZE * 1.3 && w < SIZE * 2.2 && deep > SIZE * 0.8 && deep < w, "{w} wide, {deep} deep");
    }

    /// The same seed makes the same heap; another seed hews it a little
    /// differently; size scales it; each mark's amount 0 drops its part.
    #[test]
    fn the_seed_the_size_and_the_marks() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        assert_ne!(a, other, "the seed changes nothing");
        let (_, hi) = bounds(&a);
        let (_, big) = bounds(&made(&[("size", SIZE * 2.0)], 7, 1.0));
        assert!((big[1] / hi[1] - 2.0).abs() < 1e-3, "size does not scale the heap");
        // Hatch, lichen and veins 0 leave no ink, hatching, lichen or vein.
        let bare = made(&[("hatch", 0.0), ("lichen", 0.0), ("veins", 0.0)], 7, 1.0);
        assert!(bare.iter().all(|p| ![HATCH, LICHEN, INK].iter().any(|c| p.color[..3] == c[..])), "a mark is left");
        assert!(count(&bare) < count(&a) / 2, "the marks are most of the drawing");
        // No rubble: fewer stones.
        assert!(count(&made(&[("rubble", 0.0)], 7, 1.0)) < count(&a));
    }

    /// Hewing keeps a block convex and closed: every face is flat and every
    /// point of the block is inside every face's plane.
    #[test]
    fn a_hewn_block_is_convex_and_flat_faced() {
        for (i, st) in HEAP.iter().enumerate() {
            let s = hew(st, 1.0, 3, i as u32);
            assert!(s.faces.len() >= 6, "block {i} has {} faces", s.faces.len());
            let c = s.centre();
            for f in &s.faces {
                let mut n = newell(f);
                if dot(n, sub(mean(f), c)) < 0.0 {
                    n = mul(n, -1.0);
                }
                let n = normalize(n);
                let d = dot(n, f[0]);
                assert!(f.iter().all(|p| (dot(*p, n) - d).abs() < 1e-3), "block {i}: a face is not flat");
                assert!(s.faces.iter().flatten().all(|p| dot(*p, n) <= d + 1e-3), "block {i} is not convex");
            }
            assert!(s.faces.iter().flatten().all(|p| p[1] >= -1e-5), "block {i} goes under the ground");
            let top = s.top(c[0], c[2]);
            assert!(top.is_some_and(|y| y > 0.0), "block {i} has no top over its middle: {top:?}");
        }
    }

    /// The marks stay on their faces: a stroke clipped to a polygon ends
    /// inside it, and the plain boulder is still there.
    #[test]
    fn marks_stay_inside_and_the_plain_boulder_remains() {
        let sq: Vec<P2> = vec![[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
        let Some((p, q)) = clip(&sq, [-3.0, 0.0], [3.0, 0.5], 0.1) else { panic!("missed the square") };
        assert!((p[0] + 0.9).abs() < 1e-4 && (q[0] - 0.9).abs() < 1e-4, "{p:?} {q:?}");
        assert!(clip(&sq, [-3.0, 2.0], [3.0, 2.0], 0.0).is_none());
        assert!(inside(&sq, [0.5, 0.5], 0.4) && !inside(&sq, [0.5, 0.5], 0.6));
        let plain = made(&[("photoreal", 1.0)], 1, 1.0);
        assert_eq!(plain.len(), 1, "the plain boulder is one mesh");
        assert!(count(&plain) > 100);
    }
}
