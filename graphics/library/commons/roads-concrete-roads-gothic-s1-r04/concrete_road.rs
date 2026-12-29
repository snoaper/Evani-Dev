//! Concrete roads, Gothic Hand-Drawn (roads-concrete-roads; Evani.commons
//! column 150): a jointed concrete road as its reference draws one, seen by
//! a player standing on it. The road runs straight from its near end and
//! then swings to the right. Its carriageway is two lanes of cast slabs (a
//! sawn joint across every `slab` metres and one down the middle), each
//! slab its own top over a dark joint bed, so every joint is a real, narrow
//! groove that reads as a thin ink line.
//!
//! The concrete is painted (round 4: pebbled and patched, not clouded):
//! every slab is its own pour in one of three near tones, its top the
//! catalogue's granular stone in the road's cold grey with grains of about
//! 3 cm, each its own shade (worn concrete with its aggregate showing: a
//! pebbled stipple that fades to its mean tone with distance, so the road
//! is as bright far off as at the feet). Over it, painted as thin patches
//! with crisp, ragged, wavering outlines: pale dried scabs in clusters (two
//! or three big ones that overlap, chips round them) and darker damp ones
//! along the joints and the gutter edges. On the tops, as pen work: a
//! stipple of small pits and pale specks, and cracks (corner breaks, two
//! or three wandering cracks a slab, some with a branch, now and then one
//! across a whole slab).
//!
//! Either side: a cast gutter strip, a little lower, damp and holding real
//! puddles (dark, level sheets with blunt ends, a thin pale rim round part
//! of each, a streak of the sky, a glint or two), with cast drain gratings
//! every third slab (a dark pit under raised bars in a frame; the first on
//! the left is near the road's start), a kerb of separate stones over a
//! dark bed (so every gap is an ink line), their arrises chamfered and here
//! and there chipped, their faces hatched, and a verge: a bank rising from
//! the kerb (higher on the left) in soft dark tones, darkest at the kerb's
//! foot, hatched with pen strokes and strewn with clods; thick tufts of
//! thin grass blades (the long ones arch over and droop, the rest are
//! single strokes; most mid or dark, a few pale), thickest along the kerb;
//! rounded boulders by the kerb and smaller ones behind; masses of pale
//! five-lobed ivy leaves, their midribs drawn, by the kerb and hung on the
//! stonework; pale bell flowers nodding on arched stems; fallen leaves
//! (lobed, mid grey over a dark edge) blown onto the road; and the road's
//! own stonework: on the right a shrine pier (a stepped plinth, a shaft
//! with a dark pointed niche, a gabled head and a finial) and a balustrade
//! of capped piers with pointed arches between them under a coping; on the
//! left a ruined wall and its piers, and behind it a ruined arcade of three
//! tall pointed arches; bollards further on. `verge` 0 leaves the road,
//! gutters and kerbs alone (a road laid through a town).
//!
//! The style is in the shapes and the tones: dark ink grooves, strips and
//! marks, pale tops over dark sides, and a cold blue-grey palette taken
//! from the one `color`. In a game without the recipe stage the painted
//! parts draw flat in their tones, as every surfaced part does.
//!
//! Written fresh for Evani.Dev. The cross-section carried along a line in
//! its own frames is the usual road-tool idea (three.js ExtrudeGeometry,
//! spline road generators); the joints follow how jointed plain concrete
//! pavement is laid (a sawn transverse joint, a longitudinal joint between
//! lanes) and its cracks how such slabs fail (corner breaks, transverse
//! cracks, scaling in ragged patches); the wet follows the usual split (a
//! saturated zone that is only darker, and level puddles, lying in the low
//! places); the grass follows the usual blade (a tapering strip along a
//! bent curve, its tuft's blades leaning out from one foot); the ivy is
//! placed where a clinging plant grows (along the kerb's back, over walls'
//! faces, thicker towards their tops).

use evani_procedural::geo::{self, Mesh, MeshBuilder, merge, normalize};
use evani_procedural::surface::{self, Surface, presets};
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
/// A painted part's tone as its material's own colour: the flat parts'
/// tones are multiplied by the look's stone (about 0.4), a painted part's
/// colour is drawn as it is.
const PAINT: f32 = 0.27;
/// The ink of the joints, cracks and pits (linear).
const INK: V3 = [0.008, 0.009, 0.014];
/// The verge's ground in three soft tones and the grass's three tones
/// (linear).
const EARTH: [V3; 3] = [[0.015, 0.017, 0.023], [0.024, 0.027, 0.036], [0.034, 0.038, 0.05]];
const GRASS: [V3; 3] = [[0.014, 0.016, 0.022], [0.1, 0.112, 0.14], [0.17, 0.188, 0.23]];
/// The bell flowers' pale blue, the fallen leaves' pale grey and the ivy's
/// two tones (linear).
const BELL: V3 = [0.22, 0.5, 1.0];
const LEAF: V3 = [0.075, 0.08, 0.094];
const IVY: [V3; 2] = [[0.3, 0.325, 0.39], [0.17, 0.188, 0.235]];
/// The slab tops' height over the ground (the highest: each slab has
/// settled up to `FAULT` lower), the joints' widths (across the road, and
/// the one down its middle) and depth, and the tops' grid at High (m).
pub const TOP: f32 = 0.2;
const FAULT: f32 = 0.006;
const JOINT: f32 = 0.045;
const JOINT_MID: f32 = 0.018;
const JOINT_DEEP: f32 = 0.012;
/// The gutter's width and dip, and the kerb's width, upstand and stone
/// length (m).
const GUTTER: f32 = 0.45;
const DIP: f32 = 0.05;
const KERB: f32 = 0.3;
const KERB_UP: f32 = 0.17;
const KERB_LEN: f32 = 0.92;
/// The share of the road's length that runs straight before the bend.
pub const STRAIGHT: f32 = 0.3;
/// The slabs' three tones (of the road's colour: each slab is its own
/// pour), and the tones of the patches painted on them: the damp ones and
/// the pale, dried scabs.
const TONES: [f32; 3] = [0.69, 0.755, 0.83];
const DAMP: f32 = 0.42;
const SCAB: f32 = 1.17;
/// The size of the grains in the slabs' tops: 0 is 1 a metre, 1 is 200.
const GRAIN: f32 = 0.14;
/// How far apart the gratings are, in slabs.
const DRAINS: u32 = 3;
const UP: V3 = [0.0, 1.0, 0.0];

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
struct Line {
    s: Vec<f32>,
    p: Vec<P2>,
    r: Vec<P2>,
}

impl Line {
    /// Along x, centred on the origin, straight for [`STRAIGHT`] of its
    /// length and then swinging `curve` metres to the right (+z), as
    /// [`bend`] shapes it.
    fn new(length: f32, curve: f32) -> Self {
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

    fn total(&self) -> f32 {
        self.s.last().copied().unwrap_or(0.0)
    }

    /// The point `s` metres along, `across` metres to the right, `y` up.
    fn at(&self, s: f32, across: f32, y: f32) -> V3 {
        let s = s.clamp(0.0, self.total());
        let b = self.s.partition_point(|x| *x <= s).clamp(1, self.s.len() - 1);
        let a = b - 1;
        let k = ((s - self.s[a]) / (self.s[b] - self.s[a]).max(1e-6)).clamp(0.0, 1.0);
        let (rx, rz) = (lerp(self.r[a][0], self.r[b][0], k), lerp(self.r[a][1], self.r[b][1], k));
        let l = rx.hypot(rz).max(1e-6);
        [lerp(self.p[a][0], self.p[b][0], k) + rx / l * across, y, lerp(self.p[a][1], self.p[b][1], k) + rz / l * across]
    }

    /// The heading at `s` (the yaw for [`sh::place`]).
    fn yaw(&self, s: f32) -> f32 {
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

/// A length of a section carried along the line from `s0` to `s1`: the
/// open outline `prof` (metres out from the centre line, up), on the side
/// `side` (1 right, -1 left), its two ends lifted by `lift`, its ends
/// capped. The faces listed in `tops` go to `top`, the rest and the caps
/// to `rest`.
#[allow(clippy::too_many_arguments)]
fn length_of(line: &Line, side: f32, s0: f32, s1: f32, prof: &[P2], lift: [f32; 2], tops: &[usize], top: &mut MeshBuilder, rest: &mut MeshBuilder) {
    let a: Vec<V3> = prof.iter().map(|p| line.at(s0, side * p[0], p[1] + lift[0])).collect();
    let c: Vec<V3> = prof.iter().map(|p| line.at(s1, side * p[0], p[1] + lift[1])).collect();
    let n = (a.len() + c.len()) as f32;
    let mut mid = [0.0; 3];
    for p in a.iter().chain(&c) {
        mid = [mid[0] + p[0] / n, mid[1] + p[1] / n, mid[2] + p[2] / n];
    }
    for i in 0..prof.len().saturating_sub(1) {
        let b = if tops.contains(&i) { &mut *top } else { &mut *rest };
        face(b, &[a[i], a[i + 1], c[i + 1], c[i]], mid);
    }
    face(rest, &a, mid);
    face(rest, &c, mid);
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

/// A ragged patch painted on slab `k`'s top, `y` up: a fan round `at`
/// (along, across) out to an outline of `n` points, `r` its reach (`long`
/// times that along `turn`), lobed and wavering, kept on the slab.
#[allow(clippy::too_many_arguments)]
fn patch(b: &mut MeshBuilder, line: &Line, k: &Slab, at: P2, r: f32, long: f32, turn: f32, n: u32, y: f32, seed: u32, id: u32) {
    let q = |j: u32, a: f32, c: f32| sh::range(seed ^ 0x7a7c, id, j, a, c);
    let keep = |p: P2| [p[0].clamp(k.s[0] + 0.004, k.s[1] - 0.004), p[1].clamp(k.x[0] + 0.004, k.x[1] - 0.004)];
    let (l1, p1, l2, p2) = (2.0 + q(61, 0.0, 2.0).floor(), q(62, 0.0, sh::TAU), 4.0 + q(63, 0.0, 3.0).floor(), q(64, 0.0, sh::TAU));
    let (tc, ts) = (turn.cos(), turn.sin());
    let c = keep(at);
    let base = b.vertex(line.at(c[0], c[1], y), UP);
    for i in 0..n {
        let a = (i as f32 + q(i, -0.25, 0.25)) / n as f32 * sh::TAU;
        let rad = r * (0.7 + 0.17 * (a * l1 + p1).sin() + 0.1 * (a * l2 + p2).sin() + q(40 + i, -0.08, 0.08));
        let (ds, dx) = (a.cos() * rad * long, a.sin() * rad);
        let p = keep([c[0] + ds * tc - dx * ts, c[1] + ds * ts + dx * tc]);
        b.vertex(line.at(p[0], p[1], y), UP);
    }
    for i in 0..n {
        b.tri(base, base + 1 + i, base + 1 + (i + 1) % n);
    }
}

/// A slab's painted patches: pale, dried scabs in clusters (two or three
/// big ragged ones that overlap, chips scattered round them) and damp ones
/// along its joints and its gutter edge (long, with drips beside them),
/// the scabs over the damp.
fn patches(pale: &mut MeshBuilder, damp: &mut MeshBuilder, line: &Line, k: &Slab, seed: u32, d: f32) {
    let r = |n: u32, a: f32, c: f32| sh::range(seed ^ 0xf1a4, k.id, n, a, c);
    let (s0, s1, x0, x1) = (k.s[0], k.s[1], k.x[0], k.x[1]);
    if s1 - s0 < 1.0 || x1 - x0 < 1.0 {
        return;
    }
    // The slab's gutter edge, its middle-joint edge and the way in from
    // the gutter.
    let (outer, inner, inward) = if x0 < 0.0 { (x0, x1, 1.0) } else { (x1, x0, -1.0) };
    let (yd, yp) = (k.y + 0.002, k.y + 0.004);
    for c in 0..((2.0 + r(2, 0.0, 1.6)) * d).round() as u32 {
        let o = 500 + c * 30;
        let which = r(o, 0.0, 1.0);
        let (at, turn) = if which < 0.36 {
            ([r(o + 1, s0, s1), outer + inward * r(o + 2, 0.0, 0.3)], 0.0)
        } else if which < 0.62 {
            ([r(o + 1, s0, s1), inner - inward * r(o + 2, 0.0, 0.22)], 0.0)
        } else if which < 0.86 {
            ([if r(o + 3, 0.0, 1.0) < 0.5 { s0 + r(o + 2, 0.0, 0.25) } else { s1 - r(o + 2, 0.0, 0.25) }, r(o + 1, x0, x1)], sh::PI * 0.5)
        } else {
            ([r(o + 1, s0 + 0.3, s1 - 0.3), r(o + 2, x0 + 0.3, x1 - 0.3)], r(o + 3, 0.0, sh::PI))
        };
        let (tc, ts) = (turn.cos(), turn.sin());
        for g in 0..2u32 {
            let along = r(o + 4 + g, -0.5, 0.5);
            let p = [at[0] + along * tc, at[1] + along * ts];
            patch(damp, line, k, p, r(o + 6 + g, 0.14, 0.34), r(o + 8 + g, 1.6, 3.0), turn + r(o + 10 + g, -0.2, 0.2), 11 + r(o + 12 + g, 0.0, 4.0) as u32, yd, seed, k.id * 256 + 128 + c * 16 + g);
        }
        for g in 0..(2.0 + r(o + 14, 0.0, 3.0)) as u32 {
            let (along, off) = (r(o + 15 + g, -1.0, 1.0), r(o + 20 + g, -0.4, 0.4));
            let p = [at[0] + along * tc - off * ts, at[1] + along * ts + off * tc];
            patch(damp, line, k, p, r(o + 25 + g, 0.025, 0.08), 1.4, turn, 5, yd, seed, k.id * 256 + 128 + c * 16 + 4 + g);
        }
    }
    for c in 0..((4.0 + r(1, 0.0, 2.0)) * d).round() as u32 {
        let o = 100 + c * 40;
        let at = [r(o, s0 + 0.2, s1 - 0.2), r(o + 1, x0 + 0.2, x1 - 0.2)];
        for g in 0..2 + u32::from(r(o + 2, 0.0, 1.0) < 0.5) {
            let p = [at[0] + r(o + 3 + g, -0.4, 0.4), at[1] + r(o + 6 + g, -0.3, 0.3)];
            patch(pale, line, k, p, r(o + 9 + g, 0.26, 0.6), r(o + 12 + g, 0.9, 1.7), r(o + 15 + g, 0.0, sh::PI), 14 + r(o + 18 + g, 0.0, 6.0) as u32, yp, seed, k.id * 256 + c * 16 + g);
        }
        for g in 0..(3.0 + r(o + 21, 0.0, 4.0)) as u32 {
            let (a, dist) = (r(o + 22 + g, 0.0, sh::TAU), r(o + 29 + g, 0.3, 0.95));
            patch(pale, line, k, [at[0] + a.cos() * dist, at[1] + a.sin() * dist * 0.8], r(o + 33 + g, 0.03, 0.1), 1.3, a, 5, yp, seed, k.id * 256 + c * 16 + 4 + g);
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
    let y = top + 0.006;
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
    flat(b, &[p(0.0, long), p(2.6, 0.6), p(3.7, 0.6)]);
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
        crack(b, line, &pts, k.y, 0.013, true);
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
        crack(b, line, &pts, k.y, r(o + 9, 0.012, 0.02), false);
        crack(b, line, &branch, k.y, 0.009, false);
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
        crack(b, line, &pts, k.y, 0.012, true);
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
    TOP - DIP + KERB_UP - 0.04 + rise * t * t * (3.0 - 2.0 * t) * (0.75 + 1.1 * n).max(0.2) + 0.1 * lump * (u / 0.6).min(1.0)
}

/// What stands on the verges: their ground in three tones and the clods
/// on it, the grass in three, the boulders, the ivy's
/// leaves in two tones, the bell flowers, the pen strokes on the bank, and
/// the stonework's bodies and caps.
#[derive(Default)]
struct Verge {
    earth: [Mesh; 3],
    clod: MeshBuilder,
    grass: [MeshBuilder; 3],
    rock: Mesh,
    ivy: [MeshBuilder; 2],
    bells: MeshBuilder,
    ink: MeshBuilder,
    stone: [MeshBuilder; 2],
}

/// A grass blade: a tapering strip, `w` its half width at the foot, bent
/// along a curve that rises `h`, leans `lean` out along `yaw` and droops by
/// `droop` of its height at the tip, in `segs` lengths. Every vertex takes
/// the normal `n` (the ground's, turned a little to the road): the blade is
/// shaded as the ground it grows from, and each length shows the side that
/// faces up and to the road.
#[allow(clippy::too_many_arguments)]
fn blade(b: &mut MeshBuilder, foot: V3, yaw: f32, w: f32, h: f32, lean: f32, droop: f32, segs: u32, n: V3) {
    let (c, s) = (yaw.cos(), yaw.sin());
    let knee = [foot[0] + s * lean * 0.25, foot[1] + h * 1.05, foot[2] + c * lean * 0.25];
    let tip = [foot[0] + s * lean, foot[1] + h * (1.0 - droop), foot[2] + c * lean];
    let segs = segs.max(1);
    let base = b.mesh.vertices.len() as u32;
    for i in 0..segs {
        let t = i as f32 / segs as f32;
        let (u, half) = (1.0 - t, w * (1.0 - 0.7 * t * t));
        let p: V3 = std::array::from_fn(|a| u * u * foot[a] + 2.0 * u * t * knee[a] + t * t * tip[a]);
        b.vertex([p[0] - c * half, p[1], p[2] + s * half], n);
        b.vertex([p[0] + c * half, p[1], p[2] - s * half], n);
    }
    let end = b.vertex(tip, n);
    for i in 0..segs - 1 {
        let a = base + i * 2;
        b.quad(a, a + 1, a + 3, a + 2);
    }
    let a = base + (segs - 1) * 2;
    b.tri(a, a + 1, end);
}

/// A short grass blade: one thin triangle from a foot `w` either side to
/// its tip `h` up, leaning `lean` out along `yaw`, shaded as [`blade`].
fn spike(b: &mut MeshBuilder, foot: V3, yaw: f32, w: f32, h: f32, lean: f32, n: V3) {
    let (c, s) = (yaw.cos(), yaw.sin());
    let base = b.vertex([foot[0] - c * w, foot[1], foot[2] + s * w], n);
    b.vertex([foot[0] + c * w, foot[1], foot[2] - s * w], n);
    b.vertex([foot[0] + s * lean, foot[1] + h, foot[2] + c * lean], n);
    b.tri(base, base + 1, base + 2);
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
            flat(pale, &[line.at(a[0], a[1], y + 0.001), line.at(e[0], e[1], y + 0.001), line.at(e1[0], e1[1], y + 0.001), line.at(a1[0], a1[1], y + 0.001)]);
        }
    }
    // The sky's streak: a thin pale sliver along the sheet.
    let (g, l, t) = ([at[0] + r(44, -0.3, 0.3) * long, at[1] + r(45, -0.35, 0.35) * wide], r(46, 0.2, 0.45) * long, 0.004);
    flat(pale, &[line.at(g[0] - l, g[1], y + 0.002), line.at(g[0], g[1] - t, y + 0.002), line.at(g[0] + l, g[1], y + 0.002), line.at(g[0], g[1] + t, y + 0.002)]);
    if r(40, 0.0, 1.0) < 0.34 {
        let g = [at[0] + r(41, -0.5, 0.5) * long, at[1] + r(42, -0.3, 0.3) * wide];
        let (l, t) = (r(43, 0.03, 0.055), 0.004);
        flat(pale, &[line.at(g[0] - l, g[1] - t, y + 0.002), line.at(g[0] + l, g[1] - t, y + 0.002), line.at(g[0] + l, g[1] + t, y + 0.002), line.at(g[0] - l, g[1] + t, y + 0.002)]);
        flat(pale, &[line.at(g[0] - t, g[1] - l * 0.6, y + 0.002), line.at(g[0] + t, g[1] - l * 0.6, y + 0.002), line.at(g[0] + t, g[1] + l * 0.6, y + 0.002), line.at(g[0] - t, g[1] + l * 0.6, y + 0.002)]);
    }
}

/// A box on the road's frame: centred `s` along and `x` across, `hs` and
/// `hx` its half sizes, from `y0` up to `y1`. Its top goes to `top`, its
/// four sides to `body`.
#[allow(clippy::too_many_arguments)]
fn boxed(line: &Line, s: f32, x: f32, hs: f32, hx: f32, y0: f32, y1: f32, top: &mut MeshBuilder, body: &mut MeshBuilder) {
    let c = |y: f32| [line.at(s - hs, x - hx, y), line.at(s + hs, x - hx, y), line.at(s + hs, x + hx, y), line.at(s - hs, x + hx, y)];
    let (lo, hi) = (c(y0), c(y1));
    let mid = line.at(s, x, (y0 + y1) * 0.5);
    for i in 0..4 {
        let j = (i + 1) % 4;
        face(body, &[lo[i], lo[j], hi[j], hi[i]], mid);
    }
    face(top, &hi, mid);
}

/// A pier: a square shaft `w` across and `h` tall from `y0`, under a neck
/// band, a capstone and a pointed cap `spire` tall (0: a broken top, no
/// cap).
#[allow(clippy::too_many_arguments)]
fn pier(line: &Line, s: f32, x: f32, w: f32, y0: f32, h: f32, spire: f32, cap: &mut MeshBuilder, body: &mut MeshBuilder) {
    let hw = w * 0.5;
    if spire <= 0.0 {
        boxed(line, s, x, hw, hw, y0, y0 + h, cap, body);
        return;
    }
    let mut hidden = MeshBuilder::new();
    boxed(line, s, x, hw, hw, y0, y0 + h, &mut hidden, body);
    // The neck band, its ledge pale.
    boxed(line, s, x, hw + 0.02, hw + 0.02, y0 + h - 0.13, y0 + h - 0.07, cap, body);
    let (cw, ct) = (hw + 0.055, y0 + h + 0.08);
    let mut stone = MeshBuilder::new();
    boxed(line, s, x, cw, cw, y0 + h, ct, &mut hidden, &mut stone);
    merge(&mut cap.mesh, &stone.finish());
    let base = [line.at(s - cw, x - cw, ct), line.at(s + cw, x - cw, ct), line.at(s + cw, x + cw, ct), line.at(s - cw, x + cw, ct)];
    let (tip, mid) = (line.at(s, x, ct + spire), line.at(s, x, ct));
    for i in 0..4 {
        face(cap, &[base[i], base[(i + 1) % 4], tip], mid);
    }
}

/// A wall along the road pierced by pointed arches: from `s0` along, its
/// middle `x` across, `bays` bays each `size[0]` long with an opening
/// `size[1]` wide that springs `size[2]` over the foot `y0` and rises
/// `size[3]` more to its point (an arc struck from the other spring), the
/// wall `size[4]` tall and `size[5]` deep. Each half arch in `n` lengths.
/// Its faces go to `body`, its top to `cap`.
#[allow(clippy::too_many_arguments)]
fn arcade(line: &Line, s0: f32, x: f32, bays: u32, size: [f32; 6], y0: f32, n: u32, cap: &mut MeshBuilder, body: &mut MeshBuilder) {
    let [bay, open, spring, rise, top, thick] = size;
    let (pl, half) = ((bay - open) * 0.5, thick * 0.5);
    let third = sh::PI / 3.0;
    let arc = |i: u32| -> P2 {
        let phi = i as f32 / n as f32 * third;
        [open * (1.0 - phi.cos()), spring + rise * phi.sin() / third.sin()]
    };
    for b in 0..bays {
        let a0 = s0 + b as f32 * bay;
        // Each half of the bay, from its own edge in to the arch's point.
        for (edge, dir) in [(a0, 1.0f32), (a0 + bay, -1.0)] {
            let at = |dd: f32, y: f32, z: f32| line.at(edge + dir * dd, x + z, y0 + y);
            let heart = at(pl * 0.5, spring * 0.5, 0.0);
            for z in [-half, half] {
                face(body, &[at(0.0, 0.0, z), at(pl, 0.0, z), at(pl, spring, z), at(0.0, spring, z)], heart);
                let corner = at(0.0, top, z);
                let mut prev = at(0.0, spring, z);
                for i in 0..=n {
                    let p = arc(i);
                    let cur = at(pl + p[0], p[1], z);
                    face(body, &[corner, prev, cur], heart);
                    prev = cur;
                }
                face(body, &[corner, prev, at(bay * 0.5, top, z)], heart);
            }
            // The opening's jamb and the arch's underside.
            let inner = at(0.0, top, 0.0);
            face(body, &[at(pl, 0.0, -half), at(pl, 0.0, half), at(pl, spring, half), at(pl, spring, -half)], inner);
            for i in 0..n {
                let (p, q) = (arc(i), arc(i + 1));
                face(body, &[at(pl + p[0], p[1], -half), at(pl + p[0], p[1], half), at(pl + q[0], q[1], half), at(pl + q[0], q[1], -half)], inner);
            }
            face(cap, &[at(0.0, top, -half), at(0.0, top, half), at(bay * 0.5, top, half), at(bay * 0.5, top, -half)], heart);
        }
    }
    let end = s0 + bays as f32 * bay;
    let mid = line.at((s0 + end) * 0.5, x, y0 + top * 0.5);
    for s in [s0, end] {
        face(body, &[line.at(s, x - half, y0), line.at(s, x + half, y0), line.at(s, x + half, y0 + top), line.at(s, x - half, y0 + top)], mid);
    }
}

/// The shrine pier at `s` along and `x` across, the road to its `toward`
/// side (-1 or 1 across): a stepped plinth, a shaft with a dark pointed
/// niche over a pale sill on its road side, a gabled head (its ridge
/// across the road, so the gable faces it) and a finial.
#[allow(clippy::too_many_arguments)]
fn shrine(line: &Line, s: f32, x: f32, toward: f32, y0: f32, cap: &mut MeshBuilder, body: &mut MeshBuilder, ink: &mut MeshBuilder) {
    let mut hidden = MeshBuilder::new();
    boxed(line, s, x, 0.46, 0.46, y0, y0 + 0.4, cap, body);
    boxed(line, s, x, 0.36, 0.36, y0 + 0.4, y0 + 0.58, cap, body);
    let (hw, y1, y2) = (0.26, y0 + 0.58, y0 + 2.0);
    boxed(line, s, x, hw, hw, y1, y2, &mut hidden, body);
    // The niche: a pointed arch, drawn dark just proud of the shaft's face.
    let (zf, sill, nw, spring, rise) = (x + toward * (hw + 0.006), y1 + 0.34, 0.3, 0.52, 0.3);
    let third = sh::PI / 3.0;
    let arc = |i: u32, dir: f32| {
        let phi = i as f32 / 3.0 * third;
        line.at(s - dir * nw * (0.5 - (1.0 - phi.cos())), zf, sill + spring + rise * phi.sin() / third.sin())
    };
    let mut rim = vec![line.at(s - nw * 0.5, zf, sill)];
    rim.extend((0..=3).map(|i| arc(i, 1.0)));
    rim.extend((0..3).rev().map(|i| arc(i, -1.0)));
    rim.push(line.at(s + nw * 0.5, zf, sill));
    let (foot, heart) = (line.at(s, zf, sill), line.at(s, x, sill + 0.3));
    for w in rim.windows(2) {
        face(ink, &[foot, w[0], w[1]], heart);
    }
    let mut ledge = MeshBuilder::new();
    boxed(line, s, x + toward * (hw + 0.03), 0.2, 0.04, sill - 0.06, sill, &mut ledge, cap);
    merge(&mut cap.mesh, &ledge.finish());
    // The gabled head: two slopes up to a ridge across the road, a gable
    // either end, and the eaves' underside.
    let (he, yr) = (hw + 0.08, y2 + 0.44);
    let heart = line.at(s, x, y2 + 0.1);
    for dir in [-1.0f32, 1.0] {
        face(cap, &[line.at(s + dir * he, x - he, y2), line.at(s + dir * he, x + he, y2), line.at(s, x + he, yr), line.at(s, x - he, yr)], heart);
        face(body, &[line.at(s - he, x + dir * he, y2), line.at(s + he, x + dir * he, y2), line.at(s, x + dir * he, yr)], heart);
    }
    face(body, &[line.at(s - he, x - he, y2), line.at(s + he, x - he, y2), line.at(s + he, x + he, y2), line.at(s - he, x + he, y2)], line.at(s, x, y2 + 0.2));
    // The finial: a thin spire on the ridge's middle.
    let (fw, f0) = (0.055, yr - 0.06);
    let base = [line.at(s - fw, x - fw, f0), line.at(s + fw, x - fw, f0), line.at(s + fw, x + fw, f0), line.at(s - fw, x + fw, f0)];
    let (tip, mid) = (line.at(s, x, yr + 0.55), line.at(s, x, f0));
    for i in 0..4 {
        face(cap, &[base[i], base[(i + 1) % 4], tip], mid);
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

/// An ivy leaf at `at`, leaning `tilt` (radians) from facing straight up
/// towards the level direction `to`, turned by `turn` in its own plane
/// (0: its mid lobe down the lean), its midrib drawn in ink.
#[allow(clippy::too_many_arguments)]
fn ivy_on(ivy: &mut MeshBuilder, ink: &mut MeshBuilder, at: V3, to: V3, tilt: f32, turn: f32, size: f32) {
    let nrm = normalize([to[0] * tilt.sin(), tilt.cos(), to[2] * tilt.sin()]);
    let h = [-to[2], 0.0, to[0]];
    let e = cross(nrm, h);
    let ax: V3 = std::array::from_fn(|a| e[a] * turn.cos() + h[a] * turn.sin());
    ivy_leaf(ivy, at, nrm, ax, size);
    let bx = cross(nrm, ax);
    let p = |along: f32, across: f32| -> V3 { std::array::from_fn(|a| at[a] + (ax[a] * along + bx[a] * across) * size + nrm[a] * 0.004) };
    let base = ink.vertex(p(-0.12, -0.035), nrm);
    ink.vertex(p(-0.12, 0.035), nrm);
    ink.vertex(p(0.95, 0.0), nrm);
    ink.tri(base, base + 1, base + 2);
}

/// Ivy hung on a wall's road face: `count` leaves between `s[0]` and
/// `s[1]` along and `y[0]` and `y[1]` up (more of them towards the top), on
/// the face `x` across, turned to the road (`toward`: -1 or 1 across), their
/// tips down.
#[allow(clippy::too_many_arguments)]
fn drape(ivy: &mut [MeshBuilder; 2], ink: &mut MeshBuilder, line: &Line, s: P2, x: f32, y: P2, toward: f32, count: u32, seed: u32) {
    for k in 0..count {
        let q = |j: u32, a: f32, c: f32| sh::range(seed ^ 0xd4a9, k, j, a, c);
        let (ls, ly) = (q(1, s[0], s[1]), lerp(y[1], y[0], q(2, 0.0, 1.0).powf(1.7)));
        let at = line.at(ls, x + toward * q(3, 0.03, 0.09), ly);
        let road = line.at(ls, x + toward, ly);
        let to = normalize([road[0] - at[0], 0.0, road[2] - at[2]]);
        let [pale, shade] = &mut *ivy;
        ivy_on(if q(6, 0.0, 1.0) < 0.62 { pale } else { shade }, ink, at, to, q(4, 1.05, 1.4), q(5, -0.8, 0.8), q(7, 0.1, 0.18));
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
    let us: Vec<f32> = [0.0, 0.04, 0.1, 0.19, 0.3, 0.44, 0.62, 0.8, 1.0].iter().map(|t| t * width).collect();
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
    for i in 0..(total * 4.5 * d) as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x57a0, i, k, a, c);
        let (s, u, l) = (r(1, 0.3, total - 0.3), 0.03 + (width.min(3.5) - 0.3).max(0.1) * r(2, 0.0, 1.0).powf(1.8), r(3, 0.08, 0.26));
        let (ds, du, w) = (l * r(4, -0.5, 0.7), l * 0.8, r(5, 0.01, 0.018));
        let y = |s: f32, u: f32| surf(s, u) + 0.02;
        flat(&mut out.ink, &[line.at(s, side * (from + u), y(s, u)), line.at(s + w, side * (from + u), y(s + w, u)), line.at(s + ds, side * (from + u + du), y(s + ds, u + du))]);
    }
    // Clods and small stones on the bank: low three-sided lumps.
    for i in 0..(total * 1.3 * d) as u32 {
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
    // Grass: a fringe of tall, thick tufts along the kerb's back (three to
    // a metre) and shorter tufts scattered over the bank behind. Each tuft
    // is many thin blades leaning out all round from its foot: one in three
    // of the long ones arches over and droops, the rest are single thin
    // strokes; most are mid or dark, a few pale. A tuft is blown a little
    // its own way.
    let fringe = (total * 3.2 * d) as u32;
    let tufts = fringe + (total * width * 0.3 * d) as u32;
    for i in 0..tufts {
        let r = |k: u32, a: f32, c: f32| sh::range(seed, i, k, a, c);
        let by_kerb = i < fringe;
        let (s, u) = if by_kerb { ((i as f32 + r(1, 0.0, 1.0)) / fringe as f32 * total, r(2, 0.03, 0.5).min(width)) } else { (r(1, 0.0, total), 0.3 + (width - 0.3).max(0.0) * r(2, 0.0, 1.0).powf(1.6)) };
        let foot = line.at(s, side * (from + u), surf(s, u) - 0.02);
        let tall = if by_kerb { r(3, 0.3, 0.7) } else { r(3, 0.16, 0.45) } + if r(8, 0.0, 1.0) < 0.12 { r(9, 0.1, 0.25) } else { 0.0 };
        let (wind, blown) = (r(10, 0.0, sh::TAU), r(11, 0.0, 0.45));
        let blades = if by_kerb { 14 + r(5, 0.0, 6.0) as u32 } else { 10 + r(5, 0.0, 5.0) as u32 };
        // The shading normal: the ground's, turned to the road.
        let road = line.at(s, 0.0, foot[1]);
        let to = normalize([road[0] - foot[0], 0.0, road[2] - foot[2]]);
        let n = normalize([to[0] * 0.45, 1.0, to[2] * 0.45]);
        for k in 0..blades {
            let q = |j: u32, a: f32, c: f32| sh::range(seed ^ 0x6b, i * 32 + k, j, a, c);
            let own = (k as f32 + q(1, 0.0, 1.0)) / blades as f32 * sh::TAU;
            let yaw = own + (wind - own) * blown;
            let h = tall * q(2, 0.4, 1.15);
            let at = [foot[0] + q(3, -0.09, 0.09), foot[1], foot[2] + q(4, -0.09, 0.09)];
            let which = q(5, 0.0, 1.0);
            let g = if which < 0.3 { 0 } else if which < 0.87 { 1 } else { 2 };
            let (w, lean) = (q(6, 0.008, 0.014) * (0.7 + h), h * q(7, 0.35, 1.2));
            if k % 2 == 0 && h > 0.28 {
                blade(&mut out.grass[g], at, yaw, w, h, lean, q(8, 0.25, 0.7), 2, n);
            } else {
                spike(&mut out.grass[g], at, yaw, w, h, lean * 0.6, n);
            }
        }
    }
    // The stonework's stretch (the balustrade on the right, the ruined
    // wall on the left): boulders keep behind it.
    let works = (12.5, 36.0);
    // Boulders sunk into the bank, rounded: big ones by the kerb, smaller
    // ones behind.
    let rocks = (total / 5.5).ceil() as u32;
    for i in 0..rocks {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x40c, i, k, a, c);
        let big = r(7, 0.0, 1.0) < 0.42;
        let size = if big { r(3, 1.1, 2.3) } else { r(3, 0.45, 1.0) };
        let s = (i as f32 + r(1, 0.1, 0.9)) / rocks as f32 * total;
        let mut u = if big { size * 0.5 + r(2, 0.2, 1.5) } else { r(2, 0.5, (width * 0.8).max(0.6)) };
        if (works.0 - 1.5..works.1 + 1.5).contains(&s) {
            u += 1.1;
        }
        if u + size * 0.45 > width {
            continue;
        }
        let m = if big {
            sh::rock([size, size * r(4, 0.55, 0.8), size * r(5, 0.7, 1.0)], seed.wrapping_add(i * 31), 0.55, false)
        } else {
            sh::blob([size * 0.5, size * 0.32, size * r(5, 0.36, 0.48)], [0.0, size * 0.3, 0.0], 0.7, seed.wrapping_add(i * 31), 1)
        };
        let at = line.at(s, side * (from + u), (ground(s, u) - size * 0.14).max(0.03));
        merge(&mut out.rock, &sh::place(&m, 1.0, r(6, 0.0, sh::TAU), 0.0, at));
    }
    // Ivy: masses of broad five-lobed leaves near the kerb, each leaf
    // turned up and towards the road.
    for i in 0..(total / 3.8 * d).ceil() as u32 {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x1f7, i, k, a, c);
        let (s, u, rad) = (r(1, 0.5, total - 0.5), r(2, 0.15, 2.2).min(width * 0.9), r(4, 0.25, 0.6));
        for k in 0..6 + r(3, 0.0, 6.0) as u32 {
            let q = |j: u32, a: f32, c: f32| sh::range(seed ^ 0x9d3, i * 16 + k, j, a, c);
            let (a, dist) = (q(1, 0.0, sh::TAU), rad * q(2, 0.1, 1.0));
            let (ls, lu) = (s + a.cos() * dist, (u + a.sin() * dist).max(0.06));
            let at = line.at(ls, side * (from + lu), surf(ls, lu) + q(3, 0.08, 0.34));
            let road = line.at(ls, 0.0, at[1]);
            let to = normalize([road[0] - at[0], 0.0, road[2] - at[2]]);
            let [pale, shade] = &mut out.ivy;
            ivy_on(if q(6, 0.0, 1.0) < 0.62 { pale } else { shade }, &mut out.ink, at, to, q(4, 0.35, 1.05), q(5, 0.0, sh::TAU), q(7, 0.11, 0.19));
        }
    }
    // Bell flowers near the kerb, two or three to a clump: each an arched
    // stem with a bell nodding from its tip (a shoulder, then a flared rim).
    let flowers = (total / 4.2).ceil() as u32;
    for i in 0..flowers {
        let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0xbe11, i, k, a, c);
        let (s, u) = (r(1, 0.0, total), r(2, 0.12, (width * 0.35).max(0.2)));
        for k in 0..2 + u32::from(r(5, 0.0, 1.0) < 0.5) {
            let q = |j: u32, a: f32, c: f32| sh::range(seed ^ 0xbe12, i * 8 + k, j, a, c);
            let (fs, fu) = (s + q(1, -0.14, 0.14), (u + q(2, -0.1, 0.1)).max(0.05));
            let foot = line.at(fs, side * (from + fu), surf(fs, fu));
            let (yaw, h) = (q(3, 0.0, sh::TAU), q(4, 0.34, 0.6));
            let (lean, droop) = (h * 0.45, 0.2);
            blade(&mut out.grass[1], foot, yaw, 0.005, h, lean, droop, 3, UP);
            let top = [foot[0] + yaw.sin() * lean, foot[1] + h * (1.0 - droop), foot[2] + yaw.cos() * lean];
            let ring = |rad: f32, drop: f32| -> Vec<V3> {
                (0..4)
                    .map(|n| {
                        let a = n as f32 * sh::PI * 0.5 + yaw;
                        [top[0] + a.cos() * rad, top[1] - drop, top[2] + a.sin() * rad]
                    })
                    .collect()
            };
            let (neck, rim) = (ring(0.03, 0.035), ring(0.058, 0.12));
            let inside = [top[0], top[1] - 0.07, top[2]];
            for n in 0..4 {
                let m = (n + 1) % 4;
                face(&mut out.bells, &[top, neck[n], neck[m]], inside);
                face(&mut out.bells, &[neck[n], rim[n], rim[m], neck[m]], inside);
            }
        }
    }
    // The road's stonework, where the verge has room and the road reaches.
    if width < 2.0 {
        return;
    }
    let [cap, body] = &mut out.stone;
    let x = |u: f32| side * (from + u);
    let foot = |s: f32, u: f32| (ground(s, u) - 0.06).max(0.0);
    if side > 0.0 {
        // A shrine pier with ivy on it, then a balustrade: capped piers
        // every 3 m, between them a low wall pierced by four pointed
        // arches under a coping.
        if total > 17.0 && width > 3.2 {
            let (s, u) = (12.0, 1.7);
            let y = foot(s, u);
            shrine(line, s, x(u), -side, y, cap, body, &mut out.ink);
            drape(&mut out.ivy, &mut out.ink, line, [s - 0.45, s + 0.45], x(u - 0.46), [y + 0.05, y + 0.6], -side, (7.0 * d) as u32, seed ^ 0x51);
        }
        let u = 0.36;
        let mut s = works.0 + 1.0;
        while s + 3.0 < works.1.min(total - 1.0) {
            let y = foot(s + 1.5, u);
            pier(line, s, x(u), 0.3, y, 1.0, 0.16, cap, body);
            arcade(line, s + 0.15, x(u), 4, [0.675, 0.44, 0.34, 0.24, 0.72, 0.14], y, 3, cap, body);
            let mut coping = MeshBuilder::new();
            boxed(line, s + 1.5, x(u), 1.36, 0.1, y + 0.72, y + 0.81, &mut coping, cap);
            merge(&mut cap.mesh, &coping.finish());
            s += 3.0;
        }
        if s < total - 1.0 && s > works.0 + 1.5 {
            pier(line, s, x(u), 0.3, foot(s, u), 1.0, 0.16, cap, body);
        }
    } else {
        // A ruined wall behind the kerb, its courses broken down to
        // different heights, between two piers, ivy over it; behind it on
        // the bank a ruined arcade of three tall pointed arches and a
        // broken pier.
        let u = 0.6;
        let mut s = works.0 + 3.0;
        let mut i = 0u32;
        if s + 2.0 < total {
            pier(line, s - 0.95, x(u), 0.5, foot(s - 0.95, u), 1.5, 0.3, cap, body);
        }
        while s + 1.3 < (works.1 - 1.0).min(total - 1.0) {
            let h = 0.4 + 0.8 * noise::value2(i as f32 * 0.9, 3.3, seed ^ 0x3a11);
            if sh::range(seed ^ 0x3a12, i, 1, 0.0, 1.0) > 0.14 {
                boxed(line, s, x(u), 0.59, 0.2, foot(s, u), foot(s, u) + h, cap, body);
                if i.is_multiple_of(2) {
                    drape(&mut out.ivy, &mut out.ink, line, [s - 0.5, s + 0.5], x(u - 0.2), [foot(s, u) + 0.1, foot(s, u) + h], -side, (5.0 * d) as u32, seed ^ (0x60 + i));
                }
            }
            s += 1.2;
            i += 1;
        }
        if s + 1.0 < total && i > 0 {
            pier(line, s + 0.2, x(u), 0.5, foot(s + 0.2, u), 1.2, 0.0, cap, body);
        }
        if total > 30.0 && width > 3.4 {
            let (s0, au) = (14.5, 2.6);
            let y = foot(s0 + 2.25, au);
            arcade(line, s0, x(au), 3, [1.5, 1.0, 1.75, 0.85, 2.95, 0.42], y, 4, cap, body);
            drape(&mut out.ivy, &mut out.ink, line, [s0, s0 + 4.5], x(au - 0.21), [y + 1.2, y + 2.95], -side, (16.0 * d) as u32, seed ^ 0x52);
            pier(line, s0 + 5.6, x(au + 0.1), 0.6, foot(s0 + 5.6, au), 2.2, 0.0, cap, body);
        }
    }
    // Bollards at the kerb's back, further on.
    let mut s = 44.0 + if side < 0.0 { 0.0 } else { 4.5 };
    while s < total - 2.0 {
        pier(line, s, x(0.2), 0.24, foot(s, 0.2), 0.62, 0.12, cap, body);
        s += 9.0;
    }
}

fn done(b: MeshBuilder) -> Mesh {
    let mut m = b.finish();
    sh::fix_winding(&mut m);
    m
}

/// The slabs' tops in the tone `rgb`: worn cast concrete with its
/// aggregate showing, as a pen stipples it: the catalogue's granular stone
/// with grains of about 3 cm, each its own shade (a pebbled grain that
/// fades to its mean with distance), over a faint, soft drift of tone;
/// `wet` of the way to soaked (darker, with small firm-edged damp spots).
fn pebbled(rgb: V3, wet: f32, seed: u32) -> Surface {
    let a = tint(rgb, PAINT);
    let s = presets::ROCK_BASALT
        .tint(a)
        .set_colour(1, [a[0] * 0.8, a[1] * 0.8, a[2] * 0.81])
        .extras(0)
        .number(0, 0.95)
        .number(1, 0.0)
        .number(3, GRAIN)
        .number(4, 0.0)
        .number(5, 0.0)
        .seed(seed)
        .scale(1.0);
    if wet > 0.0 { s.condition("wet", wet) } else { s }
}

/// The kerbs' and gutters' cast concrete in the tone `rgb`: the
/// catalogue's layered concrete, aged and exposed, with its cast-piece
/// layers on (a fine mottle and a sandy grain, pores and blowholes, and
/// soft cloudy patches kept faint: their two tones close to the concrete's
/// own), `dark` of them dark, `wet` of the way to soaked.
fn concrete(rgb: V3, dark: f32, wet: f32, seed: u32) -> Surface {
    let a = tint(rgb, PAINT);
    let s = surface::concrete_preset(presets::CONCRETE_SMOOTH, 2)
        .tint(a)
        .extras(32)
        .set_colour(1, [a[0] * 0.74, a[1] * 0.75, a[2] * 0.77])
        .set_colour(2, [a[0] * 1.28, a[1] * 1.28, a[2] * 1.27])
        .number(0, 1.0)
        .number(1, 0.1)
        .number(2, 0.5)
        .number(5, 0.6)
        .number(6, 0.3)
        .number(7, 0.4)
        .number(8, 1.0)
        .number(9, dark)
        .seed(seed);
    if wet > 0.0 { s.condition("wet", wet) } else { s }
}

/// The stonework's stone in the tone `rgb`: the same concrete, rough cast
/// (more aggregate and pores), a little stained and weathered, damp.
fn dressed(rgb: V3, seed: u32) -> Surface {
    surface::concrete_preset(presets::CONCRETE_SMOOTH, 3).tint(tint(rgb, PAINT)).number(8, 0.25).seed(seed ^ 0x51).condition("wet", 0.15)
}

pub fn make(v: &Values, seed: u32) -> Output {
    let d = v.density().clamp(0.25, 1.0);
    let (width, slab, vw) = (v.f("width").max(1.0), v.f("slab").max(1.0), v.f("verge").max(0.0));
    let line = Line::new(v.f("length").max(3.0), v.f("curve"));
    let total = line.total();
    let hw = width * 0.5;
    let base = v.color("color");

    // The slabs: two lanes of them, a joint between and across. Each is
    // its own pour (one of three tones) and has settled a little by itself.
    let rows = (total / slab).round().max(1.0) as u32;
    let mut tops: [MeshBuilder; 3] = Default::default();
    let (mut damp, mut scab) = (MeshBuilder::new(), MeshBuilder::new());
    let (mut ink, mut fleck) = (MeshBuilder::new(), MeshBuilder::new());
    let (mut pool, mut glint) = (MeshBuilder::new(), MeshBuilder::new());
    let settled = |id: u32| TOP - sh::range(seed ^ 0x5e77, id, 1, 0.0, FAULT);
    for i in 0..rows {
        for j in 0..2u32 {
            let s = [total * i as f32 / rows as f32 + JOINT * 0.5, total * (i + 1) as f32 / rows as f32 - JOINT * 0.5];
            let x = if j == 0 { [-hw, -JOINT_MID * 0.5] } else { [JOINT_MID * 0.5, hw] };
            let id = i * 2 + j;
            let k = Slab { s, x, y: settled(id), id };
            let pour = (sh::range(seed ^ 0x70e5, id, 1, 0.0, 3.0) as usize).min(2);
            slab_top(&line, &k, &mut tops[pour], &mut ink);
            patches(&mut scab, &mut damp, &line, &k, seed, d);
            cracks(&mut ink, &line, &k, seed);
            // Pen work on the top, a stipple: small pits (dark ticks) and
            // pale specks.
            let (s0, s1, x0, x1) = (k.s[0] + 0.05, k.s[1] - 0.05, k.x[0] + 0.05, k.x[1] - 0.05);
            for q in 0..((s1 - s0) * (x1 - x0) * 13.0 * d).max(0.0) as u32 {
                let r = |n: u32, a: f32, c: f32| sh::range(seed ^ 0x4a7c, id * 4096 + q, n, a, c);
                let at = [r(1, s0, s1), r(2, x0, x1)];
                if r(3, 0.0, 1.0) < 0.74 {
                    speck(&mut ink, &line, at, k.y + 0.005, r(4, 0.005, 0.012), r(5, 0.0, sh::TAU), r(6, 1.2, 2.8));
                } else {
                    speck(&mut fleck, &line, at, k.y + 0.005, r(4, 0.006, 0.013), r(5, 0.0, sh::TAU), r(6, 1.2, 2.6));
                }
            }
            // Now and then a small puddle by a slab's gutter edge.
            let r = |n: u32, a: f32, c: f32| sh::range(seed ^ 0x90d, id, n, a, c);
            if r(1, 0.0, 1.0) < 0.22 && s1 - s0 > 1.2 && x1 - x0 > 1.2 {
                let across = (hw - r(2, 0.3, 0.7)) * if j == 0 { -1.0 } else { 1.0 };
                puddle(&line, [r(3, s0 + 0.5, s1 - 0.5), across], r(4, 0.2, 0.42), r(5, 0.1, 0.18), k.y + 0.005, seed, id, &mut pool, &mut glint);
            }
        }
    }
    // The joint bed under the slabs: what shows in every joint.
    let bed = ribbon(&line, &[[-hw - 0.02, TOP - FAULT - JOINT_DEEP], [hw + 0.02, TOP - FAULT - JOINT_DEEP]], 1.0);

    // The gutters, their gratings and puddles, and the kerbs.
    let mut gutter = Mesh::default();
    let (mut kerb_side, mut grate) = (MeshBuilder::new(), MeshBuilder::new());
    let mut kerb_top = [MeshBuilder::new(), MeshBuilder::new()];
    let mut none = MeshBuilder::new();
    let stones = (total / KERB_LEN).round().max(1.0) as u32;
    let step = total / rows as f32;
    for side in [-1.0f32, 1.0] {
        let dip = TOP - DIP;
        // A cast channel: down from the slab's edge to a level bed, then
        // up a little to the kerb's foot.
        merge(&mut gutter, &ribbon(&line, &[[side * hw, TOP - FAULT - 0.008], [side * (hw + 0.1), dip], [side * (hw + GUTTER - 0.08), dip], [side * (hw + GUTTER + 0.03), dip + 0.008]], 1.0));
        // A grating in the bed beside the middle of every third slab, the
        // two sides out of step; the first on the left is near the start.
        let first = if side < 0.0 { 2 } else { 4 };
        let (u0, u1, len) = (hw + 0.08, hw + GUTTER - 0.06, 0.8f32.min(step * 0.5));
        let mut row = first;
        while row < rows {
            let s = (row as f32 + 0.5) * step - len * 0.5;
            let pit = [line.at(s, side * u0, dip + 0.004), line.at(s + len, side * u0, dip + 0.004), line.at(s + len, side * u1, dip + 0.004), line.at(s, side * u1, dip + 0.004)];
            flat(&mut ink, &pit);
            // The frame's two long sides and the bars across.
            for (a, c) in [(u0 - 0.03, u0), (u1, u1 + 0.03)] {
                length_of(&line, side, s - 0.03, s + len + 0.03, &[[a, dip], [a, dip + 0.02], [c, dip + 0.02], [c, dip]], [0.0; 2], &[1], &mut grate, &mut ink);
            }
            for q in 0..8 {
                let at = s - 0.03 + q as f32 * (len + 0.03) / 7.0;
                length_of(&line, side, at, at + 0.03, &[[u0, dip], [u0, dip + 0.02], [u1, dip + 0.02], [u1, dip]], [0.0; 2], &[1], &mut grate, &mut ink);
            }
            row += DRAINS;
        }
        // Puddles on the bed: long, level sheets, clear of the gratings.
        let n = (total / 2.4).ceil() as u32;
        for i in 0..n {
            let id = 5000 + i * 2 + u32::from(side > 0.0);
            let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x90d1, id, k, a, c);
            let (s, long) = ((i as f32 + r(2, 0.15, 0.85)) / n as f32 * total, r(3, 0.35, 0.95));
            let at = (s / step) as u32;
            let drained = at >= first && (at - first).is_multiple_of(DRAINS) && (s - (at as f32 + 0.5) * step).abs() < len * 0.5 + long + 0.05;
            if r(1, 0.0, 1.0) < 0.72 && !drained && s > long && s < total - long {
                puddle(&line, [s, side * (hw + GUTTER * 0.5 + r(5, 0.0, 0.02))], long, r(4, 0.085, 0.11), dip + 0.004, seed, id, &mut pool, &mut glint);
            }
        }
        // The kerb: separate stones, the road side chamfered, over a dark
        // bed that shows as an ink line in every gap.
        let (u0, u1, foot, head) = (hw + GUTTER, hw + GUTTER + KERB, dip - 0.01, dip + KERB_UP);
        let beds = (total / 1.5).ceil().max(1.0) as u32;
        for i in 0..beds {
            let (a, c) = (total * i as f32 / beds as f32, total * (i + 1) as f32 / beds as f32);
            length_of(&line, side, a, c, &[[u0 + 0.02, foot], [u0 + 0.02, head - 0.035], [u1 - 0.004, head - 0.035], [u1 - 0.004, foot]], [0.0; 2], &[], &mut none, &mut ink);
        }
        for i in 0..stones {
            let id = i * 2 + u32::from(side > 0.0);
            let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x8e2b, id, k, a, c);
            let (s0, s1) = (total * i as f32 / stones as f32 + 0.016, total * (i + 1) as f32 / stones as f32 - 0.016);
            let lift = [r(2, -0.014, 0.014), r(3, -0.014, 0.014)];
            let at = |s: f32| lerp(lift[0], lift[1], (s - s0) / (s1 - s0).max(1e-4));
            let prof = |c: f32| [[u0, foot], [u0, head - c], [u0 + c, head], [u1, head], [u1, foot]];
            let top = &mut kerb_top[usize::from(r(1, 0.0, 1.0) < 0.4)];
            if r(4, 0.0, 1.0) < 0.38 && s1 - s0 > 0.5 {
                // A chipped arris: a bite out of the stone's road edge.
                let c0 = lerp(s0, s1, r(5, 0.08, 0.66));
                let c1 = (c0 + r(6, 0.08, 0.22)).min(s1 - 0.04);
                length_of(&line, side, s0, c0, &prof(0.035), [lift[0], at(c0)], &[1, 2], top, &mut kerb_side);
                length_of(&line, side, c0, c1, &prof(r(7, 0.07, 0.11)), [at(c0), at(c1)], &[2], top, &mut kerb_side);
                length_of(&line, side, c1, s1, &prof(0.035), [at(c1), lift[1]], &[1, 2], top, &mut kerb_side);
            } else {
                length_of(&line, side, s0, s1, &prof(0.035), lift, &[1, 2], top, &mut kerb_side);
            }
            // Hatching on the stone's road face.
            if r(8, 0.0, 1.0) < 0.5 {
                for q in 0..2 + u32::from(r(9, 0.0, 1.0) < 0.5) {
                    let sa = lerp(s0, s1, r(10 + q, 0.08, 0.86));
                    let (sb, w, u) = (sa + 0.05, 0.008, side * (u0 - 0.004));
                    let (ya, yb) = (dip + 0.03, head - 0.055);
                    face(&mut ink, &[line.at(sa, u, ya), line.at(sa + w, u, ya), line.at(sb + w, u, yb), line.at(sb, u, yb)], line.at(sa, side * (u0 + 0.1), ya));
                }
            }
        }
    }

    // The verges.
    let mut vg = Verge::default();
    let mut leaves = MeshBuilder::new();
    if vw > 0.05 {
        for side in [-1.0f32, 1.0] {
            verge(&line, side, hw + GUTTER + KERB - 0.01, vw, d, seed, &mut vg);
        }
        // Fallen leaves blown onto the road, most of them towards the
        // kerbs: each a lobed leaf lying flat, mid grey over a dark edge.
        for i in 0..(total * 0.75 * d) as u32 {
            let r = |k: u32, a: f32, c: f32| sh::range(seed ^ 0x1eaf, i, k, a, c);
            let t = r(2, 0.0, 1.0);
            let (s, x) = (r(1, 0.0, total), (if r(3, 0.0, 1.0) < 0.5 { -1.0 } else { 1.0 }) * (hw + GUTTER * 0.6) * (1.0 - t * t * 0.9));
            let row = ((s / total * rows as f32) as u32).min(rows - 1);
            let y = if x.abs() > hw { TOP - DIP + 0.012 } else { settled(row * 2 + u32::from(x > 0.0)) + 0.008 };
            let (turn, size) = (line.yaw(s) + r(5, 0.0, sh::TAU), r(4, 0.055, 0.095));
            let ax = [turn.cos(), 0.0, turn.sin()];
            ivy_leaf(&mut ink, line.at(s, x, y), UP, ax, size * 1.22);
            ivy_leaf(&mut leaves, line.at(s, x, y + 0.002), UP, ax, size);
        }
    }
    merge(&mut ink.mesh, &vg.ink.finish());

    let [k0, k1] = kerb_top;
    let [g0, g1, g2] = vg.grass;
    let [e0, e1, e2] = vg.earth;
    let [i0, i1] = vg.ivy;
    let [cap, body] = vg.stone;
    let mut parts = vec![Part::new(bed, INK), Part::new(done(ink), INK)];
    for (b, w) in tops.into_iter().zip(TONES) {
        parts.push(Part::surfaced(done(b), pebbled(tint(base, w), 0.4, seed)));
    }
    parts.extend([
        Part::surfaced(done(damp), pebbled(tint(base, DAMP), 0.3, seed)),
        Part::surfaced(done(scab), pebbled(tint(base, SCAB), 0.0, seed)),
        Part::new(done(fleck), tint(base, 1.9)),
        Part::surfaced(gutter, concrete(tint(base, 0.48), 0.7, 0.3, seed ^ 0x3)),
        Part::new(done(pool), [base[0] * 0.1, base[1] * 0.115, base[2] * 0.15]),
        Part::new(done(glint), tint(base, 2.6)),
        Part::new(done(grate), tint(base, 1.25)),
        Part::surfaced(done(kerb_side), concrete(tint(base, 0.62), 0.6, 0.1, seed ^ 0x5)),
        Part::surfaced(done(k0), concrete(tint(base, 1.12), 0.45, 0.0, seed ^ 0x5)),
        Part::surfaced(done(k1), concrete(tint(base, 1.38), 0.4, 0.0, seed ^ 0x6)),
        Part::new(e0, EARTH[0]),
        Part::new(e1, EARTH[1]),
        Part::new(e2, EARTH[2]),
        Part::new(done(vg.clod), tint(EARTH[2], 1.5)),
        Part::new(done(g0), GRASS[0]),
        Part::new(done(g1), GRASS[1]),
        Part::new(done(g2), GRASS[2]),
        Part::surfaced(vg.rock, presets::ROCK_BASALT.tint(tint(base, 1.2 * PAINT)).seed(seed ^ 0x77).scale(1.0)),
        Part::new(done(i0), IVY[0]),
        Part::new(done(i1), IVY[1]),
        Part::new(done(vg.bells), BELL),
        Part::new(done(leaves), LEAF),
        Part::surfaced(done(body), dressed(tint(base, 2.1), seed ^ 0x9)),
        Part::surfaced(done(cap), dressed(tint(base, 3.0), seed ^ 0x9)),
    ]);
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

    /// The road stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more than High, it stands on
    /// the ground, the slabs' tops cover the road, its painted patches
    /// cover a fair share of it, the painted parts carry their materials,
    /// and the road alone (no verges) draws less.
    #[test]
    fn concrete_road_stays_in_budget_and_on_the_ground() {
        let reg = crate::registry();
        let Some(a) = reg.get("roads-concrete-roads") else { return };
        let specs = evani_procedural::Registry::specs(a);
        let high = a.generate(&Values::defaults(&specs), 1, evani_procedural::REALISM);
        let low = a.generate(&Values::defaults(&specs).with_density(evani_procedural::detail::Density::for_tier("low")), 1, evani_procedural::REALISM);
        let (th, tl) = (count(&high), count(&low));
        println!("roads-concrete-roads: {th} triangles at High, {tl} at Low");
        let Output::Parts(parts) = high else { panic!("parts expected") };
        for (i, p) in parts.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 30_000 && th < 97_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        assert_eq!(parts.len(), 29, "a part is empty");
        assert_eq!(parts.iter().filter(|p| p.surface.is_some()).count(), 12, "the painted parts");
        for p in &parts {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "not finite");
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= 0.0), "under the ground");
        }
        let area = |m: &Mesh| -> f32 {
            m.indices.as_chunks::<3>().0.iter().map(|t| {
                let p = |i: u32| { let v = m.vertices[i as usize]; [v[0], v[1], v[2]] };
                let c = cross(sub(p(t[1]), p(t[0])), sub(p(t[2]), p(t[0])));
                0.5 * dot(c, c).sqrt()
            }).sum()
        };
        // The slabs' tops in their three tones (parts 2 to 4) cover the road.
        let tops: Vec<f32> = parts[2..5].iter().map(|p| area(&p.mesh)).collect();
        let whole: f32 = tops.iter().sum();
        let road = WIDTH * Line::new(LENGTH, CURVE).total();
        assert!((whole - road).abs() < road * 0.03, "the tops cover {whole} m2 of {road}");
        assert!(tops.iter().all(|a| a / whole > 0.12), "a tone is nearly missing: {tops:?}");
        // The patches painted on them (parts 5 and 6: the damp, the pale
        // scabs; overlapping ones counted twice): a fair share, never all.
        let (damp, scab) = (area(&parts[5].mesh) / road, area(&parts[6].mesh) / road);
        println!("  tops' shares {:?}, damp patches {damp}, pale scabs {scab}", tops.iter().map(|a| a / whole).collect::<Vec<_>>());
        assert!(damp > 0.04 && damp < 0.4, "damp patches {damp}");
        assert!(scab > 0.15 && scab < 0.8, "pale scabs {scab}");
        // The joints are thin grooves: the middle one no wider than those across.
        const _: () = assert!(JOINT_MID <= JOINT && JOINT <= 0.05 && JOINT_DEEP <= 0.02);
        let mut bare = Values::defaults(&specs);
        bare.set("verge", evani_procedural::Value::F32(0.0));
        let tb = count(&a.generate(&bare, 1, evani_procedural::REALISM));
        assert!(tb > 0 && tb < th, "the road alone {tb}");
    }

    /// The line runs its length, straight at first and then to the right.
    #[test]
    fn the_line_bends_right() {
        let l = Line::new(90.0, 16.0);
        assert!(l.total() > 90.0 && l.total() < 96.0, "{}", l.total());
        let (a, b, c) = (l.at(0.0, 0.0, 0.0), l.at(20.0, 0.0, 0.0), l.at(l.total(), 0.0, 0.0));
        assert!(a[2].abs() < 1e-3 && b[2].abs() < 1e-3, "straight at first");
        assert!((c[2] - 16.0).abs() < 0.05, "ends {} m to the right", c[2]);
        // Across is to the right of the heading (+z when heading +x).
        assert!(l.at(5.0, 1.0, 0.0)[2] > 0.99);
        // The bend turns in early and then nearly holds its heading.
        assert!(bend(0.0) == 0.0 && (bend(1.0) - 1.0).abs() < 1e-5);
        assert!(bend(0.4) > 0.28 && bend(0.4) < 0.34, "{}", bend(0.4));
    }

    /// A painted patch stays on its slab, whatever its place and size.
    #[test]
    fn a_patch_stays_on_its_slab() {
        let line = Line::new(LENGTH, CURVE);
        let k = Slab { s: [10.0, 13.4], x: [0.01, 2.65], y: TOP, id: 7 };
        let mut b = MeshBuilder::new();
        for i in 0..40u32 {
            let at = [sh::range(3, i, 1, 9.5, 14.0), sh::range(3, i, 2, -0.5, 3.0)];
            patch(&mut b, &line, &k, at, sh::range(3, i, 3, 0.03, 0.7), 2.5, sh::range(3, i, 4, 0.0, sh::TAU), 12, TOP + 0.004, 1, i);
        }
        let m = b.finish();
        assert_eq!(m.indices.len() / 3, 40 * 12);
        let (lo, hi) = (line.at(10.0, 0.0, 0.0), line.at(13.4, 0.0, 0.0));
        for v in &m.vertices {
            assert!(v[0] >= lo[0] - 1e-3 && v[0] <= hi[0] + 1e-3, "off the slab's ends: {}", v[0]);
            assert!(v[2] >= 0.01 - 1e-3 && v[2] <= 2.65 + 1e-3, "off the slab's sides: {}", v[2]);
        }
    }
}
