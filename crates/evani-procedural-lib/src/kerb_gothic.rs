//! Road kerbs, Gothic Hand-Drawn (roads-road-kerbs; Evani.commons column
//! 181): a set of Gothic kerb stones as its reference draws one, laid on
//! the ground with y up.
//!
//! The set: at the back, a paved road bend between kerbs: a long straight
//! run of tall kerb (a post with a lancet at its far end, then bays of blind
//! tracery) that turns through a quarter circle and more round the paving's
//! end to a second post; the paving's slabs laid in courses along the run
//! and in rings round the bend; a low edge of big kerb blocks along its
//! front, round its inner curve and across its far end. In front of it the
//! loose pieces of the kit: a post, straight kerbs of one, two and three
//! bays, radius kerbs of one, two and three bays behind a post (each a
//! wider curve than the last) and an angle piece.
//!
//! A bay: a plinth, a recessed panel framed by stiles and rails, in it a
//! broad pointed arch over two sub-arches that meet in the middle, each
//! cusped, and a foiled roundel in the head between them; over it a coping
//! of chamfered stones. A post: a plinth, a shaft with a blind lancet on its
//! face (and on its free end) round a sliver of glowing blue glass, a
//! chamfered cap and a low hipped top.
//!
//! The style is in the shapes and the tones: every form is faceted, so the
//! engine's ink outline finds its edges; the stone is laid in four near
//! tones of one cold grey (recessed fields, faces, mouldings, lit tops and
//! chamfers) with the hand's marks as real, thin geometry: dark beds under
//! the stones, pen strokes and cracks, pale broken lines under the arrises
//! and pale scumbled blotches over the faces and tops. The glass glows a
//! pale ice blue. In a game without the recipe stage the painted parts draw
//! flat in their tones.
//!
//! Written fresh for Evani.Dev. The face, loft, bar, stroke, arch, foil and
//! vesica helpers are this library's Gothic wall's (column 175), copied so
//! the module stands alone; the kerb runs are laid out as a road builder
//! lays its sections: unit by unit along a straight or an arc, each unit a
//! wedge between two cross-sections, so a radius kerb's joints point at its
//! centre.
//!
//! `photoreal` 1 gives the plain chamfered kerb between a road and a
//! pavement (the asset before this column) at its own defaults instead.

use evani_procedural::geo::{Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, ParamSpec as P, Part, Values, build as b, geo, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the kerb's height to the top of its coping (m), the bays
/// in the long straight run, the stone's colour (linear) and the glass's
/// light.
pub const HEIGHT: f32 = 0.62;
pub const BAYS: f32 = 8.0;
pub const COLOR: V3 = [0.12, 0.123, 0.137];
pub const LIGHT: V3 = [0.42, 0.7, 0.98];

pub const PARAMS: [P; 5] = [
    P::num("height", HEIGHT, 0.2, 1.6).unit("m").describe("The kerb's height to the top of its coping (m); the posts rise a little over it"),
    P::num("bays", BAYS, 2.0, 16.0).step(1.0).describe("Bays of blind tracery in the long straight run behind the paving"),
    P::color("color", COLOR).describe("Stone colour"),
    P::color("light", LIGHT).describe("The light of the glass in the posts' lancets"),
    P::num("photoreal", 0.0, 0.0, 1.0).step(1.0).describe("1: the plain chamfered kerb between a road and a pavement (its own defaults) instead of the Gothic set"),
];

/// The plain kerb's own params (the asset before column 181).
const PLAIN: [P; 4] = [P::num("length", 12.0, 3.0, 60.0), P::num("height", 0.15, 0.05, 0.4), P::num("curve", 2.0, 0.0, 10.0), P::color("color", [0.5, 0.49, 0.46])];

/// The deep shade in the lancets and lights, the ink of beds, joints, pen
/// strokes and cracks.
const SLATE: V3 = [0.02, 0.023, 0.031];
const INK: V3 = [0.008, 0.009, 0.014];
/// The stone's four tones over its colour (recessed fields, faces,
/// mouldings, lit tops), the pale blotches and the rubbed strokes.
const STONES: [f32; 4] = [0.45, 0.95, 1.12, 1.55];
const PALE: f32 = 4.6;
const RUBBED: f32 = 5.0;
/// How far a pen stroke or a painted patch stands off its face (m).
const LIFT: f32 = 0.003;
/// A kerb (m, at the default height): its depth from the face of its frame
/// to its back, how deep its panel is recessed, the plinth's top, the
/// body's top (the coping's foot), a bay's length, the stiles' and rails'
/// width.
const D: f32 = 0.42;
const RECESS: f32 = 0.045;
const Y_PL: f32 = 0.09;
const Y_BODY: f32 = 0.51;
pub const BAY: f32 = 0.9;
const STILE: f32 = 0.06;
const RAIL: f32 = 0.05;
/// A post: its length along the run, how far its shaft and plinth stand out
/// of the kerb's faces, its cap's foot and top and its hipped top's tip.
pub const PW: f32 = 0.46;
const P_OUT: f32 = 0.04;
const P_PLINTH: f32 = 0.075;
const Y_POST: f32 = 0.62;
const Y_POST_CAP: f32 = 0.74;
pub const TOP: f32 = 0.8;
/// The low kerb's height, depth and block length; the paving's thickness.
const LOW_H: f32 = 0.2;
const LOW_D: f32 = 0.3;
const LOW_L: f32 = 0.78;
const PAVE: f32 = 0.05;
/// The road bend at the back: the straight run's front line (z), where it
/// turns (x), the turn's radius to the tall kerb's face and to the low
/// kerb's face, and the low kerb's face along the straight (z).
const Z_RUN: f32 = -3.0;
pub const X_TURN: f32 = 1.46;
const R_OUT: f32 = 2.8;
const R_IN: f32 = 1.05;
/// The bays round the bend.
const TURN_BAYS: u32 = 6;
/// The direction the studio camera looks from (level), for the faces that
/// get the hand's marks.
const VIEW: V3 = [-0.41, 0.0, 0.912];
const UP: V3 = [0.0, 1.0, 0.0];
const HALF_PI: f32 = std::f32::consts::FRAC_PI_2;

/// The meshes the set is laid into, by tone.
#[derive(Default)]
struct Kit {
    /// Dark ink: the beds under the stones, pen strokes and cracks.
    ink: MeshBuilder,
    /// The stone in its four tones: recessed fields, faces, mouldings, lit
    /// tops.
    stone: [MeshBuilder; 4],
    /// The deep shade in the lancets, the lights and the roundels.
    slate: MeshBuilder,
    /// Pale rubbed strokes and the pale scumbled blotches.
    rub: MeshBuilder,
    pale: MeshBuilder,
    /// The glass: its pale panes and the white hearts.
    glass: MeshBuilder,
    heart: MeshBuilder,
    /// The mesh density.
    d: f32,
}

/// How many meshes the set is laid into.
const PARTS: usize = 10;

impl Kit {
    fn parts(self) -> [MeshBuilder; PARTS] {
        let [s0, s1, s2, s3] = self.stone;
        [self.ink, s0, s1, s2, s3, self.slate, self.rub, self.pale, self.glass, self.heart]
    }

    /// Tone `t`: 0 to 3 the stone's, 4 the ink, 5 the slate.
    fn m(&mut self, t: usize) -> &mut MeshBuilder {
        match t {
            0..=3 => &mut self.stone[t],
            4 => &mut self.ink,
            _ => &mut self.slate,
        }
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

fn dot(a: V3, c: V3) -> f32 {
    a[0] * c[0] + a[1] * c[1] + a[2] * c[2]
}

fn len(a: V3) -> f32 {
    dot(a, a).sqrt()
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

/// The points `pts` at height `y`.
fn at_y(pts: &[V3], y: f32) -> Vec<V3> {
    pts.iter().map(|p| [p[0], y, p[2]]).collect()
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

/// The level loop `q` moved `d` in along both its edges at every corner
/// (out for a negative `d`).
fn inset(q: &[V3], d: f32) -> Vec<V3> {
    let n = q.len();
    (0..n)
        .map(|i| {
            let (p, next, prev) = (q[i], q[(i + 1) % n], q[(i + n - 1) % n]);
            add(p, add(mul(normalize(sub(next, p)), d), mul(normalize(sub(prev, p)), d)))
        })
        .collect()
}

/// A stone on the level outline `q`: its sides in tone `side` up to `ch`
/// under its top, then a chamfer `ch` in all round and its top in tone
/// `top`.
fn block(k: &mut Kit, side: usize, top: usize, q: &[V3], y: P2, ch: f32) {
    let (lo, mid) = (at_y(q, y[0]), at_y(q, y[1] - ch));
    let hi = at_y(&inset(q, ch), y[1]);
    loft(k.m(side), &lo, &mid);
    loft(k.m(top), &mid, &hi);
    face(k.m(top), &hi, sub(mean(&hi), UP));
}

/// The upright sides of the outline `q` from `y[0]` to `y[1]`, side `i`
/// (from corner `i` to the next) in tone `tones[i]`.
fn sides(k: &mut Kit, q: &[V3; 4], y: P2, tones: [usize; 4]) {
    let (lo, hi) = (at_y(q, y[0]), at_y(q, y[1]));
    let inside = mul(add(mean(&lo), mean(&hi)), 0.5);
    for i in 0..4 {
        let j = (i + 1) % 4;
        face(k.m(tones[i]), &[lo[i], lo[j], hi[j], hi[i]], inside);
    }
}

/// A bar along `pts`, lying in the plane whose normal is `n`: `w(t)` wide
/// across (t: 0 at its start to 1 at its end), from `d[0]` to `d[1]` along
/// `n`. Smooth along its length, hard along its arrises; `closed` joins its
/// end to its start.
fn bar(m: &mut MeshBuilder, pts: &[V3], n: V3, w: &dyn Fn(f32) -> f32, d: P2, closed: bool) {
    let k = pts.len();
    if k < 2 {
        return;
    }
    let total: f32 = pts.windows(2).map(|s| len(sub(s[1], s[0]))).sum::<f32>().max(1e-6);
    let base = m.mesh.vertices.len() as u32;
    let mut run = 0.0f32;
    let mut ends = [[[0.0f32; 3]; 4]; 2];
    let cross = |a: V3, c: V3| -> V3 { [a[1] * c[2] - a[2] * c[1], a[2] * c[0] - a[0] * c[2], a[0] * c[1] - a[1] * c[0]] };
    for i in 0..k {
        let (prev, next) = if closed { (pts[(i + k - 1) % k], pts[(i + 1) % k]) } else { (pts[i.saturating_sub(1)], pts[(i + 1).min(k - 1)]) };
        if i > 0 {
            run += len(sub(pts[i], pts[i - 1]));
        }
        let s = normalize(cross(n, sub(next, prev)));
        // A mitre: the bar keeps its width round a turn.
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
            if len(sub(e[1], e[0])) > 1e-4 {
                face(m, &e, sub(mean(&e), toward));
            }
        }
    }
}

/// A bar of one width on frame `f` through the frame's points `pts`.
fn strip(m: &mut MeshBuilder, f: &Frame, pts: &[P2], w: f32, d: P2, closed: bool) {
    bar(m, &f.all(pts), f.n, &|_| w, d, closed);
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
/// point to its right foot. With it, its rise.
fn pointed(w: f32, k: f32, n: u32) -> (Vec<P2>, f32) {
    let r = (k * w).max(w * 0.501);
    let cx = r - w * 0.5;
    let top = (-cx / r).clamp(-1.0, 1.0).acos();
    let mut pts = arc([cx, 0.0], r, sh::PI, top, n);
    let right: Vec<P2> = pts.iter().rev().skip(1).map(|p| [-p[0], p[1]]).collect();
    pts.extend(right);
    (pts, r * top.sin())
}

/// An equilateral pointed arch `w` wide pressed down to `rise`, its middle
/// at u = `x`, its feet at v = `v0` (a four-centred look, as a kerb's
/// low panel needs).
fn low_arch(x: f32, v0: f32, w: f32, rise: f32, n: u32) -> Vec<P2> {
    let (pts, r0) = pointed(w, 1.0, n);
    let s = rise / r0.max(1e-5);
    pts.iter().map(|p| [x + p[0], v0 + p[1] * s]).collect()
}

/// A foil of `lobes` lobes in a circle of radius `r` round `c`: small
/// circles meeting in cusps, the first lobe at angle `phase`.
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

/// A pointed oval `w` wide and `h` high round `c`, its points up and down.
fn vesica(c: P2, w: f32, h: f32, n: u32) -> Vec<P2> {
    let (hw, hh) = (w * 0.5, h * 0.5);
    let r = (hh * hh + hw * hw) / (2.0 * hw).max(1e-5);
    let a = (hh / r).clamp(-1.0, 1.0).asin();
    let left = arc([c[0] + r - hw, c[1]], r, sh::PI - a, sh::PI + a, n);
    let right = arc([c[0] - r + hw, c[1]], r, -a, a, n);
    let mut out: Vec<P2> = left.into_iter().take(n as usize).collect();
    out.extend(right.into_iter().take(n as usize));
    out
}

/// The corners of the box from (`u[0]`, `v[0]`) to (`u[1]`, `v[1]`).
fn rect(u: P2, v: P2) -> [P2; 4] {
    [[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]]
}

/// A raised plate on frame `f`: the outline `pts` from `d[0]` to `d[1]` off
/// the frame, its face and its edge.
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
        let out = add(mul(f.u, e[1] * sgn), mul(f.v, -e[0] * sgn));
        let quad = [lo.at(p), lo.at(q), hi.at(q), hi.at(p)];
        face(m, &quad, sub(mean(&quad), out));
    }
    face(m, &hi.all(pts), sub(f.o, f.n));
}

fn done(m: MeshBuilder) -> Mesh {
    let mut m = m.finish();
    sh::fix_winding(&mut m);
    m
}

/// A painted tone `rgb`: the catalogue's layered concrete surface, tinted,
/// so it draws as a matt wash with a soft mottle and a fine grain (as the
/// Gothic wall's stone, column 175).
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

/// A crack on frame `f` from `from`, running down v in a few jagged legs,
/// kept between u = `room[0]` and `room[1]`.
fn crack(k: &mut Kit, f: &Frame, from: P2, length: f32, room: P2, seed: u32, id: u32) {
    let mut pts = vec![from];
    for q in 0..4u32 {
        let last = pts[pts.len() - 1];
        let lean = sh::range(seed ^ 0xc4a, id * 8 + q, 1, -0.7, 0.7);
        pts.push([(last[0] + lean * length * 0.25).clamp(room[0], room[1].max(room[0])), last[1] - length * 0.25]);
    }
    bar(&mut k.ink, &f.lift(LIFT).all(&pts), f.n, &|t| 0.009 * (1.0 - t) + 0.002, [0.0, 0.001], false);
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

/// Pale scumbled blotches in the box `bx` of frame `f`: the wash's light
/// patches, each an irregular stretched blob.
fn mottle(k: &mut Kit, f: &Frame, bx: [f32; 4], count: u32, seed: u32, id: u32) {
    let g = f.lift(LIFT * 0.7);
    for q in 0..(count as f32 * k.d).round() as u32 {
        let rn = |n: u32, a: f32, c: f32| sh::range(seed ^ 0x6d07, id * 64 + q, n, a, c);
        let r = rn(1, 0.014, 0.04);
        if bx[1] - bx[0] < 2.0 * r + 0.01 || bx[3] - bx[2] < 2.0 * r + 0.01 {
            continue;
        }
        let (u, v) = (rn(2, bx[0] + r, bx[1] - r), rn(3, bx[2] + r, bx[3] - r));
        let (stretch, turn) = (rn(4, 1.0, 2.0), rn(5, -0.5, 0.5));
        let (ct, st) = (turn.cos(), turn.sin());
        let blob: Vec<P2> = (0..7u32)
            .map(|j| {
                let a = j as f32 / 7.0 * sh::TAU;
                let rr = r * rn(6 + j, 0.6, 1.15);
                let (x, y) = (rr * a.cos() * stretch, rr * a.sin());
                [(u + x * ct - y * st).clamp(bx[0], bx[1]), (v + x * st + y * ct).clamp(bx[2], bx[3])]
            })
            .collect();
        patch(&mut k.pale, &g, &blob, 0.0);
    }
}

/// Where a kerb run lies: a straight or an arc, measured along its front
/// line.
#[derive(Clone, Copy)]
enum Seat {
    /// From `a` (its left end seen from the front) along the level unit
    /// `u`; the front faces `u` turned a quarter to the left.
    Line { a: V3, u: V3 },
    /// Round `c`: the front line at radius `r`, starting at angle `a0`
    /// (from +x towards +z); `inward` when the front faces the centre.
    Arc { c: V3, r: f32, a0: f32, inward: bool },
}

impl Seat {
    /// The ground point `l` along the front line and `s` out in front of it.
    fn at(&self, l: f32, s: f32) -> V3 {
        match *self {
            Seat::Line { a, u } => add(add(a, mul(u, l)), mul([-u[2], 0.0, u[0]], s)),
            Seat::Arc { c, r, a0, inward } => {
                let (ang, rr) = if inward { (a0 + l / r, r - s) } else { (a0 - l / r, r + s) };
                add(c, mul(dir(ang), rr))
            }
        }
    }

    /// The level outline from `l0` to `l1` along the run, from `front` out
    /// in front of the front line to `back` behind it: front left, front
    /// right, back right, back left.
    fn quad(&self, l: P2, front: f32, back: f32) -> [V3; 4] {
        [self.at(l[0], front), self.at(l[1], front), self.at(l[1], -back), self.at(l[0], -back)]
    }

    /// The upright frame on the chord from `l0` to `l1`, `s` out in front
    /// of the front line, its origin on the chord's middle at the ground,
    /// u to the right; with it, the chord's half length.
    fn chord(&self, l: P2, s: f32) -> (Frame, f32) {
        let (p, q) = (self.at(l[0], s), self.at(l[1], s));
        let u = normalize(sub(q, p));
        (Frame { o: mul(add(p, q), 0.5), u, v: UP, n: [-u[2], 0.0, u[0]] }, len(sub(q, p)) * 0.5)
    }
}

/// A level frame on the top of the outline `q` at height `y`: u along its
/// first side, v from its back to its front; with its half sizes.
fn top_frame(q: &[V3; 4], y: f32) -> (Frame, P2) {
    let c = mean(q);
    let along = sub(q[1], q[0]);
    let across = sub(mul(add(q[0], q[1]), 0.5), mul(add(q[2], q[3]), 0.5));
    (Frame { o: [c[0], y, c[2]], u: normalize(along), v: normalize(across), n: UP }, [len(along) * 0.5, len(across) * 0.5])
}

/// The marks on the long side of the outline `q` (0 its front, 2 its back)
/// that faces the camera most, from `y[0]` to `y[1]`.
fn marks_on_side(k: &mut Kit, q: &[V3; 4], y: P2, seed: u32, id: u32) {
    let c = mean(q);
    let mut best: Option<(f32, Frame, f32)> = None;
    for i in [0usize, 2] {
        let (p, r) = (q[i], q[(i + 1) % 4]);
        let mid = mul(add(p, r), 0.5);
        let out = normalize(sub([mid[0], 0.0, mid[2]], [c[0], 0.0, c[2]]));
        let score = dot(out, VIEW);
        if best.as_ref().is_none_or(|b| score > b.0) {
            best = Some((score, Frame::upright([mid[0], 0.0, mid[2]], out), len(sub(r, p)) * 0.5));
        }
    }
    if let Some((_, f, half)) = best {
        pen(k, &f, [-half + 0.03, half - 0.03, y[0] + 0.02, y[1] - 0.03], 3, seed, id);
        edge(k, &f, [-half + 0.02, half - 0.02], y[1] - 0.03, seed, id);
        mottle(k, &f, [-half + 0.02, half - 0.02, y[0] + 0.02, y[1] - 0.03], 3, seed, id + 7);
    }
}

/// A blind lancet on frame `g`: a dark field, its arch on jambs from `foot`,
/// a sill under it and a sliver of glowing glass in it; `w` is its width,
/// `spring` where its arch springs.
fn lancet(k: &mut Kit, g: &Frame, w: f32, foot: f32, spring: f32) {
    let n = steps(10, k.d);
    let kk = 1.5;
    let (curve, rise) = pointed(w - 0.04, kk, n);
    let mut field: Vec<P2> = vec![[0.0, foot], [(w - 0.04) * 0.5, foot]];
    field.extend(curve.iter().rev().map(|p| [p[0], spring + p[1]]));
    field.push([-(w - 0.04) * 0.5, foot]);
    patch(&mut k.slate, g, &field, 0.003);
    let (outer, _) = pointed(w, kk * (w - 0.02) / w, n);
    let mut pts: Vec<P2> = vec![[-w * 0.5, foot]];
    pts.extend(outer.iter().map(|p| [p[0], spring + p[1]]));
    pts.push([w * 0.5, foot]);
    strip(&mut k.stone[2], g, &pts, 0.035, [0.0, 0.025], false);
    slab(&mut k.stone[3], g, &rect([-w * 0.5 - 0.035, w * 0.5 + 0.035], [foot - 0.035, foot]), [0.0, 0.03]);
    // The glass: a tall sliver with a white heart.
    let c = [0.0, (foot + spring + rise) * 0.5];
    let h = (spring + rise - foot) * 0.78;
    let mut pane = vec![c];
    let rim = vesica(c, w * 0.22, h, steps(8, k.d));
    pane.extend(rim.iter().copied());
    pane.push(rim[0]);
    patch(&mut k.glass, g, &pane, 0.006);
    stroke(&mut k.heart, &g.lift(0.009), [0.0, c[1] - h * 0.42], [0.0, c[1] + h * 0.44], w * 0.045);
}

/// One bay of tall kerb on `seat` from `l[0]` to `l[1]`: plinth, recessed
/// panel in its frame, the arch, sub-arches, cusps and roundel, the coping.
fn bay(k: &mut Kit, seat: &Seat, l: P2, seed: u32, id: u32) {
    let n = steps(12, k.d);
    let small = steps(8, k.d);
    let (a, c) = (l[0] + 0.004, l[1] - 0.004);
    // The plinth.
    block(k, 2, 3, &seat.quad([a, c], 0.035, D + 0.025), [0.0, Y_PL], 0.02);
    // The body: its front the panel's recessed field.
    let body = seat.quad(l, -RECESS, D);
    sides(k, &body, [Y_PL - 0.01, Y_BODY + 0.005], [0, 1, 1, 1]);
    // Its top, dark: it shows only in the coping's joints.
    let lid = at_y(&body, Y_BODY + 0.005);
    face(&mut k.ink, &lid, sub(mean(&lid), UP));
    // The frame: stiles at both ends, a rail under the coping and one over
    // the plinth.
    let (g, half) = seat.chord(l, 0.0);
    let dd = [-RECESS, 0.0];
    for u in [[-half, -half + STILE], [half - STILE, half]] {
        slab(&mut k.stone[1], &g, &rect(u, [Y_PL, Y_BODY]), dd);
    }
    slab(&mut k.stone[1], &g, &rect([-half + STILE, half - STILE], [Y_BODY - RAIL, Y_BODY]), dd);
    slab(&mut k.stone[2], &g, &rect([-half + STILE, half - STILE], [Y_PL, Y_PL + RAIL]), dd);
    // The panel: a broad arch springing from the lower rail, its spandrels
    // flush with the frame.
    let w = 2.0 * (half - STILE);
    let (v0, vt) = (Y_PL + RAIL, Y_BODY - RAIL);
    let rise = vt - v0 - 0.012;
    let main = low_arch(0.0, v0, w, rise, n);
    let mid = n as usize;
    let mut left: Vec<P2> = vec![[-w * 0.5, vt], [-w * 0.5, v0]];
    left.extend(main[..=mid].iter().copied());
    left.push([0.0, vt]);
    patch(&mut k.stone[1], &g, &left, 0.0);
    let mut right: Vec<P2> = vec![[w * 0.5, vt], [0.0, vt]];
    right.extend(main[mid..].iter().copied());
    right.push([w * 0.5, v0]);
    patch(&mut k.stone[1], &g, &right, 0.0);
    strip(&mut k.stone[3], &g, &main, 0.05, [-RECESS, 0.008], false);
    // The two sub-arches meeting in the middle, dark lights in them, each
    // cusped.
    let t = g.lift(-RECESS);
    let rs = rise * 0.56;
    for sgn in [-1.0f32, 1.0] {
        let (sc, ws) = (sgn * w * 0.25, w * 0.5 - 0.012);
        let sub_arch = low_arch(sc, v0, ws, rs, small);
        let inner = low_arch(sc, v0, ws - 0.05, rs - 0.03, small);
        let mut light = vec![[sc - (ws - 0.05) * 0.5, v0]];
        light.extend(inner.iter().copied());
        patch(&mut k.slate, &t, &light, 0.002);
        strip(&mut k.stone[3], &t, &sub_arch, 0.038, [0.0, RECESS + 0.004], false);
        // A cusp off each haunch, in and down.
        let m = inner.len();
        for (i, side) in [(m / 4, 1.0f32), (m - 1 - m / 4, -1.0)] {
            let p = inner[i];
            let tip = [p[0] + side * ws * 0.09, p[1] - rs * 0.2];
            bar(&mut k.stone[3], &t.all(&[p, tip]), t.n, &|q| 0.03 * (1.0 - q) + 0.003, [0.0, RECESS + 0.002], false);
        }
    }
    // The roundel in the head: a dark disc, a ring and a quatrefoil.
    let rq = ((rise - rs) * 0.42).min(w * 0.12);
    let cq = [0.0, v0 + rs + (rise - rs) * 0.42];
    let turn = steps(18, k.d).max(8);
    let mut disc = vec![cq];
    disc.extend(arc(cq, rq, 0.0, sh::TAU, turn));
    patch(&mut k.slate, &t, &disc, 0.002);
    let circle: Vec<P2> = arc(cq, rq, 0.0, sh::TAU, turn).into_iter().take(turn as usize).collect();
    strip(&mut k.stone[2], &t, &circle, 0.024, [0.0, RECESS + 0.004], true);
    strip(&mut k.stone[3], &t, &foil(cq, rq - 0.014, 4, sh::PI * 0.25, steps(5, k.d)), 0.012, [0.0, RECESS + 0.006], true);
    // The marks on the frame.
    let gf = g.lift(0.0);
    pen(k, &gf, [-half + 0.01, -half + STILE - 0.01, Y_PL + 0.02, Y_BODY - 0.02], 2, seed, id * 8 + 1);
    pen(k, &gf, [half - STILE + 0.01, half - 0.01, Y_PL + 0.02, Y_BODY - 0.02], 2, seed, id * 8 + 2);
    mottle(k, &gf, [-half + STILE, half - STILE, Y_BODY - RAIL + 0.005, Y_BODY - 0.005], 3, seed, id * 8 + 3);
    mottle(k, &gf, [-half + 0.005, half - 0.005, Y_PL + 0.004, Y_PL + RAIL - 0.004], 2, seed, id * 8 + 4);
    // The plinth's face.
    let (gp, hp) = seat.chord([a, c], 0.035);
    edge(k, &gp, [-hp + 0.02, hp - 0.02], Y_PL - 0.03, seed, id * 8 + 5);
    // The coping: chamfered stones over a dark bed.
    coping(k, seat, l, seed, id);
}

/// The coping over `l` on `seat`: one or two chamfered stones over a dark
/// bed, with the hand's marks.
fn coping(k: &mut Kit, seat: &Seat, l: P2, seed: u32, id: u32) {
    let bed = seat.quad([l[0] + 0.009, l[1] - 0.009], -0.03, D - 0.03);
    sides(k, &bed, [Y_BODY - 0.004, HEIGHT - 0.035], [4, 4, 4, 4]);
    let count = if l[1] - l[0] > 0.6 { 2 } else { 1 };
    for i in 0..count {
        let span = (l[1] - l[0]) / count as f32;
        let (a, c) = (l[0] + span * i as f32 + 0.007, l[0] + span * (i + 1) as f32 - 0.007);
        let q = seat.quad([a, c], 0.035, D + 0.035);
        block(k, 2, 3, &q, [Y_BODY, HEIGHT], 0.028);
        let lo = at_y(&q, Y_BODY);
        face(&mut k.stone[0], &lo, add(mean(&lo), UP));
        let at = id * 16 + i;
        let (gf, half) = seat.chord([a, c], 0.035);
        pen(k, &gf, [-half + 0.03, half - 0.03, Y_BODY + 0.02, HEIGHT - 0.045], 3, seed, at);
        edge(k, &gf, [-half + 0.03, half - 0.03], HEIGHT - 0.042, seed, at);
        mottle(k, &gf, [-half + 0.02, half - 0.02, Y_BODY + 0.012, HEIGHT - 0.035], 2, seed, at + 3);
        if sh::range(seed ^ 0xc0e, at, 5, 0.0, 1.0) < 0.3 {
            let u = sh::range(seed ^ 0xc0e, at, 6, -half * 0.6, half * 0.6);
            crack(k, &gf, [u, HEIGHT - 0.04], 0.1, [-half + 0.02, half - 0.02], seed, at);
        }
        let (tf, hs) = top_frame(&q, HEIGHT + LIFT);
        let (hu, hv) = (hs[0] - 0.04, hs[1] - 0.04);
        mottle(k, &tf, [-hu, hu, -hv, hv], 4, seed, at + 5);
        pen(k, &tf, [-hu, hu, -hv, hv], 2, seed, at + 6);
    }
}

/// A post on `seat` from `l[0]` to `l[1]`: plinth, shaft and its lancet,
/// cap and hipped top; `ends` puts a lancet on its left or right end too.
fn post(k: &mut Kit, seat: &Seat, l: P2, ends: [bool; 2], seed: u32, id: u32) {
    let (a, c) = (l[0] - 0.035, l[1] + 0.035);
    block(k, 2, 3, &seat.quad([a, c], P_PLINTH, D + P_PLINTH), [0.0, 0.12], 0.025);
    let shaft = seat.quad(l, P_OUT, D + P_OUT);
    sides(k, &shaft, [0.11, Y_POST + 0.005], [1, 1, 1, 1]);
    let cap = seat.quad([a, c], P_PLINTH, D + P_PLINTH);
    block(k, 2, 3, &cap, [Y_POST, Y_POST_CAP], 0.03);
    let lo = at_y(&cap, Y_POST);
    face(&mut k.stone[0], &lo, add(mean(&lo), UP));
    let (hip_lo, hip_hi) = (at_y(&inset(&cap, 0.03), Y_POST_CAP), at_y(&inset(&cap, 0.14), TOP));
    loft(&mut k.stone[3], &hip_lo, &hip_hi);
    face(&mut k.stone[3], &hip_hi, sub(mean(&hip_hi), UP));
    // The lancet on its face and on a free end.
    let (g, half) = seat.chord(l, P_OUT);
    lancet(k, &g, 0.15, 0.2, 0.4);
    pen(k, &g, [-half + 0.02, -0.1, 0.14, Y_POST - 0.03], 2, seed, id * 8 + 1);
    pen(k, &g, [0.1, half - 0.02, 0.14, Y_POST - 0.03], 2, seed, id * 8 + 2);
    mottle(k, &g, [-half + 0.01, half - 0.01, 0.13, Y_POST - 0.01], 3, seed, id * 8 + 3);
    for (e, on) in ends.into_iter().enumerate() {
        if !on {
            continue;
        }
        let (p, q) = if e == 0 { (seat.at(l[0], 0.0), seat.at(l[0] + 0.05, 0.0)) } else { (seat.at(l[1], 0.0), seat.at(l[1] - 0.05, 0.0)) };
        let out = normalize(sub(p, q));
        let mid = if e == 0 { mul(add(shaft[0], shaft[3]), 0.5) } else { mul(add(shaft[1], shaft[2]), 0.5) };
        let ge = Frame::upright([mid[0], 0.0, mid[2]], out);
        lancet(k, &ge, 0.15, 0.2, 0.4);
        mottle(k, &ge, [-0.2, 0.2, 0.13, Y_POST - 0.01], 2, seed, id * 8 + 4 + e as u32);
    }
    let (gc, hc) = seat.chord([a, c], P_PLINTH);
    edge(k, &gc, [-hc + 0.02, hc - 0.02], Y_POST_CAP - 0.04, seed, id * 8 + 6);
    let (tf, hs) = top_frame(&cap, Y_POST_CAP + LIFT);
    mottle(k, &tf, [-hs[0] + 0.035, hs[0] - 0.035, -hs[1] + 0.035, -hs[1] + 0.09], 2, seed, id * 8 + 7);
}

/// A piece of the kit along a run.
#[derive(Clone, Copy)]
enum Item {
    /// A post; with a lancet on its left or right end too.
    Post([bool; 2]),
    Bay,
}

/// The items of a run laid one after another along `seat` from 0; the
/// run's length.
fn run(k: &mut Kit, seat: &Seat, items: &[Item], seed: u32, id: u32) -> f32 {
    let mut l = 0.0f32;
    for (i, it) in items.iter().enumerate() {
        let at = id * 32 + i as u32;
        match *it {
            Item::Post(ends) => {
                post(k, seat, [l, l + PW], ends, seed, at);
                l += PW;
            }
            Item::Bay => {
                bay(k, seat, [l, l + BAY], seed, at);
                l += BAY;
            }
        }
    }
    l
}

/// A run's length.
fn length(items: &[Item]) -> f32 {
    items.iter().map(|it| if matches!(it, Item::Post(_)) { PW } else { BAY }).sum()
}

/// A low kerb block on the level outline `q`.
fn low(k: &mut Kit, q: &[V3; 4], seed: u32, id: u32) {
    sides(k, &[q[0], q[1], q[2], q[3]], [0.0, 0.03], [4, 4, 4, 4]);
    let shrunk: Vec<V3> = inset(q, 0.006);
    let s4 = [shrunk[0], shrunk[1], shrunk[2], shrunk[3]];
    block(k, 2, 3, &s4, [0.0, LOW_H], 0.025);
    marks_on_side(k, &s4, [0.0, LOW_H - 0.025], seed, id);
    let (tf, hs) = top_frame(&s4, LOW_H + LIFT);
    let (hu, hv) = (hs[0] - 0.04, hs[1] - 0.035);
    mottle(k, &tf, [-hu, hu, -hv, hv], 3, seed, id + 11);
    pen(k, &tf, [-hu, hu, -hv, hv], 2, seed, id + 12);
}

/// A paving slab on the level outline `q`.
fn paving(k: &mut Kit, q: &[V3; 4], tone: usize, seed: u32, id: u32) {
    block(k, 0, tone, q, [0.004, PAVE], 0.01);
    let (tf, hs) = top_frame(q, PAVE + LIFT);
    let (hu, hv) = (hs[0] - 0.03, hs[1] - 0.03);
    mottle(k, &tf, [-hu, hu, -hv, hv], 4, seed, id);
    pen(k, &tf, [-hu, hu, -hv, hv], 3, seed, id + 1);
    if sh::range(seed ^ 0x5a7e, id, 1, 0.0, 1.0) < 0.35 {
        let u = sh::range(seed ^ 0x5a7e, id, 2, -hu * 0.6, hu * 0.6);
        crack(k, &tf, [u, hv], hv * 1.4, [-hu, hu], seed, id);
    }
}

/// The road bend at the back: the long run and its turn, the paving and the
/// low kerb round it.
fn bend(k: &mut Kit, bays: u32, seed: u32) {
    // The long run: a post, then the bays, along x, its front to +z.
    let mut items = vec![Item::Post([true, false])];
    items.extend((0..bays).map(|_| Item::Bay));
    let x0 = X_TURN - length(&items);
    run(k, &Seat::Line { a: [x0, 0.0, Z_RUN], u: [1.0, 0.0, 0.0] }, &items, seed, 1);
    // The turn: the bays round a quarter circle and more, then a post.
    let c = [X_TURN, 0.0, Z_RUN + R_OUT];
    let mut turn: Vec<Item> = (0..TURN_BAYS).map(|_| Item::Bay).collect();
    turn.push(Item::Post([false, true]));
    let sweep = length(&turn) / R_OUT;
    run(k, &Seat::Arc { c, r: R_OUT, a0: -HALF_PI, inward: true }, &turn, seed, 2);
    // The low kerb: along the front of the straight, round the inner curve,
    // and across the straight's far end.
    let z_in = c[2] - R_IN;
    let x_end = x0 + LOW_D;
    let blocks = ((X_TURN - x0) / LOW_L).round().max(1.0) as u32;
    let step = (X_TURN - x0) / blocks as f32;
    for i in 0..blocks {
        let (a, b2) = (x0 + step * i as f32, x0 + step * (i + 1) as f32);
        let q = [[a, 0.0, z_in + LOW_D], [b2, 0.0, z_in + LOW_D], [b2, 0.0, z_in], [a, 0.0, z_in]];
        low(k, &q, seed ^ 0x10e, 100 + i * 4);
    }
    let z_back = Z_RUN + P_PLINTH;
    let ends = ((z_in - z_back) / LOW_L).round().max(1.0) as u32;
    let step = (z_in - z_back) / ends as f32;
    for i in 0..ends {
        let (a, b2) = (z_back + step * i as f32, z_back + step * (i + 1) as f32);
        let q = [[x0, 0.0, b2], [x0, 0.0, a], [x_end, 0.0, a], [x_end, 0.0, b2]];
        low(k, &q, seed ^ 0x10e, 300 + i * 4);
    }
    let r_mid = R_IN - LOW_D * 0.5;
    let curved = ((sweep * r_mid) / (LOW_L * 0.85)).round().max(1.0) as u32;
    for i in 0..curved {
        let (a0, a1) = (-HALF_PI + sweep * i as f32 / curved as f32, -HALF_PI + sweep * (i + 1) as f32 / curved as f32);
        let p = |a: f32, r: f32| add(c, mul(dir(a), r));
        let q = [p(a0, R_IN - LOW_D), p(a1, R_IN - LOW_D), p(a1, R_IN), p(a0, R_IN)];
        low(k, &q, seed ^ 0x10e, 500 + i * 4);
    }
    // The paving along the straight: courses across, every other one half
    // a slab along, over a dark bed.
    let (za, zb) = (Z_RUN + 0.04, z_in);
    let (xa, xb) = (x_end, X_TURN);
    face(&mut k.ink, &[[xa, 0.003, za], [xb, 0.003, za], [xb, 0.003, zb], [xa, 0.003, zb]], [0.0, -1.0, 0.0]);
    let rows = 3u32;
    let depth = (zb - za) / rows as f32;
    let along = 0.74f32;
    let gap = 0.007f32;
    for r in 0..rows {
        let (z0, z1) = (za + depth * r as f32 + gap, za + depth * (r + 1) as f32 - gap);
        let shift = if r % 2 == 1 { along * 0.5 } else { 0.0 };
        let mut x = xa - shift;
        let mut i = 0u32;
        while x < xb - 1e-3 && i < 64 {
            let (a, b2) = ((x + gap).max(xa + gap), (x + along - gap).min(xb - gap));
            if b2 - a > 0.08 {
                let q = [[a, 0.0, z1], [b2, 0.0, z1], [b2, 0.0, z0], [a, 0.0, z0]];
                paving(k, &q, 1 + (r + i).is_multiple_of(3) as usize, seed ^ 0x9a5e, 700 + r * 64 + i);
            }
            x += along;
            i += 1;
        }
    }
    // Round the bend: rings of slabs, each slab a wedge whose joints point
    // at the centre.
    let (r0, r1) = (R_IN, R_OUT - 0.04);
    let ring = (r1 - r0) / rows as f32;
    for r in 0..rows {
        let (ra, rb) = (r0 + ring * r as f32, r0 + ring * (r + 1) as f32);
        let rm = (ra + rb) * 0.5;
        let count = ((sweep * rm) / along).round().max(1.0) as u32;
        let p = |a: f32, rr: f32| add(c, mul(dir(a), rr));
        let steps_bed = count * 2;
        for s in 0..steps_bed {
            let (a0, a1) = (-HALF_PI + sweep * s as f32 / steps_bed as f32, -HALF_PI + sweep * (s + 1) as f32 / steps_bed as f32);
            let bed: Vec<V3> = [p(a0, ra), p(a1, ra), p(a1, rb), p(a0, rb)].iter().map(|v| [v[0], 0.003, v[2]]).collect();
            face(&mut k.ink, &bed, [0.0, -1.0, 0.0]);
        }
        for i in 0..count {
            let (a0, a1) = (-HALF_PI + sweep * i as f32 / count as f32, -HALF_PI + sweep * (i + 1) as f32 / count as f32);
            let (ga, gb) = (gap / ra, gap / rb);
            let q = [p(a0 + ga, rb - gap), p(a1 - ga, rb - gap), p(a1 - gb, ra + gap), p(a0 + gb, ra + gap)];
            paving(k, &q, 1 + ((r + i) % 3 == 1) as usize, seed ^ 0x9a5e, 2000 + r * 64 + i);
        }
    }
}

/// The loose pieces in front of the bend: a post, straight kerbs of one,
/// two and three bays; radius kerbs of one, two and three bays behind a
/// post; an angle piece.
fn pieces(k: &mut Kit, seed: u32) {
    let x = [1.0f32, 0.0, 0.0];
    let line = |a: V3| Seat::Line { a, u: x };
    // The front row: straights.
    let z1 = 2.1f32;
    run(k, &line([-5.95, 0.0, z1]), &[Item::Post([true, true])], seed, 3);
    run(k, &line([-5.05, 0.0, z1]), &[Item::Bay], seed, 4);
    run(k, &line([-3.65, 0.0, z1]), &[Item::Bay, Item::Bay], seed, 5);
    run(k, &line([-1.3, 0.0, z1]), &[Item::Bay, Item::Bay, Item::Bay], seed, 6);
    // The back row: radius kerbs bowed away from the front, each behind a
    // post, and the angle piece.
    let z2 = 3.8f32;
    let radius = |k: &mut Kit, mid_x: f32, r: f32, items: &[Item], id: u32| {
        let total = length(items);
        let c = [mid_x, 0.0, z2 + r];
        run(k, &Seat::Arc { c, r, a0: -HALF_PI - total / (2.0 * r), inward: true }, items, seed, id);
    };
    radius(k, -5.15, 2.2, &[Item::Post([true, false]), Item::Bay], 7);
    radius(k, -2.85, 3.4, &[Item::Post([true, false]), Item::Bay, Item::Bay], 8);
    radius(k, 0.55, 5.5, &[Item::Post([true, false]), Item::Bay, Item::Bay, Item::Bay], 9);
    // The angle piece: a post, and a bay running back from its left side,
    // its face to the left.
    let px = 2.95f32;
    run(k, &line([px, 0.0, z2]), &[Item::Post([true, false])], seed, 10);
    run(k, &Seat::Line { a: [px, 0.0, z2 - D - P_OUT - BAY], u: [0.0, 0.0, 1.0] }, &[Item::Bay], seed, 11);
}

/// The plain kerb the asset was before column 181: one-metre stones,
/// chamfered on the road side, between a road and a pavement along an
/// S-curve.
fn plain(v: &Values) -> Output {
    let h = v.f("height");
    let path = b::s_path(v.f("length"), v.f("curve"), 0.0, 40);
    let total = b::path_len(&path);
    let n = (total / 1.0).round().max(1.0) as usize;
    let mut kerb = Mesh::default();
    for i in 0..n {
        let (a, c) = ((i as f32 + 0.006) / n as f32, (i as f32 + 0.994) / n as f32);
        let sub: Vec<V3> = (0..=4).map(|q| b::along(&path, a + (c - a) * q as f32 / 4.0).0).collect();
        geo::merge(&mut kerb, &b::sweep(&sub, &[[-0.15, 0.0], [0.0, 0.0], [0.0, 0.06 + h], [-0.12, 0.06 + h], [-0.15, 0.03 + h]], true));
    }
    let road = b::sweep(&path, &[[-1.6, 0.0], [-0.15, 0.0], [-0.15, 0.06], [-1.6, 0.06]], true);
    let walk = b::sweep(&path, &[[0.0, 0.0], [1.4, 0.0], [1.4, 0.05 + h], [0.0, 0.05 + h]], true);
    Output::Parts(vec![Part::new(kerb, v.color("color")), Part::new(road, [0.06, 0.06, 0.065]), Part::new(walk, [0.42, 0.4, 0.37])])
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain(&Values::defaults(&PLAIN));
    }
    let d = v.density().clamp(0.25, 1.0);
    let s = (v.f("height") / HEIGHT).clamp(0.3, 3.0);
    let bays = (v.f("bays").round() as u32).clamp(2, 16);
    let (stone, light) = (v.color("color"), v.color("light"));
    let mut k = Kit { d, ..Kit::default() };
    bend(&mut k, bays, seed);
    pieces(&mut k, seed);
    let [ink, s0, s1, s2, s3, slate, rub, pale, glass, heart] = k.parts().map(|m| {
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
        Part::new(pale, tint(stone, PALE)).material("stone"),
        Part::surfaced(glass, glow(light, 0.8, 0x9)),
        Part::surfaced(heart, glow([0.92, 0.97, 1.0], 1.6, 0xb)),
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
        let Some(a) = reg.get("roads-road-kerbs") else { panic!("the asset is not in this build") };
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

    /// The set stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more, it stands on the
    /// ground, every part is sound and the painted parts carry their
    /// materials.
    #[test]
    fn the_kerbs_stay_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("roads-road-kerbs: {th} triangles at High, {tl} at Low");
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
        // The bend at the back, the loose pieces in front.
        assert!(lo[2] < Z_RUN - D && hi[2] > 3.8, "the set is {} to {} deep", lo[2], hi[2]);
        assert!(hi[0] > X_TURN + R_OUT && lo[0] < -6.0, "the set spans {} to {}", lo[0], hi[0]);
    }

    /// The same seed makes the same set; another seed moves the hand's
    /// marks, never the stones, the shade, the glass or the bounds.
    #[test]
    fn the_seed_moves_the_hands_marks_only() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        // Parts 1 to 5 are the stone and the shade, 8 and 9 the glass.
        for i in [1usize, 2, 3, 4, 5, 8, 9] {
            assert_eq!(a[i].mesh, other[i].mesh, "part {i} moved with the seed");
        }
        for i in [0usize, 6, 7] {
            assert_ne!(a[i].mesh, other[i].mesh, "part {i} did not move with the seed");
        }
        let ((la, ha), (lo, ho)) = (bounds(&a), bounds(&other));
        for c in 0..3 {
            assert!((la[c] - lo[c]).abs() < 2.0 * LIFT && (ha[c] - ho[c]).abs() < 2.0 * LIFT, "the bounds moved with the seed");
        }
    }

    /// The height sizes the whole set, more bays lengthen the straight run
    /// to the left, and `photoreal` 1 gives the plain kerb back.
    #[test]
    fn height_bays_and_photoreal_shape_the_set() {
        let (lo, hi) = bounds(&made(&[("height", 1.24)], 1, 1.0));
        assert!((hi[1] - TOP * 2.0).abs() < 2e-3 && lo[1].abs() < 1e-4, "doubled height reaches {}", hi[1]);
        let (l8, _) = bounds(&made(&[], 1, 1.0));
        let (l12, _) = bounds(&made(&[("bays", 12.0)], 1, 1.0));
        assert!((l8[0] - l12[0] - 4.0 * BAY).abs() < 0.05, "four more bays moved the left end from {} to {}", l8[0], l12[0]);
        let plain = made(&[("photoreal", 1.0)], 1, 1.0);
        assert_eq!(plain.len(), 3, "the plain kerb, its road and pavement");
        assert!(plain.iter().all(|p| p.surface.is_none()), "the plain kerb is not painted");
    }

    /// Every arch points and every radius kerb's units are wedges: the
    /// front of a unit round the bend is shorter than its back, and its
    /// joints point at the centre.
    #[test]
    fn arches_point_and_radius_kerbs_wedge() {
        let a = low_arch(0.0, 0.1, 0.8, 0.2, 12);
        let top = a.iter().fold(f32::MIN, |m, p| m.max(p[1]));
        assert!((top - 0.3).abs() < 1e-4, "the arch rises to {top}");
        assert!((a[0][0] + 0.4).abs() < 1e-4 && (a[a.len() - 1][0] - 0.4).abs() < 1e-4, "the arch's feet");
        let seat = Seat::Arc { c: [0.0; 3], r: 2.0, a0: -HALF_PI, inward: true };
        let q = seat.quad([0.0, 0.9], 0.0, D);
        let (front, back) = (len(sub(q[1], q[0])), len(sub(q[2], q[3])));
        assert!(front < back, "front {front} back {back}");
        for (i, j) in [(0usize, 3usize), (1, 2)] {
            let (p, r) = (q[i], q[j]);
            let along = normalize(sub(r, p));
            let to_c = normalize(sub([0.0; 3], p));
            assert!(dot(along, to_c) < -0.999, "a joint does not point at the centre");
        }
        // The front of an inward arc faces its centre.
        let (f, _) = seat.chord([0.0, 0.9], 0.0);
        assert!(dot(f.n, normalize(sub([0.0; 3], f.o))) > 0.99, "the face looks away from the centre");
    }
}
