//! Bollards, Gothic Hand-Drawn (city-bollards; Evani.commons column 166): a
//! stone and iron bollard built as a piece of Gothic micro-architecture, as
//! its reference draws one, and a row of them: a tall one in the middle and
//! a lesser one standing back to either side. Everything stands on a
//! six-sided plan, a face turned a little to the right of the front.
//!
//! From the ground up: a low plinth of six separate chamfered stones over a
//! dark bed (every joint a real groove); a stone block whose six faces are
//! sunk panels of blind tracery (a broad pointed arch with a cusped arch in
//! it, its spandrels left dark) under a weathered top; an iron band with
//! two round studs on every face; a sill with a small pedestal on every
//! corner; the shaft, a slate core between six square corner piers with
//! moulded capitals, each face a tall lancet (a second, cusped one in it)
//! under a glowing four-pointed jewel in a barbed quatrefoil, an arch over
//! the jewel and two pierced quatrefoils in its spandrels; a moulded
//! cornice and a low cap; and a finial: a waisted bud with ribs and darts,
//! six thick leaves curling out and down from its top and a four-sided
//! spike.
//!
//! The style is in the shapes and the tones: every form is faceted, so the
//! engine's ink outline finds its edges; the stone is laid in four near
//! tones of one cold grey (recesses, two bodies, lit tops), the iron in
//! three (recesses, bodies, mouldings) and the slate in a dark blue-grey,
//! with the hand's marks as real, thin geometry: pale broken lines under
//! the arrises, dark pen strokes and cracks and pale scratches on the
//! stones, nicks out of their edges and broad pale brush streaks across
//! the slate. The jewels glow a pale ice blue, each petal in two tones
//! round a white heart. In a game without the recipe stage the painted
//! parts draw flat in their tones.
//!
//! Written fresh for Evani.Dev. The stacked tiers on one plan follow how
//! Gothic masons set them out (a plan first, the elevation stacked from
//! it); the tracery follows bar tracery set out with compasses (a pointed
//! arch from two arcs struck on its springing line, foils as small circles
//! inside a larger one meeting in cusps, blind where the wall behind is
//! solid); the faceted forms are the usual lathe (a profile turned round
//! an axis) at a few sides. The lathe, bar and stroke helpers are this
//! library's Gothic streetlight's (column 162), copied so each module
//! stands alone.

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, Part, Values, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: how many stand in the row, the middle one's height to its
/// spike's tip (m), the step from one to the next along the row (m), how
/// far the row's ends stand back from its middle (m) and the others' size
/// as a share of the middle one's.
pub const COUNT: f32 = 3.0;
pub const HEIGHT: f32 = 1.1;
pub const SPACING: f32 = 0.473;
pub const BOW: f32 = 0.9;
pub const FLANK: f32 = 0.67;
/// The iron's colour (linear) and the jewels' light.
pub const COLOR: V3 = [0.078, 0.08, 0.09];
pub const LIGHT: V3 = [0.42, 0.7, 0.98];
/// The stone (linear), the slate of the shaft's panels and the ink of
/// joints, pen strokes and pierced openings.
const STONE: V3 = [0.105, 0.108, 0.125];
const SLATE: V3 = [0.04, 0.048, 0.066];
const INK: V3 = [0.008, 0.009, 0.014];
/// The stone's four tones over its colour (recesses, two bodies, lit
/// tops), the iron's three over its own (recesses, bodies, mouldings), the
/// pale rubbed strokes over the stone and the brush streaks over the slate.
const STONES: [f32; 4] = [0.5, 0.92, 1.08, 1.5];
const TONES: [f32; 3] = [0.58, 1.0, 2.1];
const RUBBED: f32 = 4.5;
const STREAK: f32 = 4.6;
/// How far a pen stroke or a painted patch stands off its face (m).
const LIFT: f32 = 0.0015;
/// The corner radii of the tiers (m, at the default height): the plinth,
/// the block, the band, the sill, the shaft's core and the cornice.
pub const R_PLINTH: f32 = 0.207;
const R_BLOCK: f32 = 0.19;
const R_BAND: f32 = 0.131;
const R_SILL: f32 = 0.119;
const R_CORE: f32 = 0.094;
const R_CORNICE: f32 = 0.138;
/// The heights of the tiers (m): the plinth's top, the block's shoulder,
/// the band's foot and top, the sill's top, the shaft's foot and top, the
/// cap's top and the spike's foot.
const Y_PLINTH: f32 = 0.058;
const Y_BLOCK: f32 = 0.212;
const Y_BAND: f32 = 0.248;
const Y_BAND_TOP: f32 = 0.316;
const Y_SHAFT: f32 = 0.346;
const Y_SHAFT_TOP: f32 = 0.852;
const Y_CAP: f32 = 0.92;
const Y_SPIKE: f32 = 1.0;
/// Where the jewel sits on each face (m up) and its half sizes across and
/// up.
pub const JEWEL: f32 = 0.756;
const JEWEL_HALF: P2 = [0.024, 0.03];
/// The face that looks to the front: 10 degrees to the right of +z.
const FRONT: f32 = 1.396_263_4;
const UP: V3 = [0.0, 1.0, 0.0];
const O: V3 = [0.0; 3];
const C30: f32 = 0.866_025_4;
/// A ledge's tilt, so that it faces up or down without a doubt (m).
const TILT: f32 = 0.0008;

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

/// The six-sided plan: face `i`'s angle (face 0 looks to the front) and
/// corner `i`'s (at face `i`'s right end seen from outside; corner `i + 1`
/// at its left).
fn side(i: u32) -> f32 {
    FRONT + i as f32 * sh::PI / 3.0
}

fn corner(i: u32) -> f32 {
    side(i) - sh::PI / 6.0
}

/// A curve's steps at mesh density `d`.
fn steps(n: u32, d: f32) -> u32 {
    ((n as f32 * d).round() as u32).max(3)
}

/// The meshes one bollard is laid into, by tone.
#[derive(Default)]
struct Kit {
    /// Dark ink: the bed under the stones, joints, pen strokes, cracks,
    /// nicks and the pierced openings.
    ink: MeshBuilder,
    /// The stone in its four tones: recesses, two bodies, lit tops.
    stone: [MeshBuilder; 4],
    /// The iron: recesses, bodies, mouldings.
    dark: MeshBuilder,
    mid: MeshBuilder,
    lit: MeshBuilder,
    /// The slate of the shaft's panels and the brush streaks on it.
    slate: MeshBuilder,
    streak: MeshBuilder,
    /// Pale rubbed strokes.
    rub: MeshBuilder,
    /// The jewels: each petal's pale half, its deeper half, the white
    /// heart and the dark blue ground they lie on.
    glass: MeshBuilder,
    deep: MeshBuilder,
    heart: MeshBuilder,
    ground: MeshBuilder,
    /// The mesh density.
    d: f32,
}

/// How many meshes a bollard is laid into.
const PARTS: usize = 15;

impl Kit {
    fn parts(self) -> [MeshBuilder; PARTS] {
        let [s0, s1, s2, s3] = self.stone;
        [self.ink, s0, s1, s2, s3, self.dark, self.mid, self.lit, self.slate, self.streak, self.rub, self.glass, self.deep, self.heart, self.ground]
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

    /// Face `i` of the six-sided plan of corner radius `r` round `c`: u to
    /// the right seen from outside, v up, the origin at the face's middle
    /// at `c`'s height.
    fn face(c: V3, i: u32, r: f32) -> Self {
        let n = dir(side(i));
        Self { o: add(c, mul(n, r * C30)), u: [n[2], 0.0, -n[0]], v: UP, n }
    }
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

/// A barbed quatrefoil's outline round `c`: four leaf-shaped lobes, each
/// swelling out of a notch and coming to a point, `half[0]` long across
/// and `half[1]` up; the notches lie `notch` from the middle on the
/// diagonals. `n` steps to each side of a lobe (a closed loop, the first
/// point the lower right notch).
fn barbed(c: P2, half: P2, notch: f32, n: u32) -> Vec<P2> {
    let mut out = Vec::new();
    for q in 0..4u32 {
        let a = q as f32 * sh::PI * 0.5;
        let (d, len) = ([a.cos(), a.sin()], if q % 2 == 0 { half[0] } else { half[1] });
        let tip = [d[0] * len, d[1] * len];
        for sgn in [-1.0f32, 1.0] {
            // The notch this side of the lobe and the swell between it and
            // the tip.
            let na = a + sgn * sh::PI * 0.25;
            let nt = [na.cos() * notch, na.sin() * notch];
            let p = [d[1] * -sgn, d[0] * sgn];
            let ctl = [d[0] * len * 0.42 + p[0] * notch * 1.3, d[1] * len * 0.42 + p[1] * notch * 1.3];
            for i in 0..n {
                // From the notch to the tip on the first side, from the tip
                // back to the notch on the second.
                let t = if sgn < 0.0 { i as f32 / n as f32 } else { 1.0 - i as f32 / n as f32 };
                let k = [(1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t];
                out.push([c[0] + k[0] * nt[0] + k[1] * ctl[0] + k[2] * tip[0], c[1] + k[0] * nt[1] + k[1] * ctl[1] + k[2] * tip[1]]);
            }
        }
    }
    out
}

/// A pointed arch as a bar on frame `f`: its middle at u = `at[0]`, its
/// feet at v = `at[1]`, its jambs running down to v = `at[2]`; `size` is
/// its width, its arcs' radius over that width and the bar's own width.
/// Its point's height.
fn arch(m: &mut MeshBuilder, f: &Frame, at: [f32; 3], size: [f32; 3], d: P2, n: u32) -> f32 {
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
    strip(m, &f.all(&pts), f.n, bw, d, false, false);
    v0 + rise
}

/// The two cusps of a pointed arch (`size`: its width and its arcs' radius
/// over it) springing at (`x`, `v0`) on frame `f`: a spur off each haunch,
/// `up` of the way from its foot to its point, in and down, `len` long.
fn cusps(m: &mut MeshBuilder, f: &Frame, at: [f32; 3], size: P2, len: f32, d: P2, n: u32) {
    let [x, v0, up] = at;
    let (curve, _) = pointed(size[0], size[1], n);
    let from = curve[((n as f32 * up).round() as usize).min(curve.len() - 1)];
    for sgn in [-1.0f32, 1.0] {
        // A tooth: broad where it leaves the arch, a point at its end.
        let (px, py) = (sgn * from[0].abs(), v0 + from[1]);
        let spur = [[x + px + sgn * len * 0.12, py + len * 0.04], [x + px - sgn * len * 0.86, py - len * 0.3]];
        bar(m, &f.all(&spur), f.n, &|t| len * 0.95 * (1.0 - t), d, false, false);
    }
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

/// Pen work on the box `bx` (u from, u to, v from, v to) of frame `f`:
/// dark strokes slanting one way and pale scratches the other.
fn pen(k: &mut Kit, f: &Frame, bx: [f32; 4], count: u32, seed: u32, id: u32) {
    let [u0, u1, v0, v1] = bx;
    let g = f.lift(LIFT);
    for q in 0..count {
        let rn = |n: u32, a: f32, c: f32| sh::range(seed ^ 0x9e37, id * 64 + q, n, a, c);
        let l = rn(3, 0.012, 0.034).min((v1 - v0) * 0.7).min((u1 - u0) * 0.7);
        if l < 0.004 {
            continue;
        }
        let (u, v) = (rn(1, u0, u1 - l), rn(2, v0, v1 - l));
        if rn(4, 0.0, 1.0) < 0.55 {
            stroke(&mut k.ink, &g, [u, v], [u + l * 0.45, v + l * 0.9], rn(5, 0.002, 0.0034));
        } else {
            stroke(&mut k.rub, &g, [u, v + l * 0.3], [u + l * 0.9, v], rn(5, 0.0018, 0.003));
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
    bar(&mut k.ink, &f.lift(LIFT).all(&pts), f.n, &|t| 0.0034 * (1.0 - t) + 0.0006, [0.0, 0.0006], false, false);
}

/// The hand's marks along an arris: on every face of the six-sided ring of
/// corner radius `r`, just under height `y`, a pale broken line and a few
/// dark nicks hanging from the edge.
fn arris(k: &mut Kit, r: f32, y: f32, nicks: u32, seed: u32, id: u32) {
    for i in 0..6u32 {
        let f = Frame::face([0.0, y, 0.0], i, r).lift(LIFT);
        let half = r * 0.5 - 0.005;
        let (mut u, mut q) = (-half, 0u32);
        while u < half && q < 10 {
            let rn = |n: u32, a: f32, c: f32| sh::range(seed ^ 0xe1d, id * 1024 + i * 64 + q, n, a, c);
            let end = (u + rn(1, 0.03, 0.09) * (r / 0.14).clamp(0.5, 1.0)).min(half);
            if rn(2, 0.0, 1.0) < 0.85 && end - u > 0.006 {
                stroke(&mut k.rub, &f, [u, -0.0026], [end, -0.0026 + rn(4, -0.0006, 0.0006)], rn(5, 0.0013, 0.0022));
            }
            u = end + rn(3, 0.005, 0.018);
            q += 1;
        }
        for q in 0..(nicks as f32 * k.d).round() as u32 {
            let rn = |n: u32, a: f32, c: f32| sh::range(seed ^ 0x71c, id * 1024 + i * 64 + q, n, a, c);
            let (u, w, h) = (rn(1, -half, half - 0.012), rn(2, 0.004, 0.011), rn(3, 0.004, 0.01));
            patch(&mut k.ink, &f, &[[u, 0.0004], [u + w, 0.0004], [u + w * rn(4, 0.2, 0.8), -h]], LIFT * 0.5);
        }
    }
}

/// The plinth: six stones round the plan, each turning a corner, their
/// joints at seeded places along the faces, their tops chamfered, over a
/// dark bed; pen strokes on their faces.
fn plinth(k: &mut Kit, seed: u32) {
    let (r, y1, chamfer, gap) = (R_PLINTH, Y_PLINTH, 0.013, 0.006);
    // The bed stops under the chamfer, so it never shows through it.
    lathe(&mut k.ink, O, 6, corner(0), &[[r - 0.012, 0.0], [r - 0.012, y1 - chamfer - 0.004]], true);
    let cut = |i: u32| sh::range(seed ^ 0x51ab, i % 6, 7, 0.3, 0.7);
    let shrink = 1.0 - 0.012 / (r * C30);
    for i in 0..6u32 {
        let (c, next, prev) = (mul(dir(corner(i)), r), mul(dir(corner(i + 1)), r), mul(dir(corner(i + 5)), r));
        // The joints either side of this corner: on face i (towards the
        // next corner) and on face i - 1 (towards the last one), each a
        // gap's half back towards this corner.
        let t = cut(i) - gap * 0.5 / r;
        let jn = add(c, mul(sub(next, c), t));
        let t = 1.0 - cut(i + 5) - gap * 0.5 / r;
        let jp = add(c, mul(sub(prev, c), t));
        let plan = [c, jn, mul(jn, 0.4), mul(c, 0.4), mul(jp, 0.4), jp];
        let at = |h: f32, f: f32| -> Vec<V3> { plan.iter().enumerate().map(|(q, p)| if q == 0 || q == 1 || q == 5 { [p[0] * f, h, p[2] * f] } else { [p[0], h, p[2]] }).collect() };
        let (foot, shoulder, top) = (at(0.0, 1.0), at(y1 - chamfer, 1.0), at(y1, shrink));
        let tone = 1 + (sh::range(seed ^ 0x51ab, i, 1, 0.0, 2.0) as usize).min(1);
        loft(&mut k.stone[tone], &foot, &shoulder);
        // The chamfer and the top catch the light.
        loft(&mut k.stone[3], &shoulder, &top);
        face(&mut k.stone[3], &top, sub(mean(&top), UP));
    }
    for i in 0..6u32 {
        // Pen work either side of the face's joint.
        let f = Frame::face(O, i, r);
        let (half, high, joint) = (r * 0.5 - 0.008, y1 - chamfer - 0.004, r * (0.5 - cut(i)));
        let count = (4.0 * k.d) as u32;
        pen(k, &f, [-half, joint - 0.008, 0.005, high], count, seed, 100 + i * 2);
        pen(k, &f, [joint + 0.008, half, 0.005, high], count, seed, 101 + i * 2);
    }
    arris(k, r, y1 - chamfer, 3, seed, 1);
}

/// The block on the plinth: six sunk panels of blind tracery between
/// corner piers and two rails, under a weathered top.
fn block(k: &mut Kit, seed: u32) {
    let (r, y0, y1, sink) = (R_BLOCK, Y_PLINTH, Y_BLOCK, 0.012);
    let (rail_lo, rail_hi, stile) = (0.012, 0.03, 0.02);
    let (hex, floor) = (corner(0), r - sink);
    // The sunk floor, the two rails and the weathering up to the band.
    lathe(&mut k.stone[0], O, 6, hex, &[[floor, y0 + rail_lo], [floor, y1 - rail_hi]], false);
    lathe(&mut k.stone[1], O, 6, hex, &[[r, y0], [r, y0 + rail_lo], [floor, y0 + rail_lo + TILT]], false);
    lathe(&mut k.stone[2], O, 6, hex, &[[floor, y1 - rail_hi - TILT], [r, y1 - rail_hi], [r, y1 - 0.006]], false);
    lathe(&mut k.stone[3], O, 6, hex, &[[r, y1 - 0.006], [r - 0.006, y1], [R_BAND + 0.008, Y_BAND - 0.002], [R_BAND + 0.008, Y_BAND]], true);
    let n = steps(11, k.d);
    for i in 0..6u32 {
        // The pier on this corner: its two outer faces and its returns to
        // the floors of the faces either side.
        let (c, next, prev) = (mul(dir(corner(i)), r), mul(dir(corner(i + 1)), r), mul(dir(corner(i + 5)), r));
        let (b, d) = (add(c, mul(sub(next, c), stile / r)), add(c, mul(sub(prev, c), stile / r)));
        let (b_in, d_in) = (sub(b, mul(dir(side(i)), sink * C30)), sub(d, mul(dir(side(i + 5)), sink * C30)));
        let up = |p: V3, h: f32| [p[0], h, p[2]];
        let (lo, hi) = (y0 + rail_lo, y1 - rail_hi);
        let m = &mut k.stone[if i % 2 == 0 { 1 } else { 2 }];
        for (p, q) in [(d, c), (c, b), (b, b_in), (d_in, d)] {
            face(m, &[up(p, lo), up(q, lo), up(q, hi), up(p, hi)], [0.0, (lo + hi) * 0.5, 0.0]);
        }
        // The panel on face i, measured from the block's foot: a broad
        // pointed arch, its field a little proud of the dark spandrels, a
        // lighter cusped arch in it.
        let f = Frame::face([0.0, y0, 0.0], i, floor);
        let (w, kk, bw, spring, top) = (0.14f32, 0.6f32, 0.016f32, 0.04f32, y1 - rail_hi - y0);
        let proud = sink * C30 * 0.85;
        arch(&mut k.stone[2], &f, [0.0, spring, rail_lo], [w, kk, bw], [0.0, proud], n);
        let [wf, kf] = within(w, kk, bw * 0.5);
        let (curve, _) = pointed(wf, kf, n);
        let mut field: Vec<P2> = vec![[0.0, rail_lo], [wf * 0.5, rail_lo]];
        field.extend(curve.iter().rev().map(|p| [p[0], spring + p[1]]));
        field.push([-wf * 0.5, rail_lo]);
        patch(&mut k.stone[1], &f, &field, 0.003);
        let [w2, k2] = within(w, kk, 0.025);
        arch(&mut k.stone[3], &f, [0.0, spring, rail_lo], [w2, k2, 0.005], [0.003, 0.008], n);
        cusps(&mut k.stone[3], &f, [0.0, spring, 0.36], [w2, k2], 0.026, [0.003, 0.008], n);
        // Pen work on the field, the top rail and the stiles; a crack down
        // from the rail on some faces.
        let g = f.lift(0.003);
        pen(k, &g, [-w2 * 0.5 + 0.012, w2 * 0.5 - 0.012, rail_lo + 0.006, spring + 0.03], (9.0 * k.d) as u32, seed, 200 + i);
        let out = Frame::face([0.0, y0, 0.0], i, r);
        pen(k, &out, [-r * 0.5 + stile, r * 0.5 - stile, top + 0.004, top + rail_hi - 0.01], (4.0 * k.d) as u32, seed, 210 + i);
        if sh::range(seed ^ 0xc4a, i, 9, 0.0, 1.0) < 0.6 {
            let u = sh::range(seed ^ 0xc4a, i, 8, -0.06, 0.06);
            crack(k, &out, [u, y1 - y0 - 0.006], 0.03, seed, i);
        }
        // The weathering over this face: a joint up it on some faces, pen
        // work on all.
        let (r0, r1, rise) = ((r - 0.006) * C30, (R_BAND + 0.008) * C30, Y_BAND - 0.002 - y1);
        let nn = dir(side(i));
        let slope = normalize(add(mul(nn, r1 - r0), [0.0, rise, 0.0]));
        let across = [nn[2], 0.0, -nn[0]];
        let wf = Frame { o: add(mul(nn, r0), [0.0, y1, 0.0]), u: across, v: slope, n: normalize(cross(across, slope)) };
        let long = ((r1 - r0) * (r1 - r0) + rise * rise).sqrt();
        pen(k, &wf, [-0.058, 0.058, 0.006, long - 0.006], (5.0 * k.d) as u32, seed, 220 + i);
        if sh::range(seed ^ 0xc4a, i, 11, 0.0, 1.0) < 0.5 {
            let u = sh::range(seed ^ 0xc4a, i, 12, -0.04, 0.04);
            strip(&mut k.ink, &wf.lift(LIFT).all(&[[u, 0.002], [u + 0.003, long * 0.5], [u - 0.001, long - 0.002]]), wf.n, 0.0028, [0.0, 0.0006], false, false);
        }
    }
    arris(k, r, y1 - 0.006, 3, seed, 2);
}

/// The iron band over the block, two round studs on every face, and the
/// sill over it with a pedestal on every corner.
fn band(k: &mut Kit, seed: u32) {
    let (hex, r) = (corner(0), R_BAND);
    lathe(&mut k.mid, O, 6, hex, &[[r + 0.006, Y_BAND], [r + 0.006, Y_BAND + 0.008], [r, Y_BAND + 0.011]], false);
    lathe(&mut k.dark, O, 6, hex, &[[r, Y_BAND + 0.011], [r, 0.297]], false);
    lathe(&mut k.mid, O, 6, hex, &[[r, 0.297], [r + 0.004, 0.299], [r + 0.004, 0.305], [R_SILL, Y_BAND_TOP]], false);
    lathe(&mut k.mid, O, 6, hex, &[[R_SILL, Y_BAND_TOP], [R_SILL, 0.336]], false);
    lathe(&mut k.lit, O, 6, hex, &[[R_SILL, 0.336], [R_CORE + 0.011, Y_SHAFT], [R_CORE, Y_SHAFT + TILT]], false);
    let (sides, rings) = (steps(12, k.d).max(6), steps(4, k.d).max(2));
    for i in 0..6u32 {
        let f = Frame::face([0.0, 0.277, 0.0], i, r);
        for u in [-0.039f32, 0.039] {
            dome(&mut k.dark, &f, [u, 0.0], 0.0125, 0.0095, sides, rings);
            // A pale glint on the stud's lit shoulder.
            stroke(&mut k.rub, &f.lift(0.0095 + LIFT * 0.5), [u + 0.001, 0.004], [u + 0.006, 0.001], 0.003);
        }
        // The pedestal on this corner.
        let a = corner(i);
        lathe(&mut k.lit, mul(dir(a), R_CORE + 0.003), 4, a + sh::PI * 0.25, &[[0.017, Y_BAND_TOP], [0.017, 0.352], [0.0125, 0.362]], true);
    }
    arris(k, r + 0.004, 0.305, 0, seed, 3);
    arris(k, R_SILL, 0.336, 0, seed, 4);
}

/// A jewel on frame `f` at `c`: a four-pointed star, each petal a pale and
/// a deeper half, a white heart, on a dark blue ground, in a barbed
/// quatrefoil.
fn jewel(k: &mut Kit, f: &Frame, c: P2) {
    let n = steps(7, k.d);
    let frame = barbed(c, [0.036, 0.044], 0.0185, n);
    strip(&mut k.lit, &f.all(&frame), f.n, 0.0055, [0.0, 0.0105], true, false);
    let mut ground = vec![c];
    ground.extend(frame.iter().copied());
    ground.push(frame[0]);
    patch(&mut k.ground, f, &ground, 0.002);
    let pt = |q: u32, len: [f32; 3]| -> P2 {
        // The star's eight points: its tips on the axes (across, up), its
        // waists between.
        let a = q as f32 * sh::PI * 0.25;
        let l = if q % 2 == 1 { len[2] } else if q.is_multiple_of(4) { len[0] } else { len[1] };
        [c[0] + a.cos() * l, c[1] + a.sin() * l]
    };
    let star = [JEWEL_HALF[0], JEWEL_HALF[1], 0.0105];
    for q in 0..4u32 {
        let (tip, lo, hi) = (pt(q * 2, star), pt((q * 2 + 7) % 8, star), pt(q * 2 + 1, star));
        // The half towards the light is the paler one.
        let (first, second) = if q == 0 || q == 3 { (&mut k.deep, &mut k.glass) } else { (&mut k.glass, &mut k.deep) };
        patch(first, f, &[c, lo, tip], 0.0045);
        patch(second, f, &[c, tip, hi], 0.0045);
    }
    let heart: Vec<P2> = (0..8).map(|q| pt(q, [0.0075, 0.009, 0.0036])).collect();
    let mut fan = vec![c];
    fan.extend(heart.iter().copied());
    fan.push(heart[0]);
    patch(&mut k.heart, f, &fan, 0.0055);
}

/// The shaft: a slate core between six corner piers with capitals; on each
/// face a tall lancet with a cusped one in it, brush streaks on the slate,
/// a jewel, an arch over it and two pierced quatrefoils in its spandrels.
fn shaft(k: &mut Kit, seed: u32) {
    let (hex, r) = (corner(0), R_CORE);
    lathe(&mut k.slate, O, 6, hex, &[[r, Y_SHAFT], [r, Y_SHAFT_TOP - 0.004]], false);
    lathe(&mut k.mid, O, 6, hex, &[[r + 0.0025, Y_SHAFT_TOP - 0.008], [r + 0.0055, Y_SHAFT_TOP - 0.006], [r + 0.0055, Y_SHAFT_TOP]], false);
    let n = steps(10, k.d);
    for i in 0..6u32 {
        // The pier on this corner: a necking, a capital and its abacus.
        let a = corner(i);
        let prof = [
            [0.0106, 0.36],
            [0.0106, 0.726],
            [0.0135, 0.729],
            [0.0135, 0.733],
            [0.0106, 0.736],
            [0.0106, 0.742],
            [0.016, 0.747],
            [0.016, 0.757],
            [0.0125, 0.762],
            [0.0106, 0.764],
            [0.0106, Y_SHAFT_TOP - 0.004],
        ];
        lathe(&mut k.lit, mul(dir(a), r + 0.003), 4, a + sh::PI * 0.25, &prof, false);
        let f = Frame::face(O, i, r);
        // The lancet and the cusped one in it.
        let (w, kk, spring) = (0.074f32, 0.95f32, 0.642f32);
        arch(&mut k.mid, &f, [0.0, spring, Y_SHAFT + 0.004], [w, kk, 0.0075], [0.0, 0.008], n);
        let [w2, k2] = within(w, kk, 0.0105);
        arch(&mut k.lit, &f, [0.0, spring - 0.016, Y_SHAFT + 0.004], [w2, k2, 0.0036], [0.0, 0.0052], n);
        cusps(&mut k.lit, &f, [0.0, spring - 0.016, 0.3], [w2, k2], 0.012, [0.0, 0.0052], n);
        // Brush streaks on the slate: a broad pale band climbing to the
        // right, a few strays.
        let g = f.lift(LIFT);
        let lim = w2 * 0.5 - 0.006;
        for q in 0..(11.0 * k.d) as u32 {
            let rn = |c: u32, a: f32, e: f32| sh::range(seed ^ 0x61a5, i * 64 + q, c, a, e);
            let band = q < (7.0 * k.d) as u32;
            let t = rn(1, 0.0, 1.0);
            let (u, v) = if band { (-lim + t * lim * 1.3 + rn(2, -0.004, 0.004), 0.4 + t * 0.14 + rn(3, -0.012, 0.012)) } else { (rn(2, -lim, lim * 0.4), rn(3, 0.38, 0.6)) };
            let l = rn(4, 0.022, 0.05).min((lim - u) / 0.56);
            if l > 0.008 {
                stroke(&mut k.streak, &g, [u, v], [u + l * 0.56, v + l * 0.83], if band { rn(5, 0.007, 0.012) } else { rn(5, 0.0025, 0.005) });
            }
        }
        // The arch over the jewel, the jewel, and the pierced quatrefoils.
        arch(&mut k.mid, &f, [0.0, 0.757, 0.757], [w, 1.0, 0.005], [0.0, 0.007], n);
        jewel(k, &f, [0.0, JEWEL]);
        for u in [-0.0205f32, 0.0205] {
            let (c, rr) = ([u, 0.826f32], 0.0165f32);
            let turn = steps(18, k.d);
            let circle: Vec<P2> = arc(c, rr, 0.0, sh::TAU, turn).into_iter().take(turn as usize).collect();
            let mut hole = vec![c];
            hole.extend(circle.iter().copied());
            hole.push(circle[0]);
            patch(&mut k.ink, &f, &hole, 0.001);
            strip(&mut k.mid, &f.all(&circle), f.n, 0.004, [0.0, 0.008], true, false);
            let foil = quatrefoil(c, rr - 0.001, steps(6, k.d));
            strip(&mut k.lit, &f.all(&foil), f.n, 0.0026, [0.0, 0.0066], true, false);
        }
    }
}

/// The cornice over the shaft and the low cap on it.
fn cornice(k: &mut Kit, seed: u32) {
    let (hex, r) = (corner(0), R_CORNICE);
    lathe(&mut k.dark, O, 6, hex, &[[R_CORE + 0.0055, Y_SHAFT_TOP], [r - 0.006, 0.862], [r, 0.864]], false);
    lathe(&mut k.mid, O, 6, hex, &[[r, 0.864], [r, 0.88]], false);
    lathe(&mut k.lit, O, 6, hex, &[[r, 0.88], [0.112, 0.891], [0.1075, 0.891 + TILT]], false);
    lathe(&mut k.mid, O, 6, hex, &[[0.1075, 0.891 + TILT], [0.1075, 0.906]], false);
    lathe(&mut k.lit, O, 6, hex, &[[0.1075, 0.906], [0.08, Y_CAP]], true);
    arris(k, r, 0.88, 2, seed, 5);
    arris(k, 0.1075, 0.906, 1, seed, 6);
}

/// One leaf of the finial in the upright plane through the axis at angle
/// `a`: it stands on the cap, climbs the bud's waist and curls out of its
/// top and down to a point; a ridge runs up its back and along its top.
fn leaf(k: &mut Kit, a: f32) {
    // From its foot to its point: its back (how far out, how high), the
    // face behind it (against the bud below, the top of the curl above)
    // and its half breadth.
    const BACK: [P2; 11] = [[0.079, 0.921], [0.062, 0.928], [0.05, 0.937], [0.044, 0.95], [0.043, 0.963], [0.047, 0.973], [0.055, 0.979], [0.063, 0.98], [0.07, 0.977], [0.0745, 0.971], [0.0775, 0.962]];
    const TOP: [P2; 11] = [[0.07, 0.921], [0.054, 0.929], [0.042, 0.94], [0.036, 0.952], [0.033, 0.968], [0.03, 0.99], [0.038, 1.006], [0.052, 1.0095], [0.065, 1.003], [0.0735, 0.989], [0.0775, 0.962]];
    const BREADTH: [f32; 11] = [0.03, 0.027, 0.022, 0.019, 0.019, 0.022, 0.025, 0.025, 0.02, 0.012, 0.0];
    let (out, across) = (dir(a), dir(a + sh::PI * 0.5));
    let at = |p: P2| add(mul(out, p[0]), [0.0, p[1], 0.0]);
    let per = steps(3, k.d).min(4);
    let (back, top) = (spline(&BACK, per), spline(&TOP, per));
    let wide: Vec<P2> = BREADTH.iter().map(|b| [*b, 0.0]).collect();
    let wide = spline(&wide, per);
    let (back, top): (Vec<V3>, Vec<V3>) = (back.iter().map(|p| at(*p)).collect(), top.iter().map(|p| at(*p)).collect());
    let middle: Vec<V3> = back.iter().zip(&top).map(|(b, t)| mul(add(*b, *t), 0.5)).collect();
    for sgn in [-1.0f32, 1.0] {
        let edge: Vec<V3> = middle.iter().zip(&wide).map(|(m, w)| add(*m, mul(across, sgn * w[0].max(0.0)))).collect();
        ribbon(&mut k.mid, &back, &edge, &middle);
        ribbon(&mut k.mid, &top, &edge, &middle);
    }
}

/// A smooth curve through `c` (Catmull-Rom), `per` steps a span.
fn spline(c: &[P2], per: u32) -> Vec<P2> {
    let n = c.len();
    if n < 3 {
        return c.to_vec();
    }
    let at = |i: isize| c[i.clamp(0, n as isize - 1) as usize];
    let mut out = Vec::with_capacity((n - 1) * per as usize + 1);
    for i in 0..n as isize - 1 {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for s in 0..per {
            let t = s as f32 / per as f32;
            out.push(std::array::from_fn(|k| 0.5 * (2.0 * p1[k] + (p2[k] - p0[k]) * t + (2.0 * p0[k] - 5.0 * p1[k] + 4.0 * p2[k] - p3[k]) * t * t + (3.0 * p1[k] - p0[k] - 3.0 * p2[k] + p3[k]) * t * t * t)));
        }
    }
    out.push(c[n - 1]);
    out
}

/// The surface between two lines of as many points, smooth along them and
/// facing away from `inside` (a point for each pair).
fn ribbon(m: &mut MeshBuilder, a: &[V3], b: &[V3], inside: &[V3]) {
    let n = a.len().min(b.len()).min(inside.len());
    if n < 2 {
        return;
    }
    let base = m.mesh.vertices.len() as u32;
    for i in 0..n {
        let (p, q) = (i.saturating_sub(1), (i + 1).min(n - 1));
        let along = add(sub(a[q], a[p]), sub(b[q], b[p]));
        // Where the two lines meet (a point), the last station's width.
        let w = (0..=i).rev().map(|j| sub(b[j], a[j])).find(|w| dot(*w, *w) > 1e-10).unwrap_or([0.0, 1.0, 0.0]);
        let mut nn = normalize(cross(along, w));
        if dot(nn, sub(mul(add(a[i], b[i]), 0.5), inside[i])) < 0.0 {
            nn = mul(nn, -1.0);
        }
        m.vertex(a[i], nn);
        m.vertex(b[i], nn);
    }
    for i in 0..n as u32 - 1 {
        let p = base + i * 2;
        m.quad(p, p + 1, p + 3, p + 2);
    }
}

/// The finial on the cap: a waisted six-sided bud with a rib and a dart on
/// every face, six leaves curling out of its top over the corners and a
/// four-sided spike.
fn finial(k: &mut Kit) {
    let hex = corner(0);
    const BUD: [P2; 8] = [[0.08, Y_CAP], [0.066, 0.925], [0.053, 0.934], [0.045, 0.946], [0.04, 0.96], [0.037, 0.975], [0.032, 0.992], [0.022, Y_SPIKE]];
    lathe(&mut k.dark, O, 6, hex, &BUD, false);
    for i in 0..6u32 {
        leaf(k, corner(i));
        // The rib up this face of the bud and the dart at its foot.
        let (out, across) = (dir(side(i)), dir(side(i) + sh::PI * 0.5));
        let rib: Vec<V3> = BUD[..5].iter().map(|p| add(mul(out, p[0] * C30 + 0.001), [0.0, p[1], 0.0])).collect();
        bar(&mut k.mid, &rib, across, &|t| 0.011 - 0.005 * t, [-0.0045, 0.0045], false, true);
        lathe(&mut k.mid, add(mul(out, 0.08 * C30 + 0.003), [0.0, Y_CAP - 0.004, 0.0]), 4, side(i), &[[0.0, -0.011], [0.0075, 0.0], [0.0, 0.014]], false);
    }
    // The spike: a corner to the front.
    lathe(&mut k.mid, O, 4, sh::PI * 0.5, &[[0.02, Y_SPIKE - 0.004], [0.03, Y_SPIKE + 0.004], [0.037, Y_SPIKE + 0.013], [0.0, HEIGHT]], false);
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

/// Where bollard `i` of `n` stands (x along the row, z back from it) and
/// its size as a share of the middle one's.
fn stand(i: u32, n: u32, spacing: f32, bow: f32, flank: f32) -> (P2, f32) {
    let x = (i as f32 - (n - 1) as f32 * 0.5) * spacing;
    let end = ((n - 1) as f32 * 0.5 * spacing).max(1e-6);
    let t = x / end;
    ([x, -bow * t * t], flank + (1.0 - flank) * (1.0 - x.abs() / spacing.max(1e-6)).max(0.0))
}

pub fn make(v: &Values, seed: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let s = (v.f("height") / HEIGHT).max(0.05);
    let n = (v.f("count").round() as u32).clamp(1, 16);
    let (spacing, bow, flank) = (v.f("spacing"), v.f("bow"), v.f("flank").clamp(0.1, 1.0));
    let (base_rgb, light) = (v.color("color"), v.color("light"));
    let mut all: [Mesh; PARTS] = Default::default();
    for i in 0..n {
        let own = seed ^ i.wrapping_mul(0x9e37_79b9);
        let mut k = Kit { d, ..Kit::default() };
        plinth(&mut k, own);
        block(&mut k, own);
        band(&mut k, own);
        shaft(&mut k, own);
        cornice(&mut k, own);
        finial(&mut k);
        let (at, size) = stand(i, n, spacing, bow, flank);
        for (to, m) in all.iter_mut().zip(k.parts()) {
            let mut m = done(m);
            geo::transform(&mut m, [s * size; 3], [at[0], 0.0, at[1]]);
            geo::merge(to, &m);
        }
    }
    let [ink, s0, s1, s2, s3, dark, mid, lit, slate, streak, rub, glass, deep, heart, ground] = all;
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
        Part::new(streak, tint(SLATE, STREAK)).material("stone"),
        Part::new(rub, tint(STONE, RUBBED)).material("stone"),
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
        let Some(a) = reg.get("city-bollards") else { panic!("the asset is not in this build") };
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

    /// The three bollards stay inside Evani.commons' budget (100,000
    /// triangles at High) with room to spare, Low draws no more, they
    /// stand on the ground, the middle one is as high as it says, every
    /// part is sound and the painted parts carry their materials.
    #[test]
    fn the_bollards_stay_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("city-bollards: {th} triangles at High, {tl} at Low");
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
        assert!((hi[1] - HEIGHT).abs() < 1e-3 && lo[1].abs() < 1e-4, "{} to {} high", lo[1], hi[1]);
        // A row of three: the tall one in the middle on the origin, one
        // standing back to either side.
        assert!((hi[0] + lo[0]).abs() < 0.03, "the row is off its middle: {} and {}", lo[0], hi[0]);
        assert!(hi[0] > SPACING && hi[0] < SPACING + R_PLINTH, "the row reaches {}", hi[0]);
        assert!(hi[2] < R_PLINTH + 1e-3 && lo[2] < -BOW && lo[2] > -BOW - R_PLINTH, "the row runs {} to {} deep", lo[2], hi[2]);
    }

    /// The same seed makes the same bollards; another seed moves only the
    /// pen work, the stones' joints and tones, never the shape.
    #[test]
    fn the_seed_moves_the_pen_work_only() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        // Parts 5 to 8 are the iron and the slate, 11 to 14 the jewels.
        for i in [5usize, 6, 7, 8, 11, 12, 13, 14] {
            assert_eq!(a[i].mesh, other[i].mesh, "part {i} moved with the seed");
        }
        assert_ne!(a[0].mesh, other[0].mesh, "the pen strokes did not move");
        assert_ne!(a[9].mesh, other[9].mesh, "the brush streaks did not move");
        // A stroke stands a hair off its face: the bounds agree to that.
        let ((la, ha), (lo, ho)) = (bounds(&a), bounds(&other));
        for c in 0..3 {
            assert!((la[c] - lo[c]).abs() < 2.0 * LIFT && (ha[c] - ho[c]).abs() < 2.0 * LIFT, "the bounds moved with the seed");
        }
    }

    /// The height sizes the bollards and leaves the row where it stands;
    /// the count, the spacing, the bow and the flank lay the row out.
    #[test]
    fn the_row_is_laid_out_as_asked() {
        let tall = made(&[("height", 1.4)], 1, 1.0);
        let (lo, hi) = bounds(&tall);
        assert!((hi[1] - 1.4).abs() < 2e-3 && lo[1].abs() < 1e-4, "{} high", hi[1]);
        let one = made(&[("count", 1.0)], 1, 1.0);
        let (lo, hi) = bounds(&one);
        assert!(hi[0] < R_PLINTH + 1e-3 && lo[0] > -R_PLINTH - 1e-3 && lo[2] > -R_PLINTH - 1e-3, "one bollard spans {lo:?} to {hi:?}");
        // Parts 5 to 7 are the iron: the shape, the same on every bollard.
        let three = made(&[], 1, 1.0);
        assert!(count(&one[5..8]) * 3 == count(&three[5..8]), "three bollards are not three times one");
        // A straight, even row of five.
        let row = made(&[("count", 5.0), ("spacing", 1.2), ("bow", 0.0), ("flank", 1.0)], 1, 1.0);
        let (lo, hi) = bounds(&row);
        // The end ones' plinths reach a little under their corner radius
        // beyond their middles (the plan is turned 10 degrees).
        let reach = R_PLINTH * (sh::PI / 18.0).cos();
        assert!((hi[0] - 2.4 - reach).abs() < 2e-3 && (lo[0] + 2.4 + reach).abs() < 2e-3, "the row of five spans {} to {}", lo[0], hi[0]);
        assert!(lo[2] > -R_PLINTH - 1e-3 && hi[2] < R_PLINTH + 1e-3, "the straight row bows: {} to {}", lo[2], hi[2]);
        // The lesser ones are the flank's share of the tall one.
        for (i, want) in [(0u32, FLANK), (1, 1.0), (2, FLANK)] {
            let (at, size) = stand(i, 3, SPACING, BOW, FLANK);
            assert!((size - want).abs() < 1e-6, "bollard {i} is {size} of the tall one");
            assert!((at[0] - (i as f32 - 1.0) * SPACING).abs() < 1e-6 && (at[1] + if i == 1 { 0.0 } else { BOW }).abs() < 1e-6, "bollard {i} stands at {at:?}");
        }
    }

    /// The jewels glow: their parts are the glow material, one on each
    /// face of each shaft at its height, and the tiers stack in order.
    #[test]
    fn the_jewels_glow_on_every_face() {
        let parts = made(&[("count", 1.0)], 1, 1.0);
        for i in [11usize, 12, 13] {
            assert!(parts[i].surface.is_some(), "part {i} of the jewels is not painted");
        }
        let glass = &parts[11];
        // Four petals' pale halves on each of six faces.
        assert_eq!(glass.mesh.indices.len() / 3, 24, "the pale halves");
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for v in &glass.mesh.vertices {
            lo = lo.min(v[1]);
            hi = hi.max(v[1]);
            let out = (v[0] * v[0] + v[2] * v[2]).sqrt();
            assert!(out > R_CORE * C30 && out < R_CORE + 0.01, "a jewel lies {out} from the axis");
        }
        assert!((lo - (JEWEL - JEWEL_HALF[1])).abs() < 1e-4 && (hi - (JEWEL + JEWEL_HALF[1])).abs() < 1e-4, "the jewels span {lo} to {hi}");
        const _: () = assert!(Y_PLINTH < Y_BLOCK && Y_BLOCK < Y_BAND && Y_BAND < Y_BAND_TOP && Y_BAND_TOP < Y_SHAFT && Y_SHAFT < JEWEL && JEWEL < Y_SHAFT_TOP && Y_SHAFT_TOP < Y_CAP && Y_CAP < Y_SPIKE && Y_SPIKE < HEIGHT);
        const _: () = assert!(R_PLINTH > R_BLOCK && R_BLOCK > R_CORNICE && R_CORNICE > R_BAND && R_BAND > R_SILL && R_SILL > R_CORE);
    }

    /// The shapes the tracery is drawn from: a pointed arch comes to its
    /// point on its middle line, the arch struck inside it is parallel to
    /// it, a quatrefoil has four cusps nearer its middle than its lobes
    /// and a barbed one four points on its axes.
    #[test]
    fn arches_point_and_foils_cusp() {
        let (pts, rise) = pointed(1.0, 1.0, 12);
        assert!((rise - 0.866).abs() < 1e-3, "an equilateral arch rises {rise}");
        assert!(pts[12][0].abs() < 1e-5 && (pts[12][1] - rise).abs() < 1e-5, "its point is at {:?}", pts[12]);
        assert!((pts[0][0] + 0.5).abs() < 1e-5 && (pts[24][0] - 0.5).abs() < 1e-5 && pts[0][1].abs() < 1e-5);
        let (_, lancet) = pointed(1.0, 2.0, 12);
        assert!(lancet > rise, "a lancet is no taller: {lancet}");
        // The inner arch keeps the outer one's centres: its radius is the
        // inset shorter.
        let [w2, k2] = within(1.0, 1.0, 0.1);
        assert!((w2 - 0.8).abs() < 1e-6 && (k2 * w2 - 0.9).abs() < 1e-6, "the inner arch is {w2} wide, radius {}", k2 * w2);
        let foil = quatrefoil([0.0, 0.0], 1.0, 16);
        assert_eq!(foil.len(), 64);
        let far = |p: &P2| (p[0] * p[0] + p[1] * p[1]).sqrt();
        let (near, wide) = (foil.iter().map(far).fold(f32::MAX, f32::min), foil.iter().map(far).fold(0.0, f32::max));
        assert!(near > 0.2 && near < 0.4 && wide > 0.9 && wide <= 1.0, "cusps at {near}, lobes to {wide}");
        for q in 0..4 {
            assert!((far(&foil[q * 16]) - near).abs() < 1e-4, "lobe {q} starts {} out", far(&foil[q * 16]));
        }
        let b = barbed([0.0, 0.0], [1.0, 1.2], 0.5, 8);
        assert_eq!(b.len(), 64);
        assert!((b[0][0] - 0.5 * (0.5f32).sqrt()).abs() < 1e-5 && (b[0][1] + 0.5 * (0.5f32).sqrt()).abs() < 1e-5, "it starts at {:?}", b[0]);
        assert!((b[8][0] - 1.0).abs() < 1e-5 && b[8][1].abs() < 1e-5, "its right point is at {:?}", b[8]);
        assert!(b[24][0].abs() < 1e-5 && (b[24][1] - 1.2).abs() < 1e-5, "its top point is at {:?}", b[24]);
        assert!(b.iter().all(|p| far(p) <= 1.2 + 1e-5 && far(p) >= 0.5 - 1e-5), "a point strays");
    }
}
