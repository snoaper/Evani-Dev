//! Moss patches, Gothic Hand-Drawn (vegetation-moss-patches in art style
//! `WK16`; Evani.commons column 210): a raised patch of dark earth as its
//! reference draws one. A low, lumpy plateau of soil with a broken rim of
//! dark slate slabs and loose stones round it holds a dozen moss cushions,
//! round humps of a dark, close fern-like moss frosted pale on their tops
//! with trailing fronds round their feet; out of the gaps grow arching
//! clumps of dark strap grass, crooked stems that hang small glowing bell
//! flowers, fiddleheads curled into beaded spirals, spikes of pale oat
//! seeds, leafy stems of pale lobed leaves, sprigs of small pale berries and
//! tufts of grass.
//!
//! The style is in the shapes and the tones, as the other Gothic blocks
//! draw it (the flower beds, column 172, whose stone, leaf, bell, grass and
//! wash helpers this module copies so it stands alone): a few near tones of
//! one cold grey, the hand's marks as real, thin geometry (hatching, cracks
//! and lichen on the slabs, veins on the leaves, pale lights on the strap
//! leaves), every moss frond its own small leaf so the engine's ink outline
//! finds its edges, and the bells and berries a pale ice-blue glow.
//!
//! The Cinematic Realism moss (crate::moss, column 111) stays the asset's
//! default and every other style's fallback; [`Styled`] answers this one
//! for `WK16` only. The shared params keep their meaning at this scale:
//! `spread` scales the patch (its default, the photoreal half width, draws
//! the reference's patch, about 3.7 m by 2.6 m), `patches` is how many moss
//! cushions there are (12 as drawn), `plants` how much grows between them
//! (0: the earth, its stones and the moss alone). `color` is the photoreal
//! moss's green and is not used here.
//!
//! Written fresh for Evani.Dev. The cushions are many small fronds laid
//! over a lumpy dome, clumped by a slow noise (the way a moss ball's strands
//! are clumped by a flow field); each frond is a compound leaf, leaflets in
//! pairs along a bent midrib, smaller to its tip (the classic L-system
//! compound leaf, drawn directly); the fiddlehead is a stem rolled into a
//! shrinking spiral. +x runs to the right of the reference view, +z towards
//! its camera.

use evani_procedural::geo::{self, Mesh, MeshBuilder, normalize};
use evani_procedural::surface::{self, Surface, presets};
use evani_procedural::{AssetInfo, FnAsset, Output, ParamSpec, Part, ProcAsset, Values, noise, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The Gothic Hand-Drawn art style.
pub const GOTHIC: &str = "WK16";
/// The styles the moss patches build natively.
pub const STYLES: &[&str] = &[evani_procedural::REALISM, GOTHIC];

/// The moss patches in every style they build: Cinematic Realism is the
/// photoreal moss (crate::moss), Gothic Hand-Drawn is [`make`].
pub struct Styled(pub FnAsset);

impl ProcAsset for Styled {
    fn info(&self) -> &AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[ParamSpec] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        STYLES
    }

    fn generate(&self, values: &Values, seed: u64, style: &str) -> Output {
        if style == GOTHIC {
            FnAsset { info: self.0.info, params: self.0.params, make }.generate(values, seed, style)
        } else {
            self.0.generate(values, seed, style)
        }
    }
}

/// The patch's half size across the view and in depth (m) at the default
/// `spread`, and the plateau's height (m).
const HALF: P2 = [1.86, 1.3];
const RISE: f32 = 0.13;
/// The tones (linear): the bells' and berries' light, the pale leaves'
/// silver, the moss, the stone and the soil.
const LIGHT: V3 = [0.42, 0.7, 0.98];
const LEAF: V3 = [0.3, 0.32, 0.37];
const MOSS: V3 = [0.2, 0.21, 0.225];
const STONE: V3 = [0.058, 0.06, 0.066];
const SOIL: V3 = [0.016, 0.016, 0.02];
/// The ink of joints, veins, hatching and cracks, the dark stems and the
/// pale stems.
const INK: V3 = [0.008, 0.009, 0.014];
const STEM: V3 = [0.03, 0.034, 0.044];
const STEEL: V3 = [0.15, 0.17, 0.21];
/// The stone's four tones over its colour (shaded faces, bodies, tops, the
/// rubbed arrises), the lichen over it, the leaves' three over theirs, the
/// moss's three over its own (the cushions' dark body, mid fronds, frosted
/// tips), the pale lights and the buds.
const STONES: [f32; 4] = [0.42, 0.8, 1.25, 2.0];
const LICHEN: f32 = 1.7;
const LEAVES: [f32; 3] = [0.13, 0.4, 1.0];
const MOSSES: [f32; 3] = [0.13, 0.55, 1.45];
const RIM: f32 = 1.7;
const BUD: f32 = 1.45;
/// How far a stroke or a patch stands off its face (m).
const LIFT: f32 = 0.0018;
const UP: V3 = [0.0, 1.0, 0.0];
/// The golden angle (radians).
const GOLDEN: f32 = 2.399_963;

/// The meshes the patch is laid into, by tone.
#[derive(Default)]
struct Kit {
    /// Dark ink: veins, hatching, cracks, the slabs' joints.
    ink: MeshBuilder,
    /// The stone in its four tones: shaded faces, bodies, tops, arrises.
    stone: [MeshBuilder; 4],
    /// Pale lichen on the slabs.
    lichen: MeshBuilder,
    /// The soil and the clods on it.
    soil: MeshBuilder,
    clod: MeshBuilder,
    /// The moss: the cushions' dark body, mid fronds, frosted fronds.
    moss: [MeshBuilder; 3],
    /// The leaves: dark, mid, pale silver.
    leaf: [MeshBuilder; 3],
    /// Pale lights: midribs, lit edges, bright blades, scratches.
    rim: MeshBuilder,
    /// Dark stems, stalks and calyxes; the pale stems of the bells and the
    /// fiddleheads.
    stem: MeshBuilder,
    steel: MeshBuilder,
    /// The pale buds of the seed spikes and the fiddleheads' beads.
    bud: MeshBuilder,
    /// The bells: their pale skirts, their deeper shoulders, their white
    /// insides; the berries.
    glass: MeshBuilder,
    deep: MeshBuilder,
    heart: MeshBuilder,
    berry: MeshBuilder,
    /// The mesh density.
    d: f32,
}

/// How many meshes the patch is laid into.
const PARTS: usize = 22;

impl Kit {
    fn parts(self) -> [MeshBuilder; PARTS] {
        let [s0, s1, s2, s3] = self.stone;
        let [m0, m1, m2] = self.moss;
        let [l0, l1, l2] = self.leaf;
        [self.ink, s0, s1, s2, s3, self.lichen, self.soil, self.clod, m0, m1, m2, l0, l1, l2, self.rim, self.stem, self.steel, self.bud, self.glass, self.deep, self.heart, self.berry]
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

/// The patch's plan: a ragged, rounded diamond of raised earth.
struct Patch {
    /// Half its size across and in depth (m), the plateau's height (m) and
    /// the scale (1: the reference's patch).
    half: P2,
    rise: f32,
    k: f32,
    seed: u32,
}

impl Patch {
    fn new(k: f32, seed: u32) -> Self {
        Self { half: [HALF[0] * k, HALF[1] * k], rise: RISE * k, k, seed }
    }

    /// How far the outline reaches from the middle (m) at angle `a` (from
    /// +x towards +z): between a diamond and an oval, its edge wavering.
    fn reach(&self, a: f32) -> f32 {
        let (c, s) = (a.cos(), a.sin());
        let e = 1.45;
        let r = ((c.abs() / self.half[0]).powf(e) + (s.abs() / self.half[1]).powf(e)).powf(-1.0 / e);
        let wob = noise::fbm3([c * 1.7 + 3.0, 0.5, s * 1.7], self.seed ^ 0x0a, 3);
        r * (1.0 + 0.08 * wob)
    }

    /// How far out `p` is: 0 in the middle, 1 on the outline.
    fn out(&self, p: P2) -> f32 {
        (p[0] * p[0] + p[1] * p[1]).sqrt() / self.reach(p[1].atan2(p[0])).max(1e-4)
    }

    /// The point of the outline at angle `a`.
    fn edge(&self, a: f32) -> P2 {
        let r = self.reach(a);
        [a.cos() * r, a.sin() * r]
    }

    /// The earth's height at `p`: the plateau, rounded off over its outer
    /// fifth, lumpy; nothing outside the outline.
    fn ground(&self, p: P2) -> f32 {
        let f = self.out(p);
        if f >= 1.0 {
            return 0.0;
        }
        let t = ((1.0 - f) / 0.2).clamp(0.0, 1.0);
        let lump = noise::fbm3([p[0] * 1.8 / self.k, 0.0, p[1] * 1.8 / self.k], self.seed ^ 0x0b, 3);
        self.rise * t * t * (3.0 - 2.0 * t) * (1.0 + 0.35 * lump)
    }

    fn on(&self, p: P2) -> V3 {
        [p[0], self.ground(p), p[1]]
    }

    /// A layout point (across and in depth, as shares of the half size),
    /// pulled `margin` (m) inside the outline.
    fn spot(&self, at: P2, margin: f32) -> P2 {
        let p = [at[0] * self.half[0], at[1] * self.half[1]];
        let lim = (self.reach(p[1].atan2(p[0])) - margin).max(0.0);
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        if r > lim && r > 1e-6 { [p[0] * lim / r, p[1] * lim / r] } else { p }
    }
}

/// The rim: dark slabs round the outline, each its own block straddling the
/// edge, some with a lower broken step in front of it; loose stones on the
/// floor round the patch.
fn rim(k: &mut Kit, patch: &Patch) {
    let seed = patch.seed ^ 0x57;
    let n = 720usize;
    let pts: Vec<P2> = (0..=n).map(|i| patch.edge(i as f32 / n as f32 * sh::TAU)).collect();
    let mut acc = vec![0.0f32];
    for w in pts.windows(2) {
        let (dx, dz) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
        acc.push(acc[acc.len() - 1] + (dx * dx + dz * dz).sqrt());
    }
    let total = acc[acc.len() - 1];
    // The point at arc length `s` and the way out of the patch there.
    let at = |s: f32| -> (P2, P2) {
        let s = s.rem_euclid(total);
        let i = acc.partition_point(|&a| a <= s).clamp(1, n) - 1;
        let span = (acc[i + 1] - acc[i]).max(1e-6);
        let t = (s - acc[i]) / span;
        let (a, b) = (pts[i], pts[i + 1]);
        let tan = normalize([b[0] - a[0], 0.0, b[1] - a[1]]);
        ([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], [tan[2], -tan[0]])
    };
    let sk = patch.k;
    let gap = 0.014 * sk;
    let mut s = rn(seed, 0, 1, 0.0, 0.3) * sk;
    let end = s + total;
    let mut i = 0u32;
    while i < 400 {
        let len = (rn(seed, i, 2, 0.16, 0.48) * sk).min(end - s - gap);
        if len < 0.08 * sk {
            break;
        }
        let ((p0, n0), (p1, n1)) = (at(s + gap * 0.5), at(s + len - gap * 0.5));
        let (inn, out) = (rn(seed, i, 3, 0.12, 0.22) * sk, rn(seed, i, 4, 0.0, 0.1) * sk);
        let mut foot = [[p0[0] - n0[0] * inn, p0[1] - n0[1] * inn], [p0[0] + n0[0] * out, p0[1] + n0[1] * out], [p1[0] + n1[0] * out, p1[1] + n1[1] * out], [p1[0] - n1[0] * inn, p1[1] - n1[1] * inn]];
        // Broken, not cut: every corner shaken a little.
        for (c, f) in foot.iter_mut().enumerate() {
            let c = c as u32;
            f[0] += rn(seed, i * 8 + c, 12, -0.045, 0.045) * sk;
            f[1] += rn(seed, i * 8 + c, 13, -0.045, 0.045) * sk;
        }
        let h = rn(seed, i, 5, 0.07, 0.19) * sk;
        // Now and then a slab is missing and the earth runs out over the gap.
        if rn(seed, i, 14, 0.0, 1.0) > 0.1 {
            stone(k, foot, h, seed, i * 2);
        }
        // A lower broken step in front of it.
        if rn(seed, i, 6, 0.0, 1.0) > 0.5 {
            let (a, b) = (rn(seed, i, 7, 0.0, 0.4), rn(seed, i, 8, 0.6, 1.0));
            let ((q0, m0), (q1, m1)) = (at(s + len * a), at(s + len * b));
            let (o0, o1) = (out + 0.005 * sk, out + rn(seed, i, 9, 0.08, 0.15) * sk);
            let foot = [[q0[0] + m0[0] * o0, q0[1] + m0[1] * o0], [q0[0] + m0[0] * o1, q0[1] + m0[1] * o1], [q1[0] + m1[0] * o1, q1[1] + m1[1] * o1], [q1[0] + m1[0] * o0, q1[1] + m1[1] * o0]];
            stone(k, foot, h * rn(seed, i, 10, 0.35, 0.6), seed, i * 2 + 1);
        }
        s += len + gap * rn(seed, i, 11, 1.0, 3.0);
        i += 1;
    }
    // Loose stones on the floor, more of them near the patch.
    for i in 0..steps(46, k.d) {
        let a = rn(seed, i, 20, 0.0, sh::TAU);
        let far = rn(seed, i, 21, 0.0, 1.0);
        let r = patch.reach(a) + (0.04 + 0.55 * far * far) * sk;
        let size = rn(seed, i, 22, 0.018, 0.07) * (1.0 - 0.5 * far) * sk;
        pebble(k, [a.cos() * r, 0.0, a.sin() * r], size, seed ^ i.wrapping_mul(0x2c1b_3c6d));
    }
}

/// A loose stone at `at`, `r` across its half: a flattened, faceted lump,
/// its facets toned by the way they face, a pale lichen fleck on some tops.
fn pebble(k: &mut Kit, at: V3, r: f32, seed: u32) {
    let mut m = sh::icosphere(1);
    let yaw = rn(seed, 0, 1, 0.0, sh::TAU);
    let (c, s) = (yaw.cos(), yaw.sin());
    for v in &mut m.vertices {
        let p = [v[0], v[1], v[2]];
        let k2 = r * (0.85 + 0.3 * noise::fbm3(mul(p, 1.4), seed, 2));
        let (x, z) = (p[0] * 1.25 * k2, p[2] * k2);
        *v = [at[0] + x * c - z * s, (at[1] + p[1] * 0.55 * k2 + 0.25 * r).max(0.0), at[2] + x * s + z * c, 0.0, 1.0, 0.0];
    }
    for t in m.indices.as_chunks::<3>().0 {
        let p = |i: u32| m.vertices.get(i as usize).map_or(at, |v| [v[0], v[1], v[2]]);
        let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
        let n = cross(sub(b, a), sub(c, a));
        if dot(n, n) < 1e-18 {
            continue;
        }
        let mut n = normalize(n);
        if dot(n, sub(mean(&[a, b, c]), at)) < 0.0 {
            n = mul(n, -1.0);
        }
        let to = if n[1] > 0.75 && noise::value3(mul(mean(&[a, b, c]), 30.0), seed) > 0.72 {
            &mut k.lichen
        } else if n[1] < 0.05 {
            &mut k.stone[0]
        } else if n[1] < 0.55 {
            &mut k.stone[1]
        } else {
            &mut k.stone[2]
        };
        face(to, &[a, b, c], add(at, [0.0, 0.25 * r, 0.0]));
    }
}

/// The earth: a lumpy plateau inside the outline, falling to the floor at
/// its edge, with clods and a few pale crumbs.
fn soil(k: &mut Kit, patch: &Patch) {
    let (hx, hz) = (patch.half[0] * 1.14, patch.half[1] * 1.14);
    let (nx, nz) = (steps(64, k.d), steps(44, k.d));
    let base = k.soil.mesh.vertices.len() as u32;
    for j in 0..=nz {
        for i in 0..=nx {
            let mut p = [-hx + 2.0 * hx * i as f32 / nx as f32, -hz + 2.0 * hz * j as f32 / nz as f32];
            let f = patch.out(p);
            if f > 1.0 {
                p = [p[0] / f, p[1] / f];
            }
            let e = 0.02 * patch.k;
            let n = normalize([patch.ground([p[0] - e, p[1]]) - patch.ground([p[0] + e, p[1]]), 2.0 * e, patch.ground([p[0], p[1] - e]) - patch.ground([p[0], p[1] + e])]);
            k.soil.vertex(patch.on(p), n);
        }
    }
    for j in 0..nz {
        for i in 0..nx {
            let a = base + j * (nx + 1) + i;
            tri(&mut k.soil, a, a + 1, a + nx + 2);
            tri(&mut k.soil, a, a + nx + 2, a + nx + 1);
        }
    }
    for i in 0..steps(150, k.d) {
        let p = [rn(patch.seed, i, 50, -hx, hx), rn(patch.seed, i, 51, -hz, hz)];
        if patch.out(p) > 0.9 {
            continue;
        }
        let s = rn(patch.seed, i, 52, 0.012, 0.03) * patch.k;
        let at = patch.on(p);
        let mut m = sh::blob([s, s * 0.6, s * rn(patch.seed, i, 53, 0.7, 1.2)], [at[0], at[1] + s * 0.15, at[2]], 0.5, patch.seed.wrapping_add(i), 0);
        sh::flat_shade(&mut m);
        let crumb = rn(patch.seed, i, 54, 0.0, 1.0) < 0.18;
        geo::merge(if crumb { &mut k.stone[2].mesh } else { &mut k.clod.mesh }, &m);
    }
}

/// A compound frond into tone `tone` of the moss: from `base` along `dir`,
/// its face towards `nrm`, `len` long, `pairs` pairs of leaflets smaller to
/// its tip, drawn as one toothed outline; it bows back by `droop` of its length.
/// A long one (over 15 cm at the reference's scale) gets a dark midrib.
#[allow(clippy::too_many_arguments)]
fn frond(k: &mut Kit, tone: usize, base: V3, dir: V3, nrm: V3, len: f32, pairs: u32, droop: f32) {
    let d = normalize(dir);
    let n = square_to(d, nrm);
    let side = cross(n, d);
    let at = |t: f32| add(base, add(mul(d, len * t), mul(n, -droop * len * t * t)));
    // One toothed outline: up the left side notch, tooth, notch, tooth to
    // the tip, down the right side the same, so the leaflets join along the
    // midrib as one frond.
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for i in 1..=pairs {
        let t = i as f32 / (pairs as f32 + 1.0);
        let c = at(t);
        let w = len * 0.3 * (1.0 - 0.5 * t);
        for (sgn, out) in [(1.0f32, &mut left), (-1.0, &mut right)] {
            let s = mul(side, sgn);
            out.push(add(c, add(mul(d, -len * 0.07), mul(s, w * 0.22))));
            out.push(add(c, add(mul(s, w), mul(d, w * 0.45))));
        }
    }
    let mut pts = vec![base];
    pts.extend(left);
    pts.push(at(1.0));
    pts.extend(right.into_iter().rev());
    face(&mut k.moss[tone.min(2)], &pts, sub(base, n));
    if len > 0.15 {
        let pts: Vec<V3> = [0.0f32, 0.45, 0.9].iter().map(|&t| add(at(t), mul(n, LIFT))).collect();
        let half: Vec<V3> = [1.0f32, 0.7, 0.3].iter().map(|&q| mul(side, len * 0.012 * q)).collect();
        ribbon(&mut k.ink, &pts, &half, &[n, n, n], false);
    }
}

/// A moss cushion: where it sits (m), its half width and height (m).
struct Cushion {
    at: P2,
    r: f32,
    h: f32,
}

/// The cushions as the reference draws them (across and in depth as shares
/// of the patch's half size, half width and height (m)): two big humps in
/// front, a big one at the back and one to its right, smaller ones between
/// and round the edge. Past these, more small ones by seed.
const CUSHIONS: [[f32; 4]; 16] = [
    [0.13, -0.58, 0.44, 0.44],
    [0.42, -0.3, 0.38, 0.36],
    [-0.2, 0.08, 0.44, 0.34],
    [-0.47, -0.1, 0.36, 0.32],
    [-0.14, -0.45, 0.26, 0.24],
    [-0.7, -0.06, 0.22, 0.18],
    [0.24, 0.02, 0.2, 0.15],
    [-0.8, 0.24, 0.15, 0.12],
    [0.7, -0.04, 0.18, 0.14],
    [-0.02, 0.66, 0.18, 0.12],
    [0.5, 0.46, 0.16, 0.11],
    [-0.42, 0.62, 0.14, 0.1],
    [0.62, -0.56, 0.16, 0.13],
    [-0.44, -0.56, 0.18, 0.15],
    [0.04, -0.86, 0.2, 0.15],
    [0.84, 0.22, 0.12, 0.09],
];

fn cushions(patch: &Patch, count: u32) -> Vec<Cushion> {
    (0..count)
        .map(|i| {
            let c = CUSHIONS.get(i as usize).copied().unwrap_or([rn(patch.seed, i, 140, -0.8, 0.8), rn(patch.seed, i, 141, -0.7, 0.6), rn(patch.seed, i, 142, 0.1, 0.2), rn(patch.seed, i, 143, 0.08, 0.15)]);
            let (r, h) = (c[2] * patch.k, c[3] * patch.k);
            Cushion { at: patch.spot([c[0], c[1]], r * 0.75), r, h }
        })
        .collect()
}

/// One cushion: a lumpy dome of the moss's dark body, clad in small fronds
/// laid down its slope and swirled by a slow noise, frosted pale where it
/// faces up, with a fringe of longer fronds trailing over the earth round
/// its foot.
fn cushion(k: &mut Kit, patch: &Patch, c: &Cushion, ids: [u32; 2]) {
    let [seed, id] = ids;
    let (rows, cols) = (steps(10, k.d), steps(28, k.d));
    let (f1, f2) = (rn(seed, id, 150, 0.0, sh::TAU), rn(seed, id, 151, 0.0, sh::TAU));
    let top = patch.ground(c.at) + c.h;
    let lumps = seed ^ id.wrapping_mul(0x9e37_79b9);
    let sk = patch.k;
    // The dome's point at height share `s` (0 its foot, 1 its top) and
    // angle `a`.
    let shape = |s: f32, a: f32| -> V3 {
        let lobe = 1.0 + 0.12 * (2.0 * a + f1).sin() + 0.07 * (3.0 * a + f2).sin();
        let q = s.clamp(0.0, 1.0) * sh::PI * 0.5;
        let hor = c.r * lobe * q.cos().max(0.0).powf(0.7);
        let foot = patch.ground([c.at[0] + a.cos() * c.r * lobe, c.at[1] + a.sin() * c.r * lobe]) - 0.03 * sk;
        let p = [c.at[0] + a.cos() * hor, foot + (top - foot) * q.sin().powf(0.85), c.at[1] + a.sin() * hor];
        let bump = noise::fbm3(mul(p, 5.0 / sk), lumps, 2);
        let out = normalize([a.cos() * q.cos(), q.sin() * 1.2 + 0.1, a.sin() * q.cos()]);
        add(p, mul(out, bump * 0.07 * c.r))
    };
    let grid: Vec<Vec<V3>> = (0..=rows).map(|i| (0..=cols).map(|j| shape(i as f32 / rows as f32, j as f32 / cols as f32 * sh::TAU)).collect()).collect();
    let skin = Skin::new(&grid, true);
    let middle = [c.at[0], top - c.h * 0.8, c.at[1]];
    let probe = skin.cols * (rows as usize / 2);
    let way = if dot(skin.nrm[probe], sub(skin.pts[probe], middle)) >= 0.0 { 1.0 } else { -1.0 };
    skin.lay(&mut k.moss[0], 0, rows as usize, way);
    // The fronds over it.
    let area = sh::PI * c.r * (c.r + c.h);
    let n = ((area * 610.0 * k.d) as u32).clamp(8, 1800);
    for i in 0..n {
        let q = id * 4096 + i;
        // Evenly up the dome: its flattened top, which the eye sees most, as
        // thick as its sides.
        let s = rn(seed, q, 152, 0.0, 0.97);
        let a = rn(seed, q, 153, 0.0, sh::TAU);
        let p = shape(s, a);
        let ds = sub(shape(s + 0.03, a), shape(s - 0.03, a));
        let da = sub(shape(s, a + 0.03), shape(s, a - 0.03));
        let cr = cross(ds, da);
        if dot(cr, cr) < 1e-14 || dot(ds, ds) < 1e-12 {
            continue;
        }
        let mut nn = normalize(cr);
        if dot(nn, sub(p, middle)) < 0.0 {
            nn = mul(nn, -1.0);
        }
        let down = square_to(nn, mul(ds, -1.0));
        let side = cross(nn, down);
        let flow = 1.7 * noise::fbm3(mul(p, 3.5 / sk), seed ^ 0x77, 2) + rn(seed, q, 154, -0.4, 0.4);
        let dir = normalize(add(add(mul(down, flow.cos()), mul(side, flow.sin())), mul(nn, rn(seed, q, 155, 0.2, 0.75))));
        let len = rn(seed, q, 156, 0.06, 0.1) * sk.sqrt();
        let clump = noise::value3(mul(p, 6.0 / sk), seed ^ 0x78);
        let score = 0.75 * nn[1] + 0.8 * (clump - 0.5) + rn(seed, q, 157, -0.2, 0.2);
        let tone = if score > 0.6 {
            2
        } else if score > -0.5 {
            1
        } else {
            0
        };
        frond(k, tone, add(p, mul(nn, LIFT * 3.0)), dir, nn, len, 3, 0.2);
    }
    // The fringe round its foot.
    let m = ((sh::TAU * c.r / 0.09 * k.d) as u32).clamp(6, 70);
    for i in 0..m {
        let q = id * 4096 + 2048 + i;
        let a = (i as f32 + rn(seed, q, 160, -0.3, 0.3)) / m as f32 * sh::TAU;
        let out = [a.cos(), 0.0, a.sin()];
        let dir = normalize(add(out, mul(UP, rn(seed, q, 161, -0.1, 0.35))));
        let len = rn(seed, q, 162, 0.09, 0.18) * sk.sqrt();
        let tone = 1 + usize::from(rn(seed, q, 163, 0.0, 1.0) > 0.7);
        frond(k, tone, shape(0.1, a), dir, UP, len, 4, 0.5);
    }
}

/// Fronds over the open earth between the cushions.
fn ground_cover(k: &mut Kit, patch: &Patch, cushions: &[Cushion]) {
    let n = ((240.0 * k.d * patch.k * patch.k) as u32).clamp(8, 1500);
    for i in 0..n {
        let p = [rn(patch.seed, i, 170, -1.0, 1.0) * patch.half[0], rn(patch.seed, i, 171, -1.0, 1.0) * patch.half[1]];
        if patch.out(p) > 0.9 || cushions.iter().any(|c| (p[0] - c.at[0]).hypot(p[1] - c.at[1]) < c.r * 0.85) {
            continue;
        }
        let yaw = rn(patch.seed, i, 172, 0.0, sh::TAU);
        let dir = add(dir(yaw), mul(UP, rn(patch.seed, i, 173, 0.1, 0.5)));
        let len = rn(patch.seed, i, 174, 0.1, 0.18) * patch.k.sqrt();
        let r = rn(patch.seed, i, 175, 0.0, 1.0);
        let tone = if r < 0.3 {
            0
        } else if r < 0.8 {
            1
        } else {
            2
        };
        frond(k, tone, add(patch.on(p), mul(UP, 0.004)), dir, UP, len, 4, 0.35);
    }
}

/// Dark strap grass: `blades` narrow blades from `base`, arching out, about
/// `len` long, a pale light along one edge of each.
fn grass(k: &mut Kit, base: V3, blades: u32, len: f32, ids: [u32; 2]) {
    let [seed, id] = ids;
    for j in 0..blades {
        let q = id * 64 + j;
        let yaw = rn(seed, q, 180, 0.0, sh::TAU);
        let l = len * rn(seed, q, 181, 0.55, 1.1);
        let tone = usize::from(rn(seed, q, 182, 0.0, 1.0) > 0.7);
        let bend = [rn(seed, q, 183, 72.0, 88.0), rn(seed, q, 184, 50.0, 130.0), rn(seed, q, 185, 0.25, 0.45)];
        let edge = if rn(seed, q, 186, 0.0, 1.0) > 0.5 { 1.0 } else { -1.0 };
        strap(k, tone, add(base, mul(dir(yaw), 0.015)), yaw, [l, l * rn(seed, q, 187, 0.06, 0.09)], bend, edge);
    }
}

/// A fiddlehead from `base`, `h` high: a dark stem leaning towards heading
/// `yaw`, rolled over at its top into a shrinking spiral, pale beads along
/// the outside of the curl.
fn fiddle(k: &mut Kit, base: V3, h: f32, yaw: f32, ids: [u32; 2]) {
    let [seed, id] = ids;
    let out = dir(yaw);
    let (n1, n2) = (steps(8, k.d), steps(28, k.d));
    let lean = rn(seed, id, 190, 0.05, 0.18);
    let straight = h * 0.62;
    let mut pts: Vec<V3> = (0..=n1)
        .map(|i| {
            let t = i as f32 / n1 as f32;
            add(base, add(mul(UP, straight * t), mul(out, lean * straight * t * t)))
        })
        .collect();
    let mut p = pts[pts.len() - 1];
    let r0 = h * 0.19;
    let turns = rn(seed, id, 191, 1.4, 1.8) * sh::TAU;
    let mut ang = 2.0 * lean;
    let mut beads = Vec::new();
    for i in 1..=n2 {
        let t = i as f32 / n2 as f32;
        let r = r0 * (1.0 - 0.8 * t);
        ang += turns / n2 as f32;
        p = add(p, mul(add(mul(UP, ang.cos()), mul(out, ang.sin())), r * turns / n2 as f32));
        pts.push(p);
        if i % 2 == 0 {
            beads.push((p, add(mul(UP, ang.sin()), mul(out, -ang.cos())), 1.0 - 0.6 * t));
        }
    }
    let thick = (h / 0.4).clamp(0.6, 1.3);
    geo::merge(&mut k.stem.mesh, &sh::tube(&pts, |t| (0.009 - 0.005 * t) * thick, steps(6, k.d).max(4)));
    for (c, o, s) in beads {
        let r = 0.007 * thick * s;
        gem(&mut k.bud, add(c, mul(o, 0.009 * thick * s + r * 0.6)), o, r * 2.2, r, 5);
    }
}

/// A sprig of small pale berries from `base`, `h` high: a thin dark stem
/// branching into three, two or three berries at every tip, a small leaf at
/// its foot.
fn sprig(k: &mut Kit, base: V3, h: f32, ids: [u32; 2]) {
    let [seed, id] = ids;
    let lean = dir(rn(seed, id, 200, 0.0, sh::TAU));
    let fork = add(base, add(mul(UP, h * 0.55), mul(lean, h * 0.08)));
    geo::merge(&mut k.stem.mesh, &sh::tube(&[base, fork], |_| 0.0035, 4));
    for b in 0..3u32 {
        let q = id * 8 + b;
        let o = dir(b as f32 * 2.1 + rn(seed, q, 201, -0.4, 0.4));
        let tip = add(fork, add(mul(UP, h * rn(seed, q, 202, 0.3, 0.5)), mul(o, h * rn(seed, q, 203, 0.15, 0.3))));
        geo::merge(&mut k.stem.mesh, &sh::tube(&[fork, tip], |t| 0.003 - 0.0012 * t, 4));
        for e in 0..2 + u32::from(rn(seed, q, 204, 0.0, 1.0) > 0.5) {
            let w = dir(rn(seed, q * 4 + e, 205, 0.0, sh::TAU));
            let c = add(tip, add(mul(w, 0.011), mul(UP, rn(seed, q * 4 + e, 206, -0.006, 0.008))));
            let r = rn(seed, q * 4 + e, 207, 0.007, 0.011) * (h / 0.16).clamp(0.7, 1.3);
            gem(&mut k.berry, c, UP, r * 1.9, r, 6);
        }
    }
    let yaw = rn(seed, id, 208, 0.0, sh::TAU);
    lobed(k, 1, add(base, [0.0, 0.01, 0.0]), [add(dir(yaw), mul(UP, -0.1)), UP], h * 0.45, [seed, id * 8 + 7]);
}

/// A clump of bells: where (across and in depth), its strap leaves (how
/// many, how long (m)) and its stems (height (m), the heading its hook
/// bends towards (degrees: 0 to the right of the reference view, 90
/// towards its camera), the bell's length (m)).
struct Clump {
    at: P2,
    leaves: [f32; 2],
    stems: &'static [[f32; 3]],
}

/// The bells: three high over the tall grass at the back, one on a crook at
/// the front left, one in the middle, two at the right.
const CLUMPS: [Clump; 4] = [
    Clump { at: [0.2, -0.76], leaves: [0.0, 0.0], stems: &[[0.98, 15.0, 0.09], [0.88, 345.0, 0.085], [0.8, 50.0, 0.08]] },
    Clump { at: [-0.6, 0.5], leaves: [3.0, 0.16], stems: &[[0.44, 10.0, 0.085]] },
    Clump { at: [0.1, -0.1], leaves: [2.0, 0.16], stems: &[[0.42, 170.0, 0.08]] },
    Clump { at: [0.72, -0.28], leaves: [3.0, 0.16], stems: &[[0.36, 15.0, 0.08], [0.3, 70.0, 0.07]] },
];
/// The strap grass (place, blades, length (m)), the fiddleheads (place,
/// height (m), heading (degrees)), the seed heads (place, height (m)), the leafy stems of pale lobed leaves (place, height (m), heading,
/// leaf size), the berry sprigs (place, height (m)) and the grass tufts
/// (place, blades, height (m)).
const GRASS: [[f32; 4]; 7] = [[-0.62, -0.45, 14.0, 0.75], [0.12, -0.8, 16.0, 0.95], [0.6, -0.7, 9.0, 0.5], [0.24, -0.12, 8.0, 0.55], [-0.63, 0.56, 6.0, 0.3], [0.57, -0.5, 6.0, 0.35], [-0.3, -0.76, 7.0, 0.45]];
const FIDDLES: [[f32; 4]; 4] = [[-0.34, -0.5, 0.42, 200.0], [-0.27, -0.42, 0.32, 160.0], [0.52, -0.8, 0.4, 330.0], [0.58, -0.86, 0.48, 20.0]];
const OATS: [[f32; 3]; 4] = [[-0.52, -0.56, 0.95], [-0.45, -0.62, 0.7], [0.64, -0.72, 0.6], [0.68, -0.6, 0.45]];
const LEAFY: [[f32; 5]; 11] = [
    [-0.08, -0.7, 0.3, 30.0, 1.2],
    [0.12, 0.55, 0.24, 100.0, 1.9],
    [0.61, -0.15, 0.3, 300.0, 1.6],
    [-0.48, 0.5, 0.2, 140.0, 1.5],
    [-0.68, 0.72, 0.12, 60.0, 1.1],
    [0.46, -0.25, 0.22, 200.0, 1.2],
    [0.22, 0.1, 0.18, 30.0, 1.2],
    [0.82, 0.05, 0.14, 0.0, 1.1],
    [0.66, 0.3, 0.16, 250.0, 1.5],
    [-0.28, 0.8, 0.14, 80.0, 1.3],
    [-0.82, -0.3, 0.2, 180.0, 1.2],
];
const SPRIGS: [[f32; 3]; 6] = [[-0.25, 0.3, 0.16], [-0.06, -0.55, 0.2], [0.42, 0.15, 0.15], [-0.37, 0.28, 0.12], [0.88, -0.25, 0.14], [0.28, 0.72, 0.12]];
const TUFTS: [[f32; 4]; 8] = [[-0.75, 0.35, 10.0, 0.18], [0.74, 0.12, 10.0, 0.2], [0.35, 0.76, 8.0, 0.14], [-0.15, 0.8, 8.0, 0.12], [0.85, -0.35, 10.0, 0.22], [-0.85, -0.05, 9.0, 0.2], [0.0, -0.2, 8.0, 0.2], [0.55, 0.4, 7.0, 0.12]];

/// Everything that grows between the cushions, laid out as the reference;
/// `plants` (0..1) is how much of it (each piece is kept by its own seeded
/// draw, so 1 keeps all).
fn growth(k: &mut Kit, patch: &Patch, plants: f32) {
    let seed = patch.seed;
    let g = patch.k;
    let keep = |set: u32, i: usize| plants >= 1.0 || rn(seed, set * 64 + i as u32, 120, 0.0, 1.0) < plants;
    let at = |p: P2, margin: f32| patch.on(patch.spot(p, margin * g));
    for (i, c) in GRASS.iter().enumerate().filter(|(i, _)| keep(1, *i)) {
        grass(k, at([c[0], c[1]], 0.08), c[2] as u32, c[3] * g, [seed ^ 0x11, i as u32]);
    }
    for (i, c) in CLUMPS.iter().enumerate().filter(|(i, _)| keep(2, *i)) {
        bells(k, at(c.at, 0.08), c.stems, c.leaves, g, [seed ^ 0x12, i as u32]);
    }
    for (i, c) in LEAFY.iter().enumerate().filter(|(i, _)| keep(3, *i)) {
        leafy(k, at([c[0], c[1]], 0.05), c[2] * g, c[3].to_radians(), c[4] * g, [seed ^ 0x13, i as u32]);
    }
    for (i, c) in OATS.iter().enumerate().filter(|(i, _)| keep(4, *i)) {
        let yaw = rn(seed, i as u32, 130, 0.0, sh::TAU);
        spike(k, at([c[0], c[1]], 0.05), c[2] * g, yaw, false, [seed ^ 0x14, i as u32]);
    }
    for (i, c) in TUFTS.iter().enumerate().filter(|(i, _)| keep(5, *i)) {
        tuft(k, at([c[0], c[1]], 0.05), c[2] as u32, c[3] * g, [seed ^ 0x15, i as u32]);
    }
    for (i, c) in FIDDLES.iter().enumerate().filter(|(i, _)| keep(6, *i)) {
        fiddle(k, at([c[0], c[1]], 0.06), c[2] * g, c[3].to_radians(), [seed ^ 0x16, i as u32]);
    }
    for (i, c) in SPRIGS.iter().enumerate().filter(|(i, _)| keep(7, *i)) {
        sprig(k, at([c[0], c[1]], 0.05), c[2] * g, [seed ^ 0x17, i as u32]);
    }
}

/// The Gothic moss patch from the shared params (see the module's notes).
pub fn make(v: &Values, seed: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let scale = (v.f("spread") / crate::moss::SPREAD).clamp(0.15, 13.0);
    let count = v.f("patches").round().clamp(1.0, 40.0) as u32;
    let plants = v.f("plants").clamp(0.0, 1.0);
    let patch = Patch::new(scale, seed);
    let mut k = Kit { d, ..Kit::default() };
    rim(&mut k, &patch);
    soil(&mut k, &patch);
    let all = cushions(&patch, count);
    for (i, c) in all.iter().enumerate() {
        cushion(&mut k, &patch, c, [seed ^ 0x21, i as u32]);
    }
    ground_cover(&mut k, &patch, &all);
    if plants > 0.0 {
        growth(&mut k, &patch, plants);
    }
    let [ink, s0, s1, s2, s3, lichen, soil, clod, m0, m1, m2, l0, l1, l2, rim, stem, steel, bud, glass, deep, heart, berry] = k.parts().map(done);
    let glow = |rgb: V3, power: f32, sd: u32| presets::GLOW_BULB_WHITE.variant(0).extras(0).set_colour(0, rgb).number(0, power / 8.0).seed(seed ^ sd);
    let pale = [0.5 + LIGHT[0] * 0.5, 0.5 + LIGHT[1] * 0.5, 0.5 + LIGHT[2] * 0.5];
    let mut parts = vec![
        Part::new(ink, INK).material("stone"),
        Part::surfaced(s0, wash(tint(STONE, STONES[0]), 0.6, seed ^ 0x1)),
        Part::surfaced(s1, wash(tint(STONE, STONES[1]), 0.6, seed ^ 0x2)),
        Part::surfaced(s2, wash(tint(STONE, STONES[2]), 0.6, seed ^ 0x3)),
        Part::surfaced(s3, wash(tint(STONE, STONES[3]), 0.6, seed ^ 0x4)),
        Part::surfaced(lichen, wash(tint(STONE, LICHEN), 0.9, seed ^ 0x5)),
        Part::surfaced(soil, wash(SOIL, 1.0, seed ^ 0x6)),
        Part::surfaced(clod, wash(tint(SOIL, 2.2), 1.0, seed ^ 0x7)),
        Part::surfaced(m0, wash(tint(MOSS, MOSSES[0]), 0.5, seed ^ 0x8)),
        Part::surfaced(m1, wash(tint(MOSS, MOSSES[1]), 0.4, seed ^ 0x9)),
        Part::surfaced(m2, wash(tint(MOSS, MOSSES[2]), 0.3, seed ^ 0xa)),
        Part::surfaced(l0, wash(tint(LEAF, LEAVES[0]), 0.3, seed ^ 0xb)),
        Part::surfaced(l1, wash(tint(LEAF, LEAVES[1]), 0.3, seed ^ 0xc)),
        Part::surfaced(l2, wash(tint(LEAF, LEAVES[2]), 0.3, seed ^ 0xd)),
        Part::new(rim, tint(LEAF, RIM)).material("stone"),
        Part::surfaced(stem, wash(STEM, 0.3, seed ^ 0xe)),
        Part::surfaced(steel, wash(STEEL, 0.3, seed ^ 0xf)),
        Part::new(bud, tint(LEAF, BUD)).material("stone"),
        // The skirts pale, half way from the light's colour to white.
        Part::surfaced(glass, glow(pale, 2.0, 0x10)),
        Part::surfaced(deep, glow(LIGHT, 1.0, 0x11)),
        Part::surfaced(heart, glow([0.92, 0.97, 1.0], 3.0, 0x12)),
        Part::surfaced(berry, glow(pale, 1.1, 0x13)),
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

    fn made(set: &[(&str, f32)], seed: u32, density: f32, style: &str) -> Vec<Part> {
        let reg = crate::registry();
        let Some(a) = reg.get("vegetation-moss-patches") else { panic!("the asset is not in this build") };
        let specs = evani_procedural::Registry::specs(a);
        let mut v = Values::defaults(&specs).with_density(density);
        for (name, x) in set {
            v.set(name, evani_procedural::Value::F32(*x));
        }
        match a.generate(&v, u64::from(seed), style) {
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

    /// The Gothic patch stays inside Evani.commons' budget (100,000
    /// triangles at High) with room to spare, Low draws less, it stands on
    /// the ground, every part is sound and painted as it should be.
    #[test]
    fn the_gothic_patch_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0, GOTHIC);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"), GOTHIC);
        let (th, tl) = (count(&high), count(&low));
        println!("vegetation-moss-patches@WK16: {th} triangles at High, {tl} at Low");
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 30_000 && th < 95_000, "{th} triangles at High");
        assert!(tl < th, "Low {tl} not under High {th}");
        assert_eq!(high.len(), PARTS, "a part is empty");
        assert_eq!(high.iter().filter(|p| p.surface.is_some()).count(), 19, "the painted parts");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= 0.0), "under the ground");
            assert!(p.mesh.vertices.iter().all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-2), "a normal is not a unit");
            for t in p.mesh.indices.as_chunks::<3>().0 {
                let q = |i: u32| [p.mesh.vertices[i as usize][0], p.mesh.vertices[i as usize][1], p.mesh.vertices[i as usize][2]];
                let n = cross(sub(q(t[1]), q(t[0])), sub(q(t[2]), q(t[0])));
                assert!(dot(n, n) > 0.0, "a triangle has no area");
            }
        }
        let (lo, hi) = bounds(&high);
        assert!(lo[1].abs() < 1e-4, "it stands at {}", lo[1]);
        // The bells over the tall grass stand about a metre up; the patch
        // with its loose stones is about four metres across.
        assert!(hi[1] > 0.8 && hi[1] < 1.4, "{} high", hi[1]);
        assert!(hi[0] - lo[0] > 3.4 && hi[0] - lo[0] < 5.6, "{} across", hi[0] - lo[0]);
        assert!(hi[2] - lo[2] > 2.3 && hi[2] - lo[2] < 4.2, "{} deep", hi[2] - lo[2]);
    }

    /// Every other style still gets the photoreal moss, unchanged.
    #[test]
    fn realism_keeps_the_photoreal_moss() {
        let reg = crate::registry();
        let Some(a) = reg.get("vegetation-moss-patches") else { panic!("the asset is not in this build") };
        assert_eq!(a.styles(), STYLES);
        let specs = evani_procedural::Registry::specs(a);
        let v = Values::defaults(&specs);
        let direct = crate::moss::make(&v, 1);
        let real = a.generate(&v, 1, evani_procedural::REALISM);
        let other = a.generate(&v, 1, "WK08");
        let (Output::Parts(d), Output::Parts(r), Output::Parts(o)) = (direct, real, other) else { panic!("parts expected") };
        assert_eq!(count(&d), count(&r), "Realism is not the photoreal moss");
        assert_eq!(r, o, "another style is not the photoreal moss");
        let g = made(&[], 1, 1.0, GOTHIC);
        assert_ne!(count(&g), count(&r), "Gothic is the photoreal moss");
    }

    /// The same seed makes the same patch; another seed another; the
    /// cushions' count, the plants and the spread do what they say.
    #[test]
    fn the_params_lay_the_patch_out() {
        let (a, c, other) = (made(&[], 7, 1.0, GOTHIC), made(&[], 7, 1.0, GOTHIC), made(&[], 8, 1.0, GOTHIC));
        assert_eq!(a, c, "not the same twice");
        assert_ne!(a[1].mesh, other[1].mesh, "the slabs did not move");
        let few = made(&[("patches", 4.0)], 7, 1.0, GOTHIC);
        assert!(count(&few[8..9]) < count(&a[8..9]), "fewer cushions, as much moss");
        let bare = made(&[("plants", 0.0)], 7, 1.0, GOTHIC);
        assert!(count(&bare) < count(&a), "no plants, as many triangles");
        assert!(bare.len() <= PARTS - 8, "with no plants only the earth, the stones and the moss are left: {} parts", bare.len());
        let big = made(&[("spread", crate::moss::SPREAD * 2.0)], 7, 1.0, GOTHIC);
        let ((lo, hi), (blo, bhi)) = (bounds(&a), bounds(&big));
        assert!((bhi[0] - blo[0]) > 1.8 * (hi[0] - lo[0]), "twice the spread is not twice as wide");
        let small = made(&[("spread", 0.1), ("patches", 40.0)], 7, 0.25, GOTHIC);
        assert!(small.iter().all(|p| p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite()) && v[1] >= 0.0)), "a small patch is not sound");
    }

    /// The outline closes and the plateau falls to the floor at its edge.
    #[test]
    fn the_plateau_meets_the_floor() {
        let p = Patch::new(1.0, 3);
        let (a, b) = (p.edge(0.0), p.edge(sh::TAU));
        assert!((a[0] - b[0]).abs() < 1e-4 && (a[1] - b[1]).abs() < 1e-4, "the outline does not close");
        for i in 0..64 {
            let e = p.edge(i as f32 / 64.0 * sh::TAU);
            assert!(p.ground(e) < 1e-3, "the edge stands {} up", p.ground(e));
            assert!((p.out(e) - 1.0).abs() < 1e-3);
        }
        assert!(p.ground([0.0, 0.0]) > RISE * 0.5);
        let s = p.spot([1.0, 1.0], 0.1);
        assert!(p.out(s) < 1.0, "not pulled inside");
    }
}
