// evani-block mod: feature = "architecture-ruined-arches"
//! Ruined arches, Gothic Hand-Drawn (architecture-ruined-arches; Evani.commons
//! column 196): a free-standing ruined Gothic arch, as its reference draws it.
//! The arch runs along x, its front to +z, the opening's middle on the origin.
//!
//! From the ground up, each of its two piers: a stepped plinth of big
//! chamfered blocks under a sloped weathering; a body of coursed ashlar, two
//! stones to a course, with a pair of slim round shafts on its front beside
//! the opening (each on a moulded base, under a small bell capital); a
//! capital band with a blind cusped arcade on its front and its inner face;
//! and a chamfered impost slab. On the imposts a drop-pointed arch of two
//! orders: an inner ring of wedge voussoirs, a roll moulding in the step, an
//! outer ring of voussoirs whose joints break with the inner's, and a hood
//! mould over it ending on a stop. Over the left pier a wedge of coursed
//! wall fills the spandrel, its top ragged where stones have fallen. The
//! right half of the arch is broken: below its crown the ring ends in a
//! snapped stone and rough lumps, a gap, then a short stub of tilted
//! voussoirs on the right impost; the right pier has lost stones from its
//! outer side. Fallen voussoirs, blocks and rubble lie at the piers' feet,
//! and ivy (lobed leaves on wandering stems) hangs down the left pier's
//! corner, over the wall's top and from the right pier's broken side.
//!
//! The style is in the shapes and the tones, as the library's other Gothic
//! pieces (the wall, column 175; the columns, column 197): every block is a
//! real chamfered stone, so the engine's ink outline finds each joint; the
//! stone is laid in four near tones of one cold grey (the undersides, the
//! faces, the mouldings and chamfers, the lit tops), with the hand's marks
//! as thin geometry: pen strokes, pale scratches and lit arrises, cracks,
//! pale lichen at the plinths, ink veins on the ivy's pale leaves.
//!
//! Written fresh for Evani.Dev. The arch is struck with compasses from its
//! springing line (two centres inside the span, a drop arch); the voussoirs
//! are cut radially between its intrados and extrados. The frame, bar,
//! stroke, arch, niche and hand-mark helpers are this library's Gothic
//! columns' (column 197), copied so each module stands alone.
//!
//! `photoreal` 1 gives the plain round ruined arch (the asset before this
//! column) at its own defaults instead.

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, ParamSpec as P, Part, Values, build as b, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the piers' height to their imposts' top, where the arch
/// springs (m), the opening between them (m), how much of the arch's right
/// half has fallen and how much ivy grows on it.
pub const HEIGHT: f32 = 4.5;
pub const SPAN: f32 = 2.8;
pub const BROKEN: f32 = 0.4;
pub const IVY: f32 = 1.0;
/// The stone's colour (linear).
pub const COLOR: V3 = [0.15, 0.152, 0.168];

pub const PARAMS: [P; 6] = [
    P::num("height", HEIGHT, 2.0, 12.0).unit("m").describe("The piers' height to the top of their imposts, where the arch springs (m)"),
    P::num("span", SPAN, 1.5, 8.0).unit("m").describe("The opening between the piers (m, at the default height)"),
    P::num("broken", BROKEN, 0.0, 0.8).describe("How much of the arch's right half has fallen (0 whole .. 0.8 mostly gone)"),
    P::num("ivy", IVY, 0.0, 2.0).describe("How much ivy grows on the ruin (0 none, 1 the reference's, 2 twice as much)"),
    P::color("color", COLOR).describe("Stone colour"),
    P::num("photoreal", 0.0, 0.0, 1.0).step(1.0).describe("1: the plain round ruined arch (its own defaults) instead of the Gothic drawing"),
];

/// The plain ruined arch's own params (the asset before column 196).
const PLAIN: [P; 4] = [P::num("span", 4.0, 2.0, 8.0), P::num("height", 4.5, 2.5, 9.0), P::num("broken", 0.35, 0.0, 0.8), P::color("color", [0.55, 0.52, 0.46])];

/// The deep shade inside the blind arcades, the ink of pen strokes, cracks
/// and veins, and the pale lichen.
const SLATE: V3 = [0.018, 0.021, 0.029];
const INK: V3 = [0.008, 0.009, 0.014];
const LICHEN: V3 = [0.44, 0.48, 0.58];
/// The stone's four tones over its colour (the undersides, the faces, the
/// mouldings and chamfers, the lit tops), the pale rubbed strokes, the ivy's
/// leaves and its stems.
const STONES: [f32; 4] = [0.6, 1.0, 1.2, 1.9];
const RUBBED: f32 = 4.0;
const LEAF: f32 = 2.6;
const STEM: f32 = 0.45;
/// How far a pen stroke or a painted patch stands off its face (m).
const LIFT: f32 = 0.003;
/// The layout's own seed: the stones, the break and the rubble keep their
/// places whatever the asset's seed (it moves only the hand's marks).
const LAYOUT: u32 = 0x5a17_c0de;

/// A pier's half width (x) and half depth (z); its plinth's two courses
/// (foot, top, half width, half depth); the weathering's top, the body's top
/// (the shafts' capitals), the capital band's top and half sizes, the
/// impost's foot and half sizes. The impost's top is the springing.
const PIER_X: f32 = 0.66;
const PIER_Z: f32 = 0.56;
const PLINTH: [[f32; 4]; 2] = [[0.0, 0.52, 0.92, 0.8], [0.52, 1.06, 0.82, 0.7]];
const WEATHER: f32 = 1.22;
const BODY_TOP: f32 = 3.85;
const CAP_TOP: f32 = 4.25;
const CAP_X: f32 = 0.71;
const CAP_Z: f32 = 0.62;
const IMPOST_LO: f32 = 4.33;
const IMPOST_X: f32 = 0.84;
const IMPOST_Z: f32 = 0.72;
/// The body's courses.
const BODY_COURSES: u32 = 6;
/// The arch: its arcs' radius over the span (under 1: a drop arch), the
/// inner order's radial depth and half thickness, the outer order's outer
/// radius (over the intrados) and half thickness, the hood mould's width
/// and how far it stands out, the roll's radius; the stones in each half of
/// the inner and the outer order.
const DROP: f32 = 0.8;
const INNER: f32 = 0.48;
const INNER_Z: f32 = 0.4;
const OUTER: f32 = 0.86;
const OUTER_Z: f32 = 0.52;
const HOOD_W: f32 = 0.13;
const HOOD_Z: f32 = 0.64;
const ROLL: f32 = 0.075;
const N_IN: u32 = 9;
const N_OUT: u32 = 8;
/// Where the right half's gap starts, up from the springing (0) to the
/// crown (1); `broken` sets how far up it runs.
const GAP_FROM: f32 = 0.17;
/// The spandrel wall's course height and its ragged top's two highest
/// courses' inner ends (m from the opening's middle).
const COURSE: f32 = 0.44;
const WALL_COURSES: u32 = 8;
/// A block's chamfer (m): the groove each joint shows.
const CHAMFER: f32 = 0.03;
const UP: V3 = [0.0, 1.0, 0.0];
const X: V3 = [1.0, 0.0, 0.0];
const NX: V3 = [-1.0, 0.0, 0.0];
const Z: V3 = [0.0, 0.0, 1.0];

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

/// The meshes the ruin is laid into, by tone.
#[derive(Default)]
struct Kit {
    /// Dark ink: pen strokes, cracks and the ivy's veins.
    ink: MeshBuilder,
    /// The stone in its four tones: undersides, faces, mouldings, lit tops.
    stone: [MeshBuilder; 4],
    /// The deep shade inside the blind arcades.
    slate: MeshBuilder,
    /// Pale rubbed strokes on the stone.
    rub: MeshBuilder,
    /// Pale lichen.
    lichen: MeshBuilder,
    /// The ivy's leaves and its stems.
    leaf: MeshBuilder,
    stem: MeshBuilder,
    /// Loose rubble, in the faces' tone and the mouldings'.
    loose: [Mesh; 2],
    /// The mesh density and the hand's seed.
    d: f32,
    seed: u32,
}

/// How many meshes the ruin is laid into.
const PARTS: usize = 10;

/// The key light's heading (from +x towards +z): the side of a round shaft
/// that takes a pale line.
const LIT: f32 = 1.95;

/// A number for the layout (never the asset's seed).
fn lay(i: u32, k: u32, a: f32, c: f32) -> f32 {
    sh::range(LAYOUT, i, k, a, c)
}

/// An outline's signed area (positive: anticlockwise).
fn area(p: &[P2]) -> f32 {
    let n = p.len();
    (0..n).map(|i| p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1]).sum::<f32>() * 0.5
}

/// An anticlockwise outline moved in by `c` along each of its edges.
fn inset(p: &[P2], c: f32) -> Vec<P2> {
    let n = p.len();
    let inward = |s: P2, e: P2| {
        let (dx, dy) = (e[0] - s[0], e[1] - s[1]);
        let l = (dx * dx + dy * dy).sqrt().max(1e-6);
        [-dy / l, dx / l]
    };
    (0..n)
        .map(|i| {
            let (a, o, z) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
            let (n0, n1) = (inward(a, o), inward(o, z));
            let k = c / (1.0 + n0[0] * n1[0] + n0[1] * n1[1]).max(0.3);
            [o[0] + (n0[0] + n1[0]) * k, o[1] + (n0[1] + n1[1]) * k]
        })
        .collect()
}

/// A stone: the outline `poly` (either way round) on the x-y plane, from
/// z = `z[0]` to `z[1]`, the edges round both its faces chamfered by `c`,
/// each point put through `xf` (a fallen stone's tumble). Its faces are in
/// `tone`, its tops lit, its undersides shaded, its chamfers the mouldings'
/// tone, so every joint reads as a groove.
fn prism(k: &mut Kit, poly: &[P2], z: P2, c: f32, tone: usize, xf: &dyn Fn(V3) -> V3) {
    if poly.len() < 3 || z[1] - z[0] < 1e-3 {
        return;
    }
    let mut p = poly.to_vec();
    if area(&p) < 0.0 {
        p.reverse();
    }
    let c = c.min((z[1] - z[0]) * 0.3);
    let q = inset(&p, c);
    let at = |s: &[P2], zz: f32| -> Vec<V3> { s.iter().map(|v| xf([v[0], v[1], zz])).collect() };
    let loops = [at(&q, z[0]), at(&p, z[0] + c), at(&p, z[1] - c), at(&q, z[1])];
    let mid = mul(add(mean(&loops[1]), mean(&loops[2])), 0.5);
    let n = p.len();
    for band in 0..3 {
        for i in 0..n {
            let j = (i + 1) % n;
            let (dx, dy) = (p[j][0] - p[i][0], p[j][1] - p[i][1]);
            let l = (dx * dx + dy * dy).sqrt();
            if l < 1e-5 {
                continue;
            }
            // Out of the outline across this edge: its rise.
            let oy = -dx / l;
            let t = if oy > 0.6 {
                3
            } else if oy < -0.6 {
                0
            } else if band == 1 {
                tone
            } else {
                2
            };
            let quad = [loops[band][i], loops[band][j], loops[band + 1][j], loops[band + 1][i]];
            face(&mut k.stone[t], &quad, mid);
        }
    }
    face(&mut k.stone[tone], &loops[0], mid);
    face(&mut k.stone[tone], &loops[3], mid);
}

/// No tumble.
fn still(p: V3) -> V3 {
    p
}

/// The outline `p` with its points nudged by up to `j` (m) for the hand-cut
/// look, never below the ground.
fn rough(p: &[P2], id: u32, j: f32) -> Vec<P2> {
    p.iter()
        .enumerate()
        .map(|(i, v)| [v[0] + lay(id, i as u32 * 2, -j, j), (v[1] + lay(id, i as u32 * 2 + 1, -j, j)).max(0.0)])
        .collect()
}

/// The outline `p` with its corner `i` knocked off, `cut` (m) along each of
/// its two edges: a chipped arris.
fn chip(p: &[P2], i: usize, cut: f32) -> Vec<P2> {
    let n = p.len();
    let mut out = Vec::with_capacity(n + 1);
    for (q, v) in p.iter().enumerate() {
        if q == i % n {
            // Towards the previous corner first, then the next.
            for o in [p[(q + n - 1) % n], p[(q + 1) % n]] {
                let (dx, dy) = (o[0] - v[0], o[1] - v[1]);
                let l = (dx * dx + dy * dy).sqrt().max(1e-6);
                let t = (cut / l).min(0.4);
                out.push([v[0] + dx * t, v[1] + dy * t]);
            }
        } else {
            out.push(*v);
        }
    }
    out
}

/// The hand's marks on a stone's face, frame `f` on the face's middle and
/// `half` its half size: a lit arris under its top, pen strokes and
/// scratches, and now and then a crack.
fn marks(k: &mut Kit, f: &Frame, half: P2, id: u32) {
    let [hu, hv] = half;
    if hu < 0.08 || hv < 0.08 {
        return;
    }
    let s = k.seed;
    edge(k, f, [-hu + 0.03, hu - 0.03], hv - 0.022, s, id);
    pen(k, f, [-hu + 0.035, hu - 0.035, -hv + 0.035, hv - 0.035], 10, s, id);
    if sh::range(s ^ 0x3c1, id, 1, 0.0, 1.0) < 0.2 {
        let u = sh::range(s ^ 0x3c1, id, 2, -hu + 0.05, hu - 0.05);
        crack(k, f, [u, hv - 0.03], hv * 1.4, [-hu + 0.03, hu - 0.03], s, id);
    }
}

/// A squared stone from `x[0]` to `x[1]`, `y[0]` to `y[1]` and `z[0]` to
/// `z[1]`, cut by hand (nudged corners, now and then a chipped one, its face
/// a little proud or sunk), its front marked; `left` marks its left end
/// too. Its id seeds its cut.
fn ashlar(k: &mut Kit, x: P2, y: P2, z: P2, id: u32, left: bool) {
    let mut p = rough(&[[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]], id, 0.012);
    if lay(id, 20, 0.0, 1.0) < 0.3 && y[0] > 0.01 {
        p = chip(&p, lay(id, 21, 0.0, 3.99) as usize, lay(id, 22, 0.05, 0.12));
    }
    let front = z[1] + lay(id, 23, -0.015, 0.02);
    let tone = if lay(id, 24, 0.0, 1.0) < 0.25 { 2 } else { 1 };
    prism(k, &p, [z[0], front], CHAMFER, tone, &still);
    let (cx, cy) = ((x[0] + x[1]) * 0.5, (y[0] + y[1]) * 0.5);
    let half = [(x[1] - x[0]) * 0.5 - 0.02, (y[1] - y[0]) * 0.5 - 0.02];
    marks(k, &Frame { o: [cx, cy, front], u: X, v: UP, n: Z }, half, id);
    if left {
        let f = Frame::upright([x[0] - 0.004, cy, (z[0] + front) * 0.5], NX);
        marks(k, &f, [(front - z[0]) * 0.5 - 0.02, half[1]], id + 7919);
    }
}

/// A round shaft on `c`, radius `r`, from its foot `c` up to `top`: a moulded
/// base, the shaft, a small bell capital, a drum joint and a pale line down
/// its lit side.
fn shaft(k: &mut Kit, c: V3, r: f32, top: f32, id: u32) {
    let sides = steps(12, k.d).max(8);
    let phase = LIT - sh::PI / sides as f32;
    let h = top - c[1];
    let foot = [[r + 0.065, 0.0], [r + 0.065, 0.08], [r + 0.085, 0.11], [r + 0.06, 0.15], [r + 0.025, 0.18], [r + 0.035, 0.2], [r, 0.24]];
    lathe(&mut k.stone[3], c, sides, phase, &foot, false);
    lathe(&mut k.stone[2], c, sides, phase, &[[r, 0.24], [r, h - 0.2]], false);
    let cap = [[r, h - 0.2], [r + 0.03, h - 0.17], [r + 0.03, h - 0.13], [r, h - 0.11], [r + 0.065, h - 0.02], [r + 0.065, h]];
    lathe(&mut k.stone[3], c, sides, phase, &cap, true);
    let y = lay(id, 1, 0.9, h - 0.6);
    lathe(&mut k.ink, c, sides, phase, &[[r + 0.0025, y], [r + 0.0025, y + 0.009]], false);
    let s = k.seed;
    shine(k, c, r, sides, [0.3, h - 0.25], s, id);
}

/// A row of `count` blind cusped arches across a face (frame `g`, `width`
/// wide), springing at `spring`, their sill at `foot`.
fn arcade(k: &mut Kit, g: &Frame, width: f32, count: u32, spring: f32, foot: f32) {
    let n = steps(10, k.d);
    let w = width / count as f32 - 0.07;
    for q in 0..count {
        let u = (q as f32 + 0.5) / count as f32 * width - width * 0.5;
        let f = Frame { o: add(g.o, mul(g.u, u)), ..*g };
        niche(k, &f, [w, 0.75], spring, foot, n);
    }
}

/// A pier on `xc`, its opening on the `inner` side (+1: to its right); `ruin`
/// takes stones out of its outer side (the right pier).
fn pier(k: &mut Kit, xc: f32, inner: f32, ruin: bool, id: u32) {
    let left_end = |x0: f32| (x0 - (xc - PIER_X)).abs() < 0.05;
    // The plinth: three stones a course below, two above, lichen at the foot.
    for (c, pl) in PLINTH.iter().enumerate() {
        let [y0, y1, hx, hz] = *pl;
        let n = 3 - c as u32;
        let mut cuts = vec![xc - hx];
        for q in 1..n {
            cuts.push(xc - hx + 2.0 * hx * q as f32 / n as f32 + lay(id * 8 + c as u32, q, -0.12, 0.12));
        }
        cuts.push(xc + hx);
        for (q, w) in cuts.windows(2).enumerate() {
            let sid = id * 1000 + c as u32 * 10 + q as u32;
            ashlar(k, [w[0], w[1]], [y0, y1], [-hz, hz], sid, q == 0);
            if c == 0 {
                let f = Frame { o: [(w[0] + w[1]) * 0.5, 0.0, hz + 0.004], u: X, v: UP, n: Z };
                let hw = (w[1] - w[0]) * 0.5 - 0.04;
                let s = k.seed;
                lichen(k, &f, [-hw, hw, 0.03, 0.3], s, sid);
            }
        }
    }
    // The weathering: a lit slope from the plinth in to the body.
    let ring = |hx: f32, hz: f32, y: f32| vec![[xc - hx, y, -hz], [xc + hx, y, -hz], [xc + hx, y, hz], [xc - hx, y, hz]];
    let (pl, ph) = (PLINTH[1][2], PLINTH[1][3]);
    loft(&mut k.stone[3], &ring(pl, ph, PLINTH[1][1]), &ring(PIER_X, PIER_Z, WEATHER));
    // The body: two stones a course, the joint moving course by course.
    let ch = (BODY_TOP - WEATHER) / BODY_COURSES as f32;
    for c in 0..BODY_COURSES {
        let (y0, y1) = (WEATHER + c as f32 * ch, WEATHER + (c + 1) as f32 * ch);
        let cut = xc + if c % 2 == 0 { 0.2 } else { -0.22 } * inner + lay(id * 16 + c, 1, -0.06, 0.06);
        let sid = id * 1000 + 100 + c * 10;
        for (q, (a, b)) in [(xc - PIER_X, cut), (cut, xc + PIER_X)].into_iter().enumerate() {
            let outer = (q == 0) == (inner > 0.0);
            let (mut a, mut b, mut z) = (a, b, [-PIER_Z, PIER_Z]);
            if ruin && outer && (2..=4).contains(&c) {
                // The broken side: a stone gone, those round it broken back.
                let back = [0.18, 0.4, 0.3][(c - 2) as usize];
                if inner < 0.0 {
                    b -= back;
                } else {
                    a += back;
                }
                if c == 3 {
                    // Only a smaller stone, deep in the gap.
                    z = [-PIER_Z + 0.12, PIER_Z - 0.16];
                }
            }
            ashlar(k, [a, b], [y0, y1], z, sid + q as u32, left_end(a));
        }
    }
    // The pair of shafts on the front, beside the opening.
    for (q, off) in [0.17f32, 0.42].into_iter().enumerate() {
        shaft(k, [xc + inner * (PIER_X - off), WEATHER, PIER_Z + 0.05], 0.085, BODY_TOP, id * 10 + q as u32);
    }
    // The capital band, a lit astragal under it, blind arcades on its front
    // and on its inner face.
    ashlar(k, [xc - CAP_X, xc + CAP_X], [BODY_TOP + 0.05, CAP_TOP], [-CAP_Z, CAP_Z], id * 1000 + 500, true);
    let astragal = [[xc - CAP_X - 0.03, BODY_TOP], [xc + CAP_X + 0.03, BODY_TOP], [xc + CAP_X + 0.03, BODY_TOP + 0.06], [xc - CAP_X - 0.03, BODY_TOP + 0.06]];
    prism(k, &astragal, [-CAP_Z - 0.03, CAP_Z + 0.03], 0.015, 2, &still);
    let (spring, foot) = (BODY_TOP + 0.15, BODY_TOP + 0.1);
    arcade(k, &Frame::upright([xc, 0.0, CAP_Z + 0.02], Z), CAP_X * 2.0 - 0.1, 3, spring, foot);
    let n = if inner > 0.0 { X } else { NX };
    arcade(k, &Frame::upright([xc + inner * (CAP_X + 0.02), 0.0, 0.0], n), CAP_Z * 2.0 - 0.1, 3, spring, foot);
    // The impost: a chamfered bed under a slab.
    let bed = [[xc - IMPOST_X + 0.1, CAP_TOP], [xc + IMPOST_X - 0.1, CAP_TOP], [xc + IMPOST_X, IMPOST_LO], [xc - IMPOST_X, IMPOST_LO]];
    prism(k, &bed, [-IMPOST_Z + 0.08, IMPOST_Z - 0.02], 0.012, 2, &still);
    ashlar(k, [xc - IMPOST_X, xc + IMPOST_X], [IMPOST_LO, HEIGHT], [-IMPOST_Z, IMPOST_Z], id * 1000 + 600, true);
}

/// The arch's geometry: half the span, the arcs' radius and the distance of
/// each arc's centre from the middle (on the far side).
#[derive(Clone, Copy)]
struct Arc {
    half: f32,
    r: f32,
    cx: f32,
}

impl Arc {
    fn new(half: f32) -> Self {
        let r = DROP * 2.0 * half;
        Self { half, r, cx: r - half }
    }

    /// The point `out` (m) beyond the intrados, `t` of the way from the
    /// springing (0) to the crown (1), on the left half (`side` -1) or the
    /// right (+1).
    fn at(&self, out: f32, t: f32, side: f32) -> P2 {
        let rr = self.r + out;
        let top = (-self.cx / rr).clamp(-1.0, 1.0).acos();
        let a = sh::PI + (top - sh::PI) * t;
        [-side * (self.cx + rr * a.cos()), HEIGHT + rr * a.sin()]
    }

    /// The curve `out` beyond the intrados from `t[0]` to `t[1]`, `n` steps.
    fn curve(&self, out: f32, t: P2, side: f32, n: u32) -> Vec<P2> {
        (0..=n).map(|i| self.at(out, t[0] + (t[1] - t[0]) * i as f32 / n as f32, side)).collect()
    }

    /// Where the curve `out` beyond the intrados is at height `y` on the left
    /// half.
    fn x_at(&self, out: f32, y: f32) -> f32 {
        let (rr, h) = (self.r + out, y - HEIGHT);
        self.cx - (rr * rr - h * h).max(0.0).sqrt()
    }
}

/// Where the right half's gap is: from `t[0]` to `t[1]` up from the springing
/// (none when nothing has fallen).
fn gap(broken: f32) -> P2 {
    [GAP_FROM, GAP_FROM + broken * 0.6]
}

/// One order of voussoirs: `n` stones a half from `out[0]` to `out[1]` beyond
/// the intrados, from z = `z[0]` to `z[1]`; the right half's `gap` left out,
/// its stub's top stone pushed off its bed; `id` seeds their cut.
fn order(k: &mut Kit, a: &Arc, n: u32, out: P2, z: P2, gap: P2, id: u32) {
    let broke = gap[1] - gap[0] > 0.02;
    // The stub's top stone: the last whose middle is under the gap.
    let stub_top = (0..n).filter(|j| (*j as f32 + 0.5) / (n as f32) < gap[0]).max().unwrap_or(0);
    for side in [-1.0f32, 1.0] {
        let right = side > 0.0;
        for j in 0..n {
            let (t0, t1) = (j as f32 / n as f32, (j + 1) as f32 / n as f32);
            let tm = (t0 + t1) * 0.5;
            if right && broke && tm > gap[0] && tm < gap[1] {
                continue;
            }
            let sid = id * 100 + j + if right { 50 } else { 0 };
            let corners = [a.at(out[0], t0, side), a.at(out[0], t1, side), a.at(out[1], t1, side), a.at(out[1], t0, side)];
            let mut p = rough(&corners, sid, 0.01);
            let mut zz = [z[0], z[1] + lay(sid, 30, -0.012, 0.018)];
            if right && broke && j == stub_top && j > 0 {
                // The stub's top stone leans out, pushed off its bed.
                let pivot = a.at(out[1], t0, side);
                let (c, s) = ((-0.12f32).cos(), (-0.12f32).sin());
                p = p
                    .iter()
                    .map(|v| {
                        let (dx, dy) = (v[0] - pivot[0], v[1] - pivot[1]);
                        [pivot[0] + dx * c - dy * s + 0.03, pivot[1] + dx * s + dy * c]
                    })
                    .collect();
                zz = [zz[0] + 0.05, zz[1] + 0.05];
            }
            if lay(sid, 31, 0.0, 1.0) < 0.25 {
                p = chip(&p, lay(sid, 32, 0.0, 3.99) as usize, lay(sid, 33, 0.04, 0.09));
            }
            prism(k, &p, zz, CHAMFER, if lay(sid, 34, 0.0, 1.0) < 0.3 { 2 } else { 1 }, &still);
            // The hand's marks on its face, square to its joints.
            let (i0, i1) = (corners[0], corners[1]);
            let (dx, dy) = (i1[0] - i0[0], i1[1] - i0[1]);
            let l = (dx * dx + dy * dy).sqrt().max(1e-6);
            let u = [dx / l, dy / l, 0.0];
            let mid = mean(&corners.map(|c| [c[0], c[1], 0.0]));
            let f = Frame { o: [mid[0], mid[1], zz[1]], u, v: cross(Z, u), n: Z };
            marks(k, &f, [l * 0.5 - 0.03, (out[1] - out[0]) * 0.5 - 0.03], sid);
        }
    }
}

/// A round moulding of radius `r` along `pts`, its ends closed.
fn tube(m: &mut MeshBuilder, pts: &[V3], r: f32, sides: u32) {
    let k = pts.len();
    if k < 2 {
        return;
    }
    let base = m.mesh.vertices.len() as u32;
    let tangent = |i: usize| normalize(sub(pts[(i + 1).min(k - 1)], pts[i.saturating_sub(1)]));
    let mut rings: Vec<Vec<V3>> = Vec::with_capacity(k);
    for (i, p) in pts.iter().enumerate() {
        let t = tangent(i);
        let a = normalize(cross(t, Z));
        let c = cross(a, t);
        let mut ring = Vec::with_capacity(sides as usize);
        for s in 0..sides {
            let th = s as f32 / sides as f32 * sh::TAU;
            let n = add(mul(a, th.cos()), mul(c, th.sin()));
            let q = add(*p, mul(n, r));
            m.vertex(q, n);
            ring.push(q);
        }
        rings.push(ring);
    }
    for i in 0..k as u32 - 1 {
        let (p, q) = (base + i * sides, base + (i + 1) * sides);
        for s in 0..sides {
            let s1 = (s + 1) % sides;
            m.quad(p + s, p + s1, q + s1, q + s);
        }
    }
    face(m, &rings[0], add(pts[0], tangent(0)));
    face(m, &rings[k - 1], sub(pts[k - 1], tangent(k - 1)));
}

/// The arch: its inner and outer orders, the roll between them, the hood
/// mould with its stop, and the snapped end of its right half.
fn ring_arch(k: &mut Kit, a: &Arc, broken: f32) {
    let g = gap(broken);
    let broke = g[1] - g[0] > 0.02;
    order(k, a, N_IN, [0.0, INNER], [-INNER_Z, INNER_Z], g, 1);
    order(k, a, N_OUT, [INNER - 0.02, OUTER], [-OUTER_Z, OUTER_Z], g, 2);
    // The roll in the step and the hood: whole on the left, broken on the
    // right where the stones are gone.
    let n = steps(28, k.d);
    // (side, from, to, with its hood): the stub on the right impost keeps
    // only the foot of its roll, under its first stone.
    let mut runs = vec![(-1.0f32, [0.0f32, 1.0f32], true)];
    if broke {
        runs.push((1.0, [g[1] + 0.03, 1.0], true));
        runs.push((1.0, [0.0, 0.5 / N_IN as f32], false));
    } else {
        runs.push((1.0, [0.0, 1.0], true));
    }
    let sides = steps(8, k.d).max(6);
    for (side, t, hooded) in runs {
        let span_n = ((n as f32 * (t[1] - t[0])).round() as u32).max(2);
        let roll: Vec<V3> = a.curve(INNER, t, side, span_n).iter().map(|p| [p[0], p[1], INNER_Z + ROLL * 0.7]).collect();
        tube(&mut k.stone[2], &roll, ROLL, sides);
        let back: Vec<V3> = roll.iter().map(|p| [p[0], p[1], -p[2]]).collect();
        tube(&mut k.stone[2], &back, ROLL, sides);
        if !hooded {
            continue;
        }
        let hood: Vec<V3> = a.curve(OUTER + HOOD_W * 0.5 - 0.03, t, side, span_n).iter().map(|p| [p[0], p[1], 0.0]).collect();
        bar(&mut k.stone[2], &hood, Z, &|_| HOOD_W, [OUTER_Z - 0.03, HOOD_Z], false, false);
        let lit: Vec<V3> = a.curve(OUTER + HOOD_W - 0.04, t, side, span_n).iter().map(|p| [p[0], p[1], 0.0]).collect();
        strip(&mut k.rub, &lit, Z, 0.012, [HOOD_Z, HOOD_Z + 0.004], false, false);
    }
    // The hood's stop on the left springing.
    let s = a.at(OUTER + HOOD_W * 0.5 - 0.03, 0.0, -1.0);
    let stop = rough(&[[s[0] - 0.1, HEIGHT - 0.24], [s[0] + 0.1, HEIGHT - 0.24], [s[0] + 0.1, HEIGHT + 0.06], [s[0] - 0.1, HEIGHT + 0.06]], 9001, 0.01);
    prism(k, &stop, [OUTER_Z - 0.03, HOOD_Z + 0.03], 0.02, 2, &still);
    if !broke {
        return;
    }
    // The snapped end: a broken piece of the next stone down hangs from the
    // last whole one, rough lumps on its break.
    let t1 = (g[1] * N_IN as f32).ceil() / N_IN as f32;
    let t0 = t1 - 1.0 / N_IN as f32;
    let piece = rough(&[a.at(0.02, t1, 1.0), a.at(INNER - 0.04, t1, 1.0), a.at(INNER - 0.1, t0 + (t1 - t0) * 0.35, 1.0), a.at(0.12, t0 + (t1 - t0) * 0.6, 1.0)], 9100, 0.02);
    prism(k, &piece, [-INNER_Z + 0.08, INNER_Z - 0.03], CHAMFER, 1, &still);
    for q in 0..3u32 {
        let p = a.at(lay(9200, q, 0.05, INNER), t0 + (t1 - t0) * lay(9200, q + 8, 0.3, 0.7), 1.0);
        let mut rk = sh::rock([0.2, 0.16, 0.22], LAYOUT ^ (q * 77), 0.7, true);
        geo::transform(&mut rk, [1.0; 3], [p[0], p[1] - 0.08, lay(9200, q + 16, -0.3, 0.3)]);
        geo::merge(&mut k.loose[q as usize % 2], &rk);
    }
}

/// The spandrel over the left pier: coursed wall from the pier's outer side
/// to the arch's outer order, its top ragged where stones have fallen.
fn spandrel(k: &mut Kit, a: &Arc) {
    // How far in each course starts (the outer stones fallen from the top
    // down) and, at the top, where it stops (m from the middle).
    const IN_FROM: [f32; WALL_COURSES as usize] = [0.0, 0.0, 0.0, 0.03, 0.08, 0.2, 0.38, 0.62];
    const STOP: [f32; WALL_COURSES as usize] = [9.0, 9.0, 9.0, 9.0, 9.0, 9.0, -0.95, -1.2];
    let xo = -(a.half + 2.0 * PIER_X);
    let sc = a.half / (SPAN * 0.5);
    for c in 0..WALL_COURSES {
        let (y0, y1) = (HEIGHT + c as f32 * COURSE, HEIGHT + (c + 1) as f32 * COURSE);
        let start = xo + IN_FROM[c as usize];
        let stop = STOP[c as usize] * sc;
        let (e0, e1) = (a.x_at(OUTER - 0.02, y0).min(stop), a.x_at(OUTER - 0.02, y1).min(stop));
        let end = e0.min(e1);
        let top = c + 1 == WALL_COURSES;
        let (mut x, mut q) = (start, 0u32);
        while x < end - 0.12 && q < 12 {
            let sid = 5000 + c * 20 + q;
            let len = lay(sid, 1, 0.42, 0.74);
            let last = x + len > end - 0.3;
            // The top course's stones tipped and broken.
            let y_top = if top { [y1 - lay(sid, 2, 0.0, 0.14), y1 - lay(sid, 3, 0.0, 0.14)] } else { [y1, y1] };
            if last {
                let p = rough(&[[x, y0], [e0, y0], [e1, y_top[1]], [x, y_top[0]]], sid, 0.01);
                prism(k, &p, [-OUTER_Z, OUTER_Z + lay(sid, 4, -0.012, 0.015)], CHAMFER, 1, &still);
                let hw = ((end - x) * 0.5 - 0.03).max(0.0);
                marks(k, &Frame { o: [x + hw + 0.03, (y0 + y1) * 0.5, OUTER_Z], u: X, v: UP, n: Z }, [hw, COURSE * 0.5 - 0.03], sid);
                break;
            }
            if top {
                let p = rough(&[[x, y0], [x + len, y0], [x + len, y_top[1]], [x, y_top[0]]], sid, 0.012);
                prism(k, &p, [-OUTER_Z, OUTER_Z], CHAMFER, 2, &still);
            } else {
                ashlar(k, [x, x + len], [y0, y1], [-OUTER_Z, OUTER_Z], sid, q == 0);
            }
            x += len;
            q += 1;
        }
    }
}

/// A stone fallen to the ground: a block `size` (m) lying round `at` (x, z),
/// turned `yaw` and tipped `tilt` (radians).
fn fallen(k: &mut Kit, at: P2, size: V3, yaw: f32, tilt: f32, id: u32) {
    let [hx, hy, hz] = [size[0] * 0.5, size[1] * 0.5, size[2] * 0.5];
    // Lifted so its lowest corner just touches the ground.
    let lift = hy * tilt.cos() + hz * tilt.sin().abs() - 0.02;
    let (ct, st, cy, sy) = (tilt.cos(), tilt.sin(), yaw.cos(), yaw.sin());
    let xf = move |p: V3| {
        let (y, z) = (p[1] - hy, p[2]);
        let (y, z) = (y * ct - z * st, y * st + z * ct);
        let (x, z) = (p[0] * cy + z * sy, -p[0] * sy + z * cy);
        [at[0] + x, (y + lift).max(0.0), at[1] + z]
    };
    let p = rough(&[[-hx, 0.0], [hx, 0.0], [hx, 2.0 * hy], [-hx, 2.0 * hy]], id, 0.02);
    let p = chip(&p, lay(id, 9, 0.0, 3.99) as usize, lay(id, 10, 0.05, 0.12));
    prism(k, &p, [-hz, hz], CHAMFER, 1, &xf);
}

/// The rubble at the piers' feet: fallen voussoirs and blocks, broken stones
/// and grit, most of it under the broken half.
fn rubble(k: &mut Kit, a: &Arc, broken: f32) {
    let xc = a.half + PIER_X;
    let much = 0.4 + broken * 1.5;
    const FALLEN: usize = 8;
    let blocks: [(P2, V3, f32, f32); FALLEN] = [
        ([xc - 1.2, 1.3], [0.78, 0.4, 0.52], 0.45, 0.2),
        ([xc - 0.45, 1.45], [0.66, 0.34, 0.5], -0.25, 0.12),
        ([xc - 1.85, 1.6], [0.5, 0.3, 0.4], 1.1, 0.3),
        ([xc + 0.55, 1.25], [0.42, 0.26, 0.34], 0.2, 0.08),
        ([xc - 0.95, 2.0], [0.4, 0.22, 0.3], -0.8, 0.35),
        ([xc + 1.0, 1.1], [0.36, 0.24, 0.3], 0.7, 0.1),
        ([-xc + 1.05, 1.0], [0.48, 0.28, 0.36], -0.6, 0.15),
        ([-xc - 0.5, 1.15], [0.36, 0.22, 0.3], 0.4, 0.12),
    ];
    // A whole arch drops only the two by the left pier.
    let keep = if broken > 0.02 { FALLEN } else { 2 };
    for (q, (at, size, yaw, tilt)) in blocks.into_iter().enumerate().skip(FALLEN - keep) {
        fallen(k, at, size, yaw, tilt, 9300 + q as u32);
    }
    // Broken stones and grit in a few heaps, never inside a plinth.
    let heaps: [(P2, f32, u32); 5] = [([xc - 1.0, 1.4], 0.9, 20), ([xc + 0.6, 1.0], 0.55, 12), ([-xc + 0.9, 1.0], 0.55, 10), ([-xc - 0.6, 0.95], 0.5, 8), ([xc - 1.9, 1.1], 0.5, 6)];
    let plinth = |x: f32, z: f32| (x.abs() - xc).abs() < PLINTH[0][2] + 0.05 && z.abs() < PLINTH[0][3] + 0.05;
    for (h, (c, rad, count)) in heaps.into_iter().enumerate() {
        let count = (count as f32 * much).round() as u32;
        for q in 0..count {
            let id = 9400 + h as u32 * 64 + q;
            let (an, rr) = (lay(id, 1, 0.0, sh::TAU), rad * lay(id, 2, 0.0, 1.0).sqrt());
            let (x, z) = (c[0] + rr * an.cos(), c[1] + rr * an.sin() * 0.7);
            if plinth(x, z) {
                continue;
            }
            let big = lay(id, 3, 0.0, 1.0) < 0.3;
            let s = if big { lay(id, 4, 0.18, 0.34) } else { lay(id, 4, 0.05, 0.14) };
            let mut rk = sh::rock([s, s * lay(id, 5, 0.5, 0.8), s * lay(id, 6, 0.7, 1.1)], LAYOUT ^ id, 0.6, true);
            geo::transform(&mut rk, [1.0; 3], [x, 0.0, z]);
            geo::merge(&mut k.loose[usize::from(big)], &rk);
        }
    }
}

/// A lobed ivy leaf with both its faces: its stalk's end at `base`, its tip
/// along `axis`, facing `n`, `size` (m) from stalk to tip, its sides cupped
/// back a little, ink veins on its face.
fn ivy_leaf(k: &mut Kit, base: V3, axis: V3, n: V3, size: f32) {
    // The outline round the stalk: (angle from the tip's way, reach).
    const OUTLINE: [P2; 11] = [[-2.0, 0.06], [-1.72, 0.46], [-1.3, 0.3], [-0.82, 0.74], [-0.42, 0.4], [0.0, 1.0], [0.42, 0.4], [0.82, 0.74], [1.3, 0.3], [1.72, 0.46], [2.0, 0.06]];
    let side = normalize(cross(n, axis));
    let axis = normalize(cross(side, n));
    let at = |th: f32, r: f32| {
        let cup = -0.14 * size * th.sin().abs() * r;
        add(base, add(add(mul(axis, th.cos() * r * size), mul(side, th.sin() * r * size)), mul(n, cup)))
    };
    let mut pts = vec![base];
    for w in OUTLINE.windows(2) {
        for q in 0..2 {
            let f = q as f32 * 0.5;
            pts.push(at(w[0][0] + (w[1][0] - w[0][0]) * f, w[0][1] + (w[1][1] - w[0][1]) * f));
        }
    }
    pts.push(at(OUTLINE[10][0], OUTLINE[10][1]));
    face(&mut k.leaf, &pts, sub(base, n));
    face(&mut k.leaf, &pts, add(base, n));
    let f = Frame { o: add(base, mul(n, 0.004)), u: side, v: axis, n };
    for (th, r) in [(0.0f32, 0.8f32), (-0.82, 0.58), (0.82, 0.58), (-1.72, 0.34), (1.72, 0.34)] {
        stroke(&mut k.ink, &f, [0.0, 0.0], [th.sin() * r * size, th.cos() * r * size], size * 0.05);
    }
}

/// An ivy stem along `path` (lying on faces whose normal is `n`), a leaf
/// every `every` (m) along it, hanging out along `hang`.
fn ivy_run(k: &mut Kit, path: &[V3], n: V3, hang: V3, every: f32, id: u32) {
    // The stem wanders between the path's points.
    let mut pts = Vec::new();
    for (i, w) in path.windows(2).enumerate() {
        for q in 0..4u32 {
            let p = add(w[0], mul(sub(w[1], w[0]), q as f32 / 4.0));
            let wob = lay(id + i as u32, q, -0.05, 0.05);
            pts.push(add(p, [wob, wob * 0.5, 0.0]));
        }
    }
    if let Some(last) = path.last() {
        pts.push(*last);
    }
    if pts.len() < 2 {
        return;
    }
    bar(&mut k.stem, &pts, n, &|t| 0.03 * (1.0 - t * 0.6), [0.005, 0.03], false, false);
    // Leaves along it, on alternate sides.
    let len = |i: usize| dot(sub(pts[i + 1], pts[i]), sub(pts[i + 1], pts[i])).sqrt();
    let total: f32 = (0..pts.len() - 1).map(len).sum();
    let count = (total / every).floor() as u32;
    let (mut walked, mut seg) = (0.0f32, 0usize);
    for q in 0..count {
        let goal = (q as f32 + lay(id, 100 + q, 0.2, 0.8)) * every;
        while seg + 2 < pts.len() && walked + len(seg) < goal {
            walked += len(seg);
            seg += 1;
        }
        let rn = |c: u32, a: f32, b: f32| lay(id * 7 + 3, q * 16 + c, a, b);
        let along = normalize(sub(pts[seg + 1], pts[seg]));
        let across = normalize(cross(n, along));
        let sgn = if q % 2 == 0 { 1.0 } else { -1.0 };
        let base = add(add(pts[seg], mul(across, sgn * rn(1, 0.03, 0.09))), mul(n, rn(2, 0.03, 0.08)));
        let axis = normalize(add(add(mul(hang, 0.8), mul(across, sgn * rn(3, 0.2, 0.7))), [rn(4, -0.2, 0.2), rn(5, -0.2, 0.2), 0.0]));
        let facing = normalize(add(add(n, [0.0, rn(6, 0.1, 0.5), 0.0]), mul(across, rn(7, -0.4, 0.4))));
        ivy_leaf(k, base, axis, facing, rn(8, 0.15, 0.27));
    }
}

/// The ivy: down the left pier's outer corner, over the wall's ragged top to
/// the hood beside the crown, down the left pier's side and from the right
/// pier's broken side.
fn ivy(k: &mut Kit, a: &Arc, amount: f32) {
    let every = 0.13 / amount.max(0.05) / k.d.max(0.4);
    let xo = -(a.half + 2.0 * PIER_X);
    let course_top = |c: u32| HEIGHT + c as f32 * COURSE;
    // The face's front at height `y`, and a little off it.
    let zf = |y: f32| {
        (if y > HEIGHT {
            OUTER_Z
        } else if y > IMPOST_LO {
            IMPOST_Z
        } else if y > BODY_TOP {
            CAP_Z
        } else {
            PIER_Z
        }) + 0.03
    };
    // Down the corner: the stem on the front, the leaves out past the side.
    let corner: Vec<V3> = (0..=18u32)
        .map(|i| {
            let y = course_top(6) - 0.05 - i as f32 * 0.25;
            [xo + 0.1 + lay(7000, i, -0.06, 0.06), y, zf(y)]
        })
        .collect();
    ivy_run(k, &corner, normalize([-0.45, 0.0, 1.0]), normalize([-0.75, -0.65, 0.1]), every, 7100);
    // Over the ragged top, to the hood beside the crown.
    let hood = a.at(OUTER + HOOD_W, 0.86, -1.0);
    let top = [
        [xo + 0.08, course_top(6) + 0.03, 0.3],
        [xo + 0.3, course_top(7) + 0.03, 0.35],
        [xo + 0.66, course_top(8) - 0.02, 0.32],
        [xo + 1.1, course_top(8) - 0.02, 0.38],
        [-0.95 * a.half / (SPAN * 0.5) - 0.05, course_top(7) + 0.03, 0.45],
        [hood[0], hood[1] + 0.03, HOOD_Z - 0.04],
    ];
    ivy_run(k, &top, normalize([0.0, 1.0, 0.7]), normalize([0.2, -0.3, 1.0]), every * 0.9, 7300);
    // A fall down the left pier's outer side.
    let side: Vec<V3> = (0..=8u32).map(|i| [xo - 0.03, course_top(3) - i as f32 * 0.3, lay(7500, i, 0.0, 0.3)]).collect();
    ivy_run(k, &side, NX, normalize([-0.4, -0.9, 0.2]), every * 1.2, 7600);
    // From the right pier's broken side.
    let xr = a.half + 2.0 * PIER_X;
    let right = [[xr - 0.08, 3.7, 0.45], [xr + 0.02, 3.1, 0.3], [xr - 0.05, 2.5, 0.45], [xr - 0.02, 2.0, 0.6]];
    ivy_run(k, &right, normalize([1.0, 0.0, 0.8]), normalize([0.6, -0.8, 0.2]), every * 1.1, 7800);
}

/// The plain round ruined arch the asset was before column 196: two coursed
/// piers, the right one crumbled lower, and a round arch of wedge stones
/// with its last `broken` part fallen to the foot.
fn plain(v: &Values, s: u32) -> Output {
    const COUNT: u32 = 13;
    let (span, ph, broken) = (v.f("span"), v.f("height"), v.f("broken"));
    let (pw, d, half) = (0.9f32, 0.9f32, span * 0.5);
    let mut stone = Mesh::default();
    for (k, (side, top)) in [(-1.0f32, ph), (1.0, ph * (1.0 - 0.45 * broken))].into_iter().enumerate() {
        let x = side * (half + pw * 0.5);
        let courses = (top / 0.45).ceil().max(1.0) as u32;
        let ch = top / courses as f32;
        for c in 0..courses {
            let j = sh::range(s, c + k as u32 * 100, 1, -0.04, 0.04);
            geo::merge(&mut stone, &b::cbox([pw + j, ch * 0.96, d + j], [x, (c as f32 + 0.5) * ch, 0.0]));
        }
    }
    let (r0, r1) = (half, half + 0.6);
    let keep = ((1.0 - broken) * COUNT as f32).round() as u32;
    for i in 0..keep.min(COUNT) {
        let (a0, a1) = (sh::PI * (1.0 - i as f32 / COUNT as f32), sh::PI * (1.0 - (i + 1) as f32 / COUNT as f32));
        let poly = [[r0 * a1.cos(), r0 * a1.sin()], [r1 * a1.cos(), r1 * a1.sin()], [r1 * a0.cos(), r1 * a0.sin()], [r0 * a0.cos(), r0 * a0.sin()]];
        let mut m = b::extrude(&poly, d * 0.96);
        geo::transform(&mut m, [0.97; 3], [0.0, ph, 0.0]);
        geo::merge(&mut stone, &m);
    }
    for i in 0..(broken * 8.0).round() as u32 {
        let mut rk = sh::rock([0.55, 0.35, 0.45], s.wrapping_add(i * 7), 0.4, true);
        geo::transform(&mut rk, [1.0; 3], [sh::range(s, i, 2, 0.0, half + 1.0), 0.0, sh::range(s, i, 3, -1.2, 1.2)]);
        geo::merge(&mut stone, &rk);
    }
    Output::Parts(vec![Part::new(stone, v.color("color"))])
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain(&Values::defaults(&PLAIN), seed);
    }
    let d = v.density().clamp(0.25, 1.0);
    let s = (v.f("height") / HEIGHT).clamp(0.3, 4.0);
    let half = (v.f("span") * 0.5).clamp(0.75, 4.0);
    let broken = v.f("broken").clamp(0.0, 0.8);
    let amount = v.f("ivy").clamp(0.0, 2.0);
    let stone = v.color("color");
    let mut k = Kit { d, seed, ..Kit::default() };
    let a = Arc::new(half);
    let xc = half + PIER_X;
    pier(&mut k, -xc, 1.0, false, 1);
    pier(&mut k, xc, -1.0, true, 2);
    ring_arch(&mut k, &a, broken);
    spandrel(&mut k, &a);
    rubble(&mut k, &a, broken);
    if amount > 0.01 {
        ivy(&mut k, &a, amount);
    }
    let Kit { ink, stone: [s0, s1, s2, s3], slate, rub, lichen, leaf, stem, loose: [l1, l2], .. } = k;
    let mut meshes: [Mesh; PARTS] = [ink, s0, s1, s2, s3, slate, rub, lichen, leaf, stem].map(done);
    geo::merge(&mut meshes[2], &l1);
    geo::merge(&mut meshes[3], &l2);
    for m in &mut meshes {
        geo::transform(m, [s; 3], [0.0; 3]);
    }
    let [ink, s0, s1, s2, s3, slate, rub, lichen, leaf, stem] = meshes;
    let mut parts = vec![
        Part::new(ink, INK).material("stone"),
        Part::surfaced(s0, wash(tint(stone, STONES[0]), 0.25, seed ^ 0x1)),
        Part::surfaced(s1, wash(tint(stone, STONES[1]), 0.25, seed ^ 0x2)),
        Part::surfaced(s2, wash(tint(stone, STONES[2]), 0.25, seed ^ 0x3)),
        Part::surfaced(s3, wash(tint(stone, STONES[3]), 0.25, seed ^ 0x4)),
        Part::surfaced(slate, wash(SLATE, 0.2, seed ^ 0x8)),
        Part::new(rub, tint(stone, RUBBED)).material("stone"),
        Part::new(lichen, LICHEN).material("stone"),
        Part::surfaced(leaf, wash(tint(stone, LEAF), 0.15, seed ^ 0x9)),
        Part::new(stem, tint(stone, STEM)).material("stone"),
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
        let Some(a) = reg.get("architecture-ruined-arches") else { panic!("the asset is not in this build") };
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

    /// The ruin stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more, it stands on the ground,
    /// every part is sound and the painted parts carry their materials.
    #[test]
    fn the_ruin_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("architecture-ruined-arches: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 15_000 && th < 95_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(high.len(), PARTS, "a part is empty");
        assert_eq!(high.iter().filter(|p| p.surface.is_some()).count(), 6, "the painted parts");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= 0.0), "under the ground");
            assert!(p.mesh.vertices.iter().all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-2), "a normal is not a unit");
        }
        // The two piers either side of the opening, the arch over them.
        let (lo, hi) = bounds(&high);
        let reach = SPAN * 0.5 + 2.0 * PIER_X;
        assert!(lo[0] < -reach + 0.05 && hi[0] > reach - 0.05, "the ruin spans {} to {}", lo[0], hi[0]);
        assert!(hi[1] > 7.5 && hi[1] < 8.6 && lo[1].abs() < 1e-4, "{} to {} high", lo[1], hi[1]);
    }

    /// The same seed makes the same ruin; another seed moves the hand's
    /// marks only, never the stones, the ivy or the bounds.
    #[test]
    fn the_seed_moves_the_hands_marks_only() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        // Parts 1 to 5 are the stone and the shade, 8 and 9 the ivy.
        for i in [1usize, 2, 3, 4, 5, 8, 9] {
            assert_eq!(a[i].mesh, other[i].mesh, "part {i} moved with the seed");
        }
        for i in [0usize, 6, 7] {
            assert_ne!(a[i].mesh, other[i].mesh, "part {i} did not move with the seed");
        }
        let ((la, ha), (lo, ho)) = (bounds(&a), bounds(&other));
        for c in 0..3 {
            assert!((la[c] - lo[c]).abs() < 0.02 && (ha[c] - ho[c]).abs() < 0.02, "the bounds moved with the seed: {la:?} {ha:?} against {lo:?} {ho:?}");
        }
    }

    /// The height sizes the whole ruin, the span opens it, `broken` takes
    /// stones from the arch, `ivy` 0 takes the ivy away, and `photoreal` 1
    /// gives the plain round arch back.
    #[test]
    fn the_params_shape_the_ruin() {
        let base = made(&[], 1, 1.0);
        let (_, hb) = bounds(&base);
        let tall = made(&[("height", HEIGHT * 2.0)], 1, 1.0);
        let (lo, ht) = bounds(&tall);
        assert!((ht[1] - hb[1] * 2.0).abs() < 0.02 && lo[1].abs() < 1e-4, "{} high against {}", ht[1], hb[1]);
        let wide = made(&[("span", SPAN + 1.0)], 1, 1.0);
        let (_, hw) = bounds(&wide);
        assert!((hw[0] - hb[0] - 0.5).abs() < 0.05, "a metre more span moves the right pier {}", hw[0] - hb[0]);
        // The whole arch has more stone than the default ruin.
        let whole = made(&[("broken", 0.0)], 1, 1.0);
        assert!(count(&whole[1..5]) > count(&base[1..5]) / 2, "the whole arch lost its stone");
        let gone = made(&[("broken", 0.8)], 1, 1.0);
        assert!(count(&gone[2..3]) != count(&base[2..3]), "broken 0.8 is the default ruin");
        // No ivy: the leaves and stems are gone.
        let bare = made(&[("ivy", 0.0)], 1, 1.0);
        assert_eq!(bare.len(), PARTS - 2, "the ivy stayed");
        match output(&[("photoreal", 1.0)], 1, 1.0) {
            Output::Parts(p) => {
                let top = p[0].mesh.vertices.iter().map(|v| v[1]).fold(f32::MIN, f32::max);
                assert!(p.len() == 1 && top > 4.5 && top < 7.5, "the plain arch is {top} high");
            }
            _ => panic!("the plain arch is parts"),
        }
    }

    /// The arch springs from the imposts' tops, its two halves meet in a
    /// point over the middle, and the gap is in the right half only.
    #[test]
    fn the_arch_is_struck_from_its_springing() {
        let a = Arc::new(SPAN * 0.5);
        let (l, r) = (a.at(0.0, 0.0, -1.0), a.at(0.0, 0.0, 1.0));
        assert!((l[0] + SPAN * 0.5).abs() < 1e-4 && (r[0] - SPAN * 0.5).abs() < 1e-4 && (l[1] - HEIGHT).abs() < 1e-4);
        for out in [0.0, INNER, OUTER] {
            let (cl, cr) = (a.at(out, 1.0, -1.0), a.at(out, 1.0, 1.0));
            assert!(cl[0].abs() < 1e-3 && cr[0].abs() < 1e-3 && (cl[1] - cr[1]).abs() < 1e-4, "the halves miss at {out}");
        }
        assert!((a.x_at(OUTER, HEIGHT) - a.at(OUTER, 0.0, -1.0)[0]).abs() < 1e-4);
        let g = gap(BROKEN);
        assert!(g[0] > 0.1 && g[1] < 0.9 && g[1] > g[0]);
        assert!(gap(0.0)[1] - gap(0.0)[0] < 0.02);
        const _: () = assert!(PLINTH[1][1] < WEATHER && WEATHER < BODY_TOP && BODY_TOP < CAP_TOP && CAP_TOP < IMPOST_LO && IMPOST_LO < HEIGHT);
        const _: () = assert!(INNER < OUTER && INNER_Z < OUTER_Z && OUTER_Z < HOOD_Z && CAP_X < IMPOST_X && PIER_X < CAP_X);
    }

    /// A stone's chamfer keeps its outline inside; a chipped corner adds one
    /// point; an ivy leaf is a sheet both ways.
    #[test]
    fn stones_and_leaves_are_sound() {
        let sq = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let q = inset(&sq, 0.1);
        assert!(q.iter().all(|p| (p[0] - 0.1).abs() < 1e-5 || (p[0] - 0.9).abs() < 1e-5));
        assert_eq!(chip(&sq, 2, 0.1).len(), 5);
        assert!(area(&sq) > 0.99);
        let mut k = Kit { d: 1.0, ..Kit::default() };
        ivy_leaf(&mut k, [0.0; 3], [0.0, -1.0, 0.0], Z, 0.2);
        let m = k.leaf.finish();
        assert!(!m.indices.is_empty() && m.vertices.iter().any(|v| v[5] > 0.9) && m.vertices.iter().any(|v| v[5] < -0.9));
    }
}
