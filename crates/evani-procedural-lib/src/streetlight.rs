// evani-block mod: feature = "city-streetlights"
//! Streetlights, Gothic Hand-Drawn (city-streetlights; Evani.commons column
//! 162): a cast-iron lamp standard built as a piece of Gothic
//! micro-architecture, as its reference draws one. Everything stands on a
//! six-sided plan with a corner to the front; the two arms leave the shaft
//! through the faces to either side.
//!
//! From the ground up: a stone plinth of two courses, each of six separate
//! chamfered stones over a dark bed (so every joint is a real groove that
//! reads as an ink line), hatched with pen strokes; an iron base box whose
//! six faces carry blind tracery (two lancets under a pointed arch with a
//! quatrefoil in its head) between corner piers that each carry a
//! pinnacle; six flying ribs sweeping in to a small open arcade; a moulded
//! collar; a lower shaft of six round colonnettes (bell bases, capitals)
//! round a dark core, joined by pointed arches under a second collar with
//! six pinnacles; a slimmer upper shaft of the same make; the top collar,
//! where the arms spring; and a crown: a small open tabernacle of posts,
//! arches and gables with six pinnacles, a concave six-sided spire, a
//! turned knop and a four-sided spear.
//!
//! Each arm is a moulded rib that rises from the top collar and turns over
//! like half a pointed arch, ending in a hook; under it two lighter arcs
//! meet in a hanging cusp, and between them and the rib sit three rings
//! with quatrefoils (open tracery); a volute curls up from its outer end,
//! a small scroll turns out at the hook and leaf crockets stand on its
//! back. A ring hangs from the hook and a lantern from the ring: a turned
//! cap, a six-sided roof with a gablet (a quatrefoil light in each) on
//! every face and a pinnacle on every corner, a tapering cage of six
//! glowing panes behind cusped pointed arches, a rim, a skirt with small
//! lights and a turned drop ending in a spike.
//!
//! The style is in the shapes and the tones: every form is faceted or
//! turned, so the engine's ink outline finds its edges; the iron is laid in
//! three near tones of one cold blue-grey (recesses, bodies, mouldings)
//! with pale rubbed strokes on the lit side as real, thin geometry, the
//! stone in three paler tones with dark and pale pen strokes, and the
//! glass glows a pale ice blue under darker brush streaks. In a game
//! without the recipe stage the painted parts draw flat in their tones.
//!
//! Written fresh for Evani.Dev. The stacked tiers on one rotated plan and
//! the pinnacle (shaft, flared tiers, spirelet) follow how Gothic masons
//! set them out (a plan first, the elevation stacked from it); the tracery
//! follows bar tracery (lancets under an arch, a foiled circle in the
//! head, foils meeting in cusps); the faceted and turned forms are the
//! usual lathe (a profile turned round an axis) at a few sides.

use evani_procedural::build as b;
use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, Part, Values, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the height to the spear's tip and how far each lantern
/// hangs from the shaft's middle (m).
pub const HEIGHT: f32 = 4.4;
pub const REACH: f32 = 0.93;
/// The iron's colour (linear) and the lamps' light.
pub const COLOR: V3 = [0.077, 0.079, 0.088];
pub const LIGHT: V3 = [0.7, 0.87, 0.96];
/// The plinth's stone (linear) and the ink of joints and pen strokes.
const STONE: V3 = [0.098, 0.1, 0.11];
const INK: V3 = [0.008, 0.009, 0.014];
/// The iron's three tones over its colour (recesses, bodies, mouldings),
/// the pale rubbed strokes and the stone's three tones over its own.
const TONES: [f32; 3] = [0.3, 1.0, 2.35];
const RUBBED: f32 = 6.4;
const STONES: [f32; 3] = [0.5, 1.0, 1.55];
/// How far a pen stroke or a painted patch stands off its face (m).
const LIFT: f32 = 0.0025;
/// The top collar's top, where the arms spring (m), and the lantern's top
/// under its ring.
pub const SPRING: f32 = 3.21;
pub const LANTERN_TOP: f32 = 3.43;
/// The lantern's height from its cap to its drop's tip (m).
pub const LANTERN: f32 = 1.13;
const UP: V3 = [0.0, 1.0, 0.0];
const C30: f32 = 0.866_025_4;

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

/// The six-sided plan: corner `i`'s angle (a corner faces +z, the front)
/// and face `i`'s (between corners `i` and `i + 1`).
fn corner(i: u32) -> f32 {
    sh::PI * 0.5 + i as f32 * sh::PI / 3.0
}

fn side(i: u32) -> f32 {
    corner(i) + sh::PI / 6.0
}

/// A curve's steps at mesh density `d`.
fn steps(n: u32, d: f32) -> u32 {
    ((n as f32 * d).round() as u32).max(3)
}

/// The meshes the lamp is laid into, by tone.
#[derive(Default)]
struct Kit {
    /// The plinth's stones in their three tones.
    stone: [MeshBuilder; 3],
    /// The iron: recesses and cores, bodies, mouldings.
    dark: MeshBuilder,
    mid: MeshBuilder,
    lit: MeshBuilder,
    /// Pale rubbed strokes, dark ink (joints, pen strokes).
    rub: MeshBuilder,
    ink: MeshBuilder,
    /// The glowing glass and the brush streaks on it.
    glass: MeshBuilder,
    streak: MeshBuilder,
    /// The mesh density.
    d: f32,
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

/// A round turned piece: `prof` (radius, height over `c`, walked upwards)
/// turned smoothly in `sides` steps.
fn turned(m: &mut MeshBuilder, c: V3, prof: &[P2], sides: u32) {
    let mut t = b::revolve(prof, sides);
    geo::transform(&mut t, [1.0; 3], c);
    geo::merge(&mut m.mesh, &t);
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

/// A pointed arch as a bar on frame `f`: its middle at u = `at[0]`, its
/// feet at v = `at[1]`, its jambs running down to v = `at[2]`; `size` is
/// its width, its arcs' radius over that width and the bar's own width.
/// Its point's height.
fn arch(m: &mut MeshBuilder, f: &Frame, at: [f32; 3], size: [f32; 3], d: P2, back: bool, n: u32) -> f32 {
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

/// A ring with a quatrefoil in it, as bars on frame `f`.
fn foiled(k: &mut Kit, f: &Frame, c: P2, r: f32, bw: f32, d: P2, back: bool) {
    let n = steps(20, k.d);
    let circle: Vec<P2> = arc(c, r, 0.0, sh::TAU, n).into_iter().take(n as usize).collect();
    strip(&mut k.mid, &f.all(&circle), f.n, bw, d, true, back);
    let foil = quatrefoil(c, r - bw * 0.4, steps(7, k.d));
    strip(&mut k.lit, &f.all(&foil), f.n, bw * 0.62, [d[0] * 0.8, d[1] * 0.8], true, back);
}

/// A pinnacle `h` high standing on `c`, four-sided, a flat to `phase`:
/// a shaft, two flared tiers and a spirelet.
fn pinnacle(k: &mut Kit, c: V3, h: f32, phase: f32) {
    let w = h * 0.1;
    let prof = [
        [w, 0.0],
        [w, 0.3 * h],
        [1.5 * w, 0.33 * h],
        [1.5 * w, 0.365 * h],
        [0.85 * w, 0.42 * h],
        [0.64 * w, 0.56 * h],
        [1.12 * w, 0.59 * h],
        [1.12 * w, 0.62 * h],
        [0.5 * w, 0.69 * h],
        [0.34 * w, 0.8 * h],
        [0.6 * w, 0.825 * h],
        [0.6 * w, 0.85 * h],
        [0.0, h],
    ];
    lathe(&mut k.mid, c, 4, phase + sh::PI * 0.25, &prof, false);
}

/// One course of the plinth: six stones round the plan, each turning a
/// corner, their joints in the faces' middles, their tops chamfered, over
/// a dark bed; pen strokes on their faces.
fn course(k: &mut Kit, r: f32, y: P2, chamfer: f32, seed: u32, id: u32) {
    let (y0, y1) = (y[0], y[1]);
    let gap = 0.007;
    // The bed stops under the chamfer, so it never shows through it.
    lathe(&mut k.ink, [0.0; 3], 6, corner(0), &[[r - 0.016, y0], [r - 0.016, y1 - chamfer - 0.006]], true);
    let shrink = 1.0 - chamfer / (r * C30);
    for i in 0..6u32 {
        let c = mul(dir(corner(i)), r);
        let (next, prev) = (mul(dir(corner(i + 1)), r), mul(dir(corner(i + 5)), r));
        // The joints: each face's middle, a gap's half back towards the corner.
        let joint = |o: V3| {
            let mid = mul(add(c, o), 0.5);
            add(mid, mul(normalize(sub(c, mid)), gap * 0.5))
        };
        let (jn, jp) = (joint(next), joint(prev));
        let plan = [c, jn, mul(jn, 0.35), mul(c, 0.35), mul(jp, 0.35), jp];
        let at = |h: f32, f: f32| -> Vec<V3> { plan.iter().enumerate().map(|(q, p)| if q == 0 || q == 1 || q == 5 { [p[0] * f, h, p[2] * f] } else { [p[0], h, p[2]] }).collect() };
        let (foot, shoulder, top) = (at(y0, 1.0), at(y1 - chamfer, 1.0), at(y1, shrink));
        let tone = (sh::range(seed ^ 0x51ab, id * 8 + i, 1, 0.0, 3.0) as usize).min(2);
        let m = &mut k.stone[tone];
        loft(m, &foot, &shoulder);
        loft(m, &shoulder, &top);
        face(m, &top, sub(mean(&top), UP));
    }
    // Pen work on each face: dark strokes slanting one way, pale scratches.
    for i in 0..6u32 {
        let f = Frame::face([0.0, y0, 0.0], i, r).lift(LIFT);
        let (half, high) = (r * 0.5 - 0.05, y1 - y0 - chamfer - 0.025);
        let count = (9.0 * k.d * (high / 0.15).clamp(0.4, 1.6)) as u32;
        for q in 0..count {
            let rn = |n: u32, a: f32, c: f32| sh::range(seed ^ 0x9e37, id * 4096 + i * 64 + q, n, a, c);
            let (u, v, l) = (rn(1, -half, half), rn(2, 0.02, high), rn(3, 0.03, 0.08).min(high * 0.6));
            let v = v.min(high - l * 0.9).max(0.015);
            if rn(4, 0.0, 1.0) < 0.6 {
                stroke(&mut k.ink, &f, [u, v], [u + l * 0.45, v + l * 0.9], rn(5, 0.004, 0.007));
            } else {
                stroke(&mut k.rub, &f, [u, v], [u + l * 0.9, v + l * 0.3], rn(5, 0.004, 0.006));
            }
        }
    }
}

/// The plinth and the iron base on it: the box with its blind tracery and
/// corner piers, their pinnacles, the flying ribs and the small arcade.
fn base(k: &mut Kit, seed: u32) {
    course(k, 0.62, [0.0, 0.22], 0.035, seed, 0);
    course(k, 0.52, [0.22, 0.32], 0.04, seed, 1);
    let o = [0.0f32; 3];
    let hex = corner(0);
    // The box: a moulded foot, a sunk core, a cornice and its flat top.
    lathe(&mut k.mid, o, 6, hex, &[[0.455, 0.32], [0.455, 0.355], [0.42, 0.39]], false);
    lathe(&mut k.dark, o, 6, hex, &[[0.385, 0.39], [0.385, 0.7]], false);
    lathe(&mut k.mid, o, 6, hex, &[[0.4, 0.69], [0.44, 0.71], [0.455, 0.725], [0.455, 0.752]], false);
    lathe(&mut k.lit, o, 6, hex, &[[0.455, 0.752], [0.435, 0.765]], true);
    let n = steps(10, k.d);
    for i in 0..6u32 {
        // Blind tracery on each face: a frame, two lancets under a pointed
        // arch, a quatrefoil in its head.
        let f = Frame::face([0.0, 0.39, 0.0], i, 0.385);
        let d = [0.0, 0.022];
        strip(&mut k.mid, &f.all(&[[-0.15, 0.0], [-0.15, 0.3], [0.15, 0.3], [0.15, 0.0]]), f.n, 0.03, d, true, false);
        arch(&mut k.lit, &f, [0.0, 0.085, 0.015], [0.25, 0.8, 0.024], [0.0, 0.03], false, n);
        for x in [-0.063f32, 0.063] {
            arch(&mut k.mid, &f, [x, 0.085, 0.015], [0.105, 1.0, 0.016], [0.0, 0.02], false, steps(7, k.d));
        }
        foiled(k, &f, [0.0, 0.212], 0.034, 0.012, [0.0, 0.02], false);
        // A pale rubbed line along the arch's lit haunch, and pen strokes in
        // the lancets.
        let (curve, _) = pointed(0.25, 0.8, n);
        let lit: Vec<P2> = curve.iter().take(n as usize).skip(2).map(|p| [p[0] - 0.004, 0.085 + p[1] + 0.004]).collect();
        bar(&mut k.rub, &f.lift(0.03 + LIFT).all(&lit), f.n, &|t| 0.007 * (t * sh::PI).sin().max(0.0).sqrt(), [0.0, 0.001], false, false);
        for q in 0..(5.0 * k.d) as u32 {
            let rn = |c: u32, a: f32, e: f32| sh::range(seed ^ 0x77a1, i * 64 + q, c, a, e);
            let (u, v) = (rn(1, -0.1, 0.09), rn(2, 0.03, 0.12));
            stroke(&mut k.ink, &f.lift(LIFT), [u, v], [u + 0.012, v + rn(3, 0.03, 0.07)], 0.005);
        }
        // The corner pier and its pinnacle.
        let a = corner(i);
        let at = mul(dir(a), 0.425);
        lathe(&mut k.mid, at, 4, a + sh::PI * 0.25, &[[0.074, 0.32], [0.074, 0.36], [0.062, 0.375], [0.062, 0.745], [0.078, 0.76], [0.078, 0.79], [0.05, 0.805]], true);
        pinnacle(k, add(at, [0.0, 0.805, 0.0]), 0.3, a);
        // A flying rib from behind the pier in to the arcade.
        let rib: Vec<V3> = (0..=n).map(|s| {
            let t = s as f32 / n as f32;
            let (p0, p1, p2) = ([0.37f32, 0.765f32], [0.215f32, 0.8f32], [0.2f32, 1.05f32]);
            let q: P2 = std::array::from_fn(|c| (1.0 - t) * (1.0 - t) * p0[c] + 2.0 * t * (1.0 - t) * p1[c] + t * t * p2[c]);
            add(mul(dir(a), q[0]), [0.0, q[1], 0.0])
        }).collect();
        let across = dir(a + sh::PI * 0.5);
        strip(&mut k.mid, &rib, across, 0.05, [-0.016, 0.016], false, true);
        // The open arcade: a post on each corner, an arch on each face.
        lathe(&mut k.mid, mul(dir(a), 0.2), 4, a + sh::PI * 0.25, &[[0.03, 0.765], [0.03, 1.1]], false);
        let g = Frame::face([0.0, 0.765, 0.0], i, 0.2);
        arch(&mut k.lit, &g, [0.0, 0.2, 0.2], [0.155, 0.85, 0.022], [-0.014, 0.014], true, steps(8, k.d));
    }
    lathe(&mut k.dark, o, 6, hex, &[[0.11, 0.765], [0.11, 1.12]], false);
    lathe(&mut k.mid, o, 6, hex, &[[0.215, 1.09], [0.215, 1.15]], false);
}

/// A moulded six-sided collar from `y0` to `y1`, `r` at its widest over a
/// neck of `neck`, its top flat.
fn collar(k: &mut Kit, y0: f32, y1: f32, neck: f32, r: f32) {
    let h = y1 - y0;
    let o = [0.0f32; 3];
    lathe(&mut k.mid, o, 6, corner(0), &[[neck, y0], [r, y0 + 0.22 * h], [r, y0 + 0.52 * h]], false);
    lathe(&mut k.lit, o, 6, corner(0), &[[r, y0 + 0.52 * h], [r * 0.93, y0 + 0.62 * h], [r * 0.93, y0 + 0.85 * h], [r * 0.8, y1]], true);
}

/// One stage of the shaft from `y0` to `y1`: six colonnettes of radius
/// `rc` at `r` round a dark core, pointed arches between their capitals
/// under a band; pale rubbed strokes down their lit sides.
fn stage(k: &mut Kit, y0: f32, y1: f32, r: f32, rc: f32, seed: u32) {
    let o = [0.0f32; 3];
    let head = (r * 1.15).min(y1 - y0);
    let cap = y1 - head;
    lathe(&mut k.dark, o, 6, corner(0), &[[r * 0.68, y0], [r * 0.68, y1]], false);
    lathe(&mut k.mid, o, 6, corner(0), &[[r * 1.04, y1 - head * 0.24], [r * 1.08, y1]], false);
    let sides = steps(8, k.d).max(6);
    for i in 0..6u32 {
        let a = corner(i);
        let at = mul(dir(a), r);
        let (b0, b1) = (rc * 5.5, rc * 3.2);
        let prof = [
            [rc * 1.85, y0],
            [rc * 1.85, y0 + b0 * 0.2],
            [rc * 1.55, y0 + b0 * 0.32],
            [rc * 1.75, y0 + b0 * 0.5],
            [rc * 1.2, y0 + b0 * 0.88],
            [rc, y0 + b0],
            [rc, cap - b1],
            [rc * 1.3, cap - b1 * 0.9],
            [rc * 1.1, cap - b1 * 0.75],
            [rc * 1.65, cap - b1 * 0.2],
            [rc * 1.8, cap - b1 * 0.12],
            [rc * 1.8, cap],
            [0.0, cap],
        ];
        turned(&mut k.mid, at, &prof, sides);
        // Rubbed strokes down the side the light comes from.
        let toward = normalize([-0.55, 0.0, 0.84]);
        let f = Frame { o: add(at, mul(toward, rc + LIFT)), u: [toward[2], 0.0, -toward[0]], v: UP, n: toward };
        let (mut v, top) = (y0 + b0 + 0.02, cap - b1 - 0.02);
        let mut q = 0u32;
        while v < top && q < 8 {
            let l = sh::range(seed ^ 0x3c5, i * 16 + q, 1, 0.07, 0.2).min(top - v);
            let u = sh::range(seed ^ 0x3c5, i * 16 + q, 2, -rc * 0.25, rc * 0.25);
            if l > 0.03 && sh::range(seed ^ 0x3c5, i * 16 + q, 3, 0.0, 1.0) < 0.75 {
                stroke(&mut k.rub, &f, [u, v], [u, v + l], rc * 0.42);
            }
            v += l + sh::range(seed ^ 0x3c5, i * 16 + q, 4, 0.03, 0.1);
            q += 1;
        }
        let g = Frame::face([0.0, cap, 0.0], i, r);
        arch(&mut k.lit, &g, [0.0, 0.0, 0.0], [r - rc * 1.2, 0.9, rc * 0.75], [-rc * 0.5, rc * 0.5], true, steps(8, k.d));
    }
}

/// The shaft: two stages of colonnettes, the collars between them and the
/// pinnacles on the middle one.
fn shaft(k: &mut Kit, seed: u32) {
    collar(k, 1.15, 1.22, 0.2, 0.25);
    stage(k, 1.22, 2.24, 0.15, 0.028, seed);
    collar(k, 2.24, 2.34, 0.16, 0.225);
    for i in 0..6u32 {
        pinnacle(k, add(mul(dir(corner(i)), 0.185), [0.0, 2.325, 0.0]), 0.3, corner(i));
    }
    stage(k, 2.34, 3.11, 0.105, 0.021, seed ^ 0x2);
    collar(k, 3.11, SPRING + 0.02, 0.115, 0.18);
}

/// The crown over the top collar: an open tabernacle with arches, gables
/// and pinnacles, the spire, its knop and the spear.
fn crown(k: &mut Kit) {
    let o = [0.0f32; 3];
    let hex = corner(0);
    lathe(&mut k.dark, o, 6, hex, &[[0.045, 3.2], [0.045, 3.68]], false);
    let n = steps(8, k.d);
    for i in 0..6u32 {
        let a = corner(i);
        lathe(&mut k.mid, mul(dir(a), 0.11), 4, a + sh::PI * 0.25, &[[0.02, 3.2], [0.02, 3.62]], false);
        let f = Frame::face([0.0, 3.2, 0.0], i, 0.11);
        arch(&mut k.lit, &f, [0.0, 0.3, 0.3], [0.09, 0.9, 0.016], [-0.01, 0.01], true, n);
        // A gable over the arch.
        strip(&mut k.mid, &f.all(&[[-0.058, 0.33], [0.0, 0.5], [0.058, 0.33]]), f.n, 0.018, [-0.012, 0.012], false, true);
        pinnacle(k, add(mul(dir(a), 0.125), [0.0, 3.6, 0.0]), 0.39, a);
    }
    lathe(&mut k.mid, o, 6, hex, &[[0.125, 3.6], [0.118, 3.64], [0.088, 3.73], [0.062, 3.83], [0.043, 3.94], [0.03, 4.04]], false);
    let sides = steps(10, k.d).max(6);
    turned(&mut k.lit, o, &[[0.03, 4.04], [0.05, 4.055], [0.05, 4.075], [0.03, 4.09], [0.028, 4.1], [0.04, 4.115], [0.04, 4.13], [0.02, 4.15], [0.018, 4.165]], sides);
    lathe(&mut k.mid, o, 4, hex, &[[0.016, 4.16], [0.062, 4.235], [0.0, HEIGHT]], false);
}

/// A ring standing in the x-y plane round `c`: `big` to its middle line,
/// `small` its own radius.
fn hoop(m: &mut MeshBuilder, c: V3, big: f32, small: f32, n: u32, sides: u32) {
    let base = m.mesh.vertices.len() as u32;
    for i in 0..=n {
        let a = i as f32 / n as f32 * sh::TAU;
        let out = [a.cos(), a.sin(), 0.0];
        for j in 0..=sides {
            let t = j as f32 / sides as f32 * sh::TAU;
            let nn = add(mul(out, t.cos()), [0.0, 0.0, t.sin()]);
            m.vertex(add(add(c, mul(out, big)), mul(nn, small)), nn);
        }
    }
    for i in 0..n {
        for j in 0..sides {
            let (p, q) = (base + i * (sides + 1) + j, base + (i + 1) * (sides + 1) + j);
            m.quad(p, q, q + 1, p + 1);
        }
    }
}

/// The arm's main rib (how far out, how high) at the default reach.
const RIB: [P2; 10] = [[0.1, 3.21], [0.135, 3.37], [0.205, 3.525], [0.33, 3.655], [0.48, 3.755], [0.64, 3.79], [0.78, 3.775], [0.88, 3.715], [0.93, 3.625], [0.935, 3.55]];
/// The two arcs under it: from the hook to the cusp, from the cusp to the
/// shaft.
const ARC_OUT: [P2; 7] = [[0.915, 3.56], [0.86, 3.66], [0.77, 3.715], [0.66, 3.72], [0.56, 3.68], [0.495, 3.575], [0.468, 3.44]];
const ARC_IN: [P2; 6] = [[0.462, 3.425], [0.41, 3.462], [0.34, 3.455], [0.26, 3.4], [0.19, 3.32], [0.14, 3.235]];
/// Where the lantern's ring hangs (out, up) and its size.
const RING: [f32; 3] = [REACH, 3.492, 0.048];

/// How far out a point of the arm is at arm stretch `reach` (1: as drawn).
fn out(u: f32, reach: f32) -> f32 {
    0.1 + (u - 0.1) * reach
}

/// One arm to the side `sx` (-1 or 1): the rib, the arcs and cusp under
/// it, the foiled rings between, its volute, scroll and crockets, and the
/// ring its lantern hangs from.
fn arm(k: &mut Kit, sx: f32, reach: f32, seed: u32) {
    let n: V3 = [0.0, 0.0, 1.0];
    let to = |p: P2| -> V3 { [sx * out(p[0], reach), p[1], 0.0] };
    let all = |ps: &[P2]| -> Vec<V3> { ps.iter().map(|p| to(*p)).collect() };
    let per = steps(6, k.d);
    let rib = spline(&RIB, per);
    // The rib: a broad body with a raised fillet down its middle.
    strip(&mut k.mid, &all(&rib), n, 0.052, [-0.027, 0.027], false, true);
    strip(&mut k.lit, &all(&rib), n, 0.02, [-0.034, 0.034], false, true);
    // Its back's own direction at each point: away from the arch's middle.
    let back = |i: usize| -> P2 {
        let (p, q) = (rib[i.saturating_sub(1)], rib[(i + 1).min(rib.len() - 1)]);
        let (dx, dy) = ((q[0] - p[0]) * reach, q[1] - p[1]);
        let l = (dx * dx + dy * dy).sqrt().max(1e-6);
        let nn = [-dy / l, dx / l];
        if nn[0] * (out(rib[i][0], reach) - out(0.55, reach)) + nn[1] * (rib[i][1] - 3.45) < 0.0 { [-nn[0], -nn[1]] } else { nn }
    };
    let off = |i: usize, h: f32| -> V3 {
        let nn = back(i);
        [sx * (out(rib[i][0], reach) + nn[0] * h), rib[i][1] + nn[1] * h, 0.0]
    };
    // Pale rubbed strokes along its back, broken as a hand breaks them.
    let mut i = (rib.len() as f32 * 0.12) as usize;
    let mut q = 0u32;
    while i + 3 < rib.len() * 9 / 10 {
        let len = 3 + (sh::range(seed ^ 0xa3, q, 1, 0.0, 1.0) * per as f32 * 1.4) as usize;
        let end = (i + len).min(rib.len() - 1);
        let run: Vec<V3> = (i..=end).map(|j| off(j, 0.0225)).collect();
        bar(&mut k.rub, &run, n, &|t| 0.009 * (t * sh::PI).sin().max(0.0).sqrt(), [-0.0275 - LIFT, 0.0275 + LIFT], false, true);
        i = end + 1 + (sh::range(seed ^ 0xa3, q, 2, 0.0, 1.0) * per as f32 * 0.7) as usize;
        q += 1;
    }
    // Leaf crockets standing on its back, leaning out along it.
    for t in [0.36f32, 0.47, 0.58, 0.69] {
        let i = ((rib.len() - 1) as f32 * t) as usize;
        let (p0, nn) = (off(i, 0.02), back(i));
        let along = [sx * nn[1], -nn[0], 0.0];
        let up = [sx * nn[0], nn[1], 0.0];
        let leaf = [p0, add(p0, add(mul(up, 0.028), mul(along, 0.012))), add(p0, add(mul(up, 0.04), mul(along, 0.04))), add(p0, add(mul(up, 0.034), mul(along, 0.066)))];
        bar(&mut k.mid, &leaf, n, &|t| 0.026 * (1.0 - t).powf(0.7), [-0.012, 0.012], false, true);
    }
    // The two arcs under it and the cusp they meet in.
    let (a_out, a_in) = (spline(&ARC_OUT, per), spline(&ARC_IN, per));
    strip(&mut k.mid, &all(&a_out), n, 0.028, [-0.019, 0.019], false, true);
    strip(&mut k.mid, &all(&a_in), n, 0.028, [-0.019, 0.019], false, true);
    bar(&mut k.lit, &all(&[[0.466, 3.45], [0.462, 3.4], [0.452, 3.355]]), n, &|t| 0.036 * (1.0 - t), [-0.016, 0.016], false, true);
    // Open tracery between: three rings with quatrefoils.
    for (c, r) in [([0.365f32, 3.56f32], 0.072f32), ([0.487, 3.662], 0.037), ([0.248, 3.458], 0.034)] {
        let f = Frame { o: to(c), u: [1.0, 0.0, 0.0], v: UP, n };
        foiled(k, &f, [0.0, 0.0], r, 0.014, [-0.015, 0.015], true);
    }
    // A volute curling up from the rib's outer end, a scroll at the hook.
    let coil = |c: P2, r: P2, a: P2, turn: u32| -> Vec<V3> {
        (0..=turn).map(|s| {
            let t = s as f32 / turn as f32;
            let (rr, aa) = (r[0] + (r[1] - r[0]) * t, a[0] + (a[1] - a[0]) * t);
            [sx * (out(c[0], reach) + rr * aa.cos()), c[1] + rr * aa.sin(), 0.0]
        }).collect()
    };
    let turn = steps(16, k.d);
    bar(&mut k.mid, &coil([0.875, 3.805], [0.052, 0.012], [-2.0, 3.6], turn), n, &|t| 0.028 - 0.014 * t, [-0.018, 0.018], false, true);
    bar(&mut k.mid, &coil([0.968, 3.572], [0.034, 0.01], [3.6, -1.2], turn), n, &|t| 0.024 - 0.012 * t, [-0.016, 0.016], false, true);
    // The ring the lantern hangs from.
    hoop(&mut k.mid, to([RING[0], RING[1]]), RING[2], 0.011, steps(18, k.d), steps(6, k.d).max(4));
}

/// A lantern hanging from `c` (its cap's top).
fn lantern(k: &mut Kit, c: V3, seed: u32) {
    let hex = corner(0);
    let at = |r: f32, y: f32, i: u32| add(c, add(mul(dir(corner(i)), r), [0.0, y, 0.0]));
    let sides = steps(8, k.d).max(6);
    // The cap it hangs by, turned; the drop under it too.
    turned(&mut k.mid, c, &[[0.05, -0.095], [0.03, -0.078], [0.03, -0.066], [0.013, -0.052], [0.013, -0.038], [0.024, -0.028], [0.024, -0.014], [0.012, 0.0], [0.012, 0.03], [0.0, 0.03]], sides);
    turned(&mut k.mid, c, &[[0.0, -LANTERN], [0.014, -1.05], [0.034, -1.03], [0.034, -1.015], [0.02, -1.0], [0.02, -0.985], [0.046, -0.97], [0.046, -0.955], [0.072, -0.94]], sides);
    // The roof and its eave.
    lathe(&mut k.mid, c, 6, hex, &[[0.25, -0.365], [0.05, -0.095]], false);
    lathe(&mut k.lit, c, 6, hex, &[[0.225, -0.405], [0.262, -0.39], [0.262, -0.368], [0.248, -0.362]], false);
    // The rim under the cage and the skirt down to the drop.
    lathe(&mut k.mid, c, 6, hex, &[[0.072, -0.94], [0.186, -0.855]], false);
    lathe(&mut k.lit, c, 6, hex, &[[0.186, -0.855], [0.216, -0.845], [0.216, -0.818], [0.2, -0.808]], true);
    let (top, foot, rt, rb) = (-0.405, -0.81, 0.215, 0.196);
    let n = steps(9, k.d);
    for i in 0..6u32 {
        // A rib up each corner of the roof, a pinnacle on each corner of
        // its eave.
        let radial = dir(corner(i));
        strip(&mut k.lit, &[at(0.252, -0.36, i), at(0.05, -0.09, i)], dir(corner(i) + sh::PI * 0.5), 0.02, [-0.01, 0.01], false, true);
        pinnacle(k, at(0.25, -0.365, i), 0.23, corner(i));
        // A mullion down each corner of the cage.
        strip(&mut k.mid, &[at(rb, foot, i), at(rt, top, i)], radial, 0.024, [-0.012, 0.012], false, true);
        // The pane between this corner and the next, its frame leaning as
        // the cage tapers.
        let (b0, b1, t0, t1) = (at(rb, foot, i), at(rb, foot, i + 1), at(rt, top, i), at(rt, top, i + 1));
        let (lo, hi) = (mul(add(b0, b1), 0.5), mul(add(t0, t1), 0.5));
        let v = normalize(sub(hi, lo));
        let mut u = normalize(sub(b1, b0));
        let mut nn = normalize(cross(u, v));
        if dot(nn, dir(side(i))) < 0.0 {
            u = mul(u, -1.0);
            nn = mul(nn, -1.0);
        }
        let f = Frame { o: lo, u, v, n: nn };
        let tall = dot(sub(hi, lo), v);
        let (wb, wt) = (rb * 0.5, rt * 0.5);
        let inside = add(c, [0.0, (top + foot) * 0.5, 0.0]);
        let glass = f.lift(-0.012);
        face(&mut k.glass, &glass.all(&[[-wb, 0.0], [wb, 0.0], [wt, tall], [-wt, tall]]), inside);
        // The pane's head: a pointed arch with two cusps, the spandrels
        // over it closed with iron.
        let (w, spring) = (2.0 * wb - 0.03, tall * 0.64);
        let (curve, rise) = pointed(w, 0.85, n);
        let head = arch(&mut k.lit, &f, [0.0, spring, 0.012], [w, 0.85, 0.016], [-0.004, 0.012], false, n);
        let shut = f.lift(-0.008);
        for sgn in [-1.0f32, 1.0] {
            let corner_pt = [sgn * wt, tall];
            for s in curve.windows(2).take(n as usize) {
                face(&mut k.dark, &shut.all(&[corner_pt, [sgn * s[0][0].abs(), spring + s[0][1]], [sgn * s[1][0].abs(), spring + s[1][1]]]), inside);
            }
            face(&mut k.dark, &shut.all(&[corner_pt, [0.0, spring + rise], [0.0, tall]]), inside);
            // A cusp: a spur off the arch's haunch, in and down.
            let from = curve[(n as usize * 5 / 9).min(curve.len() - 1)];
            let spur = [[sgn * from[0].abs(), spring + from[1]], [sgn * from[0].abs() * 0.62, spring + from[1] * 0.78], [sgn * from[0].abs() * 0.5, spring + from[1] * 0.42]];
            bar(&mut k.lit, &f.all(&spur), f.n, &|t| 0.02 * (1.0 - t), [-0.004, 0.01], false, false);
        }
        strip(&mut k.mid, &f.all(&[[-wb, 0.014], [wb, 0.014]]), f.n, 0.02, [-0.004, 0.012], false, false);
        // Brush streaks on the glass, slanting.
        let paint = f.lift(-0.012 + LIFT);
        for q in 0..(6.0 * k.d) as u32 {
            let rn = |ch: u32, a: f32, e: f32| sh::range(seed ^ 0x61a5, i * 32 + q, ch, a, e);
            let (x, y, l) = (rn(1, -wb * 0.72, wb * 0.5), rn(2, 0.04, head - 0.14), rn(3, 0.05, 0.11));
            stroke(&mut k.streak, &paint, [x, y], [x + l * 0.32, y + l], rn(4, 0.006, 0.012));
        }
        // A gablet on the roof over the pane, a quatrefoil light in it.
        let g = Frame::face(add(c, [0.0, -0.362, 0.0]), i, 0.25);
        let (half, peak) = (0.108f32, 0.16f32);
        let tri = [[-half, 0.0], [0.0, peak], [half, 0.0]];
        face(&mut k.dark, &g.all(&tri), sub(g.o, g.n));
        // Its little roof, back to the lantern's.
        let ridge = add(g.at([0.0, peak]), mul(g.n, -peak * 0.66));
        for sgn in [-1.0f32, 1.0] {
            face(&mut k.mid, &[g.at([sgn * half, 0.0]), g.at([0.0, peak]), ridge], sub(g.at([0.0, peak * 0.3]), g.n));
        }
        strip(&mut k.lit, &g.all(&tri), g.n, 0.016, [0.0, 0.012], false, false);
        let light: Vec<P2> = arc([0.0, 0.058], 0.036, 0.0, sh::TAU, 8).into_iter().take(8).collect();
        face(&mut k.glass, &g.lift(LIFT).all(&light), sub(g.o, g.n));
        let foil = quatrefoil([0.0, 0.058], 0.04, steps(6, k.d));
        strip(&mut k.mid, &g.all(&foil), g.n, 0.009, [0.0, 0.01], true, false);
        // A small light in the skirt under the pane.
        let (s0, s1, s2) = (at(0.186, -0.855, i), at(0.186, -0.855, i + 1), mul(add(at(0.072, -0.94, i), at(0.072, -0.94, i + 1)), 0.5));
        let mid = mul(add(add(s0, s1), s2), 1.0 / 3.0);
        let pull = |p: V3, t: f32| add(add(mid, mul(sub(p, mid), t)), mul(normalize([dir(side(i))[0], -1.2, dir(side(i))[2]]), LIFT));
        face(&mut k.glass, &[pull(s0, 0.45), pull(s1, 0.45), pull(s2, 0.5)], inside);
    }
}

fn done(m: MeshBuilder) -> Mesh {
    let mut m = m.finish();
    sh::fix_winding(&mut m);
    m
}

/// The iron in the tone `rgb`: the catalogue's layered concrete surface,
/// aged, tinted to a dark cold grey, so it draws as a matt wash with a
/// soft mottle and a fine grain (the concrete road's cast surface, column
/// 150, with its patches kept close in tone).
fn iron(rgb: V3, seed: u32) -> Surface {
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
        .number(8, 1.0)
        .number(9, 0.45)
        .seed(seed)
        .scale(0.6)
}

/// The plinth's stone in the tone `rgb`: the same surface, rough cast and
/// a little weathered.
fn stone(rgb: V3, seed: u32) -> Surface {
    surface::concrete_preset(presets::CONCRETE_SMOOTH, 3).tint(rgb).number(8, 0.25).seed(seed)
}

pub fn make(v: &Values, seed: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let s = (v.f("height") / HEIGHT).max(0.05);
    // The arms' stretch: the reach is in metres, whatever the height.
    let reach = ((v.f("reach") / s - 0.1) / (RING[0] - 0.1)).clamp(0.3, 6.0);
    let (base_rgb, light) = (v.color("color"), v.color("light"));
    let mut k = Kit { d, ..Kit::default() };
    base(&mut k, seed);
    shaft(&mut k, seed);
    crown(&mut k);
    for sx in [-1.0f32, 1.0] {
        arm(&mut k, sx, reach, seed ^ if sx < 0.0 { 0x11 } else { 0x22 });
        lantern(&mut k, [sx * out(RING[0], reach), LANTERN_TOP, 0.0], seed ^ if sx < 0.0 { 0x33 } else { 0x44 });
    }
    let sized = |m: MeshBuilder| {
        let mut m = done(m);
        geo::transform(&mut m, [s; 3], [0.0; 3]);
        m
    };
    let glow = presets::GLOW_BULB_WHITE.variant(0).extras(0).set_colour(0, light).number(0, 1.4 / 8.0).seed(seed ^ 0x9);
    let [s0, s1, s2] = k.stone;
    let mut parts = vec![
        Part::new(sized(k.ink), INK).material("stone"),
        Part::surfaced(sized(s0), stone(tint(STONE, STONES[0]), seed ^ 0x1)),
        Part::surfaced(sized(s1), stone(tint(STONE, STONES[1]), seed ^ 0x2)),
        Part::surfaced(sized(s2), stone(tint(STONE, STONES[2]), seed ^ 0x3)),
        Part::surfaced(sized(k.dark), iron(tint(base_rgb, TONES[0]), seed ^ 0x4)),
        Part::surfaced(sized(k.mid), iron(tint(base_rgb, TONES[1]), seed ^ 0x5)),
        Part::surfaced(sized(k.lit), iron(tint(base_rgb, TONES[2]), seed ^ 0x6)),
        Part::new(sized(k.rub), tint(base_rgb, RUBBED)).material("stone"),
        Part::surfaced(sized(k.glass), glow),
        Part::new(sized(k.streak), [light[0] * 0.5, light[1] * 0.56, light[2] * 0.62]).material("stone"),
    ];
    parts.retain(|p| !p.mesh.indices.is_empty());
    Output::Parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(o: &Output) -> usize {
        match o {
            Output::Mesh(m) => m.indices.len() / 3,
            Output::Parts(p) => p.iter().map(|x| x.mesh.indices.len() / 3).sum(),
            Output::Module => 0,
        }
    }

    fn made(set: &[(&str, f32)], seed: u32, density: f32) -> Vec<Part> {
        let reg = crate::registry();
        let Some(a) = reg.get("city-streetlights") else { panic!("the asset is not in this build") };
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

    /// The lamp stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more, it stands on the
    /// ground and is as high as it says, every part is sound and the
    /// painted parts carry their materials.
    #[test]
    fn the_lamp_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&Output::Parts(high.clone())), count(&Output::Parts(low)));
        println!("city-streetlights: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 20_000 && th < 90_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(high.len(), 10, "a part is empty");
        assert_eq!(high.iter().filter(|p| p.surface.is_some()).count(), 7, "the painted parts");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= 0.0), "under the ground");
            assert!(p.mesh.vertices.iter().all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-2), "a normal is not a unit");
        }
        let (lo, hi) = bounds(&high);
        assert!((hi[1] - HEIGHT).abs() < 1e-3 && lo[1].abs() < 1e-4, "{} to {} high", lo[1], hi[1]);
        // The plinth is the widest thing on the ground, the lanterns the
        // widest thing in the air: two arms, one to either side.
        assert!((hi[0] + lo[0]).abs() < 1e-3, "the arms differ: {} and {}", lo[0], hi[0]);
        assert!(hi[0] > REACH + 0.2 && hi[0] < REACH + 0.35, "the lanterns reach {}", hi[0]);
        assert!(hi[2] < 0.63 && lo[2] > -0.63, "deeper than its plinth: {} to {}", lo[2], hi[2]);
    }

    /// The same seed makes the same lamp; another seed moves only its pen
    /// work and its stones' tones, never its shape.
    #[test]
    fn the_seed_moves_the_pen_work_only() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        // Parts 4 to 6 are the iron, 8 the glass: the shape.
        for i in [4usize, 5, 6, 8] {
            assert_eq!(a[i].mesh, other[i].mesh, "part {i} moved with the seed");
        }
        assert_ne!(a[0].mesh, other[0].mesh, "the pen strokes did not move");
        assert_eq!(bounds(&a), bounds(&other));
    }

    /// The height sizes the whole lamp; the reach moves the lanterns out
    /// and in, in metres, and leaves the shaft alone.
    #[test]
    fn height_and_reach_do_what_they_say() {
        let tall = made(&[("height", 8.8)], 1, 1.0);
        let (lo, hi) = bounds(&tall);
        assert!((hi[1] - 8.8).abs() < 2e-3 && lo[1].abs() < 1e-4, "{} high", hi[1]);
        // Twice the height, the same reach: the lanterns hang no further out.
        assert!(hi[0] < REACH + 0.75, "the lanterns reach {} on the tall lamp", hi[0]);
        let wide = made(&[("reach", 1.6)], 1, 1.0);
        let (_, hw) = bounds(&wide);
        assert!((hw[0] - bounds(&made(&[], 1, 1.0)).1[0] - (1.6 - REACH)).abs() < 0.03, "the wide lamp reaches {}", hw[0]);
        assert!((hw[1] - HEIGHT).abs() < 1e-3, "the reach changed the height");
    }

    /// The glass glows: its part is the glow material in the lamp colour,
    /// and each lantern hangs under its arm, clear of the ground.
    #[test]
    fn the_lanterns_hang_and_glow() {
        let parts = made(&[], 1, 1.0);
        let glass = &parts[8];
        assert!(glass.surface.is_some(), "the glass is not painted");
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for v in &glass.mesh.vertices {
            lo = lo.min(v[1]);
            hi = hi.max(v[1]);
            assert!(v[0].abs() > REACH - 0.3, "glass by the shaft at {}", v[0]);
        }
        assert!(lo > LANTERN_TOP - LANTERN && hi < LANTERN_TOP, "the glass spans {lo} to {hi}");
        const _: () = assert!(LANTERN_TOP - LANTERN > 2.1 && LANTERN_TOP < RING[1] && RING[1] < HEIGHT);
    }

    /// The shapes the tracery is drawn from: a pointed arch comes to its
    /// point on its middle line, a quatrefoil has four cusps nearer its
    /// middle than its lobes.
    #[test]
    fn arches_point_and_foils_cusp() {
        let (pts, rise) = pointed(1.0, 1.0, 12);
        assert!((rise - 0.866).abs() < 1e-3, "an equilateral arch rises {rise}");
        assert!(pts[12][0].abs() < 1e-5 && (pts[12][1] - rise).abs() < 1e-5, "its point is at {:?}", pts[12]);
        assert!((pts[0][0] + 0.5).abs() < 1e-5 && (pts[24][0] - 0.5).abs() < 1e-5 && pts[0][1].abs() < 1e-5);
        let (_, lancet) = pointed(1.0, 2.0, 12);
        assert!(lancet > rise, "a lancet is no taller: {lancet}");
        let foil = quatrefoil([0.0, 0.0], 1.0, 16);
        assert_eq!(foil.len(), 64);
        let far = |p: &P2| (p[0] * p[0] + p[1] * p[1]).sqrt();
        let (near, wide) = (foil.iter().map(far).fold(f32::MAX, f32::min), foil.iter().map(far).fold(0.0, f32::max));
        assert!(near > 0.2 && near < 0.4 && wide > 0.9 && wide <= 1.0, "cusps at {near}, lobes to {wide}");
        // Each lobe starts on a cusp.
        for q in 0..4 {
            assert!((far(&foil[q * 16]) - near).abs() < 1e-4, "lobe {q} starts {} out", far(&foil[q * 16]));
        }
    }
}
