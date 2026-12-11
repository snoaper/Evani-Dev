// evani-block mod: feature = "architecture-wayside-shrines"
//! Wayside shrines, Gothic Hand-Drawn (architecture-wayside-shrines;
//! Evani.commons column 198): one Gothic wayside shrine (a Bildstock), as its
//! reference draws it. It stands on the origin, its niche to +z.
//!
//! From the floor up: two broad steps and a plinth block of rough coursed
//! ashlar; a moulded foot; a square pedestal with a tall blind cusped lancet
//! in each face and a slim roll up each corner; a moulded cap and a corbel
//! flaring out on brackets to a ledge; the little house: on its front an
//! open niche under a moulded, cusped pointed arch between two slim shafts,
//! a candle on a dish inside it whose flame lights the niche's back pale
//! blue, a blind traceried lancet in each other face and a slim shaft up
//! each corner; a cornice on small corbels; a steep four-sided stone spire
//! with a small pinnacle at each corner, a traceried gable over the niche
//! (a pointed arch round a quatrefoiled ring and two trefoils, a coping with
//! knops at its feet and a small pinnacle on its apex), and on the spire's tip a knop and a
//! fleur-de-lis finial.
//!
//! The style is in the shapes and the tones, as the library's other Gothic
//! pieces (the wall, column 175; the columns, column 197): every form is
//! faceted so the engine's ink outline finds its edges; the stone is laid in
//! four near tones of one cold grey (the shaded undersides, the faces, the
//! mouldings, the lit tops and chamfers), with the hand's marks as real thin
//! geometry: dark joints between the stones and the spire's courses, pale
//! broken lines under the arrises, pen strokes, cracks, scratches and pale
//! lichen on the steps and the spire. In a game without the recipe stage the
//! painted parts draw flat in their tones.
//!
//! Written fresh for Evani.Dev. The shrine is set out as a column shrine
//! (Bildstock): a pillar on a stepped base carrying a tabernacle with a
//! niche for an image or a light, under a small roof; the arches are struck
//! with compasses from their springing line. The lathe, bar, stroke, arch,
//! foil, niche, ashlar and fleur helpers are this library's Gothic
//! columns' (column 197, from the wall's, column 175), copied so each module
//! stands alone.
//!
//! `photoreal` 1 gives the plain shrine (the asset before this column) at
//! its own defaults instead.

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, ParamSpec as P, Part, Values, build as b, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the height to the finial's tip (m) and the little house's
/// width (m; the steps, the pedestal and the spire follow it).
pub const HEIGHT: f32 = 3.02;
pub const WIDTH: f32 = 0.49;
/// The stone's colour (linear), the niche's shade and the candle's light.
pub const COLOR: V3 = [0.118, 0.121, 0.134];
pub const NICHE: V3 = [0.085, 0.11, 0.15];
pub const LIGHT: V3 = [0.42, 0.7, 0.98];

pub const PARAMS: [P; 6] = [
    P::num("height", HEIGHT, 1.4, 6.0).unit("m").describe("Height to the finial's tip (m)"),
    P::num("width", WIDTH, 0.3, 1.2).unit("m").describe("Width of the little house (m); the steps, pedestal and spire follow it"),
    P::color("color", COLOR).describe("Stone colour"),
    P::color("niche", NICHE).describe("The niche's shade"),
    P::color("light", LIGHT).describe("The candle's light in the niche"),
    P::num("photoreal", 0.0, 0.0, 1.0).step(1.0).describe("1: the plain shrine (its own defaults) instead of the Gothic drawing"),
];

/// The plain shrine's own params (the asset before column 198).
const PLAIN: [P; 4] = [P::num("height", 2.6, 1.4, 4.5), P::num("width", 0.7, 0.4, 1.4), P::color("color", [0.6, 0.57, 0.5]), P::color("niche", [0.12, 0.1, 0.09])];

/// The deep shade in the blind lancets and the gable's tracery, the ink of
/// joints, pen strokes and cracks, and the pale lichen.
const SLATE: V3 = [0.018, 0.021, 0.029];
const INK: V3 = [0.008, 0.009, 0.014];
const LICHEN: V3 = [0.44, 0.48, 0.58];
/// The stone's four tones over its colour (the shaded undersides, the faces,
/// the mouldings, the lit tops) and the pale rubbed strokes and the candle.
const STONES: [f32; 4] = [0.62, 0.95, 1.12, 1.85];
const RUBBED: f32 = 4.5;
/// How far a pen stroke or a painted patch stands off its face (m).
const LIFT: f32 = 0.003;
/// The heights (m) at the default size, from the floor up. The two steps
/// (foot, top, half width) and the plinth block.
const STEPS: [[f32; 3]; 2] = [[0.0, 0.2, 0.47], [0.2, 0.38, 0.355]];
const BLOCK: [f32; 3] = [0.38, 0.62, 0.27];
/// The pedestal: its moulded foot's top, its half width and its top; its
/// cap's top and half width.
const PED_FOOT: f32 = 0.69;
const PED: f32 = 0.2;
const PED_TOP: f32 = 1.1;
const CAP_TOP: f32 = 1.16;
const CAP_A: f32 = 0.23;
/// The ledge the house stands on: its foot, top and half width.
const LEDGE_LO: f32 = 1.24;
const LEDGE_HI: f32 = 1.32;
const LEDGE_A: f32 = 0.31;
/// The house: its half width and top; the niche's floor, its opening's
/// width, springing and arcs' radius share, and its back wall (z).
const HOUSE: f32 = 0.245;
const HOUSE_TOP: f32 = 1.84;
const FLOOR: f32 = 1.335;
const OPEN_W: f32 = 0.25;
const OPEN_SPRING: f32 = 1.6;
const OPEN_K: f32 = 0.9;
const BACK: f32 = -0.07;
/// The cornice's top and half width; the spire's tip; the finial's size
/// (over the wall's, 0.4 m to its tip at 1).
const EAVE_TOP: f32 = 1.9;
const EAVE_A: f32 = 0.325;
const TIP: f32 = 2.72;
const FINIAL: f32 = 0.75;
/// The gable over the niche: how far its face stands out, its half width,
/// its foot, where its slopes start and its apex.
const G_AT: f32 = 0.28;
const G_HALF: f32 = 0.25;
const G_FOOT: f32 = 1.89;
const G_EAVE: f32 = 1.93;
const G_APEX: f32 = 2.26;
/// The lit side of a round shaft: the heading (from +x towards +z) the
/// studio's key light comes from.
const LIT: f32 = 0.35;
const UP: V3 = [0.0, 1.0, 0.0];
const X: V3 = [1.0, 0.0, 0.0];
const NX: V3 = [-1.0, 0.0, 0.0];
const Z: V3 = [0.0, 0.0, 1.0];
const NZ: V3 = [0.0, 0.0, -1.0];
const QUARTER: f32 = std::f32::consts::FRAC_PI_4;
/// A square's corner radius from its half width.
fn sq(half: f32) -> f32 {
    half * std::f32::consts::SQRT_2
}

/// The meshes the shrine is laid into, by tone.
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
    /// The niche's deep inside: its sides and soffit.
    cell: MeshBuilder,
    /// The candle's wax, lit by its own flame.
    wax: MeshBuilder,
    /// The mesh density.
    d: f32,
}

/// How many meshes the shrine is laid into.
const PARTS: usize = 13;

impl Kit {
    fn parts(self) -> [MeshBuilder; PARTS] {
        let [s0, s1, s2, s3] = self.stone;
        [self.ink, s0, s1, s2, s3, self.slate, self.rub, self.lichen, self.glass, self.heart, self.ground, self.cell, self.wax]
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

/// A cluster of pale lichen somewhere in the box `bx` of frame `f`, its
/// blots and spread `size` times the steps'.
fn lichen(k: &mut Kit, f: &Frame, bx: [f32; 4], seed: u32, id: u32, size: f32) {
    let g = f.lift(LIFT);
    let rn = |q: u32, n: u32, a: f32, c: f32| sh::range(seed ^ 0x11c4, id * 32 + q, n, a, c);
    let (cu, cv) = (rn(0, 1, bx[0], bx[1]), rn(0, 2, bx[2], bx[3]));
    let count = (rn(0, 3, 5.0, 11.0) * k.d) as u32;
    for q in 1..=count {
        let (u, v, r) = (cu + rn(q, 1, -0.07, 0.07) * size, cv + rn(q, 2, -0.05, 0.05) * size, rn(q, 3, 0.006, 0.016) * size);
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
/// every stone `stone[0]` to `stone[1]` long (their lengths and the courses'
/// break seeded); and on every
/// whole stone a pale line under its top arris, the pen's marks and now
/// and then a crack.
#[allow(clippy::too_many_arguments)]
fn ashlar(k: &mut Kit, f: &Frame, bx: [f32; 4], course: f32, stone: P2, seed: u32, id: u32, clip: &dyn Fn(P2) -> bool) {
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
            let c = a + rn(q, 2, stone[0], stone[1]);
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

/// A blind lancet on frame `g`: a sunk field in the shaded tone, its arch on jambs from
/// `foot`, a cusped arch inside it and a sill under it; `size` is its
/// width and its arcs' radius over it.
fn niche(k: &mut Kit, g: &Frame, size: P2, spring: f32, foot: f32, n: u32) {
    let [w, kk] = size;
    let [wf, kf] = within(w, kk, 0.02);
    let (curve, _) = pointed(wf, kf, n);
    let mut field: Vec<P2> = vec![[0.0, foot], [wf * 0.5, foot]];
    field.extend(curve.iter().rev().map(|p| [p[0], spring + p[1]]));
    field.push([-wf * 0.5, foot]);
    patch(&mut k.stone[0], g, &field, 0.004);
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

/// The way up a gable's slope toward its apex: on the left slope (`s` -1)
/// right and up, on the right slope left and up.
fn along_dir(g: &Frame, s: f32, du: f32, dv: f32, l: f32) -> V3 {
    normalize(add(mul(g.u, -s * du.abs() / l), mul(UP, dv / l)))
}

/// The four corners of a level square of half width `a`.
fn corners(a: f32) -> [(f32, f32); 4] {
    [(-a, -a), (a, -a), (a, a), (-a, a)]
}

/// A small square pinnacle on `c`: a block `half` wide, a steep pyramid and
/// a knop, `h` to its tip.
fn spike(k: &mut Kit, c: V3, half: f32, h: f32) {
    lathe(&mut k.stone[2], c, 4, QUARTER, &[[sq(half), 0.0], [sq(half), h * 0.35]], false);
    lathe(&mut k.stone[3], c, 4, QUARTER, &[[sq(half), h * 0.35], [sq(half * 1.25), h * 0.4], [sq(half * 0.15), h * 0.92]], false);
    lathe(&mut k.stone[3], c, 6, 0.0, &[[half * 0.15, h * 0.92], [half * 0.32, h * 0.96], [0.0, h]], false);
}

/// A step or block: a square riser of half width `a` from `y[0]` to `y[1]`
/// with its lit chamfer on top, each face coursed in rough stones `stone`
/// long, a few joints across its top in to the riser on it (`inner` out)
/// and lichen at its foot.
#[allow(clippy::too_many_arguments)]
fn block(k: &mut Kit, y: P2, a: f32, inner: f32, courses: u32, stone: P2, seed: u32, id: u32) {
    let [y0, y1] = y;
    let ch = 0.03;
    lathe(&mut k.stone[1], [0.0; 3], 4, QUARTER, &[[sq(a), y0], [sq(a), y1 - ch]], false);
    lathe(&mut k.stone[3], [0.0; 3], 4, QUARTER, &[[sq(a), y1 - ch], [sq(a - ch), y1]], true);
    for i in 0..4u32 {
        let f = Frame::side([0.0; 3], i, a);
        let at = id * 8 + i;
        ashlar(k, &f, [-a + 0.012, a - 0.012, y0 + 0.008, y1 - ch - 0.006], (y1 - ch - y0) / courses as f32, stone, seed, at, &|_| false);
        if i % 2 == 0 {
            lichen(k, &f, [-a + 0.05, a - 0.05, y0 + 0.02, y0 + 0.1], seed, 300 + at, 1.0);
        }
        // Joints across the top, from the arris in to the riser on it.
        if inner < a - ch - 0.04 {
            let top = Frame { o: add(mul(f.n, a - ch), [0.0, y1 + LIFT, 0.0]), u: f.u, v: mul(f.n, -1.0), n: UP };
            for q in 0..3u32 {
                let u = sh::range(seed ^ 0x70b, at * 8 + q, 1, -(a - ch) * 0.8, (a - ch) * 0.8);
                joint(k, &top, [u, 0.0], [u, a - ch - inner - 0.006], 0.012);
            }
        }
    }
}

/// The pedestal: a moulded foot on the block, the square shaft with a tall
/// blind cusped lancet in each face and a slim roll up each corner, a
/// moulded cap, and the corbel flaring out on brackets to the ledge.
fn pedestal(k: &mut Kit, seed: u32) {
    let n = steps(12, k.d);
    let o = [0.0; 3];
    let y0 = BLOCK[1];
    lathe(&mut k.stone[3], o, 4, QUARTER, &[[sq(PED + 0.045), y0], [sq(PED + 0.045), y0 + 0.022], [sq(PED + 0.022), y0 + 0.042]], false);
    lathe(&mut k.stone[2], o, 4, QUARTER, &[[sq(PED + 0.022), y0 + 0.042], [sq(PED + 0.022), PED_FOOT - 0.012], [sq(PED), PED_FOOT]], false);
    lathe(&mut k.stone[1], o, 4, QUARTER, &[[sq(PED), PED_FOOT], [sq(PED), PED_TOP]], false);
    lathe(&mut k.stone[0], o, 4, QUARTER, &[[sq(PED), PED_TOP], [sq(CAP_A), PED_TOP + 0.025]], false);
    lathe(&mut k.stone[2], o, 4, QUARTER, &[[sq(CAP_A), PED_TOP + 0.025], [sq(CAP_A), CAP_TOP]], false);
    lathe(&mut k.stone[0], o, 4, QUARTER, &[[sq(CAP_A), CAP_TOP], [sq(LEDGE_A - 0.03), LEDGE_LO]], false);
    lathe(&mut k.stone[2], o, 4, QUARTER, &[[sq(LEDGE_A - 0.03), LEDGE_LO], [sq(LEDGE_A), LEDGE_LO + 0.015], [sq(LEDGE_A), LEDGE_HI - 0.025]], false);
    lathe(&mut k.stone[3], o, 4, QUARTER, &[[sq(LEDGE_A), LEDGE_HI - 0.025], [sq(LEDGE_A - 0.025), LEDGE_HI]], true);
    for i in 0..4u32 {
        let g = Frame::side(o, i, PED);
        niche(k, &g, [0.22, 0.9], 0.86, 0.75, n);
        pen(k, &g, [-PED + 0.035, -0.15, 0.96, PED_TOP - 0.03], 2, seed, 80 + i * 2);
        pen(k, &g, [0.15, PED - 0.035, 0.96, PED_TOP - 0.03], 2, seed, 81 + i * 2);
        edge(k, &g, [-PED + 0.03, PED - 0.03], PED_TOP - 0.012, seed, 70 + i);
        // Brackets under the ledge.
        let c = Frame::side(o, i, CAP_A);
        for u in [-0.14f32, 0.14] {
            slab(&mut k.stone[2], &c, &rect([u - 0.026, u + 0.026], [CAP_TOP, LEDGE_LO + 0.015]), [0.0, LEDGE_A - CAP_A - 0.012]);
        }
        let l = Frame::side(o, i, LEDGE_A);
        edge(k, &l, [-LEDGE_A + 0.03, LEDGE_A - 0.03], LEDGE_HI - 0.04, seed, 74 + i);
    }
    // A crack down the front, left of its lancet, and one down the right.
    crack(k, &Frame::side(o, 0, PED), [-0.165, 1.07], 0.3, [-0.19, -0.152], seed, 7);
    crack(k, &Frame::side(o, 1, PED), [0.17, 1.0], 0.24, [0.153, 0.19], seed, 8);
    // Slim rolls up the corners.
    let tall = PED_TOP - PED_FOOT;
    for (q, (x, z)) in corners(PED).into_iter().enumerate() {
        let foot = [[0.042, 0.0], [0.042, 0.028], [0.03, 0.045]];
        let cap = [[0.024, tall - 0.045], [0.04, tall - 0.02], [0.04, tall]];
        column(k, [x, PED_FOOT, z], steps(8, k.d).max(6), &foot, [0.024, 0.045, tall - 0.045], &cap, [seed, 40 + q as u32]);
    }
}

/// A blind traceried lancet on a side or the back of the house: the blind
/// cusped lancet, a mullion and a trefoiled ring in its head.
fn window(k: &mut Kit, g: &Frame, n: u32) {
    niche(k, g, [0.2, 1.0], 1.58, 1.41, n);
    let t = g.lift(0.004);
    strip(&mut k.stone[2], &t.all(&[[0.0, 1.41], [0.0, 1.6]]), t.n, 0.02, [0.0, 0.028], false, false);
    let c = [0.0, 1.66];
    ring_bar(&mut k.stone[3], &t, c, 0.038, 0.013, [0.0, 0.026], k.d);
    strip(&mut k.stone[3], &t.all(&foil(c, 0.03, 3, sh::PI * 0.5, steps(6, k.d))), t.n, 0.009, [0.0, 0.022], true, false);
}

/// The little house on the ledge: walls with a blind lancet in each side and
/// the back; on its front the open niche under a moulded, cusped pointed
/// arch carried by two slim shafts, its floor, sill, deep sides and back;
/// and a slim shaft up each corner.
fn house(k: &mut Kit, seed: u32) {
    let n = steps(14, k.d);
    let (h, w) = (HOUSE, OPEN_W);
    let o = [0.0; 3];
    for i in 1..4u32 {
        let g = Frame::side(o, i, h);
        patch(&mut k.stone[1], &g, &rect([-h, h], [LEDGE_HI, HOUSE_TOP]), 0.0);
        window(k, &g, n);
        pen(k, &g, [-h + 0.03, -0.14, 1.62, HOUSE_TOP - 0.03], 2, seed, 120 + i * 2);
        pen(k, &g, [0.14, h - 0.03, 1.62, HOUSE_TOP - 0.03], 2, seed, 121 + i * 2);
        pen(k, &g, [-h + 0.03, -0.14, LEDGE_HI + 0.02, 1.5], 2, seed, 130 + i);
    }
    // The front round the opening: the jambs, under the floor, and the
    // spandrels over the arch.
    let f = Frame::side(o, 0, h);
    let (curve, _) = pointed(w, OPEN_K, n);
    let head: Vec<P2> = curve.iter().map(|p| [p[0], OPEN_SPRING + p[1]]).collect();
    let mid = head.len() / 2;
    let wall = &mut k.stone[1];
    patch(wall, &f, &rect([-h, -w * 0.5], [LEDGE_HI, HOUSE_TOP]), 0.0);
    patch(wall, &f, &rect([w * 0.5, h], [LEDGE_HI, HOUSE_TOP]), 0.0);
    patch(wall, &f, &rect([-w * 0.5, w * 0.5], [LEDGE_HI, FLOOR]), 0.0);
    let mut left = vec![[-w * 0.5, HOUSE_TOP]];
    left.extend_from_slice(&head[..=mid]);
    left.push([0.0, HOUSE_TOP]);
    patch(wall, &f, &left, 0.0);
    let mut right = vec![[w * 0.5, HOUSE_TOP], [0.0, HOUSE_TOP]];
    right.extend_from_slice(&head[mid..]);
    patch(wall, &f, &right, 0.0);
    // Inside: the back wall, the deep sides and soffit, the floor.
    let mut outline = vec![[-w * 0.5, FLOOR]];
    outline.extend_from_slice(&head);
    outline.push([w * 0.5, FLOOR]);
    let back = Frame { o: [0.0, 0.0, BACK], u: X, v: UP, n: Z };
    patch(&mut k.ground, &back, &outline, 0.0);
    let [wo, ko] = within(w, OPEN_K, -0.01);
    let (outer, _) = pointed(wo, ko, n);
    let mut sides = vec![[-wo * 0.5, FLOOR]];
    sides.extend(outer.iter().map(|p| [p[0], OPEN_SPRING + p[1]]));
    sides.push([wo * 0.5, FLOOR]);
    strip(&mut k.cell, &f.all(&sides), f.n, 0.02, [BACK - h, -0.002], false, false);
    let floor = [[-w * 0.5, FLOOR, BACK], [w * 0.5, FLOOR, BACK], [w * 0.5, FLOOR, h], [-w * 0.5, FLOOR, h]];
    face(&mut k.stone[2], &floor, [0.0, FLOOR - 1.0, 0.0]);
    slab(&mut k.stone[3], &f, &rect([-w * 0.5 - 0.035, w * 0.5 + 0.035], [FLOOR - 0.03, FLOOR]), [0.0, 0.03]);
    // The moulded arch and a bead inside it, on two slim shafts.
    let [wa, ka] = within(w, OPEN_K, -0.035);
    arch(&mut k.stone[2], &f, [0.0, OPEN_SPRING, OPEN_SPRING], [wa, ka, 0.045], [0.0, 0.04], n, false);
    let [wb, kb] = within(w, OPEN_K, -0.006);
    arch(&mut k.stone[3], &f, [0.0, OPEN_SPRING, FLOOR], [wb, kb, 0.012], [0.0, 0.022], n, false);
    let tall = OPEN_SPRING - FLOOR;
    for (q, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let foot = [[0.034, 0.0], [0.034, 0.025], [0.024, 0.04]];
        let cap = [[0.02, tall - 0.04], [0.036, tall - 0.018], [0.036, tall]];
        column(k, [s * wa * 0.5, FLOOR, h + 0.026], steps(8, k.d).max(6), &foot, [0.02, 0.04, tall - 0.04], &cap, [seed, 60 + q as u32]);
    }
    // Pen work either side of the opening, a pale line under the cornice.
    pen(k, &f, [-h + 0.02, -wa * 0.5 - 0.04, 1.4, 1.75], 3, seed, 140);
    pen(k, &f, [wa * 0.5 + 0.04, h - 0.02, 1.4, 1.75], 3, seed, 141);
    // Slim shafts up the corners.
    let tall = HOUSE_TOP - LEDGE_HI;
    for (q, (x, z)) in corners(h).into_iter().enumerate() {
        let foot = [[0.042, 0.0], [0.042, 0.026], [0.03, 0.042]];
        let cap = [[0.028, tall - 0.05], [0.044, tall - 0.025], [0.044, tall]];
        column(k, [x, LEDGE_HI, z], steps(8, k.d).max(6), &foot, [0.028, 0.042, tall - 0.05], &cap, [seed, 64 + q as u32]);
    }
}

/// The cornice on small corbels round the house's top, and a small pinnacle
/// on each of its corners.
fn cornice(k: &mut Kit) {
    loft(&mut k.stone[0], &square(HOUSE, HOUSE_TOP), &square(EAVE_A, HOUSE_TOP + 0.03));
    loft(&mut k.stone[2], &square(EAVE_A, HOUSE_TOP + 0.03), &square(EAVE_A, EAVE_TOP - 0.015));
    loft(&mut k.stone[3], &square(EAVE_A, EAVE_TOP - 0.015), &square(EAVE_A - 0.015, EAVE_TOP));
    for i in 0..4u32 {
        let g = Frame::side([0.0; 3], i, HOUSE);
        for u in [-0.17f32, 0.17] {
            slab(&mut k.stone[2], &g, &[[u - 0.022, HOUSE_TOP + 0.005], [u - 0.022, HOUSE_TOP - 0.03], [u, HOUSE_TOP - 0.055], [u + 0.022, HOUSE_TOP - 0.03], [u + 0.022, HOUSE_TOP + 0.005]], [0.0, 0.05]);
        }
    }
    let at = EAVE_A - 0.045;
    for (x, z) in corners(at) {
        spike(k, [x, EAVE_TOP, z], 0.032, 0.17);
    }
}

/// The steep four-sided spire: coursed slabs with their joints, pen marks,
/// pale lines up the hips and patches of pale lichen; a knop on its tip.
fn roof(k: &mut Kit, seed: u32) {
    let a = EAVE_A - 0.015;
    let rise = TIP - EAVE_TOP;
    lathe(&mut k.stone[1], [0.0, EAVE_TOP, 0.0], 4, QUARTER, &[[sq(a), 0.0], [0.0, rise]], false);
    let len = (rise * rise + a * a).sqrt();
    for i in 0..4u32 {
        let side = [Z, X, NZ, NX][i as usize];
        let f = Frame {
            o: add(mul(side, a), [0.0, EAVE_TOP, 0.0]),
            u: [side[2], 0.0, -side[0]],
            v: normalize(add(mul(side, -a), [0.0, rise, 0.0])),
            n: normalize(add(mul(side, rise), [0.0, a, 0.0])),
        };
        let g = f.lift(LIFT);
        let half = |t: f32| a * (1.0 - t / len);
        // A course of big slabs every so far up, a head joint now and then.
        let rows = 4u32;
        let course = len * 0.9 / rows as f32;
        for j in 0..rows {
            let (lo, hi) = (course * j as f32, course * (j + 1) as f32);
            let hw = half(hi) - 0.015;
            if hw < 0.03 {
                break;
            }
            joint(k, &g, [-hw, hi], [hw, hi], 0.009);
            let count = ((half(lo) * 2.0) / 0.3).round().max(1.0) as u32;
            let off = sh::range(seed ^ 0x5a7e, i * 64 + j, 1, 0.0, 1.0);
            for q in 0..count {
                let u = -half(hi) + (q as f32 + off) / count as f32 * half(hi) * 2.0;
                if u.abs() < half(hi) - 0.03 {
                    joint(k, &g, [u, lo + 0.01], [u, hi - 0.01], 0.008);
                }
            }
            pen(k, &f, [-half(hi) * 0.75, half(hi) * 0.75, lo + 0.015, hi - 0.015], 3, seed, 500 + i * 16 + j);
            if sh::range(seed ^ 0xc2, i * 16 + j, 1, 0.0, 1.0) < 0.6 {
                let u = sh::range(seed ^ 0xc2, i * 16 + j, 2, -half(hi) * 0.6, half(hi) * 0.6);
                crack(k, &f, [u, hi - 0.015], course * 0.8, [-half(hi) + 0.03, half(hi) - 0.03], seed, 520 + i * 16 + j);
            }
        }
        // Patches of pale lichen, the biggest low down.
        for q in 0..5u32 {
            let (t0, t1) = (len * (0.04 + 0.13 * q as f32), len * (0.2 + 0.13 * q as f32));
            let hw = half(t1) * 0.75;
            lichen(k, &f, [-hw, hw, t0, t1], seed, 600 + i * 8 + q, 2.4 - 0.3 * q as f32);
        }
        // A pale line up the hip on this face's right.
        let hip = normalize(sub([0.0, TIP, 0.0], add(add(mul(side, a), mul(f.u, a)), [0.0, EAVE_TOP, 0.0])));
        let lo = add(add(mul(side, a), mul(f.u, a)), [0.0, EAVE_TOP, 0.0]);
        let out = normalize(add(side, f.u));
        let hf = Frame { o: add(lo, mul(out, LIFT * 2.0)), u: normalize(cross(hip, out)), v: hip, n: out };
        let (mut t, mut q) = (0.06f32, 0u32);
        while t < len * 1.2 && q < 12 {
            let rn = |nn: u32, x: f32, y: f32| sh::range(seed ^ 0x41b, i * 32 + q, nn, x, y);
            let end = t + rn(1, 0.08, 0.2);
            if rn(2, 0.0, 1.0) < 0.8 {
                stroke(&mut k.rub, &hf, [0.0, t], [0.0, end.min(len * 1.3)], 0.008);
            }
            t = end + rn(3, 0.03, 0.08);
            q += 1;
        }
    }
    // The knop under the finial.
    lathe(&mut k.stone[3], [0.0, TIP - 0.07, 0.0], 8, 0.0, &[[0.02, 0.0], [0.042, 0.02], [0.046, 0.04], [0.03, 0.06], [0.02, 0.07]], false);
}

/// The gable over the niche: its own little roof back into the spire, the
/// slab with a pointed arch round a quatrefoiled ring and two trefoils, the
/// coping with a pale line along it, knops at its feet and a small pinnacle
/// on its apex.
fn gable(k: &mut Kit) {
    let n = steps(14, k.d);
    let small = steps(8, k.d);
    let g = Frame::side([0.0; 3], 0, G_AT);
    slab(&mut k.stone[1], &g, &[[-G_HALF - 0.02, EAVE_TOP], [G_HALF + 0.02, EAVE_TOP], [0.0, G_APEX + 0.025]], [-G_AT, 0.0]);
    slab(&mut k.stone[2], &g, &[[-G_HALF, G_FOOT], [G_HALF, G_FOOT], [G_HALF, G_EAVE], [0.0, G_APEX], [-G_HALF, G_EAVE]], [0.0, 0.04]);
    let t = g.lift(0.04);
    // The arch's dark field, its moulding and a sill under it.
    let (aw, ak, spring) = (0.36f32, 0.8f32, G_FOOT + 0.035);
    let [wf, kf] = within(aw, ak, 0.02);
    let (curve, _) = pointed(wf, kf, n);
    let mut field: Vec<P2> = vec![[0.0, spring], [wf * 0.5, spring]];
    field.extend(curve.iter().rev().map(|p| [p[0], spring + p[1]]));
    field.push([-wf * 0.5, spring]);
    patch(&mut k.slate, &t, &field, 0.002);
    arch(&mut k.stone[3], &t, [0.0, spring, spring], [aw, ak, 0.035], [0.0, 0.035], n, false);
    strip(&mut k.stone[3], &t.all(&[[-aw * 0.5 - 0.02, spring - 0.01], [aw * 0.5 + 0.02, spring - 0.01]]), t.n, 0.028, [0.0, 0.03], false, false);
    // The quatrefoiled ring in its head, two trefoils under it.
    let c = [0.0, spring + 0.135];
    ring_bar(&mut k.stone[3], &t, c, 0.066, 0.02, [0.0, 0.032], k.d);
    strip(&mut k.stone[3], &t.all(&foil(c, 0.055, 4, QUARTER, small)), t.n, 0.012, [0.0, 0.028], true, false);
    for s in [-1.0f32, 1.0] {
        let c2 = [s * 0.093, spring + 0.052];
        ring_bar(&mut k.stone[3], &t, c2, 0.036, 0.014, [0.0, 0.028], k.d);
        strip(&mut k.stone[3], &t.all(&foil(c2, 0.028, 3, sh::PI * 0.5, steps(6, k.d))), t.n, 0.009, [0.0, 0.024], true, false);
    }
    // The coping up the slopes, knops at its feet, a pinnacle on the apex.
    let (eave, apex) = ([G_HALF + 0.03, G_EAVE - 0.025], [0.0, G_APEX + 0.03]);
    strip(&mut k.stone[3], &g.all(&[[-eave[0], eave[1]], apex, eave]), g.n, 0.045, [-0.01, 0.06], false, true);
    let (du, dv) = (apex[0] - eave[0], apex[1] - eave[1]);
    let l = (du * du + dv * dv).sqrt();
    for s in [-1.0f32, 1.0] {
        // A pale line along the coping's lit top.
        let along = along_dir(&g, s, du, dv, l);
        let top = Frame { o: add(g.at([s * eave[0], eave[1] + 0.024]), mul(g.n, 0.025)), u: along, v: g.n, n: normalize(add(mul(g.u, s * dv / l), mul(UP, du.abs() / l))) };
        stroke(&mut k.rub, &top.lift(LIFT), [0.03, 0.0], [l * 0.8, 0.0], 0.007);
        spike(k, add(g.at([s * eave[0], eave[1] - 0.02]), mul(g.n, 0.025)), 0.03, 0.13);
    }
    spike(k, add(g.at([apex[0], apex[1] - 0.02]), mul(g.n, 0.025)), 0.04, 0.22);
}

/// The candle on its dish in the niche: wax running down it, a wick, the
/// flame, and its light on the niche's back.
fn candle(k: &mut Kit) {
    let c = [0.0, FLOOR, (HOUSE + BACK) * 0.5 + 0.015];
    lathe(&mut k.stone[2], c, 12, 0.0, &[[0.07, 0.0], [0.07, 0.012], [0.05, 0.02], [0.036, 0.024]], true);
    let wax = add(c, [0.0, 0.024, 0.0]);
    lathe(&mut k.wax, wax, 12, 0.0, &[[0.044, 0.0], [0.042, 0.008], [0.034, 0.012], [0.034, 0.128], [0.027, 0.137], [0.01, 0.139]], true);
    // Wax that ran down it and pooled on the dish.
    for (q, (a, l)) in [(0.3f32, 0.07f32), (1.6, 0.05), (2.7, 0.085), (4.3, 0.04), (5.4, 0.06)].into_iter().enumerate() {
        let r = 0.034;
        let p0 = add(wax, add(mul(dir(a), r), [0.0, 0.13, 0.0]));
        let p1 = add(wax, add(mul(dir(a), r), [0.0, 0.13 - l, 0.0]));
        bar(&mut k.wax, &[p0, p1], dir(a), &|t| 0.012 * (1.0 - t * 0.4) + 0.002 * (q as f32 % 2.0), [-0.002, 0.005], false, false);
    }
    let wick = add(wax, [0.0, 0.137, 0.0]);
    lathe(&mut k.ink, wick, 4, 0.0, &[[0.003, 0.0], [0.003, 0.022]], false);
    lathe(&mut k.heart, add(wick, [0.0, 0.016, 0.0]), 8, 0.0, &[[0.0, 0.0], [0.014, 0.014], [0.016, 0.03], [0.01, 0.052], [0.0, 0.082]], false);
    // Its light on the back of the niche, brightest round the flame.
    let back = Frame { o: [0.0, 0.0, BACK], u: X, v: UP, n: Z };
    let at = [0.0, FLOOR + 0.215];
    let oval: Vec<P2> = (0..24u32)
        .map(|i| {
            let t = i as f32 / 24.0 * sh::TAU;
            [at[0] + 0.07 * t.cos(), at[1] + 0.1 * t.sin()]
        })
        .collect();
    patch(&mut k.glass, &back, &oval, 0.003);
}

/// Turns a mesh by `a` (radians) round the upright through the origin.
#[cfg(test)]
fn turn_y(m: &mut Mesh, a: f32) {
    let (c, s) = (a.cos(), a.sin());
    for v in &mut m.vertices {
        let (x, z) = (v[0], v[2]);
        v[0] = x * c + z * s;
        v[2] = -x * s + z * c;
    }
}

/// The plain shrine the asset was before column 198: a stepped plinth, a
/// square shaft, a little house with a dark niche and a four-sided spire.
fn plain(v: &Values) -> Output {
    let (h, w) = (v.f("height"), v.f("width"));
    let mut stone = b::cbox([w * 1.5, h * 0.08, w * 1.5], [0.0, h * 0.04, 0.0]);
    geo::merge(&mut stone, &b::cbox([w * 1.25, h * 0.06, w * 1.25], [0.0, h * 0.11, 0.0]));
    geo::merge(&mut stone, &b::cbox([w * 0.7, h * 0.38, w * 0.7], [0.0, h * 0.33, 0.0]));
    let (hy, hh) = (h * 0.52, h * 0.24);
    geo::merge(&mut stone, &b::cbox([w, hh, w], [0.0, hy + hh * 0.5, 0.0]));
    geo::merge(&mut stone, &b::cbox([w * 1.12, h * 0.03, w * 1.12], [0.0, hy + hh + h * 0.015, 0.0]));
    let base = hy + hh + h * 0.03;
    let mut spire = sh::frustum(w * 0.62, 0.0, h - base, 4);
    sh::rotate(&mut spire, [0.0, 1.0, 0.0], sh::PI * 0.25);
    geo::transform(&mut spire, [1.0; 3], [0.0, base, 0.0]);
    geo::merge(&mut stone, &spire);
    let niche = b::cbox([w * 0.5, hh * 0.7, 0.04], [0.0, hy + hh * 0.5, w * 0.5 + 0.005]);
    Output::Parts(vec![Part::new(stone, v.color("color")), Part::new(niche, v.color("niche"))])
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain(&Values::defaults(&PLAIN));
    }
    let d = v.density().clamp(0.25, 1.0);
    let s = (v.f("height") / HEIGHT).clamp(0.3, 4.0);
    let wide = (v.f("width") / WIDTH).clamp(0.5, 3.0) * s;
    let (stone, light, cell) = (v.color("color"), v.color("light"), v.color("niche"));
    let mut k = Kit { d, ..Kit::default() };
    block(&mut k, [STEPS[0][0], STEPS[0][1]], STEPS[0][2], STEPS[1][2], 1, [0.24, 0.4], seed, 1);
    block(&mut k, [STEPS[1][0], STEPS[1][1]], STEPS[1][2], BLOCK[2], 1, [0.22, 0.36], seed, 2);
    block(&mut k, [BLOCK[0], BLOCK[1]], BLOCK[2], PED + 0.045, 2, [0.16, 0.3], seed, 3);
    pedestal(&mut k, seed);
    house(&mut k, seed);
    cornice(&mut k);
    roof(&mut k, seed);
    gable(&mut k);
    candle(&mut k);
    fleur(&mut k, [0.0, TIP, 0.0], FINIAL);
    let mut all: [Mesh; PARTS] = Default::default();
    for (to, m) in all.iter_mut().zip(k.parts()) {
        let mut m = done(m);
        geo::transform(&mut m, [wide, s, wide], [0.0; 3]);
        geo::merge(to, &m);
    }
    let [ink, s0, s1, s2, s3, slate, rub, lichen, glass, heart, ground, cell_m, wax] = all;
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
        Part::surfaced(glass, glow(tint(light, 0.85), 0.9, 0x9)),
        Part::surfaced(heart, glow([0.86, 0.95, 1.0], 1.8, 0xb)),
        Part::surfaced(ground, glow(tint(light, 0.42), 0.55, 0xd)),
        Part::new(cell_m, cell).material("stone"),
        Part::surfaced(wax, glow([0.62, 0.66, 0.74], 0.3, 0xf)),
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
        let Some(a) = reg.get("architecture-wayside-shrines") else { panic!("the asset is not in this build") };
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

    /// The shrine stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more, it stands on the
    /// ground, every part is sound and the painted parts carry their
    /// materials.
    #[test]
    fn the_shrine_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("architecture-wayside-shrines: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 5_000 && th < 90_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(high.len(), PARTS, "a part is empty");
        assert_eq!(high.iter().filter(|p| p.surface.is_some()).count(), 9, "the painted parts");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= 0.0), "under the ground");
            assert!(p.mesh.vertices.iter().all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-2), "a normal is not a unit");
        }
        let (lo, hi) = bounds(&high);
        assert!((hi[1] - HEIGHT).abs() < 2e-3 && lo[1].abs() < 1e-4, "{} to {} high", lo[1], hi[1]);
        // The bottom step is the widest thing, square on the origin.
        let reach = STEPS[0][2];
        for c in [0usize, 2] {
            assert!((hi[c] - reach).abs() < 0.01 && (lo[c] + reach).abs() < 0.01, "axis {c} spans {} to {}", lo[c], hi[c]);
        }
    }

    /// The same seed makes the same shrine; another seed moves the hand's
    /// marks and the joints, never the shade, the light or the bounds.
    #[test]
    fn the_seed_moves_the_hands_marks_only() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        // Part 5 is the deep shade, 8 to 12 the light, the niche and the wax.
        for i in [5usize, 8, 9, 10, 11, 12] {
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

    /// The height sizes the whole shrine, the width its plan, and
    /// `photoreal` 1 gives the plain shrine back.
    #[test]
    fn the_shrine_is_sized_as_asked() {
        let tall = made(&[("height", HEIGHT * 1.5)], 1, 1.0);
        let (lo, hi) = bounds(&tall);
        assert!((hi[1] - HEIGHT * 1.5).abs() < 3e-3 && lo[1].abs() < 1e-4, "{} high", hi[1]);
        assert!((hi[0] - STEPS[0][2] * 1.5).abs() < 0.015, "the tall shrine is {} wide", hi[0]);
        let wide = made(&[("width", WIDTH * 1.4)], 1, 1.0);
        let (_, hw) = bounds(&wide);
        assert!((hw[0] - STEPS[0][2] * 1.4).abs() < 0.015 && (hw[1] - HEIGHT).abs() < 2e-3, "the wide shrine reaches {hw:?}");
        match output(&[("photoreal", 1.0)], 1, 1.0) {
            Output::Parts(p) => {
                let (_, top) = bounds(&p);
                assert_eq!(p.len(), 2);
                assert!((top[1] - 2.6).abs() < 0.02, "the plain shrine is {} high", top[1]);
            }
            _ => panic!("the plain shrine is two parts"),
        }
    }

    /// The light: its parts are the glow material and lie inside the niche,
    /// behind the house's front; the heights stack in order.
    #[test]
    fn the_candle_lights_the_niche() {
        let parts = made(&[], 1, 1.0);
        for i in [8usize, 9, 10, 12] {
            assert!(parts[i].surface.is_some(), "part {i} of the light is not painted");
            for v in &parts[i].mesh.vertices {
                assert!(v[1] >= FLOOR - 1e-4 && v[1] < OPEN_SPRING + 0.25, "light at height {}", v[1]);
                assert!(v[0].abs() <= OPEN_W * 0.5 + 1e-4 && v[2] >= BACK - 1e-4 && v[2] < HOUSE, "light {:?} is not in the niche", v);
            }
        }
        const _: () = assert!(STEPS[0][1] == STEPS[1][0] && STEPS[1][1] == BLOCK[0] && BLOCK[1] < PED_FOOT && PED_FOOT < PED_TOP && PED_TOP < CAP_TOP);
        const _: () = assert!(CAP_TOP < LEDGE_LO && LEDGE_LO < LEDGE_HI && LEDGE_HI < FLOOR && FLOOR < OPEN_SPRING && OPEN_SPRING < HOUSE_TOP && HOUSE_TOP < EAVE_TOP);
        const _: () = assert!(EAVE_TOP < G_FOOT + 0.02 && G_FOOT < G_EAVE && G_EAVE < G_APEX && G_APEX < TIP && STEPS[0][2] > STEPS[1][2] && STEPS[1][2] > BLOCK[2] && BLOCK[2] > PED);
        // The finial's tip is the shrine's top.
        assert!((TIP + FINIAL * 0.4 - HEIGHT).abs() < 1e-4);
    }

    /// A level box's loop goes round; the sides look out; a turned mesh
    /// keeps its size.
    #[test]
    fn frames_face_out() {
        assert_eq!(square(1.0, 0.0).len(), 4);
        for (i, n) in [Z, X, NZ, NX].into_iter().enumerate() {
            assert_eq!(Frame::side([1.0, 0.0, 2.0], i as u32, 0.5).n, n);
        }
        let mut m = b::cbox([1.0, 1.0, 1.0], [0.0; 3]);
        turn_y(&mut m, 0.3);
        assert!(m.vertices.iter().all(|v| (v[0] * v[0] + v[2] * v[2]).sqrt() < 0.71));
    }
}
