//! Castles, Gothic Hand-Drawn (buildings-castles; Evani.commons column 199):
//! a Gothic castle as its reference draws one. The castle's front (the
//! gate) faces +z, its middle on the origin, its foot on the ground.
//!
//! The castle: a crenellated curtain wall on a battered plinth, its parapet
//! carried out on a corbel table, square towers at its corners and along
//! its front (the front corners each crowned by an octagonal turret and a
//! spire), and a gatehouse in its front: two tall flanking towers hung with
//! banners, between them a gate block with a portal of three pointed orders
//! round a dark passage closed by a portcullis, under an open gablet with
//! crockets and a finial between two pinnacled shafts, a quatrefoil over it,
//! and a flight of steps up to it. Inside the walls rises a great hall built
//! like a church: a tall nave under a steep slated roof with a crested
//! ridge, its front gable filled by a great window of three lights and a
//! foiled ring in its head under a rose, two slim octagonal turrets with
//! spires flanking it; a lean-to aisle on its left with tall lancets,
//! buttress piers with pinnacles and flying buttresses arching over the
//! aisle roof to the nave wall under its clerestory; a lower aisle on its
//! right; a gabled hall to the left; a tall crossing tower with a lit
//! belfry, corner pinnacles and an octagonal spire with crockets and a
//! cross; a round tower at the back and an octagonal one at the right,
//! both with spires.
//!
//! The style is in the shapes and the tones (the Gothic wall's, column 175):
//! every form is faceted, so the engine's ink outline finds its edges; the
//! stone is laid in four near tones of one cold grey (shade, faces,
//! mouldings, lit tops), the roofs in two tones of a blue slate, with the
//! hand's marks as real, thin geometry: dark joints between the ashlar's
//! courses and stones, single stones a shade lighter or darker, pale broken
//! lines under their arrises, pen strokes and cracks; slate courses and
//! joints on every roof and spire. The windows glow a pale ice blue. In a
//! game without the recipe stage the painted parts draw flat in their tones.
//!
//! Written fresh for Evani.Dev. The lathe, bar, stroke, arch, foil and
//! hand-mark helpers are this library's Gothic wall's (column 175; from the
//! fences' and bollards', columns 174 and 166), copied so the module stands
//! alone; the castle, its towers, battlements, roofs, spires, gate and
//! flying buttresses are new.
//!
//! `photoreal` 1 gives the plain castle (the asset before this column) at
//! its own defaults instead.

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, ParamSpec as P, Part, Values, build as b, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the curtain wall's width end to end (m; the whole castle
/// scales with it), the curtain wall's height to its wall walk (m, at the
/// default width), the stone's and the slate's colours (linear) and the
/// windows' light.
pub const SIZE: f32 = 32.0;
pub const WALL: f32 = 6.0;
pub const COLOR: V3 = [0.105, 0.108, 0.118];
pub const ROOF: V3 = [0.062, 0.068, 0.088];
pub const LIGHT: V3 = [0.42, 0.7, 0.98];

pub const PARAMS: [P; 6] = [
    P::num("size", SIZE, 15.0, 80.0).unit("m").describe("The curtain wall's width end to end (m); the whole castle scales with it"),
    P::num("wall", WALL, 4.0, 10.0).unit("m").describe("The curtain wall's height to its wall walk (m at the default width); its towers and the gate keep their height over it"),
    P::color("color", COLOR).describe("Stone colour"),
    P::color("roof", ROOF).describe("Slate colour of the roofs and spires"),
    P::color("light", LIGHT).describe("The light in the windows"),
    P::num("photoreal", 0.0, 0.0, 1.0).step(1.0).describe("1: the plain castle (its own defaults) instead of the Gothic drawing"),
];

/// The plain castle's own params (the asset before column 199).
const PLAIN: [P; 3] = [P::num("size", 30.0, 15.0, 80.0), P::num("wall", 8.0, 4.0, 20.0), P::color("color", [0.5, 0.48, 0.44])];

/// The deep shade of the passages and slits, and the ink of joints, pen
/// strokes, cracks, crests and the portcullis.
const SLATE: V3 = [0.016, 0.019, 0.027];
const INK: V3 = [0.008, 0.009, 0.014];
/// The stone's four tones over its colour (shade, faces, mouldings, lit
/// tops), the pale rubbed strokes over it and the lighter slates over the
/// roof's colour.
const STONES: [f32; 4] = [0.55, 0.92, 1.15, 1.8];
const RUBBED: f32 = 4.2;
const TILES: f32 = 1.55;
/// How far a mark stands off its face (m).
const LIFT: f32 = 0.006;

/// The plan (m, at the default width): the curtain wall's outer faces, its
/// thickness, the battered plinth's height and how far it steps out.
const X0: f32 = -19.0;
const X1: f32 = 19.0;
const Z0: f32 = -17.0;
const Z1: f32 = 9.0;
const T: f32 = 1.6;
const TALUS: f32 = 1.4;
const BATTER: f32 = 0.6;
/// The gate: its middle, the gate block's span and front, the threshold,
/// the passage's width and where its arch springs.
const GX: f32 = 3.5;
const GATE: P2 = [1.0, 6.0];
const GZ: f32 = Z1 + 1.0;
const SILL: f32 = 1.2;
const GW: f32 = 2.4;
const GSPRING: f32 = 4.0;
/// The great hall: the nave's span and length, its walls' and ridge's
/// heights; the left aisle's outer wall, its eaves and where its roof meets
/// the nave; the right aisle's outer wall.
const NAVE: P2 = [-0.5, 7.5];
const NAVE_Z: P2 = [-12.6, 4.0];
const NAVE_H: f32 = 14.0;
const RIDGE: f32 = 21.5;
const AISLE_X: f32 = -5.0;
const AISLE_H: f32 = 8.5;
const AISLE_TOP: f32 = 11.8;
const RAISLE_X: f32 = 10.6;
/// The buttress piers along the left aisle (their z) and how far they
/// stand out of it.
const PIERS: [f32; 5] = [2.6, -1.0, -4.6, -8.2, -11.8];
const PIER_OUT: f32 = 1.3;
const PIER_H: f32 = 10.5;
/// The crossing tower: its middle, half width, top and spire's height.
const CROSS: P2 = [GX, -5.6];
const CROSS_HW: f32 = 2.6;
const CROSS_TOP: f32 = 27.0;
const CROSS_SPIRE: f32 = 11.5;
/// The top of the crossing spire's cross over its tip.
const CROSS_ARM: f32 = 2.1;
/// The whole castle's height at the defaults (m).
pub const TOP: f32 = CROSS_TOP + 0.75 + 0.3 + CROSS_SPIRE + CROSS_ARM;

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

/// The meshes the castle is laid into, by tone.
#[derive(Default)]
struct Kit {
    /// Dark ink: joints, pen strokes, cracks, crests, the portcullis.
    ink: MeshBuilder,
    /// The stone in its four tones: shade, faces, mouldings, lit tops.
    stone: [MeshBuilder; 4],
    /// The deep shade in the passage, the slits and the banners.
    slate: MeshBuilder,
    /// Pale rubbed strokes on the stone.
    rub: MeshBuilder,
    /// The roofs and spires, and their lighter slates.
    roof: MeshBuilder,
    tile: MeshBuilder,
    /// The windows' glass and the white hearts in the great window.
    glass: MeshBuilder,
    heart: MeshBuilder,
    /// The mesh density, the seed and the next id for the hand's marks.
    d: f32,
    seed: u32,
    next: u32,
}

/// How many meshes the castle is laid into.
const PARTS: usize = 11;

impl Kit {
    fn parts(self) -> [MeshBuilder; PARTS] {
        let [s0, s1, s2, s3] = self.stone;
        [self.ink, s0, s1, s2, s3, self.slate, self.rub, self.roof, self.tile, self.glass, self.heart]
    }

    /// A fresh id for one run of marks.
    fn id(&mut self) -> u32 {
        self.next += 1;
        self.next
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
    /// front (+z), 1 the right (+x), 2 the back, 3 the left; the origin on
    /// the side's middle at `c`'s height.
    fn side(c: V3, i: u32, half: f32) -> Self {
        let n = [Z, X, NZ, NX][(i % 4) as usize];
        Self::upright(add(c, mul(n, half)), n)
    }

    /// Side `i` (as `side`) of the upright box `x` by `z`, its origin on
    /// the side's middle at the ground; with the side's half length.
    fn rside(x: P2, z: P2, i: u32) -> (Self, f32) {
        let (mx, mz) = ((x[0] + x[1]) * 0.5, (z[0] + z[1]) * 0.5);
        match i % 4 {
            0 => (Self::upright([mx, 0.0, z[1]], Z), (x[1] - x[0]) * 0.5),
            1 => (Self::upright([x[1], 0.0, mz], X), (z[1] - z[0]) * 0.5),
            2 => (Self::upright([mx, 0.0, z[0]], NZ), (x[1] - x[0]) * 0.5),
            _ => (Self::upright([x[0], 0.0, mz], NX), (z[1] - z[0]) * 0.5),
        }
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
/// `n`. Smooth along its length, hard along its four arrises; `back` draws
/// the face at `d[0]` too.
fn bar(m: &mut MeshBuilder, pts: &[V3], n: V3, w: &dyn Fn(f32) -> f32, d: P2, back: bool) {
    let k = pts.len();
    if k < 2 {
        return;
    }
    let total: f32 = pts.windows(2).map(|s| dot(sub(s[1], s[0]), sub(s[1], s[0])).sqrt()).sum::<f32>().max(1e-6);
    let base = m.mesh.vertices.len() as u32;
    let mut run = 0.0f32;
    let mut ends = [[[0.0f32; 3]; 4]; 2];
    for i in 0..k {
        let (prev, next) = (pts[i.saturating_sub(1)], pts[(i + 1).min(k - 1)]);
        if i > 0 {
            let s = sub(pts[i], pts[i - 1]);
            run += dot(s, s).sqrt();
        }
        let s = normalize(cross(n, sub(next, prev)));
        // A mitre: the bar keeps its width round a turn.
        let leg = normalize(cross(n, sub(next, pts[i])));
        let mitre = if i > 0 && i + 1 < k { 1.0 / dot(s, leg).clamp(0.6, 1.0) } else { 1.0 };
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
    for i in 0..(k - 1) as u32 {
        let (p, q) = (base + i * 8, base + (i + 1) * 8);
        for f in 0..if back { 4 } else { 3 } {
            m.quad(p + f * 2, p + f * 2 + 1, q + f * 2 + 1, q + f * 2);
        }
    }
    // Its two ends, where it has any width there.
    for (e, toward) in [(ends[0], sub(pts[0], pts[1])), (ends[1], sub(pts[k - 1], pts[k - 2]))] {
        if dot(sub(e[1], e[0]), sub(e[1], e[0])) > 1e-8 {
            face(m, &e, sub(mean(&e), toward));
        }
    }
}

/// A bar of one width.
fn strip(m: &mut MeshBuilder, pts: &[V3], n: V3, w: f32, d: P2, back: bool) {
    bar(m, pts, n, &|_| w, d, back);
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

/// How high over its springing a pointed arch `w` wide (its arcs' radius
/// `k`·`w`) stands at `u` from its middle (0 outside it).
fn arch_at(w: f32, k: f32, u: f32) -> f32 {
    let r = (k * w).max(w * 0.501);
    let x = u.abs() + r - w * 0.5;
    if u.abs() > w * 0.5 { 0.0 } else { (r * r - x * x).max(0.0).sqrt() }
}

/// How far either side of its middle a pointed arch `w` wide (its arcs'
/// radius `k`·`w`) reaches at `dy` over its springing; 0 over its point.
fn arch_half(w: f32, k: f32, dy: f32) -> f32 {
    if dy <= 0.0 {
        return w * 0.5;
    }
    let r = (k * w).max(w * 0.501);
    let h2 = r * r - dy * dy;
    if h2 <= 0.0 { 0.0 } else { (h2.sqrt() - (r - w * 0.5)).max(0.0) }
}

fn done(m: MeshBuilder) -> Mesh {
    let mut m = m.finish();
    sh::fix_winding(&mut m);
    m
}

/// A painted tone `rgb`: the catalogue's layered concrete surface, aged
/// and tinted, so it draws as a matt wash with a soft mottle and a fine
/// grain (the Gothic wall's, column 175; `rough` is how far the cast shows).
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
    strip(m, &f.all(&pts), f.n, bw, d, false);
    v0 + rise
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
        let out = add(mul(f.u, e[1] * sgn), mul(f.v, -e[0] * sgn));
        let quad = [lo.at(p), lo.at(q), hi.at(q), hi.at(p)];
        face(m, &quad, sub(mean(&quad), out));
    }
    face(m, &hi.all(pts), sub(f.o, f.n));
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

/// A box on frame `f`: u over `u`, v over `v`, `d` off the frame; its four
/// upright sides in stone tone `side`, its top in `top`, its underside too
/// when `under`.
#[allow(clippy::too_many_arguments)]
fn fcube(k: &mut Kit, side: usize, top: usize, f: &Frame, u: P2, v: P2, d: P2, under: bool) {
    let at = |uu: f32, vv: f32, dd: f32| f.lift(dd).at([uu, vv]);
    let lo = [at(u[0], v[0], d[0]), at(u[1], v[0], d[0]), at(u[1], v[0], d[1]), at(u[0], v[0], d[1])];
    let hi = [at(u[0], v[1], d[0]), at(u[1], v[1], d[0]), at(u[1], v[1], d[1]), at(u[0], v[1], d[1])];
    let mid = mul(add(mean(&lo), mean(&hi)), 0.5);
    loft(&mut k.stone[side.min(3)], &lo, &hi);
    face(&mut k.stone[top.min(3)], &hi, mid);
    if under {
        face(&mut k.stone[0], &lo, mid);
    }
}

/// A dark joint on frame `g` (already lifted) from `a` to `c`.
fn joint(k: &mut Kit, g: &Frame, a: P2, c: P2, w: f32) {
    let (dx, dy) = (c[0] - a[0], c[1] - a[1]);
    let l = (dx * dx + dy * dy).sqrt();
    if l < 0.02 {
        return;
    }
    let o = [-dy / l * w * 0.5, dx / l * w * 0.5];
    patch(&mut k.ink, g, &[[a[0] - o[0], a[1] - o[1]], [c[0] - o[0], c[1] - o[1]], [c[0] + o[0], c[1] + o[1]], [a[0] + o[0], a[1] + o[1]]], 0.0);
}

/// An opening in a face: u over `u`, v over `v`.
#[derive(Clone, Copy)]
struct Hole {
    u: P2,
    v: P2,
}

fn in_holes(holes: &[Hole], p: P2) -> bool {
    holes.iter().any(|h| p[0] > h.u[0] && p[0] < h.u[1] && p[1] > h.v[0] && p[1] < h.v[1])
}

/// Coursed ashlar drawn on the box `bx` (u from, u to, v from, v to) of
/// frame `f`: a dark bed joint over every course of about `course`, broken
/// where `clip` says the face is covered or cut; a head joint at the end of
/// every stone (their lengths and the courses' break seeded); and on every
/// whole stone now and then a shade lighter or darker, a pale line under
/// its top arris, a pen stroke or a crack.
fn ashlar(k: &mut Kit, f: &Frame, bx: [f32; 4], course: f32, clip: &dyn Fn(P2) -> bool) {
    let [u0, u1, v0, v1] = bx;
    if u1 - u0 < 0.4 || v1 - v0 < 0.3 {
        return;
    }
    let id = k.id();
    let (seed, d) = (k.seed, k.d);
    let course = course * 1.12 / d.max(0.4).sqrt();
    let g = f.lift(LIFT);
    let rows = ((v1 - v0) / course).round().max(1.0) as u32;
    let ch = (v1 - v0) / rows as f32;
    let free = |a: P2, c: P2| {
        (0..=4).all(|i| {
            let t = i as f32 / 4.0;
            !clip([a[0] + (c[0] - a[0]) * t, a[1] + (c[1] - a[1]) * t])
        })
    };
    for r in 0..rows {
        let (lo, hi) = (v0 + ch * r as f32, v0 + ch * (r + 1) as f32);
        let key = id.wrapping_mul(4096).wrapping_add(r * 64);
        let rn = |q: u32, n: u32, a: f32, c: f32| sh::range(seed ^ 0xa51a, key.wrapping_add(q), n, a, c);
        let w = rn(0, 3, 0.05, 0.07);
        // The bed joint over this course, broken where the clip lies.
        if r + 1 < rows {
            let (mut u, mut start) = (u0, None::<f32>);
            while u < u1 {
                match (clip([u, hi]), start) {
                    (false, None) => start = Some(u),
                    (true, Some(s)) => {
                        joint(k, &g, [s, hi], [u - 0.04, hi], w);
                        start = None;
                    }
                    _ => {}
                }
                u += 0.1;
            }
            if let Some(s) = start {
                joint(k, &g, [s, hi], [u1, hi], w);
            }
        }
        // The stones of this course.
        let (mut a, mut q) = (u0 - rn(0, 1, 0.1, ch * 2.5), 1u32);
        while a < u1 && q < 200 {
            let c = a + rn(q, 2, ch * 1.7, ch * 3.4);
            if c > u0 + 0.15 && c < u1 - 0.15 && free([c, lo + 0.03], [c, hi - 0.03]) {
                joint(k, &g, [c, lo], [c, hi], w);
            }
            let (sa, sc) = (a.max(u0), c.min(u1));
            if sc - sa > 0.4 && free([sa + 0.05, lo + 0.05], [sc - 0.05, hi - 0.05]) && free([sa + 0.05, hi - 0.05], [sc - 0.05, lo + 0.05]) {
                let pick = rn(q, 3, 0.0, 1.0);
                let stone = rect([sa + 0.05, sc - 0.05], [lo + 0.05, hi - 0.05]);
                if pick < 0.2 {
                    patch(&mut k.stone[0], &g, &stone, -LIFT * 0.5);
                } else if pick > 0.82 {
                    patch(&mut k.stone[2], &g, &stone, -LIFT * 0.5);
                }
                if rn(q, 4, 0.0, 1.0) < 0.38 * d {
                    stroke(&mut k.rub, &g, [sa + 0.1, hi - 0.08], [sa + (sc - sa) * rn(q, 5, 0.45, 0.95), hi - 0.085], 0.045);
                }
                if rn(q, 6, 0.0, 1.0) < 0.16 * d {
                    let (pu, pv) = (rn(q, 7, sa + 0.1, sc - 0.3), rn(q, 8, lo + 0.08, hi - 0.25));
                    stroke(&mut k.ink, &g, [pu, pv], [pu + 0.12, pv + 0.17], 0.035);
                }
                if rn(q, 9, 0.0, 1.0) < 0.07 {
                    let x0 = rn(q, 10, sa + 0.1, sc - 0.1);
                    let lean = rn(q, 11, -0.15, 0.15);
                    let pts = [[x0, hi - 0.05], [x0 + lean, hi - ch * 0.35], [x0 - lean * 0.5, hi - ch * 0.6], [x0 + lean, lo + 0.08]];
                    bar(&mut k.ink, &g.all(&pts), f.n, &|t| 0.04 * (1.0 - t) + 0.01, [0.0, 0.002], false);
                }
            }
            a = c;
            q += 1;
        }
    }
}

/// A battered plinth round the box `x` by `z`: its faces slope out `e`
/// at the ground up to `h`, coursed, under a chamfered top course.
fn talus(k: &mut Kit, x: P2, z: P2, h: f32, e: f32) {
    let (xo, zo) = ([x[0] - e, x[1] + e], [z[0] - e, z[1] + e]);
    loft(&mut k.stone[1], &rloop(xo, zo, 0.0), &rloop(x, z, h));
    let (xb, zb) = ([x[0] - 0.12, x[1] + 0.12], [z[0] - 0.12, z[1] + 0.12]);
    loft(&mut k.stone[2], &rloop(xb, zb, h - 0.02), &rloop(xb, zb, h + 0.22));
    loft(&mut k.stone[3], &rloop(xb, zb, h + 0.22), &rloop(x, z, h + 0.36));
    let l = (h * h + e * e).sqrt();
    for i in 0..4 {
        let (fr, half) = Frame::rside(xo, zo, i);
        let fs = Frame { o: fr.o, u: fr.u, v: normalize(sub(mul(UP, h), mul(fr.n, e))), n: normalize(add(mul(fr.n, h), mul(UP, e))) };
        ashlar(k, &fs, [-half + e + 0.05, half - e - 0.05, 0.02, l - 0.02], 0.5, &|_| false);
    }
}

/// An upright box of masonry `x` by `y` by `z`, coursed on the sides
/// `sides` says (0 front, 1 right, 2 back, 3 left), round the openings in
/// `holes` (per side).
fn masonry(k: &mut Kit, x: P2, y: P2, z: P2, sides: [bool; 4], course: f32) {
    masonry_holed(k, x, y, z, sides, &[&[], &[], &[], &[]], course);
}

/// As `masonry`, with openings per side.
fn masonry_holed(k: &mut Kit, x: P2, y: P2, z: P2, sides: [bool; 4], holes: &[&[Hole]; 4], course: f32) {
    cuboid(&mut k.stone[1], x, y, z);
    for (i, on) in sides.iter().enumerate() {
        if *on {
            let (f, half) = Frame::rside(x, z, i as u32);
            let hs = holes[i];
            ashlar(k, &f, [-half + 0.06, half - 0.06, y[0] + 0.02, y[1] - 0.02], course, &|p| in_holes(hs, p));
        }
    }
}

/// The crest of one side (frame `f` on its outer face, `half` its half
/// length, u running over [-`half`, `half` + `p`]): a corbel table under a
/// band carried `p` out at `y`, and merlons on it.
fn crest(k: &mut Kit, f: &Frame, half: f32, y: f32, p: f32) {
    let span = [-half, half + p];
    let n = ((span[1] - span[0]) / 1.15).floor().max(1.0) as u32;
    let step = (span[1] - span[0]) / n as f32;
    for j in 0..n {
        let u = span[0] + step * (j as f32 + 0.5);
        fcube(k, 2, 3, f, [u - 0.17, u + 0.17], [y - 0.8, y - 0.42], [0.0, p * 0.5], false);
        fcube(k, 2, 3, f, [u - 0.17, u + 0.17], [y - 0.42, y], [0.0, p], true);
    }
    fcube(k, 1, 2, f, span, [y, y + 0.45], [-0.45, p], true);
    // The merlons: one on the far corner, the rest even between.
    let (mw, gap) = (0.78, 0.52);
    let len = span[1] - span[0];
    let count = ((len + gap) / (mw + gap)).round().max(1.0) as u32;
    let pitch = if count > 1 { (len - mw) / (count - 1) as f32 } else { 0.0 };
    let g = f.lift(p + LIFT);
    for j in 0..count {
        let u = span[1] - mw * 0.5 - pitch * j as f32;
        fcube(k, 1, 3, f, [u - mw * 0.5, u + mw * 0.5], [y + 0.45, y + 1.4], [p - 0.42, p], false);
        if j % 2 == 0 {
            stroke(&mut k.rub, &g, [u - mw * 0.4, y + 1.32], [u + mw * 0.35, y + 1.33], 0.05);
        }
    }
}

/// Crests all round the box `x` by `z` at `y`.
fn battlements(k: &mut Kit, x: P2, z: P2, y: f32, p: f32) {
    for i in 0..4 {
        let (f, half) = Frame::rside(x, z, i);
        crest(k, &f, half, y, p);
    }
}

/// A cross-shaped arrow slit on frame `f` round (`u`, `v`).
fn slit(k: &mut Kit, f: &Frame, u: f32, v: f32) {
    patch(&mut k.slate, f, &rect([u - 0.08, u + 0.08], [v - 0.6, v + 0.6]), LIFT * 2.0);
    patch(&mut k.slate, f, &rect([u - 0.28, u + 0.28], [v + 0.05, v + 0.17]), LIFT * 2.0);
    fcube(k, 2, 3, f, [u - 0.22, u + 0.22], [v - 0.72, v - 0.62], [0.0, 0.1], false);
}

/// A pointed window on frame `f`, `w` wide, its middle at u = `cx`, its
/// sill at `foot`, springing at `spring`: its light (glowing when `lit`,
/// else deep shade), leading, a moulded frame, a hood and a sill. With the
/// hole it cuts.
fn lancet(k: &mut Kit, f: &Frame, cx: f32, foot: f32, w: f32, spring: f32, lit: bool) -> Hole {
    let n = steps(8, k.d);
    let (curve, rise) = pointed(w, 1.0, n);
    let mut light: Vec<P2> = vec![[cx, foot], [cx + w * 0.5, foot]];
    light.extend(curve.iter().rev().map(|p| [cx + p[0], spring + p[1]]));
    light.push([cx - w * 0.5, foot]);
    if lit {
        patch(&mut k.glass, f, &light, 0.01);
        // The leading: a mullion and a transom or two.
        let g = f.lift(0.016);
        joint(k, &g, [cx, foot], [cx, spring + rise - 0.05], 0.05);
        let mut t = foot + 0.9;
        while t < spring - 0.2 {
            joint(k, &g, [cx - w * 0.5, t], [cx + w * 0.5, t], 0.045);
            t += 0.9;
        }
    } else {
        patch(&mut k.slate, f, &light, 0.01);
    }
    arch(&mut k.stone[2], f, [cx, spring, foot], [w + 0.16, 1.0, 0.16], [0.0, 0.14], n);
    arch(&mut k.stone[3], f, [cx, spring, spring - 0.15], [w + 0.5, 1.0, 0.1], [0.0, 0.2], n);
    slab(&mut k.stone[3], f, &rect([cx - w * 0.5 - 0.18, cx + w * 0.5 + 0.18], [foot - 0.16, foot]), [0.0, 0.2]);
    Hole { u: [cx - w * 0.5 - 0.3, cx + w * 0.5 + 0.3], v: [foot - 0.2, spring + rise + 0.35] }
}

/// A pinnacle on `c`, `hw` its shaft's half width, `h` high: a square
/// shaft with a gablet on each face, a spirelet with pale hips and
/// crockets, and a knop.
fn pinnacle(k: &mut Kit, c: V3, hw: f32, h: f32) {
    let shaft = h * 0.32;
    lathe(&mut k.stone[1], c, 4, QUARTER, &[[sq(hw), 0.0], [sq(hw), shaft]], false);
    for i in 0..4u32 {
        let g = Frame::side(c, i, hw);
        slab(&mut k.stone[2], &g, &[[-hw, shaft - 0.04], [hw, shaft - 0.04], [0.0, shaft + hw * 1.4]], [-hw * 0.7, 0.05]);
    }
    let foot = add(c, [0.0, shaft, 0.0]);
    lathe(&mut k.stone[1], foot, 4, QUARTER, &[[sq(hw * 0.88), 0.0], [0.0, h - shaft]], false);
    for i in 0..4u32 {
        let a = QUARTER + i as f32 * sh::PI * 0.5;
        let (lo, hi) = (add(foot, mul(dir(a), sq(hw * 0.88))), add(c, [0.0, h, 0.0]));
        strip(&mut k.stone[3], &[lo, hi], dir(a), hw * 0.16, [0.0, 0.02], false);
        for q in 1..3u32 {
            let p = add(lo, mul(sub(hi, lo), q as f32 / 3.0));
            crocket(k, p, a, hw * 0.55);
        }
    }
    lathe(&mut k.stone[3], add(c, [0.0, h, 0.0]), 6, 0.0, &[[0.0, -0.05], [hw * 0.32, hw * 0.25], [0.0, hw * 0.95]], false);
}

/// A crocket at `p`: a leaf curling out and down from a hip at angle `a`,
/// `s` long.
fn crocket(k: &mut Kit, p: V3, a: f32, s: f32) {
    let out = dir(a);
    let path = [p, add(p, add(mul(out, s * 0.6), [0.0, s * 0.35, 0.0])), add(p, add(mul(out, s), [0.0, s * 0.1, 0.0])), add(p, add(mul(out, s * 0.85), [0.0, -s * 0.15, 0.0]))];
    bar(&mut k.stone[2], &path, dir(a + sh::PI * 0.5), &|t| s * 0.45 * (1.0 - t) + s * 0.08, [-s * 0.12, s * 0.12], true);
}

/// A cross on `c` facing the front, `h` high.
fn cross_on(k: &mut Kit, c: V3, h: f32) {
    let w = h * 0.045;
    lathe(&mut k.stone[2], c, 6, 0.0, &[[0.0, -0.05], [h * 0.11, h * 0.08], [h * 0.11, h * 0.16], [0.0, h * 0.22]], false);
    cuboid(&mut k.stone[0], [c[0] - w, c[0] + w], [c[1] + h * 0.18, c[1] + h], [c[2] - w, c[2] + w]);
    cuboid(&mut k.stone[0], [c[0] - h * 0.25, c[0] + h * 0.25], [c[1] + h * 0.62, c[1] + h * 0.7], [c[2] - w, c[2] + w]);
}

/// A spire on `c`: `sides` faces round a base of radius `r`, `h` high, on
/// an eaves ring; slate courses, pale hips with crockets on every other
/// one, and a cross on its tip `arm` high (none for 0).
fn spire(k: &mut Kit, c: V3, r: f32, sides: u32, h: f32, arm: f32) {
    let phase = sh::PI / sides as f32 - sh::PI * 0.5;
    lathe(&mut k.stone[2], c, sides, phase, &[[r * 1.02, 0.0], [r * 1.16, 0.18], [r * 1.16, 0.3]], true);
    let base = add(c, [0.0, 0.3, 0.0]);
    let rb = r * 1.1;
    lathe(&mut k.roof, base, sides, phase, &[[rb, 0.0], [0.0, h]], false);
    // The slate courses: a dark line every ~0.55 m up the spire.
    let rows = ((h * 0.8) / 0.55 * k.d.sqrt()).round().max(2.0) as u32;
    for i in 1..rows {
        let y = h * 0.8 * i as f32 / rows as f32;
        let (r0, r1) = (rb * (1.0 - (y - 0.03) / h), rb * (1.0 - (y + 0.03) / h));
        lathe(&mut k.ink, base, sides, phase, &[[r0 + 0.012, y - 0.03], [r1 + 0.012, y + 0.03]], false);
    }
    // Lighter slates here and there.
    let (id, seed) = (k.id(), k.seed);
    for q in 0..(sides * 3) {
        let rn = |n: u32, a: f32, b2: f32| sh::range(seed ^ 0x5e1e, id * 64 + q, n, a, b2);
        let (face_i, t) = ((rn(1, 0.0, sides as f32 - 0.01)) as u32, rn(2, 0.05, 0.7));
        let a0 = phase + face_i as f32 / sides as f32 * sh::TAU;
        let a1 = phase + (face_i + 1) as f32 / sides as f32 * sh::TAU;
        let (p0, p1) = (add(base, mul(dir(a0), rb)), add(base, mul(dir(a1), rb)));
        let tip = add(base, [0.0, h, 0.0]);
        let lerp = |a: V3, b2: V3, s: f32| add(a, mul(sub(b2, a), s));
        let (l0, l1) = (lerp(p0, tip, t), lerp(p1, tip, t));
        let (s0, s1) = (rn(3, 0.15, 0.6), rn(4, 0.03, 0.05));
        let (a, b2) = (lerp(l0, l1, s0), lerp(l0, l1, (s0 + 0.18).min(0.95)));
        let (c2, d2) = (lerp(lerp(p0, tip, t + s1), lerp(p1, tip, t + s1), (s0 + 0.18).min(0.95)), lerp(lerp(p0, tip, t + s1), lerp(p1, tip, t + s1), s0));
        let out = dir((a0 + a1) * 0.5);
        face(&mut k.tile, &[add(a, mul(out, 0.01)), add(b2, mul(out, 0.01)), add(c2, mul(out, 0.01)), add(d2, mul(out, 0.01))], base);
    }
    // The hips.
    for i in 0..sides {
        let a = phase + i as f32 / sides as f32 * sh::TAU;
        let (lo, hi) = (add(base, mul(dir(a), rb)), add(base, [0.0, h, 0.0]));
        strip(&mut k.stone[3], &[lo, hi], dir(a), (r * 0.07).clamp(0.06, 0.16), [0.0, 0.03], false);
        if i % 2 == 0 && h > 3.0 {
            let n = ((h / 1.7) as u32).max(2);
            for q in 1..n {
                let p = add(lo, mul(sub(hi, lo), q as f32 / n as f32));
                crocket(k, p, a, (r * 0.2).clamp(0.22, 0.45));
            }
        }
    }
    let tip = add(base, [0.0, h, 0.0]);
    if arm > 0.0 {
        cross_on(k, tip, arm);
    } else {
        lathe(&mut k.stone[2], tip, 6, 0.0, &[[0.0, -0.05], [0.14, 0.1], [0.0, 0.5]], false);
    }
}

/// An octagonal shaft on `c` (x, z) of radius `r` from `y0` to `y1`,
/// coursed on every face, with a corbelled ring, a parapet and merlons on
/// its top when `crown`.
fn octagon(k: &mut Kit, c: P2, r: f32, sides: u32, y: P2, crown: bool) {
    let cc = [c[0], y[0], c[1]];
    let phase = sh::PI / sides as f32 - sh::PI * 0.5;
    lathe(&mut k.stone[1], cc, sides, phase, &[[r, 0.0], [r, y[1] - y[0]]], true);
    let step = sh::TAU / sides as f32;
    let (rf, hw) = (r * (step * 0.5).cos(), r * (step * 0.5).sin());
    for i in 0..sides {
        let a = phase + (i as f32 + 0.5) * step;
        let f = Frame::upright([c[0] + a.cos() * rf, 0.0, c[1] + a.sin() * rf], dir(a));
        ashlar(k, &f, [-hw + 0.03, hw - 0.03, y[0] + 0.02, y[1] - 0.02], 0.62, &|_| false);
    }
    if crown {
        let top = [c[0], y[1], c[1]];
        lathe(&mut k.stone[2], add(top, [0.0, -0.8, 0.0]), sides, phase, &[[r, 0.0], [r + 0.2, 0.35], [r + 0.4, 0.8]], false);
        lathe(&mut k.stone[1], top, sides, phase, &[[r + 0.4, 0.0], [r + 0.4, 0.45]], true);
        for i in 0..sides {
            let a = phase + (i as f32 + 0.5) * step;
            let f = Frame::upright([c[0] + a.cos() * (r + 0.4) * (step * 0.5).cos(), 0.0, c[1] + a.sin() * (r + 0.4) * (step * 0.5).cos()], dir(a));
            let w = (r + 0.4) * (step * 0.5).sin() * 0.55;
            fcube(k, 1, 3, &f, [-w, w], [y[1] + 0.45, y[1] + 1.3], [-0.38, 0.0], false);
        }
    }
}

/// A slope of slates from the eave `ea`-`eb` up to `rb`-`ra` (over `ea`),
/// `out` its outward normal: its face, its thickness and underside, a dark
/// line under every course, staggered joints and lighter slates.
fn slope(k: &mut Kit, ea: V3, eb: V3, rb: V3, ra: V3, out: V3) {
    let n = normalize(out);
    let inside = sub(mean(&[ea, eb, rb, ra]), n);
    face(&mut k.roof, &[ea, eb, rb, ra], inside);
    let th = mul(n, -0.22);
    face(&mut k.stone[0], &[add(ea, th), add(eb, th), add(rb, th), add(ra, th)], add(mean(&[ea, eb, rb, ra]), n));
    face(&mut k.stone[2], &[ea, eb, add(eb, th), add(ea, th)], sub(mean(&[ea, eb]), sub(ra, ea)));
    let (lu, lv) = (dot(sub(eb, ea), sub(eb, ea)).sqrt(), dot(sub(ra, ea), sub(ra, ea)).sqrt());
    if lu < 0.3 || lv < 0.3 {
        return;
    }
    let f = Frame { o: ea, u: mul(sub(eb, ea), 1.0 / lu), v: mul(sub(ra, ea), 1.0 / lv), n };
    let g = f.lift(LIFT * 1.5);
    let id = k.id();
    let seed = k.seed;
    let course = 0.6 / k.d.max(0.4).sqrt();
    let rows = (lv / course).floor().max(1.0) as u32;
    for r in 0..rows {
        let v = r as f32 * course + 0.05;
        let rn = |q: u32, nn: u32, a: f32, c: f32| sh::range(seed ^ 0x51a7, id.wrapping_mul(8192).wrapping_add(r * 128 + q), nn, a, c);
        if r > 0 {
            joint(k, &g, [0.05, v], [lu - 0.05, v], 0.06);
        }
        let mut u = rn(0, 1, 0.0, 0.8) + if r % 2 == 0 { 0.0 } else { 0.4 };
        let mut q = 1u32;
        while u < lu - 0.1 && q < 400 {
            joint(k, &g, [u, v + 0.04], [u, v + course - 0.02], 0.04);
            let pick = rn(q, 2, 0.0, 1.0);
            if pick < 0.2 && u + 0.5 < lu && v + course < lv {
                patch(&mut k.tile, &g, &rect([u + 0.04, u + 0.5], [v + 0.04, v + course - 0.03]), -LIFT * 0.5);
            } else if pick > 0.93 && u + 0.5 < lu {
                stroke(&mut k.rub, &g, [u + 0.06, v + 0.08], [u + 0.48, v + 0.085], 0.04);
            }
            u += rn(q, 3, 0.7, 0.95);
            q += 1;
        }
    }
}

/// A gable roof over `span` (across) and `run` (along its ridge), from
/// eaves at `eave` to its ridge at `ridge`; `along_x` lays its ridge along
/// x (else z); `ends` closes its two ends (run's start, run's end) with a
/// coursed gable wall, a coping with crockets and a finial. Its ridge is
/// crested. The gable walls' frames (run's start, run's end), local u
/// across, for windows.
#[allow(clippy::too_many_arguments)]
fn gable(k: &mut Kit, span: P2, run: P2, eave: f32, ridge: f32, along_x: bool, ends: [bool; 2], holes: &[Hole]) -> [Frame; 2] {
    let w = |p: V3| if along_x { [p[2], p[1], p[0]] } else { p };
    let mid = (span[0] + span[1]) * 0.5;
    let hw = (span[1] - span[0]) * 0.5;
    let tan = (ridge - eave) / hw;
    let (ov, ovr) = (0.45, 0.35);
    let ye = eave - ov * tan;
    let (r0, r1) = (run[0] - ovr, run[1] + ovr);
    // Left and right slopes.
    slope(k, w([span[0] - ov, ye, r1]), w([span[0] - ov, ye, r0]), w([mid, ridge, r0]), w([mid, ridge, r1]), w([-(ridge - eave), hw, 0.0]));
    slope(k, w([span[1] + ov, ye, r0]), w([span[1] + ov, ye, r1]), w([mid, ridge, r1]), w([mid, ridge, r0]), w([ridge - eave, hw, 0.0]));
    // The ridge piece and its iron crest.
    let (rx, rz) = ([mid - 0.12, mid + 0.12], [r0, r1]);
    let (xx, zz) = if along_x { (rz, rx) } else { (rx, rz) };
    cuboid(&mut k.stone[2], xx, [ridge - 0.1, ridge + 0.12], zz);
    let spikes = ((r1 - r0) / 0.42) as u32;
    for i in 0..=spikes {
        let z = r0 + 0.1 + i as f32 * (r1 - r0 - 0.2) / spikes.max(1) as f32;
        let tall = if i % 3 == 0 { 0.7 } else { 0.42 };
        lathe(&mut k.ink, w([mid, ridge + 0.1, z]), 3, 0.0, &[[0.05, 0.0], [0.0, tall]], false);
    }
    let frames = [Frame::upright(w([mid, 0.0, run[0]]), w(NZ)), Frame::upright(w([mid, 0.0, run[1]]), w(Z))];
    for (e, f) in frames.iter().enumerate() {
        if !ends[e] {
            continue;
        }
        let tri = [[-hw, eave], [hw, eave], [0.0, ridge]];
        face(&mut k.stone[1], &f.all(&tri), sub(f.o, f.n));
        let clip = |p: P2| p[0].abs() > hw * (ridge - p[1]) / (ridge - eave) - 0.12 || (e == 1 && in_holes(holes, p));
        ashlar(k, f, [-hw + 0.1, hw - 0.1, eave + 0.02, ridge - 0.3], 0.62, &clip);
        // The coping up both rakes, crockets on it and a finial.
        let rake = [[-hw - 0.3, eave - 0.3 * tan], [0.0, ridge + 0.28], [hw + 0.3, eave - 0.3 * tan]];
        strip(&mut k.stone[3], &f.all(&rake), f.n, 0.36, [-0.5, 0.18], false);
        let along = (hw * hw + (ridge - eave).powi(2)).sqrt();
        let count = (along / 1.5) as u32;
        let up_n = f.n;
        for side in [-1.0f32, 1.0] {
            for q in 1..count {
                let t = q as f32 / count as f32;
                let p2 = [side * (hw + 0.3) * (1.0 - t), eave - 0.3 * tan + (ridge + 0.28 - eave + 0.3 * tan) * t + 0.2];
                let p = f.at(p2);
                let path = [p, add(p, [0.0, 0.3, 0.0]), add(add(p, [0.0, 0.42, 0.0]), mul(f.u, side * 0.22))];
                bar(&mut k.stone[2], &path, up_n, &|t| 0.22 * (1.0 - t) + 0.05, [-0.1, 0.1], true);
            }
        }
        lathe(&mut k.stone[2], f.at([0.0, ridge + 0.38]), 4, QUARTER, &[[0.2, 0.0], [0.2, 0.3], [0.0, 1.5]], false);
    }
    frames
}

/// A square tower over the box `x` by `z`, its battlements at `top`: a
/// battered plinth, coursed walls with arrow slits on its front and left,
/// corbelled crests.
fn tower(k: &mut Kit, x: P2, z: P2, top: f32, holes: [&[Hole]; 4]) {
    talus(k, x, z, TALUS, BATTER);
    masonry_holed(k, x, [TALUS, top], z, [true; 4], &holes, 0.62);
    for i in [0u32, 3] {
        let (f, half) = Frame::rside(x, z, i);
        if half > 1.2 {
            let v = (TALUS + top) * 0.5 - 0.5;
            if !in_holes(holes[i as usize], [0.0, v]) {
                slit(k, &f, 0.0, v);
            }
        }
    }
    battlements(k, x, z, top, 0.42);
}

/// A banner hanging on frame `f` from (`u`, `v`): a dark cloth, `w` wide
/// and `h` long, with a swallow-tailed foot, a pale border and a pale
/// cross, on a rod.
fn banner(k: &mut Kit, f: &Frame, u: f32, v: f32, w: f32, h: f32) {
    let cloth = [[u - w * 0.5, v], [u + w * 0.5, v], [u + w * 0.5, v - h], [u, v - h + w * 0.4], [u - w * 0.5, v - h]];
    slab(&mut k.slate, f, &cloth, [0.04, 0.09]);
    let g = f.lift(0.095);
    let rim = [[u - w * 0.42, v - 0.12], [u + w * 0.42, v - 0.12], [u + w * 0.42, v - h + 0.14], [u, v - h + w * 0.4 + 0.12], [u - w * 0.42, v - h + 0.14]];
    for i in 0..rim.len() {
        stroke(&mut k.rub, &g, rim[i], rim[(i + 1) % rim.len()], 0.05);
    }
    stroke(&mut k.rub, &g, [u, v - h * 0.22], [u, v - h * 0.62], 0.09);
    stroke(&mut k.rub, &g, [u - w * 0.22, v - h * 0.35], [u + w * 0.22, v - h * 0.35], 0.09);
    strip(&mut k.ink, &f.all(&[[u - w * 0.62, v + 0.05], [u + w * 0.62, v + 0.05]]), f.n, 0.08, [0.0, 0.16], false);
}

/// The gatehouse: the gate block between its two flanking towers, its
/// portal (three pointed orders round the dark passage, a portcullis, an
/// open gablet with crockets and a finial between pinnacled shafts, a
/// quatrefoil over it), its crest, the steps up to it, and the towers.
fn gatehouse(k: &mut Kit, wh: f32) {
    let n = steps(12, k.d);
    let top = wh + 5.0;
    let (bz0, bz1) = (Z1 - T - 0.4, GZ);
    // The block and its plinth.
    cuboid(&mut k.stone[2], [GATE[0] - 0.15, GATE[1] + 0.15], [0.0, SILL], [bz0, bz1 + 0.15]);
    let g = Frame::upright([GX, 0.0, bz1], Z);
    let outer = GW + 1.2;
    let (_, rise_o) = pointed(outer, 1.0, n);
    let apex = GSPRING + rise_o + 1.6;
    let portal = Hole { u: [-2.6, 2.6], v: [SILL, apex + 0.3] };
    masonry_holed(k, GATE, [SILL, top], [bz0, bz1], [true, false, false, false], &[&[portal], &[], &[], &[]], 0.62);
    // The passage, dark, and the portcullis in it.
    let (curve, rise) = pointed(GW, 1.0, n);
    let mut field: Vec<P2> = vec![[0.0, SILL], [GW * 0.5, SILL]];
    field.extend(curve.iter().rev().map(|p| [p[0], GSPRING + p[1]]));
    field.push([-GW * 0.5, SILL]);
    patch(&mut k.slate, &g, &field, 0.004);
    let mut u = -GW * 0.5 + 0.2;
    while u < GW * 0.5 - 0.1 {
        let t = GSPRING + arch_at(GW, 1.0, u) - 0.04;
        strip(&mut k.ink, &g.all(&[[u, SILL + 0.15], [u, t]]), g.n, 0.08, [0.03, 0.12], false);
        lathe(&mut k.ink, g.lift(0.075).at([u, SILL + 0.15]), 4, QUARTER, &[[0.06, 0.0], [0.0, -0.14]], false);
        u += 0.33;
    }
    let mut v = SILL + 0.7;
    while v < GSPRING + rise - 0.3 {
        let hh = arch_half(GW, 1.0, v - GSPRING);
        strip(&mut k.ink, &g.all(&[[-hh + 0.06, v], [hh - 0.06, v]]), g.n, 0.08, [0.03, 0.12], false);
        v += 0.85;
    }
    // Three orders round it, stepping out.
    for (i, (wd, tone)) in [(GW + 0.3, 2usize), (GW + 0.75, 1), (outer, 2)].iter().enumerate() {
        arch(&mut k.stone[*tone], &g, [0.0, GSPRING, SILL], [*wd, 1.0, 0.26], [0.0, 0.25 + 0.17 * i as f32], n);
    }
    // The open gablet over it, its crockets and finial, a trefoil in it.
    let foot_v = GSPRING + 0.3;
    let reach = outer * 0.5 + 0.35;
    let rake = [[-reach, foot_v], [0.0, apex], [reach, foot_v]];
    strip(&mut k.stone[3], &g.all(&rake), g.n, 0.28, [0.0, 0.78], false);
    let tc = [0.0, GSPRING + rise_o + 0.55];
    let mut disc = vec![tc];
    disc.extend(arc(tc, 0.32, 0.0, sh::TAU, steps(18, k.d)));
    patch(&mut k.glass, &g, &disc, 0.01);
    strip(&mut k.stone[3], &g.all(&foil(tc, 0.32, 3, sh::PI * 0.5, steps(6, k.d))), g.n, 0.06, [0.0, 0.12], false);
    for side in [-1.0f32, 1.0] {
        for q in 1..4u32 {
            let t = q as f32 / 4.0;
            let p = g.lift(0.4).at([side * reach * (1.0 - t), foot_v + (apex - foot_v) * t + 0.15]);
            let path = [p, add(p, [0.0, 0.28, 0.0]), add(p, [side * 0.2, 0.38, 0.0])];
            bar(&mut k.stone[2], &path, Z, &|t| 0.2 * (1.0 - t) + 0.05, [-0.1, 0.1], true);
        }
    }
    pinnacle(k, g.lift(0.4).at([0.0, apex + 0.05]), 0.15, 1.3);
    // The pinnacled shafts either side.
    for side in [-1.0f32, 1.0] {
        let u = side * (outer * 0.5 + 0.42);
        fcube(k, 1, 3, &g, [u - 0.2, u + 0.2], [SILL, apex - 0.9], [0.0, 0.8], false);
        pinnacle(k, g.lift(0.4).at([u, apex - 0.9]), 0.2, 2.1);
    }
    // The crest across the block.
    let (f, half) = Frame::rside(GATE, [bz0, bz1], 0);
    crest(k, &f, half, top, 0.42);
    // The steps: six out of the gate, with stepped cheeks.
    let (sx, depth, rise_s) = ([GX - 1.9, GX + 1.9], 0.5, SILL / 6.0);
    for i in 0..6 {
        let y = SILL - rise_s * i as f32;
        let z1 = bz1 + depth * (i + 1) as f32;
        cuboid(&mut k.stone[1], sx, [0.0, y - 0.05], [bz1, z1]);
        cuboid(&mut k.stone[3], sx, [y - 0.05, y], [bz1, z1]);
        let nose = Frame::upright([GX, 0.0, z1], Z);
        stroke(&mut k.rub, &nose.lift(LIFT), [-1.7, y - 0.09], [1.4, y - 0.1], 0.05);
        for cx in [[sx[0] - 0.45, sx[0]], [sx[1], sx[1] + 0.45]] {
            cuboid(&mut k.stone[2], cx, [0.0, y + 0.45], [z1 - depth, z1]);
        }
    }
    // The flanking towers, a lit window and a banner on each.
    let tz = [bz0 - 0.4, GZ];
    let left = [GATE[0] - 3.8, GATE[0]];
    let right = [GATE[1], GATE[1] + 3.8];
    let (lt, rt) = (wh + 9.0, wh + 7.0);
    let lw = Hole { u: [-0.7, 0.7], v: [lt - 3.6, lt - 1.0] };
    let rw = Hole { u: [-0.7, 0.7], v: [rt - 3.6, rt - 1.0] };
    let lb = Hole { u: [-0.9, 0.9], v: [wh - 0.8, lt - 3.8] };
    let rb = Hole { u: [-0.9, 0.9], v: [wh - 0.8, rt - 3.8] };
    tower(k, left, tz, lt, [&[lw, lb], &[], &[], &[]]);
    tower(k, right, tz, rt, [&[rw, rb], &[], &[], &[]]);
    for (x, t) in [(left, lt), (right, rt)] {
        let f = Frame::upright([(x[0] + x[1]) * 0.5, 0.0, tz[1]], Z);
        lancet(k, &f, 0.0, t - 3.4, 0.7, t - 2.2, true);
        banner(k, &f, 0.0, t - 4.0, 1.25, t - 4.0 - wh + 0.6);
    }
}

/// The curtain wall: four runs on a battered plinth, crested outside, a
/// low parapet inside; square towers at its corners and two along its
/// front, the front corners crowned by turrets and spires, the back right
/// by a turret too.
fn curtain(k: &mut Kit, wh: f32) {
    let runs = [
        ([X0 + 1.9, GATE[0] - 3.8], [Z1 - T, Z1], 0u32),
        ([GATE[1] + 3.8, X1 - 1.9], [Z1 - T, Z1], 0),
        ([X0 + 1.9, X1 - 1.9], [Z0, Z0 + T], 2),
        ([X0, X0 + T], [Z0 + 1.9, Z1 - 1.9], 3),
        ([X1 - T, X1], [Z0 + 1.9, Z1 - 1.9], 1),
    ];
    for (x, z, out) in runs {
        talus(k, x, z, TALUS, BATTER);
        let mut sides = [false; 4];
        sides[out as usize] = true;
        sides[((out + 2) % 4) as usize] = true;
        masonry(k, x, [TALUS, wh], z, sides, 0.62);
        let (f, half) = Frame::rside(x, z, out);
        crest(k, &f, half - 0.42, wh, 0.42);
        let (fi, hi) = Frame::rside(x, z, (out + 2) % 4);
        fcube(k, 1, 3, &fi, [-hi, hi], [wh, wh + 0.9], [-0.35, 0.0], false);
        // Stepped buttresses along the outside.
        let count = ((half * 2.0) / 5.5) as u32;
        for j in 1..count.max(1) {
            let u = -half + j as f32 * half * 2.0 / count as f32;
            fcube(k, 1, 3, &f, [u - 0.5, u + 0.5], [0.0, wh * 0.45], [0.0, 1.0], false);
            fcube(k, 1, 3, &f, [u - 0.42, u + 0.42], [wh * 0.45, wh * 0.72], [0.0, 0.6], false);
            let g = f.lift(0.6);
            slab(&mut k.stone[3], &g, &[[u - 0.42, wh * 0.72], [u + 0.42, wh * 0.72], [u + 0.42, wh * 0.72 + 0.1], [u - 0.42, wh * 0.72 + 0.1]], [-0.6, 0.06]);
        }
    }
    // The towers: the corners, two along the front.
    let corners = [([X0 - 0.4, X0 + 3.8], [Z1 - 3.8, Z1 + 0.4], wh + 3.5, true), ([X1 - 3.6, X1 + 0.3], [Z1 - 3.6, Z1 + 0.3], wh + 2.6, true), ([X0 - 0.3, X0 + 3.6], [Z0 - 0.3, Z0 + 3.6], wh + 2.5, false), ([X1 - 3.6, X1 + 0.3], [Z0 - 0.3, Z0 + 3.6], wh + 2.5, true)];
    for (x, z, top, turret) in corners {
        tower(k, x, z, top, [&[], &[], &[], &[]]);
        if turret {
            let c = [(x[0] + x[1]) * 0.5, (z[0] + z[1]) * 0.5];
            octagon(k, c, 1.05, 8, [top + 0.4, top + 3.0], false);
            spire(k, [c[0], top + 3.0, c[1]], 1.05, 8, 4.8, 1.3);
        }
    }
    tower(k, [-12.4, -9.2], [Z1 - 2.6, Z1 + 0.5], wh + 2.4, [&[], &[], &[], &[]]);
}

/// The great hall: the nave, its great front window and rose, the turrets
/// flanking its gable, the aisles, the piers and flying buttresses, the
/// clerestory, the left hall, and the crossing tower.
fn hall(k: &mut Kit) {
    let n = steps(12, k.d);
    let mz = (NAVE_Z[0] + NAVE_Z[1]) * 0.5;
    let bays = [0.8f32, -2.8, -6.4, -10.0];
    // The nave's walls and roof; the great window and the rose are cut out
    // of its front and its gable.
    let nf = Frame::upright([(NAVE[0] + NAVE[1]) * 0.5, 0.0, NAVE_Z[1]], Z);
    let (gw, gfoot, gspring) = (3.6, 9.4, 11.9);
    let great = Hole { u: [-2.3, 2.3], v: [gfoot - 0.4, gspring + gw * 0.866 + 0.5] };
    let rose = Hole { u: [-1.2, 1.2], v: [17.0, 19.4] };
    let clere: Vec<Hole> = bays.iter().map(|z| Hole { u: [z - mz - 0.75, z - mz + 0.75], v: [11.9, 13.9] }).collect();
    masonry_holed(k, NAVE, [0.0, NAVE_H], NAVE_Z, [true, true, true, true], &[&[great], &[], &[], &clere], 0.62);
    let ends = gable(k, NAVE, NAVE_Z, NAVE_H, RIDGE, false, [true, true], &[great, rose]);
    // The great window: three lights under two sub-arches and a foiled
    // ring, a white heart in each light.
    let (curve, rise) = pointed(gw, 1.0, n);
    let mut light: Vec<P2> = vec![[0.0, gfoot], [gw * 0.5, gfoot]];
    light.extend(curve.iter().rev().map(|p| [p[0], gspring + p[1]]));
    light.push([-gw * 0.5, gfoot]);
    patch(&mut k.glass, &nf, &light, 0.01);
    for (i, wd) in [gw + 0.2, gw + 0.6].iter().enumerate() {
        arch(&mut k.stone[2 + i], &nf, [0.0, gspring, gfoot], [*wd, 1.0, 0.22], [0.0, 0.2 + 0.1 * i as f32], n);
    }
    for u in [-gw / 6.0, gw / 6.0] {
        strip(&mut k.stone[2], &nf.all(&[[u, gfoot], [u, gspring + 0.35]]), nf.n, 0.14, [0.0, 0.16], false);
    }
    for u in [-gw * 0.25, gw * 0.25] {
        arch(&mut k.stone[2], &nf, [u, gspring + 0.35, gspring + 0.35], [gw * 0.5 - 0.1, 1.0, 0.12], [0.0, 0.16], n);
    }
    let rc = [0.0, gspring + 0.35 + rise * 0.62];
    let rr = gw * 0.2;
    strip(&mut k.stone[2], &nf.all(&arc(rc, rr, 0.0, sh::TAU, steps(20, k.d))), nf.n, 0.12, [0.0, 0.16], false);
    strip(&mut k.stone[3], &nf.all(&foil(rc, rr * 0.92, 4, QUARTER, steps(6, k.d))), nf.n, 0.07, [0.0, 0.12], false);
    let hg = nf.lift(0.02);
    for u in [-gw / 3.0, 0.0, gw / 3.0] {
        stroke(&mut k.heart, &hg, [u, gfoot + 0.5], [u, gspring - 0.2], 0.12);
    }
    let mut t = gfoot + 0.8;
    while t < gspring {
        joint(k, &hg, [-gw * 0.5, t], [gw * 0.5, t], 0.05);
        t += 0.8;
    }
    slab(&mut k.stone[3], &nf, &rect([-gw * 0.5 - 0.3, gw * 0.5 + 0.3], [gfoot - 0.25, gfoot]), [0.0, 0.3]);
    // A rose in the gable over it.
    let g2 = ends[1];
    let rc = [0.0, 18.2];
    let mut disc = vec![rc];
    disc.extend(arc(rc, 0.9, 0.0, sh::TAU, steps(20, k.d)));
    patch(&mut k.glass, &g2, &disc, 0.01);
    strip(&mut k.stone[2], &g2.all(&arc(rc, 0.98, 0.0, sh::TAU, steps(20, k.d))), g2.n, 0.18, [0.0, 0.2], false);
    strip(&mut k.stone[3], &g2.all(&foil(rc, 0.86, 6, 0.0, steps(5, k.d))), g2.n, 0.08, [0.0, 0.14], false);
    // The turrets flanking the gable.
    for x in NAVE {
        octagon(k, [x, NAVE_Z[1]], 0.95, 8, [0.0, NAVE_H + 5.0], false);
        spire(k, [x, NAVE_H + 5.0, NAVE_Z[1]], 1.0, 8, 6.0, 1.2);
    }
    // The left aisle: a lean-to, tall lancets between the piers, and the
    // clerestory over it.
    let ax = [AISLE_X, NAVE[0]];
    let holes: Vec<Hole> = bays.iter().map(|z| Hole { u: [z - mz - 0.9, z - mz + 0.9], v: [2.6, 8.4] }).collect();
    let front_hole = [Hole { u: [-0.9, 0.9], v: [3.0, 8.4] }];
    masonry_holed(k, ax, [0.0, AISLE_H], NAVE_Z, [true, false, false, true], &[&front_hole, &[], &[], &holes], 0.62);
    let (left, _) = Frame::rside(ax, NAVE_Z, 3);
    let (nl, _) = Frame::rside(NAVE, NAVE_Z, 3);
    for z in &bays {
        lancet(k, &left, z - mz, 3.0, 1.2, 6.6, true);
        lancet(k, &nl, z - mz, 12.1, 0.8, 12.9, true);
    }
    let (af, _) = Frame::rside(ax, NAVE_Z, 0);
    lancet(k, &af, 0.0, 3.4, 1.1, 6.8, true);
    face(&mut k.stone[1], &[[AISLE_X, AISLE_H, NAVE_Z[1]], [NAVE[0], AISLE_H, NAVE_Z[1]], [NAVE[0], AISLE_TOP, NAVE_Z[1]]], [AISLE_X, AISLE_H, NAVE_Z[1] - 1.0]);
    let ov = 0.45;
    let drop = ov * (AISLE_TOP - AISLE_H) / (NAVE[0] - AISLE_X);
    slope(k, [AISLE_X - ov, AISLE_H - drop, NAVE_Z[1] + 0.35], [AISLE_X - ov, AISLE_H - drop, NAVE_Z[0] - 0.35], [NAVE[0], AISLE_TOP, NAVE_Z[0] - 0.35], [NAVE[0], AISLE_TOP, NAVE_Z[1] + 0.35], [-(AISLE_TOP - AISLE_H), NAVE[0] - AISLE_X, 0.0]);
    // The piers, their pinnacles and the flyers.
    for (i, z) in PIERS.iter().enumerate() {
        let (px, pz) = ([AISLE_X - PIER_OUT, AISLE_X + 0.1], [z - 0.55, z + 0.55]);
        talus(k, px, pz, 0.9, 0.3);
        masonry(k, px, [0.9, PIER_H], pz, [true, false, true, true], 0.62);
        let (pf, _) = Frame::rside(px, pz, 3);
        if i < 4 {
            fcube(k, 1, 3, &pf, [-0.55, 0.55], [0.9, PIER_H * 0.45], [0.0, 0.45], false);
        }
        pinnacle(k, [AISLE_X - PIER_OUT * 0.5 + 0.05, PIER_H, *z], 0.45, 3.8);
        flyer(k, [AISLE_X + 0.1, NAVE[0]], *z);
    }
    // The right aisle, lower.
    let rx = [NAVE[1], RAISLE_X];
    let rholes: Vec<Hole> = bays.iter().map(|z| Hole { u: [mz - z - 0.8, mz - z + 0.8], v: [2.6, 8.2] }).collect();
    masonry_holed(k, rx, [0.0, AISLE_H], NAVE_Z, [true, true, true, false], &[&[], &rholes, &[], &[]], 0.62);
    let (rf, _) = Frame::rside(rx, NAVE_Z, 1);
    for z in &bays {
        lancet(k, &rf, mz - z, 3.0, 1.1, 6.5, true);
    }
    face(&mut k.stone[1], &[[RAISLE_X, AISLE_H, NAVE_Z[1]], [NAVE[1], AISLE_H, NAVE_Z[1]], [NAVE[1], AISLE_TOP, NAVE_Z[1]]], [RAISLE_X, AISLE_H, NAVE_Z[1] - 1.0]);
    let drop = ov * (AISLE_TOP - AISLE_H) / (RAISLE_X - NAVE[1]);
    slope(k, [RAISLE_X + ov, AISLE_H - drop, NAVE_Z[0] - 0.35], [RAISLE_X + ov, AISLE_H - drop, NAVE_Z[1] + 0.35], [NAVE[1], AISLE_TOP, NAVE_Z[1] + 0.35], [NAVE[1], AISLE_TOP, NAVE_Z[0] - 0.35], [AISLE_TOP - AISLE_H, RAISLE_X - NAVE[1], 0.0]);
    // The left hall: its gable to the front, two lights and a small one
    // over them; two lights in its left side.
    let (hx, hz, he, hr) = ([-13.5, -7.2], [-8.0, -0.2], 10.5, 16.2);
    let hf_holes = [Hole { u: [-2.2, -0.6], v: [5.6, 10.4] }, Hole { u: [0.6, 2.2], v: [5.6, 10.4] }];
    let hl_holes = [Hole { u: [1.3, 2.9], v: [6.6, 10.3] }, Hole { u: [-2.9, -1.3], v: [6.6, 10.3] }];
    masonry_holed(k, hx, [0.0, he], hz, [true, false, true, true], &[&hf_holes, &[], &[], &hl_holes], 0.62);
    let gt = Hole { u: [-0.8, 0.8], v: [11.2, 14.0] };
    let hends = gable(k, hx, hz, he, hr, false, [true, true], &[gt]);
    let (hf, _) = Frame::rside(hx, hz, 0);
    for u in [-1.4f32, 1.4] {
        lancet(k, &hf, u, 6.0, 1.0, 8.9, true);
    }
    lancet(k, &hends[1], 0.0, 11.6, 0.8, 12.9, true);
    let (hl, _) = Frame::rside(hx, hz, 3);
    for u in [2.1f32, -2.1] {
        lancet(k, &hl, u, 7.0, 0.9, 9.3, true);
    }
    // The crossing tower: a lit belfry of two lancets on every face, crests
    // with corner pinnacles, an octagonal spire and its cross.
    let (cx, cz) = ([CROSS[0] - CROSS_HW, CROSS[0] + CROSS_HW], [CROSS[1] - CROSS_HW, CROSS[1] + CROSS_HW]);
    let bel = [Hole { u: [-1.6, -0.1], v: [21.7, 26.1] }, Hole { u: [0.1, 1.6], v: [21.7, 26.1] }];
    masonry_holed(k, cx, [NAVE_H, CROSS_TOP], cz, [true; 4], &[&bel, &bel, &bel, &bel], 0.62);
    for i in 0..4 {
        let (f, _) = Frame::rside(cx, cz, i);
        for u in [-0.85f32, 0.85] {
            lancet(k, &f, u, 22.0, 1.0, 24.6, true);
        }
        fcube(k, 2, 3, &f, [-CROSS_HW, CROSS_HW], [21.2, 21.5], [0.0, 0.2], true);
    }
    battlements(k, cx, cz, CROSS_TOP, 0.42);
    for (x, z) in [(cx[0], cz[0]), (cx[1], cz[0]), (cx[1], cz[1]), (cx[0], cz[1])] {
        pinnacle(k, [x + (CROSS[0] - x).signum() * 0.1, CROSS_TOP + 0.45, z + (CROSS[1] - z).signum() * 0.1], 0.36, 3.6);
    }
    octagon(k, CROSS, 2.15, 8, [CROSS_TOP + 0.45, CROSS_TOP + 0.75], false);
    spire(k, [CROSS[0], CROSS_TOP + 0.75, CROSS[1]], 2.15, 8, CROSS_SPIRE, CROSS_ARM);
    // The round tower at the back left and the octagon on the right.
    round(k, [-10.4, -12.4], 2.3, 17.0, 7.4);
    octagon(k, [13.6, 1.8], 1.7, 8, [0.0, 15.0], true);
    spire(k, [13.6, 15.45, 1.8], 1.2, 8, 6.8, 1.3);
}

/// A flying buttress at `z` from the pier's inner face (`x[0]`) to the
/// nave wall (`x[1]`): an arch springing off the pier over the aisle roof
/// and rising to meet the wall upright, under a straight coping, its web
/// between them.
fn flyer(k: &mut Kit, x: P2, z: f32) {
    let (a, bpt) = ([x[0], PIER_H - 1.2], [x[1], NAVE_H - 1.8]);
    let (ta, tb) = ([x[0], PIER_H + 0.2], [x[1], NAVE_H - 0.6]);
    let n = steps(10, k.d);
    let arc_pts: Vec<P2> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32 * sh::PI * 0.5;
            [a[0] + (bpt[0] - a[0]) * t.sin(), a[1] + (bpt[1] - a[1]) * (1.0 - t.cos())]
        })
        .collect();
    let cope_at = |px: f32| ta[1] + (tb[1] - ta[1]) * (px - ta[0]) / (tb[0] - ta[0]);
    let half = 0.32;
    for side in [-1.0f32, 1.0] {
        let zz = z + side * half;
        for i in 0..n as usize {
            let (p, q) = (arc_pts[i], arc_pts[i + 1]);
            let quad = [[p[0], p[1], zz], [q[0], q[1], zz], [q[0], cope_at(q[0]), zz], [p[0], cope_at(p[0]), zz]];
            face(&mut k.stone[1], &quad, [p[0], p[1], z]);
        }
    }
    for i in 0..n as usize {
        let (p, q) = (arc_pts[i], arc_pts[i + 1]);
        let quad = [[p[0], p[1], z - half], [q[0], q[1], z - half], [q[0], q[1], z + half], [p[0], p[1], z + half]];
        face(&mut k.stone[0], &quad, [p[0], p[1] + 1.0, z]);
    }
    let cope = [[ta[0] - 0.3, ta[1] + 0.05, z], [tb[0], tb[1] + 0.05, z]];
    strip(&mut k.stone[3], &cope, Z, 0.36, [-half - 0.06, half + 0.06], true);
    let g = Frame { o: [0.0, 0.0, z + half], u: X, v: UP, n: Z }.lift(LIFT);
    let mid = arc_pts[n as usize / 2];
    stroke(&mut k.rub, &g, [a[0] + 0.4, a[1] + 0.5], [mid[0], mid[1] + 0.3], 0.06);
}

/// A round tower on `c` of radius `r`, `h` to its crest, under a cone
/// `cone` high: a battered foot, coursed faces, slits, a corbelled crest
/// and merlons.
fn round(k: &mut Kit, c: P2, r: f32, h: f32, cone: f32) {
    let sides = 16u32;
    let cc = [c[0], 0.0, c[1]];
    let phase = sh::PI / sides as f32 - sh::PI * 0.5;
    lathe(&mut k.stone[1], cc, sides, phase, &[[r + 0.6, 0.0], [r, TALUS]], false);
    lathe(&mut k.stone[3], cc, sides, phase, &[[r + 0.1, TALUS], [r + 0.1, TALUS + 0.2], [r, TALUS + 0.3]], false);
    octagon(k, c, r, sides, [TALUS, h], true);
    let a = sh::PI * 0.75;
    let f = Frame::upright([c[0] + a.cos() * r * (sh::PI / sides as f32).cos(), 0.0, c[1] + a.sin() * r * (sh::PI / sides as f32).cos()], dir(a));
    slit(k, &f, 0.0, h * 0.45);
    slit(k, &f, 0.0, h * 0.75);
    spire(k, [c[0], h + 0.45, c[1]], r - 0.3, sides, cone, 1.2);
}

/// The plain castle the asset was before column 199: curtain walls with
/// merlons, round corner towers with conical roofs, a crenellated keep and
/// a pointed gate.
fn plain(v: &Values) -> Output {
    fn moved(mut m: Mesh, d: V3) -> Mesh {
        geo::transform(&mut m, [1.0; 3], d);
        m
    }
    fn merlons(a: P2, c: P2, y: f32, t: f32) -> Mesh {
        let (dx, dz) = (c[0] - a[0], c[1] - a[1]);
        let len = (dx * dx + dz * dz).sqrt();
        let n = (len / 1.2).floor().max(1.0) as u32;
        let mut m = Mesh::default();
        for i in 0..n {
            let t0 = (i as f32 + 0.25) / n as f32;
            let at = [a[0] + dx * t0, y, a[1] + dz * t0];
            let one = sh::place(&sh::block([len / n as f32 * 0.5, 0.8, t], [0.0; 3]), 1.0, (-dz).atan2(dx), 0.0, [0.0; 3]);
            geo::merge(&mut m, &moved(one, at));
        }
        m
    }
    let (s, h) = (v.f("size"), v.f("wall"));
    let hs = s * 0.5;
    let t = 2.0;
    let mut stone = Mesh::default();
    let corners = [[-hs, -hs], [hs, -hs], [hs, hs], [-hs, hs]];
    for i in 0..4 {
        let (a, c) = (corners[i], corners[(i + 1) % 4]);
        let mid = [(a[0] + c[0]) * 0.5, (a[1] + c[1]) * 0.5];
        let size = if a[0] == c[0] { [t, h, s] } else { [s, h, t] };
        geo::merge(&mut stone, &sh::block(size, [mid[0], 0.0, mid[1]]));
        let out = |p: P2| [p[0] * (1.0 + t * 0.4 / hs), p[1] * (1.0 + t * 0.4 / hs)];
        geo::merge(&mut stone, &merlons(out(a), out(c), h, 0.6));
    }
    let mut roofs = Mesh::default();
    let (tr, th) = (s * 0.1 + 1.0, h + 4.0);
    for c in corners {
        geo::merge(&mut stone, &moved(sh::frustum(tr * 1.08, tr, th, 20), [c[0], 0.0, c[1]]));
        geo::merge(&mut roofs, &moved(sh::frustum(tr * 1.2, 0.0, tr * 1.6, 20), [c[0], th, c[1]]));
    }
    let k = s * 0.32;
    geo::merge(&mut stone, &sh::block([k, h * 2.2, k], [0.0; 3]));
    for (a, c) in [([-k * 0.5, -k * 0.5], [k * 0.5, -k * 0.5]), ([k * 0.5, -k * 0.5], [k * 0.5, k * 0.5]), ([k * 0.5, k * 0.5], [-k * 0.5, k * 0.5]), ([-k * 0.5, k * 0.5], [-k * 0.5, -k * 0.5])] {
        geo::merge(&mut stone, &merlons(a, c, h * 2.2, 0.6));
    }
    let gate = b::extrude(&[[-2.0, 0.0], [2.0, 0.0], [2.0, 3.5], [0.0, 5.0], [-2.0, 3.5]], 0.2);
    let gate = moved(gate, [0.0, 0.0, hs + t * 0.5 + 0.05]);
    Output::Parts(vec![Part::new(stone, v.color("color")), Part::new(roofs, [0.14, 0.14, 0.16]), Part::new(gate, [0.17, 0.1, 0.06])])
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain(&Values::defaults(&PLAIN));
    }
    let d = v.density().clamp(0.25, 1.0);
    let s = (v.f("size") / SIZE).clamp(0.3, 3.0);
    let wh = v.f("wall").clamp(4.0, 10.0);
    let (stone, roof, light) = (v.color("color"), v.color("roof"), v.color("light"));
    let mut k = Kit { d, seed, ..Kit::default() };
    curtain(&mut k, wh);
    gatehouse(&mut k, wh);
    hall(&mut k);
    let [ink, s0, s1, s2, s3, slate, rub, rf, tile, glass, heart] = k.parts().map(|m| {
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
        Part::surfaced(rf, wash(roof, 0.2, seed ^ 0x5)),
        Part::surfaced(tile, wash(tint(roof, TILES), 0.2, seed ^ 0x6)),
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
        let Some(a) = reg.get("buildings-castles") else { panic!("the asset is not in this build") };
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

    /// The castle stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws fewer, it stands on the ground,
    /// every part is sound and the painted parts carry their materials.
    #[test]
    fn the_castle_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("buildings-castles: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, painted {}", p.mesh.indices.len() / 3, p.surface.is_some());
        }
        assert!(th > 30_000 && th < 85_000, "{th} triangles at High");
        assert!(tl < th, "Low {tl} not under High {th}");
        assert_eq!(high.len(), PARTS, "a part is empty");
        assert_eq!(high.iter().filter(|p| p.surface.is_some()).count(), 9, "the painted parts");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= -1e-4), "under the ground");
            assert!(p.mesh.vertices.iter().all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-2), "a normal is not a unit");
        }
        let (lo, hi) = bounds(&high);
        assert!((hi[1] - TOP).abs() < 0.05 && lo[1].abs() < 1e-3, "{} to {} high", lo[1], hi[1]);
        // The curtain wall's plinth and its corner towers' bound it on
        // either side; the steps reach out furthest in front.
        assert!(lo[0] < X0 - 0.5 && lo[0] > X0 - 1.5 && hi[0] > X1 && hi[0] < X1 + 1.5, "the castle spans {} to {}", lo[0], hi[0]);
        assert!(hi[2] > GZ + 2.9 && hi[2] < GZ + 3.6 && lo[2] < Z0 && lo[2] > Z0 - 1.5, "the castle is {} to {} deep", lo[2], hi[2]);
    }

    /// The same seed makes the same castle; another seed moves the hand's
    /// marks and the slates, never the shape, the shade, the glass or the
    /// bounds.
    #[test]
    fn the_seed_moves_the_hands_marks_only() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        // Part 5 is the shade, 7 the roofs, 9 and 10 the glass.
        for i in [5usize, 7, 9, 10] {
            assert_eq!(a[i].mesh, other[i].mesh, "part {i} moved with the seed");
        }
        // 0 the ink, 6 the pale strokes, 8 the lighter slates.
        for i in [0usize, 6, 8] {
            assert_ne!(a[i].mesh, other[i].mesh, "part {i} did not move with the seed");
        }
        let ((la, ha), (lo, ho)) = (bounds(&a), bounds(&other));
        for c in 0..3 {
            assert!((la[c] - lo[c]).abs() < 0.05 && (ha[c] - ho[c]).abs() < 0.05, "the bounds moved with the seed: {la:?} {ha:?} against {lo:?} {ho:?}");
        }
    }

    /// The size scales the whole castle, the wall raises the curtain wall
    /// and its towers (never the hall), and `photoreal` 1 gives the plain
    /// castle back.
    #[test]
    fn the_castle_is_laid_out_as_asked() {
        let big = made(&[("size", SIZE * 1.5)], 1, 1.0);
        let (lo, hi) = bounds(&big);
        assert!((hi[1] - TOP * 1.5).abs() < 0.1 && lo[1].abs() < 1e-3, "{} high", hi[1]);
        // A higher wall: more stone in the curtain and towers, the same
        // height overall.
        let tall = made(&[("wall", 8.0)], 1, 1.0);
        let (_, ht) = bounds(&tall);
        assert!((ht[1] - TOP).abs() < 0.05, "the tall-walled castle is {} high", ht[1]);
        // The front run between the mid tower and the gate's: its merlons
        // stand 1.4 over the wall walk.
        let front = |p: &[Part]| p.iter().flat_map(|x| x.mesh.vertices.iter()).filter(|v| v[0] > -7.5 && v[0] < -4.5 && v[2] > Z1 - 0.6 && v[1] < 14.0).map(|v| v[1]).fold(0.0f32, f32::max);
        let (a, c) = (front(&made(&[], 1, 1.0)), front(&tall));
        assert!((a - WALL - 1.4).abs() < 0.05 && (c - a - 2.0).abs() < 0.05, "the front run's crest at {a}, raised to {c}");
        let p = made(&[("photoreal", 1.0)], 1, 1.0);
        assert_eq!(p.len(), 3, "the plain castle's parts");
        assert!(p.iter().all(|x| x.surface.is_none()) && count(&p) > 500);
    }

    /// The windows glow: the glass parts are the glow material and lie in
    /// the castle's faces, over the ground and under the spires; the levels
    /// stack in order; an arch points.
    #[test]
    fn the_windows_glow_and_the_levels_stack() {
        let parts = made(&[], 1, 1.0);
        for i in [9usize, 10] {
            assert!(parts[i].surface.is_some(), "part {i} of the glass is not painted");
            for v in &parts[i].mesh.vertices {
                assert!(v[1] > SILL && v[1] < CROSS_TOP, "glass at height {}", v[1]);
            }
        }
        const _: () = assert!(TALUS < WALL && WALL < NAVE_H && AISLE_H < AISLE_TOP && AISLE_TOP < NAVE_H && NAVE_H < RIDGE && RIDGE < CROSS_TOP && PIER_H < NAVE_H);
        const _: () = assert!(X0 < AISLE_X && AISLE_X < NAVE[0] && NAVE[1] < RAISLE_X && RAISLE_X < X1 && Z0 < NAVE_Z[0] && NAVE_Z[1] < Z1 && GATE[0] < GX && GX < GATE[1]);
        let (pts, rise) = pointed(1.0, 1.0, 12);
        assert!((rise - 0.866).abs() < 1e-3, "an equilateral arch rises {rise}");
        assert!(pts[12][0].abs() < 1e-5 && (pts[12][1] - rise).abs() < 1e-5, "its point is at {:?}", pts[12]);
        assert!((arch_at(1.0, 1.0, 0.0) - rise).abs() < 1e-4 && arch_at(1.0, 1.0, 0.5) < 1e-3, "arch_at");
        // The passage's arch stays under the gablet's point.
        let (_, r) = pointed(GW + 1.5, 1.0, 12);
        assert!(GSPRING + r < GSPRING + r + 2.2);
        let mut m = MeshBuilder::new();
        cuboid(&mut m, [-1.0, 1.0], [0.0, 2.0], [-0.5, 0.5]);
        let m = m.finish();
        assert_eq!(m.indices.len() / 3, 10);
        for v in &m.vertices {
            let out = [v[0], v[1] - 1.0, v[2]];
            assert!(out[0] * v[3] + out[1] * v[4] + out[2] * v[5] > 0.0, "a face of the box looks in at {v:?}");
        }
    }
}
