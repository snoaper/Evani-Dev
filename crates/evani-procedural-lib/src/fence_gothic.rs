// evani-block mod: feature = "architecture-fences"
//! Fences, Gothic Hand-Drawn (architecture-fences; Evani.commons column
//! 174): a run of Gothic iron railings on a low stone wall between two
//! stone piers, as its reference draws one. The run lies along x, its front
//! to +z, its middle on the origin.
//!
//! The piers: a plinth of two courses of big stones over a dark bed (every
//! joint a real groove, at a seeded place), a chamfered step, a square
//! shaft between four corner posts with capitals, each face a sunk panel of
//! blind tracery (a pointed arch on its jambs, a ring with a glowing blue
//! quatrefoil in its head and a dark cusped lancet under it), a weathered
//! cornice with an iron spike on every corner, and a steep spire with a
//! gabled blue light standing out of each face.
//!
//! The railings: heavy square standards, their feet strapped to the wall,
//! each under a tall spear; between two of them a bay of bar tracery: a
//! depressed pointed arch from standard to standard, two lesser arches
//! under it with a foiled ring between their heads, a foiled ring in each
//! spandrel, slim six-sided bars with knops rising into the arches, a
//! cusped head between every two bars, a low arcade of cusped arches
//! between the two bottom rails, and a small spear over every bar on the
//! top rail, a taller one over the arch's point.
//!
//! The style is in the shapes and the tones: every form is faceted, so the
//! engine's ink outline finds its edges; the stone is laid in four near
//! tones of one cold grey (recesses, two bodies, lit tops), the iron in
//! three (recesses, bodies, mouldings), with the hand's marks as real, thin
//! geometry: pale broken lines under the stones' arrises and down the
//! iron's faces, dark pen strokes and cracks and pale scratches on the
//! stones, clusters of pale lichen at their feet and frost hanging from
//! the cornices. The glass glows a pale ice blue. In a game without the
//! recipe stage the painted parts draw flat in their tones.
//!
//! Written fresh for Evani.Dev. A railing is one small unit (a bar, its
//! knops and its spear) stepped across a bay, in panels between heavier
//! standards on a stone plinth, as iron railings are made; the tracery is
//! bar tracery set out with compasses (a pointed arch from two arcs, foils
//! as small circles inside a larger one meeting in cusps), pierced in the
//! iron and blind on the piers; each pier ends as a pinnacle does. The
//! lathe, bar, stroke and arch helpers are this library's Gothic bollards'
//! (column 166), copied so each module stands alone.
//!
//! `photoreal` 1 gives the plain picket fence (the asset before this
//! column) at its own defaults instead.

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, ParamSpec as P, Part, Values, build as b, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the run from the middle of one pier to the middle of the
/// other (m), the railing's height to its top rail (m) and the bars in a
/// bay.
pub const LENGTH: f32 = 5.3;
pub const HEIGHT: f32 = 1.55;
pub const BARS: f32 = 5.0;
/// The iron's colour (linear) and the glass's light.
pub const COLOR: V3 = [0.078, 0.08, 0.09];
pub const LIGHT: V3 = [0.42, 0.7, 0.98];
/// At the default height: the tips of the piers' spires and of the
/// standards' spears (m).
pub const PIER_TOP: f32 = 2.66;
pub const SPEAR_TOP: f32 = 2.1;

pub const PARAMS: [P; 6] = [
    P::num("length", LENGTH, 2.0, 30.0).unit("m").describe("From the middle of one stone pier to the middle of the other (m)"),
    P::num("height", HEIGHT, 0.8, 2.4).unit("m").describe("The railing's height to its top rail (m); the piers and the spears rise above it"),
    P::num("bars", BARS, 2.0, 9.0).step(1.0).describe("Upright bars in each bay, between two standards"),
    P::color("color", COLOR).describe("Iron colour"),
    P::color("light", LIGHT).describe("The light of the glass in the piers"),
    P::num("photoreal", 0.0, 0.0, 1.0).step(1.0).describe("1: the plain picket fence (its own defaults) instead of the Gothic drawing"),
];

/// The plain picket fence's own params (the asset before column 174).
const PLAIN: [P; 4] = [P::num("length", 6.0, 1.0, 30.0), P::num("height", 1.0, 0.4, 2.0), P::num("gap", 0.05, 0.01, 0.2), P::color("color", [0.86, 0.85, 0.8])];

/// The stone (linear), the deep shade inside the piers' lancets, the ink of
/// joints, pen strokes and cracks, and the pale lichen and frost.
const STONE: V3 = [0.105, 0.108, 0.125];
const SLATE: V3 = [0.04, 0.048, 0.066];
const INK: V3 = [0.008, 0.009, 0.014];
const LICHEN: V3 = [0.44, 0.48, 0.58];
/// The stone's four tones over its colour (recesses, two bodies, lit
/// tops), the iron's three over its own (recesses, bodies, mouldings), the
/// pale rubbed strokes over the stone and the pale lines over the iron.
const STONES: [f32; 4] = [0.5, 0.92, 1.08, 1.5];
const TONES: [f32; 3] = [0.58, 1.0, 2.1];
const RUBBED: f32 = 4.5;
const GLINT: f32 = 4.4;
/// How far a pen stroke or a painted patch stands off its face (m).
const LIFT: f32 = 0.003;
/// A ledge's tilt, so that it faces up or down without a doubt (m).
const TILT: f32 = 0.002;
/// The low wall: its top and its half thickness (m).
const WALL: f32 = 0.26;
const WALL_Z: f32 = 0.17;
/// The railing's heights (m): its bottom rail, the arcade's rail, where the
/// heads between the bars spring, where the big arches spring, the main
/// arch's rise and the lesser arches' rise. Its top rail is at `HEIGHT`.
const R0: f32 = 0.3;
const R1: f32 = 0.5;
const LANCET: f32 = 0.98;
const SPRING: f32 = 1.17;
const RISE: f32 = 0.33;
const SUB_RISE: f32 = 0.17;
/// A standard's half width, a bar's radius and a bay's width to aim for.
const STD: f32 = 0.038;
const BAR: f32 = 0.011;
const BAY: f32 = 1.2;
/// A pier (m): its plinth's half width and top, its shaft's foot, top and
/// half width, how deep its panels are sunk, its cornice's half width and
/// top, its spire's half width and foot.
pub const PLINTH: f32 = 0.38;
const Y_PLINTH: f32 = 0.54;
const Y_SHAFT: f32 = 0.7;
const Y_SHAFT_TOP: f32 = 1.8;
const SHAFT: f32 = 0.25;
const SINK: f32 = 0.03;
const CORNICE: f32 = 0.33;
const Y_CORNICE: f32 = 1.95;
const SPIRE: f32 = 0.165;
const Y_SPIRE: f32 = 2.1;
const UP: V3 = [0.0, 1.0, 0.0];
const X: V3 = [1.0, 0.0, 0.0];
const NX: V3 = [-1.0, 0.0, 0.0];
const Z: V3 = [0.0, 0.0, 1.0];
const NZ: V3 = [0.0, 0.0, -1.0];
const C30: f32 = 0.866_025_4;
const QUARTER: f32 = std::f32::consts::FRAC_PI_4;

/// A square's corner radius from its half width.
fn sq(half: f32) -> f32 {
    half * std::f32::consts::SQRT_2
}

/// The meshes the fence is laid into, by tone.
#[derive(Default)]
struct Kit {
    /// Dark ink: the beds under the stones, joints, pen strokes and cracks.
    ink: MeshBuilder,
    /// The stone in its four tones: recesses, two bodies, lit tops.
    stone: [MeshBuilder; 4],
    /// The iron: recesses, bodies, mouldings.
    dark: MeshBuilder,
    mid: MeshBuilder,
    lit: MeshBuilder,
    /// The deep shade inside the piers' lancets.
    slate: MeshBuilder,
    /// Pale lines down the iron.
    glint: MeshBuilder,
    /// Pale rubbed strokes on the stone.
    rub: MeshBuilder,
    /// Pale lichen and frost.
    lichen: MeshBuilder,
    /// The glass: its pale panes, its deeper ones, the white hearts and
    /// the dark blue ground they lie on.
    glass: MeshBuilder,
    deep: MeshBuilder,
    heart: MeshBuilder,
    ground: MeshBuilder,
    /// The mesh density.
    d: f32,
}

/// How many meshes the fence is laid into.
const PARTS: usize = 16;

impl Kit {
    fn parts(self) -> [MeshBuilder; PARTS] {
        let [s0, s1, s2, s3] = self.stone;
        [self.ink, s0, s1, s2, s3, self.dark, self.mid, self.lit, self.slate, self.glint, self.rub, self.lichen, self.glass, self.deep, self.heart, self.ground]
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

/// A quatrefoil's outline in a circle of radius `r` round `c`: four lobes
/// meeting in four cusps (a closed loop).
fn quatrefoil(c: P2, r: f32, n: u32) -> Vec<P2> {
    let (off, lobe) = (0.55 * r, 0.4 * r);
    let t = (off - (2.0 * lobe * lobe - off * off).max(0.0).sqrt()) * 0.5;
    let half = t.atan2(t - off);
    let mut out = Vec::new();
    for q in 0..4 {
        let turn = q as f32 * sh::PI * 0.5;
        let (cs, sn) = (turn.cos(), turn.sin());
        for i in 0..n {
            let a = -half + 2.0 * half * i as f32 / n as f32;
            let p = [off + lobe * a.cos(), lobe * a.sin()];
            out.push([c[0] + p[0] * cs - p[1] * sn, c[1] + p[0] * sn + p[1] * cs]);
        }
    }
    out
}

/// A round stud on frame `f` at `c`: a low dome `r` across its foot and
/// `h` high, smooth.
fn dome(m: &mut MeshBuilder, f: &Frame, c: P2, r: f32, h: f32, sides: u32, rings: u32) {
    let o = f.at(c);
    let base = m.mesh.vertices.len() as u32;
    for j in 0..rings {
        let phi = j as f32 / rings as f32 * sh::PI * 0.5;
        for i in 0..sides {
            let a = i as f32 / sides as f32 * sh::TAU;
            let radial = add(mul(f.u, a.cos()), mul(f.v, a.sin()));
            let nn = normalize(add(mul(radial, phi.cos() * h), mul(f.n, phi.sin() * r)));
            m.vertex(add(o, add(mul(radial, r * phi.cos()), mul(f.n, h * phi.sin()))), nn);
        }
    }
    let pole = m.vertex(add(o, mul(f.n, h)), f.n);
    for j in 0..rings {
        for i in 0..sides {
            let (p, q) = (base + j * sides + i, base + j * sides + (i + 1) % sides);
            if j + 1 < rings {
                m.quad(p, q, q + sides, p + sides);
            } else {
                m.tri(p, q, pole);
            }
        }
    }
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

/// A depressed pointed arch `w` wide and `rise` high springing from v = 0:
/// two arcs struck from below the springing line, each bulging `sag` of its
/// chord; from its left foot over its point to its right foot.
fn dropped(w: f32, rise: f32, sag: f32, n: u32) -> Vec<P2> {
    let (foot, chord) = ([-w * 0.5, 0.0f32], [w * 0.5, rise]);
    let len = (chord[0] * chord[0] + chord[1] * chord[1]).sqrt().max(1e-6);
    let s = (sag * len).max(len * 0.01);
    let r = (len * len * 0.25 + s * s) / (2.0 * s);
    // The centre lies under the chord, towards the arch's middle.
    let c = [foot[0] + chord[0] * 0.5 + chord[1] / len * (r - s), chord[1] * 0.5 - chord[0] / len * (r - s)];
    let mut a0 = (foot[1] - c[1]).atan2(foot[0] - c[0]);
    if a0 < 0.0 {
        a0 += sh::TAU;
    }
    let a1 = (rise - c[1]).atan2(-c[0]);
    let mut pts = arc(c, r, a0, a1, n);
    pts[0] = foot;
    pts[n as usize] = [0.0, rise];
    let right: Vec<P2> = pts.iter().rev().skip(1).map(|p| [-p[0], p[1]]).collect();
    pts.extend(right);
    pts
}

/// How high the curve `c` (its points running left to right) stands at
/// `x`; 0 outside it.
fn rise_at(c: &[P2], x: f32) -> f32 {
    c.windows(2).find(|w| x >= w[0][0] && x <= w[1][0]).map_or(0.0, |w| {
        let t = (x - w[0][0]) / (w[1][0] - w[0][0]).max(1e-6);
        w[0][1] + (w[1][1] - w[0][1]) * t
    })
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

/// A ring of radius `r` round `c` on frame `f` as a bar `size[0]` wide from
/// `-size[1]` to `size[1]` off the frame, standing free; `foil` sets a
/// quatrefoil in it.
fn roundel(k: &mut Kit, f: &Frame, c: P2, r: f32, size: P2, foil: bool) {
    let [bw, t] = size;
    let turn = steps(20, k.d).max(8);
    let circle: Vec<P2> = arc(c, r, 0.0, sh::TAU, turn).into_iter().take(turn as usize).collect();
    strip(&mut k.mid, &f.all(&circle), f.n, bw, [-t, t], true, true);
    if foil {
        let q = quatrefoil(c, r - bw * 0.4, steps(6, k.d));
        strip(&mut k.lit, &f.all(&q), f.n, bw * 0.6, [-t * 0.8, t * 0.8], true, true);
    }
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

/// A crack on frame `f` from `from`, running down in a few jagged legs.
fn crack(k: &mut Kit, f: &Frame, from: P2, len: f32, seed: u32, id: u32) {
    let mut pts = vec![from];
    for q in 0..4u32 {
        let last = pts[pts.len() - 1];
        let lean = sh::range(seed ^ 0xc4a, id * 8 + q, 1, -0.7, 0.7);
        pts.push([last[0] + lean * len * 0.25, last[1] - len * 0.25]);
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

/// A pale broken line up frame `f` at `u`, from `span[0]` to `span[1]`,
/// `w` wide: the light down an iron bar.
fn glints(k: &mut Kit, f: &Frame, u: f32, span: P2, w: f32, seed: u32, id: u32) {
    let (mut v, mut q) = (span[0], 0u32);
    while v < span[1] && q < 12 {
        let rn = |n: u32, a: f32, c: f32| sh::range(seed ^ 0x611, id * 16 + q, n, a, c);
        let end = (v + rn(1, 0.08, 0.3)).min(span[1]);
        if rn(2, 0.0, 1.0) < 0.72 && end - v > 0.03 {
            stroke(&mut k.glint, f, [u, v], [u, end], w);
        }
        v = end + rn(3, 0.03, 0.12);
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

/// Frost hanging from the edge at height `top` of frame `f`, from
/// `span[0]` to `span[1]`: a pale band with a ragged foot and a few drips.
fn frost(k: &mut Kit, f: &Frame, span: P2, top: f32, seed: u32, id: u32) {
    let g = f.lift(LIFT);
    let n = (((span[1] - span[0]) / 0.03) as u32).clamp(2, 24);
    let hang = |i: u32| {
        let r = sh::range(seed ^ 0xf057, id * 32 + i, 1, 0.0, 1.0);
        0.012 + 0.04 * r * r + if r > 0.86 { 0.045 } else { 0.0 }
    };
    for i in 0..n {
        let at = |j: u32| span[0] + (span[1] - span[0]) * j as f32 / n as f32;
        let (da, dc) = (if i == 0 { 0.0 } else { hang(i) }, if i + 1 == n { 0.0 } else { hang(i + 1) });
        patch(&mut k.lichen, &g, &[[at(i), top], [at(i + 1), top], [at(i + 1), top - dc], [at(i), top - da]], 0.0);
    }
}

/// One course of a square plinth of half width `half` round `c`, from
/// `y[0]` to `y[1]`: four stones, each turning a corner, their joints at
/// seeded places along the sides, over a dark bed; `chamfer` is cut off
/// their top edge.
fn course(k: &mut Kit, c: V3, half: f32, y: P2, chamfer: f32, seed: u32, id: u32) {
    let (gap, bed) = (0.012f32, 0.014f32);
    lathe(&mut k.ink, c, 4, QUARTER, &[[sq(half - bed), y[0]], [sq(half - bed), y[1] - chamfer - 0.006]], true);
    let cut = |i: u32| sh::range(seed ^ 0x51ab, id * 8 + i % 4, 7, 0.3, 0.7);
    let corner = |i: u32| mul(dir(QUARTER + i as f32 * sh::PI * 0.5), sq(half));
    let shrink = 1.0 - chamfer / half;
    for i in 0..4u32 {
        let (p, next, prev) = (corner(i), corner(i + 1), corner(i + 3));
        // The joints either side of this corner, each a gap's half back
        // towards it.
        let t = cut(i) - gap * 0.25 / half;
        let jn = add(p, mul(sub(next, p), t));
        let t = 1.0 - cut(i + 3) - gap * 0.25 / half;
        let jp = add(p, mul(sub(prev, p), t));
        let plan = [p, jn, mul(jn, 0.4), mul(p, 0.4), mul(jp, 0.4), jp];
        let at = |h: f32, f: f32| -> Vec<V3> { plan.iter().enumerate().map(|(q, s)| if q == 0 || q == 1 || q == 5 { [c[0] + s[0] * f, h, c[2] + s[2] * f] } else { [c[0] + s[0], h, c[2] + s[2]] }).collect() };
        let (foot, shoulder, top) = (at(y[0], 1.0), at(y[1] - chamfer, 1.0), at(y[1], shrink));
        let tone = 1 + (sh::range(seed ^ 0x51ab, id * 8 + i, 1, 0.0, 2.0) as usize).min(1);
        loft(&mut k.stone[tone], &foot, &shoulder);
        // The chamfer and the top catch the light.
        loft(&mut k.stone[3], &shoulder, &top);
        face(&mut k.stone[3], &top, sub(mean(&top), UP));
    }
    for i in 0..4u32 {
        // The hand's marks either side of this side's joint.
        let nrm = dir(sh::PI * 0.5 * (i as f32 + 1.0));
        let f = Frame::upright(add(c, mul(nrm, half)), nrm);
        let (hw, high, joint) = (half - 0.03, y[1] - chamfer - 0.012, half * (1.0 - 2.0 * cut(i)));
        // Seen from outside the side runs from corner i + 1 (its left) to
        // corner i (its right); the joint lies `cut` of the way from
        // corner i.
        pen(k, &f, [-hw, joint - 0.03, y[0] + 0.02, high], 5, seed, id * 16 + i * 2);
        pen(k, &f, [joint + 0.03, hw, y[0] + 0.02, high], 5, seed, id * 16 + i * 2 + 1);
        edge(k, &f, [-hw, hw], y[1] - chamfer - 0.008, seed, id * 16 + i);
        if sh::range(seed ^ 0xc4a, id * 8 + i, 9, 0.0, 1.0) < 0.6 {
            let u = sh::range(seed ^ 0xc4a, id * 8 + i, 8, -hw * 0.8, hw * 0.8);
            crack(k, &f, [u, high], (y[1] - y[0]) * 0.7, seed, id * 8 + i);
        }
    }
}

/// A spear on `base`, `h` high: a stem, a collar and a four-sided head, an
/// arris to the front, a pale facet on its lit side front and back.
fn spear(k: &mut Kit, base: V3, h: f32) {
    let (s, wide) = (h / 0.2, (h / 0.2).powf(0.7));
    const PROF: [P2; 8] = [[0.009, 0.0], [0.009, 0.045], [0.019, 0.053], [0.019, 0.066], [0.009, 0.074], [0.009, 0.084], [0.031, 0.118], [0.0, 0.2]];
    let prof: Vec<P2> = PROF.iter().map(|p| [p[0] * wide, p[1] * s]).collect();
    lathe(&mut k.mid, base, 4, 0.0, &prof, false);
    let (r, ys, yt) = (0.031 * wide, 0.118 * s, 0.2 * s);
    for sgn in [1.0f32, -1.0] {
        // The facet between the arris that looks out and the one to its
        // left, from the head's shoulder to its tip.
        let (a, c, tip) = ([0.0, ys, sgn * r], [-sgn * r, ys, 0.0], [0.0, yt, 0.0]);
        let out = normalize([-sgn, 0.35, sgn]);
        let at = |p: V3| add(add(base, p), mul(out, LIFT));
        let p = add(a, mul(sub(c, a), 0.34));
        face(&mut k.glint, &[at(a), at(p), at(tip)], add(base, [0.0, ys, 0.0]));
    }
}

/// An upright bar at `at`, from the bottom rail to `top`: six-sided, a face
/// to the front, a knop under the arcade's rail's reach and one under the
/// heads, pale lines down its front and back.
fn upright(k: &mut Kit, at: V3, top: f32, seed: u32, id: u32) {
    let r = BAR;
    lathe(&mut k.mid, at, 6, 0.0, &[[r, R0], [r, top]], false);
    for y in [0.66, LANCET - 0.035] {
        if top > y + 0.06 {
            lathe(&mut k.lit, at, 6, 0.0, &[[r, y - 0.022], [r * 1.9, y - 0.012], [r * 1.9, y + 0.012], [r, y + 0.022]], false);
        }
    }
    for (j, n) in [Z, NZ].into_iter().enumerate() {
        let g = Frame::upright(add(at, mul(n, r * C30 + LIFT)), n);
        glints(k, &g, -0.002, [R1 + 0.04, top - 0.03], 0.006, seed, id * 2 + j as u32);
    }
}

/// A standard at `x`, from `foot` to its spear's tip: a square post on a
/// base block, a collar at each rail and where the arches spring, a cap and
/// a tall spear; `shoe` straps its foot to the wall's two faces.
fn standard(k: &mut Kit, x: f32, foot: f32, shoe: bool, seed: u32, id: u32) {
    let (c, s) = ([x, 0.0, 0.0], STD);
    lathe(&mut k.mid, c, 4, QUARTER, &[[sq(s), foot], [sq(s), HEIGHT + 0.05]], false);
    lathe(&mut k.dark, c, 4, QUARTER, &[[sq(0.052), foot], [sq(0.052), foot + 0.06], [sq(s), foot + 0.085]], false);
    for y in [R1, SPRING - 0.01, HEIGHT] {
        if y > foot + 0.12 {
            lathe(&mut k.lit, c, 4, QUARTER, &[[sq(s), y - 0.034], [sq(s + 0.012), y - 0.022], [sq(s + 0.012), y + 0.022], [sq(s), y + 0.034]], false);
        }
    }
    lathe(&mut k.lit, c, 4, QUARTER, &[[sq(s), HEIGHT + 0.05], [sq(s + 0.016), HEIGHT + 0.06], [sq(s + 0.016), HEIGHT + 0.08], [sq(0.016), HEIGHT + 0.1]], false);
    spear(k, [x, HEIGHT + 0.095, 0.0], SPEAR_TOP - HEIGHT - 0.095);
    let (sides, rings) = (steps(10, k.d).max(6), steps(3, k.d).max(2));
    for (j, n) in [Z, NZ].into_iter().enumerate() {
        let g = Frame::upright(add(c, mul(n, s + LIFT)), n);
        glints(k, &g, -s + 0.01, [foot + 0.12, HEIGHT - 0.05], 0.008, seed ^ 0x57d, id * 2 + j as u32);
        if shoe {
            // A strap down the wall's face, two round studs in it.
            let w = Frame::upright([x, 0.0, n[2] * WALL_Z], n);
            slab(&mut k.dark, &w, &rect([-0.05, 0.05], [0.05, WALL - 0.05]), [0.0, 0.012]);
            for v in [0.09, 0.17] {
                dome(&mut k.lit, &w.lift(0.012), [0.0, v], 0.014, 0.009, sides, rings);
            }
        }
    }
}

/// A bay of the railing between the standards at `x[0]` and `x[1]`: the
/// rails, the main arch and the two lesser ones under it, the foiled rings,
/// the bars with their heads and spears and the arcade at its foot.
fn bay(k: &mut Kit, x: P2, bars: u32, seed: u32, id: u32) {
    let (cx, hw) = ((x[0] + x[1]) * 0.5, (x[1] - x[0]) * 0.5);
    let clear = hw - STD;
    let f = Frame::upright([cx, 0.0, 0.0], Z);
    let n = steps(9, k.d);
    let line = |m: &mut MeshBuilder, pts: &[P2], w: f32, t: f32| strip(m, &f.all(pts), Z, w, [-t, t], false, true);
    // The rails, a pale bead along the bottom one and the top one.
    line(&mut k.mid, &[[-hw, R0], [hw, R0]], 0.03, 0.02);
    line(&mut k.lit, &[[-hw, R0 + 0.019], [hw, R0 + 0.019]], 0.008, 0.024);
    line(&mut k.mid, &[[-hw, R1], [hw, R1]], 0.022, 0.015);
    line(&mut k.mid, &[[-hw, HEIGHT], [hw, HEIGHT]], 0.036, 0.024);
    line(&mut k.lit, &[[-hw, HEIGHT + 0.022], [hw, HEIGHT + 0.022]], 0.008, 0.028);
    // The main arch from standard to standard, a pale bead along it.
    let main: Vec<P2> = dropped(2.0 * clear - 0.038, RISE, 0.1, n).iter().map(|p| [p[0], SPRING + p[1]]).collect();
    line(&mut k.mid, &main, 0.038, 0.016);
    line(&mut k.lit, &main, 0.01, 0.021);
    // The two lesser arches, each from a standard to the middle.
    let (subw, subc) = (clear - 0.034, (clear + 0.012) * 0.5);
    let sub_curve = dropped(subw, SUB_RISE, 0.12, n);
    for sgn in [-1.0f32, 1.0] {
        let pts: Vec<P2> = sub_curve.iter().map(|p| [sgn * subc + p[0], SPRING + p[1]]).collect();
        line(&mut k.mid, &pts, 0.022, 0.012);
    }
    let under = |u: f32| SPRING + rise_at(&sub_curve, u.abs() - subc);
    // The foiled ring between their heads, the stem under it, and the
    // rings in the spandrels.
    let (oc, or) = ([0.0, SPRING + RISE - 0.132], 0.098f32);
    line(&mut k.mid, &[[0.0, SPRING - 0.03], [0.0, oc[1] - or]], 0.022, 0.012);
    roundel(k, &f, oc, or, [0.024, 0.013], true);
    if clear > 0.4 {
        for sgn in [-1.0f32, 1.0] {
            roundel(k, &f, [sgn * (clear - 0.11), SPRING + 0.265], 0.068, [0.018, 0.011], true);
            roundel(k, &f, [sgn * clear * 0.47, SPRING + 0.159 * 2.0], 0.03, [0.012, 0.01], false); // 0.318 m, bit for bit: a measured rise, not 1/pi
        }
    }
    // The bars, a small spear over each on the top rail and a taller one
    // over the arch's point.
    let at: Vec<f32> = (1..=bars).map(|i| -hw + i as f32 * 2.0 * hw / (bars + 1) as f32).collect();
    for (i, &u) in at.iter().enumerate() {
        let middle = u.abs() < 0.03;
        upright(k, [cx + u, 0.0, 0.0], if middle { oc[1] - or } else { under(u) }, seed, id * 32 + i as u32);
        if !middle {
            spear(k, [cx + u, HEIGHT + 0.016, 0.0], 0.2);
        }
    }
    spear(k, [cx, HEIGHT + 0.016, 0.0], 0.31);
    // Between every two uprights a cusped head under the arches and a
    // cusped arch of the arcade over the bottom rail.
    let mut posts: Vec<f32> = vec![-clear - BAR];
    posts.extend(at.iter().copied());
    posts.push(clear + BAR);
    for w in posts.windows(2) {
        let (c, span) = ((w[0] + w[1]) * 0.5, w[1] - w[0] - 0.014);
        if span < 0.05 {
            continue;
        }
        arch(&mut k.mid, &f, [c, LANCET, LANCET], [span, 0.9, 0.012], [-0.008, 0.008], n, true);
        cusps(&mut k.mid, &f, [c, LANCET, 0.42], [span, 0.9, span * 0.2], [-0.006, 0.006], n, true);
        arch(&mut k.mid, &f, [c, R0 + 0.05, R0], [span, 0.85, 0.012], [-0.008, 0.008], n, true);
        cusps(&mut k.mid, &f, [c, R0 + 0.05, 0.42], [span, 0.85, span * 0.2], [-0.006, 0.006], n, true);
    }
}

/// The low wall from `x[0]` to `x[1]`: one course of long stones over a
/// dark bed, their joints at seeded places, their tops chamfered, with the
/// hand's marks on both faces.
fn wall(k: &mut Kit, x: P2, seed: u32) {
    let (z, shoulder, inset, gap) = (WALL_Z, WALL - 0.05, 0.035f32, 0.012f32);
    let bed = |y: f32| vec![[x[0], y, -z + 0.014], [x[1], y, -z + 0.014], [x[1], y, z - 0.014], [x[0], y, z - 0.014]];
    loft(&mut k.ink, &bed(0.0), &bed(shoulder - 0.01));
    face(&mut k.ink, &bed(shoulder - 0.01), [0.0; 3]);
    let (mut from, mut i) = (x[0], 0u32);
    while from < x[1] - 1e-3 && i < 96 {
        let mut to = from + sh::range(seed ^ 0x3a11, i, 1, 0.42, 0.8);
        if x[1] - to < 0.3 {
            to = x[1];
        }
        let (a, c) = (from + gap * 0.5, to - gap * 0.5);
        let lp = |y: f32, zz: f32| vec![[a, y, -zz], [c, y, -zz], [c, y, zz], [a, y, zz]];
        let tone = 1 + (i as usize + sh::range(seed ^ 0x3a11, i, 2, 0.0, 2.0) as usize) % 2;
        loft(&mut k.stone[tone], &lp(0.0, z), &lp(shoulder, z));
        // The chamfer and the top catch the light.
        loft(&mut k.stone[3], &lp(shoulder, z), &lp(WALL, z - inset));
        face(&mut k.stone[3], &lp(WALL, z - inset), [(a + c) * 0.5, 0.0, 0.0]);
        let half = (c - a) * 0.5;
        for (j, n) in [Z, NZ].into_iter().enumerate() {
            let (g, id) = (Frame::upright([(a + c) * 0.5, 0.0, n[2] * z], n), i * 2 + j as u32);
            pen(k, &g, [-half + 0.02, half - 0.02, 0.02, shoulder - 0.02], 6, seed ^ 0x3a11, id);
            edge(k, &g, [-half + 0.01, half - 0.01], shoulder - 0.008, seed ^ 0x3a11, id);
            if sh::range(seed ^ 0x3a11, id, 5, 0.0, 1.0) < 0.5 {
                let u = sh::range(seed ^ 0x3a11, id, 6, -half * 0.7, half * 0.7);
                crack(k, &g, [u, shoulder - 0.004], shoulder * 0.8, seed ^ 0x3a11, id);
            }
            if sh::range(seed ^ 0x3a11, id, 7, 0.0, 1.0) < 0.7 {
                lichen(k, &g, [-half + 0.02, half - 0.02, 0.015, shoulder * 0.7], seed ^ 0x3a11, id);
            }
        }
        from = to;
        i += 1;
    }
}

/// One face of a pier's shaft on frame `g` (the sunk floor of the face,
/// between the corner posts): two rails, a pointed arch on its jambs with
/// solid spandrels, a ring with a glowing quatrefoil in its head and a dark
/// cusped lancet under it.
fn panel(k: &mut Kit, g: &Frame, n: u32, seed: u32, id: u32) {
    let hw = SHAFT - 0.06;
    // The rails run a little way into the corner posts.
    slab(&mut k.stone[1], g, &rect([-hw - 0.01, hw + 0.01], [Y_SHAFT, 0.78]), [0.0, SINK]);
    slab(&mut k.stone[1], g, &rect([-hw - 0.01, hw + 0.01], [1.72, Y_SHAFT_TOP]), [0.0, SINK]);
    // The arch on its jambs, a little proud of the face.
    let (w, kk, bw, spring) = (0.34f32, 0.85f32, 0.04f32, 1.4f32);
    arch(&mut k.stone[2], g, [0.0, spring, 0.78], [w, kk, bw], [0.0, SINK + 0.006], n, false);
    // The spandrels over it, each seen whole from its upper corner.
    let [wo, ko] = within(w, kk, -bw * 0.5);
    let (outer, _) = pointed(wo, ko, n);
    for sgn in [-1.0f32, 1.0] {
        let mut poly: Vec<P2> = vec![[-sgn * (hw + 0.01), 1.72], [-sgn * (hw + 0.01), spring]];
        poly.extend(outer[..=n as usize].iter().map(|p| [sgn * p[0], spring + p[1]]));
        poly.push([0.0, 1.72]);
        slab(&mut k.stone[1], g, &poly, [0.0, SINK - 0.006]);
    }
    // The ring in the arch's head: a dark blue ground, four glowing lobes
    // (the two towards the light the paler) round a white heart, and the
    // quatrefoil's stone over them.
    let (c, r) = ([0.0, 1.5f32], 0.085f32);
    let turn = steps(20, k.d).max(8);
    let circle: Vec<P2> = arc(c, r, 0.0, sh::TAU, turn).into_iter().take(turn as usize).collect();
    strip(&mut k.stone[3], &g.all(&circle), g.n, 0.022, [0.0, SINK - 0.006], true, false);
    let mut disc = vec![c];
    disc.extend(circle.iter().copied());
    disc.push(circle[0]);
    patch(&mut k.ground, g, &disc, 0.004);
    let lobe = steps(10, k.d).max(6);
    for q in 0..4u32 {
        let a = q as f32 * sh::PI * 0.5;
        let lc = [c[0] + 0.04 * a.cos(), c[1] + 0.04 * a.sin()];
        let mut fan = vec![lc];
        fan.extend(arc(lc, 0.03, 0.0, sh::TAU, lobe));
        patch(if q == 1 || q == 2 { &mut k.glass } else { &mut k.deep }, g, &fan, 0.008);
    }
    let heart: Vec<P2> = (0..8u32)
        .map(|q| {
            let (a, l) = (q as f32 * sh::PI * 0.25, if q % 2 == 0 { 0.024 } else { 0.01 });
            [c[0] + a.cos() * l, c[1] + a.sin() * l]
        })
        .collect();
    let mut fan = vec![c];
    fan.extend(heart.iter().copied());
    fan.push(heart[0]);
    patch(&mut k.heart, g, &fan, 0.011);
    strip(&mut k.stone[3], &g.all(&quatrefoil(c, r - 0.008, steps(6, k.d))), g.n, 0.009, [0.0, SINK - 0.01], true, false);
    // The lancet under it: a deep shade, its own arch and a cusped one in
    // it.
    let (w2, k2, s2) = (0.16f32, 1.2f32, 1.22f32);
    arch(&mut k.stone[2], g, [0.0, s2, 0.78], [w2, k2, 0.024], [0.0, 0.02], n, false);
    let [wf, kf] = within(w2, k2, 0.012);
    let (curve, _) = pointed(wf, kf, n);
    let mut field: Vec<P2> = vec![[0.0, 0.78], [wf * 0.5, 0.78]];
    field.extend(curve.iter().rev().map(|p| [p[0], s2 + p[1]]));
    field.push([-wf * 0.5, 0.78]);
    patch(&mut k.slate, g, &field, 0.004);
    let [w3, k3] = within(w2, k2, 0.03);
    arch(&mut k.stone[3], g, [0.0, s2 - 0.02, 0.78], [w3, k3, 0.008], [0.004, 0.013], n, false);
    cusps(&mut k.stone[3], g, [0.0, s2 - 0.02, 0.36], [w3, k3, 0.03], [0.004, 0.013], n, false);
    // The hand's marks on the rails and the spandrels.
    let out = g.lift(SINK);
    pen(k, &out, [-hw, hw, Y_SHAFT + 0.008, 0.772], 3, seed, id * 4);
    pen(k, &out, [-hw, hw, 1.728, Y_SHAFT_TOP - 0.008], 3, seed, id * 4 + 1);
    edge(k, &out, [-hw, hw], Y_SHAFT_TOP - 0.012, seed, 400 + id);
    let low = g.lift(SINK - 0.006);
    pen(k, &low, [-hw, -0.07, 1.6, 1.71], 2, seed, id * 4 + 2);
    pen(k, &low, [0.07, hw, 1.6, 1.71], 2, seed, id * 4 + 3);
}

/// A stone pier round x = `cx`: the plinth, the step, the shaft with its
/// corner posts and panels, the cornice with a spike on every corner and
/// the spire with its four lights.
fn pier(k: &mut Kit, cx: f32, seed: u32, id: u32) {
    let c = [cx, 0.0, 0.0];
    let n = steps(10, k.d);
    course(k, c, PLINTH, [0.0, 0.27], 0.014, seed, id * 4);
    course(k, c, PLINTH, [0.27, Y_PLINTH], 0.04, seed, id * 4 + 1);
    // The step, the sunk core of the shaft and its four corner posts.
    lathe(&mut k.stone[2], c, 4, QUARTER, &[[sq(0.31), Y_PLINTH - 0.02], [sq(0.31), 0.655]], false);
    lathe(&mut k.stone[3], c, 4, QUARTER, &[[sq(0.31), 0.655], [sq(0.27), Y_SHAFT], [sq(SHAFT - SINK), Y_SHAFT + TILT]], false);
    lathe(&mut k.stone[0], c, 4, QUARTER, &[[sq(SHAFT - SINK), Y_SHAFT], [sq(SHAFT - SINK), Y_SHAFT_TOP]], false);
    let h = 0.03f32;
    let post = [[sq(h), Y_SHAFT], [sq(h), 1.34], [sq(h + 0.01), 1.355], [sq(h + 0.01), 1.375], [sq(h), 1.39], [sq(h), 1.405], [sq(h + 0.016), 1.425], [sq(h + 0.016), 1.455], [sq(h), 1.47], [sq(h), Y_SHAFT_TOP]];
    for i in 0..4u32 {
        let a = QUARTER + i as f32 * sh::PI * 0.5;
        lathe(&mut k.stone[2], add(c, mul(dir(a), sq(SHAFT - h))), 4, QUARTER, &post, false);
        // An iron spike on a small pedestal on this corner of the cornice.
        let p = add(c, mul(dir(a), sq(CORNICE - 0.065)));
        lathe(&mut k.stone[2], p, 4, QUARTER, &[[sq(0.036), Y_CORNICE - 0.01], [sq(0.036), Y_CORNICE + 0.1]], true);
        spear(k, [p[0], Y_CORNICE + 0.1, p[2]], 0.29);
    }
    for i in 0..4u32 {
        panel(k, &Frame::side(c, i, SHAFT - SINK), n, seed, id * 4 + i);
        let f = Frame::side(c, i, 0.31);
        pen(k, &f, [-0.28, 0.28, Y_PLINTH + 0.01, 0.645], 4, seed, 300 + id * 4 + i);
        edge(k, &f, [-0.29, 0.29], 0.645, seed, 300 + id * 4 + i);
        for q in 0..2u32 {
            lichen(k, &Frame::side(c, i, PLINTH), [-PLINTH + 0.04, PLINTH - 0.04, 0.02, 0.24], seed, 200 + id * 8 + i * 2 + q);
        }
    }
    // The cornice and its weathering up to the spire's foot.
    lathe(&mut k.stone[1], c, 4, QUARTER, &[[sq(SHAFT), Y_SHAFT_TOP], [sq(SHAFT + 0.02), Y_SHAFT_TOP + 0.02], [sq(CORNICE), 1.87]], false);
    lathe(&mut k.stone[2], c, 4, QUARTER, &[[sq(CORNICE), 1.87], [sq(CORNICE), Y_CORNICE]], false);
    lathe(&mut k.stone[3], c, 4, QUARTER, &[[sq(CORNICE), Y_CORNICE], [sq(CORNICE - 0.03), Y_CORNICE + 0.03], [sq(0.21), 2.03]], false);
    // The spire's foot and the spire, a knop and a point on it.
    lathe(&mut k.stone[2], c, 4, QUARTER, &[[sq(0.21), 2.03], [sq(0.21), Y_SPIRE - 0.03]], false);
    lathe(&mut k.stone[3], c, 4, QUARTER, &[[sq(0.21), Y_SPIRE - 0.03], [sq(SPIRE), Y_SPIRE]], false);
    lathe(&mut k.stone[1], c, 4, QUARTER, &[[sq(SPIRE), Y_SPIRE], [sq(0.03), 2.56]], false);
    lathe(&mut k.stone[3], c, 4, QUARTER, &[[sq(0.03), 2.56], [sq(0.048), 2.575], [sq(0.048), 2.595], [sq(0.02), 2.607], [0.0, PIER_TOP]], false);
    let light = n.min(6);
    for i in 0..4u32 {
        // Frost hanging from the cornice, a pale line under its arris.
        let f = Frame::side(c, i, CORNICE);
        let from = sh::range(seed ^ 0xf057, id * 4 + i, 3, -CORNICE + 0.02, -0.05);
        frost(k, &f, [from, from + sh::range(seed ^ 0xf057, id * 4 + i, 4, 0.2, 0.36)], Y_CORNICE, seed, id * 4 + i);
        edge(k, &f, [-CORNICE + 0.02, CORNICE - 0.02], Y_CORNICE - 0.01, seed, 500 + id * 4 + i);
        pen(k, &f, [-CORNICE + 0.02, CORNICE - 0.02, 1.875, Y_CORNICE - 0.02], 3, seed, 500 + id * 4 + i);
        // The light on this face of the spire: a gabled box standing out
        // of it, a pale pane in its head over a deeper one.
        let g = Frame::side(c, i, SPIRE + 0.012);
        let (w, spring, sill) = (0.08f32, Y_SPIRE + 0.13, Y_SPIRE + 0.03);
        slab(&mut k.stone[2], &g, &[[0.0, sill - 0.02], [0.062, sill - 0.02], [0.062, spring + 0.03], [0.0, spring + 0.15], [-0.062, spring + 0.03], [-0.062, sill - 0.02]], [-0.14, 0.0]);
        let (curve, _) = pointed(w, 1.0, light);
        let mut head: Vec<P2> = vec![[0.0, spring]];
        head.extend(curve.iter().rev().map(|p| [p[0], spring + p[1]]));
        patch(&mut k.glass, &g, &head, 0.003);
        patch(&mut k.deep, &g, &rect([-w * 0.5, w * 0.5], [sill, spring]), 0.003);
        arch(&mut k.stone[3], &g, [0.0, spring, sill], [w + 0.014, 0.94, 0.014], [0.0, 0.012], light, false);
        strip(&mut k.stone[3], &g.all(&[[-0.062, spring + 0.03], [0.0, spring + 0.15], [0.062, spring + 0.03]]), g.n, 0.016, [-0.02, 0.016], false, false);
        // A pale line up this hip of the spire.
        let a = QUARTER + i as f32 * sh::PI * 0.5;
        let (lo, hi) = (add(c, add(mul(dir(a), sq(SPIRE)), [0.0, Y_SPIRE, 0.0])), add(c, add(mul(dir(a), sq(0.03)), [0.0, 2.56, 0.0])));
        let hip = Frame { o: add(lo, mul(dir(a), LIFT)), u: dir(a + sh::PI * 0.5), v: normalize(sub(hi, lo)), n: dir(a) };
        stroke(&mut k.rub, &hip, [0.0, 0.03], [0.0, 0.2], 0.008);
        stroke(&mut k.rub, &hip, [0.0, 0.25], [0.0, 0.42], 0.007);
    }
}

/// The plain picket fence the asset was before column 174: pointed pickets
/// on two rails between posts.
fn plain(v: &Values, s: u32) -> Output {
    let (l, h, g) = (v.f("length"), v.f("height"), v.f("gap"));
    let pw = 0.08;
    let mut m = Mesh::default();
    let picket = b::extrude(&[[-pw * 0.5, 0.0], [pw * 0.5, 0.0], [pw * 0.5, h - pw * 0.6], [0.0, h], [-pw * 0.5, h - pw * 0.6]], 0.02);
    let n = (l / (pw + g)).floor() as u32;
    for i in 0..n {
        let x = (i as f32 + 0.5) * (pw + g) - l * 0.5;
        let mut p = picket.clone();
        geo::transform(&mut p, [1.0; 3], [x, sh::range(s, i, 1, 0.03, 0.05), 0.04]);
        geo::merge(&mut m, &p);
    }
    for y in [h * 0.25, h * 0.7] {
        geo::merge(&mut m, &b::cbox([l, 0.08, 0.03], [0.0, y, 0.015]));
    }
    let posts = (l / 2.0).ceil() as u32;
    for i in 0..=posts {
        let x = (i as f32 / posts as f32 - 0.5) * l;
        geo::merge(&mut m, &b::post(x, -0.04, 0.09, h * 0.9));
    }
    Output::Parts(vec![Part::new(m, v.color("color"))])
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain(&Values::defaults(&PLAIN), seed);
    }
    let d = v.density().clamp(0.25, 1.0);
    let s = (v.f("height") / HEIGHT).clamp(0.3, 3.0);
    let half = (v.f("length") / s).max(1.8) * 0.5;
    let bars = (v.f("bars").round() as u32).clamp(1, 12);
    let (base_rgb, light) = (v.color("color"), v.color("light"));
    // The end standards stand against the piers' shafts.
    let reach = half - SHAFT - STD;
    let bays = ((2.0 * reach / BAY).round() as u32).clamp(1, 32);
    let mut k = Kit { d, ..Kit::default() };
    for (i, x) in [-half, half].into_iter().enumerate() {
        pier(&mut k, x, seed ^ (i as u32 + 1).wrapping_mul(0x9e37_79b9), i as u32);
    }
    wall(&mut k, [-half + PLINTH - 0.01, half - PLINTH + 0.01], seed);
    let step = 2.0 * reach / bays as f32;
    for j in 0..=bays {
        let (x, end) = (-reach + step * j as f32, j == 0 || j == bays);
        standard(&mut k, x, if end { Y_SHAFT } else { WALL }, !end, seed, j);
        if j < bays {
            bay(&mut k, [x, x + step], bars, seed, j);
        }
    }
    let [ink, s0, s1, s2, s3, dark, mid, lit, slate, glint, rub, lichen, glass, deep, heart, ground] = k.parts().map(|m| {
        let mut m = done(m);
        geo::transform(&mut m, [s; 3], [0.0; 3]);
        m
    });
    let glow = |rgb: V3, power: f32, sd: u32| presets::GLOW_BULB_WHITE.variant(0).extras(0).set_colour(0, rgb).number(0, power / 8.0).seed(seed ^ sd);
    let mut parts = vec![
        Part::new(ink, INK).material("stone"),
        Part::surfaced(s0, wash(tint(STONE, STONES[0]), 0.25, seed ^ 0x1)),
        Part::surfaced(s1, wash(tint(STONE, STONES[1]), 0.25, seed ^ 0x2)),
        Part::surfaced(s2, wash(tint(STONE, STONES[2]), 0.25, seed ^ 0x3)),
        Part::surfaced(s3, wash(tint(STONE, STONES[3]), 0.25, seed ^ 0x4)),
        Part::surfaced(dark, wash(tint(base_rgb, TONES[0]), 1.0, seed ^ 0x5)),
        Part::surfaced(mid, wash(tint(base_rgb, TONES[1]), 1.0, seed ^ 0x6)),
        Part::surfaced(lit, wash(tint(base_rgb, TONES[2]), 1.0, seed ^ 0x7)),
        Part::surfaced(slate, wash(SLATE, 1.0, seed ^ 0x8)),
        Part::new(glint, tint(base_rgb, GLINT)).material("stone"),
        Part::new(rub, tint(STONE, RUBBED)).material("stone"),
        Part::new(lichen, LICHEN).material("stone"),
        Part::surfaced(glass, glow(light, 0.8, 0x9)),
        Part::surfaced(deep, glow([light[0] * 0.5, light[1] * 0.62, light[2] * 0.8], 0.5, 0xa)),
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

    fn made(set: &[(&str, f32)], seed: u32, density: f32) -> Vec<Part> {
        let reg = crate::registry();
        let Some(a) = reg.get("architecture-fences") else { panic!("the asset is not in this build") };
        let specs = evani_procedural::Registry::specs(a);
        let mut v = Values::defaults(&specs).with_density(density);
        for (name, x) in set {
            v.set(name, evani_procedural::Value::F32(*x));
        }
        match a.generate(&v, u64::from(seed), evani_procedural::REALISM) {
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

    /// The fence stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more, it stands on the
    /// ground between its two piers, every part is sound and the painted
    /// parts carry their materials.
    #[test]
    fn the_fence_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("architecture-fences: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 20_000 && th < 90_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(high.len(), PARTS, "a part is empty");
        assert_eq!(high.iter().filter(|p| p.surface.is_some()).count(), 11, "the painted parts");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= 0.0), "under the ground");
            assert!(p.mesh.vertices.iter().all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-2), "a normal is not a unit");
        }
        let (lo, hi) = bounds(&high);
        assert!((hi[1] - PIER_TOP).abs() < 1e-3 && lo[1].abs() < 1e-4, "{} to {} high", lo[1], hi[1]);
        // A pier on either end, the run's middle on the origin.
        let end = LENGTH * 0.5 + PLINTH;
        assert!((hi[0] - end).abs() < 0.01 && (lo[0] + end).abs() < 0.01, "the run spans {} to {}", lo[0], hi[0]);
        assert!((hi[2] - PLINTH).abs() < 0.01 && (lo[2] + PLINTH).abs() < 0.01, "the run is {} to {} deep", lo[2], hi[2]);
    }

    /// The same seed makes the same fence; another seed moves the hand's
    /// marks and the stones' joints, never the iron or the glass.
    #[test]
    fn the_seed_moves_the_hands_marks_only() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        // Parts 5 to 8 are the iron and the lancets' shade, 12 to 15 the
        // glass.
        for i in [5usize, 6, 7, 8, 12, 13, 14, 15] {
            assert_eq!(a[i].mesh, other[i].mesh, "part {i} moved with the seed");
        }
        assert_ne!(a[0].mesh, other[0].mesh, "the pen strokes did not move");
        assert_ne!(a[9].mesh, other[9].mesh, "the iron's pale lines did not move");
        assert_ne!(a[11].mesh, other[11].mesh, "the lichen did not move");
        let ((la, ha), (lo, ho)) = (bounds(&a), bounds(&other));
        for c in 0..3 {
            assert!((la[c] - lo[c]).abs() < 2.0 * LIFT && (ha[c] - ho[c]).abs() < 2.0 * LIFT, "the bounds moved with the seed");
        }
    }

    /// The height sizes the whole fence, the length sets how many bays
    /// stand between the piers, the bars fill each bay, and `photoreal` 1
    /// gives the plain picket fence back.
    #[test]
    fn the_run_is_laid_out_as_asked() {
        let plain_run = made(&[], 1, 1.0);
        let tall = made(&[("height", 2.0)], 1, 1.0);
        let (lo, hi) = bounds(&tall);
        assert!((hi[1] - PIER_TOP * 2.0 / HEIGHT).abs() < 3e-3 && lo[1].abs() < 1e-4, "{} high", hi[1]);
        // Two more bays in a run 2.4 m longer: part 6 is the iron's body.
        let long = made(&[("length", LENGTH + 2.0 * BAY)], 1, 1.0);
        let (lo, hi) = bounds(&long);
        let end = LENGTH * 0.5 + BAY + PLINTH;
        assert!((hi[0] - end).abs() < 0.01 && (lo[0] + end).abs() < 0.01, "the long run spans {} to {}", lo[0], hi[0]);
        let (iron, more) = (count(&plain_run[6..7]), count(&long[6..7]));
        assert!(more > iron * 14 / 10 && more < iron * 16 / 10, "four bays' iron is {iron} triangles, six bays' {more}");
        let dense = made(&[("bars", 7.0)], 1, 1.0);
        assert!(count(&dense[6..7]) > iron, "seven bars a bay draw no more iron than five");
        // `photoreal` 1: the pickets, 6 m long and a metre high, one flat
        // part.
        let p = made(&[("photoreal", 1.0)], 1, 1.0);
        assert_eq!(p.len(), 1, "the plain fence's parts");
        assert!(p[0].surface.is_none() && count(&p) > 200);
        let (lo, hi) = bounds(&p);
        assert!(hi[1] > 1.0 && hi[1] < 1.07 && lo[0] < -2.9 && lo[0] > -3.1 && hi[0] > 2.9 && hi[0] < 3.1, "the plain fence spans {lo:?} to {hi:?}");
    }

    /// The glass glows: its parts are the glow material and lie in the two
    /// piers (the quatrefoils in the shafts, the lights in the spires); the
    /// tiers stack in order.
    #[test]
    fn the_glass_glows_in_the_piers() {
        let parts = made(&[], 1, 1.0);
        for i in [12usize, 13, 14] {
            assert!(parts[i].surface.is_some(), "part {i} of the glass is not painted");
        }
        for i in [12usize, 13, 14, 15] {
            for v in &parts[i].mesh.vertices {
                let off = v[0].abs() - LENGTH * 0.5;
                assert!(off.abs() < SHAFT + 0.01 && v[2].abs() < SHAFT + 0.01, "glass at {v:?} is outside the piers");
                assert!(v[1] > 1.4 && v[1] < Y_SPIRE + 0.25, "glass at height {}", v[1]);
            }
        }
        const _: () = assert!(WALL < R0 && R0 < R1 && R1 < LANCET && LANCET < SPRING && SPRING + RISE < HEIGHT && HEIGHT < SPEAR_TOP);
        const _: () = assert!(Y_PLINTH < Y_SHAFT && Y_SHAFT < Y_SHAFT_TOP && Y_SHAFT_TOP < Y_CORNICE && Y_CORNICE < Y_SPIRE && Y_SPIRE < PIER_TOP);
        const _: () = assert!(PLINTH > CORNICE && CORNICE > SHAFT && SHAFT > SPIRE && WALL_Z < PLINTH);
    }

    /// The shapes the tracery is drawn from: a pointed arch comes to its
    /// point on its middle line, a depressed one rises to its rise there
    /// from feet on the springing line, a quatrefoil has four cusps nearer
    /// its middle than its lobes, and a raised plate is closed.
    #[test]
    fn arches_point_and_foils_cusp() {
        let (pts, rise) = pointed(1.0, 1.0, 12);
        assert!((rise - 0.866).abs() < 1e-3, "an equilateral arch rises {rise}");
        assert!(pts[12][0].abs() < 1e-5 && (pts[12][1] - rise).abs() < 1e-5, "its point is at {:?}", pts[12]);
        let [w2, k2] = within(1.0, 1.0, 0.1);
        assert!((w2 - 0.8).abs() < 1e-6 && (k2 * w2 - 0.9).abs() < 1e-6, "the inner arch is {w2} wide, radius {}", k2 * w2);
        let d = dropped(1.2, 0.33, 0.1, 9);
        assert_eq!(d.len(), 19);
        assert!((d[0][0] + 0.6).abs() < 1e-6 && d[0][1].abs() < 1e-6 && (d[18][0] - 0.6).abs() < 1e-5 && d[18][1].abs() < 1e-6, "its feet are at {:?} and {:?}", d[0], d[18]);
        assert!(d[9][0].abs() < 1e-6 && (d[9][1] - 0.33).abs() < 1e-6, "its point is at {:?}", d[9]);
        for w in d[..10].windows(2) {
            assert!(w[1][0] > w[0][0] && w[1][1] > w[0][1], "its left half does not climb: {:?} to {:?}", w[0], w[1]);
        }
        // It bulges over its chords.
        assert!(d[4][1] > 0.33 * (d[4][0] + 0.6) / 0.6, "it sags at {:?}", d[4]);
        assert!((rise_at(&d, 0.0) - 0.33).abs() < 1e-5 && rise_at(&d, 0.7) == 0.0 && rise_at(&d, -0.3) > 0.16);
        let foil = quatrefoil([0.0, 0.0], 1.0, 16);
        assert_eq!(foil.len(), 64);
        let far = |p: &P2| (p[0] * p[0] + p[1] * p[1]).sqrt();
        let (near, wide) = (foil.iter().map(far).fold(f32::MAX, f32::min), foil.iter().map(far).fold(0.0, f32::max));
        assert!(near > 0.2 && near < 0.4 && wide > 0.9 && wide <= 1.0, "cusps at {near}, lobes to {wide}");
        // A plate on the front plane: four walls and a face, all looking
        // out of it.
        let mut m = MeshBuilder::new();
        slab(&mut m, &Frame::upright([0.0; 3], Z), &rect([-1.0, 1.0], [0.0, 2.0]), [0.0, 0.5]);
        let m = m.finish();
        assert_eq!(m.indices.len() / 3, 10);
        for v in &m.vertices {
            let out = [v[0], v[1] - 1.0, v[2] - 0.25];
            assert!(out[0] * v[3] + out[1] * v[4] + out[2] * v[5] > 0.0, "a wall of the plate looks in at {v:?}");
        }
        // The four sides of a square, in order: front, right end, back,
        // left end.
        for (i, n) in [Z, X, NZ, NX].into_iter().enumerate() {
            let f = Frame::side([1.0, 0.0, 2.0], i as u32, 0.5);
            assert_eq!(f.n, n);
            assert_eq!(f.o, [1.0 + n[0] * 0.5, 0.0, 2.0 + n[2] * 0.5]);
        }
    }
}
