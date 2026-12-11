// evani-block mod: feature = "roads-bridges"
//! Bridges, Gothic Hand-Drawn (roads-bridges; Evani.commons column 200): a
//! stone road bridge of pointed arches between two pinnacled towers, as its
//! reference draws one. The bridge runs along x, its front face to +z, its
//! middle on the origin.
//!
//! The bridge: a cobbled deck with a gentle camber; under it a row of
//! slightly pointed arches, each ringed by wedge voussoirs round a keystone
//! with a glowing quatrefoil and under a lit hood moulding, the barrel's
//! soffit coursed; spandrel walls of coursed ashlar; on every pier a
//! buttress on each face rising past the parapet in two stages, a glowing
//! lancet in each, to a spire; at each end a square tower on either side,
//! twin glowing lancets in it and a raked buttress at its foot, under a
//! taller spire; under the deck's edge a frieze of small cusped arches
//! between two mouldings; along the deck a pierced parapet, a row of
//! cusped arches on slim colonnettes between a base rail and a coping, with
//! square posts and their pyramid caps; every pier and abutment on a
//! stepped plinth of big chamfered blocks; ivy hanging down the spandrels.
//!
//! The style is in the shapes and the tones, as the Gothic wall's (column
//! 175, `wall_gothic`): every form is faceted so the engine's ink outline
//! finds its edges; the stone is laid in four near tones of one cold grey,
//! with the hand's marks as real, thin geometry: dark joints between the
//! ashlar's courses and stones and between the voussoirs and cobbles, pale
//! broken lines under the arrises, dark pen strokes, cracks, pale lichen at
//! the plinths' feet and pale ivy leaves on dark stems. The glass glows a
//! pale ice blue.
//!
//! Written fresh for Evani.Dev. The arches are struck from two centres on
//! their springing line, as a mason sets one out; each voussoir is the band
//! between the intrados and the extrados struck from the same centres,
//! between two joints, and the keystone the two middle bands joined. The
//! frame, bar, stroke, arch, ashlar and spire helpers are the Gothic wall's
//! (column 175), copied so the module stands alone.
//!
//! `photoreal` 1 gives the plain arch bridge (the asset before this column)
//! at its own defaults instead.

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, ParamSpec as P, Part, Values, build as b, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: each arch's clear span (m), the deck's width between the
/// parapets (m), the deck's height at the bridge's ends (m) and the number
/// of arches.
pub const SPAN: f32 = 5.6;
pub const WIDTH: f32 = 4.4;
pub const HEIGHT: f32 = 5.6;
pub const ARCHES: f32 = 3.0;
/// The stone's colour (linear) and the glass's light.
pub const COLOR: V3 = [0.12, 0.123, 0.137];
pub const LIGHT: V3 = [0.42, 0.7, 0.98];
/// A pier's width along the bridge and an abutment's length, from the
/// bridge's end to the first arch's springing (m).
pub const PIER: f32 = 1.7;
pub const ABUT: f32 = 3.0;

pub const PARAMS: [P; 7] = [
    P::num("span", SPAN, 2.0, 16.0).unit("m").describe("Each arch's clear span (m), at most 5.6 m at the default height so the arches stay under the deck"),
    P::num("height", HEIGHT, 2.5, 20.0).unit("m").describe("The deck's height at the bridge's ends (m); the whole bridge scales with it"),
    P::num("width", WIDTH, 2.0, 12.0).unit("m").describe("The deck's width between the parapets (m)"),
    P::num("arches", ARCHES, 1.0, 7.0).step(1.0).describe("How many arches the bridge stands on"),
    P::color("color", COLOR).describe("Stone colour"),
    P::color("light", LIGHT).describe("The light of the glass in the lancets and keystones"),
    P::num("photoreal", 0.0, 0.0, 1.0).step(1.0).describe("1: the plain arch bridge (its own defaults) instead of the Gothic drawing"),
];

/// The plain arch bridge's own params (the asset before column 200).
const PLAIN: [P; 4] = [P::num("span", 14.0, 4.0, 60.0), P::num("height", 4.0, 1.5, 20.0), P::num("width", 4.0, 1.5, 12.0), P::color("color", [0.46, 0.43, 0.38])];

/// The deep shade inside niches and the frieze, the ink of joints, pen
/// strokes and cracks, the pale lichen and the ivy's leaves.
const SLATE: V3 = [0.018, 0.021, 0.029];
const INK: V3 = [0.008, 0.009, 0.014];
const LICHEN: V3 = [0.44, 0.48, 0.58];
const LEAF: V3 = [0.66, 0.7, 0.78];
/// The stone's four tones over its colour (shade, faces, mouldings, lit
/// tops) and the pale rubbed strokes over it.
const STONES: [f32; 4] = [0.5, 0.92, 1.12, 1.9];
const RUBBED: f32 = 4.5;
/// How far a pen stroke or a painted patch stands off its face (m).
const LIFT: f32 = 0.003;
/// The parapet's thickness and the deck's camber at its middle (m).
const PARA_T: f32 = 0.3;
const CAMBER: f32 = 0.3;
/// The arches' radius over their span (a little pointed) and the
/// voussoirs' depth (m).
const K: f32 = 0.56;
const RING: f32 = 0.55;
/// The plinths' first tier's top and their top (m), where the arches
/// spring.
const Y_T1: f32 = 0.42;
const Y_PLINTH: f32 = 0.82;
const Y_SPR: f32 = 1.15;
/// Under the deck's edge (m below the deck): the spandrel face's top (the
/// lower moulding's foot), the lower moulding's top, where the frieze's
/// small arches spring and the cornice's foot.
const D_FACE: f32 = 0.72;
const D_LOW: f32 = 0.64;
const D_ARCADE: f32 = 0.52;
const D_CORNICE: f32 = 0.2;
/// The parapet over the deck (m): the base rail's top, where its arches
/// spring, the coping's foot and top; the posts' top.
const P_RAIL: f32 = 0.18;
const P_SPRING: f32 = 0.46;
const P_COPE: f32 = 0.7;
const P_TOP: f32 = 0.86;
const P_POST: f32 = 1.08;
/// A pier's buttress: its width, how far its lower and upper stages stand
/// out of the face, its set-off's foot and top, and how far it rises over
/// the deck.
const BB: f32 = 0.9;
const B_OUT: f32 = 0.6;
const B_OUT2: f32 = 0.42;
const B_SET: f32 = 3.3;
const B_UP: f32 = 3.62;
const B_OVER: f32 = 1.35;
/// An end tower: its width along the bridge, how far into the deck and out
/// of the face it reaches, how far it rises over the deck.
const TW: f32 = 1.2;
const T_IN: f32 = 0.55;
const T_OUT: f32 = 0.65;
const T_OVER: f32 = 1.6;
/// The spires' heights over their foot: on the buttresses and the towers.
const SPIRE_B: f32 = 1.8;
const SPIRE_T: f32 = 2.3;
/// How far a raked buttress runs out from its tower's foot (m).
const RAKE: f32 = 1.0;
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

/// The meshes the bridge is laid into, by tone.
#[derive(Default)]
struct Kit {
    /// Dark ink: the beds under the stones, joints, pen strokes, cracks and
    /// the ivy's stems.
    ink: MeshBuilder,
    /// The stone in its four tones: shade, faces, mouldings, lit tops.
    stone: [MeshBuilder; 4],
    /// The deep shade inside niches, lancets and the frieze.
    slate: MeshBuilder,
    /// Pale rubbed strokes on the stone.
    rub: MeshBuilder,
    /// Pale lichen.
    lichen: MeshBuilder,
    /// The ivy's leaves.
    leaf: MeshBuilder,
    /// The glass: its pale panes, the white hearts and the dark blue ground
    /// of the keystones' quatrefoils.
    glass: MeshBuilder,
    heart: MeshBuilder,
    ground: MeshBuilder,
    /// The mesh density.
    d: f32,
}

/// How many meshes the bridge is laid into.
const PARTS: usize = 12;

impl Kit {
    fn parts(self) -> [MeshBuilder; PARTS] {
        let [s0, s1, s2, s3] = self.stone;
        [self.ink, s0, s1, s2, s3, self.slate, self.rub, self.lichen, self.leaf, self.glass, self.heart, self.ground]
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
/// every stone (their lengths and the courses' break seeded); and, with
/// `marks` over 0, on every whole stone a pale line under its top arris,
/// `marks` pen marks and now and then a crack (the wall's ashlar, with the
/// marks counted).
#[allow(clippy::too_many_arguments)]
fn ashlar(k: &mut Kit, f: &Frame, bx: [f32; 4], course: f32, seed: u32, id: u32, marks: u32, clip: &dyn Fn(P2) -> bool) {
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
        let w = rn(0, 3, 0.012, 0.017);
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
        let (mut a, mut q) = (u0 - rn(0, 1, 0.05, 0.6), 1u32);
        while a < u1 && q < 128 {
            let c = a + rn(q, 2, 0.5, 0.95);
            if c > u0 + 0.08 && c < u1 - 0.08 && free([c, lo + 0.01], [c, hi - 0.01]) {
                joint(k, &g, [c, lo], [c, hi], w);
            }
            let (sa, sc) = (a.max(u0), c.min(u1));
            if marks > 0 && sc - sa > 0.14 && free([sa + 0.02, lo + 0.02], [sc - 0.02, hi - 0.02]) && free([sa + 0.02, hi - 0.02], [sc - 0.02, lo + 0.02]) {
                let at = key + q;
                edge(k, f, [sa + 0.025, sc - 0.025], hi - 0.018, seed, at);
                pen(k, f, [sa + 0.03, sc - 0.03, lo + 0.03, hi - 0.03], marks, seed, at);
                if rn(q, 3, 0.0, 1.0) < 0.12 {
                    crack(k, f, [rn(q, 4, sa + 0.05, sc - 0.05), hi - 0.02], ch * 0.7, [sa + 0.02, sc - 0.02], seed, at);
                }
            }
            a = c;
            q += 1;
        }
    }
}

/// A raised plate drawn whole: `slab` and its back face too.
fn prism(m: &mut MeshBuilder, f: &Frame, pts: &[P2], d: P2) {
    slab(m, f, pts, d);
    let lo = f.lift(d[0]).all(pts);
    face(m, &lo, add(mean(&lo), f.n));
}

/// The bridge's plan: its half length, the front face's distance from its
/// middle line, the arches' span, their middles and the piers' middles.
struct Lay {
    half: f32,
    hw: f32,
    span: f32,
    arches: Vec<f32>,
    piers: Vec<f32>,
}

impl Lay {
    fn new(span: f32, width: f32, n: u32) -> Self {
        let len = 2.0 * ABUT + n as f32 * span + n.saturating_sub(1) as f32 * PIER;
        let half = len * 0.5;
        let arches: Vec<f32> = (0..n).map(|i| -half + ABUT + span * 0.5 + i as f32 * (span + PIER)).collect();
        let piers = arches.windows(2).map(|w| (w[0] + w[1]) * 0.5).collect();
        Self { half, hw: width * 0.5 + PARA_T, span, arches, piers }
    }

    /// The deck's top at `x`: a gentle camber, highest at the middle.
    fn deck(&self, x: f32) -> f32 {
        HEIGHT + CAMBER * (1.0 - (x / self.half).powi(2)).max(0.0)
    }

    /// The stretches of a face between the towers and the buttresses.
    fn runs(&self) -> Vec<P2> {
        let mut cuts = vec![-self.half + TW];
        for p in &self.piers {
            cuts.push(p - BB * 0.5);
            cuts.push(p + BB * 0.5);
        }
        cuts.push(self.half - TW);
        cuts.chunks(2).map(|c| [c[0], c[1]]).collect()
    }

    /// The level z range from `a` to `c` out of the middle line on side
    /// `sgn` (1 the front, -1 the back), lowest first.
    fn z(sgn: f32, a: f32, c: f32) -> P2 {
        let (p, q) = (sgn * a, sgn * c);
        [p.min(q), p.max(q)]
    }
}

/// Points from `a` to `c` (both ends) at most `step` apart.
fn samples(a: f32, c: f32, step: f32) -> Vec<f32> {
    let n = ((c - a).abs() / step).ceil().max(1.0) as u32;
    (0..=n).map(|i| a + (c - a) * i as f32 / n as f32).collect()
}

/// A face of the bridge: the upright plane `out` from the middle line on
/// side `sgn`, its u running with `sgn`·x.
fn side(sgn: f32, out: f32) -> Frame {
    Frame::upright([0.0, 0.0, sgn * out], [0.0, 0.0, sgn])
}

/// A spire on `c`: a block with a gablet on each face (its half width
/// `half`), a tall pyramid with a pale line up each hip, a knop and a
/// pointed finial, `tall` over its foot.
fn spire(k: &mut Kit, c: V3, half: f32, tall: f32) {
    let s = half / 0.19;
    lathe(&mut k.stone[2], c, 4, QUARTER, &[[sq(half), 0.0], [sq(half), 0.12 * s]], false);
    for i in 0..4u32 {
        let g = Frame::side(c, i, half);
        slab(&mut k.stone[2], &g, &[[-0.15 * s, 0.0], [0.15 * s, 0.0], [0.15 * s, 0.1 * s], [0.0, 0.28 * s], [-0.15 * s, 0.1 * s]], [-0.16 * s, 0.025 * s]);
        strip(&mut k.stone[3], &g.all(&[[-0.17 * s, 0.09 * s], [0.0, 0.3 * s], [0.17 * s, 0.09 * s]]), g.n, 0.03 * s, [-0.02 * s, 0.04 * s], false, false);
    }
    let knop = tall * 0.72;
    lathe(&mut k.stone[1], c, 4, QUARTER, &[[sq(0.17 * s), 0.12 * s], [sq(0.03 * s), knop]], false);
    for i in 0..4u32 {
        let a = QUARTER + i as f32 * sh::PI * 0.5;
        let (lo, hi) = (add(c, add(mul(dir(a), sq(0.16 * s)), [0.0, 0.14 * s, 0.0])), add(c, add(mul(dir(a), sq(0.035 * s)), [0.0, knop, 0.0])));
        let hip = Frame { o: add(lo, mul(dir(a), LIFT)), u: dir(a + sh::PI * 0.5), v: normalize(sub(hi, lo)), n: dir(a) };
        let l = dot(sub(hi, lo), sub(hi, lo)).sqrt();
        stroke(&mut k.rub, &hip, [0.0, l * 0.08], [0.0, l * 0.6], 0.012 * s);
    }
    lathe(&mut k.stone[3], c, 8, 0.0, &[[0.03 * s, knop], [0.06 * s, knop + 0.03 * s], [0.06 * s, knop + 0.07 * s], [0.03 * s, knop + 0.1 * s]], false);
    lathe(&mut k.stone[3], c, 4, 0.0, &[[0.03 * s, knop + 0.1 * s], [0.055 * s, knop + 0.2 * s], [0.0, tall]], false);
}

/// A glowing lancet on frame `g`, its middle at u = `u`, from `foot` to
/// its point `h` higher, `w` wide: a dark field, two pale panes either side
/// of a slim mullion, a white heart in each, a lit moulding round it on
/// jambs, and a sill.
fn lancet(k: &mut Kit, g: &Frame, u: f32, foot: f32, w: f32, h: f32) {
    let n = steps(8, k.d);
    let spring = foot + h - 0.866 * w;
    let field = |ww: f32, kk: f32, v0: f32| -> Vec<P2> {
        let (curve, _) = pointed(ww, kk, n);
        let mut pts = vec![[u, v0], [u + ww * 0.5, v0]];
        pts.extend(curve.iter().rev().map(|p| [u + p[0], spring + p[1]]));
        pts.push([u - ww * 0.5, v0]);
        pts
    };
    patch(&mut k.slate, g, &field(w, 1.0, foot), 0.004);
    let [wg, kg] = within(w, 1.0, 0.04);
    patch(&mut k.glass, g, &field(wg, kg, foot + 0.05), 0.007);
    let top = spring + 0.866 * w * 0.55;
    strip(&mut k.stone[2], &g.all(&[[u, foot + 0.04], [u, top]]), g.n, 0.03, [0.0, 0.03], false, false);
    for s in [-1.0f32, 1.0] {
        let x = u + s * wg * 0.24;
        patch(&mut k.heart, g, &rect([x - 0.012, x + 0.012], [foot + 0.14, spring]), 0.009);
    }
    arch(&mut k.stone[3], g, [u, spring, foot], [w + 0.05, (w + 0.025) / (w + 0.05), 0.05], [0.0, 0.045], n, false);
    slab(&mut k.stone[3], g, &rect([u - w * 0.5 - 0.06, u + w * 0.5 + 0.06], [foot - 0.06, foot]), [0.0, 0.06]);
}

/// The spandrel walls on side `sgn`: round every arch from pier to pier
/// (from the bridge's end to the first and last), the piers' faces under
/// the springing and the coursed ashlar over them all.
fn faces(k: &mut Kit, l: &Lay, sgn: f32, seed: u32, marks: u32) {
    let n = steps(14, k.d);
    let f = side(sgn, l.hw);
    let to = |p: P2| [p[0] * sgn, p[1]];
    let top = |x: f32| l.deck(x) - D_FACE;
    let (curve, _) = pointed(l.span, K, n);
    let nn = n as usize;
    let count = l.arches.len();
    let foot = l.span * 0.5;
    for (i, &xc) in l.arches.iter().enumerate() {
        let xl = if i == 0 { -l.half } else { l.piers[i - 1] };
        let xr = if i + 1 == count { l.half } else { l.piers[i] };
        let bl = if i == 0 { Y_PLINTH } else { Y_SPR };
        let br = if i + 1 == count { Y_PLINTH } else { Y_SPR };
        // Each half, seen whole from its upper outer corner.
        let mut left: Vec<P2> = vec![[xl, top(xl)], [xl, bl]];
        if bl < Y_SPR - 1e-4 {
            left.push([xc - foot, bl]);
        }
        left.extend(curve[..=nn].iter().map(|p| [xc + p[0], Y_SPR + p[1]]));
        left.push([xc, top(xc)]);
        let back = samples(xc, xl, 0.5);
        left.extend(back[1..back.len() - 1].iter().map(|&x| [x, top(x)]));
        let mut right: Vec<P2> = vec![[xr, top(xr)]];
        let along = samples(xr, xc, 0.5);
        right.extend(along[1..along.len() - 1].iter().map(|&x| [x, top(x)]));
        right.push([xc, top(xc)]);
        right.extend(curve[nn..].iter().map(|p| [xc + p[0], Y_SPR + p[1]]));
        if br < Y_SPR - 1e-4 {
            right.push([xc + foot, br]);
        }
        right.push([xr, br]);
        for poly in [left, right] {
            let pts: Vec<P2> = poly.into_iter().map(to).collect();
            patch(&mut k.stone[1], &f, &pts, 0.0);
        }
    }
    for &p in &l.piers {
        let pts: Vec<P2> = rect([p - PIER * 0.5, p + PIER * 0.5], [Y_PLINTH, Y_SPR]).into_iter().map(to).collect();
        patch(&mut k.stone[1], &f, &pts, 0.0);
    }
    let wo = l.span + 2.0 * (RING + 0.12);
    let ko = (K * l.span + RING + 0.12) / wo;
    let clip = |q: P2| {
        let (x, y) = (q[0] * sgn, q[1]);
        y > top(x) - 0.02
            || x.abs() > l.half - TW - 0.02
            || l.piers.iter().any(|p| (x - p).abs() < BB * 0.5 + 0.03)
            || l.arches.iter().any(|&xc| if y < Y_SPR { (x - xc).abs() < foot + 0.02 } else { (x - xc).abs() < arch_half(wo, ko, y - Y_SPR) })
    };
    ashlar(k, &f, [-l.half + 0.01, l.half - 0.01, Y_PLINTH, l.deck(0.0) - D_FACE], 0.42, seed, 1 + (sgn < 0.0) as u32, marks, &clip);
}

/// The ends of the bridge: the abutments' end faces up to the deck,
/// coursed, between the towers.
fn ends(k: &mut Kit, l: &Lay, seed: u32) {
    for (i, (x, nrm)) in [(-l.half, NX), (l.half, X)].into_iter().enumerate() {
        let f = Frame::upright([x, 0.0, 0.0], nrm);
        let hw = l.hw;
        patch(&mut k.stone[1], &f, &rect([-hw, hw], [Y_PLINTH, l.deck(x)]), 0.0);
        let inner = hw - T_IN - 0.02;
        ashlar(k, &f, [-hw + 0.01, hw - 0.01, Y_PLINTH, l.deck(x) - 0.01], 0.42, seed, 5 + i as u32, 3, &|q: P2| q[0].abs() > inner);
    }
}

/// The barrel of the arch on `xc`: its soffit from face to face, coursed
/// (a bed joint across it at every other step of the curve, the stones'
/// head joints staggered between), and the faces of its piers under the
/// springing.
fn soffit(k: &mut Kit, l: &Lay, xc: f32, seed: u32, id: u32) {
    let n = steps(14, k.d);
    let (curve, rise) = pointed(l.span, K, n);
    let hw = l.hw;
    let o = [xc, Y_SPR + rise * 0.3, 0.0];
    let at = |p: P2, z: f32| -> V3 { [xc + p[0], Y_SPR + p[1], z] };
    let away = |q: &[V3]| {
        let m = mean(q);
        add(m, mul(sub(m, o), 0.3))
    };
    for w in curve.windows(2) {
        let quad = [at(w[0], -hw), at(w[1], -hw), at(w[1], hw), at(w[0], hw)];
        face(&mut k.stone[0], &quad, away(&quad));
    }
    // Lifted off the soffit towards the opening.
    let lift = |p: V3| -> V3 {
        let d = sub(o, p);
        add(p, mul(normalize([d[0], d[1], 0.0]), LIFT))
    };
    let jw = 0.014;
    let last = curve.len() - 1;
    let beds: Vec<usize> = (2..last).step_by(2).collect();
    for &j in &beds {
        let t = normalize([curve[j + 1][0] - curve[j - 1][0], curve[j + 1][1] - curve[j - 1][1], 0.0]);
        let (a, c) = (lift(add(at(curve[j], -hw), mul(t, -jw * 0.5))), lift(add(at(curve[j], -hw), mul(t, jw * 0.5))));
        let quad = [a, c, add(c, [0.0, 0.0, 2.0 * hw]), add(a, [0.0, 0.0, 2.0 * hw])];
        face(&mut k.ink, &quad, away(&quad));
    }
    let mut marks = vec![0usize];
    marks.extend(&beds);
    marks.push(last);
    for (c, w) in marks.windows(2).enumerate() {
        let (p, q) = (curve[w[0]], curve[w[1]]);
        let mut z = -hw + sh::range(seed ^ 0x50f, id * 64 + c as u32, 1, 0.3, 0.7) * if c % 2 == 0 { 0.6 } else { 1.0 };
        while z < hw - 0.1 {
            let quad = [lift(at(p, z - jw * 0.5)), lift(at(q, z - jw * 0.5)), lift(at(q, z + jw * 0.5)), lift(at(p, z + jw * 0.5))];
            face(&mut k.ink, &quad, away(&quad));
            z += sh::range(seed ^ 0x50f, id * 64 + c as u32, 2, 0.55, 0.85);
        }
    }
    // The piers' faces under the springing, either side of the opening.
    for (x, nrm) in [(xc - l.span * 0.5, X), (xc + l.span * 0.5, NX)] {
        let f = Frame::upright([x, 0.0, 0.0], nrm);
        patch(&mut k.stone[0], &f, &rect([-hw, hw], [Y_PLINTH, Y_SPR]), 0.0);
        ashlar(k, &f, [-hw + 0.01, hw - 0.01, Y_PLINTH, Y_SPR], 0.44, seed, 20 + id * 2 + (x > xc) as u32, 0, &|_| false);
    }
}

/// The voussoirs of the arch on `xc` on side `sgn`: wedge stones between
/// the intrados and the extrados struck from the same two centres, each
/// over a dark bed, the keystone the two middle stones in one, standing
/// proud with a glowing quatrefoil on it; the lit hood moulding round them.
fn voussoirs(k: &mut Kit, l: &Lay, xc: f32, sgn: f32, seed: u32, id: u32, marks: u32) {
    let n = steps(12, k.d).max(5);
    let nn = n as usize;
    let (inner, _) = pointed(l.span, K, n);
    let wo = l.span + 2.0 * RING;
    let (outer, _) = pointed(wo, (K * l.span + RING) / wo, n);
    let f = side(sgn, l.hw);
    let at = |p: P2| [(xc + p[0]) * sgn, Y_SPR + p[1]];
    let shrink = |pts: &[P2], by: f32| -> Vec<P2> {
        let c = pts.iter().fold([0.0f32; 2], |a, p| [a[0] + p[0] / pts.len() as f32, a[1] + p[1] / pts.len() as f32]);
        pts.iter()
            .map(|p| {
                let (dx, dy) = (c[0] - p[0], c[1] - p[1]);
                let d = (dx * dx + dy * dy).sqrt().max(1e-5);
                [p[0] + dx / d * by, p[1] + dy / d * by]
            })
            .collect()
    };
    let face_top = f.lift(0.075);
    for j in 0..2 * nn {
        if j + 1 == nn || j == nn {
            continue;
        }
        let stone = [at(inner[j]), at(inner[j + 1]), at(outer[j + 1]), at(outer[j])];
        patch(&mut k.ink, &f, &stone, 0.001);
        slab(&mut k.stone[2], &f, &shrink(&stone, 0.016), [0.002, 0.075]);
        if marks > 0 {
            let c = mean(&f.all(&stone));
            let (cu, cv) = (c[0] * sgn, c[1]);
            pen(k, &face_top, [cu - 0.1, cu + 0.1, cv - 0.1, cv + 0.1], 1, seed, id * 64 + j as u32);
        }
    }
    // The keystone: the two middle bands in one, its flat top over the
    // extrados.
    let crown = outer[nn][1] + 0.16;
    let key = [at(inner[nn - 1]), at(inner[nn + 1]), at(outer[nn + 1]), at([outer[nn + 1][0], crown]), at([outer[nn - 1][0], crown]), at(outer[nn - 1])];
    patch(&mut k.ink, &f, &key, 0.001);
    slab(&mut k.stone[2], &f, &shrink(&key, 0.016), [0.002, 0.13]);
    let g = f.lift(0.13);
    let c = [xc * sgn, Y_SPR + (inner[nn][1] + crown) * 0.5];
    let turn = steps(16, k.d).max(8);
    let mut disc = vec![c];
    disc.extend(arc(c, 0.15, 0.0, sh::TAU, turn));
    patch(&mut k.ground, &g, &disc, 0.002);
    let fl = foil(c, 0.13, 4, QUARTER, steps(5, k.d));
    let mut glass = vec![c];
    glass.extend(fl.iter().copied());
    glass.push(fl[0]);
    patch(&mut k.glass, &g, &glass, 0.005);
    patch(&mut k.heart, &g, &[[c[0], c[1] - 0.05], [c[0] + 0.025, c[1]], [c[0], c[1] + 0.05], [c[0] - 0.025, c[1]]], 0.007);
    let circle: Vec<P2> = arc(c, 0.16, 0.0, sh::TAU, turn).into_iter().take(turn as usize).collect();
    strip(&mut k.stone[3], &g.all(&circle), g.n, 0.025, [0.0, 0.025], true, false);
    // The hood moulding round the extrados.
    let wh = l.span + 2.0 * (RING + 0.05);
    arch(&mut k.stone[3], &f, [xc * sgn, Y_SPR, Y_SPR], [wh, (K * l.span + RING + 0.05) / wh, 0.1], [0.0, 0.11], steps(16, k.d), false);
}

/// A moulding along side `sgn` over the points `xs`: the profile `prof`
/// (out of the face, over the deck at each x) carried along the deck's
/// camber, face `i` of it in tone `tones[i]`; its ends closed.
fn moulding(k: &mut Kit, l: &Lay, sgn: f32, xs: &[f32], prof: &[P2], tones: &[usize]) {
    if xs.len() < 2 || prof.len() < 2 {
        return;
    }
    let at = |x: f32, p: P2| -> V3 { [x, l.deck(x) + p[1], sgn * (l.hw + p[0])] };
    let dy = prof.iter().map(|p| p[1]).sum::<f32>() / prof.len() as f32;
    for w in xs.windows(2) {
        let xm = (w[0] + w[1]) * 0.5;
        let inside = [xm, l.deck(xm) + dy, sgn * (l.hw - 0.3)];
        for (i, t) in tones.iter().enumerate().take(prof.len() - 1) {
            face(&mut k.stone[(*t).min(3)], &[at(w[0], prof[i]), at(w[1], prof[i]), at(w[1], prof[i + 1]), at(w[0], prof[i + 1])], inside);
        }
    }
    let last = xs.len() - 1;
    for (x, other) in [(xs[0], xs[1]), (xs[last], xs[last - 1])] {
        let cap: Vec<V3> = prof.iter().map(|p| at(x, *p)).collect();
        face(&mut k.stone[2], &cap, [other, l.deck(x) + dy, sgn * l.hw]);
    }
}

/// Under the deck's edge on side `sgn`, between the towers and buttresses:
/// a lower moulding, a frieze of small cusped arches round dark fields and
/// a cornice whose lit top carries the parapet.
fn frieze(k: &mut Kit, l: &Lay, sgn: f32) {
    let n = steps(6, k.d);
    let f = side(sgn, l.hw - 0.03);
    for run in l.runs() {
        let xs = samples(run[0], run[1], 0.5);
        moulding(k, l, sgn, &xs, &[[0.0, -D_FACE], [0.07, -D_FACE], [0.07, -D_LOW - 0.01], [-0.03, -D_LOW + 0.01]], &[0, 2, 3]);
        moulding(k, l, sgn, &xs, &[[-0.03, -D_CORNICE], [0.1, -D_CORNICE + 0.02], [0.13, -0.08], [0.13, 0.0], [0.0, 0.0]], &[0, 2, 2, 3]);
        for w in xs.windows(2) {
            let band = [[w[0], l.deck(w[0]) - D_LOW], [w[1], l.deck(w[1]) - D_LOW], [w[1], l.deck(w[1]) - D_CORNICE], [w[0], l.deck(w[0]) - D_CORNICE]].map(|p| [p[0] * sgn, p[1]]);
            patch(&mut k.stone[1], &f, &band, 0.0);
        }
        let len = run[1] - run[0];
        let m = (len / 0.46).round().max(1.0) as u32;
        let q = len / m as f32;
        for i in 0..m {
            let c = run[0] + q * (i as f32 + 0.5);
            let d = l.deck(c);
            let w = q - 0.06;
            let [wf, kf] = within(w, 0.8, 0.012);
            let (curve, _) = pointed(wf, kf, n);
            let spring = d - D_ARCADE;
            let floor = d - D_LOW + 0.01;
            let u = c * sgn;
            let mut field = vec![[u, floor], [u + wf * 0.5, floor]];
            field.extend(curve.iter().rev().map(|p| [u + p[0], spring + p[1]]));
            field.push([u - wf * 0.5, floor]);
            patch(&mut k.slate, &f, &field, 0.004);
            arch(&mut k.stone[2], &f, [u, spring, floor], [w, 0.8, 0.035], [0.0, 0.045], n, false);
            cusps(&mut k.stone[3], &f, [u, spring, 0.4], [w - 0.035, 0.8, 0.03], [0.0, 0.04], n, false);
        }
    }
}

/// A square post of the parapet at `x` on side `sgn`, its pyramid cap.
fn post(k: &mut Kit, l: &Lay, sgn: f32, x: f32, seed: u32, id: u32, marks: u32) {
    let d = l.deck(x);
    let z = Lay::z(sgn, l.hw - PARA_T - 0.05, l.hw + 0.05);
    chamfered(k, 2, [x - 0.16, x + 0.16], [d - 0.02, d + P_POST], z, 0.03);
    // A flat cap, wider than the post, with a low pyramid on it.
    chamfered(k, 2, [x - 0.2, x + 0.2], [d + P_POST - 0.01, d + P_POST + 0.09], [z[0] - 0.04, z[1] + 0.04], 0.03);
    let c = [x, d + P_POST + 0.09, (z[0] + z[1]) * 0.5];
    lathe(&mut k.stone[3], c, 4, QUARTER, &[[sq(0.14), 0.0], [sq(0.02), 0.1]], false);
    if marks > 0 {
        let g = Frame::upright([x, 0.0, sgn * (l.hw + 0.05)], [0.0, 0.0, sgn]);
        pen(k, &g, [-0.13, 0.13, d + 0.05, d + P_POST - 0.08], marks, seed, 400 + id);
        edge(k, &g, [-0.12, 0.12], d + P_POST - 0.05, seed, 400 + id);
    }
}

/// A panel of the parapet from `x[0]` to `x[1]` on side `sgn`: a base rail,
/// a row of cusped arches on slim colonnettes, pierced through, and a
/// chamfered coping.
fn panel(k: &mut Kit, l: &Lay, sgn: f32, x: P2, seed: u32, id: u32, marks: u32) {
    let d = l.deck((x[0] + x[1]) * 0.5);
    let zp = Lay::z(sgn, l.hw - PARA_T, l.hw);
    chamfered(k, 2, x, [d - 0.02, d + P_RAIL], zp, 0.03);
    let len = x[1] - x[0];
    let m = (len / 0.34).round().max(1.0) as u32;
    let q = len / m as f32;
    let f = side(sgn, l.hw);
    let dd = [-PARA_T + 0.07, -0.07];
    let zc = Lay::z(sgn, l.hw - PARA_T + 0.07, l.hw - 0.07);
    let n = steps(5, k.d);
    for i in 0..=m {
        let xi = (x[0] + q * i as f32).clamp(x[0] + 0.035, x[1] - 0.035);
        cuboid(&mut k.stone[2], [xi - 0.035, xi + 0.035], [d + P_RAIL - 0.01, d + P_SPRING + 0.02], zc);
    }
    for i in 0..m {
        let u = (x[0] + q * (i as f32 + 0.5)) * sgn;
        arch(&mut k.stone[2], &f, [u, d + P_SPRING, d + P_SPRING], [q, 0.78, 0.045], dd, n, true);
        cusps(&mut k.stone[3], &f, [u, d + P_SPRING, 0.45], [q - 0.045, 0.78, 0.05], dd, n, true);
    }
    chamfered(k, 2, x, [d + P_COPE, d + P_TOP], Lay::z(sgn, l.hw - PARA_T - 0.04, l.hw + 0.04), 0.035);
    if marks > 0 {
        let xm = (x[0] + x[1]) * 0.5;
        let g = Frame::upright([xm, 0.0, sgn * (l.hw + 0.04)], [0.0, 0.0, sgn]);
        let h = len * 0.5;
        edge(k, &g, [-h + 0.03, h - 0.03], d + P_TOP - 0.05, seed, 500 + id);
        let g = Frame::upright([xm, 0.0, sgn * l.hw], [0.0, 0.0, sgn]);
        pen(k, &g, [-h + 0.03, h - 0.03, d + 0.01, d + P_RAIL - 0.03], marks, seed, 600 + id);
    }
}

/// The parapet on side `sgn`: in each stretch between the towers and the
/// buttresses, panels no longer than 2.2 m between square posts.
fn parapet(k: &mut Kit, l: &Lay, sgn: f32, seed: u32, marks: u32) {
    for (ri, run) in l.runs().into_iter().enumerate() {
        let len = run[1] - run[0];
        let panels = (len / 2.2).ceil().max(1.0) as u32;
        let p = len / panels as f32;
        for j in 0..panels {
            let (a, c) = (run[0] + p * j as f32, run[0] + p * (j + 1) as f32);
            let a2 = if j == 0 { a } else { a + 0.16 };
            let c2 = if j + 1 == panels { c } else { c - 0.16 };
            let id = ri as u32 * 16 + j;
            panel(k, l, sgn, [a2, c2], seed, id, marks);
            if j > 0 {
                post(k, l, sgn, a, seed, id, marks);
            }
        }
    }
}

/// The cornice round a stage's top over `x` by `z` at `y`, its weathering
/// up to a spire's foot `half` wide round its middle; with the spire.
fn crown(k: &mut Kit, x: P2, z: P2, y: f32, half: f32, tall: f32) {
    let (cx, cz) = ([x[0] - 0.05, x[1] + 0.05], [z[0] - 0.05, z[1] + 0.05]);
    let (xm, zm) = ((x[0] + x[1]) * 0.5, (z[0] + z[1]) * 0.5);
    loft(&mut k.stone[0], &rloop(x, z, y - 0.04), &rloop(cx, cz, y));
    loft(&mut k.stone[2], &rloop(cx, cz, y), &rloop(cx, cz, y + 0.08));
    loft(&mut k.stone[3], &rloop(cx, cz, y + 0.08), &rloop([xm - half, xm + half], [zm - half, zm + half], y + 0.16));
    spire(k, [xm, y + 0.16, zm], half, tall);
}

/// Ashlar on the four upright faces of the box `x` by `z` from `y[0]` to
/// `y[1]` (the face towards the bridge's middle line left out), clipped by
/// `clip` on its front (side `sgn`).
#[allow(clippy::too_many_arguments)]
fn coursed(k: &mut Kit, x: P2, y: P2, z: P2, sgn: f32, seed: u32, id: u32, marks: u32, clip: &dyn Fn(P2) -> bool) {
    let (xm, zf) = ((x[0] + x[1]) * 0.5, if sgn > 0.0 { z[1] } else { z[0] });
    let hx = (x[1] - x[0]) * 0.5 - 0.01;
    ashlar(k, &Frame::upright([xm, 0.0, zf], [0.0, 0.0, sgn]), [-hx, hx, y[0], y[1]], 0.38, seed, id, marks, clip);
    let (zm, hz) = ((z[0] + z[1]) * 0.5, (z[1] - z[0]) * 0.5 - 0.01);
    for (i, (xx, nrm)) in [(x[0], NX), (x[1], X)].into_iter().enumerate() {
        ashlar(k, &Frame::upright([xx, 0.0, zm], nrm), [-hz, hz, y[0], y[1]], 0.38, seed, id + 1 + i as u32, marks, &|_| false);
    }
}

/// The buttress on the pier at `xp` on side `sgn`: a lower stage with a
/// glowing lancet, a sloped set-off, an upper stage rising past the
/// parapet with two lancets, a cornice and a spire.
fn buttress(k: &mut Kit, l: &Lay, xp: f32, sgn: f32, seed: u32, id: u32, marks: u32) {
    let hw = l.hw;
    let x = [xp - BB * 0.5, xp + BB * 0.5];
    let d = l.deck(xp);
    let ytop = d + B_OVER;
    let (zl, zu) = (Lay::z(sgn, hw - 0.05, hw + B_OUT), Lay::z(sgn, hw - 0.05, hw + B_OUT2));
    cuboid(&mut k.stone[1], x, [Y_PLINTH - 0.02, B_SET], zl);
    loft(&mut k.stone[3], &rloop(x, zl, B_SET), &rloop(x, zu, B_UP));
    cuboid(&mut k.stone[1], x, [B_UP - 0.01, ytop], zu);
    crown(k, x, zu, ytop, 0.3, SPIRE_B);
    let g = Frame::upright([xp, 0.0, sgn * (hw + B_OUT)], [0.0, 0.0, sgn]);
    lancet(k, &g, 0.0, 1.95, 0.34, 1.1);
    let g2 = Frame::upright([xp, 0.0, sgn * (hw + B_OUT2)], [0.0, 0.0, sgn]);
    lancet(k, &g2, 0.0, 3.9, 0.3, 1.1);
    lancet(k, &g2, 0.0, d + 0.12, 0.28, 0.95);
    coursed(k, x, [Y_PLINTH, B_SET], zl, sgn, seed, 100 + id * 8, marks, &|q: P2| q[0].abs() < 0.26 && q[1] > 1.85 && q[1] < 3.1);
    coursed(k, x, [B_UP, ytop - 0.04], zu, sgn, seed, 104 + id * 8, marks, &|q: P2| q[0].abs() < 0.24 && ((q[1] > 3.8 && q[1] < 5.05) || (q[1] > d + 0.02 && q[1] < d + 1.12)));
}

/// The tower at the bridge's end on the `out` side (-1 the left, 1 the
/// right) on side `sgn`: a square shaft from the plinth past the deck, a
/// string course, a lancet low and twin lancets high on its front, one on
/// its end, a cornice and a tall spire; a raked buttress at its foot out
/// of its front and one out of its end.
fn tower(k: &mut Kit, l: &Lay, out: f32, sgn: f32, seed: u32, id: u32, marks: u32) {
    let hw = l.hw;
    let x = if out < 0.0 { [-l.half, -l.half + TW] } else { [l.half - TW, l.half] };
    let (xm, xe) = ((x[0] + x[1]) * 0.5, if out < 0.0 { x[0] } else { x[1] });
    let z = Lay::z(sgn, hw - T_IN, hw + T_OUT);
    let zm = (z[0] + z[1]) * 0.5;
    let ytop = l.deck(xe) + T_OVER;
    cuboid(&mut k.stone[1], x, [Y_PLINTH - 0.02, ytop], z);
    chamfered(k, 2, [x[0] - 0.05, x[1] + 0.05], [3.4, 3.52], [z[0] - 0.05, z[1] + 0.05], 0.03);
    crown(k, x, z, ytop, 0.42, SPIRE_T);
    let zf = sgn * (hw + T_OUT);
    let g = Frame::upright([xm, 0.0, zf], [0.0, 0.0, sgn]);
    lancet(k, &g, 0.0, 1.6, 0.34, 1.25);
    for s in [-1.0f32, 1.0] {
        lancet(k, &g, s * 0.22, 4.4, 0.26, 1.4);
    }
    let ge = Frame::upright([xe, 0.0, zm], mul(X, out));
    lancet(k, &ge, 0.0, 4.4, 0.3, 1.4);
    let lit = |q: P2| (q[0].abs() < 0.26 && q[1] > 1.5 && q[1] < 2.9) || (q[0].abs() < 0.42 && q[1] > 4.3 && q[1] < 5.85) || (q[1] > 3.36 && q[1] < 3.56);
    coursed(k, x, [Y_PLINTH, ytop - 0.04], z, sgn, seed, 200 + id * 8, marks, &lit);
    // The raked buttresses: out of the front, and out of the end.
    let rake = |run: f32| -> [P2; 5] { [[0.0, Y_PLINTH - 0.02], [run, Y_PLINTH - 0.02], [run, Y_PLINTH + 0.3], [0.14, 3.3], [0.0, 3.3]] };
    let front = Frame { o: [xm - 0.3, 0.0, zf], u: [0.0, 0.0, sgn], v: UP, n: X };
    prism(&mut k.stone[1], &front, &rake(RAKE), [0.0, 0.6]);
    let end = Frame { o: [xe, 0.0, zm - 0.3], u: mul(X, out), v: UP, n: Z };
    prism(&mut k.stone[1], &end, &rake(RAKE), [0.0, 0.6]);
    if marks > 0 {
        for fr in [&front, &end] {
            pen(k, &fr.lift(0.6), [0.2, RAKE - 0.25, Y_PLINTH + 0.04, Y_PLINTH + 0.26], marks, seed, 900 + id);
        }
    }
}

/// One tier of a plinth over `x` by `z` from `y[0]` to `y[1]`: chamfered
/// blocks over a dark bed, those wholly under `cover` (what stands on it)
/// left out; the hand's marks on the blocks' fronts and ends, lichen at the
/// front ones' feet.
#[allow(clippy::too_many_arguments)]
fn tier(k: &mut Kit, x: P2, z: P2, y: P2, cover: [P2; 2], seed: u32, id: u32, marks: u32) {
    cuboid(&mut k.ink, [x[0] + 0.012, x[1] - 0.012], [y[0], y[1] - 0.012], [z[0] + 0.012, z[1] - 0.012]);
    let nx = ((x[1] - x[0]) / 0.9).ceil().max(1.0) as u32;
    let nz = ((z[1] - z[0]) / 0.9).ceil().max(1.0) as u32;
    let (wx, wz) = ((x[1] - x[0]) / nx as f32, (z[1] - z[0]) / nz as f32);
    let gap = 0.008;
    let h = y[1] - y[0];
    for i in 0..nx {
        for j in 0..nz {
            let bx = [x[0] + wx * i as f32 + gap, x[0] + wx * (i + 1) as f32 - gap];
            let bz = [z[0] + wz * j as f32 + gap, z[0] + wz * (j + 1) as f32 - gap];
            let [cx, cz] = cover;
            if bx[0] >= cx[0] - 0.02 && bx[1] <= cx[1] + 0.02 && bz[0] >= cz[0] - 0.02 && bz[1] <= cz[1] + 0.02 {
                continue;
            }
            let key = id * 512 + i * 32 + j;
            let tone = 1 + (sh::range(seed ^ 0x9137, key, 1, 0.0, 2.0) as usize).min(1);
            // The sides in a face tone, the chamfer and top a step lighter
            // (not the lit tone: the plinths are broad and low).
            let (lo, mid) = (rloop(bx, bz, y[0]), rloop(bx, bz, y[1] - 0.05));
            let top = rloop([bx[0] + 0.05, bx[1] - 0.05], [bz[0] + 0.05, bz[1] - 0.05], y[1]);
            loft(&mut k.stone[tone], &lo, &mid);
            loft(&mut k.stone[tone + 1], &mid, &top);
            face(&mut k.stone[tone + 1], &top, sub(mean(&top), UP));
            if marks == 0 {
                continue;
            }
            let (hxx, hzz) = ((bx[1] - bx[0]) * 0.5, (bz[1] - bz[0]) * 0.5);
            if j + 1 == nz {
                let g = Frame::upright([(bx[0] + bx[1]) * 0.5, 0.0, bz[1]], Z);
                pen(k, &g, [-hxx + 0.04, hxx - 0.04, y[0] + 0.04, y[1] - 0.08], marks, seed, key);
                edge(k, &g, [-hxx + 0.03, hxx - 0.03], y[1] - 0.065, seed, key);
                if sh::range(seed ^ 0x9137, key, 2, 0.0, 1.0) < 0.5 {
                    lichen(k, &g, [-hxx + 0.04, hxx - 0.04, y[0] + 0.02, y[0] + h * 0.55], seed, key);
                }
            }
            if i == 0 || i + 1 == nx {
                let (xx, nrm) = if i == 0 { (bx[0], NX) } else { (bx[1], X) };
                let g = Frame::upright([xx, 0.0, (bz[0] + bz[1]) * 0.5], nrm);
                pen(k, &g, [-hzz + 0.04, hzz - 0.04, y[0] + 0.04, y[1] - 0.08], marks, seed, key + 7);
            }
        }
    }
}

/// A stepped plinth: two tiers, the upper set in, under `cover`.
fn plinth(k: &mut Kit, x: P2, z: P2, cover: [P2; 2], seed: u32, id: u32) {
    let (x2, z2) = ([x[0] + 0.38, x[1] - 0.38], [z[0] + 0.38, z[1] - 0.38]);
    tier(k, x, z, [0.0, Y_T1], [x2, z2], seed, id * 2, 2);
    tier(k, x2, z2, [Y_T1 - 0.01, Y_PLINTH], cover, seed, id * 2 + 1, 2);
}

/// The cobbled deck between the parapets: rows of chamfered setts, each
/// course's joints broken, over a dark bed following the camber.
fn deck(k: &mut Kit, l: &Lay, seed: u32) {
    let zi = l.hw - PARA_T;
    let xs = samples(-l.half, l.half, 0.5);
    for w in xs.windows(2) {
        let quad = [[w[0], l.deck(w[0]) - 0.012, -zi], [w[1], l.deck(w[1]) - 0.012, -zi], [w[1], l.deck(w[1]) - 0.012, zi], [w[0], l.deck(w[0]) - 0.012, zi]];
        face(&mut k.ink, &quad, sub(mean(&quad), UP));
    }
    let rows = ((2.0 * zi) / 0.24).round().max(1.0) as u32;
    let cw = 2.0 * zi / rows as f32;
    let gap = 0.014;
    for r in 0..rows {
        let z0 = -zi + cw * r as f32;
        let rn = |q: u32, n: u32, a: f32, c: f32| sh::range(seed ^ 0xdec, r * 1024 + q, n, a, c);
        let (mut a, mut q) = (-l.half - rn(0, 1, 0.0, 0.3), 1u32);
        while a < l.half && q < 1000 {
            let c = a + rn(q, 2, 0.26, 0.42);
            let (sa, sc) = (a.max(-l.half) + gap, c.min(l.half) - gap);
            if sc - sa > 0.08 {
                let y = l.deck((sa + sc) * 0.5);
                let h = rn(q, 3, 0.028, 0.045);
                let lo = rloop([sa, sc], [z0 + gap, z0 + cw - gap], y - 0.012);
                let top = rloop([sa + 0.03, sc - 0.03], [z0 + gap + 0.03, z0 + cw - gap - 0.03], y + h);
                let tone = match rn(q, 4, 0.0, 1.0) { t if t < 0.2 => 1, t if t < 0.75 => 2, _ => 3 };
                loft(&mut k.stone[1], &lo, &top);
                face(&mut k.stone[tone], &top, sub(mean(&top), UP));
            }
            a = c;
            q += 1;
        }
    }
}

/// Ivy hanging down the front face from under the frieze, beside the
/// buttresses and the towers: a dark stem swaying as it falls, pale
/// five-lobed leaves either side of it, standing off the wall.
fn ivy(k: &mut Kit, l: &Lay, seed: u32) {
    let f = side(1.0, l.hw);
    let mut spots: Vec<f32> = Vec::new();
    for p in &l.piers {
        spots.push(p - BB * 0.5 - 0.22);
        spots.push(p + BB * 0.5 + 0.22);
    }
    spots.push(-l.half + TW + 0.35);
    spots.push(l.half - TW - 0.35);
    for (i, &x0) in spots.iter().enumerate() {
        let rn = |q: u32, n: u32, a: f32, c: f32| sh::range(seed ^ 0x1717, i as u32 * 256 + q, n, a, c);
        if rn(0, 9, 0.0, 1.0) < 0.1 {
            continue;
        }
        let len = rn(0, 1, 1.4, 3.0);
        let top = l.deck(x0) - D_FACE - 0.02;
        let phase = rn(0, 2, 0.0, 6.0);
        let stem: Vec<P2> = (0..=10)
            .map(|j| {
                let t = j as f32 / 10.0;
                [x0 + (t * 6.0 + phase).sin() * 0.07, top - len * t]
            })
            .collect();
        bar(&mut k.ink, &f.all(&stem), Z, &|t| 0.024 * (1.0 - t) + 0.008, [0.1, 0.112], false, false);
        let count = ((len / 0.1) * k.d).max(4.0) as u32;
        for q in 1..=count {
            let t = q as f32 / (count + 1) as f32;
            let s = t * 10.0;
            let (j, fr) = ((s.floor() as usize).min(9), s - s.floor());
            let p = [stem[j][0] + (stem[j + 1][0] - stem[j][0]) * fr, stem[j][1] + (stem[j + 1][1] - stem[j][1]) * fr];
            let sd = if q % 2 == 0 { 1.0 } else { -1.0 };
            let c = [p[0] + sd * rn(q, 1, 0.04, 0.09), p[1] + rn(q, 2, -0.03, 0.03)];
            let r = rn(q, 3, 0.09, 0.15) * (1.0 - 0.3 * t);
            let turn = -sh::PI * 0.5 + sd * rn(q, 4, 0.2, 0.8);
            let leaf: Vec<P2> = (0..10u32)
                .map(|j| {
                    let a = turn + j as f32 / 10.0 * sh::TAU;
                    let rr = r * if j % 2 == 1 { 0.55 } else if j == 0 { 1.25 } else { 1.0 };
                    [c[0] + rr * a.cos(), c[1] + rr * a.sin()]
                })
                .collect();
            let lift = 0.115 + (q % 3) as f32 * 0.006;
            slab(&mut k.leaf, &f, &leaf, [lift, lift + 0.012]);
            let tip = [c[0] + r * turn.cos(), c[1] + r * turn.sin()];
            stroke(&mut k.ink, &f.lift(lift + 0.013), [p[0], p[1]], tip, 0.006);
        }
    }
}

/// The plain arch bridge the asset was before column 200: an arch ring
/// swept from bank to bank, a deck, parapets, abutments and the columns
/// between arch and deck.
fn plain(v: &Values, _s: u32) -> Output {
    let (span, h, w) = (v.f("span"), v.f("height"), v.f("width"));
    let rise = h - 0.6;
    let arc: Vec<[f32; 3]> = (0..=32)
        .map(|i| {
            let t = i as f32 / 32.0;
            let x = (t - 0.5) * span;
            [x, rise * (1.0 - (2.0 * t - 1.0).powi(2)), 0.0]
        })
        .collect();
    let mut m = b::sweep(&arc, &b::rect(w, 0.5), true);
    let len = span + 4.0;
    geo::merge(&mut m, &sh::block([len, 0.5, w], [0.0, h - 0.5, 0.0]));
    for z in [-w * 0.5 + 0.15, w * 0.5 - 0.15] {
        geo::merge(&mut m, &sh::block([len, 0.8, 0.3], [0.0, h, z]));
    }
    for x in [-span * 0.5 - 1.0, span * 0.5 + 1.0] {
        geo::merge(&mut m, &sh::block([2.0, h - 0.5, w], [x, 0.0, 0.0]));
    }
    for i in 1..8 {
        let x = (i as f32 / 8.0 - 0.5) * span;
        let y = rise * (1.0 - (2.0 * x / span).powi(2));
        if h - 0.5 - y > 0.2 {
            geo::merge(&mut m, &sh::block([0.4, h - 0.5 - y, w * 0.9], [x, y, 0.0]));
        }
    }
    Output::Parts(vec![Part::new(m, v.color("color"))])
}

/// The bridge's highest point at the default height: the towers' finials.
pub const TOP: f32 = HEIGHT + T_OVER + 0.16 + SPIRE_T;

/// The bridge's plan for these values (unscaled: the default height's
/// metres) and the scale the height gives.
fn plan(v: &Values) -> (Lay, f32) {
    let s = (v.f("height") / HEIGHT).clamp(0.4, 3.5);
    // The span is capped so the arches stay under the deck at this height.
    let span = (v.f("span") / s).clamp(2.0, SPAN);
    let width = (v.f("width") / s).clamp(2.0, 10.0);
    let n = (v.f("arches").round() as u32).clamp(1, 7);
    (Lay::new(span, width, n), s)
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain(&Values::defaults(&PLAIN), seed);
    }
    let d = v.density().clamp(0.25, 1.0);
    let (l, s) = plan(v);
    let (stone, light) = (v.color("color"), v.color("light"));
    let mut k = Kit { d, ..Kit::default() };
    for (i, &xc) in l.arches.iter().enumerate() {
        soffit(&mut k, &l, xc, seed, i as u32);
    }
    for (j, sgn) in [1.0f32, -1.0].into_iter().enumerate() {
        // The hand's marks on the front; the back is coursed only.
        let marks = if j == 0 { 3 } else { 0 };
        faces(&mut k, &l, sgn, seed, marks);
        for (i, &xc) in l.arches.iter().enumerate() {
            voussoirs(&mut k, &l, xc, sgn, seed, i as u32 + 8 * j as u32, marks);
        }
        frieze(&mut k, &l, sgn);
        parapet(&mut k, &l, sgn, seed ^ j as u32, marks);
        for (i, &p) in l.piers.iter().enumerate() {
            buttress(&mut k, &l, p, sgn, seed, i as u32 + 16 * j as u32, marks);
        }
        for (i, out) in [-1.0f32, 1.0].into_iter().enumerate() {
            tower(&mut k, &l, out, sgn, seed, i as u32 + 2 * j as u32, marks);
        }
    }
    ends(&mut k, &l, seed);
    deck(&mut k, &l, seed);
    let hw = l.hw;
    for (i, &p) in l.piers.iter().enumerate() {
        let zo = hw + B_OUT + 0.65;
        plinth(&mut k, [p - PIER * 0.5 - 0.6, p + PIER * 0.5 + 0.6], [-zo, zo], [[p - PIER * 0.5, p + PIER * 0.5], [-hw, hw]], seed, i as u32);
    }
    let zo = hw + T_OUT + RAKE + 0.2;
    plinth(&mut k, [-l.half - RAKE - 0.2, -l.half + ABUT + 0.25], [-zo, zo], [[-l.half, -l.half + ABUT], [-hw, hw]], seed, 30);
    plinth(&mut k, [l.half - ABUT - 0.25, l.half + RAKE + 0.2], [-zo, zo], [[l.half - ABUT, l.half], [-hw, hw]], seed, 31);
    ivy(&mut k, &l, seed);
    let meshes = k.parts().map(|m| {
        let mut m = done(m);
        geo::transform(&mut m, [s; 3], [0.0; 3]);
        m
    });
    let [ink, s0, s1, s2, s3, slate, rub, lichen, leaf, glass, heart, ground] = meshes;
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
        Part::new(leaf, LEAF).material("stone"),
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
        let Some(a) = reg.get("roads-bridges") else { panic!("the asset is not in this build") };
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

    /// The bridge stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more, it stands on the
    /// ground, every part is sound and the painted parts carry their
    /// materials.
    #[test]
    fn the_bridge_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("roads-bridges: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 30_000 && th < 95_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(high.len(), PARTS, "a part is empty");
        assert_eq!(high.iter().filter(|p| p.surface.is_some()).count(), 7, "the painted parts");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= -1e-5), "under the ground");
            assert!(p.mesh.vertices.iter().all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-2), "a normal is not a unit");
        }
        for (i, p) in high.iter().enumerate() {
            let (a, c) = bounds(std::slice::from_ref(p));
            println!("  part {i} spans {a:?} to {c:?}");
        }
        let (lo, hi) = bounds(&high);
        assert!((hi[1] - TOP).abs() < 1e-3 && lo[1].abs() < 1e-4, "{} to {} high", lo[1], hi[1]);
        // The abutments' plinths reach furthest, out along the run and
        // either side.
        let half = ABUT + SPAN * ARCHES * 0.5 + PIER * (ARCHES - 1.0) * 0.5;
        let end = half + RAKE + 0.2;
        assert!((hi[0] - end).abs() < 0.01 && (lo[0] + end).abs() < 0.01, "the bridge spans {} to {}", lo[0], hi[0]);
        let side = WIDTH * 0.5 + PARA_T + T_OUT + RAKE + 0.2;
        assert!((hi[2] - side).abs() < 0.01 && (lo[2] + side).abs() < 0.01, "the bridge is {} to {} wide", lo[2], hi[2]);
    }

    /// The same seed makes the same bridge; another seed moves the hand's
    /// marks, never the shade, the glass or the bounds.
    #[test]
    fn the_seed_moves_the_hands_marks_only() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        // Part 5 is the deep shade, 9 to 11 the glass.
        for i in [5usize, 9, 10, 11] {
            assert_eq!(a[i].mesh, other[i].mesh, "part {i} moved with the seed");
        }
        for i in [0usize, 6, 7] {
            assert_ne!(a[i].mesh, other[i].mesh, "part {i} did not move with the seed");
        }
        let ((la, ha), (lo, ho)) = (bounds(&a), bounds(&other));
        for c in 0..3 {
            assert!((la[c] - lo[c]).abs() < 0.05 && (ha[c] - ho[c]).abs() < 0.05, "the bounds moved with the seed: {la:?} {ha:?} against {lo:?} {ho:?}");
        }
    }

    /// The height sizes the whole bridge, the arches and span its length,
    /// the width its breadth, and `photoreal` 1 gives the plain bridge back.
    #[test]
    fn the_bridge_is_laid_out_as_asked() {
        let tall = made(&[("height", HEIGHT * 1.5)], 1, 1.0);
        let (lo, hi) = bounds(&tall);
        assert!((hi[1] - TOP * 1.5).abs() < 3e-3 && lo[1].abs() < 1e-4, "{} high", hi[1]);
        let base = bounds(&made(&[], 1, 1.0)).1[0];
        let four = bounds(&made(&[("arches", 4.0)], 1, 1.0)).1[0];
        assert!((four - base - (SPAN + PIER) * 0.5).abs() < 0.01, "a fourth arch reaches {four} against {base}");
        let wide = bounds(&made(&[("width", WIDTH + 2.0)], 1, 1.0)).1[2];
        let narrow = bounds(&made(&[], 1, 1.0)).1[2];
        assert!((wide - narrow - 1.0).abs() < 0.01, "a wider deck reaches {wide} against {narrow}");
        // Each arch keeps its crown, its ring and its hood under the
        // frieze, at every count.
        for n in 1..=7u32 {
            for span in [2.0f32, SPAN] {
                let l = Lay::new(span, WIDTH, n);
                let wh = span + 2.0 * (RING + 0.05);
                let (_, rise) = pointed(wh, (K * span + RING + 0.05) / wh, 16);
                for &xc in &l.arches {
                    assert!(Y_SPR + rise + 0.1 < l.deck(xc) - D_FACE, "{n} arches of {span} m: the hood at {} over the face's top {}", Y_SPR + rise, l.deck(xc) - D_FACE);
                }
            }
        }
        let p = made(&[("photoreal", 1.0)], 1, 1.0);
        assert_eq!(p.len(), 1, "the plain bridge's parts");
        assert!(p.iter().all(|x| x.surface.is_none()) && count(&p) > 100);
    }

    /// The glass glows in the lancets and the keystones, all of it in front
    /// of a face, over the plinths and under the deck's parapets' tops.
    #[test]
    fn the_glass_glows_in_the_lancets_and_keystones() {
        let parts = made(&[], 1, 1.0);
        for i in [9usize, 10] {
            assert!(parts[i].surface.is_some(), "part {i} of the glass is not painted");
            for v in &parts[i].mesh.vertices {
                assert!(v[1] > Y_PLINTH + 0.5 && v[1] < HEIGHT + T_OVER, "glass at height {}", v[1]);
            }
        }
        const _: () = assert!(Y_T1 < Y_PLINTH && Y_PLINTH < Y_SPR && Y_SPR < B_SET && B_SET < B_UP && D_CORNICE < D_ARCADE && D_ARCADE < D_LOW && D_LOW < D_FACE);
        const _: () = assert!(P_RAIL < P_SPRING && P_SPRING < P_COPE && P_COPE < P_TOP && P_TOP < P_POST && P_POST < B_OVER && B_OVER < T_OVER && B_OUT2 < B_OUT && B_OUT < T_OUT);
    }
}
