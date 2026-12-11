// evani-block material: material-concrete-smooth 80
// evani-block seed: concrete_gothic::SEED
// evani-block heap: concrete_gothic::piece(seed, 1.0)
//! Smooth concrete, Gothic Hand-Drawn (Evani.commons column 190,
//! 2026-12-03): the catalogue's `concrete.smooth` ("Concrete, smooth",
//! buildings, plaster and concrete) shown the way its reference shows it:
//! one tall block of cast concrete on a moulded plinth, a pointed niche let
//! into its front, drawn in ink. A material item, so a studio shot, the
//! Material library or a game shows the concrete on a real piece at its real
//! scale.
//!
//! The block, its front to +z, its middle on the origin, standing on y = 0:
//!
//! - **The body.** Eighty centimetres square and a little over a metre
//!   high, its top rim chamfered all round.
//! - **The plinth.** A base course four and a half centimetres proud of the
//!   body, a sloped weathering, a fillet and a second slope up to the body.
//! - **The niche.** A pointed arch (two arcs struck from the springing line,
//!   a little under equilateral) let into the front in three steps: two
//!   orders of moulding and a deep panel at the back. Its jambs carry a slim
//!   eight-sided shaft each, on a square base, under a capital (a necking
//!   ring, a flared bell and a square abacus) that the orders spring from. A
//!   hood mould stands proud round the outer arch. In the panel's head, a
//!   cusped inner arch and a three-lobed foil with a sliver of pale blue
//!   glass behind it.
//! - **The hand.** The style is in the shapes and the tones: every form is
//!   faceted, so the engine's ink outline finds its edges; the concrete is
//!   laid in near tones of one cold blue-grey (the faces, the mouldings, the
//!   reveals, the lit tops); the trowel's marks and the pen's are real thin
//!   geometry over it: slanting scumbled strokes a shade darker or paler,
//!   soft ragged mottles, the concrete's small air holes, a few hairline
//!   cracks and chips, dark pen strokes, and pale broken lines along the
//!   arrises that catch the light.
//!
//! The paint is the catalogue's smooth concrete
//! ([`presets::CONCRETE_SMOOTH`], the plaster recipe's cast concrete) tinted
//! to each tone, so a game that lists the `plaster` recipe draws it the
//! same; without the recipe stage every part draws flat in its tone.
//!
//! Written fresh for Evani.Dev. The frame, face, loft, lathe, bar, stroke,
//! pointed-arch and foil helpers are this library's Gothic wall's (column
//! 175), copied so the module stands alone.
//!
//! [`piece`] is the whole block; [`piece_with`] under a [`Look`] of your own.

use evani_procedural::Part;
use evani_procedural::geo::{Mesh, MeshBuilder, normalize};
use evani_procedural::shapes as sh;
use evani_procedural::surface::{self, Surface, presets};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The art style this geometry is the item's look in (Gothic Hand-Drawn).
pub const STYLE: &str = "WK16";
/// The seed the block is scored at (column 190).
pub const SEED: u32 = 190;
/// The body's half width, the height of its foot (the plinth's top) and of
/// its top (m).
pub const HALF: f32 = 0.4;
pub const FLOOR: f32 = 0.19;
pub const TOP: f32 = 1.05;
/// The plinth's half width (m).
pub const P_HALF: f32 = 0.445;
/// The top rim's chamfer (m).
const CH: f32 = 0.014;
/// The niche: the height its arches spring from, the half widths of the
/// outer arch, the second order and the panel, and how far each steps back.
const SPRING: f32 = 0.64;
const A0: f32 = 0.25;
const A1: f32 = 0.222;
const A2: f32 = 0.19;
const D1: f32 = 0.014;
const D2: f32 = 0.03;
const DEEP: f32 = 0.072;
/// The outer arch's arcs' radius over its width (under 1: a little under
/// equilateral, as the reference draws it).
const ARCH_K: f32 = 0.77;
/// Where the shafts stand (u either side of the middle) and how far proud.
const SHAFT_U: f32 = 0.22;
const SHAFT_Z: f32 = 0.012;
const SHAFT_R: f32 = 0.026;
/// How far the marks stand off the concrete (the mottles under the strokes).
const MOTTLE: f32 = 0.0006;
const LIFT: f32 = 0.0012;
/// The arch's curve steps (each half).
const ARC_N: u32 = 24;

const UP: V3 = [0.0, 1.0, 0.0];
const X: V3 = [1.0, 0.0, 0.0];
const NX: V3 = [-1.0, 0.0, 0.0];
const Z: V3 = [0.0, 0.0, 1.0];
const NZ: V3 = [0.0, 0.0, -1.0];

/// The concrete's base tone (linear): a cold blue-grey.
pub const COLOR: V3 = [0.23, 0.24, 0.28];
/// The glass in the foil (linear): a pale ice blue.
pub const GLASS: V3 = [0.24, 0.31, 0.42];
/// Ink (linear).
const INK: V3 = [0.01, 0.011, 0.016];

/// How many tones the block is laid in.
pub const TONES: usize = 9;

/// Which tone a face takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Dark ink: pen strokes, cracks, air holes.
    Ink = 0,
    /// The concrete's faces.
    Face = 1,
    /// Scumbles and mottles a shade darker.
    Dark = 2,
    /// Scumbles and mottles a shade paler.
    Pale = 3,
    /// The mouldings, shafts and capitals.
    Mould = 4,
    /// The reveals of the niche's steps.
    Reveal = 5,
    /// The lit tops: the top, the chamfers, the plinth's slopes.
    Lit = 6,
    /// Pale broken lines along the arrises.
    Rub = 7,
    /// The glass in the foil.
    Glass = 8,
}

/// Each tone's share of [`COLOR`] (ink and glass have their own).
const SHARE: [f32; TONES] = [0.0, 1.0, 0.87, 1.12, 1.06, 0.8, 1.1, 1.55, 0.0];

/// How the concrete is painted and drawn: every value a game or a studio
/// may tune.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// A multiplier on every tone (1: as scored).
    pub gain: f32,
    /// How far the cast concrete's own grain shows through the wash.
    pub rough: f32,
    /// How much pen and trowel work is drawn (1: all of it, 0: none).
    pub pen: f32,
    /// How many soft mottles lie under it (1: as scored, 0: none).
    pub mottle: f32,
}

impl Look {
    /// The look the block is scored at.
    pub const DEFAULT: Look = Look { gain: 1.0, rough: 0.25, pen: 1.0, mottle: 1.0 };
}

/// The meshes the block is laid into, by tone, and the mesh density.
struct Kit {
    m: [MeshBuilder; TONES],
    d: f32,
    pen: f32,
    mottle: f32,
    seed: u32,
}

impl Kit {
    fn at(&mut self, t: Tone) -> &mut MeshBuilder {
        &mut self.m[t as usize]
    }
}

/// A flat frame: the point (u, v) is `o` + u·`u` + v·`v`, `n` out of it.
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

    /// The same frame `h` further out.
    fn lift(&self, h: f32) -> Self {
        Self { o: add(self.o, mul(self.n, h)), ..*self }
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

fn mean(pts: &[V3]) -> V3 {
    let n = pts.len().max(1) as f32;
    mul(pts.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / n)
}

/// A flat polygon (a fan from its first point), its normal away from
/// `inside`.
fn face(m: &mut MeshBuilder, pts: &[V3], inside: V3) {
    if pts.len() < 3 {
        return;
    }
    let mut n = [0.0f32; 3];
    for (i, p) in pts.iter().enumerate() {
        let q = pts[(i + 1) % pts.len()];
        n[0] += (p[1] - q[1]) * (p[2] + q[2]);
        n[1] += (p[2] - q[2]) * (p[0] + q[0]);
        n[2] += (p[0] - q[0]) * (p[1] + q[1]);
    }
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

/// A flat patch on frame `f`.
fn patch(m: &mut MeshBuilder, f: &Frame, pts: &[P2]) {
    face(m, &f.all(pts), sub(f.o, f.n));
}

/// The flat faces between two loops of as many points, round their middle.
fn loft(m: &mut MeshBuilder, lo: &[V3], hi: &[V3]) {
    let n = lo.len().min(hi.len());
    let inside = mul(add(mean(lo), mean(hi)), 0.5);
    for i in 0..n {
        let j = (i + 1) % n;
        face(m, &[lo[i], lo[j], hi[j], hi[i]], inside);
    }
}

/// `n` points round `c` at radius `r`, the first at angle `phase`.
fn ring(c: V3, n: u32, r: f32, phase: f32) -> Vec<V3> {
    (0..n)
        .map(|i| {
            let a = phase + i as f32 / n as f32 * sh::TAU;
            add(c, [r * a.cos(), 0.0, r * a.sin()])
        })
        .collect()
}

/// A square's corner radius from its half width.
fn sq(half: f32) -> f32 {
    half * std::f32::consts::SQRT_2
}

/// A profile (radius, height over `c`) turned round the upright through
/// `c` in `n` flat sides, the first corner at `phase`. `cap` closes the top.
fn lathe(m: &mut MeshBuilder, c: V3, n: u32, phase: f32, prof: &[P2], cap: bool) {
    let at = |p: P2| ring(add(c, [0.0, p[1], 0.0]), n, p[0].max(1e-4), phase);
    for w in prof.windows(2) {
        loft(m, &at(w[0]), &at(w[1]));
    }
    if let (true, Some(top)) = (cap, prof.last()) {
        let l = at(*top);
        face(m, &l, sub(mean(&l), UP));
    }
}

/// A square post round `c`: the profile's half widths turned in four sides.
fn square(m: &mut MeshBuilder, c: V3, prof: &[P2], cap: bool) {
    let prof: Vec<P2> = prof.iter().map(|p| [sq(p[0]), p[1]]).collect();
    lathe(m, c, 4, sh::PI * 0.25, &prof, cap);
}

/// A bar along `pts`, lying in the plane whose normal is `n`: `w(t)` wide
/// across (t: 0 at its start to 1 at its end), from `d[0]` to `d[1]` along
/// `n`. `closed` joins its end to its start.
fn bar(m: &mut MeshBuilder, pts: &[V3], n: V3, w: &dyn Fn(f32) -> f32, d: P2, closed: bool) {
    let k = pts.len();
    if k < 2 {
        return;
    }
    let total: f32 = pts.windows(2).map(|s| dot(sub(s[1], s[0]), sub(s[1], s[0])).sqrt()).sum::<f32>().max(1e-6);
    let base = m.mesh.vertices.len() as u32;
    let mut run = 0.0f32;
    let mut ends = [[[0.0f32; 3]; 4]; 2];
    for i in 0..k {
        let (prev, next) = if closed { (pts[(i + k - 1) % k], pts[(i + 1) % k]) } else { (pts[i.saturating_sub(1)], pts[(i + 1).min(k - 1)]) };
        if i > 0 {
            let s = sub(pts[i], pts[i - 1]);
            run += dot(s, s).sqrt();
        }
        let s = normalize(cross(n, sub(next, prev)));
        let leg = normalize(cross(n, sub(next, pts[i])));
        let mitre = if closed || (i > 0 && i + 1 < k) { 1.0 / dot(s, leg).clamp(0.6, 1.0) } else { 1.0 };
        let hw = w(run / total).max(0.0) * 0.5 * mitre;
        let (lo, hi) = (add(pts[i], mul(n, d[0])), add(pts[i], mul(n, d[1])));
        let (a, bb, c, dd) = (sub(lo, mul(s, hw)), add(lo, mul(s, hw)), add(hi, mul(s, hw)), sub(hi, mul(s, hw)));
        for (p, nn) in [(dd, n), (c, n), (bb, s), (c, s), (a, mul(s, -1.0)), (dd, mul(s, -1.0))] {
            m.vertex(p, nn);
        }
        if i == 0 {
            ends[0] = [a, bb, c, dd];
        }
        if i == k - 1 {
            ends[1] = [a, bb, c, dd];
        }
    }
    let segs = if closed { k } else { k - 1 };
    for i in 0..segs as u32 {
        let (p, q) = (base + i * 6, base + ((i + 1) % k as u32) * 6);
        for f in 0..3 {
            m.quad(p + f * 2, p + f * 2 + 1, q + f * 2 + 1, q + f * 2);
        }
    }
    if !closed {
        for (e, toward) in [(ends[0], sub(pts[0], pts[1])), (ends[1], sub(pts[k - 1], pts[k - 2]))] {
            if dot(sub(e[1], e[0]), sub(e[1], e[0])) > 1e-8 {
                face(m, &e, sub(mean(&e), toward));
            }
        }
    }
}

/// A pen or brush stroke: a thin lens from `a` to `c` on frame `f`, `w`
/// wide at its middle.
fn stroke(m: &mut MeshBuilder, f: &Frame, a: P2, c: P2, w: f32) {
    let (dx, dy) = (c[0] - a[0], c[1] - a[1]);
    let l = (dx * dx + dy * dy).sqrt().max(1e-6);
    let off = [-dy / l * w * 0.5, dx / l * w * 0.5];
    let q = |t: f32, k: f32| [a[0] + dx * t + off[0] * k, a[1] + dy * t + off[1] * k];
    patch(m, f, &[a, q(0.25, -0.8), q(0.5, -1.0), q(0.75, -0.8), c, q(0.75, 0.8), q(0.5, 1.0), q(0.25, 0.8)]);
}

/// Points along an arc round `c` from angle `a0` to `a1`.
fn arc(c: P2, r: f32, a0: f32, a1: f32, n: u32) -> Vec<P2> {
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        })
        .collect()
}

/// A pointed arch `w` wide springing from v = 0: two arcs of radius
/// `k`·`w` struck from the springing line, from its left foot over its
/// point to its right foot (2`n` + 1 points). With it, its rise.
fn pointed(w: f32, k: f32, n: u32) -> (Vec<P2>, f32) {
    let r = (k * w).max(w * 0.501);
    let cx = r - w * 0.5;
    let top = (-cx / r).clamp(-1.0, 1.0).acos();
    let mut pts = arc([cx, 0.0], r, sh::PI, top, n);
    let right: Vec<P2> = pts.iter().rev().skip(1).map(|p| [-p[0], p[1]]).collect();
    pts.extend(right);
    (pts, r * top.sin())
}

/// The arch `inset` inside a pointed arch of width `w` and radius share
/// `k`, struck from the same two points: its own width and radius share
/// (a negative inset: the arch outside it).
fn within(w: f32, k: f32, inset: f32) -> P2 {
    let w2 = (w - 2.0 * inset).max(1e-4);
    [w2, (k * w - inset) / w2]
}

/// How far either side of its middle a pointed arch `w` wide (radius share
/// `k`) reaches at `dy` over its springing; less than 0 over its point.
fn arch_half(w: f32, k: f32, dy: f32) -> f32 {
    if dy <= 0.0 {
        return w * 0.5;
    }
    let r = (k * w).max(w * 0.501);
    let h2 = r * r - dy * dy;
    if h2 <= 0.0 { -1.0 } else { h2.sqrt() - (r - w * 0.5) }
}

/// Whether (u, v) on the front lies in a niche of half width `a` (radius
/// share `k`) springing at [`SPRING`], from its foot up over its arch.
fn in_arch(p: P2, a: f32, k: f32) -> bool {
    let h = arch_half(2.0 * a, k, p[1] - SPRING);
    h >= 0.0 && p[0].abs() < h
}

/// A foil of `lobes` lobes in a circle of radius `r` round `c`: small
/// circles meeting in cusps, the first lobe at angle `phase` (a closed
/// loop).
fn foil(c: P2, r: f32, lobes: u32, phase: f32, n: u32) -> Vec<P2> {
    let k = lobes.max(3);
    let half_turn = sh::PI / k as f32;
    let off = r / (1.0 + half_turn.sin() * 1.08);
    let lobe = r - off;
    let (cs, sn) = (half_turn.cos(), half_turn.sin());
    let s = off * cs + (off * off * cs * cs - off * off + lobe * lobe).max(0.0).sqrt();
    let half = (s * sn).atan2(s * cs - off);
    let mut out = Vec::new();
    for q in 0..k {
        let turn = phase + q as f32 * 2.0 * half_turn;
        let (ct, st) = (turn.cos(), turn.sin());
        for i in 0..n {
            let a = -half + 2.0 * half * i as f32 / n as f32;
            let p = [off + lobe * a.cos(), lobe * a.sin()];
            out.push([c[0] + p[0] * ct - p[1] * st, c[1] + p[0] * st + p[1] * ct]);
        }
    }
    out
}

/// The front face's frame (u to the right, v up, out to +z).
const FRONT: Frame = Frame { o: [0.0, 0.0, HALF], u: X, v: UP, n: Z };

/// The outline of the arch `inset` inside the outer one (a negative inset:
/// outside it), springing at [`SPRING`] on the front: from its left foot
/// over its point to its right foot. With it, its width and radius share.
fn order(inset: f32, n: u32) -> (Vec<P2>, P2) {
    let wk = within(2.0 * A0, ARCH_K, inset);
    let (pts, _) = pointed(wk[0], wk[1], n);
    (pts.into_iter().map(|p| [p[0], SPRING + p[1]]).collect(), wk)
}

/// The body: its sides, its chamfered top and its front round the niche.
fn body(k: &mut Kit, n: u32) {
    let (h, t) = (HALF, TOP - CH);
    let inside = [0.0, 0.6, 0.0];
    for (a, b) in [([h, h], [h, -h]), ([h, -h], [-h, -h]), ([-h, -h], [-h, h])] {
        let quad = [[a[0], FLOOR, a[1]], [b[0], FLOOR, b[1]], [b[0], t, b[1]], [a[0], t, a[1]]];
        face(k.at(Tone::Face), &quad, inside);
    }
    // The chamfer all round and the top.
    let lo = vec![[-h, t, h], [h, t, h], [h, t, -h], [-h, t, -h]];
    let hi = vec![[-h + CH, TOP, h - CH], [h - CH, TOP, h - CH], [h - CH, TOP, -h + CH], [-h + CH, TOP, -h + CH]];
    loft(k.at(Tone::Lit), &lo, &hi);
    face(k.at(Tone::Lit), &hi, sub(mean(&hi), UP));
    // The front: either side of the niche, the jambs under its springing
    // and the spandrels over its arch.
    let m = k.at(Tone::Face);
    for s in [-1.0f32, 1.0] {
        let (u0, u1) = (s * h, s * A0);
        face(m, &FRONT.all(&[[u0, FLOOR], [u1, FLOOR], [u1, t], [u0, t]]), [0.0, 0.5, 0.0]);
        let (j0, j1) = (s * A0, s * A2);
        face(m, &FRONT.all(&[[j0, FLOOR], [j1, FLOOR], [j1, SPRING], [j0, SPRING]]), [0.0, 0.5, 0.0]);
    }
    let (outer, _) = order(0.0, n);
    for w in outer.windows(2) {
        face(m, &FRONT.all(&[w[0], w[1], [w[1][0], t], [w[0][0], t]]), [0.0, 0.5, 0.0]);
    }
}

/// The plinth: a base course, a sloped weathering, a fillet and a second
/// slope up to the body; its top is the niche's floor.
fn plinth(k: &mut Kit) {
    square(k.at(Tone::Face), [0.0; 3], &[[P_HALF, 0.0], [P_HALF, 0.112]], false);
    let slopes = [[P_HALF, 0.112], [P_HALF - 0.007, 0.12], [0.428, 0.142], [0.428, 0.163], [0.422, 0.168], [HALF, FLOOR]];
    square(k.at(Tone::Lit), [0.0; 3], &slopes, true);
}

/// The niche: its two orders of moulding, the reveals between its steps,
/// the deep panel, the shafts with their bases and capitals, the hood mould
/// and the head's cusps and foil. Its panel's point (v).
fn niche(k: &mut Kit, n: u32) -> f32 {
    let (o0, _) = order(0.0, n);
    let (o1, _) = order(A0 - A1, n);
    let (o2, w2) = order(A0 - A2, n);
    let (f1, f2, fd) = (FRONT.lift(-D1), FRONT.lift(-D2), FRONT.lift(-DEEP));
    // The orders' faces.
    for (a, b, f) in [(&o0, &o1, f1), (&o1, &o2, f2)] {
        for i in 0..a.len() - 1 {
            face(k.at(Tone::Mould), &f.all(&[a[i], a[i + 1], b[i + 1], b[i]]), sub(f.o, f.n));
        }
    }
    // The reveals: from each step back to the next, facing into the niche.
    let solid = |p: P2| -> V3 {
        // A point just outside the outline at p, in the concrete.
        let c = [0.0, SPRING - 0.2];
        let d = [p[0] - c[0], p[1] - c[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
        FRONT.at([p[0] + d[0] / l * 0.05, p[1] + d[1] / l * 0.05])
    };
    for (line, a, b) in [(&o0, FRONT, f1), (&o1, f1, f2), (&o2, f2, fd)] {
        for i in 0..line.len() - 1 {
            let (p, q) = (line[i], line[i + 1]);
            let mid = [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5];
            let quad = [a.at(p), a.at(q), b.at(q), b.at(p)];
            face(k.at(Tone::Reveal), &quad, add(solid(mid), mul(Z, -0.5 * DEEP)));
        }
    }
    // The jambs' reveals under the springing, from the front to the panel.
    for s in [-1.0f32, 1.0] {
        let (p, q) = ([s * A2, FLOOR], [s * A2, SPRING]);
        let quad = [FRONT.at(p), FRONT.at(q), fd.at(q), fd.at(p)];
        face(k.at(Tone::Reveal), &quad, add(FRONT.at([s * (A2 + 0.05), (FLOOR + SPRING) * 0.5]), mul(Z, -0.5 * DEEP)));
    }
    // The panel.
    let mut panel = vec![[-A2, FLOOR]];
    panel.extend(o2.iter().copied());
    panel.push([A2, FLOOR]);
    face(k.at(Tone::Face), &fd.all(&panel), sub(fd.o, fd.n));
    let (_, rise2) = pointed(w2[0], w2[1], n);
    let apex = SPRING + rise2;
    // The shafts: a square base, an eight-sided shaft, a capital.
    for s in [-1.0f32, 1.0] {
        let c = [s * SHAFT_U, 0.0, HALF + SHAFT_Z - 0.012];
        let m = k.at(Tone::Mould);
        square(m, c, &[[0.045, FLOOR], [0.045, FLOOR + 0.034], [0.04, FLOOR + 0.04]], true);
        let c8 = [s * SHAFT_U, 0.0, HALF + SHAFT_Z];
        let ph = sh::PI / 8.0;
        lathe(m, c8, 8, ph, &[[0.036, FLOOR + 0.04], [0.036, FLOOR + 0.052], [0.03, FLOOR + 0.06], [SHAFT_R, FLOOR + 0.066], [SHAFT_R, SPRING - 0.078]], false);
        lathe(m, c8, 8, ph, &[[SHAFT_R, SPRING - 0.078], [0.031, SPRING - 0.074], [0.031, SPRING - 0.066], [SHAFT_R, SPRING - 0.062], [0.043, SPRING - 0.032]], false);
        square(m, c, &[[0.05, SPRING - 0.032], [0.05, SPRING - 0.006], [0.046, SPRING]], true);
    }
    // The hood mould round the outer arch, its feet on the abaci.
    let (hood, _) = order(-0.013, n);
    bar(k.at(Tone::Mould), &FRONT.all(&hood), Z, &|_| 0.026, [0.0, 0.017], false);
    // The head: a cusped inner arch, its two cusps and a three-lobed foil
    // with glass behind it.
    let (inner, _) = order(A0 - A2 + 0.014, n);
    let inner: Vec<P2> = inner.into_iter().filter(|p| p[1] > SPRING + 0.08).collect();
    bar(k.at(Tone::Mould), &fd.all(&inner), Z, &|_| 0.016, [0.0, 0.016], false);
    let wi = within(w2[0], w2[1], 0.014);
    let (curve, _) = pointed(wi[0], wi[1], n);
    let from = curve[((n as f32 * 0.62).round() as usize).min(curve.len() - 1)];
    for s in [-1.0f32, 1.0] {
        let (px, py) = (s * from[0].abs(), SPRING + from[1]);
        let spur = [[px + s * 0.006, py + 0.002], [px - s * 0.05, py - 0.03]];
        bar(k.at(Tone::Mould), &fd.all(&spur), Z, &|t| 0.03 * (1.0 - t) + 0.002, [0.0, 0.016], false);
    }
    let fc = [0.0, apex - 0.115];
    let ring_pts = foil(fc, 0.062, 3, sh::PI * 0.5, (8.0 * k.d).max(4.0) as u32 + 2);
    bar(k.at(Tone::Mould), &fd.all(&ring_pts), Z, &|_| 0.012, [0.0, 0.016], true);
    let glass: Vec<P2> = ring_pts.iter().map(|p| [fc[0] + (p[0] - fc[0]) * 0.9, fc[1] + (p[1] - fc[1]) * 0.9]).collect();
    patch(k.at(Tone::Glass), &fd.lift(0.002), &glass);
    // The stem from the foil up to the inner arch's point.
    bar(k.at(Tone::Mould), &fd.all(&[[0.0, fc[1] + 0.06], [0.0, apex - 0.012]]), Z, &|_| 0.012, [0.0, 0.016], false);
    apex
}

/// The marks on one face: on frame `f`, in the box `bx` (u from, u to, v
/// from, v to), where `keep` says a point may be marked; `amount` scales
/// how many.
fn dress(k: &mut Kit, f: &Frame, bx: [f32; 4], keep: &dyn Fn(P2) -> bool, amount: f32, id: u32) {
    let [u0, u1, v0, v1] = bx;
    let area = ((u1 - u0) * (v1 - v0)).max(0.0) * amount;
    let seed = k.seed;
    let rn = |q: u32, j: u32, a: f32, c: f32| sh::range(seed ^ 0x51c0, id * 100_003 + q, j, a, c);
    let ok = |p: P2| p[0] > u0 && p[0] < u1 && p[1] > v0 && p[1] < v1 && keep(p);
    let (gm, gs) = (f.lift(MOTTLE), f.lift(LIFT));
    // Soft ragged mottles, drawn out along the trowel's slant.
    let mottles = (area * 26.0 * k.mottle * k.d).round() as u32;
    for q in 0..mottles {
        let c = [rn(q, 1, u0, u1), rn(q, 2, v0, v1)];
        let (r, long, turn) = (rn(q, 3, 0.025, 0.075), rn(q, 4, 1.2, 2.2), rn(q, 5, 0.9, 1.3));
        let sides = 9u32;
        let blot: Vec<P2> = (0..sides)
            .map(|j| {
                let a = j as f32 / sides as f32 * sh::TAU;
                let rr = r * rn(q, 10 + j, 0.7, 1.15);
                let (x, y) = (rr * long * a.cos(), rr * a.sin());
                [c[0] + x * turn.cos() - y * turn.sin(), c[1] + x * turn.sin() + y * turn.cos()]
            })
            .collect();
        if blot.iter().all(|p| ok(*p)) {
            let tone = if rn(q, 6, 0.0, 1.0) < 0.55 { Tone::Pale } else { Tone::Dark };
            patch(k.at(tone), &gm, &blot);
        }
    }
    // The trowel's scumbles: short slanting strokes a shade off the face.
    let strokes = (area * 950.0 * k.pen * k.d).round() as u32;
    for q in 0..strokes {
        let a = [rn(q, 21, u0, u1), rn(q, 22, v0, v1)];
        let (l, ang) = (rn(q, 23, 0.03, 0.085), rn(q, 24, 0.95, 1.3));
        let c = [a[0] + l * ang.cos(), a[1] + l * ang.sin()];
        let mid = [(a[0] + c[0]) * 0.5, (a[1] + c[1]) * 0.5];
        if ok(a) && ok(c) && ok(mid) {
            let tone = if rn(q, 25, 0.0, 1.0) < 0.5 { Tone::Pale } else { Tone::Dark };
            stroke(k.at(tone), &gs, a, c, rn(q, 26, 0.007, 0.015));
        }
    }
    // Dark pen strokes, fewer and finer.
    let pens = (area * 40.0 * k.pen * k.d).round() as u32;
    for q in 0..pens {
        let a = [rn(q, 31, u0, u1), rn(q, 32, v0, v1)];
        let (l, ang) = (rn(q, 33, 0.02, 0.06), rn(q, 34, 0.9, 1.35));
        let c = [a[0] + l * ang.cos(), a[1] + l * ang.sin()];
        if ok(a) && ok(c) {
            stroke(k.at(Tone::Ink), &gs.lift(0.0002), a, c, rn(q, 35, 0.0016, 0.003));
        }
    }
    // The concrete's small air holes.
    let holes = (area * 45.0 * k.pen * k.d).round() as u32;
    for q in 0..holes {
        let c = [rn(q, 41, u0, u1), rn(q, 42, v0, v1)];
        let r = rn(q, 43, 0.001, 0.0024);
        if ok(c) {
            let d = rn(q, 44, 0.0, sh::PI);
            let pts: Vec<P2> = (0..5u32)
                .map(|j| {
                    let a = d + j as f32 / 5.0 * sh::TAU;
                    let rr = r * rn(q, 45 + j, 0.7, 1.1);
                    [c[0] + rr * a.cos(), c[1] + rr * a.sin()]
                })
                .collect();
            patch(k.at(Tone::Ink), &gs.lift(0.0002), &pts);
        }
    }
    // A hairline crack or two, running down in a few jagged legs.
    let cracks = (area * 3.0 * k.pen).round() as u32;
    for q in 0..cracks {
        let mut p = [rn(q, 61, u0, u1), rn(q, 62, v0 + (v1 - v0) * 0.4, v1)];
        let mut pts = vec![p];
        for j in 0..5u32 {
            p = [p[0] + rn(q, 63 + j, -0.025, 0.025), p[1] - rn(q, 70 + j, 0.015, 0.04)];
            if !ok(p) {
                break;
            }
            pts.push(p);
        }
        if pts.len() > 2 {
            bar(k.at(Tone::Ink), &gs.lift(0.0002).all(&pts), f.n, &|t| 0.0035 * (1.0 - t) + 0.001, [0.0, 0.0004], false);
        }
    }
}

/// A pale broken line from `a` to `b` on frame `f`: the light an arris
/// catches, in dashes.
fn arris(k: &mut Kit, f: &Frame, a: P2, b: P2, id: u32) {
    let g = f.lift(LIFT);
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len = (dx * dx + dy * dy).sqrt().max(1e-6);
    let seed = k.seed;
    let (mut t, mut q) = (0.0f32, 0u32);
    while t < len && q < 64 {
        let rn = |j: u32, x: f32, c: f32| sh::range(seed ^ 0xa771, id * 128 + q, j, x, c);
        let end = (t + rn(1, 0.05, 0.2)).min(len);
        if rn(2, 0.0, 1.0) < 0.85 && end - t > 0.015 {
            let wob = rn(4, -0.0015, 0.0015);
            let p0 = [a[0] + dx * t / len, a[1] + dy * t / len];
            let p1 = [a[0] + dx * end / len + wob * dy / len, a[1] + dy * end / len - wob * dx / len];
            stroke(k.at(Tone::Rub), &g, p0, p1, rn(5, 0.003, 0.006));
        }
        t = end + rn(3, 0.01, 0.045);
        q += 1;
    }
}

/// Small chips along the arris from `a` to `b` on frame `f`: three-cornered
/// bites `into` the face, dark in their hollow with a pale lip.
fn chips(k: &mut Kit, f: &Frame, a: P2, b: P2, into: P2, count: u32, id: u32) {
    let g = f.lift(LIFT);
    let seed = k.seed;
    let along = [b[0] - a[0], b[1] - a[1]];
    let al = (along[0] * along[0] + along[1] * along[1]).sqrt().max(1e-6);
    let e = [along[0] / al, along[1] / al];
    for q in 0..(count as f32 * k.pen).round() as u32 {
        let rn = |j: u32, x: f32, c: f32| sh::range(seed ^ 0xc41b, id * 64 + q, j, x, c);
        let t = rn(1, 0.05, 0.95);
        let p = [a[0] + along[0] * t + into[0] * 0.002, a[1] + along[1] * t + into[1] * 0.002];
        let (l, r) = (rn(2, 0.008, 0.022), rn(3, 0.004, 0.01));
        let bite = [[p[0] - e[0] * l * 0.5, p[1] - e[1] * l * 0.5], [p[0] + e[0] * l * 0.5, p[1] + e[1] * l * 0.5], [p[0] + into[0] * r, p[1] + into[1] * r]];
        patch(k.at(Tone::Dark), &g, &bite);
        let lip = [bite[1], [bite[2][0] + into[0] * 0.0025 + e[0] * 0.002, bite[2][1] + into[1] * 0.0025 + e[1] * 0.002], bite[2]];
        patch(k.at(Tone::Rub), &g.lift(0.0002), &lip);
    }
}

/// Every face's marks, the arrises' light and the chips.
fn hand(k: &mut Kit, apex: f32) {
    let (h, t) = (HALF, TOP - CH);
    let m = 0.004;
    // The front, round the niche and its hood mould.
    let wk = within(2.0 * A0, ARCH_K, -0.04);
    let front_keep = move |p: P2| !in_arch(p, wk[0] * 0.5, wk[1]) && !(p[1] < SPRING + 0.01 && (p[0].abs() - SHAFT_U).abs() < 0.06);
    dress(k, &FRONT, [-h + m, h - m, FLOOR + m, t - m], &front_keep, 1.0, 1);
    let right = Frame { o: [h, 0.0, 0.0], u: NZ, v: UP, n: X };
    let left = Frame { o: [-h, 0.0, 0.0], u: Z, v: UP, n: NX };
    let back = Frame { o: [0.0, 0.0, -h], u: NX, v: UP, n: NZ };
    let all = |_: P2| true;
    dress(k, &right, [-h + m, h - m, FLOOR + m, t - m], &all, 1.0, 2);
    dress(k, &left, [-h + m, h - m, FLOOR + m, t - m], &all, 0.5, 3);
    dress(k, &back, [-h + m, h - m, FLOOR + m, t - m], &all, 0.4, 4);
    let top = Frame { o: [0.0, TOP, 0.0], u: X, v: NZ, n: UP };
    let ht = h - CH - m;
    dress(k, &top, [-ht, ht, -ht, ht], &all, 0.55, 5);
    // The panel, under its head's tracery.
    let fd = FRONT.lift(-DEEP);
    let wi = within(2.0 * A0, ARCH_K, A0 - A2 + 0.012);
    let panel_keep = move |p: P2| in_arch(p, wi[0] * 0.5, wi[1]) && p[1] < apex - 0.19;
    dress(k, &fd, [-A2 + m, A2 - m, FLOOR + m, apex], &panel_keep, 0.8, 6);
    // The plinth's base course.
    let pf = Frame { o: [0.0, 0.0, P_HALF], u: X, v: UP, n: Z };
    let pr = Frame { o: [P_HALF, 0.0, 0.0], u: NZ, v: UP, n: X };
    dress(k, &pf, [-P_HALF + m, P_HALF - m, m, 0.112 - m], &all, 0.5, 7);
    dress(k, &pr, [-P_HALF + m, P_HALF - m, m, 0.112 - m], &all, 0.5, 8);
    // The arrises' light: the top's rim, the body's corners, the plinth's.
    let r = h - CH - 0.004;
    arris(k, &top, [-r, -r], [r, -r], 1);
    arris(k, &top, [r, -r], [r, r], 2);
    arris(k, &top, [-r, -r], [-r, r], 3);
    arris(k, &FRONT, [-h + 0.004, FLOOR + 0.01], [-h + 0.004, t - 0.006], 4);
    arris(k, &FRONT, [h - 0.004, FLOOR + 0.01], [h - 0.004, t - 0.006], 5);
    arris(k, &FRONT, [-h + 0.01, t - 0.004], [h - 0.01, t - 0.004], 6);
    arris(k, &pf, [-P_HALF + 0.01, 0.108], [P_HALF - 0.01, 0.108], 7);
    arris(k, &pf, [-P_HALF + 0.004, 0.006], [-P_HALF + 0.004, 0.106], 8);
    arris(k, &pf, [P_HALF - 0.004, 0.006], [P_HALF - 0.004, 0.106], 9);
    let (rim, _) = order(-0.013, 2 * ARC_N);
    let hood = FRONT.lift(0.017);
    for (i, w) in rim.windows(2).enumerate().step_by(3) {
        arris(k, &hood, w[0], w[1], 20 + i as u32);
    }
    // Chips along the arrises.
    chips(k, &FRONT, [-h, t], [h, t], [0.0, -1.0], 7, 1);
    chips(k, &FRONT, [-h, FLOOR], [-h, t], [1.0, 0.0], 6, 2);
    chips(k, &FRONT, [h, FLOOR], [h, t], [-1.0, 0.0], 6, 3);
    chips(k, &right, [-h, t], [h, t], [0.0, -1.0], 5, 4);
    chips(k, &pf, [-P_HALF, 0.112], [P_HALF, 0.112], [0.0, -1.0], 8, 5);
}

fn done(m: MeshBuilder) -> Mesh {
    let mut m = m.finish();
    sh::fix_winding(&mut m);
    m
}

/// A painted tone `rgb`: the catalogue's smooth concrete, tinted, so it
/// draws as a matt wash with a soft mottle and a fine grain; `rough` is how
/// far the cast shows.
fn wash(rgb: V3, rough: f32, seed: u32) -> Surface {
    surface::concrete_preset(presets::CONCRETE_SMOOTH, 2)
        .tint(rgb)
        .extras(32)
        .set_colour(1, [rgb[0] * 0.72, rgb[1] * 0.73, rgb[2] * 0.76])
        .set_colour(2, [rgb[0] * 1.35, rgb[1] * 1.35, rgb[2] * 1.33])
        .number(0, 0.92)
        .number(1, 0.3)
        .number(2, 0.1)
        .number(5, 0.12)
        .number(6, 0.4)
        .number(7, 0.08)
        .number(8, rough)
        .number(9, 0.4)
        .seed(seed)
        .scale(0.6)
}

/// A tone's paint under `look`.
fn paint(tone: Tone, seed: u32, look: &Look) -> Surface {
    let g = look.gain.clamp(0.1, 4.0);
    let rgb = match tone {
        Tone::Ink => INK,
        Tone::Glass => GLASS,
        t => mul(COLOR, SHARE[t as usize]),
    };
    let rgb = [(rgb[0] * g).min(1.0), (rgb[1] * g).min(1.0), (rgb[2] * g).min(1.0)];
    let rough = match tone {
        Tone::Ink | Tone::Rub | Tone::Glass => 0.0,
        _ => look.rough,
    };
    wash(rgb, rough, seed ^ (tone as u32 + 1).wrapping_mul(0x9e37))
}

/// The smooth concrete as a paint for any mesh (a wall, a lintel, a step):
/// the faces' tone under the default look. A game lists the `plaster`
/// recipe to draw it.
pub fn surface(seed: u32) -> Surface {
    paint(Tone::Face, seed, &Look::DEFAULT)
}

/// [`piece`] under a look of your own.
pub fn piece_with(seed: u32, density: f32, look: &Look) -> Vec<Part> {
    let d = density.clamp(0.25, 1.0);
    let mut k = Kit { m: Default::default(), d, pen: look.pen.clamp(0.0, 1.5), mottle: look.mottle.clamp(0.0, 2.0), seed };
    let n = ((ARC_N as f32 * d).round() as u32).max(6);
    plinth(&mut k);
    body(&mut k, n);
    let apex = niche(&mut k, n);
    hand(&mut k, apex);
    let tones = [Tone::Ink, Tone::Face, Tone::Dark, Tone::Pale, Tone::Mould, Tone::Reveal, Tone::Lit, Tone::Rub, Tone::Glass];
    k.m.into_iter().zip(tones).filter(|(m, _)| !m.mesh.indices.is_empty()).map(|(m, t)| Part::surfaced(done(m), paint(t, seed, look))).collect()
}

/// The block of smooth concrete: standing on y = 0 with its middle at the
/// origin, its niche to +z. `density` thins the mesh (1 = the default, the
/// High tier).
pub fn piece(seed: u32, density: f32) -> Vec<Part> {
    piece_with(seed, density, &Look::DEFAULT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tris(v: &[Part]) -> u32 {
        v.iter().map(|p| p.mesh.triangles()).sum()
    }

    #[test]
    fn the_block_is_whole_and_within_the_budget() {
        let parts = piece(SEED, 1.0);
        assert_eq!(parts.len(), TONES, "every tone drawn");
        let n = tris(&parts);
        println!("smooth concrete triangles: {n}");
        assert!(n > 10_000 && n < 96_000, "triangles {n}");
        for p in &parts {
            assert!(p.surface.is_some(), "every part is painted");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())));
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            // The capitals and the hood mould stand a little proud of the
            // plinth's front.
            let out = p.mesh.vertices.iter().find(|v| !(v[0].abs() < P_HALF + 0.003 && v[2] > -P_HALF - 0.003 && v[2] < HALF + 0.07 && v[1] > -0.001 && v[1] < TOP + 0.003));
            assert!(out.is_none(), "inside its box: {out:?}");
        }
    }

    #[test]
    fn the_niche_is_let_into_the_front_under_the_top() {
        let parts = piece(SEED, 1.0);
        let face = &parts[Tone::Face as usize].mesh;
        assert!(face.vertices.iter().any(|v| (v[2] - (HALF - DEEP)).abs() < 1e-4), "the panel at the back of the niche");
        let mould = &parts[Tone::Mould as usize].mesh;
        let front = mould.vertices.iter().map(|v| v[2]).fold(f32::MIN, f32::max);
        assert!(front > HALF + 0.015 && front < HALF + 0.06, "the shafts and the hood stand proud: {front}");
        let (hood, _) = order(-0.013, ARC_N);
        let top = hood.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        assert!(top + 0.013 < TOP - CH, "the hood mould under the top's chamfer: {top}");
        assert!(in_arch([0.0, SPRING + 0.1], A2, ARCH_K) && !in_arch([0.35, 0.5], A0, ARCH_K));
    }

    #[test]
    fn the_same_seed_makes_the_same_block() {
        let (a, b) = (piece(5, 0.5), piece(5, 0.5));
        assert_eq!(a.len(), b.len());
        for (p, q) in a.iter().zip(&b) {
            assert_eq!(p.mesh.vertices, q.mesh.vertices);
            assert_eq!(p.mesh.indices, q.mesh.indices);
        }
        let c = piece(6, 0.5);
        assert!(a.iter().zip(&c).any(|(p, q)| p.mesh.vertices != q.mesh.vertices), "another seed, other marks");
        assert!(tris(&piece(SEED, 0.5)) < tris(&piece(SEED, 1.0)), "a thinner mesh at a lower density");
    }

    #[test]
    fn the_paint_is_the_catalogues_smooth_concrete_in_near_tones() {
        let look = Look::DEFAULT;
        let lum = |t: Tone| {
            let c = paint(t, SEED, &look).base_rgb();
            0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
        };
        let order = [Tone::Ink, Tone::Reveal, Tone::Dark, Tone::Face, Tone::Mould, Tone::Lit, Tone::Pale, Tone::Rub];
        assert!(order.windows(2).all(|w| lum(w[0]) < lum(w[1])), "from ink to the pale arrises");
        assert_eq!(surface(SEED).block[0], presets::CONCRETE_SMOOTH.block[0], "the plaster recipe");
        const _: () = assert!(COLOR[2] > COLOR[0], "a cold grey");
        let bare = piece_with(SEED, 1.0, &Look { pen: 0.0, mottle: 0.0, ..look });
        assert!(tris(&bare) + 8000 < tris(&piece(SEED, 1.0)), "the hand's marks are geometry");
    }
}
