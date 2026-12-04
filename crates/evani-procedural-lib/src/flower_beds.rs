//! Flower beds, Gothic Hand-Drawn (vegetation-flower-beds; Evani.commons
//! column 172): a raised bed as its reference draws one. A low ring of
//! rough-hewn stones, each its own block with cut corners, a pale rubbed
//! arris and lichen on its top, holds a mound of dark soil; out of it grow
//! clumps of broad strap leaves with tall crooked stems that hang glowing
//! bell flowers, leafy stems of pale lobed leaves at the back, thin spikes
//! of pale buds, tufts of grass and a mossy boulder, and ivy creeps over the
//! soil and spills over the stones.
//!
//! The style is in the shapes and the tones: stones, soil and leaves are
//! laid in a few near tones of one cold grey (dark, mid and pale silver for
//! the leaves), with the hand's marks as real, thin geometry: dark veins on
//! the pale leaves, pale midribs and edge lights on the dark ones, hatching,
//! cracks and scratches on the stones. The engine's ink outline finds every
//! leaf's edge and every fold. The bells glow a pale ice blue (their skirts
//! pale, their shoulders deeper, their insides white). In a game without
//! the recipe stage the painted parts draw flat in their tones.
//!
//! Written fresh for Evani.Dev. How the plants are put together follows the
//! usual procedural-plant pipeline (a stem as a bent line of points, with
//! leaves and flowers set along it); the ivy grows a step at a time from its
//! own heading, a seeded wobble, a pull over the bed's edge and the surface
//! under it; the bell's skirt and the leaves' outlines are plain profiles
//! (a radius down the bell, a reach round the leaf's stalk); the buds go up
//! their spike by the golden angle.

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{Output, Part, Values, noise, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the bed's length and width over its stones (m), the
/// stones' height (m), the plants' size and how much ivy there is (1: as
/// the reference).
pub const LENGTH: f32 = 2.6;
pub const WIDTH: f32 = 1.45;
pub const WALL: f32 = 0.18;
pub const GROWTH: f32 = 1.0;
pub const IVY: f32 = 1.0;
/// The bells' light, the pale leaves' silver, the stone and the soil
/// (linear).
pub const LIGHT: V3 = [0.42, 0.7, 0.98];
pub const LEAF: V3 = [0.3, 0.32, 0.37];
pub const STONE: V3 = [0.07, 0.073, 0.086];
pub const SOIL: V3 = [0.017, 0.017, 0.021];
/// The ink of joints, veins, hatching and cracks, the dark stems and the
/// bells' pale stems.
const INK: V3 = [0.008, 0.009, 0.014];
const STEM: V3 = [0.03, 0.034, 0.044];
const STEEL: V3 = [0.17, 0.2, 0.25];
/// The stone's four tones over its colour (shaded faces, bodies, tops, the
/// rubbed arrises), the lichen over it, the leaves' three over theirs (dark,
/// mid, pale), the pale lights (midribs, edges, bright blades) and the buds.
const STONES: [f32; 4] = [0.42, 0.8, 1.25, 2.0];
const LICHEN: f32 = 4.4;
const LEAVES: [f32; 3] = [0.13, 0.4, 1.0];
const RIM: f32 = 1.7;
const BUD: f32 = 1.45;
/// How far a stroke or a patch stands off its face (m).
const LIFT: f32 = 0.0018;
/// The stones' thickness across the ring and the round of the bed's corners
/// (m), at the default size.
const THICK: f32 = 0.22;
const ROUND: f32 = 0.34;
const UP: V3 = [0.0, 1.0, 0.0];
/// The golden angle (radians).
const GOLDEN: f32 = 2.399_963;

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

/// A unit vector square to `a`, as near `like` as can be.
fn square_to(a: V3, like: V3) -> V3 {
    let v = sub(like, mul(a, dot(like, a)));
    if dot(v, v) > 1e-8 {
        return normalize(v);
    }
    let other = if a[1].abs() < 0.9 { UP } else { [1.0, 0.0, 0.0] };
    normalize(sub(other, mul(a, dot(other, a))))
}

/// A curve's steps at mesh density `d`.
fn steps(n: u32, d: f32) -> u32 {
    ((n as f32 * d).round() as u32).max(2)
}

/// A seeded number in [a, c) for item `id`, channel `ch`.
fn rn(seed: u32, id: u32, ch: u32, a: f32, c: f32) -> f32 {
    sh::range(seed, id, ch, a, c)
}

/// The meshes the bed is laid into, by tone.
#[derive(Default)]
struct Kit {
    /// Dark ink: the bed under the stones, veins, hatching and cracks.
    ink: MeshBuilder,
    /// The stone in its four tones: shaded faces, bodies, tops, arrises.
    stone: [MeshBuilder; 4],
    /// Pale lichen on the stones and the boulder.
    lichen: MeshBuilder,
    /// The soil and the clods on it.
    soil: MeshBuilder,
    clod: MeshBuilder,
    /// The leaves: dark, mid, pale silver.
    leaf: [MeshBuilder; 3],
    /// Pale lights: midribs, lit edges, bright blades, scratches.
    rim: MeshBuilder,
    /// Dark stems, stalks and calyxes; the bells' pale stems.
    stem: MeshBuilder,
    steel: MeshBuilder,
    /// The spikes' pale buds.
    bud: MeshBuilder,
    /// The bells: their pale skirts, their deeper shoulders, their white
    /// insides.
    glass: MeshBuilder,
    deep: MeshBuilder,
    heart: MeshBuilder,
    /// The mesh density.
    d: f32,
}

/// How many meshes the bed is laid into.
const PARTS: usize = 18;

impl Kit {
    fn parts(self) -> [MeshBuilder; PARTS] {
        let [s0, s1, s2, s3] = self.stone;
        let [l0, l1, l2] = self.leaf;
        [self.ink, s0, s1, s2, s3, self.lichen, self.soil, self.clod, l0, l1, l2, self.rim, self.stem, self.steel, self.bud, self.glass, self.deep, self.heart]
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
}

/// A triangle, unless it has no area.
fn tri(m: &mut MeshBuilder, a: u32, b: u32, c: u32) {
    let n = {
        let p = |i: u32| m.mesh.vertices.get(i as usize).map_or([0.0; 3], |v| [v[0], v[1], v[2]]);
        cross(sub(p(b), p(a)), sub(p(c), p(a)))
    };
    if dot(n, n) > 1e-18 {
        m.tri(a, b, c);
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
    if dot(n, n) < 1e-18 {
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
        tri(m, base, base + i, base + i + 1);
    }
}

/// A flat patch on frame `f`, `h` off it.
fn patch(m: &mut MeshBuilder, f: &Frame, pts: &[P2], h: f32) {
    face(m, &f.lift(h).all(pts), sub(f.o, f.n));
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

/// A ribbon along `mid`: `half[i]` to either side of each point, facing
/// `nrm[i]`; `both` shows its back too.
fn ribbon(m: &mut MeshBuilder, mid: &[V3], half: &[V3], nrm: &[V3], both: bool) {
    let n = mid.len().min(half.len()).min(nrm.len());
    if n < 2 {
        return;
    }
    for way in [1.0f32, -1.0] {
        if way < 0.0 && !both {
            break;
        }
        let base = m.mesh.vertices.len() as u32;
        for ((p, h), nn) in mid.iter().zip(half).zip(nrm).take(n) {
            m.vertex(sub(*p, *h), mul(*nn, way));
            m.vertex(add(*p, *h), mul(*nn, way));
        }
        for i in 0..n as u32 - 1 {
            let a = base + i * 2;
            tri(m, a, a + 1, a + 3);
            tri(m, a, a + 3, a + 2);
        }
    }
}

/// A surface through rows of points (as many in every row), smooth.
struct Skin {
    cols: usize,
    pts: Vec<V3>,
    nrm: Vec<V3>,
}

impl Skin {
    /// `wrap`: the last column is the first again (a closed round).
    fn new(rows: &[Vec<V3>], wrap: bool) -> Self {
        let cols = rows.iter().map(Vec::len).min().unwrap_or(0);
        let pts: Vec<V3> = rows.iter().flat_map(|r| r.iter().copied().take(cols)).collect();
        let mut nrm = vec![[0.0f32; 3]; pts.len()];
        let count = rows.len();
        for r in 0..count.saturating_sub(1) {
            for c in 0..cols.saturating_sub(1) {
                let at = [r * cols + c, r * cols + c + 1, (r + 1) * cols + c + 1, (r + 1) * cols + c];
                let n = cross(sub(pts[at[2]], pts[at[0]]), sub(pts[at[3]], pts[at[1]]));
                for i in at {
                    nrm[i] = add(nrm[i], n);
                }
            }
        }
        if wrap && cols > 1 {
            for r in 0..count {
                let (a, b) = (r * cols, r * cols + cols - 1);
                let s = add(nrm[a], nrm[b]);
                nrm[a] = s;
                nrm[b] = s;
            }
        }
        for n in &mut nrm {
            *n = if dot(*n, *n) > 1e-20 { normalize(*n) } else { UP };
        }
        Self { cols, pts, nrm }
    }

    fn rows(&self) -> usize {
        self.pts.len() / self.cols.max(1)
    }

    /// Lay rows `from` to `to` into `m`, facing its normals' way (`way` 1)
    /// or the other (-1).
    fn lay(&self, m: &mut MeshBuilder, from: usize, to: usize, way: f32) {
        if self.cols < 2 || to <= from || self.pts.is_empty() {
            return;
        }
        let base = m.mesh.vertices.len() as u32;
        let cols = self.cols as u32;
        let rows = (to.min(self.rows() - 1) - from + 1) as u32;
        for (p, n) in self.pts.iter().zip(&self.nrm).skip(from * self.cols).take((rows * cols) as usize) {
            m.vertex(*p, mul(*n, way));
        }
        for r in 0..rows - 1 {
            for c in 0..cols - 1 {
                let a = base + r * cols + c;
                tri(m, a, a + 1, a + cols + 1);
                tri(m, a, a + cols + 1, a + cols);
            }
        }
    }

    /// Lay all of it into `m`, shown from both sides.
    fn both(&self, m: &mut MeshBuilder) {
        let last = self.rows().saturating_sub(1);
        self.lay(m, 0, last, 1.0);
        self.lay(m, 0, last, -1.0);
    }
}

/// A small faceted gem: a ring of `sides` round `c`, `r` out, between two
/// points `len` apart along `axis`.
fn gem(m: &mut MeshBuilder, c: V3, axis: V3, len: f32, r: f32, sides: u32) {
    let a = normalize(axis);
    let e1 = square_to(a, UP);
    let e2 = cross(a, e1);
    let (lo, hi) = (sub(c, mul(a, len * 0.5)), add(c, mul(a, len * 0.5)));
    let ring: Vec<V3> = (0..sides)
        .map(|i| {
            let t = i as f32 / sides as f32 * sh::TAU;
            add(c, add(mul(e1, t.cos() * r), mul(e2, t.sin() * r)))
        })
        .collect();
    for i in 0..ring.len() {
        let j = (i + 1) % ring.len();
        face(m, &[ring[i], ring[j], hi], c);
        face(m, &[ring[j], ring[i], lo], c);
    }
}

/// The bed's plan: a rounded rectangle of stones round a mound of soil.
struct Bed {
    /// Half the length and the width over the stones (m), the round of the
    /// corners, the stones' thickness across the ring and their height.
    hx: f32,
    hz: f32,
    rc: f32,
    t: f32,
    wall: f32,
    seed: u32,
    /// Each stone: where it starts and ends along the ring's middle line
    /// (m) and its height (m).
    stones: Vec<[f32; 3]>,
    /// Points along the ring's middle line, evenly spaced.
    ring: Vec<P2>,
}

impl Bed {
    fn new(length: f32, width: f32, wall: f32, seed: u32) -> Self {
        let (hx, hz) = (length * 0.5, width * 0.5);
        let t = THICK.min(width * 0.24).min(length * 0.24);
        let rc = ROUND.min(hz * 0.8).min(hx * 0.8).max(t * 0.5 + 0.02);
        let mut bed = Self { hx, hz, rc, t, wall, seed, stones: Vec::new(), ring: Vec::new() };
        let total = bed.around();
        // Stones of seeded lengths, stretched to close the ring.
        let mut cuts = vec![0.0f32];
        let mut s = 0.0f32;
        while s < total && cuts.len() < 4000 {
            s += rn(seed, cuts.len() as u32, 1, 0.19, 0.3);
            cuts.push(s);
        }
        let (k, start) = (total / s.max(1e-6), rn(seed, 0, 2, 0.0, 0.3));
        bed.stones = cuts.windows(2).enumerate().map(|(i, w)| [start + w[0] * k, start + w[1] * k, wall * rn(seed, i as u32, 3, 0.84, 1.14)]).collect();
        let n = ((total / 0.02) as usize).clamp(64, 4096);
        bed.ring = (0..n).map(|i| bed.mid(i as f32 / n as f32 * total).0).collect();
        bed
    }

    /// How far `p` is outside the stones' outer edge (under 0: inside).
    fn sdf(&self, p: P2) -> f32 {
        let q = [p[0].abs() - self.hx + self.rc, p[1].abs() - self.hz + self.rc];
        let o = [q[0].max(0.0), q[1].max(0.0)];
        (o[0] * o[0] + o[1] * o[1]).sqrt() + q[0].max(q[1]).min(0.0) - self.rc
    }

    /// The way out of the bed at `p` (a unit vector).
    fn out(&self, p: P2) -> P2 {
        let e = 2e-3;
        let g = [self.sdf([p[0] + e, p[1]]) - self.sdf([p[0] - e, p[1]]), self.sdf([p[0], p[1] + e]) - self.sdf([p[0], p[1] - e])];
        let l = (g[0] * g[0] + g[1] * g[1]).sqrt();
        if l < 1e-9 { [0.0, 1.0] } else { [g[0] / l, g[1] / l] }
    }

    /// `p`, moved in until it lies `margin` inside the stones' inner edge.
    fn inside(&self, p: P2, margin: f32) -> P2 {
        let mut p = p;
        for _ in 0..3 {
            let d = self.sdf(p) + self.t + margin;
            if d <= 0.0 {
                break;
            }
            let o = self.out(p);
            p = [p[0] - o[0] * d, p[1] - o[1] * d];
        }
        p
    }

    /// The half sizes and the corner round of the ring's middle line.
    fn middle(&self) -> [f32; 3] {
        [self.hx - self.t * 0.5, self.hz - self.t * 0.5, (self.rc - self.t * 0.5).max(0.02)]
    }

    /// The length of the ring's middle line (m).
    fn around(&self) -> f32 {
        let [hx, hz, r] = self.middle();
        4.0 * (hx - r) + 4.0 * (hz - r) + sh::TAU * r
    }

    /// The point `s` along the ring's middle line (from the front side's
    /// left end, towards +x) and the way out of the bed there.
    fn mid(&self, s: f32) -> (P2, P2) {
        let [hx, hz, r] = self.middle();
        let (a, b, q) = (2.0 * (hx - r), 2.0 * (hz - r), sh::PI * 0.5 * r);
        let mut s = s.rem_euclid(2.0 * a + 2.0 * b + 4.0 * q);
        let sides: [P2; 4] = [[0.0, 1.0], [1.0, 0.0], [0.0, -1.0], [-1.0, 0.0]];
        for (i, n) in sides.iter().enumerate() {
            let (len, h) = if i % 2 == 0 { (a, hz) } else { (b, hx) };
            let d = [n[1], -n[0]];
            if s < len {
                let along = s - len * 0.5;
                return ([n[0] * h + d[0] * along, n[1] * h + d[1] * along], *n);
            }
            s -= len;
            if s < q {
                let (sn, cs) = (s / r).sin_cos();
                let nn = [n[0] * cs + d[0] * sn, n[1] * cs + d[1] * sn];
                let c = [n[0] * (h - r) + d[0] * len * 0.5, n[1] * (h - r) + d[1] * len * 0.5];
                return ([c[0] + nn[0] * r, c[1] + nn[1] * r], nn);
            }
            s -= q;
        }
        ([-a * 0.5, hz], [0.0, 1.0])
    }

    /// The soil's height at `p` (m): a low mound, lumpy.
    fn soil(&self, p: P2) -> f32 {
        let inn = (-self.sdf(p) - self.t).max(0.0);
        let mound = 0.32 * self.wall * noise::smoothstep(0.0, (0.6 * self.hz).max(0.05), inn);
        let lump = noise::fbm2(p[0] * 9.0, p[1] * 9.0, self.seed ^ 0x51, 3, 2.0, 0.5) * 0.014;
        self.wall * 0.62 + mound + lump
    }

    /// The height of the stone nearest `p` (m).
    fn top(&self, p: P2) -> f32 {
        let mut best = (0usize, f32::MAX);
        for (i, q) in self.ring.iter().enumerate() {
            let d = (q[0] - p[0]) * (q[0] - p[0]) + (q[1] - p[1]) * (q[1] - p[1]);
            if d < best.1 {
                best = (i, d);
            }
        }
        let total = self.around();
        let s = best.0 as f32 / self.ring.len().max(1) as f32 * total;
        let first = self.stones.first().map_or(0.0, |st| st[0]);
        let s = first + (s - first).rem_euclid(total);
        self.stones.iter().find(|st| s >= st[0] && s < st[1]).map_or(self.wall, |st| st[2])
    }

    /// What lies under `p` (m up): the soil, a stone's top, or the drop
    /// down the stones' outer faces to the floor.
    fn ground(&self, p: P2) -> f32 {
        let d = self.sdf(p);
        if d < -self.t {
            self.soil(p)
        } else if d < 0.0 {
            self.top(p)
        } else {
            self.top(p) * (1.0 - noise::smoothstep(0.0, 0.07, d))
        }
    }

    /// The way that surface faces at `p`.
    fn facing(&self, p: P2) -> V3 {
        let e = 0.02;
        let dx = self.ground([p[0] + e, p[1]]) - self.ground([p[0] - e, p[1]]);
        let dz = self.ground([p[0], p[1] + e]) - self.ground([p[0], p[1] - e]);
        normalize([-dx, 2.0 * e, -dz])
    }

    /// The point on the soil over `p`.
    fn on(&self, p: P2) -> V3 {
        [p[0], self.soil(p), p[1]]
    }
}

/// Hatching on frame `f`: `n` dark strokes side by side from `at`, each
/// `len` long, slanting, `gap` apart.
fn hatch(m: &mut MeshBuilder, f: &Frame, at: P2, n: u32, len: f32, gap: f32) {
    let g = f.lift(LIFT);
    for i in 0..n {
        let u = at[0] + i as f32 * gap;
        // The strokes shorten along the set, as a hand's do.
        let l = len * (1.0 - 0.18 * i as f32);
        stroke(m, &g, [u, at[1]], [u + l * 0.42, at[1] + l * 0.9], 0.0034);
    }
}

/// A crack on frame `f` from `from`, running down in a few jagged legs.
fn crack(m: &mut MeshBuilder, f: &Frame, from: P2, len: f32, seed: u32, id: u32) {
    let g = f.lift(LIFT);
    let mut p = from;
    for leg in 0..4u32 {
        let l = len * rn(seed, id, leg * 2 + 20, 0.18, 0.34);
        let q = [p[0] + l * rn(seed, id, leg * 2 + 21, -0.7, 0.7), p[1] - l];
        stroke(m, &g, p, q, 0.0042 - 0.0007 * leg as f32);
        p = q;
    }
}

/// A blotch of lichen on frame `f` round `c`, about `r` across its half,
/// kept inside the half sizes `half` round the frame's origin.
fn blotch(m: &mut MeshBuilder, f: &Frame, c: P2, r: f32, half: P2, seed: u32, id: u32) {
    // Inside a squared-off oval, so it never hangs over a cut corner.
    let keep = |p: P2| {
        let (u, v) = (p[0] / half[0].max(1e-5), p[1] / half[1].max(1e-5));
        let k = (u * u * u * u + v * v * v * v).sqrt().sqrt();
        if k > 0.94 { [p[0] * 0.94 / k, p[1] * 0.94 / k] } else { p }
    };
    let c = keep(c);
    let mut pts = vec![c];
    for i in 0..=9u32 {
        let a = i as f32 / 9.0 * sh::TAU;
        let rr = r * rn(seed, id, 30 + i % 9, 0.55, 1.25);
        pts.push(keep([c[0] + a.cos() * rr, c[1] + a.sin() * rr]));
    }
    patch(m, f, &pts, LIFT);
}

/// One stone of the ring on the plan `foot` (its inner and outer corners at
/// its start, its outer and inner at its end), `h` high: an eight-sided
/// block (every corner cut), battered, with a chamfer round a tilted top.
fn stone(k: &mut Kit, foot: [P2; 4], h: f32, seed: u32, id: u32) {
    let c2 = [foot.iter().map(|p| p[0]).sum::<f32>() * 0.25, foot.iter().map(|p| p[1]).sum::<f32>() * 0.25];
    let mut plan: Vec<P2> = Vec::with_capacity(8);
    for i in 0..4usize {
        let (p, prev, next) = (foot[i], foot[(i + 3) % 4], foot[(i + 1) % 4]);
        let cut = |to: P2, ch: u32| {
            let (dx, dz) = (to[0] - p[0], to[1] - p[1]);
            let l = (dx * dx + dz * dz).sqrt().max(1e-6);
            let c = rn(seed, id * 16 + i as u32, ch, 0.016, 0.046).min(l * 0.3);
            [p[0] + dx / l * c, p[1] + dz / l * c]
        };
        plan.push(cut(prev, 1));
        plan.push(cut(next, 2));
    }
    // The top leans a little; the sides lean in; a chamfer under the top.
    let (ax, az) = (rn(seed, id, 3, -0.3, 0.3), rn(seed, id, 4, -0.3, 0.3));
    let top = |p: P2| h * (1.0 + ax * (p[0] - c2[0]) + az * (p[1] - c2[1]));
    let (ks, kt, ch) = (rn(seed, id, 5, 0.93, 0.97), rn(seed, id, 6, 0.8, 0.86), rn(seed, id, 7, 0.014, 0.026));
    let ring = |k: f32, drop: f32| -> Vec<V3> {
        plan.iter()
            .map(|p| {
                let q = [c2[0] + (p[0] - c2[0]) * k, c2[1] + (p[1] - c2[1]) * k];
                [q[0], (top(q) - drop).max(0.0), q[1]]
            })
            .collect()
    };
    let lo: Vec<V3> = plan.iter().map(|p| [p[0], 0.0, p[1]]).collect();
    let (sh_, tp) = (ring(ks, ch), ring(kt, 0.0));
    let inside = [c2[0], h * 0.4, c2[1]];
    for i in 0..8usize {
        let j = (i + 1) % 8;
        // Odd to even: a long face; even to odd: a cut corner.
        let long = i % 2 == 1;
        let tone = usize::from(rn(seed, id * 16 + i as u32, 8, 0.0, 1.0) > if long { 0.45 } else { 0.7 });
        face(&mut k.stone[tone], &[lo[i], lo[j], sh_[j], sh_[i]], inside);
        face(&mut k.stone[if long { 3 } else { 2 }], &[sh_[i], sh_[j], tp[j], tp[i]], inside);
    }
    face(&mut k.stone[2], &tp, inside);
    // The face that looks out of the bed: hatching in its shade, a crack,
    // lichen hanging from its top.
    let (a, b) = (lo[3], lo[4]);
    let (foot_mid, head_mid) = (mul(add(a, b), 0.5), mul(add(sh_[3], sh_[4]), 0.5));
    let along = sub(b, a);
    let half = dot(along, along).sqrt() * 0.5;
    let rise = sub(head_mid, foot_mid);
    let hs = dot(rise, rise).sqrt();
    if half > 0.03 && hs > 0.04 {
        let (u, v) = (normalize(along), normalize(rise));
        let mut n = normalize(cross(u, v));
        if dot(n, sub(foot_mid, inside)) < 0.0 {
            n = mul(n, -1.0);
        }
        let f = Frame { o: foot_mid, u, v, n };
        let sets = 1 + u32::from(rn(seed, id, 9, 0.0, 1.0) > 0.5);
        for q in 0..sets {
            let len = rn(seed, id * 4 + q, 10, 0.03, 0.06).min(hs * 0.5);
            let room = (half * 0.8 - (3 + q) as f32 * 0.011 - len * 0.42).max(-half * 0.79);
            let at = [rn(seed, id * 4 + q, 11, -half * 0.8, room), rn(seed, id * 4 + q, 12, 0.012, (hs - len - 0.02).max(0.013))];
            hatch(&mut k.ink, &f, at, 3 + q, len, 0.011);
        }
        if rn(seed, id, 13, 0.0, 1.0) < 0.32 {
            crack(&mut k.ink, &f, [rn(seed, id, 14, -half * 0.5, half * 0.5), hs * 0.98], hs * 0.8, seed, id);
        }
        if rn(seed, id, 15, 0.0, 1.0) < 0.4 {
            let r = rn(seed, id, 16, 0.018, 0.034).min(hs * 0.3);
            let g = Frame { o: add(f.o, mul(f.v, hs * 0.5)), ..f };
            blotch(&mut k.lichen, &g, [rn(seed, id, 17, -half * 0.5, half * 0.5), hs * 0.5 - r], r, [half * ks, hs * 0.5], seed, id * 8 + 5);
        }
        // A pale scratch or two.
        let g = f.lift(LIFT);
        for q in 0..2u32 {
            if rn(seed, id * 4 + q, 18, 0.0, 1.0) < 0.55 {
                let l = rn(seed, id * 4 + q, 19, 0.02, 0.045);
                let p = [rn(seed, id * 4 + q, 20, -half * 0.7, half * 0.7 - l), rn(seed, id * 4 + q, 21, hs * 0.45, hs * 0.85)];
                stroke(&mut k.rim, &g, p, [p[0] + l, p[1] - l * 0.3], 0.0028);
            }
        }
    }
    // The top: lichen, a few pen strokes.
    let nt = normalize([-h * ax, 1.0, -h * az]);
    let u = square_to(nt, sub(b, a));
    let f = Frame { o: mean(&tp), u, v: cross(nt, u), n: nt };
    let across = sub(mul(add(lo[7], lo[0]), 0.5), foot_mid);
    let size = [half * kt, dot(across, across).sqrt() * 0.5 * kt];
    if size[0] > 0.03 && size[1] > 0.03 {
        let blots = 1 + u32::from(rn(seed, id, 22, 0.0, 1.0) > 0.4) + u32::from(rn(seed, id, 23, 0.0, 1.0) > 0.75);
        for q in 0..blots {
            let c = [rn(seed, id * 4 + q, 24, -0.7, 0.7) * size[0], rn(seed, id * 4 + q, 25, -0.7, 0.7) * size[1]];
            blotch(&mut k.lichen, &f, c, rn(seed, id * 4 + q, 26, 0.018, 0.05), size, seed, id * 8 + q);
        }
        let g = f.lift(LIFT * 2.0);
        for q in 0..3u32 {
            let l = rn(seed, id * 4 + q, 27, 0.015, 0.04).min(size[1] * 0.6);
            let p = [rn(seed, id * 4 + q, 28, -size[0] * 0.6, size[0] * 0.6 - l), rn(seed, id * 4 + q, 29, -size[1] * 0.5, size[1] * 0.5 - l)];
            stroke(&mut k.ink, &g, p, [p[0] + l * 0.5, p[1] + l * 0.85], 0.003);
        }
    }
}

/// The ring of stones and the dark bed they sit on.
fn stones(k: &mut Kit, bed: &Bed) {
    let gap = 0.011;
    for (i, st) in bed.stones.iter().enumerate() {
        let i = i as u32;
        let ((p0, n0), (p1, n1)) = (bed.mid(st[0] + gap * 0.5), bed.mid(st[1] - gap * 0.5));
        // How far in and out of the ring's middle line it reaches.
        let (inn, out) = (bed.t * 0.5 * rn(bed.seed, i, 40, 0.84, 1.0), bed.t * 0.5 * rn(bed.seed, i, 41, 0.8, 1.04));
        let foot = [[p0[0] - n0[0] * inn, p0[1] - n0[1] * inn], [p0[0] + n0[0] * out, p0[1] + n0[1] * out], [p1[0] + n1[0] * out, p1[1] + n1[1] * out], [p1[0] - n1[0] * inn, p1[1] - n1[1] * inn]];
        stone(k, foot, st[2], bed.seed ^ 0x57, i);
    }
    // The dark bed: a low band under the stones, seen in their joints.
    let n = (bed.ring.len() / 2).max(24);
    let total = bed.around();
    let (w, h) = (bed.t * 0.2, bed.wall * 0.5);
    let loops: Vec<[V3; 3]> = (0..=n)
        .map(|i| {
            let (p, o) = bed.mid(i as f32 / n as f32 * total);
            let (a, b) = ([p[0] + o[0] * w, p[1] + o[1] * w], [p[0] - o[0] * w, p[1] - o[1] * w]);
            [[a[0], 0.0, a[1]], [a[0], h, a[1]], [b[0], h, b[1]]]
        })
        .collect();
    for w2 in loops.windows(2) {
        let (p, q) = (w2[0], w2[1]);
        let inside = [(p[2][0] + q[2][0]) * 0.5, 0.0, (p[2][2] + q[2][2]) * 0.5];
        face(&mut k.ink, &[p[0], q[0], q[1], p[1]], inside);
        face(&mut k.ink, &[p[1], q[1], q[2], p[2]], sub(inside, UP));
    }
}

/// The soil: a lumpy mound inside the ring, clods and a few pale pebbles.
fn soil(k: &mut Kit, bed: &Bed) {
    let [hx, hz, _] = bed.middle();
    let (nx, nz) = (steps((hx * 36.0) as u32, k.d).clamp(6, 160), steps((hz * 36.0) as u32, k.d).clamp(4, 80));
    let base = k.soil.mesh.vertices.len() as u32;
    for j in 0..=nz {
        for i in 0..=nx {
            let mut p = [-hx + 2.0 * hx * i as f32 / nx as f32, -hz + 2.0 * hz * j as f32 / nz as f32];
            // The grid's corners are pulled in under the stones.
            let d = bed.sdf(p) + bed.t * 0.5;
            if d > 0.0 {
                let o = bed.out(p);
                p = [p[0] - o[0] * d, p[1] - o[1] * d];
            }
            let e = 0.015;
            let n = normalize([bed.soil([p[0] - e, p[1]]) - bed.soil([p[0] + e, p[1]]), 2.0 * e, bed.soil([p[0], p[1] - e]) - bed.soil([p[0], p[1] + e])]);
            k.soil.vertex(bed.on(p), n);
        }
    }
    for j in 0..nz {
        for i in 0..nx {
            let a = base + j * (nx + 1) + i;
            tri(&mut k.soil, a, a + 1, a + nx + 2);
            tri(&mut k.soil, a, a + nx + 2, a + nx + 1);
        }
    }
    // Clods and pebbles, where the soil is open.
    let count = steps(((hx - bed.t) * (hz - bed.t) * 110.0) as u32, k.d).min(900);
    for i in 0..count {
        let p = [rn(bed.seed, i, 50, -hx, hx), rn(bed.seed, i, 51, -hz, hz)];
        if bed.sdf(p) > -bed.t - 0.04 {
            continue;
        }
        let s = rn(bed.seed, i, 52, 0.01, 0.03);
        let at = bed.on(p);
        let mut m = sh::blob([s, s * 0.62, s * rn(bed.seed, i, 53, 0.7, 1.2)], [at[0], at[1] + s * 0.18, at[2]], 0.5, bed.seed.wrapping_add(i), 0);
        sh::flat_shade(&mut m);
        let pebble = rn(bed.seed, i, 54, 0.0, 1.0) < 0.22;
        geo::merge(if pebble { &mut k.stone[2].mesh } else { &mut k.clod.mesh }, &m);
    }
}

/// The boulder: a lumpy stone half sunk in the soil at `at`, `r` across
/// its half, its facets toned by the way they face, lichen on its back.
fn boulder(k: &mut Kit, at: V3, r: f32, seed: u32) {
    let mut m = sh::icosphere(if k.d > 0.6 { 2 } else { 1 });
    for v in &mut m.vertices {
        let p = [v[0], v[1], v[2]];
        let s = r * (0.9 + 0.22 * noise::fbm3(mul(p, 1.6), seed ^ 0xb0, 3));
        *v = [at[0] + p[0] * s * 1.25, (at[1] + p[1] * s * 0.9).max(0.0), at[2] + p[2] * s, 0.0, 1.0, 0.0];
    }
    for t in m.indices.as_chunks::<3>().0 {
        let p = |i: u32| m.vertices.get(i as usize).map_or(at, |v| [v[0], v[1], v[2]]);
        let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
        let mut n = cross(sub(b, a), sub(c, a));
        if dot(n, n) < 1e-18 {
            continue;
        }
        n = normalize(n);
        if dot(n, sub(a, at)) < 0.0 {
            n = mul(n, -1.0);
        }
        let mid = mean(&[a, b, c]);
        let mossy = n[1] > 0.3 && noise::value3(mul(mid, 17.0), seed ^ 0xb1) > 0.5;
        let to = if mossy {
            &mut k.lichen
        } else if n[1] < 0.0 {
            &mut k.stone[0]
        } else if n[1] < 0.45 {
            &mut k.stone[1]
        } else {
            &mut k.stone[2]
        };
        face(to, &[a, b, c], at);
    }
}

/// The lobed leaf's outline on one side of its midrib, from its tip round
/// to its stalk: degrees off the midrib and the reach from the stalk's end
/// as a share of the leaf's length. Its three points are entries 0, 4, 8.
const LOBES: [P2; 12] = [[0.0, 1.0], [11.0, 0.72], [26.0, 0.4], [38.0, 0.68], [52.0, 0.86], [66.0, 0.58], [84.0, 0.34], [100.0, 0.5], [118.0, 0.6], [140.0, 0.36], [163.0, 0.22], [180.0, 0.07]];

/// A lobed leaf (five points, toothed): its stalk's end at `j`, its tip
/// along `axis`, its face towards `up`, `size` long; folded along its
/// midrib, its lobes drooping. `tone`: 0 dark, 1 mid, 2 pale. Veins run to
/// its five points.
fn lobed(k: &mut Kit, tone: usize, j: V3, set: [V3; 2], size: f32, ids: [u32; 2]) {
    let [seed, id] = ids;
    let axis = normalize(set[0]);
    let nrm = square_to(axis, set[1]);
    let side = cross(nrm, axis);
    let (fold, droop) = (rn(seed, id, 60, 0.06, 0.3), rn(seed, id, 61, 0.15, 0.55));
    // Where it reaches the floor it lies on it.
    let floor = 0.002 + 0.004 * rn(seed, id, 59, 0.0, 1.0);
    // A point of the leaf and the way its face looks there.
    let at = |u: f32, v: f32, sgn: f32| -> (V3, V3) {
        let h = fold * v.abs() - droop * (u * u + v * v);
        let p = add(j, mul(add(add(mul(axis, u), mul(side, v)), mul(nrm, h)), size));
        let p = [p[0], p[1].max(floor), p[2]];
        let n = normalize(sub(sub(nrm, mul(axis, -2.0 * droop * u)), mul(side, fold * sgn - 2.0 * droop * v)));
        (p, n)
    };
    let mut tips: Vec<V3> = Vec::with_capacity(5);
    for sgn in [1.0f32, -1.0] {
        let half = u32::from(sgn < 0.0);
        let rim: Vec<(V3, V3)> = LOBES
            .iter()
            .enumerate()
            .map(|(i, l)| {
                // The midrib's two ends are the same on both halves.
                let r = l[1] * if i == 0 || i == 11 { 1.0 } else { rn(seed, id, 62 + i as u32 + half * 12, 0.86, 1.12) };
                let a = l[0].to_radians();
                at(r * a.cos(), sgn * r * a.sin(), sgn)
            })
            .collect();
        let hub = at(0.0, 0.0, sgn);
        for way in [1.0f32, -1.0] {
            let m = &mut k.leaf[tone.min(2)];
            let base = m.vertex(hub.0, mul(hub.1, way));
            for (p, n) in &rim {
                m.vertex(*p, mul(*n, way));
            }
            for i in 1..rim.len() as u32 {
                tri(m, base, base + i, base + i + 1);
            }
        }
        for i in [0usize, 4, 8] {
            if i > 0 || sgn > 0.0 {
                tips.push(rim[i].0);
            }
        }
    }
    // The veins: dark on a pale or mid leaf, pale on a dark one.
    let m = if tone == 0 { &mut k.rim } else { &mut k.ink };
    let hub = add(j, mul(nrm, LIFT * 1.4));
    for tip in tips {
        let ray = sub(tip, j);
        let across = mul(square_to(normalize(ray), side), size * 0.026);
        let end = add(add(j, mul(ray, 0.93)), mul(nrm, LIFT * 1.4));
        let end = [end[0], end[1].max(floor * 0.5), end[2]];
        let base = m.vertex(sub(hub, across), nrm);
        m.vertex(add(hub, across), nrm);
        m.vertex(end, nrm);
        tri(m, base, base + 1, base + 2);
    }
}

/// A leaf's stalk from `a` to `b`: a thin dark ribbon.
fn stalk(k: &mut Kit, a: V3, b: V3, w: f32) {
    let along = sub(b, a);
    if dot(along, along) < 1e-10 {
        return;
    }
    let t = normalize(along);
    let nrm = square_to(t, UP);
    let half = mul(cross(nrm, t), w * 0.5);
    ribbon(&mut k.stem, &[a, b], &[half, half], &[nrm, nrm], true);
}

/// A strap leaf from `base`, arching out towards heading `yaw`: `size` is
/// its length and its width (m); `bend` its rise at the foot and how far it
/// arches over (degrees) and its fold along the midrib (radians). A pale
/// midrib, and a pale light along the edge `edge` (1 or -1).
fn strap(k: &mut Kit, tone: usize, base: V3, yaw: f32, size: P2, bend: [f32; 3], edge: f32) {
    let n = steps(9, k.d);
    let (out, [len, width], [rise, arch, fold]) = (dir(yaw), size, bend);
    let side = [-out[2], 0.0, out[0]];
    let (sf, cf) = fold.sin_cos();
    let mut p = base;
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let (mut mids, mut ribs, mut faces) = (Vec::new(), Vec::new(), Vec::new());
    let (mut lit, mut lit_half, mut lit_face) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let a = (rise - arch * t.powf(1.4)).to_radians();
        let (tan, nrm) = (add(mul(out, a.cos()), mul(UP, a.sin())), sub(mul(UP, a.cos()), mul(out, a.sin())));
        // Lance-shaped: broadest under its middle, a point at its tip.
        let w = width * 0.5 * (sh::PI * t.powf(0.65)).sin().max(0.0).powf(0.8).max(0.3 * (1.0 - 3.0 * t));
        // Where it reaches the floor it lies on it.
        let keep = |q: V3| [q[0], q[1].max(0.004), q[2]];
        let reach = |sgn: f32| keep(add(p, add(mul(side, sgn * w * cf), mul(nrm, w * sf))));
        let (l, r) = (reach(-1.0), reach(1.0));
        left.push(vec![keep(p), l]);
        right.push(vec![keep(p), r]);
        mids.push(keep(add(keep(p), mul(nrm, LIFT * 1.6))));
        ribs.push(mul(side, width * 0.036 * (1.0 - 0.8 * t)));
        faces.push(nrm);
        // The lit edge: the outer sixth of one half, a hair over it.
        let (e, half_n) = (reach(edge), normalize(sub(mul(nrm, cf), mul(side, edge * sf))));
        let inward = mul(sub(p, e), 0.09);
        lit.push(keep(add(add(e, inward), mul(half_n, LIFT))));
        lit_half.push(inward);
        lit_face.push(half_n);
        p = add(p, mul(tan, len / n as f32));
    }
    Skin::new(&left, false).both(&mut k.leaf[tone.min(2)]);
    Skin::new(&right, false).both(&mut k.leaf[tone.min(2)]);
    let pale = if tone == 2 { &mut k.ink } else { &mut k.rim };
    ribbon(pale, &mids, &ribs, &faces, false);
    if tone < 2 {
        ribbon(&mut k.rim, &lit, &lit_half, &lit_face, false);
    }
}

/// A clump of `count` strap leaves round `base`, each about `len` long.
fn rosette(k: &mut Kit, base: V3, count: u32, len: f32, ids: [u32; 2]) {
    let [seed, id] = ids;
    for j in 0..count {
        let q = id * 32 + j;
        let yaw = (j as f32 + rn(seed, q, 70, -0.3, 0.3)) / count.max(1) as f32 * sh::TAU + rn(seed, id, 71, 0.0, sh::TAU);
        let l = len * rn(seed, q, 72, 0.62, 1.1);
        let tone = usize::from(rn(seed, q, 73, 0.0, 1.0) > 0.72);
        let bend = [rn(seed, q, 74, 56.0, 82.0), rn(seed, q, 75, 70.0, 140.0), rn(seed, q, 76, 0.2, 0.42)];
        let edge = if rn(seed, q, 77, 0.0, 1.0) > 0.5 { 1.0 } else { -1.0 };
        strap(k, tone, add(base, mul(dir(yaw), 0.012)), yaw, [l, l * rn(seed, q, 78, 0.23, 0.32)], bend, edge);
    }
}

/// A bell's stem from `base`: up `h` (m) to the top of its crook, which
/// bends over towards heading `yaw` in a hook of radius `hook`. Where it
/// ends and the way it points there.
fn crook(k: &mut Kit, base: V3, yaw: f32, size: P2, ids: [u32; 2]) -> (V3, V3) {
    let ([h, hook], [seed, id]) = (size, ids);
    let out = dir(yaw);
    let (n1, n2) = (steps(7, k.d), steps(10, k.d));
    // It leans back from its hook at the foot, then comes upright.
    let (a0, a1) = (sh::PI * 0.5 + rn(seed, id, 80, 0.04, 0.16), sh::PI * 0.5 - rn(seed, id, 81, 0.02, 0.12));
    let turn = rn(seed, id, 82, 2.75, 3.3);
    let tan = |a: f32| add(mul(out, a.cos()), mul(UP, a.sin()));
    let mut pts = vec![base];
    let mut p = base;
    let straight = (h - hook).max(h * 0.4);
    for i in 1..=n1 {
        p = add(p, mul(tan(a0 + (a1 - a0) * i as f32 / n1 as f32), straight / n1 as f32));
        pts.push(p);
    }
    let mut a = a1;
    for _ in 0..n2 {
        a -= turn / n2 as f32;
        p = add(p, mul(tan(a), hook * turn / n2 as f32));
        pts.push(p);
    }
    let thick = (h / 0.8).clamp(0.45, 1.1);
    geo::merge(&mut k.steel.mesh, &sh::tube(&pts, |t| (0.0095 - 0.0055 * t) * thick, steps(6, k.d).max(4)));
    (p, tan(a))
}

/// The bell's radius down its length (0 its top, 1 its lip), as a share of
/// its widest: a shoulder, a waist, a flaring skirt.
const BELL: [P2; 6] = [[0.0, 0.14], [0.12, 0.52], [0.32, 0.8], [0.56, 0.88], [0.76, 1.0], [1.0, 1.34]];

/// A bell flower hanging from `at` along `axis`, `len` long: six petals
/// joined into a skirt, their points flaring out, under a dark calyx.
fn bell(k: &mut Kit, at: V3, axis: V3, len: f32, turn: f32) {
    let a = normalize(axis);
    let e1 = square_to(a, [turn.cos(), 0.0, turn.sin()]);
    let e2 = cross(a, e1);
    let cols = 12u32;
    let wide = len * 0.4;
    let round = |s: f32, r: f32, c: u32| {
        let t = c as f32 / cols as f32 * sh::TAU;
        add(add(at, mul(a, s * len)), add(mul(e1, t.cos() * r), mul(e2, t.sin() * r)))
    };
    let rows: Vec<Vec<V3>> = BELL
        .iter()
        .enumerate()
        .map(|(i, pr)| {
            (0..=cols)
                .map(|c| {
                    // The lip: a point on every petal, a notch between two.
                    let (s, r) = if i + 1 == BELL.len() && c % 2 == 1 { (0.82, 1.04) } else { (pr[0], pr[1]) };
                    round(s, r * wide, c)
                })
                .collect()
        })
        .collect();
    let skin = Skin::new(&rows, true);
    // Which way its normals look: out of the bell, or in.
    let probe = 2 * skin.cols;
    let way = if dot(skin.nrm[probe], sub(skin.pts[probe], add(at, mul(a, BELL[2][0] * len)))) >= 0.0 { 1.0 } else { -1.0 };
    skin.lay(&mut k.deep, 0, 2, way);
    skin.lay(&mut k.glass, 2, BELL.len() - 1, way);
    skin.lay(&mut k.heart, 0, BELL.len() - 1, -way);
    // The calyx: a dark cap with six points down the shoulder.
    let cap: Vec<Vec<V3>> = [[-0.07f32, 0.12], [0.03, 0.34], [0.15, 0.6]]
        .iter()
        .enumerate()
        .map(|(i, pr)| (0..=cols).map(|c| if i == 2 && c % 2 == 1 { round(0.27, 0.74 * wide + 0.003, c) } else { round(pr[0], pr[1] * wide + 0.003, c) }).collect())
        .collect();
    let cap = Skin::new(&cap, true);
    let way = if dot(cap.nrm[cap.cols], sub(cap.pts[cap.cols], add(at, mul(a, 0.03 * len)))) >= 0.0 { 1.0 } else { -1.0 };
    cap.lay(&mut k.stem, 0, 2, way);
}

/// A clump of bells at `base`: strap leaves round its foot and a crooked
/// stem for each of `stems` (its height (m), the heading its hook bends
/// towards (degrees) and its bell's length (m)).
fn bells(k: &mut Kit, base: V3, stems: &[[f32; 3]], leaves: [f32; 2], grow: f32, ids: [u32; 2]) {
    let [seed, id] = ids;
    rosette(k, base, leaves[0] as u32, leaves[1] * grow, ids);
    for (i, s) in stems.iter().enumerate() {
        let q = id * 16 + i as u32;
        let yaw = s[1].to_radians() + rn(seed, q, 85, -0.25, 0.25);
        let h = s[0] * grow * rn(seed, q, 86, 0.94, 1.06);
        let hook = (0.05 + 0.07 * s[0] / 0.86) * grow;
        let foot = add(base, mul(dir(rn(seed, q, 87, 0.0, sh::TAU)), 0.02));
        let (end, way) = crook(k, foot, yaw, [h, hook], [seed, q]);
        // It hangs: mostly straight down, a little the way the stem ends.
        let axis = normalize(add(mul(way, 0.5), [0.0, -1.0, 0.0]));
        bell(k, end, axis, s[2] * grow, rn(seed, q, 88, 0.0, 1.0));
    }
}

/// A spike of buds from `base`, `h` high, leaning towards heading `yaw`.
/// `hung`: its buds hang to one side on a bowed stem (else they stand up
/// it by the golden angle).
fn spike(k: &mut Kit, base: V3, h: f32, yaw: f32, hung: bool, ids: [u32; 2]) {
    let [seed, id] = ids;
    let out = dir(yaw);
    let n = steps(7, k.d);
    let bow = if hung { 0.34 } else { 0.14 };
    let at = |t: f32| add(base, add(mul(UP, h * t * (1.0 - 0.1 * t * bow / 0.14)), mul(out, h * bow * t * t)));
    let pts: Vec<V3> = (0..=n).map(|i| at(i as f32 / n as f32)).collect();
    geo::merge(&mut k.stem.mesh, &sh::tube(&pts, |t| 0.0046 - 0.003 * t, 4));
    let buds = ((h * rn(seed, id, 90, 26.0, 34.0)) as u32).clamp(5, 16);
    for b in 0..buds {
        let f = b as f32 / buds as f32;
        let node = at(0.4 + 0.6 * f);
        let size = (0.038 - 0.02 * f) * (h / 0.4).clamp(0.6, 1.3);
        if hung {
            let o = dir(yaw + rn(seed, id * 32 + b, 91, -0.5, 0.5));
            let c = add(node, add(mul(o, size * 0.8), mul(UP, -size * 0.55)));
            stalk(k, node, add(c, mul(UP, size * 0.4)), 0.003);
            gem(&mut k.bud, c, UP, size * 0.9, size * 0.42, 5);
        } else {
            let o = dir(b as f32 * GOLDEN + rn(seed, id, 92, 0.0, sh::TAU));
            let axis = normalize(add(mul(o, 0.75), mul(UP, 0.7)));
            gem(&mut k.bud, add(node, mul(axis, size * 0.55)), axis, size, size * 0.3, 4);
        }
    }
    // A few narrow leaves at its foot.
    for j in 0..3u32 {
        let q = id * 32 + j;
        let l = h * rn(seed, q, 93, 0.35, 0.6);
        strap(k, usize::from(j == 1), base, rn(seed, q, 94, 0.0, sh::TAU), [l, l * 0.11], [rn(seed, q, 95, 68.0, 84.0), rn(seed, q, 96, 40.0, 95.0), 0.35], 1.0);
    }
}

/// A tuft of `blades` grass blades at `base`, about `h` high.
fn tuft(k: &mut Kit, base: V3, blades: u32, h: f32, ids: [u32; 2]) {
    let [seed, id] = ids;
    let n = steps(3, k.d);
    for b in 0..steps(blades, k.d) {
        let q = id * 64 + b;
        let yaw = rn(seed, q, 100, 0.0, sh::TAU);
        let (out, hh) = (dir(yaw), h * rn(seed, q, 101, 0.45, 1.1));
        let (bend, w) = (hh * rn(seed, q, 102, 0.15, 0.75), rn(seed, q, 103, 0.006, 0.011));
        let side = [-out[2], 0.0, out[0]];
        let root = add(base, mul(out, rn(seed, q, 104, 0.0, 0.03)));
        let (mut mid, mut half, mut nrm) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..=n {
            let t = i as f32 / n as f32;
            mid.push(add(root, add(mul(UP, hh * t * (1.0 - 0.2 * t)), mul(out, bend * t * t))));
            half.push(mul(side, w * 0.5 * (1.0 - t)));
            nrm.push(normalize(sub(mul(out, hh * (1.0 - 0.4 * t)), mul(UP, 2.0 * bend * t))));
        }
        let r = rn(seed, q, 105, 0.0, 1.0);
        let to = if r < 0.55 {
            &mut k.leaf[0]
        } else if r < 0.88 {
            &mut k.leaf[1]
        } else {
            &mut k.rim
        };
        ribbon(to, &mid, &half, &nrm, true);
    }
}

/// A leafy stem from `base`, `h` high, leaning towards heading `yaw`:
/// lobed leaves on stalks up it by the golden angle, smaller to its top.
fn leafy(k: &mut Kit, base: V3, h: f32, yaw: f32, grow: f32, ids: [u32; 2]) {
    let [seed, id] = ids;
    let out = dir(yaw);
    let n = ((h / 0.06) as u32).clamp(5, 18);
    let lean = rn(seed, id, 110, 0.08, 0.22);
    let at = |t: f32| add(base, add(mul(UP, h * t), mul(out, h * lean * t * t)));
    let pts: Vec<V3> = (0..=n).map(|i| at(i as f32 / n as f32)).collect();
    geo::merge(&mut k.stem.mesh, &sh::tube(&pts, |t| 0.008 - 0.006 * t, steps(5, k.d).max(3)));
    for i in 2..=n {
        let (q, t) = (id * 32 + i, i as f32 / n as f32);
        let o = dir(i as f32 * GOLDEN + rn(seed, id, 111, 0.0, sh::TAU));
        let node = pts[i as usize];
        let reach = rn(seed, q, 112, 0.045, 0.1) * (1.0 - 0.5 * t) * grow * (h / 0.5).clamp(0.55, 1.0);
        let j = add(node, add(mul(o, reach * 0.85), mul(UP, reach * 0.45)));
        stalk(k, node, j, 0.0045);
        let size = (0.2 - 0.09 * t) * grow * rn(seed, q, 113, 0.85, 1.15) * (h / 0.5).clamp(0.55, 1.0);
        // The low leaves in the shade, the high ones pale.
        let r = rn(seed, q, 114, 0.0, 1.0) + 0.5 * t;
        let tone = if r < 0.3 {
            0
        } else if r < 0.72 {
            1
        } else {
            2
        };
        let axis = add(o, mul(UP, rn(seed, q, 115, -0.5, -0.1)));
        lobed(k, tone, j, [axis, add(UP, mul(o, 0.45))], size, [seed, q]);
    }
    // The tip: a small leaf looking up.
    let top = at(1.0);
    lobed(k, 2, top, [add(UP, mul(out, 0.5)), sub(mul(out, -1.0), mul(UP, -0.3))], 0.08 * grow * (h / 0.5).clamp(0.55, 1.0), [seed, id * 32 + 31]);
}

/// A runner of ivy from `from` over the soil, the stones and down their
/// outer faces: it goes its own way (`heading`, radians), wobbles, and is
/// pulled over the bed's edge; a lobed leaf to either side at every step.
fn vine(k: &mut Kit, bed: &Bed, from: P2, heading: f32, size: P2, ids: [u32; 2]) {
    let ([len, grow], [seed, id]) = (size, ids);
    let step = 0.046;
    let n = ((len / step) as u32).clamp(2, 60);
    let (mut p, mut a) = (from, heading);
    let mut pts: Vec<V3> = Vec::new();
    for i in 0..=n {
        let here = [p[0], bed.ground(p) + 0.008, p[1]];
        pts.push(here);
        let q = id * 64 + i;
        let facing = bed.facing(p);
        let fwd = square_to(facing, [a.cos(), 0.0, a.sin()]);
        let side = cross(facing, fwd);
        if i > 0 {
            let sgn = if i % 2 == 0 { 1.0 } else { -1.0 };
            let turn = sgn * rn(seed, q, 120, 0.7, 1.8);
            // On the stones' faces the leaves hang.
            let sag = 0.15 + 0.6 * (1.0 - facing[1]);
            let axis = normalize(add(add(mul(fwd, turn.cos()), mul(side, turn.sin())), [0.0, -sag, 0.0]));
            let j = add(here, add(mul(facing, rn(seed, q, 121, 0.012, 0.04)), mul(axis, rn(seed, q, 122, 0.012, 0.03))));
            stalk(k, here, j, 0.003);
            let r = rn(seed, q, 123, 0.0, 1.0);
            let tone = if r < 0.1 {
                0
            } else if r < 0.4 {
                1
            } else {
                2
            };
            let leaf = rn(seed, q, 124, 0.068, 0.12) * grow * (1.0 - 0.35 * i as f32 / n as f32);
            lobed(k, tone, j, [axis, add(facing, [0.0, 0.35, 0.0])], leaf, [seed, q]);
        }
        // Onwards: its own way, a wobble, and the pull over the edge.
        let o = bed.out(p);
        let want = o[1].atan2(o[0]);
        a += rn(seed, q, 125, -0.45, 0.45) + (want - a).sin() * 0.3;
        let mut next = [p[0] + a.cos() * step, p[1] + a.sin() * step];
        let fall = (bed.ground(next) - bed.ground(p)).abs();
        if fall > step {
            // Down a face: shorter steps along the floor.
            let k2 = step / (step * step + fall * fall).sqrt();
            next = [p[0] + a.cos() * step * k2, p[1] + a.sin() * step * k2];
        }
        p = next;
        if bed.sdf(p) > 0.15 {
            break;
        }
    }
    geo::merge(&mut k.stem.mesh, &sh::tube(&pts, |t| 0.0036 * (1.0 - 0.6 * t), 3));
}

/// A bell clump of the bed: its place (-1 to 1 along the bed and across
/// it), its strap leaves (how many, how long (m)) and its stems.
struct Clump {
    at: P2,
    leaves: [f32; 2],
    stems: &'static [[f32; 3]],
}

/// The bell clumps: the tall one at the left end, a low one at the front,
/// a thin one at the back, one at the right.
const CLUMPS: [Clump; 4] = [
    Clump { at: [-0.7, -0.08], leaves: [8.0, 0.54], stems: &[[1.0, 30.0, 0.145], [0.7, 205.0, 0.125], [0.8, 70.0, 0.08], [0.55, 15.0, 0.13]] },
    Clump { at: [-0.12, 0.56], leaves: [6.0, 0.22], stems: &[[0.29, 25.0, 0.072], [0.25, 200.0, 0.066], [0.21, 85.0, 0.068]] },
    Clump { at: [0.26, -0.66], leaves: [5.0, 0.36], stems: &[[0.8, 30.0, 0.1], [0.62, 210.0, 0.088]] },
    Clump { at: [0.72, 0.12], leaves: [7.0, 0.4], stems: &[[0.46, 205.0, 0.105], [0.4, 30.0, 0.1], [0.31, 100.0, 0.07]] },
];
/// The leafy stems (place, height (m), heading (degrees)), the clumps of
/// dark strap leaves (place, how many, how long (m)), the spikes (place,
/// height (m), 1: hung), the tufts (place, blades, height (m)) and the ivy
/// (place, heading (degrees), runners, length (m)).
const LEAFY: [[f32; 4]; 17] = [
    [0.6, -0.66, 0.86, 20.0],
    [0.7, -0.5, 0.78, 250.0],
    [0.52, -0.5, 0.62, 140.0],
    [-0.24, -0.72, 0.62, 200.0],
    [-0.14, -0.6, 0.5, 30.0],
    [-0.34, -0.56, 0.4, 110.0],
    [0.93, -0.62, 0.36, 300.0],
    [-0.3, 0.3, 0.2, 60.0],
    [0.16, 0.12, 0.24, 200.0],
    [0.34, 0.34, 0.18, 320.0],
    [0.8, -0.1, 0.26, 100.0],
    [-0.5, -0.3, 0.3, 250.0],
    [0.1, -0.5, 0.3, 10.0],
    [-0.8, 0.22, 0.2, 150.0],
    [0.56, 0.02, 0.2, 40.0],
    [-0.06, 0.3, 0.16, 280.0],
    [0.96, 0.3, 0.2, 0.0],
];
const STRAPS: [[f32; 4]; 4] = [[-0.3, -0.18, 8.0, 0.44], [0.44, -0.16, 7.0, 0.4], [0.9, -0.4, 5.0, 0.32], [-0.94, -0.5, 5.0, 0.3]];
const SPIKES: [[f32; 4]; 11] = [
    [-0.46, -0.62, 0.52, 0.0],
    [-0.4, -0.48, 0.42, 0.0],
    [-0.56, 0.02, 0.32, 1.0],
    [-0.5, 0.14, 0.25, 1.0],
    [0.42, -0.34, 0.42, 0.0],
    [0.5, -0.44, 0.34, 0.0],
    [0.9, -0.24, 0.38, 0.0],
    [0.84, -0.4, 0.3, 0.0],
    [0.5, 0.26, 0.27, 1.0],
    [0.04, -0.78, 0.46, 0.0],
    [-0.86, -0.62, 0.34, 0.0],
];
const TUFTS: [[f32; 4]; 11] = [
    [-0.5, 0.62, 14.0, 0.2],
    [0.05, 0.36, 16.0, 0.22],
    [0.26, 0.52, 12.0, 0.16],
    [0.38, 0.02, 16.0, 0.26],
    [0.62, 0.56, 12.0, 0.17],
    [0.0, -0.36, 14.0, 0.24],
    [-0.9, 0.42, 10.0, 0.15],
    [0.92, -0.04, 12.0, 0.2],
    [-0.16, 0.12, 12.0, 0.18],
    [0.3, -0.5, 12.0, 0.22],
    [-0.62, -0.5, 10.0, 0.2],
];
const VINES: [[f32; 5]; 10] = [
    [-0.82, 0.62, 135.0, 5.0, 0.66],
    [-0.3, 0.7, 95.0, 5.0, 0.6],
    [0.12, 0.74, 80.0, 3.0, 0.44],
    [0.52, 0.66, 70.0, 4.0, 0.54],
    [0.84, 0.6, 60.0, 4.0, 0.6],
    [-0.93, -0.2, 185.0, 4.0, 0.54],
    [0.56, 0.28, 300.0, 3.0, 0.4],
    [-0.6, 0.3, 30.0, 3.0, 0.36],
    [0.2, -0.1, 200.0, 3.0, 0.34],
    [-0.4, 0.5, 250.0, 3.0, 0.34],
];
/// Where the boulder lies and its half size as a share of the bed's width.
const ROCK: [f32; 3] = [0.08, -0.04, 0.13];

/// Everything that grows in the bed, laid out as its reference: one set
/// for every `LENGTH` of the bed.
fn plants(k: &mut Kit, bed: &Bed, grow: f32, ivy: f32) {
    let seed = bed.seed;
    let sets = ((bed.hx * 2.0 / LENGTH).round() as u32).clamp(1, 8);
    let span = (bed.hx - bed.t) / sets as f32;
    for s in 0..sets {
        let own = seed ^ s.wrapping_mul(0x9e37_79b9);
        let x0 = -(bed.hx - bed.t) + span * (2 * s + 1) as f32;
        let spot = |at: P2, margin: f32| bed.inside([x0 + at[0] * span, at[1] * (bed.hz - bed.t)], margin);
        boulder(k, bed.on(spot([ROCK[0], ROCK[1]], 0.1)), (ROCK[2] * bed.hz * 2.0).min(0.26), own);
        for (i, c) in STRAPS.iter().enumerate() {
            rosette(k, bed.on(spot([c[0], c[1]], 0.06)), c[2] as u32, c[3] * grow, [own ^ 0x11, i as u32]);
        }
        for (i, c) in CLUMPS.iter().enumerate() {
            bells(k, bed.on(spot(c.at, 0.08)), c.stems, c.leaves, grow, [own ^ 0x12, i as u32]);
        }
        for (i, c) in LEAFY.iter().enumerate() {
            leafy(k, bed.on(spot([c[0], c[1]], 0.05)), c[2] * grow, c[3].to_radians(), grow, [own ^ 0x13, i as u32]);
        }
        for (i, c) in SPIKES.iter().enumerate() {
            let yaw = rn(own, i as u32, 130, 0.0, sh::TAU);
            spike(k, bed.on(spot([c[0], c[1]], 0.04)), c[2] * grow, yaw, c[3] > 0.5, [own ^ 0x14, i as u32]);
        }
        for (i, c) in TUFTS.iter().enumerate() {
            tuft(k, bed.on(spot([c[0], c[1]], 0.04)), c[2] as u32, c[3] * grow, [own ^ 0x15, i as u32]);
        }
        for (i, c) in VINES.iter().enumerate() {
            let runners = (c[3] * ivy).round() as u32;
            for r in 0..runners {
                let q = i as u32 * 8 + r;
                // The runners fan out from their root.
                let heading = c[2].to_radians() + (r as f32 - (runners - 1) as f32 * 0.5) * 0.55 + rn(own, q, 131, -0.2, 0.2);
                let from = spot([c[0], c[1]], 0.03);
                let from = [from[0] + rn(own, q, 132, -0.05, 0.05), from[1] + rn(own, q, 133, -0.05, 0.05)];
                vine(k, bed, bed.inside(from, 0.0), heading, [c[4] * rn(own, q, 134, 0.7, 1.15), grow], [own ^ 0x16, q]);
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
/// grain (the Gothic bollards' wash, column 166; `rough` is how far the
/// cast shows).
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

pub fn make(v: &Values, seed: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let (length, width) = (v.f("length").max(0.5), v.f("width").max(0.3));
    let wall = v.f("wall").clamp(0.05, 0.6);
    let (grow, ivy) = (v.f("growth").clamp(0.2, 2.0), v.f("ivy").clamp(0.0, 2.0));
    let (light, leaf, rock, earth) = (v.color("color"), v.color("leaf"), v.color("stone"), v.color("soil"));
    let bed = Bed::new(length, width, wall, seed);
    let mut k = Kit { d, ..Kit::default() };
    stones(&mut k, &bed);
    soil(&mut k, &bed);
    plants(&mut k, &bed, grow, ivy);
    let [ink, s0, s1, s2, s3, lichen, soil, clod, l0, l1, l2, rim, stem, steel, bud, glass, deep, heart] = k.parts().map(done);
    let glow = |rgb: V3, power: f32, sd: u32| presets::GLOW_BULB_WHITE.variant(0).extras(0).set_colour(0, rgb).number(0, power / 8.0).seed(seed ^ sd);
    let mut parts = vec![
        Part::new(ink, INK).material("stone"),
        Part::surfaced(s0, wash(tint(rock, STONES[0]), 0.6, seed ^ 0x1)),
        Part::surfaced(s1, wash(tint(rock, STONES[1]), 0.6, seed ^ 0x2)),
        Part::surfaced(s2, wash(tint(rock, STONES[2]), 0.6, seed ^ 0x3)),
        Part::surfaced(s3, wash(tint(rock, STONES[3]), 0.6, seed ^ 0x4)),
        Part::surfaced(lichen, wash(tint(rock, LICHEN), 0.9, seed ^ 0x5)),
        Part::surfaced(soil, wash(earth, 1.0, seed ^ 0x6)),
        Part::surfaced(clod, wash(tint(earth, 1.9), 1.0, seed ^ 0x7)),
        Part::surfaced(l0, wash(tint(leaf, LEAVES[0]), 0.3, seed ^ 0x8)),
        Part::surfaced(l1, wash(tint(leaf, LEAVES[1]), 0.3, seed ^ 0x9)),
        Part::surfaced(l2, wash(tint(leaf, LEAVES[2]), 0.3, seed ^ 0xa)),
        Part::new(rim, tint(leaf, RIM)).material("stone"),
        Part::surfaced(stem, wash(STEM, 0.3, seed ^ 0xb)),
        Part::surfaced(steel, wash(STEEL, 0.3, seed ^ 0xc)),
        Part::new(bud, tint(leaf, BUD)).material("stone"),
        // The skirts pale, half way from the light's colour to white.
        Part::surfaced(glass, glow([0.5 + light[0] * 0.5, 0.5 + light[1] * 0.5, 0.5 + light[2] * 0.5], 2.6, 0xd)),
        Part::surfaced(deep, glow(light, 1.3, 0xe)),
        Part::surfaced(heart, glow([0.92, 0.97, 1.0], 4.0, 0xf)),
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
        let Some(a) = reg.get("vegetation-flower-beds") else { panic!("the asset is not in this build") };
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

    /// The bed stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more, it stands on the
    /// ground, every part is sound and the painted parts carry their
    /// materials.
    #[test]
    fn the_bed_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("vegetation-flower-beds: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 25_000 && th < 90_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(high.len(), PARTS, "a part is empty");
        assert_eq!(high.iter().filter(|p| p.surface.is_some()).count(), 15, "the painted parts");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= 0.0), "under the ground");
            assert!(p.mesh.vertices.iter().all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-2), "a normal is not a unit");
        }
        // No triangle without an area.
        for p in &high {
            for t in p.mesh.indices.as_chunks::<3>().0 {
                let q = |i: u32| [p.mesh.vertices[i as usize][0], p.mesh.vertices[i as usize][1], p.mesh.vertices[i as usize][2]];
                let n = cross(sub(q(t[1]), q(t[0])), sub(q(t[2]), q(t[0])));
                assert!(dot(n, n) > 0.0, "a triangle has no area");
            }
        }
        let (lo, hi) = bounds(&high);
        assert!(lo[1].abs() < 1e-4, "it stands at {}", lo[1]);
        // The tall bells stand well over the stones; the ivy hangs a
        // little outside them.
        assert!(hi[1] > 0.7 && hi[1] < 1.25, "{} high", hi[1]);
        assert!(hi[0] > LENGTH * 0.5 - 0.03 && hi[0] < LENGTH * 0.5 + 0.3 && lo[0] < -LENGTH * 0.5 + 0.03 && lo[0] > -LENGTH * 0.5 - 0.3, "it runs {} to {}", lo[0], hi[0]);
        assert!(hi[2] > WIDTH * 0.5 - 0.03 && hi[2] < WIDTH * 0.5 + 0.3 && lo[2] < -WIDTH * 0.5 + 0.03 && lo[2] > -WIDTH * 0.5 - 0.3, "it is {} to {} deep", lo[2], hi[2]);
    }

    /// The same seed makes the same bed; another seed makes another.
    #[test]
    fn the_seed_makes_the_bed() {
        let (a, c, other) = (made(&[], 7, 1.0), made(&[], 7, 1.0), made(&[], 8, 1.0));
        assert_eq!(a, c, "not the same twice");
        assert_ne!(a[1].mesh, other[1].mesh, "the stones did not move");
        assert_ne!(a[10].mesh, other[10].mesh, "the leaves did not move");
        // As many bells either way: the planting is the bed's, not the seed's.
        assert_eq!(a[15].mesh.indices.len(), other[15].mesh.indices.len(), "the bells changed with the seed");
    }

    /// The bells glow: their parts are the glow material and hang over
    /// the soil, twelve of them, the tallest well up.
    #[test]
    fn the_bells_glow_over_the_soil() {
        let parts = made(&[], 1, 1.0);
        for i in [15usize, 16, 17] {
            assert!(parts[i].surface.is_some(), "part {i} of the bells is not painted");
        }
        let bells: usize = CLUMPS.iter().map(|c| c.stems.len()).sum();
        assert_eq!(bells, 12);
        // A skirt: three rows of twelve quads; a shoulder: two.
        assert_eq!(parts[15].mesh.indices.len() / 3, bells * 3 * 12 * 2, "the skirts");
        assert_eq!(parts[16].mesh.indices.len() / 3, bells * 2 * 12 * 2, "the shoulders");
        let (lo, hi) = bounds(&parts[15..18]);
        assert!(lo[1] > WALL * 0.62 && hi[1] > 0.6, "the bells hang {} to {} up", lo[1], hi[1]);
    }

    /// The size lays the bed out: the stones follow its length and width,
    /// a longer bed is planted again along its length, no ivy leaves the
    /// rest as it was, the height of the stones is theirs.
    #[test]
    fn the_bed_is_laid_out_as_asked() {
        let long = made(&[("length", 5.2)], 1, 1.0);
        let (lo, hi) = bounds(&long[1..5]);
        assert!((hi[0] - 2.6).abs() < 0.03 && (lo[0] + 2.6).abs() < 0.03, "the stones run {} to {}", lo[0], hi[0]);
        let one = made(&[], 1, 1.0);
        assert_eq!(long[15].mesh.indices.len(), 2 * one[15].mesh.indices.len(), "a bed twice as long has twice the bells");
        let wide = made(&[("width", 3.0)], 1, 1.0);
        let (lo, hi) = bounds(&wide[1..5]);
        assert!((hi[2] - 1.5).abs() < 0.03 && (lo[2] + 1.5).abs() < 0.03, "the stones are {} to {} deep", lo[2], hi[2]);
        let bare = made(&[("ivy", 0.0)], 1, 1.0);
        assert!(count(&bare[8..11]) < count(&one[8..11]), "no ivy, as many leaves");
        assert_eq!(bare[15].mesh, one[15].mesh, "the bells moved with the ivy");
        let high = made(&[("wall", 0.4)], 1, 1.0);
        // Part 4 is the stones' rubbed arrises: up to their tops.
        let (_, hi) = bounds(&high[4..5]);
        assert!(hi[1] > 0.4 && hi[1] < 0.52, "the stones are {} high", hi[1]);
        // A small bed is still a bed.
        let small = made(&[("length", 0.5), ("width", 0.3)], 1, 1.0);
        assert!(small.iter().all(|p| p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite()) && v[1] >= 0.0)), "a small bed is not sound");
    }

    /// The ring: its middle line closes, its stones fill it end to end,
    /// and a point is told inside from outside.
    #[test]
    fn the_ring_closes() {
        let bed = Bed::new(LENGTH, WIDTH, WALL, 3);
        let total = bed.around();
        let ((a, _), (b, _)) = (bed.mid(0.0), bed.mid(total - 1e-4));
        assert!((a[0] - b[0]).abs() < 1e-3 && (a[1] - b[1]).abs() < 1e-3, "the ring does not close: {a:?} and {b:?}");
        for i in 0..200 {
            let (p, o) = bed.mid(i as f32 / 200.0 * total);
            assert!((bed.sdf(p) + bed.t * 0.5).abs() < 1e-3, "the middle line strays at {p:?}");
            assert!((o[0] * o[0] + o[1] * o[1] - 1.0).abs() < 1e-3);
        }
        let (first, last) = (bed.stones[0], bed.stones[bed.stones.len() - 1]);
        assert!((last[1] - first[0] - total).abs() < 1e-3, "the stones do not fill the ring");
        assert!(bed.stones.windows(2).all(|w| (w[0][1] - w[1][0]).abs() < 1e-5), "a gap in the ring");
        assert!(bed.sdf([0.0, 0.0]) < -bed.t && bed.sdf([LENGTH, 0.0]) > 0.0);
        assert!(bed.ground([0.0, 0.0]) > WALL * 0.6 && bed.ground([LENGTH, 0.0]) < 1e-4);
        let p = bed.inside([LENGTH, WIDTH], 0.05);
        assert!(bed.sdf(p) < -bed.t - 0.04, "not pulled inside: {p:?}");
    }
}
