//! Concrete roads, Gothic Hand-Drawn (roads-concrete-roads; Evani.commons
//! column 150): a jointed concrete road as its reference draws one, seen by
//! a player standing on it. The road runs straight from its near end and
//! then swings to the right.
//!
//! Built from its blocks (`catalog/procedural/blocks.json`), never drawing
//! their content. What is the road's own:
//!
//! - **The slabs**: two lanes of cast slabs (a sawn joint across every
//!   `slab` metres and one down the middle), each its own pour in one of
//!   three near tones over a dark joint bed, so every joint is a real,
//!   narrow groove. Their tops wear the smooth concrete block's folded paint
//!   (`material:concrete.smooth`, [`crate::concrete_gothic::surface`]): a
//!   matt wash with a fine grain. Over it, as a dry brush leaves them: pale
//!   dried areas and darker damp ones, each a cloud of small ragged flecks
//!   that thins to loose flecks at its edge (no outline); a fine stipple of
//!   pits and pale specks; hairline cracks (corner breaks, wandering cracks
//!   with a short branch). The marks are fullest at the road's near end.
//! - **The gutters**: a cast channel either side, a little lower, with small
//!   lobed puddles in the puddle block's folded paint (`material:water.puddle`).
//! - **Fallen leaves** on the road and in the gutters, each a real lobed
//!   leaf lying flat, in the leaf litter block's folded paint
//!   (`material:ground.leaf_litter`).
//! - **The kerbs**: the kerb block's own low kerb (`roads-road-kerbs`), its
//!   blocks cut from the block's output and laid one after another along
//!   both edges on the road's curve; nothing of it is redrawn.
//! - **The verges' land**: a bank rising from each kerb (higher on the
//!   left), in the Turf mix's dark loam, hatched with pen strokes and strewn
//!   with clods. `verge` 0 leaves the road, gutters and kerbs alone.
//!
//! Everything that grows or stands beside the road (grass, flowers, bushes,
//! ivy, boulders, trees, the ruined arches, pier, shrine and walls, the
//! drain grates) and everything beyond it is a linked block, laid by the
//! scene or game on this file's line ([`Line`], [`verge_height`]). A build
//! without one of the paint blocks draws its parts flat in plain tones.
//!
//! Written fresh for Evani.Dev. The cross-section carried along a line in
//! its own frames is the usual road-tool idea; the joints follow how jointed
//! plain concrete pavement is laid and its cracks how such slabs fail; marks
//! kept a minimum distance apart is the usual blue-noise placement.

use evani_procedural::geo::{self, Mesh, MeshBuilder, merge, normalize};
use evani_procedural::surface::Surface;
use evani_procedural::{Output, Part, Values, noise, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: carriageway width, length, slab length, how far the far
/// end swings right, and each verge's width (m).
pub const WIDTH: f32 = 5.3;
pub const LENGTH: f32 = 90.0;
pub const SLAB: f32 = 3.4;
pub const CURVE: f32 = 28.0;
pub const VERGE: f32 = 6.0;
/// The concrete's mid tone (linear): a cold blue-grey.
pub const COLOR: V3 = [0.121, 0.127, 0.146];
/// The concrete's wash as its paint draws it (linear), and a flat part's
/// share of a tone in a build without the paint.
const WASH: V3 = [0.15, 0.158, 0.185];
const FLAT: f32 = 0.8;
/// The ink of the joints, cracks and pits (linear).
const INK: V3 = [0.008, 0.009, 0.014];
/// The verge's ground in three soft tones and the grass's three tones
/// (linear).
const EARTH: [V3; 3] = [[0.015, 0.017, 0.023], [0.024, 0.027, 0.036], [0.034, 0.038, 0.05]];
/// The fallen leaves' pale grey, in a build without the leaf litter (linear).
const LEAF: V3 = [0.075, 0.08, 0.094];
/// The slab tops' height over the ground (the highest: each slab has
/// settled up to `FAULT` lower), the joints' widths (across the road, and
/// the one down its middle) and depth, and the tops' grid at High (m).
pub const TOP: f32 = 0.2;
const FAULT: f32 = 0.006;
const JOINT: f32 = 0.022;
const JOINT_MID: f32 = 0.014;
const JOINT_DEEP: f32 = 0.012;
/// The gutter's width and dip, and the kerb's width, upstand and stone
/// length (m).
pub const GUTTER: f32 = 0.45;
const DIP: f32 = 0.05;
pub const KERB: f32 = 0.3;
const KERB_UP: f32 = 0.24;
/// The share of the road's length that runs straight before the bend.
pub const STRAIGHT: f32 = 0.3;
/// The slabs' three tones (of the road's colour: each slab is its own
/// pour), and the tones of the patches painted on them: the damp ones and
/// the pale, dried scabs.
const TONES: [f32; 3] = [0.69, 0.75, 0.81];
const DAMP: f32 = 0.44;
const SCAB: f32 = 1.5;
const UP: V3 = [0.0, 1.0, 0.0];
/// How far over a slab's top its marks lie (m): the damp flecks, the pale
/// ones, the pits and cracks, a pool's sheet, a pool's sky streaks. Each a
/// fraction of a millimetre: a mark laid higher is a ledge, and the ink
/// outline draws round every ledge, so a patch would get the outline a dry
/// brush never leaves.
const LIFT: [f32; 5] = [0.0002, 0.0004, 0.0006, 0.0008, 0.001];

/// How far the line has swung to the right, as a share of `curve`, `k` of
/// the way round the bend (0 where the straight ends, 1 at the far end):
/// it turns in over the first quarter and then nearly holds its heading.
pub fn bend(k: f32) -> f32 {
    let k = k.max(0.0);
    k * k / (k + 0.25) * 1.25
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn tint(c: V3, k: f32) -> V3 {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// The road's centre line, sampled every half metre: the distance along
/// it, the point (x, z) and the horizontal across it (to the right).
pub struct Line {
    s: Vec<f32>,
    p: Vec<P2>,
    r: Vec<P2>,
}

impl Line {
    /// Along x, centred on the origin, straight for [`STRAIGHT`] of its
    /// length and then swinging `curve` metres to the right (+z), as
    /// [`bend`] shapes it.
    pub fn new(length: f32, curve: f32) -> Self {
        let n = ((length / 0.5).ceil() as usize).clamp(8, 400);
        let pos = |t: f32| {
            [(t - 0.5) * length, curve * bend((t - STRAIGHT) / (1.0 - STRAIGHT))]
        };
        let (mut s, mut p, mut r) = (Vec::with_capacity(n + 1), Vec::<P2>::with_capacity(n + 1), Vec::with_capacity(n + 1));
        let mut run = 0.0;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let q = pos(t);
            if let Some(last) = p.last() {
                run += (q[0] - last[0]).hypot(q[1] - last[1]);
            }
            let (a, b) = (pos(t - 0.5 / n as f32), pos(t + 0.5 / n as f32));
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dz).max(1e-6);
            s.push(run);
            p.push(q);
            r.push([-dz / l, dx / l]);
        }
        Self { s, p, r }
    }

    pub fn total(&self) -> f32 {
        self.s.last().copied().unwrap_or(0.0)
    }

    /// The point `s` metres along, `across` metres to the right, `y` up.
    pub fn at(&self, s: f32, across: f32, y: f32) -> V3 {
        let s = s.clamp(0.0, self.total());
        let b = self.s.partition_point(|x| *x <= s).clamp(1, self.s.len() - 1);
        let a = b - 1;
        let k = ((s - self.s[a]) / (self.s[b] - self.s[a]).max(1e-6)).clamp(0.0, 1.0);
        let (rx, rz) = (lerp(self.r[a][0], self.r[b][0], k), lerp(self.r[a][1], self.r[b][1], k));
        let l = rx.hypot(rz).max(1e-6);
        [lerp(self.p[a][0], self.p[b][0], k) + rx / l * across, y, lerp(self.p[a][1], self.p[b][1], k) + rz / l * across]
    }

    /// The line at the asset's default values (what a scene lays its blocks on).
    pub fn standard() -> Self {
        Self::new(LENGTH, CURVE)
    }

    /// The heading at `s`: radians from +x towards +z.
    pub fn heading(&self, s: f32) -> f32 {
        let (a, b) = (self.at(s - 0.3, 0.0, 0.0), self.at(s + 0.3, 0.0, 0.0));
        (b[2] - a[2]).atan2(b[0] - a[0])
    }

    /// The point (x, z) in the road's own measures: metres along, metres to the right.
    pub fn locate(&self, x: f32, z: f32) -> P2 {
        let b = self.p.partition_point(|q| q[0] <= x).clamp(1, self.p.len() - 1);
        let a = b - 1;
        let k = ((x - self.p[a][0]) / (self.p[b][0] - self.p[a][0]).max(1e-6)).clamp(0.0, 1.0);
        let c = [lerp(self.p[a][0], self.p[b][0], k), lerp(self.p[a][1], self.p[b][1], k)];
        [lerp(self.s[a], self.s[b], k), (x - c[0]) * self.r[a][0] + (z - c[1]) * self.r[a][1]]
    }

    /// The heading at `s` (the yaw for [`sh::place`]).
    pub fn yaw(&self, s: f32) -> f32 {
        let (a, b) = (self.at(s - 0.3, 0.0, 0.0), self.at(s + 0.3, 0.0, 0.0));
        (-(b[2] - a[2])).atan2(b[0] - a[0])
    }
}

/// A flat face through `pts` (a convex outline), facing away from `inside`.
fn face(b: &mut MeshBuilder, pts: &[V3], inside: V3) {
    if pts.len() < 3 {
        return;
    }
    let mut n = normalize(cross(sub(pts[1], pts[0]), sub(pts[2], pts[0])));
    if dot(n, sub(pts[0], inside)) < 0.0 {
        n = [-n[0], -n[1], -n[2]];
    }
    let base = b.vertex(pts[0], n);
    for p in &pts[1..] {
        b.vertex(*p, n);
    }
    for i in 1..pts.len() as u32 - 1 {
        b.tri(base, base + i, base + i + 1);
    }
}

/// A flat face through `pts`, facing up.
fn flat(b: &mut MeshBuilder, pts: &[V3]) {
    if pts.len() < 3 {
        return;
    }
    let base = b.vertex(pts[0], UP);
    for p in &pts[1..] {
        b.vertex(*p, UP);
    }
    for i in 1..pts.len() as u32 - 1 {
        b.tri(base, base + i, base + i + 1);
    }
}


/// One slab: where it lies (along, across), its top's height and its place
/// in the grid.
#[derive(Clone, Copy)]
struct Slab {
    s: P2,
    x: P2,
    y: f32,
    id: u32,
}

/// A slab's top (one face, in short lengths along the line) and its dark
/// sides down into the joints.
fn slab_top(line: &Line, k: &Slab, top: &mut MeshBuilder, sides: &mut MeshBuilder) {
    let (s0, s1, x0, x1) = (k.s[0], k.s[1], k.x[0], k.x[1]);
    if s1 <= s0 || x1 <= x0 {
        return;
    }
    let bed = TOP - FAULT - JOINT_DEEP;
    let mid = line.at((s0 + s1) * 0.5, (x0 + x1) * 0.5, k.y - 1.0);
    let steps = (s1 - s0).ceil().max(1.0) as usize;
    for q in 0..steps {
        let (a, c) = (lerp(s0, s1, q as f32 / steps as f32), lerp(s0, s1, (q + 1) as f32 / steps as f32));
        flat(top, &[line.at(a, x0, k.y), line.at(c, x0, k.y), line.at(c, x1, k.y), line.at(a, x1, k.y)]);
        for x in [x0, x1] {
            face(sides, &[line.at(a, x, bed), line.at(c, x, bed), line.at(c, x, k.y), line.at(a, x, k.y)], mid);
        }
    }
    for s in [s0, s1] {
        face(sides, &[line.at(s, x0, bed), line.at(s, x1, bed), line.at(s, x1, k.y), line.at(s, x0, k.y)], mid);
    }
}

/// A dry-brush fleck: a small ragged blot `r` across at (along, across),
/// drawn out `long` times along `turn`.
#[allow(clippy::too_many_arguments)]
fn fleck(b: &mut MeshBuilder, line: &Line, at: P2, y: f32, r: f32, turn: f32, long: f32, id: u32) {
    const N: u32 = 5;
    let (c, s) = (turn.cos(), turn.sin());
    let base = b.vertex(line.at(at[0], at[1], y), UP);
    for i in 0..N {
        let a = i as f32 / N as f32 * sh::TAU;
        let k = r * (0.4 + 0.6 * sh::rnd(id, i, 3));
        let (u, v) = (a.cos() * k * long, a.sin() * k);
        b.vertex(line.at(at[0] + u * c - v * s, at[1] + u * s + v * c, y), UP);
    }
    for i in 0..N {
        b.tri(base, base + 1 + i, base + 1 + (i + 1) % N);
    }
}

/// A slab's dried and damp areas, as a dry brush leaves them: each area a
/// cloud of small ragged flecks, thick at its heart and thinning to loose
/// flecks at its edge, so it has no outline. The damp ones lie along the
/// slab's gutter edge and its cross joints, the pale ones anywhere; `d`
/// thins them all.
fn patches(pale: &mut MeshBuilder, damp: &mut MeshBuilder, line: &Line, k: &Slab, seed: u32, d: f32) {
    let r = |n: u32, a: f32, c: f32| sh::range(seed ^ 0xf1a4, k.id, n, a, c);
    let (s0, s1, x0, x1) = (k.s[0] + 0.12, k.s[1] - 0.12, k.x[0] + 0.12, k.x[1] - 0.12);
    if s1 - s0 < 1.0 || x1 - x0 < 1.0 {
        return;
    }
    let (outer, inward) = if k.x[0] < 0.0 { (x0, 1.0) } else { (x1, -1.0) };
    for c in 0..(14.0 * d.sqrt()).round() as u32 {
        let o = 100 + c * 16;
        let wet = c % 3 == 0 || c >= 8;
        let (at, reach) = if !wet {
            ([r(o + 1, s0, s1), r(o + 2, x0, x1)], [r(o + 3, 0.5, 1.3), r(o + 4, 0.35, 0.8)])
        } else if c >= 8 {
            // A dark mottle, anywhere on the slab.
            ([r(o + 1, s0, s1), r(o + 2, x0, x1)], [r(o + 3, 0.2, 0.55), r(o + 4, 0.15, 0.4)])
        } else if r(o, 0.0, 1.0) < 0.6 {
            ([r(o + 1, s0, s1), outer + inward * r(o + 2, 0.0, 0.3)], [r(o + 3, 0.5, 1.2), r(o + 4, 0.12, 0.3)])
        } else {
            let end = if r(o + 5, 0.0, 1.0) < 0.5 { s0 + r(o + 2, 0.0, 0.25) } else { s1 - r(o + 2, 0.0, 0.25) };
            ([end, r(o + 1, x0, x1)], [r(o + 4, 0.12, 0.3), r(o + 3, 0.4, 0.9)])
        };
        let n = ((if wet { 130.0 } else { 150.0 }) * reach[0] * reach[1] * d) as u32;
        for i in 0..n.min(220) {
            let id = k.id.wrapping_mul(4099).wrapping_add(c * 521 + i);
            let q = |j: u32, a: f32, b: f32| sh::range(seed ^ 0x7a7c, id, j, a, b);
            // A soft cloud: the sum of two even spreads each way.
            let (ds, dx) = ((q(1, -1.0, 1.0) + q(2, -1.0, 1.0)) * 0.5 * reach[0], (q(3, -1.0, 1.0) + q(4, -1.0, 1.0)) * 0.5 * reach[1]);
            let far = (ds / reach[0]).hypot(dx / reach[1]);
            let p = [(at[0] + ds).clamp(s0, s1), (at[1] + dx).clamp(x0, x1)];
            // Broad blots at the heart, which run together; small loose flecks
            // at the edge, which leave it ragged.
            let size = lerp(q(5, 0.045, 0.11), q(5, 0.009, 0.026), (far * 1.3).clamp(0.0, 1.0)) * if wet { 0.7 } else { 1.0 };
            let (b, y) = if wet { (&mut *damp, k.y + LIFT[0]) } else { (&mut *pale, k.y + LIFT[1]) };
            fleck(b, line, p, y, size, q(6, 0.0, sh::TAU), q(7, 1.0, 2.2), id);
        }
    }
}

/// A crack drawn along `pts` (along, across) on a slab's top at `top`: a
/// thin strip `w` wide, tapering to its far end (`pinch`: to both ends).
fn crack(b: &mut MeshBuilder, line: &Line, pts: &[P2], top: f32, w: f32, pinch: bool) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let y = top + LIFT[2];
    let base = b.mesh.vertices.len() as u32;
    for i in 0..n {
        let (a, c) = (pts[i.saturating_sub(1)], pts[(i + 1).min(n - 1)]);
        let (dx, dy) = (c[0] - a[0], c[1] - a[1]);
        let l = dx.hypot(dy).max(1e-6);
        let t = i as f32 / (n - 1) as f32;
        let k = if pinch { 0.3 + 0.7 * (t * sh::PI).sin() } else { 1.0 - 0.8 * t };
        let h = 0.5 * w * k;
        b.vertex(line.at(pts[i][0] - dy / l * h, pts[i][1] + dx / l * h, y), UP);
        b.vertex(line.at(pts[i][0] + dy / l * h, pts[i][1] - dx / l * h, y), UP);
    }
    for i in 0..n as u32 - 1 {
        let a = base + i * 2;
        b.quad(a, a + 1, a + 3, a + 2);
    }
}

/// A pen mark on a slab's top: a tick `r` across at (along, across),
/// turned by `turn` and drawn out `long` times one way.
fn speck(b: &mut MeshBuilder, line: &Line, at: P2, y: f32, r: f32, turn: f32, long: f32) {
    let p = |a: f32, k: f32| line.at(at[0] + (turn + a).cos() * r * k, at[1] + (turn + a).sin() * r * k, y);
    flat(b, &[p(0.0, long), p(1.6, 0.75), p(std::f32::consts::PI, long * 0.8), p(4.7, 0.75)]);
}

/// A slab's cracks: a corner break on every other slab, two or three
/// wandering cracks in from its edges (one in two branches), now and then
/// one across the whole slab.
fn cracks(b: &mut MeshBuilder, line: &Line, k: &Slab, seed: u32) {
    let r = |n: u32, a: f32, c: f32| sh::range(seed ^ 0xc4a7, k.id, n, a, c);
    let (s0, s1, x0, x1) = (k.s[0] + 0.01, k.s[1] - 0.01, k.x[0] + 0.01, k.x[1] - 0.01);
    let inside = |p: P2| p[0] >= s0 && p[0] <= s1 && p[1] >= x0 && p[1] <= x1;
    let clamp = |p: P2| [p[0].clamp(s0, s1), p[1].clamp(x0, x1)];
    // A corner break: from one edge round a corner to the next edge.
    if r(1, 0.0, 1.0) < 0.5 {
        let (cs, cx) = (if r(2, 0.0, 1.0) < 0.5 { s0 } else { s1 }, if r(3, 0.0, 1.0) < 0.5 { x0 } else { x1 });
        let (ds, dx) = (if cs == s0 { 1.0 } else { -1.0 }, if cx == x0 { 1.0 } else { -1.0 });
        let (a, c) = (r(4, 0.45, 1.3), r(5, 0.4, 1.1));
        let pts: Vec<P2> = (0..=9u32)
            .map(|i| {
                let t = i as f32 / 9.0;
                let bow = (t * sh::PI).sin() * 0.14;
                let jit = if i == 0 || i == 9 { 0.0 } else { r(20 + i, -0.035, 0.035) };
                clamp([cs + ds * (a * (1.0 - t) + bow * a + jit), cx + dx * (c * t + bow * c + jit)])
            })
            .collect();
        crack(b, line, &pts, k.y, 0.0035, true);
    }
    // Wandering cracks in from an edge.
    let walks = 2 + u32::from(r(7, 0.0, 1.0) < 0.4) - u32::from(r(6, 0.0, 1.0) < 0.2);
    for w in 0..walks {
        let o = 40 + w * 60;
        let along_edge = r(o, 0.0, 1.0) < 0.6;
        // Start on an edge, heading in.
        let (mut p, mut head) = if along_edge {
            let top = r(o + 1, 0.0, 1.0) < 0.5;
            ([r(o + 2, s0 + 0.4, s1 - 0.4), if top { x0 } else { x1 }], if top { sh::PI * 0.5 } else { -sh::PI * 0.5 })
        } else {
            let near = r(o + 1, 0.0, 1.0) < 0.5;
            ([if near { s0 } else { s1 }, r(o + 2, x0 + 0.3, x1 - 0.3)], if near { 0.0 } else { sh::PI })
        };
        let home = head + r(o + 3, -0.6, 0.6);
        let steps = r(o + 4, 6.0, 22.0) as u32;
        let fork = r(o + 5, 2.0, steps as f32);
        let mut pts = vec![p];
        let mut branch = Vec::new();
        for i in 0..steps {
            head += r(o + 10 + i, -0.6, 0.6) + (home - head) * 0.25;
            p = [p[0] + head.cos() * 0.15, p[1] + head.sin() * 0.15];
            if !inside(p) {
                pts.push(clamp(p));
                break;
            }
            pts.push(p);
            if i == fork as u32 && r(o + 6, 0.0, 1.0) < 0.5 {
                let mut h = head + if r(o + 7, 0.0, 1.0) < 0.5 { 0.9 } else { -0.9 };
                let mut q = p;
                branch.push(q);
                for j in 0..r(o + 8, 4.0, 10.0) as u32 {
                    h += r(o + 40 + j, -0.4, 0.4);
                    q = [q[0] + h.cos() * 0.11, q[1] + h.sin() * 0.11];
                    if !inside(q) {
                        break;
                    }
                    branch.push(q);
                }
            }
        }
        crack(b, line, &pts, k.y, r(o + 9, 0.003, 0.005), false);
        crack(b, line, &branch, k.y, 0.0025, false);
    }
    // A crack across the whole slab.
    if r(8, 0.0, 1.0) < 0.12 {
        let at = r(9, 0.3, 0.7);
        let pts: Vec<P2> = (0..=14u32)
            .map(|i| {
                let t = i as f32 / 14.0;
                clamp([lerp(s0, s1, at) + r(100 + i, -0.07, 0.07) + (t - 0.5) * r(10, -0.8, 0.8), lerp(x0, x1, t)])
            })
            .collect();
        crack(b, line, &pts, k.y, 0.004, true);
    }
}

/// A ribbon along the whole line through the outline `prof` (metres to the
/// right, up), facing up.
fn ribbon(line: &Line, prof: &[P2], step: f32) -> Mesh {
    let n = (line.total() / step).ceil().max(1.0) as usize;
    let mut b = MeshBuilder::new();
    for i in 0..=n {
        let s = line.total() * i as f32 / n as f32;
        for p in prof {
            b.vertex(line.at(s, p[0], p[1]), UP);
        }
    }
    let w = prof.len() as u32;
    for i in 0..n as u32 {
        for j in 0..w - 1 {
            let a = i * w + j;
            b.quad(a, a + 1, a + w + 1, a + w);
        }
    }
    let mut m = b.finish();
    sh::fix_winding(&mut m);
    geo::smooth_normals(&mut m);
    m
}

/// A verge's ground height `u` metres out from the kerb's back at `s`.
fn bank(s: f32, u: f32, side: f32, width: f32, seed: u32) -> f32 {
    let t = (u / width.max(0.1)).clamp(0.0, 1.0);
    let rise = if side < 0.0 { 1.7 } else { 1.0 };
    let n = noise::fbm(s * 0.11 + side * 40.0, u * 0.22, seed ^ 0xb4, 3, 2.0, 0.5);
    let lump = noise::fbm(s * 0.7, u * 0.7 + side * 9.0, seed ^ 0x77, 2, 2.0, 0.5);
    TOP - DIP + KERB_UP - 0.04 + rise * (1.0 - (1.0 - t).powi(3)) * (0.75 + 1.1 * n).max(0.2) + 0.1 * lump * (u / 0.6).min(1.0)
}

/// What the road's own verges are: their ground in three tones, the clods
/// on it and the pen strokes on the bank. Everything that grows or stands
/// there is a linked block, laid by the scene or game.
#[derive(Default)]
struct Verge {
    earth: [Mesh; 3],
    clod: MeshBuilder,
    ink: MeshBuilder,
}

/// A puddle: a level sheet of water `y` up, round the point `at` (along,
/// across), `long` by `wide` (half sizes, m): a rounded outline with blunt
/// ends (never a point), its width waisted and lobed along its length. The
/// dark sheet goes to `water`; to `pale` a thin rim round part of its
/// outline, a streak of the sky along it and, on one puddle in three, a
/// glint (a small cross).
#[allow(clippy::too_many_arguments)]
fn puddle(line: &Line, at: P2, long: f32, wide: f32, y: f32, seed: u32, id: u32, water: &mut MeshBuilder, pale: &mut MeshBuilder) {
    const N: u32 = 18;
    let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x9dd1, id, k, a, c);
    let (lobes, phase) = (r(50, 1.5, 3.5), r(51, 0.0, sh::TAU));
    let rim: Vec<P2> = (0..N)
        .map(|i| {
            let a = i as f32 / N as f32 * sh::TAU;
            // A rounded box rather than an ellipse: blunt ends.
            let (u, v) = (a.cos().signum() * a.cos().abs().powf(0.3), a.sin().signum() * a.sin().abs().powf(0.9));
            let waist = 0.78 + 0.22 * (u * lobes + phase).sin();
            [at[0] + u * long * (1.0 + r(i, -0.07, 0.07)), at[1] + v * wide * waist * (1.0 + r(20 + i, -0.1, 0.1))]
        })
        .collect();
    let c = water.vertex(line.at(at[0], at[1], y), UP);
    for p in &rim {
        water.vertex(line.at(p[0], p[1], y), UP);
    }
    for i in 0..N {
        water.tri(c, c + 1 + i, c + 1 + (i + 1) % N);
    }
    let out = |p: P2, by: f32| {
        let (dx, dy) = (p[0] - at[0], p[1] - at[1]);
        let l = dx.hypot(dy).max(1e-4);
        [p[0] + dx / l * by, p[1] + dy / l * by]
    };
    for i in 0..N {
        if r(60 + i, 0.0, 1.0) < 0.36 {
            let (a, e) = (rim[i as usize], rim[((i + 1) % N) as usize]);
            let (a1, e1) = (out(a, 0.008), out(e, 0.008));
            flat(pale, &[line.at(a[0], a[1], y + LIFT[4] - LIFT[3]), line.at(e[0], e[1], y + LIFT[4] - LIFT[3]), line.at(e1[0], e1[1], y + LIFT[4] - LIFT[3]), line.at(a1[0], a1[1], y + LIFT[4] - LIFT[3])]);
        }
    }
    // The sky's streak: a thin pale sliver along the sheet.
    let (g, l, t) = ([at[0] + r(44, -0.3, 0.3) * long, at[1] + r(45, -0.35, 0.35) * wide], r(46, 0.2, 0.45) * long, 0.004);
    flat(pale, &[line.at(g[0] - l, g[1], y + LIFT[4] - LIFT[3]), line.at(g[0], g[1] - t, y + LIFT[4] - LIFT[3]), line.at(g[0] + l, g[1], y + LIFT[4] - LIFT[3]), line.at(g[0], g[1] + t, y + LIFT[4] - LIFT[3])]);
    if r(40, 0.0, 1.0) < 0.34 {
        let g = [at[0] + r(41, -0.5, 0.5) * long, at[1] + r(42, -0.3, 0.3) * wide];
        let (l, t) = (r(43, 0.03, 0.055), 0.004);
        flat(pale, &[line.at(g[0] - l, g[1] - t, y + LIFT[4] - LIFT[3]), line.at(g[0] + l, g[1] - t, y + LIFT[4] - LIFT[3]), line.at(g[0] + l, g[1] + t, y + LIFT[4] - LIFT[3]), line.at(g[0] - l, g[1] + t, y + LIFT[4] - LIFT[3])]);
        flat(pale, &[line.at(g[0] - t, g[1] - l * 0.6, y + LIFT[4] - LIFT[3]), line.at(g[0] + t, g[1] - l * 0.6, y + LIFT[4] - LIFT[3]), line.at(g[0] + t, g[1] + l * 0.6, y + LIFT[4] - LIFT[3]), line.at(g[0] - t, g[1] + l * 0.6, y + LIFT[4] - LIFT[3])]);
    }
}

/// An ivy leaf: five lobes round its stalk's end at `at`, `size` to its
/// longest tip, lying in the plane that faces `n`, its mid lobe along
/// `ax` (in that plane).
fn ivy_leaf(b: &mut MeshBuilder, at: V3, n: V3, ax: V3, size: f32) {
    const RIM: [P2; 11] = [[-160.0, 0.5], [-128.0, 0.74], [-98.0, 0.56], [-64.0, 0.92], [-32.0, 0.64], [0.0, 1.08], [32.0, 0.64], [64.0, 0.92], [98.0, 0.56], [128.0, 0.74], [160.0, 0.5]];
    let bx = cross(n, ax);
    let base = b.vertex(at, n);
    for p in RIM {
        let (a, r) = (p[0].to_radians(), p[1] * size);
        let (c, s) = (a.cos() * r, a.sin() * r);
        b.vertex([at[0] + ax[0] * c + bx[0] * s, at[1] + ax[1] * c + bx[1] * s, at[2] + ax[2] * c + bx[2] * s], n);
    }
    for i in 1..=RIM.len() as u32 {
        b.tri(base, base + i, base + 1 + i % RIM.len() as u32);
    }
}

fn verge(line: &Line, side: f32, from: f32, width: f32, d: f32, seed: u32, out: &mut Verge) {
    let total = line.total();
    let seed = seed ^ if side < 0.0 { 0x1e57 } else { 0x7a11 };
    let ground = |s: f32, u: f32| bank(s, u, side, width, seed);
    let at = |s: f32, u: f32| line.at(s, side * (from + u), ground(s, u));
    // The bank's own slope at a point (its shading normal).
    let slope = |s: f32, u: f32| {
        let n = normalize(cross(sub(at(s + 0.3, u), at(s - 0.3, u)), sub(at(s, u + 0.2), at(s, (u - 0.2).max(0.0)))));
        if n[1] < 0.0 { [-n[0], -n[1], -n[2]] } else { n }
    };
    // The ground: a grid finer towards the kerb, each face in one of three
    // soft tones that drift over a few metres, the darkest at the kerb's
    // foot.
    let us: Vec<f32> = [0.0, 0.04, 0.1, 0.19, 0.3, 0.44, 0.62, 0.8, 1.0, 1.35, 1.8, 2.4, 3.0].iter().map(|t| t * width).collect();
    let n = (total / (1.0 / d.max(0.25))).ceil().max(1.0) as usize;
    let mut land: [MeshBuilder; 3] = Default::default();
    for i in 0..n {
        let (s0, s1) = (total * i as f32 / n as f32, total * (i + 1) as f32 / n as f32);
        for j in 0..us.len() - 1 {
            let (u0, u1) = (us[j], us[j + 1]);
            let c = at((s0 + s1) * 0.5, (u0 + u1) * 0.5);
            let f = noise::fbm(c[0] * 0.3, c[2] * 0.3, seed ^ 0x3d, 2, 2.0, 0.5) + 0.5 * ((u0 + u1) * 0.5 / width.max(0.1) - 0.3);
            let b = &mut land[usize::from(f > -0.12) + usize::from(f > 0.16)];
            let base = b.vertex(at(s0, u0), slope(s0, u0));
            b.vertex(at(s0, u1), slope(s0, u1));
            b.vertex(at(s1, u1), slope(s1, u1));
            b.vertex(at(s1, u0), slope(s1, u0));
            b.quad(base, base + 1, base + 2, base + 3);
        }
    }
    for (m, b) in out.earth.iter_mut().zip(land) {
        merge(m, &done(b));
    }
    // The ground as its grid draws it (straight between the grid's points):
    // what stands on the bank stands on this.
    let surf = |s: f32, u: f32| {
        let fs = (s / total * n as f32).clamp(0.0, n as f32 - 1e-3);
        let (i, ks) = (fs.floor(), fs.fract());
        let (s0, s1) = (total * i / n as f32, total * (i + 1.0) / n as f32);
        let j = us.partition_point(|x| *x <= u).clamp(1, us.len() - 1);
        let ku = ((u - us[j - 1]) / (us[j] - us[j - 1]).max(1e-4)).clamp(0.0, 1.0);
        lerp(lerp(ground(s0, us[j - 1]), ground(s0, us[j]), ku), lerp(ground(s1, us[j - 1]), ground(s1, us[j]), ku), ks)
    };
    // Pen strokes on the bank, most of them at its foot in the kerb's
    // shade: short hatches up the slope, each tapering to its end.
    for i in 0..(total * 10.0 * d) as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x57a0, i, k, a, c);
        let (s, u, l) = (r(1, 0.3, total - 0.3), 0.03 + (width.min(3.5) - 0.3).max(0.1) * r(2, 0.0, 1.0).powf(1.8), r(3, 0.08, 0.26));
        let (ds, du, w) = (l * r(4, -0.5, 0.7), l * 0.8, r(5, 0.01, 0.018));
        let y = |s: f32, u: f32| surf(s, u) + 0.02;
        flat(&mut out.ink, &[line.at(s, side * (from + u), y(s, u)), line.at(s + w, side * (from + u), y(s + w, u)), line.at(s + ds, side * (from + u + du), y(s + ds, u + du))]);
    }
    // Clods and small stones on the bank: low three-sided lumps.
    for i in 0..(total * 2.4 * d) as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0xc10d, i, k, a, c);
        let (s, u, rad) = (r(1, 0.3, total - 0.3), r(2, 0.1, (width * 0.7).max(0.2)), r(3, 0.03, 0.085));
        let turn = r(4, 0.0, sh::TAU);
        let foot: Vec<V3> = (0..3u32)
            .map(|k| {
                let a = turn + k as f32 * sh::TAU / 3.0 + r(5 + k, -0.4, 0.4);
                let (cs, cu) = (s + a.cos() * rad, (u + a.sin() * rad).max(0.0));
                line.at(cs, side * (from + cu), surf(cs, cu) - 0.01)
            })
            .collect();
        let (top, inside) = (line.at(s, side * (from + u), surf(s, u) + rad * r(8, 0.5, 0.9)), line.at(s, side * (from + u), surf(s, u) - 0.02));
        for k in 0..3 {
            face(&mut out.clod, &[foot[k], foot[(k + 1) % 3], top], inside);
        }
    }
}

fn done(b: MeshBuilder) -> Mesh {
    let mut m = b.finish();
    sh::fix_winding(&mut m);
    m
}

/// A verge's ground height `u` metres out from the kerb's back, `s` metres
/// along, on `side` (-1 left, 1 right) of a road with verges `width` wide:
/// where a scene or game stands a block on the bank.
pub fn verge_height(s: f32, u: f32, side: f32, width: f32, seed: u32) -> f32 {
    bank(s, u, side, width, seed ^ if side < 0.0 { 0x1e57 } else { 0x7a11 })
}

/// The concrete in the tone `rgb`: the smooth concrete block's folded paint
/// (`material:concrete.smooth`), its wash and its two mottle tones set to
/// the tone; `None` in a build without the block.
#[cfg(feature = "material-concrete-smooth")]
fn wash(rgb: V3, seed: u32) -> Option<Surface> {
    Some(crate::concrete_gothic::surface(crate::concrete_gothic::SEED).set_colour(0, rgb).set_colour(1, [rgb[0] * 0.72, rgb[1] * 0.73, rgb[2] * 0.76]).set_colour(2, [rgb[0] * 1.35, rgb[1] * 1.35, rgb[2] * 1.33]).seed(seed))
}

#[cfg(not(feature = "material-concrete-smooth"))]
fn wash(_rgb: V3, _seed: u32) -> Option<Surface> {
    None
}

/// The leaf litter block's folded paint as one flat leaf (its own drawn
/// leaves and veins off, the leaves being real), pale or darker.
#[cfg(feature = "material-leaf-litter-autumn")]
fn leaf_paint(pale: bool, seed: u32) -> Option<Surface> {
    use crate::leaf_litter::{self as ll, Tone as L};
    let lin = |c: [u8; 3]| -> V3 { std::array::from_fn(|i| evani_procedural::surface::srgb_to_linear(c[i])) };
    let tone = if pale { L::Pale } else { L::LeafC };
    let c = lin(ll::PALETTE[tone as usize]);
    let mut s = ll::surface(ll::SEED).extras(0).set_colour(0, c).set_colour(1, c).set_colour(2, lin(ll::UNDER)).number(0, 0.0).number(1, 1.0).number(2, 0.0).number(3, 0.0).number(4, 0.0).number(6, 0.0).number(7, 1.0).number(8, 0.0).number(9, 0.0).seed(seed ^ if pale { 0x9e37 } else { 0x1_3c6e });
    s.roughness = 0.72;
    Some(s)
}

#[cfg(not(feature = "material-leaf-litter-autumn"))]
fn leaf_paint(_pale: bool, _seed: u32) -> Option<Surface> {
    None
}

/// The puddle block's folded paint, as it is.
#[cfg(feature = "material-puddle")]
fn water(seed: u32) -> Option<Surface> {
    Some(crate::puddle::surface(crate::puddle::SEED).seed(seed ^ 0x9e37))
}

#[cfg(not(feature = "material-puddle"))]
fn water(_seed: u32) -> Option<Surface> {
    None
}

/// The Turf mix's dark loam in its Gothic paint, for the verges' ground.
#[cfg(feature = "material-soil-dark-loam")]
fn loam(seed: u32) -> Option<Surface> {
    Some(crate::soil::gothic::ground().seed(seed))
}

#[cfg(not(feature = "material-soil-dark-loam"))]
fn loam(_seed: u32) -> Option<Surface> {
    None
}

/// The kerb block's low kerb as the block lays it (`kerb_gothic`'s bend):
/// its row of big blocks lies between these z, ten of them at the block's
/// default bays, each this high at most (the pavements cut the same run).
#[cfg(feature = "roads-road-kerbs")]
const RUN_Z: P2 = [-1.25, -0.95];
#[cfg(feature = "roads-road-kerbs")]
const RUN_BLOCKS: usize = 10;
#[cfg(feature = "roads-road-kerbs")]
const RUN_TOP: f32 = 0.26;

/// The kerb block's low kerb run, cut from the block's own output (its
/// folded version, at its default values): for each of the block's parts
/// that has a share in it, that part and its share of each of the run's
/// blocks, each in its own frame (along the run, up, in from its marked
/// face). Nothing is redrawn: these are the block's triangles.
#[cfg(feature = "roads-road-kerbs")]
fn kerb_run(seed: u32, density: f32) -> Vec<(Part, Vec<Mesh>)> {
    use crate::kerb_gothic as kerb;
    let v = Values::defaults(&kerb::PARAMS).with_density(density);
    let Output::Parts(parts) = kerb::generate(&v, seed) else { return Vec::new() };
    let length = kerb::PW + kerb::BAYS * kerb::BAY;
    let (x0, step) = (kerb::X_TURN - length, length / RUN_BLOCKS as f32);
    let mut out = Vec::new();
    for p in parts {
        let mut blocks: Vec<MeshBuilder> = (0..RUN_BLOCKS).map(|_| MeshBuilder::new()).collect();
        let mut seen: Vec<std::collections::HashMap<u32, u32>> = (0..RUN_BLOCKS).map(|_| std::collections::HashMap::new()).collect();
        for t in p.mesh.indices.as_chunks::<3>().0 {
            let (Some(a), Some(b), Some(c)) = (p.mesh.vertices.get(t[0] as usize), p.mesh.vertices.get(t[1] as usize), p.mesh.vertices.get(t[2] as usize)) else { continue };
            let mid = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0];
            if mid[0] < x0 - 1e-3 || mid[0] > kerb::X_TURN + 1e-3 || mid[2] < RUN_Z[0] - 1e-4 || mid[2] > RUN_Z[1] + 0.02 || mid[1] > RUN_TOP {
                continue;
            }
            let k = (((mid[0] - x0) / step) as usize).min(RUN_BLOCKS - 1);
            let mut ix = [0u32; 3];
            for (slot, (old, vert)) in ix.iter_mut().zip([(t[0], a), (t[1], b), (t[2], c)]) {
                *slot = *seen[k].entry(old).or_insert_with(|| blocks[k].vertex([vert[0] - (x0 + step * k as f32), vert[1], RUN_Z[1] - vert[2]], [vert[3], vert[4], -vert[5]]));
            }
            blocks[k].tri(ix[0], ix[1], ix[2]);
        }
        if blocks.iter().any(|b| !b.mesh.indices.is_empty()) {
            let meshes = blocks.into_iter().map(MeshBuilder::finish).collect();
            out.push((Part { mesh: Mesh::default(), ..p }, meshes));
        }
    }
    out
}

/// The kerbs: the kerb block's low kerb run laid block after block along
/// both edges of the road, on its curve, the blocks' marked faces to the
/// gutter, each part in the block's own paint.
#[cfg(feature = "roads-road-kerbs")]
fn kerbs(line: &Line, hw: f32, seed: u32, density: f32) -> Vec<Part> {
    use crate::kerb_gothic as kerb;
    let step = (kerb::PW + kerb::BAYS * kerb::BAY) / RUN_BLOCKS as f32;
    let total = line.total();
    let count = (total / step).round().max(1.0) as usize;
    let fit = total / (count as f32 * step);
    kerb_run(seed, density)
        .into_iter()
        .map(|(part, blocks)| {
            let mut m = Mesh::default();
            for side in [-1.0f32, 1.0] {
                for at in 0..count {
                    let Some(b) = blocks.get((at + 3 * usize::from(side > 0.0)) % RUN_BLOCKS) else { continue };
                    let base = m.vertices.len() as u32;
                    for v in &b.vertices {
                        let s = (at as f32 * step + v[0]) * fit;
                        let p = line.at(s, side * (hw + GUTTER + v[2]), TOP - DIP - 0.01 + v[1]);
                        // The block's frame (along, up, in) on the road's: its heading, up, away from the road.
                        let h = line.heading(s);
                        let (t, o) = ([h.cos(), h.sin()], [-h.sin() * side, h.cos() * side]);
                        m.vertices.push([p[0], p[1], p[2], t[0] * v[3] + o[0] * v[5], v[4], t[1] * v[3] + o[1] * v[5]]);
                    }
                    for t in b.indices.as_chunks::<3>().0 {
                        // The block's frame is a mirror of the road's on the right: its winding turns over there.
                        if side > 0.0 { m.indices.extend([t[0] + base, t[2] + base, t[1] + base]) } else { m.indices.extend([t[0] + base, t[1] + base, t[2] + base]) }
                    }
                }
            }
            sh::fix_winding(&mut m);
            Part { mesh: m, ..part }
        })
        .collect()
}

#[cfg(not(feature = "roads-road-kerbs"))]
fn kerbs(_line: &Line, _hw: f32, _seed: u32, _density: f32) -> Vec<Part> {
    Vec::new()
}

pub fn make(v: &Values, seed: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let (width, slab, vw) = (v.f("width").max(1.0), v.f("slab").max(1.0), v.f("verge").max(0.0));
    let line = Line::new(v.f("length").max(3.0), v.f("curve"));
    let total = line.total();
    let hw = width * 0.5;
    let colour = v.color("color");
    // The one `color` tints every tone of the concrete.
    let base: V3 = std::array::from_fn(|i| WASH[i] * (colour[i] / COLOR[i]).clamp(0.0, 3.0));

    // The slabs: two lanes of them, a joint between and across. Each is
    // its own pour (one of three tones) and has settled a little by itself.
    let rows = (total / slab).round().max(1.0) as u32;
    let mut tops: [MeshBuilder; 3] = Default::default();
    let (mut damp, mut pale) = (MeshBuilder::new(), MeshBuilder::new());
    let (mut ink, mut speckle) = (MeshBuilder::new(), MeshBuilder::new());
    let (mut pool, mut glint) = (MeshBuilder::new(), MeshBuilder::new());
    let settled = |id: u32| TOP - sh::range(seed ^ 0x5e77, id, 1, 0.0, FAULT);
    for i in 0..rows {
        // The pen's and the brush's marks are fullest at the road's near
        // end and thin out along it.
        let near = (1.15 - i as f32 / rows as f32).clamp(0.4, 1.0) * d;
        for j in 0..2u32 {
            let s = [total * i as f32 / rows as f32 + JOINT * 0.5, total * (i + 1) as f32 / rows as f32 - JOINT * 0.5];
            let x = if j == 0 { [-hw, -JOINT_MID * 0.5] } else { [JOINT_MID * 0.5, hw] };
            let id = i * 2 + j;
            let k = Slab { s, x, y: settled(id), id };
            let pour = (sh::range(seed ^ 0x70e5, id, 1, 0.0, 3.0) as usize).min(2);
            slab_top(&line, &k, &mut tops[pour], &mut ink);
            patches(&mut pale, &mut damp, &line, &k, seed, near);
            cracks(&mut ink, &line, &k, seed);
            // The stipple: small pits (dark blots) and pale specks, a fine
            // dense grain at the road's near end and fewer marks (never
            // smaller ones) along it.
            let (s0, s1, x0, x1) = (k.s[0] + 0.05, k.s[1] - 0.05, k.x[0] + 0.05, k.x[1] - 0.05);
            for q in 0..((s1 - s0) * (x1 - x0) * 700.0 * near.powi(4)).max(0.0) as u32 {
                let r = |n: u32, a: f32, c: f32| sh::range(seed ^ 0x4a7c, id * 16384 + q, n, a, c);
                let at = [r(1, s0, s1), r(2, x0, x1)];
                // Most are soft, a shade darker or paler than the slab; one
                // in six is an ink pit, one in eight a bright speck.
                let kind = r(3, 0.0, 1.0);
                let b = if kind < 0.16 {
                    &mut ink
                } else if kind < 0.58 {
                    &mut damp
                } else if kind < 0.875 {
                    &mut pale
                } else {
                    &mut speckle
                };
                speck(b, &line, at, k.y + LIFT[2], r(4, 0.005, 0.012), r(5, 0.0, sh::TAU), r(6, 1.0, 2.0));
            }
            // Now and then a small pool in a hollow by a slab's gutter edge.
            let r = |n: u32, a: f32, c: f32| sh::range(seed ^ 0x90d, id, n, a, c);
            if r(1, 0.0, 1.0) < 0.26 && s1 - s0 > 1.2 && x1 - x0 > 1.2 {
                let across = (hw - r(2, 0.3, 0.8)) * if j == 0 { -1.0 } else { 1.0 };
                puddle(&line, [r(3, s0 + 0.5, s1 - 0.5), across], r(4, 0.14, 0.3), r(5, 0.1, 0.2), k.y + LIFT[3], seed, id, &mut pool, &mut glint);
            }
        }
    }
    // The joint bed under the slabs: what shows in every joint.
    let bed = ribbon(&line, &[[-hw - 0.02, TOP - FAULT - JOINT_DEEP], [hw + 0.02, TOP - FAULT - JOINT_DEEP]], 1.0);

    // The gutters and their pools, and the dark bed the kerb's blocks sit on.
    let mut gutter = Mesh::default();
    let dip = TOP - DIP;
    for side in [-1.0f32, 1.0] {
        merge(&mut gutter, &ribbon(&line, &[[side * hw, TOP - FAULT - 0.008], [side * (hw + 0.1), dip], [side * (hw + GUTTER - 0.08), dip], [side * (hw + GUTTER + 0.03), dip + 0.008]], 1.0));
        merge(&mut ink.mesh, &ribbon(&line, &[[side * (hw + GUTTER), dip - 0.008], [side * (hw + GUTTER + KERB), dip - 0.008]], 1.0));
        let n = (total / 3.2).ceil() as u32;
        for i in 0..n {
            let id = 5000 + i * 2 + u32::from(side > 0.0);
            let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x90d1, id, k, a, c);
            let (s, long) = ((i as f32 + r(2, 0.15, 0.85)) / n as f32 * total, r(3, 0.16, 0.36));
            if r(1, 0.0, 1.0) < 0.6 && s > long && s < total - long {
                puddle(&line, [s, side * (hw + GUTTER * 0.5 + r(5, -0.03, 0.04))], long, r(4, 0.09, 0.14), dip + LIFT[3], seed, id, &mut pool, &mut glint);
            }
        }
    }

    // The verges' land.
    let mut vg = Verge::default();
    if vw > 0.05 {
        for side in [-1.0f32, 1.0] {
            verge(&line, side, hw + GUTTER + KERB - 0.01, vw, d, seed, &mut vg);
        }
    }
    // Fallen leaves blown onto the road, most of them towards the kerbs:
    // each a lobed leaf lying flat.
    let mut leaves = [MeshBuilder::new(), MeshBuilder::new()];
    for i in 0..(total * 1.1 * d) as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x1eaf, i, k, a, c);
        let t = r(2, 0.0, 1.0);
        let (s, x) = (r(1, 0.0, 1.0).powf(1.5) * total, (if r(3, 0.0, 1.0) < 0.5 { -1.0 } else { 1.0 }) * (hw + GUTTER * 0.6) * (1.0 - t * t * 0.9));
        let row = ((s / total * rows as f32) as u32).min(rows - 1);
        let y = if x.abs() > hw { dip + 0.012 } else { settled(row * 2 + u32::from(x > 0.0)) + 0.008 };
        let (turn, size) = (line.yaw(s) + r(5, 0.0, sh::TAU), r(4, 0.06, 0.1));
        ivy_leaf(&mut leaves[usize::from(r(6, 0.0, 1.0) < 0.3)], line.at(s, x, y), UP, [turn.cos(), 0.0, turn.sin()], size);
    }
    merge(&mut ink.mesh, &vg.ink.finish());

    let painted = |m: Mesh, rgb: V3, salt: u32| match wash(rgb, seed ^ salt) {
        Some(s) => Part::surfaced(m, s),
        None => Part::new(m, tint(rgb, FLAT)),
    };
    let earth = |m: Mesh, k: usize| match loam(seed ^ (0x31 + k as u32)) {
        Some(s) => Part::surfaced(m, s),
        None => Part::new(m, EARTH[k.min(2)]),
    };
    let [e0, e1, e2] = vg.earth;
    let [l0, l1] = leaves;
    let mut parts = vec![painted(bed, INK, 1), painted(done(ink), INK, 1)];
    for (i, (b, w)) in tops.into_iter().zip(TONES).enumerate() {
        parts.push(painted(done(b), tint(base, w), 10 + i as u32));
    }
    parts.extend([
        painted(done(damp), tint(base, DAMP), 20),
        painted(done(pale), tint(base, SCAB), 21),
        painted(done(speckle), tint(base, 1.7), 22),
        painted(gutter, tint(base, 0.62), 23),
        match water(seed) {
            Some(s) => Part::surfaced(done(pool), s),
            None => Part::new(done(pool), [0.012, 0.014, 0.02]),
        },
        painted(done(glint), tint(base, 2.3), 24),
        earth(e0, 0),
        earth(e1, 1),
        earth(e2, 2),
        earth(done(vg.clod), 3),
    ]);
    for (m, light) in [(l0, true), (l1, false)] {
        parts.push(match leaf_paint(light, seed) {
            Some(s) => Part::surfaced(done(m), s),
            None => Part::new(done(m), LEAF),
        });
    }
    parts.extend(kerbs(&line, hw, seed, d));
    parts.retain(|p| !p.mesh.indices.is_empty());
    Output::Parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made(set: &[(&str, f32)], seed: u64, density: f32) -> Vec<Part> {
        let reg = crate::registry();
        let Some(a) = reg.get("roads-concrete-roads") else { panic!("the asset is not in this build") };
        let specs = evani_procedural::Registry::specs(a);
        let mut v = Values::defaults(&specs).with_density(density);
        for (name, x) in set {
            v.set(name, evani_procedural::Value::F32(*x));
        }
        match a.generate(&v, seed, evani_procedural::REALISM) {
            Output::Parts(p) => p,
            _ => panic!("parts expected"),
        }
    }

    fn count(parts: &[Part]) -> usize {
        parts.iter().map(|p| p.mesh.indices.len() / 3).sum()
    }

    /// The road stays inside Evani.commons' budget for a landscape (500,000
    /// triangles at High), Low draws no more than High, every part is sound
    /// and over the ground, the seed moves its marks, and the road alone
    /// (no verges) draws less.
    #[test]
    fn the_road_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("roads-concrete-roads: {th} triangles at High, {tl} at Low, {} parts", high.len());
        assert!(th > 20_000 && th < 470_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= 0.0), "under the ground");
        }
        let other = made(&[], 2, 1.0);
        assert!(high.iter().zip(&other).any(|(p, q)| p.mesh.vertices != q.mesh.vertices), "the seed moves nothing");
        let bare = count(&made(&[("verge", 0.0)], 1, 1.0));
        assert!(bare > 0 && bare < th, "the road alone {bare}");
        // The joints are thin grooves: the middle one no wider than those across.
        const _: () = assert!(JOINT_MID <= JOINT && JOINT <= 0.05 && JOINT_DEEP <= 0.02);
    }

    /// The line runs its length, straight at first and then to the right,
    /// and a point is found again in the road's own measures.
    #[test]
    fn the_line_bends_right() {
        let l = Line::new(90.0, 16.0);
        assert!(l.total() > 90.0 && l.total() < 96.0, "{}", l.total());
        let (a, b, c) = (l.at(0.0, 0.0, 0.0), l.at(20.0, 0.0, 0.0), l.at(l.total(), 0.0, 0.0));
        assert!(a[2].abs() < 1e-3 && b[2].abs() < 1e-3, "straight at first");
        assert!((c[2] - 16.0).abs() < 0.05, "ends {} m to the right", c[2]);
        // Across is to the right of the heading (+z when heading +x).
        assert!(l.at(5.0, 1.0, 0.0)[2] > 0.99);
        assert!(l.heading(5.0).abs() < 1e-3 && l.heading(70.0) > 0.1);
        let p = l.at(60.0, -3.0, 0.0);
        let [s, across] = l.locate(p[0], p[2]);
        // Found by its x: exact across, within a metre or so along on the bend.
        assert!((s - 60.0).abs() < 1.5 && (across + 3.0).abs() < 0.1, "{s} {across}");
        // The bend turns in early and then nearly holds its heading.
        assert!(bend(0.0) == 0.0 && (bend(1.0) - 1.0).abs() < 1e-5);
        assert!(bend(0.4) > 0.28 && bend(0.4) < 0.34, "{}", bend(0.4));
    }

    /// Composed with its paint blocks compiled in, the road leaves none of
    /// them out, in its own art style and in the style a round's triangles
    /// are counted in when none is named.
    #[cfg(all(feature = "compose", feature = "material-concrete-smooth", feature = "material-leaf-litter-autumn", feature = "material-puddle"))]
    #[test]
    fn the_road_links_its_paints() {
        use evani_procedural::compose::Options;
        for style in ["WK16", evani_procedural::style::REALISM] {
            let r = crate::registry();
            let mut reg = evani_core::params::ParamRegistry::default();
            assert!(r.register_params(&mut reg).is_ok());
            let Some(g) = r.generate(&reg, "roads-concrete-roads", style) else { panic!("compiled in") };
            let a = crate::linked::assemble(&r, &reg, "roads-concrete-roads", g.output, style, &Options { max_instances: 0, ..Options::default() });
            println!("{style}: parts {:?}, surfaces {:?}, missing {:?}", a.parts, a.surfaces, a.missing);
            for b in ["material:concrete.smooth", "material:ground.leaf_litter", "material:water.puddle"] {
                assert!(!a.missing.iter().any(|m| m.starts_with(b)), "{b} is left out in {style}: {:?}", a.missing);
            }
            assert!(a.surfaces.contains(&"material:concrete.smooth"));
        }
    }
}
