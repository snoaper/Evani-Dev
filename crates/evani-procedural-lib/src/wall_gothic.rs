//! Walls, Gothic Hand-Drawn (architecture-walls; Evani.commons column 175):
//! a run of Gothic wall between two corner buttresses, as its reference
//! draws one. The wall lies along x, its front to +z, its middle on the
//! origin.
//!
//! The run: a base course of big chamfered stones over a dark bed; in each
//! bay a sill of long stones under a tall pointed window of blind tracery
//! (three orders of moulding round a recess, a central mullion between two
//! sub-arches, each over two cusped lancets with a foiled ring in its head,
//! and a great foiled ring in the main head with a sliver of glowing blue
//! glass in it), a slim shaft with a capital either side of it; between two
//! bays a pair of round shafts on a pedestal rising to capitals under a
//! string course; over the string course a frieze of small cusped arches
//! with a square quatrefoil panel over every pair of shafts; and a coping
//! of chunky saddled blocks, stepping up into a raised block over every
//! pair. The wall face is coursed ashlar.
//!
//! The corner buttresses: a plinth of two big courses, a lower stage with a
//! blind lancet niche, a sloped set-off, an upper stage with a gabled
//! tabernacle and a quatrefoil panel, a cornice, and a pinnacle on top: a
//! block with a gablet on each face, a short pyramid, a knop and a
//! fleur-de-lis finial.
//!
//! The style is in the shapes and the tones: every form is faceted, so the
//! engine's ink outline finds its edges; the stone is laid in four near
//! tones of one cold grey (recesses, the faces, the mouldings, the lit tops
//! and chamfers), with the hand's marks as real, thin geometry: dark joints
//! between the ashlar's courses and stones, pale broken lines under their
//! arrises and down the shafts' lit sides, dark pen strokes, cracks, pale
//! scratches and clusters of pale lichen at the stones' feet. The glass
//! glows a pale ice blue. In a game without the recipe stage the painted
//! parts draw flat in their tones.
//!
//! Written fresh for Evani.Dev. The tracery is set out with compasses, as a
//! mason's tracing floor does: every arch is two arcs struck from its
//! springing line; two sub-arches stand under the main arch, and the ring
//! in its head is the one circle that touches all three (and so on, one
//! level down, in each sub-arch's head); foils are small circles inside a
//! larger one meeting in cusps. Each buttress ends as a pinnacle does. The
//! lathe, bar, stroke and arch helpers are this library's Gothic fences'
//! (column 174) and bollards' (column 166), copied so each module stands
//! alone.
//!
//! `photoreal` 1 gives the plain brick wall (the asset before this column)
//! at its own defaults instead.

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, ParamSpec as P, Part, Values, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the run from the outer face of one corner buttress to the
/// other's (m), the height to the top of the coping (m), the wall's own
/// thickness (m) and the bays of tracery between the buttresses.
pub const LENGTH: f32 = 8.0;
pub const HEIGHT: f32 = 4.4;
pub const THICKNESS: f32 = 0.6;
pub const BAYS: f32 = 3.0;
/// The stone's colour (linear) and the glass's light.
pub const COLOR: V3 = [0.105, 0.108, 0.118];
pub const LIGHT: V3 = [0.42, 0.7, 0.98];
/// A corner buttress's width along the run (m).
pub const BW: f32 = 0.72;

pub const PARAMS: [P; 7] = [
    P::num("length", LENGTH, 3.0, 24.0).unit("m").describe("From the outer face of one corner buttress to the other's (m)"),
    P::num("height", HEIGHT, 1.5, 9.0).unit("m").describe("To the top of the coping (m); the buttresses' pinnacles rise above it"),
    P::num("thickness", THICKNESS, 0.3, 1.2).unit("m").describe("The wall's own thickness (m); the buttresses and shafts stand out in front of it"),
    P::num("bays", BAYS, 1.0, 8.0).step(1.0).describe("Bays of blind tracery between the two corner buttresses"),
    P::color("color", COLOR).describe("Stone colour"),
    P::color("light", LIGHT).describe("The light of the glass in the windows' heads"),
    P::num("photoreal", 0.0, 0.0, 1.0).step(1.0).describe("1: the plain brick wall (its own defaults) instead of the Gothic drawing"),
];

/// The plain brick wall's own params (the asset before column 175).
const PLAIN: [P; 4] = [P::num("length", 4.0, 1.0, 12.0), P::num("height", 2.4, 0.5, 6.0), P::num("thickness", 0.22, 0.1, 0.6), P::color("color", [0.45, 0.19, 0.12])];

/// The deep shade inside the recesses, the ink of joints, pen strokes and
/// cracks, and the pale lichen.
const SLATE: V3 = [0.018, 0.021, 0.029];
const INK: V3 = [0.008, 0.009, 0.014];
const LICHEN: V3 = [0.44, 0.48, 0.58];
/// The stone's four tones over its colour (recesses, faces, mouldings, lit
/// tops) and the pale rubbed strokes over it.
const STONES: [f32; 4] = [0.5, 0.92, 1.12, 1.9];
const RUBBED: f32 = 4.5;
/// How far a pen stroke or a painted patch stands off its face (m).
const LIFT: f32 = 0.003;
/// The heights (m) at the default height: the base course's top edge and
/// its chamfer's top (where the wall face begins), the sills' top, where
/// the windows spring, the string course's foot and top, the coping's foot
/// (its top is `HEIGHT`) and the raised blocks' top.
const Y_BASE: f32 = 0.62;
const Y_PLINTH: f32 = 0.7;
const Y_SILL: f32 = 0.9;
const Y_SPRING: f32 = 2.2;
const Y_STRING: f32 = 3.58;
const Y_BAND: f32 = 3.71;
const Y_COPE: f32 = 4.08;
const Y_CAP: f32 = 4.56;
/// Where the frieze's small arches spring.
const Y_ARCADE: f32 = 3.84;
/// The widest window that keeps its point under the string course.
const WMAX: f32 = (Y_STRING - 0.08 - Y_SPRING) / 0.866;
/// How deep a window's recess is (m).
const RECESS: f32 = 0.16;
/// A pair of shafts: its pedestal's half width, each shaft's offset and
/// radius; a window's jamb shaft: its radius and its offset out of the
/// window's outer moulding.
const PED: f32 = 0.22;
const SHAFT_X: f32 = 0.095;
const SHAFT_R: f32 = 0.07;
const JAMB_R: f32 = 0.042;
const JAMB_X: f32 = 0.095;
/// A buttress (m): its plinth's top, its lower stage's foot, its set-off's
/// foot and top, its upper stage's top, its cornice's top and the
/// pinnacle's foot; how far its plinth, lower and upper stages stand out of
/// the wall face.
const B_PLINTH: f32 = 1.0;
const B_LOW: f32 = 1.08;
const B_SET: f32 = 2.3;
const B_UP: f32 = 2.58;
const B_TOP: f32 = 4.38;
const B_CORNICE: f32 = 4.46;
const B_PIN: f32 = 4.52;
const P_PLINTH: f32 = 0.5;
const P_LOW: f32 = 0.42;
const P_UP: f32 = 0.26;
/// The pinnacles' height over their foot; with it, the finials' tips at
/// the default height.
const PIN: f32 = 0.8;
pub const TOP: f32 = B_PIN + PIN;
/// The lit side of a round shaft: the heading (from +x towards +z) the
/// studio's key light comes from.
const LIT: f32 = 1.32;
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

/// The meshes the wall is laid into, by tone.
#[derive(Default)]
struct Kit {
    /// Dark ink: the beds under the stones, joints, pen strokes and cracks.
    ink: MeshBuilder,
    /// The stone in its four tones: recesses, faces, mouldings, lit tops.
    stone: [MeshBuilder; 4],
    /// The deep shade inside the windows' heads, the niches and the frieze.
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
    /// The wall's front and back faces (z).
    zf: f32,
    zb: f32,
}

/// How many meshes the wall is laid into.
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

/// A pointed oval `w` wide and `h` high round `c`, its points up and down
/// (a closed loop).
fn vesica(c: P2, w: f32, h: f32, n: u32) -> Vec<P2> {
    let (hw, hh) = (w * 0.5, h * 0.5);
    let r = (hh * hh + hw * hw) / (2.0 * hw).max(1e-5);
    let a = (hh / r).clamp(-1.0, 1.0).asin();
    // The left side is struck from a centre right of the middle, and so on.
    let left = arc([c[0] + r - hw, c[1]], r, sh::PI - a, sh::PI + a, n);
    let right = arc([c[0] - r + hw, c[1]], r, -a, a, n);
    let mut out: Vec<P2> = left.into_iter().take(n as usize).collect();
    out.extend(right.into_iter().take(n as usize));
    out
}

/// How far either side of its middle a pointed arch `w` wide (its arcs'
/// radius `k`·`w`) reaches at `dy` over its springing; less than 0 over
/// its point.
fn arch_half(w: f32, k: f32, dy: f32) -> f32 {
    if dy <= 0.0 {
        return w * 0.5;
    }
    let r = (k * w).max(w * 0.501);
    let h2 = r * r - dy * dy;
    if h2 <= 0.0 { -1.0 } else { h2.sqrt() - (r - w * 0.5) }
}

/// The level loop of the box `x` by `z` at height `y`.
fn rloop(x: P2, z: P2, y: f32) -> Vec<V3> {
    vec![[x[0], y, z[0]], [x[1], y, z[0]], [x[1], y, z[1]], [x[0], y, z[1]]]
}

/// A box: its four sides and its top.
fn cuboid(m: &mut MeshBuilder, x: P2, y: P2, z: P2) {
    let (lo, hi) = (rloop(x, z, y[0]), rloop(x, z, y[1]));
    loft(m, &lo, &hi);
    face(m, &hi, sub(mean(&hi), UP));
}

/// A stone: its sides in tone `tone` up to `ch` under its top, then a
/// chamfer `ch` in all round and its top, both in the lit tone.
fn chamfered(k: &mut Kit, tone: usize, x: P2, y: P2, z: P2, ch: f32) {
    let (lo, mid) = (rloop(x, z, y[0]), rloop(x, z, y[1] - ch));
    let top = rloop([x[0] + ch, x[1] - ch], [z[0] + ch, z[1] - ch], y[1]);
    loft(&mut k.stone[tone.min(3)], &lo, &mid);
    loft(&mut k.stone[3], &mid, &top);
    face(&mut k.stone[3], &top, sub(mean(&top), UP));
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
/// `shaft[1]` over `c`, then its capital `cap` (lit).
// Every argument is this one shaft's own; a params struct would only rename them.
#[allow(clippy::too_many_arguments)]
fn column(k: &mut Kit, c: V3, sides: u32, foot: &[P2], shaft: [f32; 3], cap: &[P2], seed: u32, id: u32) {
    let phase = LIT - sh::PI / sides as f32;
    lathe(&mut k.stone[3], c, sides, phase, foot, false);
    let [r, a, b] = shaft;
    lathe(&mut k.stone[2], c, sides, phase, &[[r, a], [r, b]], false);
    lathe(&mut k.stone[3], c, sides, phase, cap, true);
    shine(k, c, r, sides, [a + 0.04, b - 0.04], seed, id);
}

/// One blind tracery window centred at x = `cx`, its outer moulding `w`
/// wide: three orders round a recess `RECESS` deep, two sub-arches on a
/// central mullion, each over two cusped lancets with a trefoiled ring in
/// its head, and the great quatrefoiled ring in the main head round a
/// sliver of glowing glass; the blind lights coursed.
fn window(k: &mut Kit, cx: f32, w: f32, seed: u32, id: u32) {
    let n = steps(14, k.d);
    let small = steps(8, k.d);
    let f = Frame::upright([0.0, 0.0, k.zf], Z);
    let t = f.lift(-RECESS);
    // The recess's back: the blind lights' stone, the head's deep shade.
    let (curve, _) = pointed(w, 1.0, n);
    let mut hole: Vec<P2> = vec![[cx - w * 0.5, Y_SILL - 0.01], [cx + w * 0.5, Y_SILL - 0.01]];
    hole.extend(curve.iter().rev().map(|p| [cx + p[0], Y_SPRING + p[1]]));
    patch(&mut k.stone[1], &t, &hole, 0.0);
    // The three orders: a broad outer moulding that seals the recess's
    // sides, a plainer one set back, a thin lit bead inside.
    arch(&mut k.stone[2], &f, [cx, Y_SPRING, Y_SILL], [w, 1.0, 0.1], [-RECESS - 0.002, 0.035], n, false);
    let [wb, kb] = within(w, 1.0, 0.1);
    arch(&mut k.stone[1], &f, [cx, Y_SPRING, Y_SILL], [wb, kb, 0.08], [-RECESS, 0.0], n, false);
    let [wt, kt] = within(w, 1.0, 0.18);
    arch(&mut k.stone[3], &f, [cx, Y_SPRING, Y_SILL], [wt, kt, 0.06], [-RECESS, -0.07], n, false);
    let (inner, _) = pointed(wt, kt, n);
    let head: Vec<P2> = inner.iter().map(|p| [cx + p[0], Y_SPRING + p[1]]).collect();
    patch(&mut k.slate, &t, &head, 0.002);
    // The ring in the main head touches the main arch and both sub-arches.
    let (rr, off) = (kt * wt, kt * wt - wt * 0.5);
    let rho = (rr * rr - off * off) / (2.0 * rr + wt);
    let hc = ((wt * 0.5 + rho).powi(2) - wt * wt * 0.25).max(0.0).sqrt();
    let d = [0.0f32, 0.07f32];
    strip(&mut k.stone[2], &t.all(&[[cx, Y_SILL], [cx, Y_SPRING + 0.03]]), t.n, 0.055, d, false, false);
    for s in [-1.0f32, 1.0] {
        let sc = cx + s * wt * 0.25;
        let ws = wt * 0.5;
        strip(&mut k.stone[2], &t.all(&[[sc, Y_SILL], [sc, Y_SPRING + 0.02]]), t.n, 0.04, [0.0, 0.06], false, false);
        arch(&mut k.stone[2], &t, [sc, Y_SPRING, Y_SPRING], [ws, 1.0, 0.045], d, n, false);
        // Its two lancet heads, cusped.
        for s2 in [-1.0f32, 1.0] {
            let lc = sc + s2 * ws * 0.25;
            arch(&mut k.stone[3], &t, [lc, Y_SPRING, Y_SPRING], [ws * 0.5, 1.0, 0.03], [0.0, 0.055], small, false);
            cusps(&mut k.stone[3], &t, [lc, Y_SPRING, 0.45], [ws * 0.5 - 0.03, 1.0, 0.032], [0.0, 0.05], small, false);
        }
        // The ring in its head, a trefoil in it.
        let (c, r) = ([sc, Y_SPRING + ws * 5f32.sqrt() * 0.25], ws * 0.25 - 0.004);
        ring_bar(&mut k.stone[2], &t, c, r, 0.034, [0.0, 0.065], k.d);
        strip(&mut k.stone[3], &t.all(&foil(c, r - 0.018, 3, sh::PI * 0.5, small)), t.n, 0.018, [0.0, 0.06], true, false);
    }
    // The great ring and its quatrefoil, round the glass.
    let c = [cx, Y_SPRING + hc];
    ring_bar(&mut k.stone[2], &t, c, rho, 0.046, d, k.d);
    strip(&mut k.stone[3], &t.all(&foil(c, rho - 0.026, 4, 0.0, small)), t.n, 0.026, [0.0, 0.065], true, false);
    let glass_n = steps(8, k.d);
    let mut ground = vec![c];
    let rim = vesica(c, rho * 0.36, rho * 1.5, glass_n);
    ground.extend(rim.iter().copied());
    ground.push(rim[0]);
    patch(&mut k.ground, &t, &ground, 0.003);
    let mut pane = vec![c];
    let rim = vesica(c, rho * 0.24, rho * 1.38, glass_n);
    pane.extend(rim.iter().copied());
    pane.push(rim[0]);
    patch(&mut k.glass, &t, &pane, 0.006);
    stroke(&mut k.heart, &t.lift(0.009), [cx, c[1] - rho * 0.48], [cx, c[1] + rho * 0.52], rho * 0.06);
    // The blind lights, coursed.
    let lights = [[cx - wt * 0.5 + 0.035, cx - wt * 0.25 - 0.022], [cx - wt * 0.25 + 0.022, cx - 0.03], [cx + 0.03, cx + wt * 0.25 - 0.022], [cx + wt * 0.25 + 0.022, cx + wt * 0.5 - 0.035]];
    for (i, u) in lights.iter().enumerate() {
        ashlar(k, &t, [u[0], u[1], Y_SILL, Y_SPRING - 0.03], 0.3, seed, 500 + id * 8 + i as u32, &|_| false);
    }
    // A slim shaft with a capital either side, on the sill.
    for s in [-1.0f32, 1.0] {
        let c = [cx + s * (w * 0.5 + JAMB_X), Y_SILL, k.zf + 0.05];
        let top = Y_SPRING - Y_SILL;
        column(k, c, 8, &[[0.066, 0.0], [0.066, 0.05], [0.052, 0.068], [0.058, 0.088], [JAMB_R, 0.11]], [JAMB_R, 0.11, top - 0.16], &[[JAMB_R, top - 0.16], [0.054, top - 0.15], [0.054, top - 0.13], [0.046, top - 0.12], [0.075, top - 0.03], [0.075, top]], seed, 40 + id * 2 + (s > 0.0) as u32);
    }
}

/// A ring of radius `r` round `c` on frame `f` as a bar `bw` wide from
/// `d[0]` to `d[1]` off the frame.
fn ring_bar(m: &mut MeshBuilder, f: &Frame, c: P2, r: f32, bw: f32, d: P2, density: f32) {
    let turn = steps(22, density).max(8);
    let circle: Vec<P2> = arc(c, r, 0.0, sh::TAU, turn).into_iter().take(turn as usize).collect();
    strip(m, &f.all(&circle), f.n, bw, d, true, false);
}

/// The wall's front face from `xa` to `xb` in `bays` bays, each round a
/// window `w` wide (its jambs and spandrels), the windows themselves and
/// the face's ashlar.
fn front(k: &mut Kit, xa: f32, xb: f32, bays: u32, w: f32, seed: u32) {
    let n = steps(14, k.d);
    let f = Frame::upright([0.0, 0.0, k.zf], Z);
    let p = (xb - xa) / bays as f32;
    let (curve, _) = pointed(w, 1.0, n);
    let nn = n as usize;
    let mut mids = Vec::new();
    for b in 0..bays {
        let (e0, e1) = (xa + p * b as f32, xa + p * (b + 1) as f32);
        let cb = (e0 + e1) * 0.5;
        mids.push(cb);
        let s = &mut k.stone[1];
        patch(s, &f, &rect([e0, cb - w * 0.5], [Y_SILL, Y_SPRING]), 0.0);
        patch(s, &f, &rect([cb + w * 0.5, e1], [Y_SILL, Y_SPRING]), 0.0);
        // Each spandrel, seen whole from its upper outer corner.
        let mut left: Vec<P2> = vec![[e0, Y_STRING], [e0, Y_SPRING]];
        left.extend(curve[..=nn].iter().map(|q| [cb + q[0], Y_SPRING + q[1]]));
        left.push([cb, Y_STRING]);
        patch(s, &f, &left, 0.0);
        let mut right: Vec<P2> = vec![[e1, Y_STRING], [cb, Y_STRING]];
        right.extend(curve[nn..].iter().map(|q| [cb + q[0], Y_SPRING + q[1]]));
        right.push([e1, Y_SPRING]);
        patch(s, &f, &right, 0.0);
        window(k, cb, w, seed, b);
    }
    let clip = |q: P2| mids.iter().any(|&cb| q[1] > Y_SILL - 0.02 && (q[0] - cb).abs() < arch_half(w, 1.0, q[1] - Y_SPRING) + 0.075);
    ashlar(k, &f, [xa + 0.01, xb - 0.01, Y_SILL, Y_STRING], 0.34, seed, 1, &clip);
}

/// The base course from `x[0]` to `x[1]`, through the wall: long stones
/// chamfered on top, each over a dark bed, with the hand's marks and
/// lichen at their feet.
fn base(k: &mut Kit, x: P2, seed: u32) {
    let (z0, z1) = (k.zb - 0.08, k.zf + 0.1);
    let (inset, gap) = (0.08f32, 0.014f32);
    cuboid(&mut k.ink, x, [0.0, Y_BASE - 0.01], [z0 + 0.014, z1 - 0.014]);
    let (mut from, mut i) = (x[0], 0u32);
    while from < x[1] - 1e-3 && i < 96 {
        let mut to = from + sh::range(seed ^ 0x3a11, i, 1, 0.6, 1.0);
        if x[1] - to < 0.35 {
            to = x[1];
        }
        let (a, c) = (from + gap * 0.5, to - gap * 0.5);
        let tone = 1 + (i as usize + sh::range(seed ^ 0x3a11, i, 2, 0.0, 2.0) as usize) % 2;
        let (lo, mid) = (rloop([a, c], [z0, z1], 0.0), rloop([a, c], [z0, z1], Y_BASE));
        let top = rloop([a + 0.01, c - 0.01], [z0 + inset, z1 - inset], Y_PLINTH);
        loft(&mut k.stone[tone], &lo, &mid);
        loft(&mut k.stone[3], &mid, &top);
        face(&mut k.stone[3], &top, sub(mean(&top), UP));
        let half = (c - a) * 0.5;
        for (j, nrm) in [Z, NZ].into_iter().enumerate() {
            let zz = if j == 0 { z1 } else { z0 };
            let (g, id) = (Frame::upright([(a + c) * 0.5, 0.0, zz], nrm), i * 2 + j as u32);
            pen(k, &g, [-half + 0.03, half - 0.03, 0.03, Y_BASE - 0.03], 6, seed ^ 0x3a11, id);
            edge(k, &g, [-half + 0.02, half - 0.02], Y_BASE - 0.012, seed ^ 0x3a11, id);
            if sh::range(seed ^ 0x3a11, id, 5, 0.0, 1.0) < 0.5 {
                let u = sh::range(seed ^ 0x3a11, id, 6, -half * 0.7, half * 0.7);
                crack(k, &g, [u, Y_BASE - 0.006], Y_BASE * 0.75, [-half + 0.02, half - 0.02], seed ^ 0x3a11, id);
            }
            if j == 0 && sh::range(seed ^ 0x3a11, id, 7, 0.0, 1.0) < 0.75 {
                lichen(k, &g, [-half + 0.03, half - 0.03, 0.02, Y_BASE * 0.6], seed ^ 0x3a11, id);
            }
        }
        from = to;
        i += 1;
    }
}

/// The sills of a bay from `x[0]` to `x[1]`: two or three long stones
/// under the window, their tops running back into its recess.
fn sills(k: &mut Kit, x: P2, seed: u32, id: u32) {
    let (z0, z1) = (k.zf - RECESS - 0.05, k.zf + 0.07);
    let count = if x[1] - x[0] > 1.4 { 3 } else { 2 };
    let mut from = x[0];
    for i in 0..count {
        let to = if i + 1 == count { x[1] } else { from + (x[1] - from) / (count - i) as f32 * sh::range(seed ^ 0x5111, id * 4 + i, 1, 0.8, 1.2) };
        let (a, c) = (from + 0.006, to - 0.006);
        chamfered(k, 2, [a, c], [Y_PLINTH - 0.01, Y_SILL], [z0, z1], 0.03);
        let g = Frame::upright([(a + c) * 0.5, 0.0, z1], Z);
        let half = (c - a) * 0.5;
        pen(k, &g, [-half + 0.03, half - 0.03, Y_PLINTH + 0.02, Y_SILL - 0.05], 3, seed ^ 0x5111, id * 4 + i);
        edge(k, &g, [-half + 0.02, half - 0.02], Y_SILL - 0.04, seed ^ 0x5111, id * 4 + i);
        from = to;
    }
    // The dark joint between the sill stones and the wall's bed.
    let g = Frame::upright([0.0, 0.0, z1], Z).lift(LIFT);
    joint(k, &g, [x[0], Y_PLINTH], [x[1], Y_PLINTH], 0.014);
}

/// A pair of round shafts between two bays at x = `x`: their pedestal,
/// moulded feet, shafts, capitals and abacus under the string course; the
/// square quatrefoil panel in the frieze over them; the raised block in
/// the coping over that.
fn pair(k: &mut Kit, x: f32, seed: u32, id: u32) {
    let (zf, zb) = (k.zf, k.zb);
    chamfered(k, 2, [x - PED, x + PED], [Y_PLINTH - 0.01, 1.1], [zf - 0.05, zf + 0.25], 0.05);
    let g = Frame::upright([x, 0.0, zf + 0.25], Z);
    pen(k, &g, [-PED + 0.03, PED - 0.03, Y_PLINTH + 0.03, 1.02], 4, seed, 700 + id);
    edge(k, &g, [-PED + 0.02, PED - 0.02], 1.035, seed, 700 + id);
    let top = Y_STRING - 0.08 - 1.1;
    for (i, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let c = [x + s * SHAFT_X, 1.1 - 0.05, zf + 0.11];
        let h = top + 0.05;
        column(k, c, 10, &[[0.1, 0.0], [0.1, 0.05], [0.084, 0.07], [0.094, 0.1], [SHAFT_R, 0.13]], [SHAFT_R, 0.13, h - 0.13], &[[SHAFT_R, h - 0.13], [0.086, h - 0.12], [0.086, h - 0.1], [0.076, h - 0.09], [0.122, h]], seed, 80 + id * 2 + i as u32);
    }
    // The abacus over both capitals.
    cuboid(&mut k.stone[3], [x - 0.26, x + 0.26], [Y_STRING - 0.08, Y_STRING], [zf - 0.02, zf + 0.25]);
    // The frieze's panel: a raised square, a dark disc, a ring and a
    // quatrefoil.
    cuboid(&mut k.stone[2], [x - 0.24, x + 0.24], [Y_BAND - 0.03, Y_COPE], [zf - 0.05, zf + 0.07]);
    let g = Frame::upright([x, 0.0, zf + 0.07], Z);
    let c = [0.0, (Y_BAND + Y_COPE) * 0.5];
    let turn = steps(22, k.d).max(8);
    let mut disc = vec![c];
    disc.extend(arc(c, 0.13, 0.0, sh::TAU, turn));
    patch(&mut k.slate, &g, &disc, 0.003);
    ring_bar(&mut k.stone[3], &g, c, 0.13, 0.026, [0.0, 0.026], k.d);
    strip(&mut k.stone[3], &g.all(&foil(c, 0.112, 4, QUARTER, steps(6, k.d))), g.n, 0.016, [0.0, 0.022], true, false);
    pen(k, &g, [-0.22, -0.12, Y_BAND, Y_COPE - 0.03], 2, seed, 720 + id);
    pen(k, &g, [0.12, 0.22, Y_BAND, Y_COPE - 0.03], 2, seed, 740 + id);
    // The raised block in the coping.
    chamfered(k, 2, [x - 0.3, x + 0.3], [Y_COPE - 0.01, Y_CAP], [zb - 0.07, zf + 0.09], 0.07);
    let g = Frame::upright([x, 0.0, zf + 0.09], Z);
    pen(k, &g, [-0.27, 0.27, Y_COPE + 0.03, Y_CAP - 0.1], 4, seed, 760 + id);
    edge(k, &g, [-0.27, 0.27], Y_CAP - 0.085, seed, 760 + id);
}

/// The string course from `x[0]` to `x[1]`: a lit sloping top over a
/// square front and a dark soffit.
fn string_course(k: &mut Kit, x: P2, seed: u32) {
    let zf = k.zf;
    let prof: [P2; 4] = [[zf - 0.03, Y_STRING], [zf + 0.06, Y_STRING], [zf + 0.06, Y_STRING + 0.06], [zf - 0.05, Y_BAND]];
    let at = |xx: f32, p: P2| -> V3 { [xx, p[1], p[0]] };
    let inside = [(x[0] + x[1]) * 0.5, Y_STRING + 0.04, zf - 0.01];
    for (i, tone) in [0usize, 2, 3].into_iter().enumerate() {
        face(&mut k.stone[tone], &[at(x[0], prof[i]), at(x[1], prof[i]), at(x[1], prof[i + 1]), at(x[0], prof[i + 1])], inside);
    }
    for xx in x {
        face(&mut k.stone[2], &prof.iter().map(|p| at(xx, *p)).collect::<Vec<V3>>(), [x[0] + x[1] - xx, Y_STRING + 0.04, zf]);
    }
    let g = Frame::upright([0.0, 0.0, zf + 0.06], Z);
    let mut u = x[0];
    let mut q = 0u32;
    while u < x[1] - 0.1 && q < 64 {
        let end = (u + 1.2).min(x[1] - 0.02);
        edge(k, &g, [u + 0.02, end], Y_STRING + 0.045, seed, 900 + q);
        u = end;
        q += 1;
    }
}

/// The frieze from `xa` to `xb` in `bays` bays: a band set back under the
/// coping with a row of small cusped arches, each round a dark field.
fn frieze(k: &mut Kit, xa: f32, xb: f32, bays: u32) {
    let f = Frame::upright([0.0, 0.0, k.zf - 0.04], Z);
    patch(&mut k.stone[1], &f, &rect([xa, xb], [Y_BAND - 0.03, Y_COPE + 0.005]), 0.0);
    let p = (xb - xa) / bays as f32;
    let n = steps(8, k.d);
    for b in 0..bays {
        let from = xa + p * b as f32 + if b == 0 { 0.03 } else { 0.25 };
        let to = xa + p * (b + 1) as f32 - if b + 1 == bays { 0.03 } else { 0.25 };
        let m = ((to - from) / 0.29).round().max(1.0) as u32;
        let q = (to - from) / m as f32;
        for i in 0..m {
            let c = from + q * (i as f32 + 0.5);
            let w = q - 0.05;
            let [wf, kf] = within(w, 0.8, 0.012);
            let (curve, _) = pointed(wf, kf, n);
            let mut field = vec![[c, Y_BAND], [c + wf * 0.5, Y_BAND]];
            field.extend(curve.iter().rev().map(|p| [c + p[0], Y_ARCADE + p[1]]));
            field.push([c - wf * 0.5, Y_BAND]);
            patch(&mut k.slate, &f, &field, 0.004);
            arch(&mut k.stone[2], &f, [c, Y_ARCADE, Y_BAND], [w, 0.8, 0.03], [0.0, 0.04], n, false);
            cusps(&mut k.stone[3], &f, [c, Y_ARCADE, 0.4], [w - 0.03, 0.8, 0.03], [0.0, 0.035], n, false);
        }
    }
}

/// The coping from `x[0]` to `x[1]`: chunky stones over a dark bed,
/// overhanging both faces, their tops saddled.
fn coping(k: &mut Kit, x: P2, seed: u32) {
    let (z0, z1) = (k.zb - 0.05, k.zf + 0.05);
    let (gap, shoulder) = (0.014f32, HEIGHT - 0.14);
    cuboid(&mut k.ink, x, [Y_COPE, shoulder - 0.01], [z0 + 0.014, z1 - 0.014]);
    let (mut from, mut i) = (x[0], 0u32);
    while from < x[1] - 1e-3 && i < 96 {
        let mut to = from + sh::range(seed ^ 0xc0e, i, 1, 0.55, 0.85);
        if x[1] - to < 0.3 {
            to = x[1];
        }
        let (a, c) = (from + gap * 0.5, to - gap * 0.5);
        let (lo, mid) = (rloop([a, c], [z0, z1], Y_COPE), rloop([a, c], [z0, z1], shoulder));
        let top = rloop([a + 0.03, c - 0.03], [z0 + 0.09, z1 - 0.09], HEIGHT);
        loft(&mut k.stone[2], &lo, &mid);
        loft(&mut k.stone[3], &mid, &top);
        face(&mut k.stone[3], &top, sub(mean(&top), UP));
        face(&mut k.stone[0], &lo, add(mean(&lo), UP));
        let half = (c - a) * 0.5;
        for (j, nrm) in [Z, NZ].into_iter().enumerate() {
            let zz = if j == 0 { z1 } else { z0 };
            let (g, id) = (Frame::upright([(a + c) * 0.5, 0.0, zz], nrm), i * 2 + j as u32);
            pen(k, &g, [-half + 0.03, half - 0.03, Y_COPE + 0.03, shoulder - 0.03], 4, seed ^ 0xc0e, id);
            edge(k, &g, [-half + 0.02, half - 0.02], shoulder - 0.012, seed ^ 0xc0e, id);
            if sh::range(seed ^ 0xc0e, id, 5, 0.0, 1.0) < 0.35 {
                let u = sh::range(seed ^ 0xc0e, id, 6, -half * 0.7, half * 0.7);
                crack(k, &g, [u, shoulder - 0.006], 0.14, [-half + 0.02, half - 0.02], seed ^ 0xc0e, id);
            }
        }
        from = to;
        i += 1;
    }
}

/// The wall's back face from `x[0]` to `x[1]`, coursed.
fn back(k: &mut Kit, x: P2, seed: u32) {
    let f = Frame::upright([0.0, 0.0, k.zb], NZ);
    patch(&mut k.stone[1], &f, &rect([-x[1], -x[0]], [Y_PLINTH - 0.01, Y_COPE + 0.005]), 0.0);
    ashlar(k, &f, [-x[1] + 0.01, -x[0] - 0.01, Y_PLINTH, Y_COPE], 0.34, seed, 2, &|_| false);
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

/// A pinnacle on `c`: a block with a gablet on each face, a short pyramid,
/// a knop and a fleur-de-lis finial.
fn pinnacle(k: &mut Kit, c: V3) {
    let half = 0.19f32;
    lathe(&mut k.stone[2], c, 4, QUARTER, &[[sq(half), 0.0], [sq(half), 0.12]], false);
    for i in 0..4u32 {
        let g = Frame::side(c, i, half);
        slab(&mut k.stone[2], &g, &[[-0.15, 0.0], [0.15, 0.0], [0.15, 0.1], [0.0, 0.28], [-0.15, 0.1]], [-0.16, 0.025]);
        strip(&mut k.stone[3], &g.all(&[[-0.17, 0.09], [0.0, 0.3], [0.17, 0.09]]), g.n, 0.03, [-0.02, 0.04], false, false);
        // A pale line up this hip of the pyramid.
        let a = QUARTER + i as f32 * sh::PI * 0.5;
        let (lo, hi) = (add(c, add(mul(dir(a), sq(0.17)), [0.0, 0.12, 0.0])), add(c, add(mul(dir(a), sq(0.028)), [0.0, 0.4, 0.0])));
        let hip = Frame { o: add(lo, mul(dir(a), LIFT)), u: dir(a + sh::PI * 0.5), v: normalize(sub(hi, lo)), n: dir(a) };
        stroke(&mut k.rub, &hip, [0.0, 0.03], [0.0, 0.2], 0.008);
    }
    lathe(&mut k.stone[1], c, 4, QUARTER, &[[sq(0.17), 0.12], [sq(0.028), 0.4]], false);
    lathe(&mut k.stone[3], c, 8, 0.0, &[[0.028, 0.4], [0.056, 0.42], [0.056, 0.45], [0.032, 0.47]], false);
    // The fleur-de-lis: a tall middle leaf, a collar, and a leaf curling
    // out and down to each side.
    lathe(&mut k.stone[3], c, 4, 0.0, &[[0.032, 0.47], [0.062, 0.58], [0.0, PIN]], false);
    lathe(&mut k.stone[2], c, 8, 0.0, &[[0.05, 0.47], [0.05, 0.5]], true);
    for q in 0..4u32 {
        let a = q as f32 * sh::PI * 0.5;
        let (r, nrm) = (dir(a), dir(a + sh::PI * 0.5));
        let path: Vec<V3> = [[0.02f32, 0.49], [0.075, 0.55], [0.13, 0.57], [0.165, 0.545], [0.162, 0.49], [0.135, 0.46]].iter().map(|p| add(c, add(mul(r, p[0]), [0.0, p[1], 0.0]))).collect();
        bar(&mut k.stone[3], &path, nrm, &|t| 0.065 * (1.0 - t) + 0.014, [-0.014, 0.014], false, true);
    }
}

/// A corner buttress over `x` (the run's end on the `out` side: -1 the
/// left, 1 the right): plinth, lower stage and niche, set-off, upper stage,
/// tabernacle and panel, cornice and pinnacle, coursed.
fn buttress(k: &mut Kit, x: P2, out: f32, seed: u32, id: u32) {
    let (zb, zf) = (k.zb, k.zf);
    let n = steps(12, k.d);
    let xm = (x[0] + x[1]) * 0.5;
    let (zl, zu) = (zf + P_LOW, zf + P_UP);
    // The plinth: two big courses over a dark bed, a chamfer up to the
    // lower stage.
    let (px, pz) = ([x[0] - 0.06, x[1] + 0.06], [zb - 0.06, zf + P_PLINTH]);
    cuboid(&mut k.ink, [px[0] + 0.014, px[1] - 0.014], [0.0, B_PLINTH - 0.02], [pz[0] + 0.014, pz[1] - 0.014]);
    cuboid(&mut k.stone[2], px, [0.0, 0.49], pz);
    let (lo, mid) = (rloop(px, pz, 0.505), rloop(px, pz, B_PLINTH));
    let top = rloop(x, [zb, zl], B_LOW);
    loft(&mut k.stone[1], &lo, &mid);
    loft(&mut k.stone[3], &mid, &top);
    // The lower stage, the set-off, the upper stage.
    cuboid(&mut k.stone[1], x, [B_LOW - 0.02, B_SET], [zb, zl]);
    let (lo, hi) = (rloop(x, [zb, zl], B_SET), rloop(x, [zb, zu], B_UP));
    let inside = mul(add(mean(&lo), mean(&hi)), 0.5);
    face(&mut k.stone[3], &[lo[2], lo[3], hi[3], hi[2]], inside);
    for e in [[0usize, 3], [1, 2], [0, 1]] {
        face(&mut k.stone[1], &[lo[e[0]], lo[e[1]], hi[e[1]], hi[e[0]]], inside);
    }
    cuboid(&mut k.stone[1], x, [B_UP - 0.01, B_TOP], [zb, zu]);
    // The cornice and its weathering up to the pinnacle's foot.
    let (cx, cz) = ([x[0] - 0.05, x[1] + 0.05], [zb - 0.05, zu + 0.05]);
    let zc = (zb + zu) * 0.5;
    loft(&mut k.stone[0], &rloop(x, [zb, zu], B_TOP - 0.04), &rloop(cx, cz, B_TOP));
    loft(&mut k.stone[2], &rloop(cx, cz, B_TOP), &rloop(cx, cz, B_CORNICE));
    loft(&mut k.stone[3], &rloop(cx, cz, B_CORNICE), &rloop([xm - 0.19, xm + 0.19], [zc - 0.19, zc + 0.19], B_PIN));
    pinnacle(k, [xm, B_PIN, zc]);
    // The lower niche.
    let g = Frame::upright([xm, 0.0, zl], Z);
    niche(k, &g, [0.3, 1.15], 1.92, 1.34, n);
    // The upper stage's tabernacle: a gabled slab, its coping and finial,
    // a blind lancet in it on a shelf.
    let g2 = Frame::upright([xm, 0.0, zu], Z);
    slab(&mut k.stone[2], &g2, &[[-0.25, 2.64], [0.25, 2.64], [0.25, 3.46], [0.0, 3.82], [-0.25, 3.46]], [0.0, 0.1]);
    strip(&mut k.stone[3], &g2.all(&[[-0.29, 3.43], [0.0, 3.86], [0.29, 3.43]]), g2.n, 0.05, [0.0, 0.13], false, false);
    lathe(&mut k.stone[3], add(g2.at([0.0, 3.84]), mul(Z, 0.065)), 4, QUARTER, &[[sq(0.03), 0.0], [sq(0.042), 0.04], [0.0, 0.15]], false);
    let g3 = g2.lift(0.1);
    niche(k, &g3, [0.26, 1.25], 3.18, 2.74, n);
    // The quatrefoil panel under the cornice.
    slab(&mut k.stone[2], &g2, &rect([-0.22, 0.22], [4.0, 4.32]), [0.0, 0.04]);
    let g4 = g2.lift(0.04);
    let c = [0.0, 4.16];
    let turn = steps(22, k.d).max(8);
    let mut disc = vec![c];
    disc.extend(arc(c, 0.12, 0.0, sh::TAU, turn));
    patch(&mut k.slate, &g4, &disc, 0.003);
    ring_bar(&mut k.stone[3], &g4, c, 0.12, 0.025, [0.0, 0.025], k.d);
    strip(&mut k.stone[3], &g4.all(&foil(c, 0.104, 4, QUARTER, steps(6, k.d))), g4.n, 0.015, [0.0, 0.022], true, false);
    // The ashlar: the fronts round their carving, the run's end and the
    // sides that face the bays.
    let hw = BW * 0.5 - 0.01;
    let gp = Frame::upright([xm, 0.0, pz[1]], Z);
    ashlar(k, &gp, [-hw - 0.05, hw + 0.05, 0.0, B_PLINTH], 0.5, seed, 10 + id * 8, &|_| false);
    let rise = 0.3 * 1.15f32 * 0.9;
    ashlar(k, &g, [-hw, hw, B_LOW, B_SET], 0.34, seed, 11 + id * 8, &|q: P2| q[0].abs() < 0.24 && q[1] > 1.24 && q[1] < 1.92 + rise + 0.08);
    ashlar(k, &g2, [-hw, hw, B_UP, B_TOP - 0.04], 0.34, seed, 12 + id * 8, &|q: P2| (q[0].abs() < 0.32 && q[1] < 3.92) || (q[0].abs() < 0.25 && q[1] > 3.96));
    let (end_x, end_n, in_x, in_n) = if out < 0.0 { (x[0], NX, x[1], X) } else { (x[1], X, x[0], NX) };
    // u along a side runs with z on the left end and against it on the right.
    let span = |n: V3, z: P2| -> P2 { if n[0] < 0.0 { [z[0], z[1]] } else { [-z[1], -z[0]] } };
    for (h, zz, y, idx) in [(end_x, [zb, zl], [B_LOW, B_SET], 13u32), (end_x, [zb, zu], [B_UP, B_TOP - 0.04], 14)] {
        let s = span(end_n, zz);
        ashlar(k, &Frame::upright([h, 0.0, 0.0], end_n), [s[0] + 0.01, s[1] - 0.01, y[0], y[1]], 0.34, seed, idx + id * 8, &|_| false);
    }
    let s = span(end_n, pz);
    let ex = if out < 0.0 { px[0] } else { px[1] };
    ashlar(k, &Frame::upright([ex, 0.0, 0.0], end_n), [s[0] + 0.01, s[1] - 0.01, 0.0, B_PLINTH], 0.5, seed, 15 + id * 8, &|_| false);
    let s = span(in_n, [zf + 0.02, zl]);
    ashlar(k, &Frame::upright([in_x, 0.0, 0.0], in_n), [s[0], s[1], B_LOW, B_SET], 0.34, seed, 16 + id * 8, &|_| false);
    for q in 0..3u32 {
        lichen(k, &gp, [-hw, hw, 0.03, 0.42], seed, 300 + id * 8 + q);
    }
}

/// The plain brick wall the asset was before column 175: running-bond
/// bricks laid course by course over a mortar core, each nudged by the
/// seed.
fn plain(v: &Values, s: u32) -> Output {
    let (l, h, t) = (v.f("length"), v.f("height"), v.f("thickness"));
    let core = sh::block([l - 0.02, h - 0.01, t - 0.02], [0.0; 3]);
    let (bl, bh) = (0.215, 0.065);
    let (rows, cols) = ((h / (bh + 0.01)).floor() as u32, (l / (bl + 0.01)).ceil() as u32 + 1);
    let mut bricks = Mesh::default();
    for j in 0..rows {
        let off = if j % 2 == 0 { 0.0 } else { (bl + 0.01) * 0.5 };
        for i in 0..cols {
            let x0 = -l * 0.5 + i as f32 * (bl + 0.01) - off;
            let (a, c) = (x0.max(-l * 0.5), (x0 + bl).min(l * 0.5));
            if c - a < 0.02 {
                continue;
            }
            let k = j * 131 + i;
            let depth = t + sh::range(s, k, 1, -0.006, 0.004);
            geo::merge(&mut bricks, &sh::block([c - a, bh, depth], [(a + c) * 0.5, j as f32 * (bh + 0.01), sh::range(s, k, 2, -0.002, 0.002)]));
        }
    }
    Output::Parts(vec![Part::new(bricks, v.color("color")), Part::new(core, [0.55, 0.53, 0.5])])
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain(&Values::defaults(&PLAIN), seed);
    }
    let d = v.density().clamp(0.25, 1.0);
    let s = (v.f("height") / HEIGHT).clamp(0.3, 3.0);
    let half = (v.f("length") / s).max(2.0 * BW + 1.0) * 0.5;
    let t = (v.f("thickness") / s).clamp(0.2, 2.0);
    let bays = (v.f("bays").round() as u32).clamp(1, 12);
    let (stone, light) = (v.color("color"), v.color("light"));
    let mut k = Kit { d, zf: t * 0.5, zb: -t * 0.5, ..Kit::default() };
    let (xa, xb) = (-half + BW, half - BW);
    let p = (xb - xa) / bays as f32;
    let w = (p - 2.0 * (PED + JAMB_X + JAMB_R)).clamp(0.5, WMAX);
    base(&mut k, [xa - 0.02, xb + 0.02], seed);
    front(&mut k, xa, xb, bays, w, seed);
    for b in 0..bays {
        let (e0, e1) = (xa + p * b as f32, xa + p * (b + 1) as f32);
        sills(&mut k, [e0 + if b == 0 { 0.0 } else { PED }, e1 - if b + 1 == bays { 0.0 } else { PED }], seed, b);
    }
    for j in 1..bays {
        pair(&mut k, xa + p * j as f32, seed, j);
    }
    string_course(&mut k, [xa, xb], seed);
    frieze(&mut k, xa, xb, bays);
    coping(&mut k, [xa - 0.02, xb + 0.02], seed);
    back(&mut k, [xa, xb], seed);
    buttress(&mut k, [-half, -half + BW], -1.0, seed ^ 0x9e37_79b9, 0);
    buttress(&mut k, [half - BW, half], 1.0, seed ^ 0x3c6e_f372, 1);
    let [ink, s0, s1, s2, s3, slate, rub, lichen, glass, heart, ground] = k.parts().map(|m| {
        let mut m = done(m);
        geo::transform(&mut m, [s; 3], [0.0; 3]);
        m
    });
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

    fn made(set: &[(&str, f32)], seed: u32, density: f32) -> Vec<Part> {
        let reg = crate::registry();
        let Some(a) = reg.get("architecture-walls") else { panic!("the asset is not in this build") };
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

    /// The wall stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more, it stands on the
    /// ground between its two buttresses, every part is sound and the
    /// painted parts carry their materials.
    #[test]
    fn the_wall_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("architecture-walls: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 20_000 && th < 90_000, "{th} triangles at High");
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
        assert!((hi[1] - TOP).abs() < 1e-3 && lo[1].abs() < 1e-4, "{} to {} high", lo[1], hi[1]);
        // The buttresses' plinths at either end, the run's middle on the
        // origin; the plinths stand furthest out in front, the base course
        // furthest out behind.
        let end = LENGTH * 0.5 + 0.06;
        assert!((hi[0] - end).abs() < 0.01 && (lo[0] + end).abs() < 0.01, "the run spans {} to {}", lo[0], hi[0]);
        assert!((hi[2] - THICKNESS * 0.5 - P_PLINTH).abs() < 0.01 && (lo[2] + THICKNESS * 0.5 + 0.08).abs() < 0.01, "the run is {} to {} deep", lo[2], hi[2]);
    }

    /// The same seed makes the same wall; another seed moves the hand's
    /// marks and the stones' joints, never the shade, the glass or the
    /// bounds.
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

    /// The height sizes the whole wall, the length the run, the thickness
    /// the wall's depth, the bays how many windows stand in it, and
    /// `photoreal` 1 gives the plain brick wall back.
    #[test]
    fn the_run_is_laid_out_as_asked() {
        let plain_run = made(&[], 1, 1.0);
        let tall = made(&[("height", 6.6)], 1, 1.0);
        let (lo, hi) = bounds(&tall);
        assert!((hi[1] - TOP * 1.5).abs() < 3e-3 && lo[1].abs() < 1e-4, "{} high", hi[1]);
        let long = made(&[("length", LENGTH + 2.0)], 1, 1.0);
        let (lo, hi) = bounds(&long);
        let end = LENGTH * 0.5 + 1.06;
        assert!((hi[0] - end).abs() < 0.01 && (lo[0] + end).abs() < 0.01, "the long run spans {} to {}", lo[0], hi[0]);
        let thick = made(&[("thickness", 1.0)], 1, 1.0);
        let (lo, _) = bounds(&thick);
        assert!((lo[2] + 0.58).abs() < 0.01, "the thick wall's back is at {}", lo[2]);
        // A window more: part 8 is the glass, one sliver in each window.
        let four = made(&[("bays", 4.0)], 1, 1.0);
        let (three, more) = (count(&plain_run[8..9]), count(&four[8..9]));
        assert_eq!(more * 3, three * 4, "three windows' glass is {three} triangles, four windows' {more}");
        // `photoreal` 1: the bricks, 4 m long and 2.4 m high, two flat
        // parts.
        let p = made(&[("photoreal", 1.0)], 1, 1.0);
        assert_eq!(p.len(), 2, "the brick wall's parts");
        assert!(p.iter().all(|x| x.surface.is_none()) && count(&p) > 1000);
        let (lo, hi) = bounds(&p);
        assert!(hi[1] - lo[1] > 2.3 && hi[1] - lo[1] < 2.45 && lo[0] < -1.95 && hi[0] > 1.95 && hi[0] < 2.05, "the brick wall spans {lo:?} to {hi:?}");
    }

    /// The glass glows: its parts are the glow material and lie in the
    /// windows' heads, at the back of their recesses; the levels stack in
    /// order.
    #[test]
    fn the_glass_glows_in_the_windows_heads() {
        let parts = made(&[], 1, 1.0);
        for i in [8usize, 9] {
            assert!(parts[i].surface.is_some(), "part {i} of the glass is not painted");
        }
        for i in [8usize, 9, 10] {
            for v in &parts[i].mesh.vertices {
                assert!(v[1] > Y_SPRING + 0.2 && v[1] < Y_STRING, "glass at height {}", v[1]);
                assert!((v[2] - (THICKNESS * 0.5 - RECESS)).abs() < 0.015, "glass at depth {}", v[2]);
                assert!(v[0].abs() < LENGTH * 0.5 - BW, "glass at {} is in a buttress", v[0]);
            }
        }
        const _: () = assert!(Y_BASE < Y_PLINTH && Y_PLINTH < Y_SILL && Y_SILL < Y_SPRING && Y_SPRING < Y_STRING && Y_STRING < Y_BAND && Y_BAND < Y_ARCADE && Y_ARCADE < Y_COPE && Y_COPE < HEIGHT && HEIGHT < Y_CAP && Y_CAP < TOP);
        const _: () = assert!(B_PLINTH < B_LOW && B_LOW < B_SET && B_SET < B_UP && B_UP < B_TOP && B_TOP < B_CORNICE && B_CORNICE < B_PIN && P_PLINTH > P_LOW && P_LOW > P_UP);
        // The default window keeps its point and its moulding under the
        // string course.
        let w = ((LENGTH - 2.0 * BW) / BAYS - 2.0 * (PED + JAMB_X + JAMB_R)).clamp(0.5, WMAX);
        let (_, rise) = pointed(w, 1.0, 14);
        assert!(Y_SPRING + rise + 0.05 < Y_STRING && w > 1.3, "a window {w} wide rises to {}", Y_SPRING + rise);
    }

    /// The shapes the tracery is drawn from: a pointed arch comes to its
    /// point on its middle line and reaches as far as asked either side, a
    /// foil has its cusps nearer its middle than its lobes, a vesica is as
    /// wide and as high as asked, the ring in a head touches its arches,
    /// and a box's faces look out of it.
    #[test]
    fn arches_point_and_foils_cusp() {
        let (pts, rise) = pointed(1.0, 1.0, 12);
        assert!((rise - 0.866).abs() < 1e-3, "an equilateral arch rises {rise}");
        assert!(pts[12][0].abs() < 1e-5 && (pts[12][1] - rise).abs() < 1e-5, "its point is at {:?}", pts[12]);
        assert!((arch_half(1.0, 1.0, 0.0) - 0.5).abs() < 1e-6 && arch_half(1.0, 1.0, rise + 0.01) < 0.0);
        assert!((arch_half(1.0, 1.0, 0.5) - (0.75f32.sqrt() - 0.5)).abs() < 1e-5);
        let [w2, k2] = within(1.0, 1.0, 0.1);
        assert!((w2 - 0.8).abs() < 1e-6 && (k2 * w2 - 0.9).abs() < 1e-6, "the inner arch is {w2} wide, radius {}", k2 * w2);
        for lobes in [3u32, 4] {
            let f = foil([0.0, 0.0], 1.0, lobes, 0.3, 16);
            assert_eq!(f.len(), 16 * lobes as usize);
            let far = |p: &P2| (p[0] * p[0] + p[1] * p[1]).sqrt();
            let (near, wide) = (f.iter().map(far).fold(f32::MAX, f32::min), f.iter().map(far).fold(0.0, f32::max));
            assert!(near > 0.15 && near < 0.6 && wide > 0.95 && wide <= 1.0 + 1e-4, "{lobes} lobes: cusps at {near}, lobes to {wide}");
        }
        let v = vesica([0.0, 0.0], 0.2, 1.0, 8);
        let (w, h) = (v.iter().map(|p| p[0].abs()).fold(0.0, f32::max), v.iter().map(|p| p[1].abs()).fold(0.0, f32::max));
        assert!((w - 0.1).abs() < 1e-3 && (h - 0.5).abs() < 1e-3, "the vesica is {w} by {h}");
        // The equilateral case: the ring is a quarter of the width across,
        // its centre √5/4 of it up.
        let (rr, off) = (1.0f32, 0.5f32);
        let rho = (rr * rr - off * off) / (2.0 * rr + 1.0);
        assert!((rho - 0.25).abs() < 1e-6);
        let mut m = MeshBuilder::new();
        cuboid(&mut m, [-1.0, 1.0], [0.0, 2.0], [-0.5, 0.5]);
        let m = m.finish();
        assert_eq!(m.indices.len() / 3, 10);
        for v in &m.vertices {
            let out = [v[0], v[1] - 1.0, v[2]];
            assert!(out[0] * v[3] + out[1] * v[4] + out[2] * v[5] > 0.0, "a face of the box looks in at {v:?}");
        }
        for (i, n) in [Z, X, NZ, NX].into_iter().enumerate() {
            let f = Frame::side([1.0, 0.0, 2.0], i as u32, 0.5);
            assert_eq!(f.n, n);
        }
    }
}
