// evani-block mod: feature = "roads-tram-tracks"
//! Tram tracks, Gothic Hand-Drawn (roads-tram-tracks; Evani.commons column
//! 153): two tram tracks set into a city street, as their reference draws
//! them from between the tracks: four grooved rails running away from a
//! walker, straight at first and then sweeping to the right.
//!
//! Built from its blocks (`catalog/procedural/blocks.json`), never drawing
//! their content. The street itself is its linked blocks, laid by the scene
//! or game on this file's line ([`Line`]): the cobblestone road in short
//! straight lengths, each turned a little from the last, the pavements with
//! their kerbs either side, and everything that stands along them. What is
//! the tram tracks' own is what a tramway adds to a street:
//!
//! - **The rails**: grooved street rails (a head that bears the wheel, a
//!   flangeway and a thin guard lip on the track's inner side, about eleven
//!   centimetres across), two metre-gauge tracks swept along a smooth curve
//!   through the street's lengths, a centimetre and a half proud of the
//!   setts and following the road's camber. They wear the steel rail block's folded paint
//!   (`material:car.rail`, [`crate::steel_rail::surface`]) in the block's
//!   own tones: the running band rubbed bright, the shoulders and the guard
//!   darker, the groove ink dark. Pale scratches along the running band and
//!   a scribed joint every fifteen metres are thin real geometry.
//! - **The seal**: the narrow strip the rails are bedded in, either side of
//!   each rail, in the cracked asphalt block's folded paint
//!   (`material:asphalt.cracked`, [`crate::asphalt::surface`], its own drawn
//!   cracks on).
//! - **The covers**: small bolted steel plates between the rails (the
//!   tie-bar and drain boxes of a street track), in the steel's paint.
//! - **Fallen leaves** on the pavements and in the gutters, each a real
//!   five-lobed leaf lying flat, in the leaf litter block's folded paint
//!   (`material:ground.leaf_litter`, [`crate::leaf_litter::surface`]).
//! - **Puddles**: a few level sheets in the gutters, in the puddle block's
//!   folded paint (`material:water.puddle`, [`crate::puddle::surface`]); the
//!   wet layer itself is the engine's condition on the painted parts.
//!
//! A build without one of those blocks draws its parts flat in plain tones.
//!
//! The first length's middle is over the origin: the street runs along z,
//! its near end at +z, the walker between the two tracks (x = 0), y up.
//! `photoreal` 1 gives the plain street the asset was before this column.

use evani_procedural::geo::Mesh;
use evani_procedural::surface::Surface;
use evani_procedural::{Output, ParamSpec as P, Part, Values, noise, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];
/// One sample of the street's smooth line: its point (x, z), its unit vector
/// to the right and the distance run (m).
pub type Sample = (P2, P2, f32);

/// The street: the carriageway's width, one straight length of it (eleven of
/// the kerb block's low blocks), how many lengths, how many of them run
/// straight before the bend, how far each further joint turns to the right
/// (degrees) and how far the crown stands over the gutters (m).
pub const WIDTH: f32 = 5.6;
pub const LENGTH: f32 = 8.43;
pub const LENGTHS: f32 = 20.0;
pub const STRAIGHT: f32 = 3.0;
pub const BEND: f32 = 4.0;
pub const CAMBER: f32 = 0.08;
/// The setts' tops over the ground at the road's edge (the cobblestone road
/// block's own `TOP`), each pavement's width with its kerb and how far the
/// pavement block is raised so its kerb stands over the gutter (m).
pub const TOP: f32 = 0.14;
pub const PAVEMENT: f32 = 3.6;
pub const PAVEMENT_UP: f32 = 0.1;
/// The pavement block's own slab height (m), for what lies on it.
const SLAB_TOP: f32 = 0.1;
/// The track gauge (metre gauge, as the reference draws its narrow street
/// tramway) and the two tracks' distance centre to centre (m).
pub const GAUGE: f32 = 1.0;
pub const CENTRES: f32 = 2.0;
pub const COLOR: V3 = [0.5, 0.5, 0.5];

pub const PARAMS: [P; 13] = [
    P::num("width", WIDTH, 5.0, 16.0).unit("m").describe("Carriageway width between the kerbs (m)"),
    P::num("length", LENGTH, 6.0, 62.0).unit("m").describe("One straight length of the street (m): the road blocks are laid in lengths, each turned a little from the last"),
    P::num("lengths", LENGTHS, 1.0, 24.0).step(1.0).describe("How many lengths the tracks run"),
    P::num("straight", STRAIGHT, 0.0, 24.0).step(1.0).describe("How many lengths run straight before the bend"),
    P::num("bend", BEND, -9.0, 9.0).unit("deg").describe("How far each further joint turns to the right (degrees; negative: to the left)"),
    P::num("camber", CAMBER, 0.0, 0.4).unit("m").describe("How far the road's crown stands over its gutters (m)"),
    P::num("gauge", GAUGE, 0.9, 1.7).unit("m").describe("Track gauge (m)"),
    P::num("centres", CENTRES, 1.8, 4.5).unit("m").describe("The two tracks' distance centre to centre (m)"),
    P::num("wear", 1.0, 0.0, 1.5).describe("How much of the hand's marks is drawn on the rails: bright scratches and scribed joints (1: as scored)"),
    P::num("leaves", 1.0, 0.0, 2.0).describe("How many fallen leaves lie on the pavements and in the gutters (1: as scored)"),
    P::num("puddles", 1.0, 0.0, 2.0).describe("How many puddles lie in the gutters (1: as scored)"),
    P::color("color", COLOR).describe("Steel colour: a tint over the steel rail's tones (the default leaves them as they are)"),
    P::num("photoreal", 0.0, 0.0, 1.0).step(1.0).describe("1: the plain street (its own defaults) instead of the Gothic one"),
];

/// The street's line: straight lengths joined end to end, each joint after
/// the straight ones turning `bend` to the right. The road and pavement
/// blocks are laid one per length ([`Line::length_at`]); what stands along
/// the street is placed by distance and offset ([`Line::at`]); the rails run
/// on the same line with its joints rounded ([`Line::smooth`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// The joints (x, z): the first is the near end, the last the far end.
    pub joints: Vec<P2>,
    /// Each length's heading (radians from -z towards +x).
    pub headings: Vec<f32>,
    /// One length (m).
    pub length: f32,
}

impl Line {
    pub fn new(length: f32, lengths: usize, straight: usize, bend_deg: f32) -> Self {
        let n = lengths.clamp(1, 32);
        let mut joints = vec![[0.0, length * 0.5]];
        let mut headings = Vec::with_capacity(n);
        for i in 0..n {
            let h = (i + 1).saturating_sub(straight.max(1)) as f32 * bend_deg.to_radians();
            let last = joints.last().copied().unwrap_or([0.0, 0.0]);
            joints.push([last[0] + h.sin() * length, last[1] - h.cos() * length]);
            headings.push(h);
        }
        Self { joints, headings, length }
    }

    /// The line at the asset's default values (what a scene lays its blocks on).
    pub fn standard() -> Self {
        Self::new(LENGTH, LENGTHS as usize, STRAIGHT as usize, BEND)
    }

    pub fn total(&self) -> f32 {
        self.length * self.headings.len() as f32
    }

    /// Length `i`: its middle (x, z) and heading (radians from -z towards
    /// +x), where a block made for one straight length is laid.
    pub fn length_at(&self, i: usize) -> Option<(P2, f32)> {
        let (a, b, h) = (self.joints.get(i)?, self.joints.get(i + 1)?, self.headings.get(i)?);
        Some(([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5], *h))
    }

    /// The point `s` metres from the near end and `across` metres to the
    /// right of the line (x, z), and the heading there.
    pub fn at(&self, s: f32, across: f32) -> (P2, f32) {
        let i = ((s / self.length).floor().max(0.0) as usize).min(self.headings.len().saturating_sub(1));
        let (j, h) = (self.joints.get(i).copied().unwrap_or([0.0; 2]), self.headings.get(i).copied().unwrap_or(0.0));
        let t = s - i as f32 * self.length;
        ([j[0] + h.sin() * t + h.cos() * across, j[1] - h.cos() * t + h.sin() * across], h)
    }

    /// The line with its joints rounded (a quadratic curve from each
    /// length's middle to the next, tangent to both), sampled about every
    /// `step` metres in the bends and once a length where it is straight:
    /// each sample's point, its unit vector to the right and the distance
    /// run.
    pub fn smooth(&self, step: f32) -> Vec<Sample> {
        let n = self.headings.len();
        let mid = |i: usize| self.length_at(i).map_or([0.0; 2], |m| m.0);
        let mut pts: Vec<P2> = vec![self.joints.first().copied().unwrap_or([0.0; 2])];
        for i in 0..n {
            pts.push(mid(i));
            if i + 1 < n {
                let (a, c, b) = (mid(i), self.joints.get(i + 1).copied().unwrap_or([0.0; 2]), mid(i + 1));
                let turn = (self.headings.get(i + 1).copied().unwrap_or(0.0) - self.headings.get(i).copied().unwrap_or(0.0)).abs();
                let k = if turn < 1e-4 { 1 } else { (self.length / step.max(0.2)).ceil().max(2.0) as usize };
                for q in 1..k {
                    let t = q as f32 / k as f32;
                    let (u, w, x) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
                    pts.push([a[0] * u + c[0] * w + b[0] * x, a[1] * u + c[1] * w + b[1] * x]);
                }
            }
        }
        pts.push(self.joints.last().copied().unwrap_or([0.0; 2]));
        let mut out = Vec::with_capacity(pts.len());
        let mut run = 0.0;
        for (i, p) in pts.iter().enumerate() {
            let (a, b) = (pts.get(i.saturating_sub(1)).copied().unwrap_or(*p), pts.get(i + 1).copied().unwrap_or(*p));
            if i > 0 {
                run += (p[0] - a[0]).hypot(p[1] - a[1]);
            }
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dz).max(1e-6);
            // Heading (dx, dz): to its right is (-dz, dx).
            out.push((*p, [-dz / l, dx / l], run));
        }
        out
    }
}

/// The height of the setts' tops `across` metres from the crown of a road
/// `half` metres to each kerb: the cobblestone road block's own camber.
pub fn ground(across: f32, half: f32, camber: f32) -> f32 {
    let t = (across / half.max(0.1)).clamp(-1.0, 1.0);
    TOP + camber * (1.0 - t * t)
}

/// The tones the tracks are laid in: the steel's (the bright running band,
/// the head's shoulders, the guard lip, the upright sides, the groove, the
/// pale scratches, ink, the covers and their bolts), the seal's two, the
/// leaves' two and the puddles'.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum T {
    Head = 0,
    Shoulder = 1,
    Guard = 2,
    Side = 3,
    Groove = 4,
    Scratch = 5,
    Ink = 6,
    Plate = 7,
    Bolt = 8,
    Seal = 9,
    SealB = 10,
    Leaf = 11,
    LeafB = 12,
    Puddle = 13,
}

const BINS: usize = 14;
const ALL: [T; BINS] = [T::Head, T::Shoulder, T::Guard, T::Side, T::Groove, T::Scratch, T::Ink, T::Plate, T::Bolt, T::Seal, T::SealB, T::Leaf, T::LeafB, T::Puddle];

/// One tone's triangles, each corner with its uv (m along the rail, across).
#[derive(Default)]
struct Bin {
    mesh: Mesh,
    uv: Vec<P2>,
}

type Bins = [Bin; BINS];

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// A flat four-cornered face, its normal on `towards`' side.
fn quad(bin: &mut Bin, p: [V3; 4], towards: V3, uv: [P2; 4]) {
    let e = |a: V3, b: V3| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let mut n = cross(e(p[1], p[0]), e(p[3], p[0]));
    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if l < 1e-12 {
        return;
    }
    let s = if n[0] * towards[0] + n[1] * towards[1] + n[2] * towards[2] < 0.0 { -1.0 / l } else { 1.0 / l };
    n = [n[0] * s, n[1] * s, n[2] * s];
    let base = bin.mesh.vertices.len() as u32;
    for (q, t) in p.iter().zip(uv) {
        bin.mesh.vertices.push([q[0], q[1], q[2], n[0], n[1], n[2]]);
        bin.uv.push(t);
    }
    bin.mesh.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// A flat fan round `c` through `rim`, facing up.
fn fan(bin: &mut Bin, c: V3, rim: &[V3]) {
    let base = bin.mesh.vertices.len() as u32;
    bin.mesh.vertices.push([c[0], c[1], c[2], 0.0, 1.0, 0.0]);
    bin.uv.push([c[0], c[2]]);
    for q in rim {
        bin.mesh.vertices.push([q[0], q[1], q[2], 0.0, 1.0, 0.0]);
        bin.uv.push([q[0], q[2]]);
    }
    let n = rim.len() as u32;
    for i in 0..n {
        bin.mesh.indices.extend([base, base + 1 + i, base + 1 + (i + 1) % n]);
    }
}

/// How the tracks are laid out.
struct Lay {
    line: Line,
    half: f32,
    camber: f32,
    gauge: f32,
    centres: f32,
    wear: f32,
    leaves: f32,
    puddles: f32,
    seed: u32,
    density: f32,
}

impl Lay {
    fn new(v: &Values, seed: u32) -> Lay {
        let line = Line::new(v.f("length").clamp(6.0, 62.0), v.f("lengths").round().clamp(1.0, 24.0) as usize, v.f("straight").round().clamp(0.0, 24.0) as usize, v.f("bend").clamp(-9.0, 9.0));
        Lay {
            line,
            half: v.f("width").clamp(5.0, 16.0) * 0.5,
            camber: v.f("camber").clamp(0.0, 0.4),
            gauge: v.f("gauge").clamp(0.9, 1.7),
            centres: v.f("centres").clamp(1.8, 4.5),
            wear: v.f("wear").clamp(0.0, 1.5),
            leaves: v.f("leaves").clamp(0.0, 2.0),
            puddles: v.f("puddles").clamp(0.0, 2.0),
            seed,
            density: v.density().clamp(0.25, 1.0),
        }
    }

    fn y(&self, across: f32) -> f32 {
        ground(across, self.half, self.camber)
    }

    /// The four rails: each one's offset from the street's line and which
    /// way its groove lies (towards its own track's middle).
    fn rails(&self) -> [(f32, f32); 4] {
        let (c, g) = (self.centres * 0.5, self.gauge * 0.5);
        [(-c - g, 1.0), (-c + g, -1.0), (c - g, 1.0), (c + g, -1.0)]
    }
}

/// A rail's section: (across from the rail's middle towards its groove,
/// height over the setts), and the tone of the face from each point to the
/// next.
const SECTION: [(f32, f32, T); 14] = [
    (-0.078, -0.03, T::SealB),
    (-0.078, 0.004, T::Seal),
    (-0.038, 0.005, T::Shoulder),
    (-0.036, 0.0145, T::Shoulder),
    (-0.027, 0.016, T::Head),
    (0.018, 0.016, T::Shoulder),
    (0.028, 0.0145, T::Groove),
    (0.03, 0.002, T::Groove),
    (0.062, 0.002, T::Groove),
    (0.066, 0.011, T::Guard),
    (0.082, 0.011, T::Side),
    (0.084, 0.004, T::Seal),
    (0.122, 0.004, T::SealB),
    (0.122, -0.03, T::SealB),
];
/// The running band's height over the setts and its two edges (m). The
/// flangeway's floor stays just over the setts' tops (the road block is laid
/// whole under the rails), so the groove is drawn in ink, not cut deep.
const BAND: f32 = 0.016;
const BAND_FROM: f32 = -0.025;
const BAND_TO: f32 = 0.016;

/// A point of the rail at `offset` from the line, `u` across its section
/// (towards `side`) and `h` over the setts, at smooth sample `k`.
fn on_rail(lay: &Lay, k: &Sample, offset: f32, side: f32, u: f32, h: f32) -> V3 {
    let a = offset + side * u;
    [k.0[0] + k.1[0] * a, lay.y(a) + h, k.0[1] + k.1[1] * a]
}

/// The sample pair and share for the point `s` metres along the smooth line.
fn span(samples: &[Sample], s: f32) -> Option<(Sample, Sample, f32)> {
    let b = samples.partition_point(|k| k.2 <= s).clamp(1, samples.len().saturating_sub(1));
    let (p, q) = (samples.get(b - 1)?, samples.get(b)?);
    Some((*p, *q, ((s - p.2) / (q.2 - p.2).max(1e-6)).clamp(0.0, 1.0)))
}

/// The smooth line's sample at `s` (its point and right vector blended).
fn sample(samples: &[Sample], s: f32) -> Option<Sample> {
    let (p, q, t) = span(samples, s)?;
    let mix = |a: P2, b: P2| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    Some((mix(p.0, q.0), mix(p.1, q.1), s))
}

fn rails(bins: &mut Bins, lay: &Lay, samples: &[Sample]) {
    let up = [0.0, 1.0, 0.0];
    for (offset, side) in lay.rails() {
        for w in samples.windows(2) {
            let (Some(a), Some(b)) = (w.first(), w.get(1)) else { continue };
            for f in SECTION.windows(2) {
                let (Some(p), Some(q)) = (f.first(), f.get(1)) else { continue };
                let out = [a.1[0] * side * (q.0 - 0.02).signum(), 0.3, a.1[1] * side * (q.0 - 0.02).signum()];
                let towards = if (p.1 - q.1).abs() < 0.004 { up } else if p.2 == T::Groove { [-out[0], 0.6, -out[2]] } else { out };
                let face = [on_rail(lay, a, offset, side, p.0, p.1), on_rail(lay, a, offset, side, q.0, q.1), on_rail(lay, b, offset, side, q.0, q.1), on_rail(lay, b, offset, side, p.0, p.1)];
                quad(&mut bins[p.2 as usize], face, towards, [[a.2, p.0], [a.2, q.0], [b.2, q.0], [b.2, p.0]]);
            }
        }
    }
}

/// The hand's marks on the rails: pale scratches along the running band,
/// thickest in front of the walker, and a scribed joint across each rail
/// every fifteen metres.
fn marks(bins: &mut Bins, lay: &Lay, samples: &[Sample]) {
    let total = samples.last().map_or(0.0, |k| k.2);
    let up = [0.0, 1.0, 0.0];
    let n = (900.0 * lay.wear * lay.density) as u32;
    for (r, (offset, side)) in lay.rails().into_iter().enumerate() {
        let salt = lay.seed ^ (r as u32 + 1).wrapping_mul(0x5bd1_e995);
        for i in 0..n / 4 {
            let s0 = 1.0 + sh::rnd(salt, i, 1).powf(1.8) * (total.min(60.0) - 2.0);
            let len = sh::range(salt, i, 2, 0.12, 0.9);
            let (u, wide) = (sh::range(salt, i, 3, BAND_FROM + 0.003, BAND_TO - 0.003), sh::range(salt, i, 4, 0.0012, 0.004));
            let (Some(a), Some(b)) = (sample(samples, s0), sample(samples, (s0 + len).min(total))) else { continue };
            let h = BAND + 0.001;
            let face = [on_rail(lay, &a, offset, side, u - wide, h), on_rail(lay, &a, offset, side, u + wide, h), on_rail(lay, &b, offset, side, u + wide * 0.3, h), on_rail(lay, &b, offset, side, u - wide * 0.3, h)];
            quad(&mut bins[T::Scratch as usize], face, up, [[a.2, u - wide], [a.2, u + wide], [b.2, u + wide], [b.2, u - wide]]);
        }
        if lay.wear > 0.0 {
            let mut s = 6.0 + sh::range(salt, 0, 9, 0.0, 9.0);
            while s < total - 1.0 {
                if let (Some(a), Some(b)) = (sample(samples, s), sample(samples, s + 0.007)) {
                    let h = BAND + 0.0012;
                    let face = [on_rail(lay, &a, offset, side, -0.036, h), on_rail(lay, &a, offset, side, 0.028, h), on_rail(lay, &b, offset, side, 0.028, h), on_rail(lay, &b, offset, side, -0.036, h)];
                    quad(&mut bins[T::Ink as usize], face, up, [[0.0; 2]; 4]);
                }
                s += 15.0;
            }
        }
    }
}

/// The covers: bolted steel plates set flush between a track's rails.
fn covers(bins: &mut Bins, lay: &Lay, samples: &[Sample]) {
    let total = samples.last().map_or(0.0, |k| k.2);
    let up = [0.0, 1.0, 0.0];
    for (t, centre) in [-lay.centres * 0.5, lay.centres * 0.5].into_iter().enumerate() {
        let salt = lay.seed ^ (t as u32 + 7).wrapping_mul(0x9e37_79b9);
        let mut s = 3.4 + sh::range(salt, 0, 1, 0.0, 4.0);
        let mut i = 0u32;
        while s < total - 2.0 {
            i += 1;
            let across = centre + [-1.0, 0.0, 1.0][(noise::hash(salt ^ i) % 3) as usize] * (lay.gauge * 0.5 - 0.3);
            let (hl, hw) = (sh::range(salt, i, 2, 0.14, 0.2), sh::range(salt, i, 3, 0.09, 0.13));
            if let Some(k) = sample(samples, s) {
                // The plate's frame: along the track, across it.
                let (r, f) = (k.1, [k.1[1], -k.1[0]]);
                let at = |du: f32, dv: f32, h: f32| -> V3 {
                    let a = across + dv;
                    [k.0[0] + r[0] * a + f[0] * du, lay.y(a) + h, k.0[1] + r[1] * a + f[1] * du]
                };
                let rim = 0.014;
                let top = [at(-hl, -hw, 0.008), at(hl, -hw, 0.008), at(hl, hw, 0.008), at(-hl, hw, 0.008)];
                quad(&mut bins[T::Plate as usize], top, up, [[0.0, 0.0], [2.0 * hl, 0.0], [2.0 * hl, 2.0 * hw], [0.0, 2.0 * hw]]);
                let low = [at(-hl - rim, -hw - rim, -0.004), at(hl + rim, -hw - rim, -0.004), at(hl + rim, hw + rim, -0.004), at(-hl - rim, hw + rim, -0.004)];
                for e in 0..4 {
                    let (a, b) = (e, (e + 1) % 4);
                    quad(&mut bins[T::Shoulder as usize], [top[a], top[b], low[b], low[a]], up, [[0.0; 2]; 4]);
                }
                for (bu, bv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let (cu, cv, d) = (bu * (hl - 0.03), bv * (hw - 0.026), 0.011);
                    quad(&mut bins[T::Bolt as usize], [at(cu - d, cv - d, 0.012), at(cu + d, cv - d, 0.012), at(cu + d, cv + d, 0.012), at(cu - d, cv + d, 0.012)], up, [[0.0; 2]; 4]);
                    quad(&mut bins[T::Ink as usize], [at(cu - d - 0.003, cv - d - 0.003, 0.0086), at(cu + d + 0.003, cv - d - 0.003, 0.0086), at(cu + d + 0.003, cv + d + 0.003, 0.0086), at(cu - d - 0.003, cv + d + 0.003, 0.0086)], up, [[0.0; 2]; 4]);
                }
            }
            s += sh::range(salt, i, 5, 7.0, 12.0);
        }
    }
}

/// The fallen leaves: five-lobed leaves lying flat on the pavements and in
/// the gutters, most of them near the walker.
fn leaves(bins: &mut Bins, lay: &Lay) {
    let total = lay.line.total();
    let n = (340.0 * lay.leaves * lay.density) as u32;
    let salt = lay.seed ^ 0x1eaf_0153;
    let walk = PAVEMENT_UP + SLAB_TOP + 0.006;
    for i in 0..n {
        let s = 1.5 + sh::rnd(salt, i, 1).powf(2.0) * (total.min(64.0) - 3.0);
        let zone = sh::rnd(salt, i, 2);
        let side = if sh::rnd(salt, i, 3) < 0.65 { -1.0 } else { 1.0 };
        // On the pavement, or in the gutter by the kerb.
        let (across, y) = if zone < 0.68 {
            (side * (lay.half + sh::range(salt, i, 4, 0.4, PAVEMENT - 0.3)), walk)
        } else {
            let a = side * (lay.half - sh::range(salt, i, 4, 0.06, 1.1));
            (a, lay.y(a) + 0.007)
        };
        let (c, _) = lay.line.at(s, across);
        let (size, turn) = (sh::range(salt, i, 5, 0.07, 0.13), sh::range(salt, i, 6, 0.0, sh::TAU));
        let tilt = [sh::range(salt, i, 7, -0.05, 0.05), sh::range(salt, i, 8, -0.05, 0.05)];
        let rim: Vec<V3> = (0..10)
            .map(|j| {
                let a = turn + j as f32 / 10.0 * sh::TAU;
                let r = size * if j % 2 == 1 { 0.36 } else { [1.0, 0.82, 0.62, 0.62, 0.82][(j / 2) as usize] };
                let (dx, dz) = (a.cos() * r, a.sin() * r);
                [c[0] + dx, y + (dx * tilt[0] + dz * tilt[1]).max(-0.004), c[1] + dz]
            })
            .collect();
        let tone = if sh::rnd(salt, i, 9) < 0.7 { T::Leaf } else { T::LeafB };
        fan(&mut bins[tone as usize], [c[0], y + 0.001, c[1]], &rim);
    }
}

/// The puddles: level sheets with a wandering outline in the gutters.
fn puddles(bins: &mut Bins, lay: &Lay) {
    let total = lay.line.total();
    let n = (6.0 * lay.puddles).round() as u32;
    let salt = lay.seed ^ 0x0add_1e53;
    for i in 0..n {
        let s = (4.0 + i as f32 * 10.5 + sh::range(salt, i, 1, 0.0, 5.0)).min(total - 3.0);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let across = side * (lay.half - sh::range(salt, i, 2, 0.35, 0.6));
        let (c, h) = lay.line.at(s, across);
        let (long, wide) = (sh::range(salt, i, 3, 0.5, 1.1), sh::range(salt, i, 4, 0.16, 0.28));
        let y = lay.y(across) + 0.004;
        let rim: Vec<V3> = (0..16)
            .map(|j| {
                let a = j as f32 / 16.0 * sh::TAU;
                let k = 0.78 + 0.3 * sh::rnd(salt ^ (i + 1).wrapping_mul(0x9e37), j, 5);
                // Along the street (the heading) and across it.
                let (du, dv) = (a.cos() * long * k, a.sin() * wide * k);
                [c[0] + h.sin() * du + h.cos() * dv, y, c[1] - h.cos() * du + h.sin() * dv]
            })
            .collect();
        fan(&mut bins[T::Puddle as usize], [c[0], y, c[1]], &rim);
    }
}

#[cfg(any(feature="material-steel-rail",feature="material-asphalt-cracked",feature="material-leaf-litter-autumn"))]
fn lin3(c: [u8; 3], gain: f32) -> V3 {
    std::array::from_fn(|i| (evani_procedural::surface::srgb_to_linear(c[i]) * gain).clamp(0.0, 1.0))
}

/// The steel rail block's folded paint in one of the rails' tones; `None`
/// for a tone that is not steel, and in a build without the block.
#[cfg(feature = "material-steel-rail")]
fn steel(t: T, tint: V3, seed: u32) -> Option<Surface> {
    use crate::steel_rail::{self as sr, Tone as S};
    // The block's folded paint: what `linked::surface` gives a composition.
    let folded = sr::surface(sr::SEED);
    let look = sr::Look::DEFAULT;
    let (tone, gain, rough, grain) = match t {
        T::Head => (S::Edge, 0.62, 0.36, 0.5),
        T::Shoulder => (S::Top, 1.0, look.rough, look.grain),
        T::Guard => (S::Edge, 0.5, 0.4, 0.5),
        T::Side => (S::Side, 1.0, look.rough, look.grain),
        T::Groove => (S::Ink, 1.5, 1.0, 0.0),
        T::Scratch => (S::Scratch, 1.2, 0.3, 0.0),
        T::Ink => (S::Ink, 1.0, 1.0, 0.0),
        T::Plate => (S::Panel, 0.8, look.rough, look.grain),
        T::Bolt => (S::Rib, 1.0, look.rough, 0.0),
        _ => return None,
    };
    let c = lin3(sr::PALETTE[tone as usize], gain);
    let c: V3 = std::array::from_fn(|i| (c[i] * tint[i]).clamp(0.0, 1.0));
    let dark = matches!(t, T::Ink | T::Groove);
    let mut s = folded.extras(if grain > 0.0 { 1 } else { 0 }).set_colour(0, c).number(0, rough).number(4, grain).number(5, if dark { 0.0 } else { look.polish }).seed(seed ^ (t as u32 + 1).wrapping_mul(0x9e37));
    s.roughness = rough;
    if dark {
        s.metallic = 0.0;
    }
    Some(s)
}

#[cfg(not(feature = "material-steel-rail"))]
fn steel(_t: T, _tint: V3, _seed: u32) -> Option<Surface> {
    None
}

/// The cracked asphalt block's folded paint for the seal beside the rails.
#[cfg(feature = "material-asphalt-cracked")]
fn seal(t: T, seed: u32) -> Option<Surface> {
    use crate::asphalt::{self as asp, Tone as A};
    let tone = match t {
        T::Seal => A::Top,
        T::SealB => A::Side,
        _ => return None,
    };
    Some(asp::surface(asp::SEED).set_colour(0, lin3(asp::PALETTE[tone as usize], 1.0)).seed(seed ^ (t as u32 + 1).wrapping_mul(0x9e37)))
}

#[cfg(not(feature = "material-asphalt-cracked"))]
fn seal(_t: T, _seed: u32) -> Option<Surface> {
    None
}

/// The leaf litter block's folded paint as one flat leaf: its own drawn
/// leaves and veins off, the leaves being real.
#[cfg(feature = "material-leaf-litter-autumn")]
fn leaf(t: T, seed: u32) -> Option<Surface> {
    use crate::leaf_litter::{self as ll, Tone as L};
    let tone = match t {
        T::Leaf => L::Pale,
        T::LeafB => L::LeafC,
        _ => return None,
    };
    let c = lin3(ll::PALETTE[tone as usize], 1.0);
    let mut s = ll::surface(ll::SEED).extras(0).set_colour(0, c).set_colour(1, c).set_colour(2, lin3(ll::UNDER, 1.0)).number(0, 0.0).number(1, 1.0).number(2, 0.0).number(3, 0.0).number(4, 0.0).number(6, 0.0).number(7, 1.0).number(8, 0.0).number(9, 0.0).seed(seed ^ (t as u32 + 1).wrapping_mul(0x9e37));
    s.roughness = 0.72;
    Some(s)
}

#[cfg(not(feature = "material-leaf-litter-autumn"))]
fn leaf(_t: T, _seed: u32) -> Option<Surface> {
    None
}

/// The puddle block's folded paint, as it is.
#[cfg(feature = "material-puddle")]
fn water(t: T, seed: u32) -> Option<Surface> {
    (t == T::Puddle).then(|| crate::puddle::surface(crate::puddle::SEED).seed(seed ^ 0x9e37))
}

#[cfg(not(feature = "material-puddle"))]
fn water(_t: T, _seed: u32) -> Option<Surface> {
    None
}

/// The plain street the asset was before column 153: a swept street with a
/// flat rail and a dark groove each side.
fn plain() -> Output {
    use evani_procedural::{build as b, geo};
    let path = b::s_path(12.0, 2.0, 0.0, 40);
    let strip = |x0: f32, w: f32, y0: f32, y1: f32| b::sweep(&path, &[[x0, y0], [x0 + w, y0], [x0 + w, y1], [x0, y1]], true);
    let street = strip(-2.5, 5.0, 0.0, 0.1);
    let (mut rails, mut grooves) = (Mesh::default(), Mesh::default());
    for c in [-0.72f32, 0.72] {
        geo::merge(&mut rails, &strip(c - 0.04, 0.05, 0.05, 0.106));
        geo::merge(&mut grooves, &strip(c + 0.01, 0.03, 0.05, 0.104));
    }
    Output::Parts(vec![Part::new(street, [0.3, 0.29, 0.28]), Part::new(rails, [0.42, 0.41, 0.4]).material("metal"), Part::new(grooves, [0.03, 0.03, 0.03])])
}

fn laid(lay: &Lay) -> Bins {
    let mut bins: Bins = Default::default();
    let samples = lay.line.smooth(1.0 / lay.density);
    rails(&mut bins, lay, &samples);
    marks(&mut bins, lay, &samples);
    covers(&mut bins, lay, &samples);
    leaves(&mut bins, lay);
    puddles(&mut bins, lay);
    bins
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain();
    }
    let lay = Lay::new(v, seed);
    let colour = v.color("color");
    let tint: V3 = std::array::from_fn(|i| (colour[i] / COLOR[i]).clamp(0.0, 2.0));
    // Bare, each part draws flat in a plain tone of its own.
    let flat = |k: usize| -> V3 {
        let shade = [0.5, 0.2, 0.26, 0.1, 0.012, 0.6, 0.006, 0.16, 0.3, 0.04, 0.02, 0.4, 0.2, 0.03][k];
        [shade, shade * 1.02, shade * 1.1]
    };
    let parts = laid(&lay)
        .into_iter()
        .zip(ALL)
        .filter(|(b, _)| !b.mesh.indices.is_empty())
        .map(|(b, t)| {
            let mut mesh = b.mesh;
            sh::fix_winding(&mut mesh);
            match steel(t, tint, seed).or_else(|| seal(t, seed)).or_else(|| leaf(t, seed)).or_else(|| water(t, seed)) {
                Some(s) if (t as usize) <= T::Bolt as usize => Part::surfaced_uv(mesh, s, b.uv),
                Some(s) => Part::surfaced(mesh, s),
                None => Part::new(mesh, flat(t as usize)).material(if (t as usize) <= T::Bolt as usize { "metal" } else { "stone" }),
            }
        })
        .collect();
    Output::Parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made(set: &[(&str, f32)], seed: u32, density: f32) -> Vec<Part> {
        let reg = crate::registry();
        let Some(a) = reg.get("roads-tram-tracks") else { panic!("the asset is not in this build") };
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

    fn count(parts: &[Part]) -> usize {
        parts.iter().map(|p| p.mesh.indices.len() / 3).sum()
    }

    /// The tracks stay inside Evani.commons' budget (100,000 triangles at
    /// High), Low draws no more, every part is sound and the rails lie on
    /// the setts: a centimetre and a half proud of the road's camber.
    #[test]
    fn the_tracks_stay_in_budget_and_on_the_setts() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("roads-tram-tracks: {th} triangles at High, {tl} at Low, {} parts", high.len());
        assert!(th > 8_000 && th < 97_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "a vertex is not finite");
        }
        let top = high.first().map_or(0.0, |p| p.mesh.vertices.iter().map(|v| v[1]).fold(f32::MIN, f32::max));
        assert!(top > TOP + BAND && top < TOP + CAMBER + BAND + 0.002, "the running band's top {top}");
    }

    /// The line runs straight for its first lengths and then turns right,
    /// each length joined to the next, and the smooth line passes through
    /// every length's middle.
    #[test]
    fn the_line_runs_straight_then_sweeps_right() {
        let l = Line::standard();
        assert_eq!(l.joints.len(), l.headings.len() + 1);
        assert_eq!(l.length_at(0), Some(([0.0, 0.0], 0.0)));
        let (far, heading) = l.at(l.total(), 0.0);
        assert!(far[0] > 20.0 && far[1] < -100.0 && heading > 0.5, "{far:?} {heading}");
        let s = l.smooth(1.0);
        for i in 0..l.headings.len() {
            let Some((m, _)) = l.length_at(i) else { panic!("a length") };
            assert!(s.iter().any(|k| (k.0[0] - m[0]).hypot(k.0[1] - m[1]) < 1e-3), "length {i}'s middle");
        }
        assert!(s.windows(2).all(|w| w[1].2 > w[0].2), "the distance run rises");
    }

    /// The seed moves the marks, covers, leaves and puddles; `photoreal` 1
    /// is the plain street.
    #[test]
    fn seed_and_photoreal_shape_the_tracks() {
        let (a, b) = (made(&[], 1, 1.0), made(&[], 2, 1.0));
        assert!(a.iter().zip(&b).any(|(p, q)| p.mesh.vertices != q.mesh.vertices));
        let plain = made(&[("photoreal", 1.0)], 1, 1.0);
        assert_eq!(plain.len(), 3);
        assert!(plain.iter().all(|p| p.surface.is_none()));
    }

    /// Composed with every block compiled in, the tracks link all of them
    /// and leave nothing out, in their own art style and in the style a
    /// round's triangles are counted in when none is named.
    #[cfg(all(feature = "compose", feature = "material-steel-rail", feature = "material-asphalt-cracked", feature = "material-leaf-litter-autumn", feature = "material-puddle"))]
    #[test]
    fn the_tracks_link_their_blocks() {
        use evani_procedural::compose::Options;
        for style in ["WK16", evani_procedural::style::REALISM] {
            let r = crate::registry();
            let mut reg = evani_core::params::ParamRegistry::default();
            assert!(r.register_params(&mut reg).is_ok());
            let Some(g) = r.generate(&reg, "roads-tram-tracks", style) else { panic!("compiled in") };
            let a = crate::linked::assemble(&r, &reg, "roads-tram-tracks", g.output, style, &Options { max_instances: 0, ..Options::default() });
            println!("{style}: parts {:?}, surfaces {:?}, missing {:?}", a.parts, a.surfaces, a.missing);
            for b in ["material:car.rail", "material:asphalt.cracked", "material:ground.leaf_litter", "material:water.puddle"] {
                assert!(!a.missing.iter().any(|m| m.starts_with(b)), "{b} is left out in {style}: {:?}", a.missing);
            }
            assert!(a.surfaces.contains(&"material:car.rail") && a.surfaces.contains(&"material:asphalt.cracked"));
        }
    }
}
