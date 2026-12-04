//! Columns, Gothic Hand-Drawn (architecture-columns; Evani.commons column
//! 197): a row of Gothic clustered columns, as their reference draws them.
//! The row lies along x, the columns' fronts to +z, the middle one on the
//! origin; each column is turned a little on its own axis so a three-quarter
//! view of the row shows two faces of every column.
//!
//! One column, from the floor up: three octagonal steps; an octagonal
//! pedestal with a blind cusped lancet in each face, a moulded foot and a
//! cornice; a base block under the shafts, each shaft on its own moulded
//! base; a compound pier (a round core with four big shafts on its
//! diagonals and four slim ones between them), banded twice by annulets,
//! each shaft with its own capital; a bell capital of stiff-leaf foliage
//! under an octagonal abacus; a corbel flaring out to a square canopy on
//! ribs, with big curling leaves; and the canopy: a block with a gable on
//! each face (a cusped pointed arch round two small lancets, a quatrefoiled
//! ring in its head round a sliver of glowing blue glass, a crocketed coping
//! and a fleur finial), a quatrefoil panel either side of it, a cornice,
//! and on top a pinnacle in the middle with, at the corners, either small
//! fleur-de-lis finials or slim pinnacles (the middle column of three).
//!
//! The style is in the shapes and the tones, as the library's other Gothic
//! pieces (the wall, column 175): every form is faceted so the engine's ink
//! outline finds its edges; the stone is laid in four near tones of one
//! cold grey (the shaded core and undersides, the faces, the mouldings and
//! foliage, the lit tops and chamfers), with the hand's marks as real thin
//! geometry: dark joints between the steps' stones and the shafts' drums,
//! pale broken lines down the shafts' lit sides, pen strokes, cracks,
//! scratches and pale lichen at the steps' feet. The glass glows a pale ice
//! blue. In a game without the recipe stage the painted parts draw flat in
//! their tones.
//!
//! Written fresh for Evani.Dev. The pier is set out as a mason's compound
//! pier (a core with attached shafts, joined by annulets at regular
//! heights, on an octagonal plinth); the arches are struck with compasses
//! from their springing line. The lathe, bar, stroke, arch, foil, niche and
//! hand-mark helpers are this library's Gothic wall's (column 175), copied
//! so each module stands alone.
//!
//! `photoreal` 1 gives the plain fluted column (the asset before this
//! column) at its own defaults instead.

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, ParamSpec as P, Part, Values, build as b, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: one column's height to its middle finial's tip (m), how
/// many stand in the row, how far apart (m, centre to centre) and how far
/// each is turned on its own axis (degrees).
pub const HEIGHT: f32 = 6.08;
pub const COUNT: f32 = 3.0;
pub const SPACING: f32 = 2.9;
pub const TURN: f32 = 24.0;
/// The stone's colour (linear) and the glass's light.
pub const COLOR: V3 = [0.118, 0.121, 0.134];
pub const LIGHT: V3 = [0.42, 0.7, 0.98];

pub const PARAMS: [P; 7] = [
    P::num("height", HEIGHT, 1.5, 18.0).unit("m").describe("One column's height to its middle finial's tip (m)"),
    P::num("count", COUNT, 1.0, 9.0).step(1.0).describe("Columns in the row"),
    P::num("spacing", SPACING, 1.0, 12.0).unit("m").describe("From one column's middle to the next's (m, at the default height)"),
    P::num("turn", TURN, -45.0, 45.0).unit("deg").describe("How far each column is turned on its own axis (degrees)"),
    P::color("color", COLOR).describe("Stone colour"),
    P::color("light", LIGHT).describe("The light of the glass in the canopies' gables"),
    P::num("photoreal", 0.0, 0.0, 1.0).step(1.0).describe("1: the plain fluted column (its own defaults) instead of the Gothic drawing"),
];

/// The plain fluted column's own params (the asset before column 197).
const PLAIN: [P; 4] = [P::num("height", 4.0, 1.0, 12.0), P::num("radius", 0.3, 0.1, 1.2), P::num("flutes", 20.0, 0.0, 32.0), P::color("color", [0.82, 0.8, 0.74])];

/// The deep shade inside the niches and the arches, the ink of joints, pen
/// strokes and cracks, and the pale lichen.
const SLATE: V3 = [0.018, 0.021, 0.029];
const INK: V3 = [0.008, 0.009, 0.014];
const LICHEN: V3 = [0.44, 0.48, 0.58];
/// The stone's four tones over its colour (the shaded core and undersides, the
/// faces, the mouldings and foliage, the lit tops) and the pale rubbed
/// strokes over it.
const STONES: [f32; 4] = [0.62, 0.95, 1.12, 1.85];
const RUBBED: f32 = 4.5;
/// How far a pen stroke or a painted patch stands off its face (m).
const LIFT: f32 = 0.003;
/// The heights (m) at the default height. The steps' tops and their faces'
/// distance from the axis (an octagon's apothem).
const STEP_Y: [f32; 3] = [0.27, 0.54, 0.8];
const STEP_A: [f32; 3] = [0.82, 0.73, 0.65];
/// The pedestal: its foot moulding's top, its body's top and its cornice's
/// top; its body's apothem and its cornice's.
const PED_FOOT: f32 = 0.88;
const PED_TOP: f32 = 1.42;
const PED_CAP: f32 = 1.52;
const PED_A: f32 = 0.56;
const PED_CA: f32 = 0.63;
/// The block under the shafts: its top and apothem.
const BASE_TOP: f32 = 1.62;
const BASE_A: f32 = 0.55;
/// The shafts: their feet's top (where they leave their bases), their
/// capitals' foot, the abacus's foot and top, and the two annulets.
const SHAFT_LO: f32 = 1.89;
const SHAFT_HI: f32 = 3.75;
const ABACUS: f32 = 4.15;
const ABACUS_TOP: f32 = 4.23;
const ABACUS_A: f32 = 0.52;
const ANNULETS: [f32; 2] = [2.51, 3.13];
/// The pier's core radius; its big shafts' radius and distance out (on the
/// diagonals); its slim shafts' (between them).
const CORE: f32 = 0.28;
const BIG_R: f32 = 0.13;
const BIG_D: f32 = 0.32;
const SLIM_R: f32 = 0.075;
const SLIM_D: f32 = 0.33;
/// The canopy: the corbel's foot half width, the canopy's half width, its
/// block's foot and top, its cornice's top and how far the cornice stands
/// out.
const CORBEL_H: f32 = 0.38;
const CANOPY: f32 = 0.8;
const BOX_LO: f32 = 4.8;
const BOX_HI: f32 = 5.3;
const CORNICE: f32 = 5.4;
const CORNICE_OUT: f32 = 0.06;
/// A gable: its arch's width, where it springs, its jambs' foot, its
/// slab's half width, where its slopes start and its apex.
const GABLE_W: f32 = 0.6;
const G_SPRING: f32 = 4.98;
const G_FOOT: f32 = 4.84;
const G_HALF: f32 = 0.43;
const G_EAVE: f32 = 5.26;
const G_APEX: f32 = 5.86;
/// The middle pinnacle's size (over the wall's pinnacle, 0.8 m to its
/// tip) and the corners'.
const MID_PIN: f32 = 0.85;
const CORNER_PIN: f32 = 0.6;
/// A pinnacle's height at size 1 (m).
#[cfg(test)]
const PIN: f32 = 0.8;
/// The lit side of a round shaft: the heading (from +x towards +z) the
/// studio's key light comes from.
const LIT: f32 = 1.32;
const UP: V3 = [0.0, 1.0, 0.0];
const X: V3 = [1.0, 0.0, 0.0];
const NX: V3 = [-1.0, 0.0, 0.0];
const Z: V3 = [0.0, 0.0, 1.0];
const NZ: V3 = [0.0, 0.0, -1.0];
const QUARTER: f32 = std::f32::consts::FRAC_PI_4;
/// An octagon's first corner, so its faces look along x and z.
const OCT: f32 = std::f32::consts::PI / 8.0;

/// A square's corner radius from its half width.
fn sq(half: f32) -> f32 {
    half * std::f32::consts::SQRT_2
}

/// An octagon's corner radius from its apothem.
fn oc(apothem: f32) -> f32 {
    apothem / OCT.cos()
}

/// The meshes a column is laid into, by tone.
#[derive(Default)]
struct Kit {
    /// Dark ink: joints, pen strokes and cracks.
    ink: MeshBuilder,
    /// The stone in its four tones: shaded, faces, mouldings, lit tops.
    stone: [MeshBuilder; 4],
    /// The deep shade inside the niches and the gables' arches.
    slate: MeshBuilder,
    /// Pale rubbed strokes on the stone.
    rub: MeshBuilder,
    /// Pale lichen.
    lichen: MeshBuilder,
    /// The glass: its pale panes, the white hearts and the dark blue ground
    /// they lie on.
    glass: MeshBuilder,
    heart: MeshBuilder,
    ground: MeshBuilder,
    /// The mesh density.
    d: f32,
}

/// How many meshes a column is laid into.
const PARTS: usize = 11;

impl Kit {
    fn parts(self) -> [MeshBuilder; PARTS] {
        let [s0, s1, s2, s3] = self.stone;
        [self.ink, s0, s1, s2, s3, self.slate, self.rub, self.lichen, self.glass, self.heart, self.ground]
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

    /// The upright plane through `o` that looks along the level direction
    /// `n`: u to the right seen from outside, v up.
    fn upright(o: V3, n: V3) -> Self {
        Self { o, u: [n[2], 0.0, -n[0]], v: UP, n }
    }

    /// Side `i` of an upright square of half width `half` round `c`: 0 the
    /// front (+z), 1 the right end (+x), 2 the back, 3 the left end; the
    /// origin on the side's middle at `c`'s height.
    fn side(c: V3, i: u32, half: f32) -> Self {
        let n = [Z, X, NZ, NX][(i % 4) as usize];
        Self::upright(add(c, mul(n, half)), n)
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

/// The level direction at angle `a` (from +x towards +z).
fn dir(a: f32) -> V3 {
    [a.cos(), 0.0, a.sin()]
}

/// A curve's steps at mesh density `d`.
fn steps(n: u32, d: f32) -> u32 {
    ((n as f32 * d).round() as u32).max(3)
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

/// A flat patch on frame `f`, `h` off it.
fn patch(m: &mut MeshBuilder, f: &Frame, pts: &[P2], h: f32) {
    face(m, &f.lift(h).all(pts), sub(f.o, f.n));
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
    (0..n).map(|i| add(c, mul(dir(phase + i as f32 / n as f32 * sh::TAU), r))).collect()
}

/// A profile (radius, height over `c`) turned round the upright through
/// `c` in `n` flat sides, the first corner at `phase`; a radius of 0 is a
/// point. `cap` closes the top.
fn lathe(m: &mut MeshBuilder, c: V3, n: u32, phase: f32, prof: &[P2], cap: bool) {
    let at = |p: P2| ring(add(c, [0.0, p[1], 0.0]), n, p[0].max(0.0), phase);
    for w in prof.windows(2) {
        let (lo, hi) = (at(w[0]), at(w[1]));
        if w[0][0] > 1e-5 && w[1][0] > 1e-5 {
            loft(m, &lo, &hi);
        } else {
            // A point: a fan of triangles to it.
            let (rim, tip) = if w[0][0] > 1e-5 { (&lo, hi[0]) } else { (&hi, lo[0]) };
            let inside = mul(add(mean(rim), tip), 0.5);
            for i in 0..rim.len() {
                face(m, &[rim[i], rim[(i + 1) % rim.len()], tip], inside);
            }
        }
    }
    if let (true, Some(top)) = (cap, prof.last().filter(|p| p[0] > 1e-5)) {
        let loop_ = at(*top);
        face(m, &loop_, sub(mean(&loop_), UP));
    }
}

/// A bar along `pts`, lying in the plane whose normal is `n`: `w(t)` wide
/// across (t: 0 at its start to 1 at its end), from `d[0]` to `d[1]` along
/// `n`. Smooth along its length, hard along its four arrises; `closed`
/// joins its end to its start; `back` draws the face at `d[0]` too.
fn bar(m: &mut MeshBuilder, pts: &[V3], n: V3, w: &dyn Fn(f32) -> f32, d: P2, closed: bool, back: bool) {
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
        // A mitre: the bar keeps its width round a turn.
        let leg = normalize(cross(n, sub(next, pts[i])));
        let mitre = if closed || (i > 0 && i + 1 < k) { 1.0 / dot(s, leg).clamp(0.6, 1.0) } else { 1.0 };
        let hw = w(run / total).max(0.0) * 0.5 * mitre;
        let (lo, hi) = (add(pts[i], mul(n, d[0])), add(pts[i], mul(n, d[1])));
        let (a, bb, c, dd) = (sub(lo, mul(s, hw)), add(lo, mul(s, hw)), add(hi, mul(s, hw)), sub(hi, mul(s, hw)));
        let back_n = mul(n, -1.0);
        for (p, nn) in [(dd, n), (c, n), (bb, s), (c, s), (a, mul(s, -1.0)), (dd, mul(s, -1.0)), (a, back_n), (bb, back_n)] {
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
        let (p, q) = (base + i * 8, base + ((i + 1) % k as u32) * 8);
        for f in 0..if back { 4 } else { 3 } {
            m.quad(p + f * 2, p + f * 2 + 1, q + f * 2 + 1, q + f * 2);
        }
    }
    if !closed {
        // Its two ends, where it has any width there.
        for (e, toward) in [(ends[0], sub(pts[0], pts[1])), (ends[1], sub(pts[k - 1], pts[k - 2]))] {
            if dot(sub(e[1], e[0]), sub(e[1], e[0])) > 1e-8 {
                face(m, &e, sub(mean(&e), toward));
            }
        }
    }
}

/// A bar of one width.
fn strip(m: &mut MeshBuilder, pts: &[V3], n: V3, w: f32, d: P2, closed: bool, back: bool) {
    bar(m, pts, n, &|_| w, d, closed, back);
}

/// A pen or brush stroke: a thin lens from `a` to `c` on frame `f`,
/// `w` wide at its middle.
fn stroke(m: &mut MeshBuilder, f: &Frame, a: P2, c: P2, w: f32) {
    let mid = [(a[0] + c[0]) * 0.5, (a[1] + c[1]) * 0.5];
    let (dx, dy) = (c[0] - a[0], c[1] - a[1]);
    let l = (dx * dx + dy * dy).sqrt().max(1e-6);
    let off = [-dy / l * w * 0.5, dx / l * w * 0.5];
    let q = |t: f32, k: f32| [a[0] + dx * t + off[0] * k, a[1] + dy * t + off[1] * k];
    let pts = f.all(&[a, q(0.3, -1.0), [mid[0] - off[0], mid[1] - off[1]], q(0.7, -1.0), c, q(0.7, 1.0), [mid[0] + off[0], mid[1] + off[1]], q(0.3, 1.0)]);
    face(m, &pts, sub(f.o, f.n));
}

/// Points along an arc round `c` from angle `a0` to `a1`.
fn arc(c: P2, r: f32, a0: f32, a1: f32, n: u32) -> Vec<P2> {
    (0..=n).map(|i| {
        let a = a0 + (a1 - a0) * i as f32 / n as f32;
        [c[0] + r * a.cos(), c[1] + r * a.sin()]
    }).collect()
}

/// A pointed arch `w` wide springing from v = 0: two arcs of radius
/// `k`·`w` struck from the springing line (1: equilateral, more: a lancet,
/// less: depressed), from its left foot over its point to its right foot.
/// With it, its rise.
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
/// `k`, struck from the same two points: its own width and radius share.
fn within(w: f32, k: f32, inset: f32) -> P2 {
    let w2 = (w - 2.0 * inset).max(1e-4);
    [w2, (k * w - inset) / w2]
}

fn done(m: MeshBuilder) -> Mesh {
    let mut m = m.finish();
    sh::fix_winding(&mut m);
    m
}

/// A painted tone `rgb`: the catalogue's layered concrete surface, aged
/// and tinted, so it draws as a matt wash with a soft mottle and a fine
/// grain (the concrete road's cast surface, column 150, its patches kept
/// close in tone; `rough` is how far the cast shows).
fn wash(rgb: V3, rough: f32, seed: u32) -> Surface {
    surface::concrete_preset(presets::CONCRETE_SMOOTH, 2)
        .tint(rgb)
        .extras(32)
        .set_colour(1, [rgb[0] * 0.7, rgb[1] * 0.71, rgb[2] * 0.74])
        .set_colour(2, [rgb[0] * 1.45, rgb[1] * 1.45, rgb[2] * 1.43])
        .number(0, 0.9)
        .number(1, 0.35)
        .number(2, 0.3)
        .number(5, 0.3)
        .number(6, 0.45)
        .number(7, 0.1)
        .number(8, rough)
        .number(9, 0.45)
        .seed(seed)
        .scale(0.6)
}

/// A pointed arch as a bar on frame `f`: its middle at u = `at[0]`, its
/// feet at v = `at[1]`, its jambs running down to v = `at[2]`; `size` is
/// its width, its arcs' radius over that width and the bar's own width;
/// `back` draws its back face too (a bar that stands free). Its point's
/// height.
fn arch(m: &mut MeshBuilder, f: &Frame, at: [f32; 3], size: [f32; 3], d: P2, n: u32, back: bool) -> f32 {
    let ([x, v0, foot], [w, k, bw]) = (at, size);
    let (curve, rise) = pointed(w, k, n);
    let mut pts: Vec<P2> = Vec::with_capacity(curve.len() + 2);
    if foot < v0 - 1e-4 {
        pts.push([x - w * 0.5, foot]);
    }
    pts.extend(curve.iter().map(|p| [x + p[0], v0 + p[1]]));
    if foot < v0 - 1e-4 {
        pts.push([x + w * 0.5, foot]);
    }
    strip(m, &f.all(&pts), f.n, bw, d, false, back);
    v0 + rise
}

/// The two cusps of a pointed arch (`size`: its width, its arcs' radius
/// over it and the cusps' length) springing at (`x`, `v0`) on frame `f`: a
/// spur off each haunch, `up` of the way from its foot to its point, in and
/// down.
fn cusps(m: &mut MeshBuilder, f: &Frame, at: [f32; 3], size: [f32; 3], d: P2, n: u32, back: bool) {
    let ([x, v0, up], [w, k, len]) = (at, size);
    let (curve, _) = pointed(w, k, n);
    let from = curve[((n as f32 * up).round() as usize).min(curve.len() - 1)];
    for sgn in [-1.0f32, 1.0] {
        // A tooth: broad where it leaves the arch, a point at its end.
        let (px, py) = (sgn * from[0].abs(), v0 + from[1]);
        let spur = [[x + px + sgn * len * 0.12, py + len * 0.04], [x + px - sgn * len * 0.86, py - len * 0.3]];
        bar(m, &f.all(&spur), f.n, &|t| len * 0.95 * (1.0 - t), d, false, back);
    }
}

/// The corners of the box from (`u[0]`, `v[0]`) to (`u[1]`, `v[1]`).
fn rect(u: P2, v: P2) -> [P2; 4] {
    [[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]]
}

/// A raised plate on frame `f`: the outline `pts` (seen whole from its
/// first point) from `d[0]` to `d[1]` off the frame, its face and its edge.
fn slab(m: &mut MeshBuilder, f: &Frame, pts: &[P2], d: P2) {
    let n = pts.len();
    if n < 3 {
        return;
    }
    let area: f32 = (0..n).map(|i| pts[i][0] * pts[(i + 1) % n][1] - pts[(i + 1) % n][0] * pts[i][1]).sum();
    let sgn = if area >= 0.0 { 1.0 } else { -1.0 };
    let (lo, hi) = (f.lift(d[0]), f.lift(d[1]));
    for i in 0..n {
        let (p, q) = (pts[i], pts[(i + 1) % n]);
        let e = [q[0] - p[0], q[1] - p[1]];
        if e[0] * e[0] + e[1] * e[1] < 1e-12 {
            continue;
        }
        // Out of the outline, across this edge.
        let out = add(mul(f.u, e[1] * sgn), mul(f.v, -e[0] * sgn));
        let quad = [lo.at(p), lo.at(q), hi.at(q), hi.at(p)];
        face(m, &quad, sub(mean(&quad), out));
    }
    face(m, &hi.all(pts), sub(f.o, f.n));
}

/// Pen work on the box `bx` (u from, u to, v from, v to) of frame `f`:
/// dark strokes slanting one way and pale scratches the other.
fn pen(k: &mut Kit, f: &Frame, bx: [f32; 4], count: u32, seed: u32, id: u32) {
    let [u0, u1, v0, v1] = bx;
    let g = f.lift(LIFT);
    for q in 0..(count as f32 * k.d).round() as u32 {
        let rn = |n: u32, a: f32, c: f32| sh::range(seed ^ 0x9e37, id * 64 + q, n, a, c);
        let l = rn(3, 0.035, 0.1).min((v1 - v0) * 0.7).min((u1 - u0) * 0.7);
        if l < 0.012 {
            continue;
        }
        let (u, v) = (rn(1, u0, u1 - l), rn(2, v0, v1 - l));
        if rn(4, 0.0, 1.0) < 0.55 {
            stroke(&mut k.ink, &g, [u, v], [u + l * 0.45, v + l * 0.9], rn(5, 0.005, 0.009));
        } else {
            stroke(&mut k.rub, &g, [u, v + l * 0.3], [u + l * 0.9, v], rn(5, 0.005, 0.008));
        }
    }
}

/// A crack on frame `f` from `from`, running down in a few jagged legs,
/// kept between u = `room[0]` and `room[1]` (its stone's face).
fn crack(k: &mut Kit, f: &Frame, from: P2, len: f32, room: P2, seed: u32, id: u32) {
    let mut pts = vec![from];
    for q in 0..4u32 {
        let last = pts[pts.len() - 1];
        let lean = sh::range(seed ^ 0xc4a, id * 8 + q, 1, -0.7, 0.7);
        pts.push([(last[0] + lean * len * 0.25).clamp(room[0], room[1].max(room[0])), last[1] - len * 0.25]);
    }
    bar(&mut k.ink, &f.lift(LIFT).all(&pts), f.n, &|t| 0.009 * (1.0 - t) + 0.002, [0.0, 0.001], false, false);
}

/// A pale broken line along frame `f` at height `v`, from `span[0]` to
/// `span[1]`: the light an arris catches.
fn edge(k: &mut Kit, f: &Frame, span: P2, v: f32, seed: u32, id: u32) {
    let g = f.lift(LIFT);
    let (mut u, mut q) = (span[0], 0u32);
    while u < span[1] && q < 16 {
        let rn = |n: u32, a: f32, c: f32| sh::range(seed ^ 0xe1d, id * 32 + q, n, a, c);
        let end = (u + rn(1, 0.08, 0.26)).min(span[1]);
        if rn(2, 0.0, 1.0) < 0.85 && end - u > 0.02 {
            stroke(&mut k.rub, &g, [u, v], [end, v + rn(4, -0.002, 0.002)], rn(5, 0.004, 0.007));
        }
        u = end + rn(3, 0.015, 0.05);
        q += 1;
    }
}

/// A cluster of pale lichen somewhere in the box `bx` of frame `f`.
fn lichen(k: &mut Kit, f: &Frame, bx: [f32; 4], seed: u32, id: u32) {
    let g = f.lift(LIFT);
    let rn = |q: u32, n: u32, a: f32, c: f32| sh::range(seed ^ 0x11c4, id * 32 + q, n, a, c);
    let (cu, cv) = (rn(0, 1, bx[0], bx[1]), rn(0, 2, bx[2], bx[3]));
    let count = (rn(0, 3, 5.0, 11.0) * k.d) as u32;
    for q in 1..=count {
        let (u, v, r) = (cu + rn(q, 1, -0.07, 0.07), cv + rn(q, 2, -0.05, 0.05), rn(q, 3, 0.006, 0.016));
        if u - r < bx[0] || u + r > bx[1] || v - r < bx[2] || v + r > bx[3] {
            continue;
        }
        let turn = rn(q, 4, 0.0, 1.0);
        let blob: Vec<P2> = (0..6u32)
            .map(|j| {
                let (a, rr) = (j as f32 / 6.0 * sh::TAU + turn, r * rn(q, 5 + j, 0.7, 1.2));
                [u + rr * a.cos(), v + rr * a.sin()]
            })
            .collect();
        patch(&mut k.lichen, &g, &blob, 0.0);
    }
}

/// A foil of `lobes` lobes in a circle of radius `r` round `c`: small
/// circles meeting in cusps, the first lobe at angle `phase` (a closed
/// loop).
fn foil(c: P2, r: f32, lobes: u32, phase: f32, n: u32) -> Vec<P2> {
    let k = lobes.max(3);
    let half_turn = sh::PI / k as f32;
    // Lobes that just overlap their neighbours and reach the circle.
    let off = r / (1.0 + half_turn.sin() * 1.08);
    let lobe = r - off;
    // Where two neighbours cross on the outside (the cusp), on the line
    // between them, seen from the first's centre.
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

/// A dark joint on frame `g` (already lifted) from `a` to `c`.
fn joint(k: &mut Kit, g: &Frame, a: P2, c: P2, w: f32) {
    let (dx, dy) = (c[0] - a[0], c[1] - a[1]);
    let l = (dx * dx + dy * dy).sqrt();
    if l < 0.01 {
        return;
    }
    let o = [-dy / l * w * 0.5, dx / l * w * 0.5];
    patch(&mut k.ink, g, &[[a[0] - o[0], a[1] - o[1]], [c[0] - o[0], c[1] - o[1]], [c[0] + o[0], c[1] + o[1]], [a[0] + o[0], a[1] + o[1]]], 0.0);
}

/// Coursed ashlar drawn on the box `bx` (u from, u to, v from, v to) of
/// frame `f`: a dark bed joint over every course of about `course`, broken
/// where `clip` says the face is covered or cut; a head joint at the end of
/// every stone (their lengths and the courses' break seeded); and on every
/// whole stone a pale line under its top arris, the pen's marks and now
/// and then a crack.
fn ashlar(k: &mut Kit, f: &Frame, bx: [f32; 4], course: f32, seed: u32, id: u32, clip: &dyn Fn(P2) -> bool) {
    let [u0, u1, v0, v1] = bx;
    if u1 - u0 < 0.08 || v1 - v0 < 0.08 {
        return;
    }
    let g = f.lift(LIFT);
    let rows = ((v1 - v0) / course).round().max(1.0) as u32;
    let ch = (v1 - v0) / rows as f32;
    let free = |a: P2, c: P2| (0..=4).all(|i| {
        let t = i as f32 / 4.0;
        !clip([a[0] + (c[0] - a[0]) * t, a[1] + (c[1] - a[1]) * t])
    });
    for r in 0..rows {
        let (lo, hi) = (v0 + ch * r as f32, v0 + ch * (r + 1) as f32);
        let key = id.wrapping_mul(4096).wrapping_add(r * 64);
        let rn = |q: u32, n: u32, a: f32, c: f32| sh::range(seed ^ 0xa51a, key + q, n, a, c);
        let w = rn(0, 3, 0.011, 0.016);
        // The bed joint over this course, broken where the clip lies.
        if r + 1 < rows {
            let (mut u, mut start) = (u0, None::<f32>);
            while u < u1 {
                match (clip([u, hi]), start) {
                    (false, None) => start = Some(u),
                    (true, Some(s)) => {
                        joint(k, &g, [s, hi], [u - 0.02, hi], w);
                        start = None;
                    }
                    _ => {}
                }
                u += 0.03;
            }
            if let Some(s) = start {
                joint(k, &g, [s, hi], [u1, hi], w);
            }
        }
        // The stones of this course.
        let (mut a, mut q) = (u0 - rn(0, 1, 0.05, 0.55), 1u32);
        while a < u1 && q < 64 {
            let c = a + rn(q, 2, 0.42, 0.82);
            if c > u0 + 0.08 && c < u1 - 0.08 && free([c, lo + 0.01], [c, hi - 0.01]) {
                joint(k, &g, [c, lo], [c, hi], w);
            }
            let (sa, sc) = (a.max(u0), c.min(u1));
            if sc - sa > 0.14 && free([sa + 0.02, lo + 0.02], [sc - 0.02, hi - 0.02]) && free([sa + 0.02, hi - 0.02], [sc - 0.02, lo + 0.02]) {
                let at = key + q;
                edge(k, f, [sa + 0.025, sc - 0.025], hi - 0.018, seed, at);
                pen(k, f, [sa + 0.03, sc - 0.03, lo + 0.03, hi - 0.03], 6, seed, at);
                if rn(q, 3, 0.0, 1.0) < 0.16 {
                    crack(k, f, [rn(q, 4, sa + 0.05, sc - 0.05), hi - 0.02], ch * 0.7, [sa + 0.02, sc - 0.02], seed, at);
                }
            }
            a = c;
            q += 1;
        }
    }
}

/// A pale broken line down the lit side of a round shaft (`sides` flat
/// faces, one facing the light) on `c`, `r` out to its corners, from
/// `span[0]` to `span[1]` over `c`.
fn shine(k: &mut Kit, c: V3, r: f32, sides: u32, span: P2, seed: u32, id: u32) {
    let out = r * (sh::PI / sides as f32).cos() + LIFT;
    let f = Frame { o: add(c, mul(dir(LIT), out)), u: dir(LIT + sh::PI * 0.5), v: UP, n: dir(LIT) };
    let (mut v, mut q) = (span[0], 0u32);
    while v < span[1] && q < 24 {
        let rn = |n: u32, a: f32, b: f32| sh::range(seed ^ 0x611, id * 32 + q, n, a, b);
        let end = (v + rn(1, 0.12, 0.42)).min(span[1]);
        if rn(2, 0.0, 1.0) < 0.75 && end - v > 0.04 {
            stroke(&mut k.rub, &f, [0.0, v], [0.0, end], r * 0.22);
        }
        v = end + rn(3, 0.04, 0.16);
        q += 1;
    }
}

/// A round shaft of `sides` faces, one facing the light, on `c`: `prof`
/// is its foot's mouldings (lit), then the shaft from `shaft[0]` to
/// `shaft[1]` over `c`, then its capital `cap` (lit); `mark` is the seed
/// and id of the pale line down its lit side.
fn column(k: &mut Kit, c: V3, sides: u32, foot: &[P2], shaft: [f32; 3], cap: &[P2], mark: [u32; 2]) {
    let phase = LIT - sh::PI / sides as f32;
    lathe(&mut k.stone[3], c, sides, phase, foot, false);
    let [r, a, b] = shaft;
    lathe(&mut k.stone[2], c, sides, phase, &[[r, a], [r, b]], false);
    lathe(&mut k.stone[3], c, sides, phase, cap, true);
    shine(k, c, r, sides, [a + 0.04, b - 0.04], mark[0], mark[1]);
}

/// A ring of radius `r` round `c` on frame `f` as a bar `bw` wide from
/// `d[0]` to `d[1]` off the frame.
fn ring_bar(m: &mut MeshBuilder, f: &Frame, c: P2, r: f32, bw: f32, d: P2, density: f32) {
    let turn = steps(22, density).max(8);
    let circle: Vec<P2> = arc(c, r, 0.0, sh::TAU, turn).into_iter().take(turn as usize).collect();
    strip(m, &f.all(&circle), f.n, bw, d, true, false);
}

/// A blind lancet on frame `g`: a dark field, its arch on jambs from
/// `foot`, a cusped arch inside it and a sill under it; `size` is its
/// width and its arcs' radius over it.
fn niche(k: &mut Kit, g: &Frame, size: P2, spring: f32, foot: f32, n: u32) {
    let [w, kk] = size;
    let [wf, kf] = within(w, kk, 0.02);
    let (curve, _) = pointed(wf, kf, n);
    let mut field: Vec<P2> = vec![[0.0, foot], [wf * 0.5, foot]];
    field.extend(curve.iter().rev().map(|p| [p[0], spring + p[1]]));
    field.push([-wf * 0.5, foot]);
    patch(&mut k.slate, g, &field, 0.004);
    arch(&mut k.stone[2], g, [0.0, spring, foot], [w, kk, 0.05], [0.0, 0.035], n, false);
    let [w3, k3] = within(w, kk, 0.05);
    arch(&mut k.stone[3], g, [0.0, spring, foot], [w3, k3, 0.012], [0.004, 0.016], n, false);
    cusps(&mut k.stone[3], g, [0.0, spring, 0.36], [w3, k3, 0.035], [0.004, 0.016], n, false);
    slab(&mut k.stone[3], g, &rect([-w * 0.5 - 0.05, w * 0.5 + 0.05], [foot - 0.05, foot]), [0.0, 0.05]);
}

/// A level box's loop of corners at height `y`, `half` out from the axis
/// along x and z.
fn square(half: f32, y: f32) -> Vec<V3> {
    vec![[-half, y, -half], [half, y, -half], [half, y, half], [-half, y, half]]
}

/// Face `i` of an upright octagon of apothem `a` on the axis: its frame
/// (origin on the face's middle at height 0) and its half width.
fn oct_face(i: u32, a: f32) -> (Frame, f32) {
    let n = dir(i as f32 * QUARTER);
    (Frame::upright(mul(n, a), n), a * OCT.tan())
}

/// A stiff leaf as a cupped sheet with lobed edges: from `foot` it lies
/// along `up`, leaning out along `out`, and only its tip curls over and
/// out; `len` long and `wide` across at its widest. Both its faces are
/// drawn.
fn leaf(m: &mut MeshBuilder, foot: V3, up: V3, out: V3, len: f32, wide: f32) {
    // The midrib's path (out, up), as a share of the length.
    const PATH: [P2; 8] = [[0.0, 0.0], [0.04, 0.25], [0.1, 0.5], [0.19, 0.71], [0.32, 0.86], [0.47, 0.94], [0.6, 0.9], [0.65, 0.79]];
    let across = normalize(cross(up, out));
    let at = |p: P2| add(foot, add(mul(out, p[0] * len), mul(up, p[1] * len)));
    let n = PATH.len();
    let rows: Vec<[V3; 3]> = (0..n)
        .map(|i| {
            let t = i as f32 / (n - 1) as f32;
            let (prev, next) = (PATH[i.saturating_sub(1)], PATH[(i + 1).min(n - 1)]);
            let (tu, tv) = (next[0] - prev[0], next[1] - prev[1]);
            let l = (tu * tu + tv * tv).sqrt().max(1e-6);
            // The sheet's outer side: the path's tangent turned a quarter
            // clockwise in its plane.
            let side = add(mul(out, tv / l), mul(up, -tu / l));
            // Broad in its middle, lobed along its edge, a point at its tip.
            let hw = wide * 0.5 * (sh::PI * t).sin().max(0.0).powf(0.6) * (0.82 + 0.18 * (t * 5.0 * sh::PI).cos());
            let mid = add(at(PATH[i]), mul(side, wide * 0.08 * (sh::PI * t).sin()));
            [add(at(PATH[i]), mul(across, -hw)), mid, add(at(PATH[i]), mul(across, hw))]
        })
        .collect();
    for w in rows.windows(2) {
        let (a, c) = (w[0], w[1]);
        for half in 0..2 {
            let quad = [a[half], a[half + 1], c[half + 1], c[half]];
            let centre = mean(&quad);
            let (tu, tv) = (c[1], a[1]);
            let tg = sub(tu, tv);
            let side = normalize(cross(across, tg));
            face(m, &quad, sub(centre, side));
            face(m, &quad, add(centre, side));
        }
    }
}

/// The knop and fleur-de-lis that end a pinnacle, `s` times the wall's, its
/// foot on `c`: a collar, a tall middle leaf, and a leaf curling out and
/// down to each side.
fn fleur(k: &mut Kit, c: V3, s: f32) {
    let p = |r: f32, h: f32| [r * s, h * s];
    lathe(&mut k.stone[3], c, 8, 0.0, &[p(0.028, 0.0), p(0.056, 0.02), p(0.056, 0.05), p(0.032, 0.07)], false);
    lathe(&mut k.stone[3], c, 4, 0.0, &[p(0.032, 0.07), p(0.062, 0.18), p(0.0, 0.4)], false);
    lathe(&mut k.stone[2], c, 8, 0.0, &[p(0.05, 0.07), p(0.05, 0.1)], true);
    for q in 0..4u32 {
        let a = q as f32 * sh::PI * 0.5;
        let (r, nrm) = (dir(a), dir(a + sh::PI * 0.5));
        let path: Vec<V3> = [[0.02f32, 0.09], [0.075, 0.15], [0.13, 0.17], [0.165, 0.145], [0.162, 0.09], [0.135, 0.06]].iter().map(|q| add(c, add(mul(r, q[0] * s), [0.0, q[1] * s, 0.0]))).collect();
        bar(&mut k.stone[3], &path, nrm, &|t| (0.065 * (1.0 - t) + 0.014) * s, [-0.014 * s, 0.014 * s], false, true);
    }
}

/// A pinnacle on `c`, `s` times the wall's (0.8 m to its tip): a block
/// with a gablet on each face, a short pyramid, then the knop and fleur.
fn pinnacle(k: &mut Kit, c: V3, s: f32) {
    let p = |x: f32| x * s;
    let half = p(0.19);
    lathe(&mut k.stone[2], c, 4, QUARTER, &[[sq(half), 0.0], [sq(half), p(0.12)]], false);
    for i in 0..4u32 {
        let g = Frame::side(c, i, half);
        slab(&mut k.stone[2], &g, &[[-p(0.15), 0.0], [p(0.15), 0.0], [p(0.15), p(0.1)], [0.0, p(0.28)], [-p(0.15), p(0.1)]], [-p(0.16), p(0.025)]);
        strip(&mut k.stone[3], &g.all(&[[-p(0.17), p(0.09)], [0.0, p(0.3)], [p(0.17), p(0.09)]]), g.n, p(0.03), [-p(0.02), p(0.04)], false, false);
        // A pale line up this hip of the pyramid.
        let a = QUARTER + i as f32 * sh::PI * 0.5;
        let (lo, hi) = (add(c, add(mul(dir(a), sq(p(0.17))), [0.0, p(0.12), 0.0])), add(c, add(mul(dir(a), sq(p(0.028))), [0.0, p(0.4), 0.0])));
        let hip = Frame { o: add(lo, mul(dir(a), LIFT)), u: dir(a + sh::PI * 0.5), v: normalize(sub(hi, lo)), n: dir(a) };
        stroke(&mut k.rub, &hip, [0.0, p(0.03)], [0.0, p(0.2)], p(0.008));
    }
    lathe(&mut k.stone[1], c, 4, QUARTER, &[[sq(p(0.17)), p(0.12)], [sq(p(0.028)), p(0.4)]], false);
    fleur(k, add(c, [0.0, p(0.4), 0.0]), s);
}

/// The three octagonal steps, each a riser and a lit chamfer, their stones
/// jointed and marked, lichen at the bottom step's foot.
fn plinth(k: &mut Kit, seed: u32) {
    for j in 0..3usize {
        let (y0, y1, a) = (if j == 0 { 0.0 } else { STEP_Y[j - 1] }, STEP_Y[j], STEP_A[j]);
        lathe(&mut k.stone[1], [0.0; 3], 8, OCT, &[[oc(a), y0], [oc(a), y1 - 0.035]], false);
        lathe(&mut k.stone[3], [0.0; 3], 8, OCT, &[[oc(a), y1 - 0.035], [oc(a - 0.035), y1]], true);
        for i in 0..8u32 {
            let (f, hw) = oct_face(i, a);
            let id = j as u32 * 16 + i;
            ashlar(k, &f, [-hw + 0.015, hw - 0.015, y0 + 0.01, y1 - 0.045], y1 - y0, seed, id, &|_| false);
            if j == 0 && i % 2 == 0 {
                lichen(k, &f, [-hw + 0.03, hw - 0.03, 0.02, y1 - 0.08], seed, 200 + i);
            }
        }
    }
}

/// The octagonal pedestal: a lit foot moulding, the body with a blind
/// cusped lancet in each face, and a cornice.
fn pedestal(k: &mut Kit, seed: u32) {
    let n = steps(12, k.d);
    lathe(&mut k.stone[3], [0.0; 3], 8, OCT, &[[oc(PED_A + 0.05), STEP_Y[2]], [oc(PED_A + 0.05), 0.84], [oc(PED_A), PED_FOOT]], false);
    lathe(&mut k.stone[1], [0.0; 3], 8, OCT, &[[oc(PED_A), PED_FOOT], [oc(PED_A), PED_TOP]], false);
    lathe(&mut k.stone[0], [0.0; 3], 8, OCT, &[[oc(PED_A), PED_TOP], [oc(PED_CA), PED_TOP + 0.04]], false);
    lathe(&mut k.stone[2], [0.0; 3], 8, OCT, &[[oc(PED_CA), PED_TOP + 0.04], [oc(PED_CA), PED_CAP - 0.03]], false);
    lathe(&mut k.stone[3], [0.0; 3], 8, OCT, &[[oc(PED_CA), PED_CAP - 0.03], [oc(PED_CA - 0.035), PED_CAP]], true);
    for i in 0..8u32 {
        let (g, hw) = oct_face(i, PED_A);
        niche(k, &g, [0.3, 1.1], 1.08, 0.93, n);
        // Pen work in the spandrels either side of the niche's head.
        pen(k, &g, [-hw + 0.02, -0.17, 1.12, PED_TOP - 0.02], 2, seed, 60 + i * 2);
        pen(k, &g, [0.17, hw - 0.02, 1.12, PED_TOP - 0.02], 2, seed, 61 + i * 2);
    }
    // The block under the shafts.
    lathe(&mut k.stone[1], [0.0; 3], 8, OCT, &[[oc(BASE_A), PED_CAP], [oc(BASE_A), BASE_TOP - 0.03]], false);
    lathe(&mut k.stone[3], [0.0; 3], 8, OCT, &[[oc(BASE_A), BASE_TOP - 0.03], [oc(BASE_A - 0.03), BASE_TOP]], true);
}

/// The compound pier: the shaded core, four big shafts on its diagonals and
/// four slim ones between, each on its moulded base with its own capital,
/// banded by two annulets, a dark drum joint in each length.
fn pier(k: &mut Kit, seed: u32) {
    let c0 = [0.0, BASE_TOP, 0.0];
    lathe(&mut k.stone[0], c0, steps(16, k.d).max(10), 0.0, &[[CORE, 0.0], [CORE, SHAFT_HI - BASE_TOP]], false);
    let (lo, hi) = (SHAFT_LO - BASE_TOP, SHAFT_HI - BASE_TOP);
    for q in 0..8u32 {
        let big = q % 2 == 0;
        let (r, at, sides) = if big { (BIG_R, BIG_D, steps(12, k.d).max(8)) } else { (SLIM_R, SLIM_D, steps(10, k.d).max(6)) };
        let a = q as f32 * QUARTER + if big { QUARTER } else { 0.0 };
        let c = add(c0, mul(dir(a), at));
        let foot = [[r + 0.07, 0.0], [r + 0.07, 0.09], [r + 0.085, 0.115], [r + 0.075, 0.14], [r + 0.04, 0.16], [r + 0.035, 0.19], [r + 0.055, 0.21], [r + 0.05, 0.235], [r, lo]];
        // A small capital of its own under the foliage.
        let cap = [[r, hi], [r + 0.025, hi + 0.02], [r + 0.025, hi + 0.05], [r, hi + 0.065], [r + 0.05, hi + 0.12], [r + 0.05, hi + 0.15]];
        column(k, c, sides, &foot, [r, lo, hi], &cap, [seed, q]);
        let phase = LIT - sh::PI / sides as f32;
        for y in ANNULETS {
            let y = y - BASE_TOP;
            lathe(&mut k.stone[3], c, sides, phase, &[[r, y - 0.045], [r + 0.028, y - 0.025], [r + 0.028, y + 0.025], [r, y + 0.045]], false);
        }
        // A drum joint in each of the three lengths between the bands.
        let marks = [lo, ANNULETS[0] - BASE_TOP, ANNULETS[1] - BASE_TOP, hi];
        for (j, w) in marks.windows(2).enumerate() {
            let y = sh::range(seed ^ 0xd2a, q * 4 + j as u32, 1, w[0] + 0.15, w[1] - 0.15);
            lathe(&mut k.ink, c, sides, phase, &[[r + 0.0025, y], [r + 0.0025, y + 0.009]], false);
        }
    }
}

/// The bell capital: the bell, two tiers of stiff-leaf foliage curling out
/// over its lip, and the octagonal abacus.
fn capital(k: &mut Kit) {
    lathe(&mut k.stone[1], [0.0; 3], steps(16, k.d).max(10), 0.0, &[[CORE, SHAFT_HI], [CORE + 0.02, SHAFT_HI + 0.15], [0.46, ABACUS]], false);
    lathe(&mut k.stone[0], [0.0; 3], 8, OCT, &[[0.4, ABACUS], [oc(ABACUS_A), ABACUS]], false);
    lathe(&mut k.stone[2], [0.0; 3], 8, OCT, &[[oc(ABACUS_A), ABACUS], [oc(ABACUS_A), ABACUS_TOP - 0.03]], false);
    lathe(&mut k.stone[3], [0.0; 3], 8, OCT, &[[oc(ABACUS_A), ABACUS_TOP - 0.03], [oc(ABACUS_A - 0.03), ABACUS_TOP]], true);
    for i in 0..8u32 {
        let a = i as f32 * QUARTER + OCT;
        // The bell's slope: from the core out to under the abacus's lip.
        let rise = normalize(add(mul(dir(a), 0.46 - CORE), [0.0, ABACUS - SHAFT_HI, 0.0]));
        leaf(&mut k.stone[3], add(mul(dir(a), CORE + 0.03), [0.0, SHAFT_HI + 0.08, 0.0]), rise, dir(a), 0.38, 0.32);
        let a = i as f32 * QUARTER;
        let rise = normalize(add(mul(dir(a), 0.46 - CORE), [0.0, ABACUS - SHAFT_HI, 0.0]));
        leaf(&mut k.stone[2], add(mul(dir(a), 0.43), [0.0, SHAFT_HI + 0.15, 0.0]), rise, dir(a), 0.24, 0.22);
    }
}

/// The corbel under the canopy: a square flaring from the abacus to
/// the canopy, ribs up its corners and faces, and two tiers of big curling
/// leaves.
fn corbel(k: &mut Kit) {
    let (y0, y1, h0, h1) = (ABACUS_TOP, BOX_LO, CORBEL_H, CANOPY - 0.02);
    lathe(&mut k.stone[2], [0.0; 3], 4, QUARTER, &[[sq(h0), y0], [sq(h1), y1]], false);
    let n = steps(8, k.d);
    for i in 0..8u32 {
        let a = i as f32 * QUARTER;
        let diagonal = i % 2 == 1;
        // The corbel's surface along this heading: corner or face middle.
        let reach = |h: f32| if diagonal { sq(h) } else { h };
        let path: Vec<V3> = (0..=n)
            .map(|j| {
                let t = j as f32 / n as f32;
                let r = reach(h0 + (h1 - h0) * t) + 0.04 * (sh::PI * t).sin();
                add(mul(dir(a), r), [0.0, y0 + (y1 - y0) * t, 0.0])
            })
            .collect();
        bar(&mut k.stone[2], &path, dir(a + sh::PI * 0.5), &|_| 0.07, [-0.035, 0.035], false, true);
        // A big leaf low on the corbel and a smaller one higher up between,
        // each rising along the corbel's slope before it curls out.
        let slope = |dr: f32| normalize(add(mul(dir(a), dr), [0.0, y1 - y0, 0.0]));
        let foot = add(mul(dir(a), reach(h0 + (h1 - h0) * 0.06) + 0.03), [0.0, y0 + (y1 - y0) * 0.06, 0.0]);
        leaf(&mut k.stone[3], foot, slope(reach(h1) - reach(h0)), dir(a), 0.4, 0.36);
        // Half way between a face's middle and its corner the corbel is
        // 1/cos(22.5°) of its half width out.
        let b = a + OCT;
        let r = (h0 + (h1 - h0) * 0.48) / OCT.cos();
        let foot = add(mul(dir(b), r + 0.03), [0.0, y0 + (y1 - y0) * 0.48, 0.0]);
        leaf(&mut k.stone[3], foot, normalize(add(mul(dir(b), (h1 - h0) / OCT.cos()), [0.0, y1 - y0, 0.0])), dir(b), 0.34, 0.32);
    }
}

/// One face's gable on frame `g` (the canopy's face): a slab with a
/// crocketed coping and a finial, and in it a moulded pointed arch round
/// two cusped lancets and a quatrefoiled ring of glowing glass.
fn gable(k: &mut Kit, g: &Frame) {
    let n = steps(14, k.d);
    let small = steps(8, k.d);
    let outline = [[-G_HALF, G_FOOT], [G_HALF, G_FOOT], [G_HALF, G_EAVE], [0.0, G_APEX], [-G_HALF, G_EAVE]];
    slab(&mut k.stone[2], g, &outline, [0.0, 0.05]);
    // Its back, where it stands over the cornice.
    let back = Frame { o: g.o, u: mul(g.u, -1.0), v: UP, n: mul(g.n, -1.0) };
    let w = G_HALF * (G_APEX - CORNICE) / (G_APEX - G_EAVE);
    patch(&mut k.stone[2], &back, &[[-w, CORNICE], [w, CORNICE], [0.0, G_APEX]], 0.0);
    let t = g.lift(0.05);
    // The arch's dark field, its moulding, a bead inside.
    let [wf, kf] = within(GABLE_W, 1.0, 0.03);
    let (curve, _) = pointed(wf, kf, n);
    let mut field: Vec<P2> = vec![[0.0, G_FOOT], [wf * 0.5, G_FOOT]];
    field.extend(curve.iter().rev().map(|p| [p[0], G_SPRING + p[1]]));
    field.push([-wf * 0.5, G_FOOT]);
    patch(&mut k.slate, &t, &field, 0.002);
    arch(&mut k.stone[3], &t, [0.0, G_SPRING, G_FOOT], [GABLE_W, 1.0, 0.06], [0.0, 0.06], n, false);
    let [wt, kt] = within(GABLE_W, 1.0, 0.06);
    arch(&mut k.stone[2], &t, [0.0, G_SPRING, G_FOOT], [wt, kt, 0.022], [0.0, 0.04], n, false);
    // Two lancets on a mullion, cusped.
    strip(&mut k.stone[2], &t.all(&[[0.0, G_FOOT], [0.0, G_SPRING + 0.02]]), t.n, 0.035, [0.0, 0.05], false, false);
    for s in [-1.0f32, 1.0] {
        let (sc, ws) = (s * wt * 0.25, wt * 0.5);
        arch(&mut k.stone[2], &t, [sc, G_SPRING, G_SPRING], [ws, 1.0, 0.028], [0.0, 0.05], small, false);
        cusps(&mut k.stone[3], &t, [sc, G_SPRING, 0.45], [ws - 0.03, 1.0, 0.026], [0.0, 0.045], small, false);
    }
    // The ring that touches the arch and both lancets, a quatrefoil in it,
    // round the glass.
    let (rr, off) = (kt * wt, kt * wt - wt * 0.5);
    let rho = (rr * rr - off * off) / (2.0 * rr + wt);
    let hc = ((wt * 0.5 + rho).powi(2) - wt * wt * 0.25).max(0.0).sqrt();
    let c = [0.0, G_SPRING + hc];
    ring_bar(&mut k.stone[2], &t, c, rho, 0.03, [0.0, 0.06], k.d);
    let lobes = foil(c, rho - 0.016, 4, QUARTER, small);
    strip(&mut k.stone[3], &t.all(&lobes), t.n, 0.016, [0.0, 0.058], true, false);
    let fan = |pts: Vec<P2>| -> Vec<P2> {
        let mut out = vec![c];
        out.extend(pts.iter().copied());
        out.push(pts[0]);
        out
    };
    patch(&mut k.ground, &t, &fan(foil(c, rho - 0.022, 4, QUARTER, small)), 0.003);
    patch(&mut k.glass, &t, &fan(foil(c, (rho - 0.022) * 0.72, 4, QUARTER, small)), 0.006);
    let h = rho * 0.42;
    stroke(&mut k.heart, &t.lift(0.009), [0.0, c[1] - h], [0.0, c[1] + h], rho * 0.07);
    stroke(&mut k.heart, &t.lift(0.009), [-h, c[1]], [h, c[1]], rho * 0.07);
    // The coping up the slopes, crockets along it, a finial on the apex.
    let (eave, apex) = ([G_HALF + 0.04, G_EAVE - 0.03], [0.0, G_APEX + 0.03]);
    strip(&mut k.stone[3], &g.all(&[[-eave[0], eave[1]], apex, eave]), g.n, 0.05, [0.0, 0.1], false, true);
    let (du, dv) = (apex[0] - eave[0], apex[1] - eave[1]);
    let l = (du * du + dv * dv).sqrt();
    for s in [-1.0f32, 1.0] {
        // Up the slope toward the apex, and out of it.
        let along = along_dir(g, s, du, dv, l);
        let perp = normalize(add(mul(g.u, s * dv / l), mul(UP, du.abs() / l)));
        for q in 1..=3u32 {
            let f = q as f32 / 4.0;
            let p = [s * (eave[0] + du * f), eave[1] + dv * f + 0.02];
            leaf(&mut k.stone[3], add(g.at(p), mul(g.n, 0.05)), perp, along, 0.13, 0.08);
        }
    }
    fleur(k, add(g.at(apex), mul(g.n, 0.05)), 0.3);
}

/// The way up a gable's slope toward its apex: on the left slope (`s` -1)
/// right and up, on the right slope left and up.
fn along_dir(g: &Frame, s: f32, du: f32, dv: f32, l: f32) -> V3 {
    normalize(add(mul(g.u, -s * du.abs() / l), mul(UP, dv / l)))
}

/// A quatrefoil panel on frame `g` round (`u`, `v`): a raised square, a
/// dark disc, its ring and its foil.
fn panel(k: &mut Kit, g: &Frame, c: P2, r: f32) {
    slab(&mut k.stone[2], g, &rect([c[0] - r - 0.03, c[0] + r + 0.03], [c[1] - r - 0.035, c[1] + r + 0.035]), [0.0, 0.03]);
    let g4 = g.lift(0.03);
    let turn = steps(20, k.d).max(8);
    let mut disc = vec![c];
    disc.extend(arc(c, r, 0.0, sh::TAU, turn));
    patch(&mut k.slate, &g4, &disc, 0.003);
    ring_bar(&mut k.stone[3], &g4, c, r, 0.02, [0.0, 0.02], k.d);
    strip(&mut k.stone[3], &g4.all(&foil(c, r - 0.012, 4, QUARTER, steps(6, k.d))), g4.n, 0.013, [0.0, 0.018], true, false);
}

/// The canopy: a block on a moulded ledge with a gable and two quatrefoil
/// panels on each face, a cornice, the middle pinnacle and, at the corners,
/// slim pinnacles (`pins`) or small fleur finials.
fn canopy(k: &mut Kit, pins: bool) {
    let c = CANOPY;
    loft(&mut k.stone[1], &square(c, BOX_LO), &square(c, BOX_HI));
    // The ledge under it.
    loft(&mut k.stone[0], &square(c - 0.02, BOX_LO), &square(c + 0.04, BOX_LO + 0.04));
    loft(&mut k.stone[2], &square(c + 0.04, BOX_LO + 0.04), &square(c + 0.04, BOX_LO + 0.09));
    loft(&mut k.stone[3], &square(c + 0.04, BOX_LO + 0.09), &square(c, BOX_LO + 0.12));
    // The cornice and the roof.
    let co = c + CORNICE_OUT;
    loft(&mut k.stone[0], &square(c, BOX_HI), &square(co, BOX_HI + 0.03));
    loft(&mut k.stone[2], &square(co, BOX_HI + 0.03), &square(co, CORNICE - 0.03));
    loft(&mut k.stone[3], &square(co, CORNICE - 0.03), &square(co - 0.03, CORNICE));
    let roof = square(co - 0.03, CORNICE);
    face(&mut k.stone[3], &roof, sub(mean(&roof), UP));
    for i in 0..4u32 {
        let g = Frame::side([0.0; 3], i, c);
        gable(k, &g);
        for s in [-1.0f32, 1.0] {
            panel(k, &g, [s * 0.625, 5.08], 0.095);
        }
    }
    pinnacle(k, [0.0, CORNICE, 0.0], MID_PIN);
    let at = c - 0.1;
    for (x, z) in [(-at, -at), (at, -at), (at, at), (-at, at)] {
        if pins {
            pinnacle(k, [x, CORNICE, z], CORNER_PIN);
        } else {
            lathe(&mut k.stone[2], [x, CORNICE, z], 4, QUARTER, &[[sq(0.075), 0.0], [sq(0.075), 0.09]], false);
            lathe(&mut k.stone[3], [x, CORNICE, z], 4, QUARTER, &[[sq(0.075), 0.09], [sq(0.09), 0.11], [sq(0.03), 0.16]], false);
            fleur(k, [x, CORNICE + 0.16, z], 0.75);
        }
    }
}

/// Turns a mesh by `a` (radians) round the upright through the origin.
fn turn_y(m: &mut Mesh, a: f32) {
    let (c, s) = (a.cos(), a.sin());
    for v in &mut m.vertices {
        let (x, z) = (v[0], v[2]);
        v[0] = x * c + z * s;
        v[2] = -x * s + z * c;
        let (x, z) = (v[3], v[5]);
        v[3] = x * c + z * s;
        v[5] = -x * s + z * c;
    }
}

/// The plain fluted column the asset was before column 197: a plinth, a
/// lathed base, a fluted shaft, a lathed capital and an abacus.
fn plain(v: &Values) -> Output {
    let (h, r, f) = (v.f("height"), v.f("radius"), v.f("flutes").round() as u32);
    let (pb, cap) = (r * 0.5, r * 0.6);
    let mut m = sh::block([r * 2.8, pb * 0.5, r * 2.8], [0.0; 3]);
    geo::merge(&mut m, &b::revolve(&[[0.0, pb * 0.5], [r * 1.3, pb * 0.5], [r * 1.35, pb * 0.75], [r * 1.15, pb], [r * 1.05, pb], [0.0, pb]], 32));
    let shaft_h = h - pb - cap;
    let plan = if f >= 4 {
        (0..f * 6)
            .map(|i| {
                let a = i as f32 / (f * 6) as f32 * sh::TAU;
                let dip = (a * f as f32 * 0.5).sin().abs();
                let k = r * (1.0 - 0.06 * (1.0 - dip));
                [k * a.cos(), k * a.sin()]
            })
            .collect()
    } else {
        b::circle(r, 32)
    };
    geo::merge(&mut m, &b::prism(&plan, pb, shaft_h));
    let y = pb + shaft_h;
    geo::merge(&mut m, &b::revolve(&[[0.0, y], [r * 1.02, y], [r * 1.25, y + cap * 0.5], [r * 1.35, y + cap * 0.62], [0.0, y + cap * 0.62]], 32));
    geo::merge(&mut m, &sh::block([r * 2.9, cap * 0.38, r * 2.9], [0.0, y + cap * 0.62, 0.0]));
    Output::Mesh(m)
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain(&Values::defaults(&PLAIN));
    }
    let d = v.density().clamp(0.25, 1.0);
    let s = (v.f("height") / HEIGHT).clamp(0.2, 4.0);
    let n = (v.f("count").round() as u32).clamp(1, 9);
    let (spacing, turn) = (v.f("spacing"), v.f("turn").to_radians());
    let (stone, light) = (v.color("color"), v.color("light"));
    let mut all: [Mesh; PARTS] = Default::default();
    for i in 0..n {
        let own = seed ^ i.wrapping_mul(0x9e37_79b9);
        let mut k = Kit { d, ..Kit::default() };
        plinth(&mut k, own);
        pedestal(&mut k, own);
        pier(&mut k, own);
        capital(&mut k);
        corbel(&mut k);
        // The middle one of three wears slim pinnacles at its corners.
        canopy(&mut k, i % 2 == 1);
        let x = (i as f32 - (n - 1) as f32 * 0.5) * spacing;
        for (to, m) in all.iter_mut().zip(k.parts()) {
            let mut m = done(m);
            turn_y(&mut m, turn);
            geo::transform(&mut m, [s; 3], [x * s, 0.0, 0.0]);
            geo::merge(to, &m);
        }
    }
    let [ink, s0, s1, s2, s3, slate, rub, lichen, glass, heart, ground] = all;
    let glow = |rgb: V3, power: f32, sd: u32| presets::GLOW_BULB_WHITE.variant(0).extras(0).set_colour(0, rgb).number(0, power / 8.0).seed(seed ^ sd);
    let mut parts = vec![
        Part::new(ink, INK).material("stone"),
        Part::surfaced(s0, wash(tint(stone, STONES[0]), 0.25, seed ^ 0x1)),
        Part::surfaced(s1, wash(tint(stone, STONES[1]), 0.25, seed ^ 0x2)),
        Part::surfaced(s2, wash(tint(stone, STONES[2]), 0.25, seed ^ 0x3)),
        Part::surfaced(s3, wash(tint(stone, STONES[3]), 0.25, seed ^ 0x4)),
        Part::surfaced(slate, wash(SLATE, 0.2, seed ^ 0x8)),
        Part::new(rub, tint(stone, RUBBED)).material("stone"),
        Part::new(lichen, LICHEN).material("stone"),
        Part::surfaced(glass, glow(light, 0.8, 0x9)),
        Part::surfaced(heart, glow([0.92, 0.97, 1.0], 1.6, 0xb)),
        Part::new(ground, [light[0] * 0.04, light[1] * 0.05, light[2] * 0.075]).material("stone"),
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

    fn output(set: &[(&str, f32)], seed: u32, density: f32) -> Output {
        let reg = crate::registry();
        let Some(a) = reg.get("architecture-columns") else { panic!("the asset is not in this build") };
        let specs = evani_procedural::Registry::specs(a);
        let mut v = Values::defaults(&specs).with_density(density);
        for (name, x) in set {
            v.set(name, evani_procedural::Value::F32(*x));
        }
        a.generate(&v, u64::from(seed), evani_procedural::REALISM)
    }

    fn made(set: &[(&str, f32)], seed: u32, density: f32) -> Vec<Part> {
        match output(set, seed, density) {
            Output::Parts(p) => p,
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

    /// The row stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more, it stands on the
    /// ground, every part is sound and the painted parts carry their
    /// materials.
    #[test]
    fn the_row_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("architecture-columns: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 20_000 && th < 95_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(high.len(), PARTS, "a part is empty");
        assert_eq!(high.iter().filter(|p| p.surface.is_some()).count(), 7, "the painted parts");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= 0.0), "under the ground");
            assert!(p.mesh.vertices.iter().all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-2), "a normal is not a unit");
        }
        let (lo, hi) = bounds(&high);
        assert!((hi[1] - HEIGHT).abs() < 1e-3 && lo[1].abs() < 1e-4, "{} to {} high", lo[1], hi[1]);
        // Three columns, the middle one on the origin; the canopies' cornices
        // reach furthest, their corners turned out toward the row's ends.
        let (t, co) = (TURN.to_radians(), CANOPY + CORNICE_OUT);
        let reach = SPACING + co * (t.cos() + t.sin());
        assert!((hi[0] - reach).abs() < 0.01 && (lo[0] + hi[0]).abs() < 0.02, "the row spans {} to {}, not to {reach}", lo[0], hi[0]);
    }

    /// The same seed makes the same row; another seed moves the hand's
    /// marks and the joints, never the shade, the glass or the bounds.
    #[test]
    fn the_seed_moves_the_hands_marks_only() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        // Part 5 is the deep shade, 8 to 10 the glass.
        for i in [5usize, 8, 9, 10] {
            assert_eq!(a[i].mesh, other[i].mesh, "part {i} moved with the seed");
        }
        for i in [0usize, 6, 7] {
            assert_ne!(a[i].mesh, other[i].mesh, "part {i} did not move with the seed");
        }
        let ((la, ha), (lo, ho)) = (bounds(&a), bounds(&other));
        for c in 0..3 {
            assert!((la[c] - lo[c]).abs() < 2.0 * LIFT && (ha[c] - ho[c]).abs() < 2.0 * LIFT, "the bounds moved with the seed: {la:?} {ha:?} against {lo:?} {ho:?}");
        }
    }

    /// The height sizes the whole row, the count and the spacing lay it
    /// out, the turn turns each column, and `photoreal` 1 gives the plain
    /// fluted column back.
    #[test]
    fn the_row_is_laid_out_as_asked() {
        let three = made(&[], 1, 1.0);
        let tall = made(&[("height", HEIGHT * 2.0)], 1, 1.0);
        let (lo, hi) = bounds(&tall);
        assert!((hi[1] - HEIGHT * 2.0).abs() < 3e-3 && lo[1].abs() < 1e-4, "{} high", hi[1]);
        // One column: a third of the glass, on the origin.
        let one = made(&[("count", 1.0)], 1, 1.0);
        assert_eq!(count(&one[8..9]) * 3, count(&three[8..9]), "three columns are not three times one");
        let (lo, hi) = bounds(&one);
        assert!(hi[0] < 1.2 && lo[0] > -1.2, "one column spans {} to {}", lo[0], hi[0]);
        let wide = made(&[("spacing", SPACING + 1.0)], 1, 1.0);
        let ((_, h3), (_, hw)) = (bounds(&three), bounds(&wide));
        assert!((hw[0] - h3[0] - 1.0).abs() < 1e-3, "a metre more spacing moves the end column {}", hw[0] - h3[0]);
        // Square on, an unturned column's gables face along the row.
        let square_on = made(&[("count", 1.0), ("turn", 0.0)], 1, 1.0);
        let (_, hs) = bounds(&square_on);
        assert!(hs[0] > CANOPY + CORNICE_OUT && hs[0] < CANOPY + 0.25, "the square column reaches {}", hs[0]);
        // `photoreal` 1: the plain column, one mesh, 4 m high.
        match output(&[("photoreal", 1.0)], 1, 1.0) {
            Output::Mesh(m) => {
                let top = m.vertices.iter().map(|v| v[1]).fold(f32::MIN, f32::max);
                assert!((top - 4.0).abs() < 0.05 && m.indices.len() > 300, "the plain column is {top} high");
            }
            _ => panic!("the plain column is one mesh"),
        }
    }

    /// The glass glows: its parts are the glow material and lie in the
    /// gables' heads, inside the canopy's reach; the heights stack in order.
    #[test]
    fn the_glass_glows_in_the_gables() {
        let parts = made(&[("count", 1.0), ("turn", 0.0)], 1, 1.0);
        for i in [8usize, 9] {
            assert!(parts[i].surface.is_some(), "part {i} of the glass is not painted");
        }
        for i in [8usize, 9, 10] {
            for v in &parts[i].mesh.vertices {
                assert!(v[1] > G_SPRING && v[1] < G_APEX, "glass at height {}", v[1]);
                assert!(v[0].abs().max(v[2].abs()) > CANOPY + 0.04 && v[0].abs().max(v[2].abs()) < CANOPY + 0.07, "glass {:?} is not in a gable", v);
            }
        }
        const _: () = assert!(STEP_Y[2] < PED_FOOT && PED_FOOT < PED_TOP && PED_TOP < PED_CAP && PED_CAP < BASE_TOP && BASE_TOP < SHAFT_LO && SHAFT_LO < ANNULETS[0]);
        const _: () = assert!(ANNULETS[1] < SHAFT_HI && SHAFT_HI < ABACUS && ABACUS < ABACUS_TOP && ABACUS_TOP < BOX_LO && BOX_LO < G_FOOT && G_FOOT < G_SPRING && G_SPRING < G_EAVE);
        const _: () = assert!(BOX_HI < CORNICE && CORNICE < G_APEX && G_APEX < HEIGHT && STEP_A[0] > STEP_A[1] && STEP_A[1] > STEP_A[2] && STEP_A[2] > PED_A);
        // The pinnacles: the middle one's tip is the row's top.
        assert!((CORNICE + MID_PIN * PIN - HEIGHT).abs() < 1e-4);
    }

    /// A leaf is a sheet both ways, rising before it curls; a box's loop
    /// goes round; an octagon's faces look along x and z.
    #[test]
    fn leaves_curl_and_octagons_face_out() {
        let mut m = MeshBuilder::new();
        leaf(&mut m, [0.0; 3], UP, X, 1.0, 0.4);
        let m = m.finish();
        assert!(!m.indices.is_empty());
        let top = m.vertices.iter().map(|v| v[1]).fold(f32::MIN, f32::max);
        let out = m.vertices.iter().map(|v| v[0]).fold(f32::MIN, f32::max);
        assert!(top > 0.85 && top < 1.0 && out > 0.6 && out < 0.75, "the leaf reaches {top} up and {out} out");
        let (f, hw) = oct_face(2, 1.0);
        assert!((f.n[2] - 1.0).abs() < 1e-5 && (hw - OCT.tan()).abs() < 1e-6);
        assert_eq!(square(1.0, 0.0).len(), 4);
        for (i, n) in [Z, X, NZ, NX].into_iter().enumerate() {
            assert_eq!(Frame::side([1.0, 0.0, 2.0], i as u32, 0.5).n, n);
        }
    }
}
