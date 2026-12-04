//! Balconies, Gothic Hand-Drawn (`architecture-balconies`; Evani.commons
//! column 171, 2026-12-02): a stone balcony on a piece of wall as an
//! ink-and-wash drawing in cold blue-greys. From the ground up:
//!
//! * the wall: big coursed ashlar, toothed at its left end (the stones a
//!   mason leaves to bond the next length in), quoined at its right, under
//!   a pale coping;
//! * the carrying: stone fins standing out of the wall under the floor, each
//!   a half arch sweeping from a hanging pendant up to a nose with a carved
//!   leaf under the floor's edge, a pointed arch back to a wall corbel, and
//!   pointed arches from fin to fin along the front, blind quatrefoils in
//!   their spandrels;
//! * the floor: a bed mould, a course of big blocks and pale paving;
//! * the balustrade: an arcade of little shafts with bases and capitals
//!   under trefoiled pointed openings, foiled roundels between them, under
//!   a weathered coping; panelled piers at the corners and against the wall,
//!   each under a pinnacle (a tabernacle of four gablets, a spire with
//!   crockets on its edges and a fleuron);
//! * the wall's window: a tall glazed light down to the floor, two lights
//!   with trefoiled heads under a quatrefoil, leaded in diamonds and lit
//!   blue, in two stepped orders (shafts with capitals carry the outer one)
//!   under a hood with crockets and a finial;
//! * a pier either side of it standing on a tall shaft, a blind lancet in
//!   its face, under a pale cap; ivy hanging from the left one.
//!
//! The drawing is real geometry, as the Gothic shop's and the Gothic
//! apartment building's (columns 160 and 170): every stone and leaf is its
//! own piece in a flat tone, standing a few centimetres proud of an ink-dark
//! backing, so the joints read as pen lines from any side and the engine's
//! ink outline (evani-fx `outline`) finds every edge; pen marks and pale edge
//! highlights are thin strips on the pieces. Only the glass is surfaced (the
//! catalogue's glow).
//!
//! The drawing toolkit (faces and solids, a wall's own frame, coursed
//! stonework, the pointed arch, the foiled roundel, the leaf and the ivy) is
//! the Gothic apartment building's, copied from column 170's
//! `apartment_gothic.rs` and adapted; the balcony, its fins and pendants,
//! its arcaded balustrade, its piers and pinnacles, its window and its wall
//! are new. Written fresh for Evani.Dev: a part built as a tree of named
//! pieces placed against their parent is the usual procedural-building idea;
//! the arches and foils are ruler-and-compass arcs, the corbelling, the
//! crockets and the pinnacles follow how such stonework was made.
//!
//! `photoreal` 1 gives the plain slab balcony with an iron railing (the
//! asset before this column) at its own defaults instead.
//!
//! The front faces +z; the wall's toothed end is at -x.

use evani_procedural::geo::{self, MeshBuilder, normalize};
use evani_procedural::surface::presets as sp;
use evani_procedural::{Output, ParamSpec as P, Part, Values, build as b, noise, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The wall stone's mid tone (linear).
pub const COLOR: V3 = [0.170, 0.176, 0.220];

pub const PARAMS: [P; 6] = [
    P::num("width", 3.6, 3.2, 6.0)
        .unit("m")
        .describe("The balcony's width along the wall (m)"),
    P::num("depth", 2.05, 1.6, 2.5)
        .unit("m")
        .describe("How far it stands out of the wall (m)"),
    P::num("height", 2.2, 2.2, 9.0)
        .unit("m")
        .describe("Floor height above the ground (m)"),
    P::num("ivy", 1.0, 0.0, 1.5).describe("How much ivy hangs on the wall"),
    P::color("color", COLOR).describe("Stone colour"),
    P::num("photoreal", 0.0, 0.0, 1.0).step(1.0).describe(
        "1: the plain slab balcony with an iron railing (its own defaults) instead of the Gothic drawing",
    ),
];

/// The plain balcony's own params (the asset before column 171).
const PLAIN: [P; 4] = [
    P::num("width", 3.0, 1.0, 8.0),
    P::num("depth", 1.4, 0.6, 3.0),
    P::num("height", 3.0, 1.0, 10.0),
    P::color("color", [0.15, 0.15, 0.16]),
];

// ---- the tones (linear), one mesh each ---------------------------------

const INK: usize = 0;
/// Wall stone: three tones from `ST`.
const ST: usize = 1;
/// Dressed pale stone: two tones from `DR`.
const DR: usize = 4;
/// Paving and copings' tops: three tones from `PV`.
const PV: usize = 6;
/// Stone in the shade under the floor and in the panels: two tones from `SH`.
const SH: usize = 9;
/// Ivy: pale and shaded.
const IVY: usize = 11;
/// Pale edge highlights.
const HI: usize = 13;
/// Glowing glass: bright panes, then the deeper ground.
const GLASS: usize = 14;
const GLASS_DEEP: usize = 15;
const BINS: usize = 16;

const TONES: [V3; 14] = [
    [0.008, 0.009, 0.014],
    [0.130, 0.136, 0.172],
    [0.170, 0.176, 0.220],
    [0.212, 0.219, 0.270],
    [0.275, 0.282, 0.340],
    [0.345, 0.350, 0.415],
    [0.360, 0.362, 0.425],
    [0.440, 0.440, 0.505],
    [0.520, 0.515, 0.580],
    [0.050, 0.053, 0.072],
    [0.082, 0.086, 0.112],
    [0.620, 0.640, 0.740],
    [0.320, 0.338, 0.425],
    [0.720, 0.730, 0.850],
];
/// The window's glow: bright panes, the deeper ground.
const GLOW: [V3; 2] = [[0.62, 0.84, 1.0], [0.20, 0.50, 0.86]];

// ---- the sizes (m) -------------------------------------------------------

/// The wall's thickness.
const T: f32 = 0.45;
/// How far the wall stands over the floor, and the piers' caps over the wall.
const OVER: f32 = 3.45;
/// Half a fin's thickness.
const FIN: f32 = 0.13;
/// The floor's make-up under its top: the bed mould's foot.
const BED: f32 = 0.46;
/// How far a fin's pendant cap hangs under the floor's bed.
const KNEE: f32 = 0.85;
/// The balustrade's stone screen is this thick.
const SCREEN: f32 = 0.1;
/// A corner pier's half width.
const PIER: f32 = 0.17;
const UP: V3 = [0.0, 1.0, 0.0];
const DOWN: V3 = [0.0, -1.0, 0.0];
const X: V3 = [1.0, 0.0, 0.0];
const Z: V3 = [0.0, 0.0, 1.0];
const NX: V3 = [-1.0, 0.0, 0.0];
const NZ: V3 = [0.0, 0.0, -1.0];
const PI: f32 = std::f32::consts::PI;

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
    [
        a[1] * c[2] - a[2] * c[1],
        a[2] * c[0] - a[0] * c[2],
        a[0] * c[1] - a[1] * c[0],
    ]
}

fn dot(a: V3, c: V3) -> f32 {
    a[0] * c[0] + a[1] * c[1] + a[2] * c[2]
}

fn lerp(a: f32, c: f32, t: f32) -> f32 {
    a + (c - a) * t
}

fn mid(pts: &[V3]) -> V3 {
    let n = pts.len().max(1) as f32;
    mul(pts.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / n)
}

/// A seeded stream of numbers in [0, 1).
struct Rng(u32);

impl Rng {
    fn new(seed: u32) -> Self {
        Self(noise::hash(seed ^ 0x3b1c_62a7))
    }

    fn f(&mut self) -> f32 {
        self.0 = noise::hash(self.0.wrapping_add(0x9e37_79b9));
        (self.0 >> 8) as f32 / 16_777_216.0
    }

    fn r(&mut self, a: f32, c: f32) -> f32 {
        a + (c - a) * self.f()
    }

    fn pick(&mut self, n: usize) -> usize {
        ((self.f() * n as f32) as usize).min(n.max(1) - 1)
    }

    fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
}

/// The meshes, one per tone, and how fine the drawing is.
struct Kit {
    m: Vec<MeshBuilder>,
    /// Pen marks and highlights (the High tier and up).
    fine: bool,
    /// How much bigger the stones are on a lower tier.
    coarse: f32,
    /// How much ivy (the param, thinner on a lower tier).
    ivy: f32,
}

impl Kit {
    fn b(&mut self, i: usize) -> &mut MeshBuilder {
        &mut self.m[i]
    }
}

// ---- faces and solids ----------------------------------------------------

/// A flat convex face (or a fan from its first point) with the normal `n`.
fn face(m: &mut MeshBuilder, pts: &[V3], n: V3) {
    if pts.len() < 3 {
        return;
    }
    let base = m.vertex(pts[0], n);
    for p in &pts[1..] {
        m.vertex(*p, n);
    }
    for i in 1..pts.len() as u32 - 1 {
        m.tri(base, base + i, base + i + 1);
    }
}

/// A face's own normal (Newell), `None` for a face with no area.
fn own_normal(pts: &[V3]) -> Option<V3> {
    let mut n = [0.0f32; 3];
    for i in 0..pts.len() {
        let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
        n[0] += (p[1] - q[1]) * (p[2] + q[2]);
        n[1] += (p[2] - q[2]) * (p[0] + q[0]);
        n[2] += (p[0] - q[0]) * (p[1] + q[1]);
    }
    (dot(n, n) > 1e-12).then(|| normalize(n))
}

/// A flat face turned away from `inside`.
fn face_away(m: &mut MeshBuilder, pts: &[V3], inside: V3) {
    if let Some(n) = own_normal(pts) {
        let n = if dot(n, sub(mid(pts), inside)) < 0.0 {
            mul(n, -1.0)
        } else {
            n
        };
        face(m, pts, n);
    }
}

/// A convex solid between two matching outlines: both ends and its sides.
fn prism(m: &mut MeshBuilder, a: &[V3], c: &[V3]) {
    if a.len() < 3 || a.len() != c.len() {
        return;
    }
    let inside = mul(add(mid(a), mid(c)), 0.5);
    face_away(m, a, inside);
    face_away(m, c, inside);
    for i in 0..a.len() {
        let j = (i + 1) % a.len();
        face_away(m, &[a[i], a[j], c[j], c[i]], inside);
    }
}

/// A box in the world's axes.
fn wbox(m: &mut MeshBuilder, x: P2, y: P2, z: P2) {
    let ring = |yy: f32| {
        [
            [x[0], yy, z[0]],
            [x[1], yy, z[0]],
            [x[1], yy, z[1]],
            [x[0], yy, z[1]],
        ]
    };
    prism(m, &ring(y[0]), &ring(y[1]));
}

/// A level square of half side `h` about `c` (x, z) at `y`.
fn sq(c: P2, h: f32, y: f32) -> [V3; 4] {
    [
        [c[0] - h, y, c[1] - h],
        [c[0] + h, y, c[1] - h],
        [c[0] + h, y, c[1] + h],
        [c[0] - h, y, c[1] + h],
    ]
}

/// A level polygon of `sides` round `c`.
fn ngon(c: V3, r: f32, sides: usize, phase: f32) -> Vec<V3> {
    (0..sides)
        .map(|i| {
            let a = phase + i as f32 / sides as f32 * 2.0 * PI;
            [c[0] + r * a.cos(), c[1], c[2] + r * a.sin()]
        })
        .collect()
}

/// A turned piece standing on `base`: rings of (height, radius), scaled.
fn turned(m: &mut MeshBuilder, base: V3, prof: &[P2], sides: usize, phase: f32, s: f32) {
    for w in prof.windows(2) {
        let a = ngon(
            [base[0], base[1] + w[0][0] * s, base[2]],
            w[0][1] * s,
            sides,
            phase,
        );
        let c = ngon(
            [base[0], base[1] + w[1][0] * s, base[2]],
            w[1][1] * s,
            sides,
            phase,
        );
        prism(m, &a, &c);
    }
}

/// A little four-sided bud: a point up and a shorter point down.
fn bud(m: &mut MeshBuilder, c: V3, r: f32) {
    let ring = ngon(c, r, 4, PI * 0.25);
    prism(m, &ring, &[[c[0], c[1] + r * 1.5, c[2]]; 4]);
    prism(m, &ring, &[[c[0], c[1] - r * 0.8, c[2]]; 4]);
}

/// A surface's frame: its origin, the direction to the right along it
/// (seen from outside), the direction up it and its outward normal.
#[derive(Clone, Copy)]
struct Fr {
    o: V3,
    u: V3,
    v: V3,
    n: V3,
}

impl Fr {
    /// An upright wall from `o` on the ground along the level direction `u`.
    fn wall(o: V3, u: V3) -> Self {
        Self {
            o,
            u,
            v: UP,
            n: cross(u, UP),
        }
    }

    fn new(o: V3, u: V3, v: V3) -> Self {
        Self {
            o,
            u,
            v,
            n: normalize(cross(u, v)),
        }
    }

    /// The point `u` along, `v` up and `d` out.
    fn at(&self, u: f32, v: f32, d: f32) -> V3 {
        std::array::from_fn(|i| self.o[i] + self.u[i] * u + self.v[i] * v + self.n[i] * d)
    }

    /// A direction in the surface.
    fn dir(&self, du: f32, dv: f32) -> V3 {
        std::array::from_fn(|i| self.u[i] * du + self.v[i] * dv)
    }

    /// The same frame `d` further out.
    fn out(&self, d: f32) -> Self {
        Self {
            o: add(self.o, mul(self.n, d)),
            ..*self
        }
    }

    /// The same surface seen from behind: the point (u, v, d) here is
    /// (-u, v, -d) there.
    fn flip(&self) -> Self {
        Self {
            o: self.o,
            u: mul(self.u, -1.0),
            v: self.v,
            n: mul(self.n, -1.0),
        }
    }
}

/// The four faces of an upright square shaft of half side `h` about `c`
/// (x, z): front, right, back, left; `u` runs from 0 to 2 `h` on each.
fn faces(c: P2, h: f32) -> [Fr; 4] {
    [
        Fr::wall([c[0] - h, 0.0, c[1] + h], X),
        Fr::wall([c[0] + h, 0.0, c[1] + h], NZ),
        Fr::wall([c[0] + h, 0.0, c[1] - h], NX),
        Fr::wall([c[0] - h, 0.0, c[1] - h], Z),
    ]
}

fn rect(u: P2, v: P2) -> [P2; 4] {
    [[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]]
}

fn centre(poly: &[P2]) -> P2 {
    let n = poly.len().max(1) as f32;
    [
        poly.iter().map(|p| p[0]).sum::<f32>() / n,
        poly.iter().map(|p| p[1]).sum::<f32>() / n,
    ]
}

/// The outline drawn a little inside itself: the joint round a stone.
fn shrink(poly: &[P2], t: f32) -> Vec<P2> {
    let c = centre(poly);
    poly.iter()
        .map(|p| [lerp(p[0], c[0], t), lerp(p[1], c[1], t)])
        .collect()
}

/// The point `d` from `p` towards `c` (away from it when `d` is negative).
fn toward(p: P2, c: P2, d: f32) -> P2 {
    let (dx, dy) = (c[0] - p[0], c[1] - p[1]);
    let l = dx.hypot(dy).max(1e-5);
    [p[0] + dx / l * d, p[1] + dy / l * d]
}

/// The outward normal of the edge `p`..`q` of a convex polygon round `c`.
fn edge_out(p: P2, q: P2, c: P2) -> P2 {
    let (ex, ey) = (q[0] - p[0], q[1] - p[1]);
    let l = ex.hypot(ey).max(1e-6);
    let (nx, ny) = (ey / l, -ex / l);
    if nx * ((p[0] + q[0]) * 0.5 - c[0]) + ny * ((p[1] + q[1]) * 0.5 - c[1]) < 0.0 {
        [-nx, -ny]
    } else {
        [nx, ny]
    }
}

/// A rectangle (u0, v0, u1, v1) less the `holes`: the pieces left.
fn cut_rect(r: [f32; 4], holes: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let mut out = vec![r];
    for h in holes {
        let mut next = Vec::with_capacity(out.len() + 3);
        for p in out {
            if p[2] <= h[0] || p[0] >= h[2] || p[3] <= h[1] || p[1] >= h[3] {
                next.push(p);
                continue;
            }
            if p[0] < h[0] {
                next.push([p[0], p[1], h[0], p[3]]);
            }
            if p[2] > h[2] {
                next.push([h[2], p[1], p[2], p[3]]);
            }
            let (a, c) = (p[0].max(h[0]), p[2].min(h[2]));
            if p[1] < h[1] {
                next.push([a, p[1], c, h[1]]);
            }
            if p[3] > h[3] {
                next.push([a, h[3], c, p[3]]);
            }
        }
        out = next;
    }
    out.retain(|p| p[2] - p[0] > 0.03 && p[3] - p[1] > 0.03);
    out
}

/// A flat convex polygon (u, v) on the surface, `d` out.
fn flat(m: &mut MeshBuilder, f: &Fr, poly: &[P2], d: f32) {
    let pts: Vec<V3> = poly.iter().map(|p| f.at(p[0], p[1], d)).collect();
    face(m, &pts, f.n);
}

/// A polygon (u, v) as a fan from its first point, drawn on both faces of
/// a screen: its front `d[1]` out and its back `d[0]` out.
fn fan2(m: &mut MeshBuilder, f: &Fr, poly: &[P2], d: P2) {
    flat(m, f, poly, d[1]);
    let pts: Vec<V3> = poly.iter().map(|p| f.at(p[0], p[1], d[0])).collect();
    face(m, &pts, mul(f.n, -1.0));
}

/// A convex polygon (u, v) on the surface from `d[0]` out to `d[1]`: its
/// front and its edges.
fn slab(m: &mut MeshBuilder, f: &Fr, poly: &[P2], d: P2) {
    if poly.len() < 3 {
        return;
    }
    flat(m, f, poly, d[1]);
    let c = centre(poly);
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let e = edge_out(p, q, c);
        face(
            m,
            &[
                f.at(p[0], p[1], d[0]),
                f.at(q[0], q[1], d[0]),
                f.at(q[0], q[1], d[1]),
                f.at(p[0], p[1], d[1]),
            ],
            f.dir(e[0], e[1]),
        );
    }
}

/// A convex polygon (u, v) on the surface from `d[0]` out to `d[1]`, seen
/// from every side: a free-standing plate.
fn plate(m: &mut MeshBuilder, f: &Fr, poly: &[P2], d: P2) {
    let a: Vec<V3> = poly.iter().map(|p| f.at(p[0], p[1], d[0])).collect();
    let c: Vec<V3> = poly.iter().map(|p| f.at(p[0], p[1], d[1])).collect();
    prism(m, &a, &c);
}

fn fbox(m: &mut MeshBuilder, f: &Fr, u: P2, v: P2, d: P2) {
    slab(m, f, &rect(u, v), d);
}

/// The outline of a bar from `p` to `q`, `w` wide.
fn bar_poly(p: P2, q: P2, w: f32) -> Vec<P2> {
    let (ex, ey) = (q[0] - p[0], q[1] - p[1]);
    let l = ex.hypot(ey);
    if l < 1e-4 {
        return Vec::new();
    }
    let (px, py) = (-ey / l * w * 0.5, ex / l * w * 0.5);
    vec![
        [p[0] - px, p[1] - py],
        [q[0] - px, q[1] - py],
        [q[0] + px, q[1] + py],
        [p[0] + px, p[1] + py],
    ]
}

/// A bar from `p` to `q` (u, v), `w` wide, from `d[0]` out to `d[1]`.
fn bar(m: &mut MeshBuilder, f: &Fr, p: P2, q: P2, w: f32, d: P2) {
    slab(m, f, &bar_poly(p, q, w), d);
}

/// A drawn line from `p` to `q` (u, v), `w` wide, `d` out.
fn stroke(m: &mut MeshBuilder, f: &Fr, p: P2, q: P2, w: f32, d: f32) {
    let poly = bar_poly(p, q, w);
    if poly.len() == 4 {
        flat(m, f, &poly, d);
    }
}

/// Bars along a line of points.
fn strip(m: &mut MeshBuilder, f: &Fr, pts: &[P2], w: f32, d: P2) {
    for s in pts.windows(2) {
        bar(m, f, s[0], s[1], w, d);
    }
}

/// An outline (d, v) seen from the surface's end, carried from `u[0]` to
/// `u[1]`: a convex moulding along a wall.
fn dprism(m: &mut MeshBuilder, f: &Fr, prof: &[P2], u: P2) {
    let a: Vec<V3> = prof.iter().map(|p| f.at(u[0], p[1], p[0])).collect();
    let c: Vec<V3> = prof.iter().map(|p| f.at(u[1], p[1], p[0])).collect();
    prism(m, &a, &c);
}

/// A pointed arch over `cx` standing `rise` over its springing (never
/// less than its half width: a round arch): the points from its left
/// springing over its point to its right springing, `n` steps a side. Each
/// side is one compass arc whose centre lies on the springing line.
fn arch_r(cx: f32, spring: f32, hw: f32, rise: f32, n: usize) -> Vec<P2> {
    let rise = rise.max(hw);
    // The left side's centre lies `c` right of the middle.
    let c = (rise * rise - hw * hw) / (2.0 * hw);
    let r = hw + c;
    let top = rise.atan2(-c);
    let mut pts = Vec::with_capacity(2 * n + 1);
    for i in 0..=n {
        let a = PI - (PI - top) * i as f32 / n as f32;
        pts.push([cx + c + r * a.cos(), spring + r * a.sin()]);
    }
    for i in (0..n).rev() {
        let a = PI - (PI - top) * i as f32 / n as f32;
        pts.push([cx - c - r * a.cos(), spring + r * a.sin()]);
    }
    pts
}

/// How high an equilateral arch stands over its springing.
fn arch_rise(hw: f32) -> f32 {
    hw * 1.732
}

/// An equilateral pointed arch (each side's centre is the other
/// springing).
fn arch(cx: f32, spring: f32, hw: f32, n: usize) -> Vec<P2> {
    arch_r(cx, spring, hw, arch_rise(hw), n)
}

/// A point of an equilateral arch's side (`side` -1 left, 1 right), `t`
/// of the way from its springing to its point.
fn arc_pt(cx: f32, spring: f32, hw: f32, side: f32, t: f32) -> P2 {
    let a = PI - PI / 3.0 * t;
    [
        cx - side * (hw + 2.0 * hw * a.cos()),
        spring + 2.0 * hw * a.sin(),
    ]
}

/// A pointed panel `hw` half wide about `cu`, from `v[0]` up to its point
/// at `v[1]`.
fn lancet(cu: f32, hw: f32, v: P2, n: usize) -> Vec<P2> {
    let mut p = vec![[cu - hw, v[0]], [cu + hw, v[0]]];
    p.extend(arch(cu, v[1] - arch_rise(hw), hw, n).iter().rev());
    p
}

/// A circle of `n` points (the first again at the end).
fn circle(c: P2, r: f32, n: usize) -> Vec<P2> {
    (0..=n)
        .map(|i| {
            let a = i as f32 / n as f32 * 2.0 * PI;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        })
        .collect()
}

// ---- stonework -------------------------------------------------------------

/// How a wall's stones are laid: their three tones, the course height and
/// the stones' mean length, how far they stand out of their ink backing,
/// the joint between them, and whether they go without pen marks.
#[derive(Clone, Copy)]
struct Stone {
    tones: [usize; 3],
    h: f32,
    len: f32,
    proud: f32,
    gap: f32,
    plain: bool,
}

/// The wall's big ashlar, its quoins and ends, its back, its coping; the
/// floor's bed mould, its course of blocks and its paving; a pier's blocks.
const ASHLAR: Stone = Stone {
    tones: [ST, ST + 1, ST + 2],
    h: 0.32,
    len: 0.56,
    proud: 0.045,
    gap: 0.026,
    plain: false,
};
const QUOIN: Stone = Stone {
    tones: [ST + 1, ST + 2, DR],
    h: 0.32,
    len: 0.5,
    proud: 0.045,
    gap: 0.026,
    plain: false,
};
const BACKS: Stone = Stone {
    tones: [ST, ST + 1, ST + 1],
    h: 0.32,
    len: 1.0,
    proud: 0.04,
    gap: 0.03,
    plain: true,
};
const COPING: Stone = Stone {
    tones: [DR, DR + 1, DR + 1],
    h: 0.2,
    len: 0.6,
    proud: 0.045,
    gap: 0.028,
    plain: false,
};
const CAPS: Stone = Stone {
    tones: [PV, PV + 1, PV + 2],
    h: 0.6,
    len: 0.7,
    proud: 0.03,
    gap: 0.035,
    plain: false,
};
const BEDS: Stone = Stone {
    tones: [ST + 1, ST + 2, ST + 2],
    h: 0.12,
    len: 0.9,
    proud: 0.03,
    gap: 0.03,
    plain: true,
};
const BLOCKS: Stone = Stone {
    tones: [ST + 2, DR, DR + 1],
    h: 0.31,
    len: 0.56,
    proud: 0.05,
    gap: 0.03,
    plain: false,
};
const PAVE: Stone = Stone {
    tones: [PV, PV + 1, PV + 2],
    h: 0.46,
    len: 0.6,
    proud: 0.03,
    gap: 0.028,
    plain: false,
};
const PIERS: Stone = Stone {
    tones: [ST + 2, DR, DR],
    h: 0.36,
    len: 0.5,
    proud: 0.05,
    gap: 0.036,
    plain: false,
};

/// Coursed stones over `u` x `v` of the surface, each its own piece proud
/// of an ink backing. `holes` are left free of stones (an opening's
/// dressings go there).
fn stonework(k: &mut Kit, f: &Fr, u: P2, v: P2, holes: &[[f32; 4]], st: &Stone, seed: u32) {
    if u[1] - u[0] < 0.03 || v[1] - v[0] < 0.03 {
        return;
    }
    flat(k.b(INK), f, &rect(u, v), 0.0);
    let mut r = Rng::new(seed);
    let (h, len) = (st.h * k.coarse, st.len * k.coarse);
    let rows = ((v[1] - v[0]) / h).round().max(1.0) as u32;
    let rh = (v[1] - v[0]) / rows as f32;
    let g = st.gap * 0.5;
    for row in 0..rows {
        let (y0, y1) = (v[0] + row as f32 * rh, v[0] + (row + 1) as f32 * rh);
        let mut x = u[0] - if row % 2 == 1 { len * 0.5 } else { 0.0 } - r.f() * len * 0.2;
        while x < u[1] {
            let l = len * r.r(0.65, 1.35);
            let (mut x0, mut x1) = (x.max(u[0]), (x + l).min(u[1]));
            x += l;
            // A sliver at an end joins its neighbour.
            if x1 - u[0] < 0.12 {
                continue;
            }
            if u[1] - x1 < 0.12 {
                x1 = u[1];
                x = u[1];
            }
            if x0 - u[0] < 0.12 {
                x0 = u[0];
            }
            let tone = st.tones[r.pick(3)];
            let proud = st.proud * r.r(0.72, 1.12);
            let (mark, light, a, c) = (r.chance(0.5), r.chance(0.4), r.f(), r.f());
            let full = [x0 + g, y0 + g, x1 - g, y1 - g];
            if full[2] - full[0] < 0.03 || full[3] - full[1] < 0.03 {
                continue;
            }
            let pieces = cut_rect(full, holes);
            let whole = pieces.len() == 1 && pieces[0] == full;
            for p in pieces {
                slab(
                    k.b(tone),
                    f,
                    &rect([p[0], p[2]], [p[1], p[3]]),
                    [0.0, proud],
                );
                if !k.fine || !whole || st.plain {
                    continue;
                }
                let (w, t) = (p[2] - p[0], p[3] - p[1]);
                // A pale top edge where the light catches it, a pen mark or two.
                if light && w > 0.2 {
                    flat(
                        k.b(HI),
                        f,
                        &rect(
                            [p[0] + 0.02, p[2] - w * 0.3 * a],
                            [p[3] - 0.035, p[3] - 0.012],
                        ),
                        proud + 0.003,
                    );
                }
                if mark && w > 0.24 && t > 0.14 {
                    let (mx, my) = (p[0] + w * (0.2 + 0.4 * a), p[1] + t * (0.25 + 0.4 * c));
                    stroke(
                        k.b(INK),
                        f,
                        [mx, my],
                        [mx + w * 0.26, my + t * (c - 0.5) * 0.3],
                        0.02,
                        proud + 0.003,
                    );
                    if c > 0.6 {
                        stroke(
                            k.b(INK),
                            f,
                            [mx + w * 0.05, my - 0.045],
                            [mx + w * 0.2, my - 0.04],
                            0.016,
                            proud + 0.003,
                        );
                    }
                    if a > 0.62 {
                        // A crack from the top edge.
                        let cx = p[0] + w * (0.15 + 0.7 * c);
                        let (q0, q1, q2) = (
                            [cx, p[3] - 0.012],
                            [cx + 0.035, p[3] - t * 0.45],
                            [cx - 0.015, p[3] - t * 0.82],
                        );
                        stroke(k.b(INK), f, q0, q1, 0.016, proud + 0.003);
                        stroke(k.b(INK), f, q1, q2, 0.012, proud + 0.003);
                    }
                }
            }
        }
    }
}

/// Stonework on the three free faces of a block standing `depth` out of the
/// wall `f`, with an ink top and foot.
fn block(k: &mut Kit, f: &Fr, u: P2, v: P2, depth: f32, st: &Stone, seed: u32) {
    stonework(k, &f.out(depth), u, v, &[], st, seed);
    stonework(
        k,
        &Fr::wall(f.at(u[0], 0.0, 0.0), f.n),
        [0.0, depth],
        v,
        &[],
        st,
        seed ^ 0x11,
    );
    stonework(
        k,
        &Fr::wall(f.at(u[1], 0.0, depth), mul(f.n, -1.0)),
        [0.0, depth],
        v,
        &[],
        st,
        seed ^ 0x22,
    );
    for (y, n) in [(v[1], UP), (v[0], DOWN)] {
        face(
            k.b(INK),
            &[
                f.at(u[0], y, 0.0),
                f.at(u[1], y, 0.0),
                f.at(u[1], y, depth),
                f.at(u[0], y, depth),
            ],
            n,
        );
    }
}

/// A band of wedge stones between two matching curves.
fn arch_band(k: &mut Kit, f: &Fr, inner: &[P2], outer: &[P2], d: P2, tones: [usize; 2]) {
    for i in 0..inner.len().min(outer.len()).saturating_sub(1) {
        let q = [inner[i], inner[i + 1], outer[i + 1], outer[i]];
        slab(k.b(tones[i % 2]), f, &shrink(&q, 0.045), d);
    }
}

/// A foiled circle of bar tracery: a ring and `foils` cusps pointing in.
fn roundel(k: &mut Kit, f: &Fr, c: P2, r: f32, foils: usize, tone: usize, d: P2) {
    strip(k.b(tone), f, &circle(c, r, 12), r * 0.2, d);
    for i in 0..foils {
        let a = (i as f32 + 0.5) / foils as f32 * 2.0 * PI + PI * 0.5;
        let (ca, sa) = (a.cos(), a.sin());
        let w = r * 0.3;
        let tri = [
            [c[0] + ca * r - sa * w, c[1] + sa * r + ca * w],
            [c[0] + ca * r + sa * w, c[1] + sa * r - ca * w],
            [c[0] + ca * r * 0.34, c[1] + sa * r * 0.34],
        ];
        slab(k.b(tone), f, &tri, d);
    }
}

/// A blind foiled roundel on both faces of a web `hw` half thick about the
/// frame `f`: an ink eye under a pale foiled ring standing `t` proud.
fn eye(k: &mut Kit, f: &Fr, c: P2, r: f32, hw: f32, t: f32) {
    // Seen from behind, the web's back is its front.
    for (fr, cc) in [(*f, c), (f.flip(), [-c[0], c[1]])] {
        let disc = circle(cc, r * 0.92, 10);
        flat(k.b(INK), &fr, &disc[..10], hw + 0.004);
        roundel(k, &fr, cc, r, 4, DR + 1, [hw, hw + t]);
    }
}

// ---- leaves ----------------------------------------------------------------

/// A five-lobed leaf's outline: (degrees round from its tip, radius).
const LEAF: [P2; 10] = [
    [0.0, 1.0],
    [30.0, 0.62],
    [62.0, 0.86],
    [96.0, 0.56],
    [128.0, 0.62],
    [180.0, 0.2],
    [232.0, 0.62],
    [264.0, 0.56],
    [298.0, 0.86],
    [330.0, 0.62],
];

/// A five-lobed leaf at `c` in the plane of `ex` (across) and `ey` (to its
/// tip): its face in `tone`, its drawn veins in `vein`, its back (if it
/// has one) in `back`.
#[allow(clippy::too_many_arguments)]
fn leaf(
    k: &mut Kit,
    c: V3,
    ex: V3,
    ey: V3,
    size: f32,
    tone: usize,
    vein: usize,
    back: Option<usize>,
) {
    let n = normalize(cross(ex, ey));
    let at =
        |x: f32, y: f32, d: f32| add(c, add(add(mul(ex, x * size), mul(ey, y * size)), mul(n, d)));
    let mut pts = vec![at(0.0, 0.0, 0.0)];
    pts.extend(LEAF.iter().map(|p| {
        let a = p[0].to_radians();
        at(a.sin() * p[1], a.cos() * p[1], 0.0)
    }));
    pts.push(pts[1]);
    face(k.b(tone), &pts, n);
    if let Some(bt) = back {
        let under: Vec<V3> = pts.iter().map(|p| sub(*p, mul(n, 0.004))).collect();
        face(k.b(bt), &under, mul(n, -1.0));
    }
    if k.fine {
        // The midrib and two side veins, drawn.
        let w = 0.025;
        face(
            k.b(vein),
            &[
                at(-w, -0.1, 0.003),
                at(w, -0.1, 0.003),
                at(0.0, 0.85, 0.003),
            ],
            n,
        );
        for s in [-1.0f32, 1.0] {
            face(
                k.b(vein),
                &[
                    at(0.0, 0.02, 0.003),
                    at(s * 0.04, -0.03, 0.003),
                    at(s * 0.62, 0.3, 0.003),
                ],
                n,
            );
        }
    }
}

/// Ivy along a line of points (u, v) on a surface: a stem, and `count`
/// leaves scattered `spread` round it, each turned and tilted its own way,
/// most with their tips down.
#[allow(clippy::too_many_arguments)]
fn vine(
    k: &mut Kit,
    f: &Fr,
    pts: &[P2],
    d: f32,
    spread: f32,
    count: u32,
    size: P2,
    seed: u32,
) {
    let count = (count as f32 * k.ivy).round() as u32;
    if count == 0 || pts.len() < 2 {
        return;
    }
    let mut r = Rng::new(seed);
    strip(k.b(IVY + 1), f, pts, 0.03, [d - 0.03, d]);
    let segs = pts.len() - 1;
    for i in 0..count {
        let t = (i as f32 + r.f()) / count as f32 * segs as f32;
        let s = (t as usize).min(segs - 1);
        let (p, q) = (pts[s], pts[s + 1]);
        let tt = t - s as f32;
        let (cu, cv) = (
            lerp(p[0], q[0], tt) + r.r(-spread, spread),
            lerp(p[1], q[1], tt) + r.r(-spread, spread) * 0.7,
        );
        let turn = PI + r.r(-0.9, 0.9);
        let (ca, sa) = (turn.cos(), turn.sin());
        let ex = f.dir(ca, sa);
        let ey = f.dir(-sa, ca);
        let n = normalize(add(
            f.n,
            add(mul(ex, r.r(-0.45, 0.45)), mul(ey, r.r(-0.5, 0.25))),
        ));
        let ex = normalize(sub(ex, mul(n, dot(ex, n))));
        let ey = cross(n, ex);
        let sz = r.r(size[0], size[1]) * 1.3;
        let shaded = r.chance(0.28);
        leaf(
            k,
            f.at(cu, cv, d + r.r(0.01, 0.1)),
            ex,
            ey,
            sz,
            IVY + usize::from(shaded),
            IVY + usize::from(!shaded),
            Some(IVY + 1),
        );
    }
}

// ---- the wall ----------------------------------------------------------------

/// Where everything stands: the balcony's width and depth, its floor's
/// height, the wall's top and its two ends.
#[derive(Clone, Copy)]
struct Lay {
    w: f32,
    d: f32,
    h: f32,
    yt: f32,
    xl: f32,
    xr: f32,
}

/// The wall: courses of ashlar, each ending its own way at the left (the
/// toothing), quoins at the right end, a plain back, a pale coping.
fn wall(k: &mut Kit, l: &Lay, holes: &[[f32; 4]], seed: u32) {
    let mut r = Rng::new(seed ^ 0x77a1);
    let top = l.yt - 0.2;
    let rows = (top / (ASHLAR.h * k.coarse)).round().max(2.0) as u32;
    let rh = top / rows as f32;
    let front = Fr::wall([0.0; 3], X);
    let one = Stone { h: rh / k.coarse, ..ASHLAR };
    let back = Stone { h: rh / k.coarse, ..BACKS };
    let end = Stone { h: rh / k.coarse, ..QUOIN };
    for i in 0..rows {
        let (y0, y1) = (i as f32 * rh, (i + 1) as f32 * rh);
        // The lowest course is broken off short; the others tooth in and out.
        let tooth = if i == 0 {
            r.r(1.1, 1.4)
        } else if i % 2 == 1 {
            r.r(0.12, 0.26)
        } else {
            r.r(0.0, 0.06)
        };
        let xl = l.xl + tooth;
        let s = seed ^ (i * 0x9e3 + 17);
        stonework(k, &front, [xl, l.xr], [y0, y1], holes, &one, s);
        stonework(
            k,
            &Fr::wall([l.xr, 0.0, -T], NX),
            [0.0, l.xr - xl],
            [y0, y1],
            &[],
            &back,
            s ^ 0x41,
        );
        stonework(
            k,
            &Fr::wall([xl, 0.0, -T], Z),
            [0.0, T],
            [y0, y1],
            &[],
            &end,
            s ^ 0x42,
        );
        // Ink over and under the course, where its neighbours stand back.
        for (y, n) in [(y0, DOWN), (y1, UP)] {
            face(
                k.b(INK),
                &[
                    [xl, y, -T],
                    [l.xr, y, -T],
                    [l.xr, y, 0.0],
                    [xl, y, 0.0],
                ],
                n,
            );
        }
    }
    stonework(
        k,
        &Fr::wall([l.xr, 0.0, 0.0], NZ),
        [0.0, T],
        [0.0, top],
        &[],
        &end,
        seed ^ 0x43,
    );
    // The coping: a course standing a little over both faces, pale on top.
    let (cx0, cx1, cz0, cz1) = (l.xl + 0.06, l.xr + 0.04, -T - 0.04, 0.04);
    let (cw, cd) = (cx1 - cx0, cz1 - cz0);
    for (o, u, len, sd) in [
        ([cx0, 0.0, cz1], X, cw, 0x51),
        ([cx1, 0.0, cz1], NZ, cd, 0x52),
        ([cx1, 0.0, cz0], NX, cw, 0x53),
        ([cx0, 0.0, cz0], Z, cd, 0x54),
    ] {
        stonework(
            k,
            &Fr::wall(o, u),
            [0.0, len],
            [top, l.yt],
            &[],
            &COPING,
            seed ^ sd,
        );
    }
    face(
        k.b(INK),
        &[
            [cx0, top, cz0],
            [cx1, top, cz0],
            [cx1, top, cz1],
            [cx0, top, cz1],
        ],
        DOWN,
    );
    stonework(
        k,
        &Fr::new([cx0, l.yt, cz1], X, NZ),
        [0.0, cw],
        [0.0, cd],
        &[],
        &CAPS,
        seed ^ 0x55,
    );
}

/// The window: its middle along the wall, its sill, its half width and the
/// height its arch springs from.
#[derive(Clone, Copy)]
struct Win {
    cx: f32,
    sill: f32,
    hw: f32,
    spring: f32,
}

/// The widths of the window's two orders and its hood, and where its glass
/// lies: just proud of the wall's ink backing (a negative step back), so
/// the orders stand out round it.
const ORDERS: [f32; 3] = [0.13, 0.11, 0.07];
const REVEAL: f32 = -0.006;

impl Win {
    /// Its hood's half width.
    fn outer(&self) -> f32 {
        self.hw + ORDERS[0] + ORDERS[1] + ORDERS[2]
    }

    /// The rectangle its dressings fill (no wall stones there).
    fn hole(&self) -> [f32; 4] {
        let o = self.outer();
        [
            self.cx - o - 0.05,
            self.sill - 0.1,
            self.cx + o + 0.05,
            self.spring + arch_rise(o) + 0.04,
        ]
    }
}

/// Diamond leading over `u` x `v`: thin ink lines both ways.
fn lattice(m: &mut MeshBuilder, f: &Fr, u: P2, v: P2, pitch: f32, d: f32) {
    let (w, h) = (u[1] - u[0], v[1] - v[0]);
    if w < 0.05 || h < 0.05 {
        return;
    }
    // A line climbs this much for each metre across.
    let slope = 1.5;
    let n = ((w + h / slope) / pitch).ceil() as i32;
    for s in [1.0f32, -1.0] {
        for i in 0..=n {
            let c = if s > 0.0 {
                u[0] - h / slope + i as f32 * pitch
            } else {
                u[0] + i as f32 * pitch
            };
            let (ta, tb) = ((u[0] - c) * slope * s, (u[1] - c) * slope * s);
            let (lo, hi) = (ta.min(tb).max(0.0), ta.max(tb).min(h));
            if hi - lo < 0.03 {
                continue;
            }
            stroke(
                m,
                f,
                [c + s * lo / slope, v[0] + lo],
                [c + s * hi / slope, v[0] + hi],
                0.012,
                d,
            );
        }
    }
}

/// A round shaft with a base and a capital standing on `base`, `h` tall,
/// its shaft `r` thick.
fn shaft(k: &mut Kit, base: V3, h: f32, r: f32, sides: usize) {
    let ph = PI / sides as f32;
    let (bh, ch) = (r * 1.7, r * 2.6);
    turned(
        k.b(DR + 1),
        base,
        &[[0.0, 1.75], [0.7, 1.75], [1.1, 1.25], [1.7, 1.08]],
        sides,
        ph,
        r,
    );
    turned(
        k.b(DR),
        [base[0], base[1] + bh, base[2]],
        &[[0.0, r], [h - bh - ch, r * 0.94]],
        sides,
        ph,
        1.0,
    );
    turned(
        k.b(DR + 1),
        [base[0], base[1] + h - ch, base[2]],
        &[[0.0, 0.94], [0.5, 1.3], [1.7, 1.8], [2.0, 1.95], [2.6, 1.95]],
        sides,
        ph,
        r,
    );
}

/// The window in the wall `f`: glass leaded in diamonds, two lights with
/// trefoiled heads under a quatrefoil, two stepped orders (shafts carry the
/// outer one), a hood with crockets and a finial, a threshold.
fn window(k: &mut Kit, f: &Fr, w: &Win, seed: u32) {
    let mut r = Rng::new(seed);
    let n = 7;
    let (o1, o2, o3) = (
        w.hw + ORDERS[0],
        w.hw + ORDERS[0] + ORDERS[1],
        w.outer(),
    );
    let a0 = arch(w.cx, w.spring, w.hw, n);
    let a1 = arch(w.cx, w.spring, o1, n);
    let a2 = arch(w.cx, w.spring, o2, n);
    let a3 = arch(w.cx, w.spring, o3, n);
    let hole = w.hole();
    let proud = 0.045;
    // The glass: the deeper ground, then the bright panes of each light.
    let mut glass = vec![[w.cx - w.hw, w.sill], [w.cx + w.hw, w.sill]];
    glass.extend(a0.iter().rev());
    flat(k.b(GLASS_DEEP), f, &glass, -REVEAL);
    let lw = w.hw * 0.5;
    let ls = w.spring - 0.12;
    let rc = [w.cx, w.spring + w.hw * 0.66];
    let rr = w.hw * 0.37;
    for s in [-1.0f32, 1.0] {
        let cx = w.cx + s * lw;
        flat(
            k.b(GLASS),
            f,
            &lancet(cx, lw - 0.035, [w.sill + 0.03, ls + arch_rise(lw - 0.035)], 4),
            -REVEAL + 0.004,
        );
        if k.fine {
            lattice(
                k.b(INK),
                f,
                [cx - lw + 0.04, cx + lw - 0.04],
                [w.sill + 0.04, ls],
                0.17,
                -REVEAL + 0.008,
            );
        }
    }
    flat(
        k.b(GLASS),
        f,
        &circle(rc, rr * 0.86, 12)[..12],
        -REVEAL + 0.004,
    );
    // The tracery: the mullion, the lights' heads with their cusps, the
    // foiled circle.
    let td = [-REVEAL, 0.05];
    bar(
        k.b(DR),
        f,
        [w.cx, w.sill],
        [w.cx, ls + lw * 0.95],
        0.06,
        td,
    );
    for s in [-1.0f32, 1.0] {
        let cx = w.cx + s * lw;
        strip(k.b(DR), f, &arch(cx, ls, lw - 0.01, 4), 0.05, td);
        for side in [-1.0f32, 1.0] {
            let (p, q) = (
                arc_pt(cx, ls, lw - 0.03, side, 0.3),
                arc_pt(cx, ls, lw - 0.03, side, 0.7),
            );
            let tip = [
                lerp((p[0] + q[0]) * 0.5, cx, 0.5),
                (p[1] + q[1]) * 0.5 - 0.02,
            ];
            slab(k.b(DR + 1), f, &[p, q, tip], td);
        }
    }
    roundel(k, f, rc, rr, 4, DR, td);
    // The inner order: jamb stones in and out, wedge stones round the arch.
    let d1 = [-REVEAL, 0.1];
    let rows = ((w.spring - w.sill) / 0.36).round().max(1.0) as u32;
    let rh = (w.spring - w.sill) / rows as f32;
    for s in [-1.0f32, 1.0] {
        for i in 0..rows {
            let (a, c) = (w.cx + s * w.hw, w.cx + s * o1);
            fbox(
                k.b(DR + (i as usize + r.pick(2)) % 2),
                f,
                [a.min(c), a.max(c)],
                [
                    w.sill + i as f32 * rh + 0.012,
                    w.sill + (i + 1) as f32 * rh - 0.012,
                ],
                d1,
            );
        }
    }
    arch_band(k, f, &a0, &a1, d1, [DR, DR + 1]);
    // The outer order: a shaft with a capital each side, its arch on them.
    for s in [-1.0f32, 1.0] {
        let (a, c) = (w.cx + s * o1, w.cx + s * o2);
        flat(
            k.b(SH + 1),
            f,
            &rect([a.min(c), a.max(c)], [w.sill, w.spring]),
            0.01,
        );
        shaft(
            k,
            f.at((a + c) * 0.5, w.sill, 0.11),
            w.spring - w.sill,
            0.048,
            8,
        );
    }
    arch_band(k, f, &a1, &a2, [0.0, 0.16], [DR + 1, DR]);
    // The hood: a thin band standing furthest out, buds at its feet,
    // crockets up its back and a finial on its point.
    arch_band(k, f, &a2, &a3, [0.0, 0.22], [DR, DR]);
    for s in [-1.0f32, 1.0] {
        bud(k.b(DR + 1), f.at(w.cx + s * (o3 - 0.03), w.spring - 0.03, 0.15), 0.06);
    }
    for (i, p) in a3.iter().enumerate() {
        if i % 2 == 1 && i != n {
            let q = toward(*p, [w.cx, w.spring], -0.03);
            bud(k.b(DR + 1), f.at(q[0], q[1], 0.14), 0.05);
        }
    }
    let apex = a3[n];
    turned(
        k.b(DR + 1),
        f.at(apex[0], apex[1] - 0.02, 0.13),
        &FLEURON,
        4,
        PI * 0.25,
        0.68,
    );
    // The wall round the hood, and beside the jambs.
    for s in [0usize, 1] {
        let x = if s == 0 { hole[0] } else { hole[2] };
        let mut fan = vec![[x, hole[3]], [x, w.spring]];
        let side: Vec<P2> = if s == 0 {
            a3[..=n].to_vec()
        } else {
            a3[n..].iter().rev().copied().collect()
        };
        fan.extend(side);
        fan.push([w.cx, hole[3]]);
        flat(k.b(ST + 1), f, &fan, proud);
        let (a, c) = (x, w.cx + if s == 0 { -o3 } else { o3 });
        flat(
            k.b(ST + 1),
            f,
            &rect([a.min(c), a.max(c)], [hole[1], w.spring]),
            proud - 0.004,
        );
        if k.fine {
            // The courses' joints carried across the plain stone, drawn.
            let sg = if s == 0 { -1.0 } else { 1.0 };
            let mut y = w.spring + 0.3;
            while y < hole[3] - 0.1 {
                let dy = y - w.spring;
                let reach = (4.0 * o3 * o3 - dy * dy).max(0.0).sqrt() - o3;
                let xa = w.cx + sg * (reach + 0.05);
                if (x - xa).abs() > 0.08 {
                    stroke(k.b(INK), f, [x, y], [xa, y], 0.03, proud + 0.003);
                }
                y += 0.44;
            }
        }
    }
    // The threshold.
    fbox(
        k.b(DR + 1),
        f,
        [w.cx - o2 - 0.03, w.cx + o2 + 0.03],
        [w.sill - 0.1, w.sill],
        [-REVEAL, 0.2],
    );
    if k.fine {
        flat(
            k.b(HI),
            f,
            &rect([w.cx - o2, w.cx + o2 * 0.5], [w.sill - 0.03, w.sill - 0.01]),
            0.203,
        );
    }
}

/// A pier on the wall `f` about `px`, standing on a tall shaft with a
/// capital at `y[1]` over the floor `y[0]`, up to `y[2]`: a blind lancet in
/// its face, a pale cap that covers the wall's top behind it.
fn pilaster(k: &mut Kit, f: &Fr, px: f32, y: [f32; 3], wall_top: f32, seed: u32) {
    let (hw, d) = (0.18, 0.24);
    shaft(k, f.at(px, y[0], 0.12), y[1] - y[0], 0.07, 8);
    block(k, f, [px - hw, px + hw], [y[1], y[2]], d, &PIERS, seed);
    // The lancet, its pale jamb and its cusps.
    let fr = f.out(d);
    let (v0, v1) = (y[1] + 0.22, y[2] - 0.2);
    let pan = lancet(px, hw * 0.56, [v0, v1], 4);
    flat(k.b(ST), &fr, &pan, 0.07);
    let sp = v1 - arch_rise(hw * 0.56);
    strip(
        k.b(DR + 1),
        &fr,
        &arch(px, sp, hw * 0.56, 4),
        0.03,
        [0.05, 0.085],
    );
    for side in [-1.0f32, 1.0] {
        bar(
            k.b(DR + 1),
            &fr,
            [px + side * hw * 0.56, v0],
            [px + side * hw * 0.56, sp],
            0.03,
            [0.05, 0.085],
        );
        let (p, q) = (
            arc_pt(px, sp, hw * 0.56, side, 0.3),
            arc_pt(px, sp, hw * 0.56, side, 0.72),
        );
        let tip = [lerp((p[0] + q[0]) * 0.5, px, 0.5), (p[1] + q[1]) * 0.5 - 0.02];
        slab(k.b(DR + 1), &fr, &[p, q, tip], [0.05, 0.08]);
    }
    fbox(
        k.b(DR + 1),
        &fr,
        [px - hw * 0.56 - 0.03, px + hw * 0.56 + 0.03],
        [v0 - 0.04, v0],
        [0.05, 0.09],
    );
    // Its head through the wall over the coping, and its cap.
    let o = f.at(px, 0.0, 0.0);
    wbox(
        k.b(ST + 2),
        [o[0] - hw, o[0] + hw],
        [wall_top, y[2]],
        [-T, 0.0],
    );
    let (x, z) = ([o[0] - hw - 0.06, o[0] + hw + 0.06], [-T - 0.07, d + 0.06]);
    wbox(k.b(DR + 1), x, [y[2], y[2] + 0.12], z);
    face(
        k.b(PV + 2),
        &[
            [x[0] + 0.02, y[2] + 0.123, z[0] + 0.02],
            [x[1] - 0.02, y[2] + 0.123, z[0] + 0.02],
            [x[1] - 0.02, y[2] + 0.123, z[1] - 0.02],
            [x[0] + 0.02, y[2] + 0.123, z[1] - 0.02],
        ],
        UP,
    );
}

// ---- the floor and what carries it -----------------------------------------------

/// The floor: a bed mould, a course of big blocks standing a little
/// further out and pale paving.
fn floor(k: &mut Kit, l: &Lay, seed: u32) {
    let front = Fr::wall([0.0; 3], X);
    let (x0, x1) = (-l.w * 0.5, l.w * 0.5);
    block(
        k,
        &front,
        [x0 + 0.05, x1 - 0.05],
        [l.h - BED, l.h - 0.34],
        l.d - 0.05,
        &BEDS,
        seed ^ 0x61,
    );
    block(
        k,
        &front,
        [x0 - 0.05, x1 + 0.05],
        [l.h - 0.34, l.h - 0.03],
        l.d + 0.05,
        &BLOCKS,
        seed ^ 0x62,
    );
    stonework(
        k,
        &Fr::new([x0 - 0.05, l.h - 0.03, l.d + 0.05], X, NZ),
        [0.0, l.w + 0.1],
        [0.0, l.d + 0.05],
        &[],
        &PAVE,
        seed ^ 0x63,
    );
}

/// A stone of a web `hw` half thick about the frame `f`: the piece a
/// little inside its outline (the joint), its ink core behind it.
fn web(k: &mut Kit, f: &Fr, poly: &[P2], hw: f32, tone: usize) {
    plate(k.b(INK), f, poly, [-hw + 0.014, hw - 0.014]);
    plate(k.b(tone), f, &shrink(poly, 0.05), [-hw, hw]);
}

/// A hanging pendant's rings from its tip up: (height, radius).
const PENDANT: [P2; 14] = [
    [0.0, 0.0],
    [0.07, 0.05],
    [0.12, 0.085],
    [0.17, 0.05],
    [0.19, 0.03],
    [0.21, 0.07],
    [0.23, 0.11],
    [0.27, 0.11],
    [0.29, 0.07],
    [0.33, 0.075],
    [0.36, 0.13],
    [0.42, 0.15],
    [0.44, 0.11],
    [0.5, 0.13],
];

/// A fleuron on a stalk: (height, radius) of a four-sided turning.
const FLEURON: [P2; 11] = [
    [0.0, 0.028],
    [0.05, 0.028],
    [0.07, 0.07],
    [0.1, 0.07],
    [0.12, 0.032],
    [0.17, 0.032],
    [0.2, 0.095],
    [0.24, 0.095],
    [0.27, 0.035],
    [0.33, 0.045],
    [0.42, 0.0],
];

/// A fin under the floor about `cx`, from the wall out to `nose`, its top
/// at `y0`: a half arch of wedge stones sweeping from the pendant's cap up
/// to the nose, a post over the pendant, a pointed arch back to a post on
/// the wall, ribs along both curves, foiled eyes in the spandrels, a wall
/// corbel, the pendant and a carved leaf on the nose.
fn fin(k: &mut Kit, cx: f32, y0: f32, nose: f32, seed: u32) {
    let mut r = Rng::new(seed);
    let hw = FIN;
    let f = Fr::wall([cx, 0.0, 0.0], Z);
    let (zk, yk) = (nose * 0.6, y0 - KNEE);
    // The half arch: a quarter of an oval about `c`.
    let (a, bb) = (nose - zk, 0.6);
    let c = [nose, yk];
    let n = 7usize;
    let s_pt = |i: usize| -> P2 {
        let t = i as f32 / n as f32 * PI * 0.5;
        [nose - a * t.cos(), yk + bb * t.sin()]
    };
    // Where the line from `c` through a point of the curve leaves the web:
    // on the post's line (true) or under the floor.
    let o_pt = |i: usize| -> (P2, bool) {
        let t = i as f32 / n as f32 * PI * 0.5;
        let (dx, dy) = (-a * t.cos(), bb * t.sin());
        let s_top = if dy > 1e-4 { (y0 - yk) / dy } else { f32::MAX };
        let s_post = if dx < -1e-4 { (zk - nose) / dx } else { f32::MAX };
        if s_post <= s_top {
            ([zk, yk + s_post * dy], true)
        } else {
            ([nose + s_top * dx, y0], false)
        }
    };
    for i in 0..n {
        let (p, q) = (s_pt(i), s_pt(i + 1));
        let ((op, kp), (oq, kq)) = (o_pt(i), o_pt(i + 1));
        let mut poly = vec![p, q, oq];
        if kp && !kq {
            poly.push([zk, y0]);
        }
        if (op[0] - p[0]).abs() + (op[1] - p[1]).abs() > 1e-4 {
            poly.push(op);
        }
        web(k, &f, &poly, hw, [ST + 1, ST + 2, SH + 1][r.pick(3)]);
    }
    for i in 0..n {
        let (p, q) = (s_pt(i), s_pt(i + 1));
        plate(
            k.b(DR + i % 2),
            &f,
            &[
                toward(p, c, 0.05),
                toward(q, c, 0.05),
                toward(q, c, -0.03),
                toward(p, c, -0.03),
            ],
            [-hw - 0.035, hw + 0.035],
        );
        if i >= 2 {
            let quad = [
                toward(p, c, -0.12),
                toward(q, c, -0.12),
                toward(q, c, -0.16),
                toward(p, c, -0.16),
            ]
            .map(|p| [p[0].max(zk - 0.08), p[1].min(y0 - 0.01)]);
            plate(k.b(DR), &f, &quad, [-hw - 0.016, hw + 0.016]);
        }
    }
    // The post over the pendant and the one on the wall, two stones each.
    let ym = lerp(yk, y0, 0.48);
    for z in [[0.0, 0.1], [zk - 0.1, zk]] {
        web(k, &f, &rect(z, [yk, ym]), hw, ST + 2);
        web(k, &f, &rect(z, [ym, y0]), hw, ST + 1);
    }
    // The arch between them.
    let (zc, hb) = (zk * 0.5, (zk - 0.2) * 0.5);
    let ys = yk + 0.04;
    let rise = (y0 - 0.14 - ys).min(0.52).max(hb);
    let ar = arch_r(zc, ys, hb, rise, 5);
    for (i, s) in ar.windows(2).enumerate() {
        web(
            k,
            &f,
            &[s[0], s[1], [s[1][0], y0], [s[0][0], y0]],
            hw,
            if i % 2 == 0 { SH + 1 } else { ST + 1 },
        );
    }
    let oc = [zc, ys + 0.05];
    for (i, s) in ar.windows(2).enumerate() {
        plate(
            k.b(DR + i % 2),
            &f,
            &[
                toward(s[0], oc, 0.04),
                toward(s[1], oc, 0.04),
                toward(s[1], oc, -0.03),
                toward(s[0], oc, -0.03),
            ],
            [-hw - 0.03, hw + 0.03],
        );
    }
    if hb > 0.3 {
        for s in [-1.0f32, 1.0] {
            eye(k, &f, [zc + s * hb * 0.7, y0 - 0.17], 0.1, hw, 0.02);
        }
    }
    // The wall corbel under the fin and its taper.
    let wx = [cx - hw - 0.04, cx + hw + 0.04];
    wbox(k.b(DR + 1), wx, [yk - 0.14, yk], [0.0, 0.26]);
    prism(
        k.b(DR),
        &[
            [wx[0], yk - 0.14, 0.0],
            [wx[1], yk - 0.14, 0.0],
            [wx[1], yk - 0.14, 0.24],
            [wx[0], yk - 0.14, 0.24],
        ],
        &[
            [cx - 0.05, yk - 0.42, 0.0],
            [cx + 0.05, yk - 0.42, 0.0],
            [cx + 0.05, yk - 0.42, 0.06],
            [cx - 0.05, yk - 0.42, 0.06],
        ],
    );
    // The cap over the pendant and the pendant, its rings in two tones.
    let zp = zk - 0.04;
    wbox(
        k.b(DR + 1),
        [cx - hw - 0.06, cx + hw + 0.06],
        [yk - 0.1, yk],
        [zp - 0.2, zp + 0.2],
    );
    let tip = [cx, yk - 0.6, zp];
    for (lo, hi, tone) in [(0, 5, DR + 1), (4, 9, DR), (8, 14, DR + 1)] {
        turned(k.b(tone), tip, &PENDANT[lo..hi], 8, PI / 8.0, 1.0);
    }
    // The nose under the floor's edge and the leaf carved on it.
    wbox(
        k.b(DR + 1),
        [cx - hw - 0.03, cx + hw + 0.03],
        [y0 - 0.27, y0],
        [nose - 0.07, nose + 0.04],
    );
    leaf(
        k,
        [cx, y0 - 0.1, nose + 0.07],
        NX,
        normalize([0.0, -1.0, 0.3]),
        0.3,
        PV + 2,
        SH + 1,
        Some(DR),
    );
}

/// A pointed arch along the front between two fins (`x`: their faces), in
/// the plane of the pendants' posts: strips of web up to the floor's bed,
/// a rib round it and a foiled eye in each spandrel.
fn front_arch(k: &mut Kit, x: P2, y0: f32, zk: f32) {
    let f = Fr::wall([0.0, 0.0, zk], X);
    let (cx, hw) = ((x[0] + x[1]) * 0.5, (x[1] - x[0]) * 0.5);
    if hw < 0.15 {
        return;
    }
    let ys = y0 - KNEE + 0.04;
    let rise = (y0 - 0.15 - ys).max(hw).min(y0 - 0.05 - ys);
    let ar = arch_r(cx, ys, hw, rise, 6);
    for (i, s) in ar.windows(2).enumerate() {
        let poly = [s[0], s[1], [s[1][0], y0], [s[0][0], y0]];
        plate(k.b(INK), &f, &poly, [-0.126, -0.014]);
        plate(
            k.b([SH + 1, ST, ST + 1][i % 3]),
            &f,
            &shrink(&poly, 0.05),
            [-0.14, 0.0],
        );
    }
    let oc = [cx, ys + 0.05];
    for (i, s) in ar.windows(2).enumerate() {
        plate(
            k.b(DR + i % 2),
            &f,
            &[
                toward(s[0], oc, 0.045),
                toward(s[1], oc, 0.045),
                toward(s[1], oc, -0.03),
                toward(s[0], oc, -0.03),
            ],
            [-0.17, 0.03],
        );
    }
    if hw > 0.4 {
        for s in [-1.0f32, 1.0] {
            eye(
                k,
                &f.out(-0.07),
                [cx + s * hw * 0.72, y0 - 0.16],
                0.09,
                0.07,
                0.02,
            );
        }
    }
}

// ---- the balustrade, its piers and their pinnacles --------------------------------

/// A pinnacle on `c` (the middle of its foot), `s` its scale: a tabernacle
/// of four gablets over blind lancets, buds at their feet and points, a
/// spire with crockets on its edges and a fleuron with four arms.
fn pinnacle(k: &mut Kit, c: V3, s: f32) {
    let (cx, y, cz) = (c[0], c[1], c[2]);
    let p = [cx, cz];
    let h = 0.125 * s;
    let (y1, y2) = (y + 0.05 * s, y + 0.36 * s);
    prism(k.b(DR + 1), &sq(p, h + 0.03 * s, y), &sq(p, h + 0.03 * s, y1));
    prism(k.b(DR), &sq(p, h, y1), &sq(p, h, y2));
    for f in faces(p, h) {
        flat(
            k.b(SH),
            &f,
            &lancet(h, h * 0.5, [y1 + 0.03 * s, y2 - 0.03 * s], 3),
            0.004,
        );
        slab(
            k.b(DR + 1),
            &f,
            &[
                [-0.035 * s, y2 - 0.03 * s],
                [2.0 * h + 0.035 * s, y2 - 0.03 * s],
                [h, y2 + 0.24 * s],
            ],
            [-0.03 * s, 0.035 * s],
        );
        bud(k.b(DR), f.at(h, y2 + 0.25 * s, 0.0), 0.03 * s);
    }
    for q in sq(p, h + 0.02 * s, y2 - 0.02 * s) {
        bud(k.b(DR + 1), q, 0.035 * s);
    }
    let base = sq(p, h * 0.92, y2);
    let tip = [cx, y2 + 0.9 * s, cz];
    prism(k.b(DR), &base, &[tip; 4]);
    for q in base {
        for t in [0.3f32, 0.52, 0.72] {
            let at = [
                lerp(q[0], tip[0], t),
                lerp(q[1], tip[1], t),
                lerp(q[2], tip[2], t),
            ];
            bud(k.b(DR + 1), at, 0.034 * s * (1.2 - t));
        }
    }
    let fy = tip[1] - 0.2 * s;
    turned(k.b(DR + 1), [cx, fy, cz], &FLEURON, 4, PI * 0.25, s);
    let (arm, thin) = (0.13 * s, 0.022 * s);
    let ya = [fy + 0.2 * s, fy + 0.245 * s];
    wbox(k.b(DR + 1), [cx - arm, cx + arm], ya, [cz - thin, cz + thin]);
    wbox(k.b(DR + 1), [cx - thin, cx + thin], ya, [cz - arm, cz + arm]);
}

/// A pier of half side `h` about `c` (x, z) from `y[0]` to `y[1]`: a
/// moulded foot, a blind lancet in each face, a cap and a pinnacle (`s`
/// its scale).
fn pier(k: &mut Kit, c: P2, h: f32, y: P2, s: f32) {
    prism(
        k.b(DR + 1),
        &sq(c, h + 0.04, y[0]),
        &sq(c, h + 0.04, y[0] + 0.11),
    );
    prism(
        k.b(DR),
        &sq(c, h + 0.04, y[0] + 0.11),
        &sq(c, h, y[0] + 0.17),
    );
    prism(k.b(ST + 2), &sq(c, h, y[0] + 0.17), &sq(c, h, y[1]));
    for f in faces(c, h) {
        let (v0, v1) = (y[0] + 0.27, y[1] - 0.09);
        flat(k.b(SH + 1), &f, &lancet(h, h * 0.52, [v0, v1], 4), 0.004);
        let sp = v1 - arch_rise(h * 0.52);
        for side in [-1.0f32, 1.0] {
            let (p, q) = (
                arc_pt(h, sp, h * 0.52, side, 0.28),
                arc_pt(h, sp, h * 0.52, side, 0.72),
            );
            let tip = [lerp((p[0] + q[0]) * 0.5, h, 0.5), (p[1] + q[1]) * 0.5 - 0.015];
            flat(k.b(ST + 2), &f, &[p, q, tip], 0.006);
        }
        if k.fine {
            flat(
                k.b(HI),
                &f,
                &rect([h * 0.48 - 0.024, h * 0.48 - 0.006], [v0 + 0.03, sp]),
                0.006,
            );
        }
    }
    prism(k.b(DR), &sq(c, h, y[1]), &sq(c, h + 0.05, y[1] + 0.05));
    prism(
        k.b(DR + 1),
        &sq(c, h + 0.05, y[1] + 0.05),
        &sq(c, h + 0.05, y[1] + 0.1),
    );
    prism(
        k.b(DR),
        &sq(c, h + 0.05, y[1] + 0.1),
        &sq(c, 0.16 * s, y[1] + 0.15),
    );
    pinnacle(k, [c[0], y[1] + 0.15, c[1]], s);
}

/// A balustrade over `u` of the surface `f` (its outer face) standing on
/// `y`: a plinth, little shafts, a stone screen of trefoiled pointed
/// openings with foiled eyes between them, a weathered coping.
fn arcade(k: &mut Kit, f: &Fr, u: P2, y: f32, seed: u32) {
    let len = u[1] - u[0];
    if len < 0.25 {
        return;
    }
    let mut r = Rng::new(seed);
    let n = (len / 0.4).round().max(1.0) as u32;
    let pw = len / n as f32;
    let (sp, top) = (y + 0.5, y + 0.86);
    // The plinth and the coping, in lengths.
    let cut = (len / 0.75).ceil().max(1.0) as u32;
    let prof = [
        [-SCREEN - 0.09, top],
        [0.07, top],
        [0.07, top + 0.07],
        [0.02, top + 0.12],
        [-SCREEN - 0.04, top + 0.12],
        [-SCREEN - 0.09, top + 0.07],
    ];
    plate(
        k.b(INK),
        f,
        &rect(u, [y + 0.01, y + 0.09]),
        [-SCREEN - 0.06, 0.03],
    );
    plate(
        k.b(INK),
        f,
        &rect(u, [top + 0.01, top + 0.11]),
        [-SCREEN - 0.075, 0.055],
    );
    for i in 0..cut {
        let (a, c) = (
            u[0] + i as f32 / cut as f32 * len,
            u[0] + (i + 1) as f32 / cut as f32 * len,
        );
        plate(
            k.b(DR + r.pick(2)),
            f,
            &rect([a + 0.012, c - 0.012], [y, y + 0.1]),
            [-SCREEN - 0.07, 0.04],
        );
        dprism(k.b(DR + r.pick(2)), f, &prof, [a + 0.01, c - 0.01]);
        face(
            k.b(PV + 1 + r.pick(2)),
            &[
                f.at(a + 0.02, top + 0.123, 0.012),
                f.at(c - 0.02, top + 0.123, 0.012),
                f.at(c - 0.02, top + 0.123, -SCREEN - 0.032),
                f.at(a + 0.02, top + 0.123, -SCREEN - 0.032),
            ],
            UP,
        );
        if k.fine {
            flat(
                k.b(HI),
                f,
                &rect([a + 0.04, lerp(a, c, r.r(0.5, 0.9))], [top + 0.04, top + 0.06]),
                0.073,
            );
        }
    }
    // The shafts.
    for i in 0..=n {
        shaft(
            k,
            f.at(u[0] + i as f32 * pw, y + 0.1, -SCREEN * 0.5),
            sp - y - 0.1,
            0.034,
            8,
        );
    }
    // The screen: each opening's two halves, its soffit and its cusps.
    let hw = pw * 0.5 - 0.035;
    let d = [-SCREEN, 0.0];
    for i in 0..n {
        let cx = u[0] + (i as f32 + 0.5) * pw;
        let a = arch(cx, sp, hw, 4);
        let tone = DR + (i as usize) % 2;
        let mut left = vec![[cx - pw * 0.5, top], [cx - pw * 0.5, sp]];
        left.extend(&a[..=4]);
        left.push([cx, top]);
        fan2(k.b(tone), f, &left, d);
        let mut right = vec![[cx + pw * 0.5, top], [cx, top]];
        right.extend(&a[4..]);
        right.push([cx + pw * 0.5, sp]);
        fan2(k.b(tone), f, &right, d);
        let open = f.at(cx, sp + hw * 0.5, -SCREEN * 0.5);
        for s in a.windows(2) {
            let quad = [
                f.at(s[0][0], s[0][1], d[1]),
                f.at(s[1][0], s[1][1], d[1]),
                f.at(s[1][0], s[1][1], d[0]),
                f.at(s[0][0], s[0][1], d[0]),
            ];
            // The soffit faces the opening.
            let away = add(mid(&quad), sub(mid(&quad), open));
            face_away(k.b(ST + 1), &quad, away);
        }
        for side in [-1.0f32, 1.0] {
            let (p, q) = (
                arc_pt(cx, sp, hw, side, 0.3),
                arc_pt(cx, sp, hw, side, 0.7),
            );
            let tip = [lerp((p[0] + q[0]) * 0.5, cx, 0.52), (p[1] + q[1]) * 0.5 - 0.015];
            plate(k.b(tone), f, &[p, q, tip], [d[0] + 0.012, d[1] - 0.012]);
        }
    }
    for i in 0..=n {
        let cu = u[0] + i as f32 * pw;
        if i > 0 && i < n {
            eye(
                k,
                &f.out(-SCREEN * 0.5),
                [cu, sp + 0.25],
                0.055,
                SCREEN * 0.5,
                0.012,
            );
        }
    }
}

// ---- the balcony ---------------------------------------------------------------

/// Ivy from the left pier's cap down the wall, and on the wall's top.
fn ivy(k: &mut Kit, l: &Lay, px: f32, ptop: f32, seed: u32) {
    let front = Fr::wall([0.0; 3], X);
    let x = -px;
    // The wall's top from its toothed end to the pier.
    let top_end = (x - 0.3 - (l.xl + 0.3)).max(0.2);
    vine(
        k,
        &front.out(0.07),
        &[
            [x - 0.28, l.yt + 0.05],
            [x - 0.45, l.yt - 0.5],
            [x - 0.33, l.yt - 1.1],
            [x - 0.52, l.yt - 1.7],
            [x - 0.4, l.yt - 2.3],
        ],
        0.03,
        0.22,
        26,
        [0.11, 0.16],
        seed ^ 0xa1,
    );
    vine(
        k,
        &front.out(0.31),
        &[
            [x - 0.32, ptop + 0.1],
            [x + 0.02, ptop + 0.2],
            [x + 0.26, ptop + 0.06],
        ],
        0.02,
        0.15,
        15,
        [0.11, 0.16],
        seed ^ 0xa2,
    );
    vine(
        k,
        &Fr::new([l.xl + 0.3, l.yt + 0.04, 0.02], X, NZ),
        &[[0.0, 0.2], [top_end * 0.5, 0.3], [top_end, 0.22]],
        0.02,
        0.12,
        8,
        [0.09, 0.13],
        seed ^ 0xa3,
    );
}

fn balcony(k: &mut Kit, l: &Lay, seed: u32) {
    let front = Fr::wall([0.0; 3], X);
    let win = Win {
        cx: 0.0,
        sill: l.h + 0.1,
        hw: 0.52,
        spring: l.h + 1.65,
    };
    // The wall, its window and the two piers on shafts beside it.
    let px = 1.1;
    let (cap, ptop) = (l.h + 2.0, l.yt + 0.2);
    let holes = [
        win.hole(),
        [-px - 0.18, cap, -px + 0.18, l.yt],
        [px - 0.18, cap, px + 0.18, l.yt],
    ];
    wall(k, l, &holes, seed);
    window(k, &front, &win, seed ^ 0x21);
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        pilaster(
            k,
            &front,
            s * px,
            [l.h, cap, ptop],
            l.yt,
            seed ^ (0x24 + i as u32),
        );
    }
    // The floor on its fins and arches.
    floor(k, l, seed);
    let (y0, nose) = (l.h - BED, l.d - 0.1);
    let fins = ((l.w / 1.5).round() as usize + 1).max(2);
    let xs: Vec<f32> = (0..fins)
        .map(|i| {
            lerp(
                -l.w * 0.5 + 0.32,
                l.w * 0.5 - 0.32,
                i as f32 / (fins - 1) as f32,
            )
        })
        .collect();
    for (i, &x) in xs.iter().enumerate() {
        fin(k, x, y0, nose, seed ^ (i as u32 * 77 + 5));
    }
    for w in xs.windows(2) {
        front_arch(k, [w[0] + FIN, w[1] - FIN], y0, nose * 0.6);
    }
    // The balustrade round the floor's three free sides, a pier at each
    // corner and one against the wall at each end.
    let (e, zc) = (l.w * 0.5 - PIER, l.d - PIER);
    let side = zc - PIER - 0.26;
    arcade(
        k,
        &Fr::wall([0.0, 0.0, zc + SCREEN * 0.5], X),
        [-e + PIER, e - PIER],
        l.h,
        seed ^ 0x31,
    );
    arcade(
        k,
        &Fr::wall([e + SCREEN * 0.5, 0.0, zc - PIER], NZ),
        [0.0, side],
        l.h,
        seed ^ 0x32,
    );
    arcade(
        k,
        &Fr::wall([-e - SCREEN * 0.5, 0.0, 0.26], Z),
        [0.0, side],
        l.h,
        seed ^ 0x33,
    );
    for s in [-1.0f32, 1.0] {
        pier(k, [s * e, zc], PIER, [l.h, l.h + 1.12], 1.0);
        pier(k, [s * e, 0.13], 0.13, [l.h, l.h + 1.04], 0.62);
    }
    ivy(k, l, px, ptop, seed);
}

/// The plain balcony the asset was before column 171: a slab on two
/// brackets, an iron railing of balusters and a glazed door on a wall.
fn plain(v: &Values) -> Output {
    let (w, d, h) = (v.f("width"), v.f("depth"), v.f("height"));
    let mut wall = sh::block([w + 2.0, h + 3.0, 0.3], [0.0, 0.0, -0.15]);
    geo::merge(
        &mut wall,
        &sh::block([w, 0.18, d], [0.0, h - 0.18, d * 0.5]),
    );
    // Brackets under the slab (one each side).
    for x in [-w * 0.4, w * 0.4] {
        let mut m = b::extrude_x(
            &[
                [0.0, h - 0.18],
                [0.0, h - 0.18 - d * 0.7],
                [-d * 0.8, h - 0.18],
            ],
            0.12,
        );
        geo::transform(&mut m, [1.0; 3], [x, 0.0, 0.0]);
        geo::merge(&mut wall, &m);
    }
    let mut rail = geo::Mesh::default();
    let top = h + 1.0;
    let corners = [
        [-w * 0.5 + 0.03, 0.02],
        [-w * 0.5 + 0.03, d - 0.03],
        [w * 0.5 - 0.03, d - 0.03],
        [w * 0.5 - 0.03, 0.02],
    ];
    for s in corners.windows(2) {
        let (a, c) = (s[0], s[1]);
        geo::merge(
            &mut rail,
            &b::bar([a[0], top, a[1]], [c[0], top, c[1]], 0.05, 0.05),
        );
        let len = ((c[0] - a[0]).powi(2) + (c[1] - a[1]).powi(2)).sqrt();
        let n = (len / 0.12) as u32;
        for i in 0..=n {
            let t = i as f32 / n.max(1) as f32;
            let (x, z) = (a[0] + (c[0] - a[0]) * t, a[1] + (c[1] - a[1]) * t);
            geo::merge(&mut rail, &b::bar([x, h, z], [x, top, z], 0.02, 0.02));
        }
    }
    let door = b::cbox([0.9, 2.1, 0.06], [0.0, h + 1.05, 0.01]);
    Output::Parts(vec![
        Part::new(wall, [0.7, 0.66, 0.6]),
        Part::new(rail, v.color("color")).material("metal"),
        Part::new(door, [0.12, 0.16, 0.2]).material("glass"),
    ])
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain(&Values::defaults(&PLAIN));
    }
    let dens = v.density();
    let mut k = Kit {
        m: (0..BINS).map(|_| MeshBuilder::new()).collect(),
        fine: dens >= 0.95,
        coarse: (1.0 / dens.clamp(0.2, 1.0)).sqrt(),
        ivy: v.f("ivy").clamp(0.0, 1.5) * dens.min(1.0),
    };
    let (w, d, h) = (
        v.f("width").clamp(3.2, 6.0),
        v.f("depth").clamp(1.6, 2.5),
        v.f("height").clamp(2.2, 9.0),
    );
    let l = Lay {
        w,
        d,
        h,
        yt: h + OVER,
        xl: -w * 0.5 - 0.3,
        xr: w * 0.5 + 0.14,
    };
    balcony(&mut k, &l, seed);

    // The parts: each tone its own flat colour, the glass glowing.
    let stone = v.color("color");
    let tint = |i: usize| -> V3 {
        let t = TONES[i];
        if (ST..IVY).contains(&i) {
            std::array::from_fn(|c| (t[c] * stone[c] / COLOR[c]).min(1.0))
        } else {
            t
        }
    };
    let glow = |c: V3, it: f32, o: u32| {
        sp::GLOW_BULB_WHITE
            .variant(0)
            .extras(0)
            .set_colour(0, c)
            .number(0, it / 8.0)
            .seed(seed ^ o)
    };
    let mut parts = Vec::with_capacity(BINS);
    for (i, mb) in k.m.into_iter().enumerate() {
        let mut m = mb.finish();
        if m.indices.is_empty() {
            continue;
        }
        sh::fix_winding(&mut m);
        // A leaf's tip that hangs under the ground is pressed up to it.
        for p in &mut m.vertices {
            p[1] = p[1].max(0.0);
        }
        parts.push(match i {
            GLASS => Part::surfaced(m, glow(GLOW[0], 1.0, 1)),
            GLASS_DEEP => Part::surfaced(m, glow(GLOW[1], 0.95, 2)),
            _ => Part::new(m, tint(i)),
        });
    }
    Output::Parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(d: f32, seed: u32) -> Output {
        generate(&Values::defaults(&PARAMS).with_density(d), seed)
    }

    #[test]
    fn the_gothic_balcony_stands_on_the_ground_within_its_budget() {
        let (hi, lo) = (
            make(1.0, 7),
            make(evani_procedural::detail::Density::for_tier("low"), 7),
        );
        let (t_hi, t_lo) = (hi.triangles(), lo.triangles());
        println!(
            "architecture-balconies (Gothic Hand-Drawn): {t_hi} triangles at High, {t_lo} at Low"
        );
        // Evani.commons takes an object of up to 100,000 triangles at High.
        assert!(
            hi.is_valid() && lo.is_valid() && t_hi < 100_000 && t_hi > 20_000 && t_lo < t_hi,
            "{t_hi} / {t_lo}"
        );
        let (lo_b, hi_b) = hi.bounds().unwrap_or(([0.0; 3], [0.0; 3]));
        assert!(lo_b[1] > -1e-3, "base at {}", lo_b[1]);
        // A 3.6 m balcony on 4 m of wall; the wall under half a metre thick
        // and the floor 2 m out of it; the piers' caps near 6 m.
        assert!(
            hi_b[0] - lo_b[0] > 3.8 && hi_b[0] - lo_b[0] < 4.6,
            "length {}",
            hi_b[0] - lo_b[0]
        );
        assert!(
            hi_b[2] - lo_b[2] > 2.5 && hi_b[2] - lo_b[2] < 3.0,
            "depth {}",
            hi_b[2] - lo_b[2]
        );
        assert!(hi_b[1] > 5.7 && hi_b[1] < 6.4, "top at {}", hi_b[1]);
    }

    #[test]
    fn every_size_builds_and_a_seed_gives_one_balcony() {
        for (width, depth, height, ivy) in [
            (3.2, 1.6, 2.2, 0.0),
            (3.6, 2.05, 2.2, 1.0),
            (6.0, 2.5, 9.0, 1.5),
        ] {
            let mut v = Values::defaults(&PARAMS);
            for (name, x) in [
                ("width", width),
                ("depth", depth),
                ("height", height),
                ("ivy", ivy),
            ] {
                v.set(name, evani_procedural::spec::Value::F32(x));
            }
            let o = generate(&v, 3);
            assert!(
                o.is_valid() && o.triangles() > 20_000 && o.triangles() < 100_000,
                "width {width}: {} triangles",
                o.triangles()
            );
            assert!(o.bounds().is_some_and(|(lo, _)| lo[1] > -1e-3));
        }
        assert!(make(1.0, 11) == make(1.0, 11), "the same seed, the same balcony");
        assert!(make(1.0, 11) != make(1.0, 12), "another seed lays other stones");
    }

    #[test]
    fn only_the_glass_glows() {
        let Output::Parts(ps) = make(1.0, 7) else {
            panic!("parts")
        };
        assert_eq!(
            ps.iter().filter(|p| p.surface.is_some()).count(),
            2,
            "the bright panes and the deeper ground"
        );
        // The drawing's tones: cold (blue over red) and dark to pale.
        let flat: Vec<&Part> = ps.iter().filter(|p| p.surface.is_none()).collect();
        assert!(
            flat.len() >= 13 && flat.iter().all(|p| p.color[2] >= p.color[0]),
            "every flat tone is a cold grey"
        );
        assert!(
            flat.iter().any(|p| p.color[1] < 0.02) && flat.iter().any(|p| p.color[1] > 0.4),
            "ink to pale leaf"
        );
    }

    #[test]
    fn the_registry_builds_the_drawing_and_keeps_the_plain_balcony() {
        use evani_core::params::ParamRegistry;
        let lib = crate::registry();
        let g = lib
            .generate(
                &ParamRegistry::new(),
                "architecture-balconies",
                evani_procedural::REALISM,
            )
            .unwrap();
        assert!(
            g.output.is_valid() && g.output.triangles() > 20_000 && g.output.triangles() < 100_000
        );
        assert!(g.output.bounds().is_some_and(|(lo, _)| lo[1] >= -1e-3));
        // `photoreal` 1: the slab on brackets with its iron railing.
        let mut v = Values::defaults(&PARAMS);
        v.set("photoreal", evani_procedural::spec::Value::F32(1.0));
        let old = generate(&v, 7);
        assert!(old.is_valid() && old.triangles() < 3_000);
        let Output::Parts(ps) = old else {
            panic!("parts")
        };
        assert_eq!(ps.len(), 3, "wall, railing and door");
    }

    #[test]
    fn an_arch_is_drawn_with_a_compass() {
        // Equilateral: each side's centre is the other springing.
        let a = arch(1.0, 2.0, 0.5, 6);
        assert_eq!(a.len(), 13);
        assert!(
            (a[0][0] - 0.5).abs() < 1e-4
                && (a[12][0] - 1.5).abs() < 1e-4
                && (a[6][0] - 1.0).abs() < 1e-4
        );
        assert!((a[6][1] - (2.0 + arch_rise(0.5))).abs() < 1e-3);
        for p in &a[..=6] {
            let r = (p[0] - 1.5).hypot(p[1] - 2.0);
            assert!((r - 1.0).abs() < 1e-3, "on the arc about the far springing");
        }
        // A lower arch still ends on its point, and never dips under a round one.
        let low = arch_r(0.0, 0.0, 1.0, 1.2, 5);
        assert!((low[5][0]).abs() < 1e-4 && (low[5][1] - 1.2).abs() < 1e-4);
        let round = arch_r(0.0, 0.0, 1.0, 0.4, 5);
        assert!((round[5][1] - 1.0).abs() < 1e-4);
        let p = arc_pt(1.0, 2.0, 0.5, -1.0, 1.0);
        assert!((p[0] - 1.0).abs() < 1e-4 && (p[1] - (2.0 + arch_rise(0.5))).abs() < 1e-3);
        let pieces = cut_rect([0.0, 0.0, 4.0, 2.0], &[[1.0, 0.5, 2.0, 1.5]]);
        let left: f32 = pieces.iter().map(|p| (p[2] - p[0]) * (p[3] - p[1])).sum();
        assert_eq!(pieces.len(), 4);
        assert!((left - 7.0).abs() < 1e-4, "8 less the hole's 1");
    }
}
