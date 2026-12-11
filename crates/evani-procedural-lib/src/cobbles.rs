// evani-block mod: feature = "material-cobblestones"
// evani-block material: material-cobblestones 18800
// evani-block seed: cobbles::SEED
// evani-block heap: cobbles::piece(seed, 1.0)
//! Cobblestones (Evani.commons column 188, Gothic Hand-Drawn, 2026-12-02):
//! the catalogue's `stonework.cobble` ("Cobblestones", buildings, stonework)
//! shown the way its reference shows it: one square slab of old paving, a
//! metre across and sixteen centimetres thick, lifted out and set on the
//! floor, drawn in ink. A material item, so a studio shot, the Material
//! library or a game shows the stonework on a real piece at its real scale.
//!
//! The slab is real geometry down to half a millimetre:
//!
//! - **The stones.** The top is laid in stones of three sizes: a few big
//!   flags (twenty to twenty-eight centimetres), a ring of middling cobbles
//!   round them and small filler stones in what is left. Each is a cell of a
//!   power diagram (a Voronoi diagram whose sites carry a weight, so a big
//!   stone claims a big cell), cut back by half a joint and its corners
//!   rounded by corner cutting. The whole plan is drawn out by one slow noise,
//!   so the joints wander and both sides of a joint wander together.
//! - **Each stone** stands a few millimetres higher or lower than the next
//!   and tilts a little; its rim rolls over in three steps to the joint, so a
//!   small cobble reads as domed and a big flag as flat with worn edges.
//! - **The joints** are open gaps a centimetre or so wide down to a dark bed
//!   three centimetres under the tops, with small faceted pebbles lying in
//!   them. Where a joint meets the slab's edge it opens down the side to the
//!   floor, so the edge reads as a row of separate stones.
//! - **The sides** of the edge stones fall to the floor in upright facets,
//!   set in or out a little and bellied halfway down, in three dark tones,
//!   with upright pen hatching (split, cleft stone).
//! - **Paint and pen work as geometry**: broad blots a tone darker or paler
//!   on every stone, pale worn streaks across the tops, dark ink cracks
//!   running across the big flags, dark and pale hatching, specks, and pale
//!   chips at the rims, each a lens or a fleck a hair proud of the stone.
//!
//! The paint is the stone recipe's layered stone ([`presets::ROCK_SLATE`]) in
//! thirteen tones of one cold blue slate ([`PALETTE`]); [`surface`] is the
//! catalogue's own cobblestone row ([`presets::STONEWORK_COBBLE`], the
//! masonry recipe's cobbles) for any other mesh.
//!
//! [`piece`] is the whole slab, its middle at the origin, standing on y = 0.

use std::f32::consts::TAU;

use evani_procedural::Part;
use evani_procedural::noise::{hash, value2};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The slab's side, half of it and its thickness (m).
pub const SIDE: f32 = 1.0;
pub const HALF: f32 = 0.5;
pub const THICK: f32 = 0.16;
/// The height of the bed the joints open down to (m).
pub const BED: f32 = 0.128;
/// The seed the slab is scored at (column 188).
pub const SEED: u32 = 188;

/// A rim point every so far along a stone's outline (m).
const STEP: f32 = 0.011;
/// The rim's roll-over: how far in each step lies and how far below the top
/// it is (m), for a stone wide enough; a small stone takes less of the
/// insets and rolls over as far, so it reads as domed.
const ROLL_IN: [f32; 3] = [0.0, 0.003, 0.008];
const ROLL_DOWN: [f32; 3] = [0.008, 0.0035, 0.001];
/// Where the flat of a stone's top starts, in from its rim (m), at most.
const FLAT_IN: f32 = 0.016;
/// How far the top's mottling, the worn streaks over it and the pen strokes
/// over those stand off the stone (m).
const MOTTLE: f32 = 0.000_3;
const PATCH: f32 = 0.000_6;
const PROUD: f32 = 0.000_9;
/// How far in from the slab's edge the bed's own side stands (m).
const BED_IN: f32 = 0.02;
/// The heading the tops' streaks and hatching run along (radians from +x
/// towards +z).
const HATCH: f32 = 0.45;

/// How many paints the slab uses.
pub const TONES: usize = 13;

/// Which paint a face takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// The stones' tops, three tones.
    Top = 0,
    TopB = 1,
    TopC = 2,
    /// The pale worn streaks, chips and rims.
    Wear = 3,
    /// The edge stones' split sides, three tones.
    Side = 4,
    SideB = 5,
    SideC = 6,
    /// The joints' upright walls.
    Joint = 7,
    /// The bed under the stones.
    Bed = 8,
    /// The pebbles in the joints, two tones.
    Pebble = 9,
    PebbleB = 10,
    /// Ink: the dark pen strokes and cracks.
    Ink = 11,
    /// The pale pen strokes and specks.
    Scratch = 12,
}

/// The tones in their bins' order.
const ALL: [Tone; TONES] = [
    Tone::Top,
    Tone::TopB,
    Tone::TopC,
    Tone::Wear,
    Tone::Side,
    Tone::SideB,
    Tone::SideC,
    Tone::Joint,
    Tone::Bed,
    Tone::Pebble,
    Tone::PebbleB,
    Tone::Ink,
    Tone::Scratch,
];

/// The tones' colours (sRGB bytes): one cold blue slate from ink to a pale
/// worn streak, each as dark as its paint must be to draw at the reference's
/// tone under the studio's key and fill.
pub const PALETTE: [[u8; 3]; TONES] = [
    [92, 97, 110],
    [84, 89, 102],
    [100, 105, 118],
    [116, 122, 137],
    [70, 74, 84],
    [63, 67, 77],
    [76, 80, 90],
    [30, 32, 38],
    [24, 26, 31],
    [60, 64, 72],
    [46, 49, 56],
    [8, 9, 12],
    [134, 140, 155],
];

/// How the stonework is painted and drawn: every value a game or a studio
/// may tune.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// A multiplier on every tone (1: [`PALETTE`] as it is).
    pub gain: f32,
    /// The stone's roughness (0..1).
    pub rough: f32,
    /// How strongly the recipe's own layering and veins show (0: plain).
    pub grain: f32,
    /// How much of the tops is worn pale (1: as scored, 0: none).
    pub wear: f32,
    /// How much pen work is drawn (1: all of it, 0: none).
    pub pen: f32,
}

impl Look {
    /// The look the slab is scored at.
    pub const DEFAULT: Look = Look { gain: 1.0, rough: 0.88, grain: 0.3, wear: 1.0, pen: 1.0 };
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn mul(a: V3, k: f32) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn norm(v: V3) -> V3 {
    let l = dot(v, v).sqrt();
    if l > 1e-12 { [v[0] / l, v[1] / l, v[2] / l] } else { [0.0, 1.0, 0.0] }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn sub2(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}

/// `a` moved `k` of `d` on.
fn along(a: P2, d: P2, k: f32) -> P2 {
    [a[0] + d[0] * k, a[1] + d[1] * k]
}

fn dot2(a: P2, b: P2) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

fn len2(v: P2) -> f32 {
    v[0].hypot(v[1])
}

fn unit2(v: P2) -> P2 {
    let l = len2(v);
    if l > 1e-12 { [v[0] / l, v[1] / l] } else { [1.0, 0.0] }
}

/// The side of `d` a polygon's inside lies on (its corners run from +x
/// towards +z).
fn left(d: P2) -> P2 {
    [-d[1], d[0]]
}

/// The plan point `p` at height `y`.
fn up(p: P2, y: f32) -> V3 {
    [p[0], y, p[1]]
}

const UP: V3 = [0.0, 1.0, 0.0];

/// A number in [0, 1) from a hash.
fn unit(h: u32) -> f32 {
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// Seeded numbers in [0, 1), one after another.
struct Rng(u32);

impl Rng {
    fn unit(&mut self) -> f32 {
        self.0 = hash(self.0.wrapping_add(0x9e37_79b9));
        unit(self.0)
    }

    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }

    /// One of `n` (under `n`).
    fn pick(&mut self, n: usize) -> usize {
        ((self.unit() * n as f32) as usize).min(n.saturating_sub(1))
    }
}

/// One paint's triangles, each corner with its uv (metres).
#[derive(Default)]
struct Bin {
    mesh: Mesh,
    uvs: Vec<P2>,
}

impl Bin {
    /// A flat triangle facing `out`'s side, its uv laid along the face's
    /// main axis.
    fn tri(&mut self, p: [V3; 3], out: V3) {
        let f = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        if dot(f, f) < 1e-22 {
            return;
        }
        let f = norm(f);
        let (n, order) = if dot(f, out) < 0.0 { (mul(f, -1.0), [0, 2, 1]) } else { (f, [0, 1, 2]) };
        let a = [n[0].abs(), n[1].abs(), n[2].abs()];
        for i in order {
            let q = p[i];
            self.mesh.indices.push(self.mesh.vertices.len() as u32);
            self.mesh.vertices.push([q[0], q[1], q[2], n[0], n[1], n[2]]);
            self.uvs.push(if a[1] >= a[0] && a[1] >= a[2] {
                [q[0], q[2]]
            } else if a[0] >= a[2] {
                [q[2], q[1]]
            } else {
                [q[0], q[1]]
            });
        }
    }

    /// A quad (corners in order round it) as two flat triangles.
    fn quad(&mut self, p: [V3; 4], out: V3) {
        self.tri([p[0], p[1], p[2]], out);
        self.tri([p[0], p[2], p[3]], out);
    }
}

type Bins = [Bin; TONES];

/// A site of the power diagram: where a stone is and how big it means to be
/// (its weight is the square of `r`).
#[derive(Debug, Clone, Copy)]
struct Site {
    c: P2,
    r: f32,
}

/// The stones' sites for `seed`: big flags first, then middling cobbles,
/// then small fillers wherever there is room, each kept clear of the others.
fn sites(seed: u32) -> Vec<Site> {
    let mut rng = Rng(hash(seed ^ 0x0c0b_b1e5));
    let mut out: Vec<Site> = Vec::new();
    // (how many tries, smallest and largest size, how close to the others).
    let classes: [(usize, f32, f32, f32); 4] = [(70, 0.105, 0.14, 1.02), (500, 0.062, 0.085, 0.98), (900, 0.04, 0.055, 0.96), (300, 0.026, 0.036, 0.94)];
    for (tries, lo, hi, close) in classes {
        for _ in 0..tries {
            let r = rng.range(lo, hi);
            // A stone may reach the slab's edge (it is cut there), but its
            // middle stays a little in.
            let reach = HALF - r * 0.45;
            let c = [rng.range(-reach, reach), rng.range(-reach, reach)];
            if out.iter().all(|s| len2(sub2(s.c, c)) > (s.r + r) * close) {
                out.push(Site { c, r });
            }
        }
    }
    out
}

/// How much of a joint's width is cut from each of the two stones it parts
/// (m): a centimetre or so, more or less from joint to joint.
fn gap(seed: u32, a: usize, b: usize) -> f32 {
    let h = hash(seed ^ ((a.min(b) * 1013 + a.max(b) + 1) as u32).wrapping_mul(0x85eb_ca6b));
    lerp(0.0026, 0.0046, unit(h))
}

/// `poly` cut back to the side of the line through `m` that `n` points away
/// from, `off` short of it; `border` marks the cut side (false: a joint).
fn cut(poly: &[(P2, bool)], m: P2, n: P2, off: f32) -> Vec<(P2, bool)> {
    let d = |p: P2| dot2(sub2(p, m), n) + off;
    let mut out = Vec::with_capacity(poly.len() + 2);
    for (k, &(a, ea)) in poly.iter().enumerate() {
        let b = poly[(k + 1) % poly.len()].0;
        let (da, db) = (d(a), d(b));
        if da <= 0.0 {
            out.push((a, ea));
            if db > 0.0 {
                out.push((along(a, sub2(b, a), da / (da - db)), false));
            }
        } else if db <= 0.0 {
            out.push((along(a, sub2(b, a), da / (da - db)), ea));
        }
    }
    out
}

/// The slab's outline: a square, its corners cut back a little, from +x
/// towards +z.
fn square(seed: u32, inset: f32) -> Vec<P2> {
    let h = HALF - inset;
    let corners: [P2; 4] = [[-h, -h], [h, -h], [h, h], [-h, h]];
    let mut out = Vec::with_capacity(8);
    for k in 0..4 {
        let c = 0.01 + 0.012 * unit(hash(seed ^ (k as u32 + 1).wrapping_mul(0x51f1)));
        let (prev, here, next) = (corners[(k + 3) % 4], corners[k], corners[(k + 1) % 4]);
        out.push(along(here, unit2(sub2(prev, here)), c));
        out.push(along(here, unit2(sub2(next, here)), c));
    }
    out
}

/// One stone's plan before it is drawn out: its corners, each with whether
/// the side that starts there is on the slab's edge.
struct Cell {
    poly: Vec<(P2, bool)>,
    /// How big its site meant it to be (m).
    r: f32,
}

/// The stones' cells for `seed`: each site's power cell cut from the slab's
/// outline, half a joint short of every neighbour's.
fn cells(seed: u32) -> Vec<Cell> {
    let sites = sites(seed);
    let outline = square(seed, 0.0);
    let mut out = Vec::with_capacity(sites.len());
    for (i, s) in sites.iter().enumerate() {
        let mut poly: Vec<(P2, bool)> = outline.iter().map(|p| (*p, true)).collect();
        for (j, t) in sites.iter().enumerate() {
            let d = sub2(t.c, s.c);
            let dd = dot2(d, d);
            if i == j || poly.len() < 3 || dd < 1e-10 {
                continue;
            }
            // The radical axis: where both sites' power is the same.
            let k = 0.5 + (s.r * s.r - t.r * t.r) / (2.0 * dd);
            poly = cut(&poly, along(s.c, d, k), unit2(d), gap(seed, i, j));
        }
        if poly.len() >= 3 {
            out.push(Cell { poly, r: s.r });
        }
    }
    out
}

/// A closed outline's corners cut once (Chaikin: a point a quarter and three
/// quarters along every side), the slab's straight edge kept where both ends
/// lie on it.
fn round_once(poly: &[(P2, bool)]) -> Vec<(P2, bool)> {
    let n = poly.len();
    let mut out = Vec::with_capacity(n * 2);
    for k in 0..n {
        let (a, e) = poly[k];
        let b = poly[(k + 1) % n].0;
        let d = sub2(b, a);
        // A long side keeps its middle straight: cut only near its ends.
        let t = (0.25f32).min(0.009 / len2(d).max(1e-6)).max(0.05);
        out.push((along(a, d, t), e));
        out.push((along(a, d, 1.0 - t), e));
    }
    out
}

/// The plan drawn out: every point moved by one slow noise (and a finer one
/// over it), so the joints wander and both sides of a joint wander together.
fn warp(p: P2, seed: u32) -> P2 {
    let w = |f: f32, a: f32, s: u32| -> P2 {
        [(value2(p[0] * f + 3.1, p[1] * f + 7.7, seed ^ s) - 0.5) * 2.0 * a, (value2(p[0] * f + 11.3, p[1] * f + 1.9, seed ^ s ^ 0x55) - 0.5) * 2.0 * a]
    };
    let (a, b) = (w(4.0, 0.011, 0x1a), w(13.0, 0.004, 0x2b));
    [p[0] + a[0] + b[0], p[1] + a[1] + b[1]]
}

/// One point of a stone's drawn-out outline.
#[derive(Debug, Clone, Copy)]
struct Rim {
    /// Where it is on the slab, and where it was before the plan was drawn
    /// out.
    p: P2,
    q: P2,
    /// Whether the side that starts here is on the slab's edge.
    border: bool,
}

/// A stone's outline: its cell rounded twice and a point put every
/// [`STEP`] along it, its lip nicked here and there; on the slab's edge each
/// point set in a little (the split side's facets).
fn outline(cell: &Cell, k: usize, seed: u32, density: f32) -> (Vec<Rim>, Vec<P2>) {
    let mut rng = Rng(hash(seed ^ (k as u32 + 1).wrapping_mul(0x2c1b_3c6d)));
    let round = round_once(&round_once(&cell.poly));
    let n = round.len();
    let mut rim = Vec::new();
    for (i, &(a, border)) in round.iter().enumerate() {
        let d = sub2(round[(i + 1) % n].0, a);
        let len = len2(d);
        if len < 1e-5 {
            continue;
        }
        let (dir, inn) = (unit2(d), unit2(left(d)));
        let steps = ((len / (STEP / density)).ceil() as usize).max(1);
        for s in 0..steps {
            let on = along(a, dir, len * s as f32 / steps as f32);
            let nick = if border { rng.range(0.0, 0.004) } else { value2(on[0] * 90.0, on[1] * 90.0, seed ^ (k as u32 * 31 + 5)).powi(3) * 0.004 };
            let q = along(on, inn, nick);
            rim.push(Rim { p: warp(q, seed), q, border });
        }
    }
    (rim, round.iter().map(|x| x.0).collect())
}

/// The area a closed outline holds (m2).
fn area(pts: &[P2]) -> f32 {
    let n = pts.len();
    (0..n).map(|k| pts[k][0] * pts[(k + 1) % n][1] - pts[(k + 1) % n][0] * pts[k][1]).sum::<f32>().abs() * 0.5
}

/// Whether `p` lies inside the closed outline `poly`.
fn inside(poly: &[P2], p: P2) -> bool {
    let n = poly.len();
    let mut hit = false;
    for k in 0..n {
        let (a, b) = (poly[k], poly[(k + 1) % n]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) {
            hit = !hit;
        }
    }
    hit
}

/// How far `p` is from the closed outline `poly` (m).
fn off(poly: &[P2], p: P2) -> f32 {
    let n = poly.len();
    let mut best = f32::MAX;
    for k in 0..n {
        let (a, d) = (poly[k], sub2(poly[(k + 1) % n], poly[k]));
        let t = (dot2(sub2(p, a), d) / dot2(d, d).max(1e-12)).clamp(0.0, 1.0);
        best = best.min(len2(sub2(p, along(a, d, t))));
    }
    best
}

/// A stone smaller than this is left out: pebbles lie where it was (m2).
const MIN_AREA: f32 = 0.0009;

/// The drawn-out outlines of the slab's stones for `seed` at mesh density
/// `density`: closed loops that never overlap, the joints between them.
pub fn outlines(seed: u32, density: f32) -> Vec<Vec<P2>> {
    let density = density.clamp(0.25, 1.0);
    cells(seed)
        .iter()
        .enumerate()
        .map(|(k, c)| outline(c, k, seed, density).0)
        .filter(|r| r.len() >= 3)
        .map(|r| r.iter().map(|x| x.p).collect::<Vec<P2>>())
        .filter(|r| area(r) > MIN_AREA)
        .collect()
}

/// A stone's top: a plane a little off level.
#[derive(Debug, Clone, Copy)]
struct Plane {
    y: f32,
    tx: f32,
    tz: f32,
}

impl Plane {
    fn at(&self, p: P2) -> f32 {
        self.y + self.tx * p[0] + self.tz * p[1]
    }

    fn normal(&self) -> V3 {
        norm([-self.tx, 1.0, -self.tz])
    }

    /// The point over `p`, `lift` off the plane.
    fn on(&self, p: P2, lift: f32) -> V3 {
        up(p, self.at(p) + lift)
    }
}

/// A side of a stone's rounded plan, as a line a point must keep this far
/// inside of to lie on the flat of its top.
#[derive(Debug, Clone, Copy)]
struct Half {
    a: P2,
    inn: P2,
    margin: f32,
}

/// The lines that keep a point on the flat of a stone whose rounded plan is
/// `round` (convex), `margin` in from its rim.
fn halves(round: &[P2], margin: f32) -> Vec<Half> {
    let n = round.len();
    (0..n)
        .filter_map(|i| {
            let a = round[i];
            let d = sub2(round[(i + 1) % n], a);
            (len2(d) > 1e-5).then(|| Half { a, inn: unit2(left(d)), margin })
        })
        .collect()
}

/// How far inside all of `hs` the point `p` lies (under 0: outside).
fn within(hs: &[Half], p: P2) -> f32 {
    hs.iter().map(|h| dot2(sub2(p, h.a), h.inn) - h.margin).fold(f32::MAX, f32::min)
}

/// The closed outline `pts` cut back to the inside of `hs`.
fn keep(pts: &[P2], hs: &[Half]) -> Vec<P2> {
    let mut poly = pts.to_vec();
    for h in hs {
        let d = |p: P2| dot2(sub2(p, h.a), h.inn) - h.margin;
        let mut out = Vec::with_capacity(poly.len() + 2);
        for (k, &a) in poly.iter().enumerate() {
            let b = poly[(k + 1) % poly.len()];
            let (da, db) = (d(a), d(b));
            if da >= 0.0 {
                out.push(a);
                if db < 0.0 {
                    out.push(along(a, sub2(b, a), da / (da - db)));
                }
            } else if db >= 0.0 {
                out.push(along(a, sub2(b, a), da / (da - db)));
            }
        }
        poly = out;
        if poly.len() < 3 {
            break;
        }
    }
    poly
}

/// The stretch from `a` to `b` cut back to the inside of `hs`, if any of it
/// is.
fn keep_line(a: P2, b: P2, hs: &[Half]) -> Option<(P2, P2)> {
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    for h in hs {
        let (da, db) = (dot2(sub2(a, h.a), h.inn) - h.margin, dot2(sub2(b, h.a), h.inn) - h.margin);
        if da < 0.0 && db < 0.0 {
            return None;
        }
        if da < 0.0 {
            t0 = t0.max(da / (da - db));
        } else if db < 0.0 {
            t1 = t1.min(da / (da - db));
        }
    }
    let d = sub2(b, a);
    (t1 - t0 > 0.05).then(|| (along(a, d, t0), along(a, d, t1)))
}

/// A point on the flat of a stone's top, drawn at random (within the box
/// `lo`..`hi` round it), if one is found.
fn spot(rng: &mut Rng, hs: &[Half], lo: P2, hi: P2, margin: f32) -> Option<P2> {
    for _ in 0..24 {
        let p = [rng.range(lo[0], hi[0]), rng.range(lo[1], hi[1])];
        if within(hs, p) > margin {
            return Some(p);
        }
    }
    None
}

/// A pen stroke from `a` to `b` on a face whose outside is `n`: a thin lens
/// `w` wide.
fn stroke(bin: &mut Bin, a: V3, b: V3, n: V3, w: f32) {
    let side = mul(norm(cross(n, sub(b, a))), 0.5 * w);
    let mid = mul(add(a, b), 0.5);
    bin.tri([a, add(mid, side), b], n);
    bin.tri([a, b, sub(mid, side)], n);
}

/// A fleck at `c` on a face whose outside is `n`: a small three-cornered
/// chip pointing along `d`, about `r` across.
fn fleck(bin: &mut Bin, c: V3, d: V3, n: V3, r: f32) {
    let side = mul(norm(cross(n, d)), r * 0.6);
    let d = mul(norm(d), r);
    bin.tri([add(c, d), sub(add(c, side), mul(d, 0.5)), sub(sub(c, side), mul(d, 0.5))], n);
}

/// What every part of the slab is built for.
#[derive(Debug, Clone, Copy)]
struct Job {
    seed: u32,
    density: f32,
    wear: f32,
    pen: f32,
}

/// One stone, ready to build.
struct Stone {
    rim: Vec<Rim>,
    plane: Plane,
    tone: Tone,
    /// The lines that keep a mark on the flat of its top (before the plan
    /// was drawn out).
    hs: Vec<Half>,
    /// How far in its flat starts and how far its rim rolls (a share of the
    /// full roll-over: 1 for a big flag).
    flat: f32,
    roll: f32,
    /// The box round it before the plan was drawn out, its area (m2) and how
    /// big its site meant it to be (m).
    lo: P2,
    hi: P2,
    area: f32,
    r: f32,
}

/// One ragged blot on a stone's top: round `at.0`, about `at.1` across and
/// drawn out `at.2` times along a heading of its own, in the tone `paint.0`,
/// `paint.1` off the top. False: none of it lies on the stone.
fn blot(bins: &mut Bins, stone: &Stone, job: &Job, at: (P2, f32, f32), key: f32, paint: (Tone, f32), turn: f32) -> bool {
    let ((c, r, long), (tone, lift)) = (at, paint);
    let sides = ((32.0 * job.density) as usize).max(10);
    let ring: Vec<P2> = (0..sides)
        .map(|i| {
            let th = TAU * i as f32 / sides as f32;
            let (x, z) = (th.cos(), th.sin());
            let rr = r
                * (0.3
                    + 0.6 * value2(x * 1.3 + key, z * 1.3 - key, job.seed ^ 0x77)
                    + 0.4 * value2(x * 4.3 + key, z * 4.3 + key, job.seed ^ 0x78)
                    + 0.3 * value2(x * 11.0 - key, z * 11.0 + key, job.seed ^ 0x79));
            let (x, z) = (x * rr * long, z * rr);
            [c[0] + x * turn.cos() - z * turn.sin(), c[1] + x * turn.sin() + z * turn.cos()]
        })
        .collect();
    let ring = keep(&ring, &stone.hs);
    if ring.len() < 3 {
        return false;
    }
    let nrm = stone.plane.normal();
    let mid = ring.iter().fold([0.0f32; 2], |m, p| along(m, *p, 1.0 / ring.len() as f32));
    let centre = stone.plane.on(warp(mid, job.seed), lift);
    for i in 0..ring.len() {
        let (a, d) = (warp(ring[i], job.seed), warp(ring[(i + 1) % ring.len()], job.seed));
        bins[tone as usize].tri([centre, stone.plane.on(a, lift), stone.plane.on(d, lift)], nrm);
    }
    true
}

/// The paint of one stone's top: broad blots a tone darker or paler than the
/// stone (a wash is never even), and over them pale worn streaks drawn out
/// along the slab's grain, most of them on the bigger stones.
fn mottle(bins: &mut Bins, stone: &Stone, k: usize, job: &Job) {
    let mut rng = Rng(hash(job.seed ^ (k as u32 + 1).wrapping_mul(0x3b9a_ca07)));
    let others: Vec<Tone> = [Tone::Top, Tone::TopB, Tone::TopC].into_iter().filter(|t| *t != stone.tone).collect();
    for b in 0..((stone.area / 0.004 * rng.range(0.8, 1.3)).round() as usize).max(1) {
        if let Some(c) = spot(&mut rng, &stone.hs, stone.lo, stone.hi, 0.0) {
            let at = (c, rng.range(0.02, 0.05).min(stone.r * 0.6), rng.range(1.0, 2.0));
            let tone = others[rng.pick(others.len())];
            let turn = rng.range(0.0, TAU);
            blot(bins, stone, job, at, (k * 64 + b) as f32 * 2.3 + 0.5, (tone, MOTTLE), turn);
        }
    }
    let count = (stone.area / 0.016 * job.wear * rng.range(0.6, 1.4)).round() as usize;
    for b in 0..count {
        let Some(c) = spot(&mut rng, &stone.hs, stone.lo, stone.hi, 0.003) else { continue };
        let (r, long) = (rng.range(0.01, 0.022).min(stone.r * 0.4), rng.range(1.8, 3.4));
        let turn = HATCH + rng.range(-0.25, 0.25);
        blot(bins, stone, job, (c, r, long), (k * 64 + b) as f32 * 3.7, (Tone::Wear, PATCH), turn);
    }
}

/// One stone: its flat top, its rim rolling over to the joint (pale where
/// the stone is most worn), and its sides: upright walls down a joint, split
/// facets on the slab's edge with their own hatching.
fn build(bins: &mut Bins, stone: &Stone, k: usize, job: &Job) {
    let mut rng = Rng(hash(job.seed ^ (k as u32 + 1).wrapping_mul(0x1b87_3593)));
    let rim = &stone.rim;
    let n = rim.len();
    let mut c = [0.0f32; 2];
    for r in rim {
        c = along(c, r.p, 1.0 / n as f32);
    }
    // Each rim point's way in.
    let inn: Vec<P2> = (0..n)
        .map(|i| {
            let (prev, here, next) = (rim[(i + n - 1) % n].p, rim[i].p, rim[(i + 1) % n].p);
            let (a, b) = (unit2(left(sub2(here, prev))), unit2(left(sub2(next, here))));
            let v = [a[0] + b[0], a[1] + b[1]];
            if len2(v) > 0.2 { unit2(v) } else { unit2(sub2(c, here)) }
        })
        .collect();
    // The roll-over's rings, outermost first, then the flat's edge.
    let rings: Vec<Vec<V3>> = (0..ROLL_IN.len())
        .map(|s| (0..n).map(|i| stone.plane.on(along(rim[i].p, inn[i], ROLL_IN[s] * stone.flat), -ROLL_DOWN[s] * stone.roll)).collect())
        .collect();
    let flat: Vec<V3> = (0..n).map(|i| stone.plane.on(along(rim[i].p, inn[i], FLAT_IN * stone.flat), 0.0)).collect();
    let centre = stone.plane.on(c, 0.0);
    let free = |i: usize| rim[i].border && rim[(i + n - 1) % n].border;
    let belly: Vec<V3> = (0..n)
        .map(|i| {
            let (y, out) = if free(i) { (THICK * rng.range(0.4, 0.62), rng.range(-0.002, 0.004)) } else { (THICK * 0.5, 0.0) };
            up(along(rim[i].p, inn[i], -out), y)
        })
        .collect();
    let foot: Vec<V3> = (0..n).map(|i| up(along(rim[i].p, inn[i], if free(i) { rng.range(0.002, 0.009) } else { 0.0 }), 0.0)).collect();
    // A worn stretch of rim: pale where the slow noise says so.
    let worn = |q: P2| value2(q[0] * 9.0 + 4.1, q[1] * 9.0 + 0.7, job.seed ^ 0xa1) > 1.0 - 0.14 * job.wear;
    for i in 0..n {
        let j = (i + 1) % n;
        let out2 = unit2(left(sub2(rim[i].p, rim[j].p)));
        let out = [out2[0], 0.0, out2[1]];
        bins[stone.tone as usize].tri([centre, flat[i], flat[j]], UP);
        bins[stone.tone as usize].quad([rings[2][i], rings[2][j], flat[j], flat[i]], UP);
        bins[stone.tone as usize].quad([rings[1][i], rings[1][j], rings[2][j], rings[2][i]], add(mul(out, 0.5), UP));
        let edge = if worn(rim[i].q) && worn(rim[j].q) { Tone::Wear } else { stone.tone };
        bins[edge as usize].quad([rings[0][i], rings[0][j], rings[1][j], rings[1][i]], add(out, UP));
        let (li, lj) = (rings[0][i], rings[0][j]);
        if !rim[i].border {
            // Near the slab's edge a joint opens down the side to the floor.
            let foot = |p: P2| if p[0].abs().max(p[1].abs()) > HALF - BED_IN - 0.012 { 0.0 } else { BED - 0.004 };
            bins[Tone::Joint as usize].quad([li, lj, up(rim[j].p, foot(rim[j].p)), up(rim[i].p, foot(rim[i].p))], out);
            continue;
        }
        let sides = [Tone::Side, Tone::SideB, Tone::SideC, Tone::Side];
        let (high, low) = (sides[rng.pick(4)], sides[rng.pick(4)]);
        bins[high as usize].quad([li, lj, belly[j], belly[i]], out);
        bins[low as usize].quad([belly[i], belly[j], foot[j], foot[i]], out);
        // Pen work on the facet's four triangles: upright hatching, a pale
        // chip now and then.
        let faces = [(lj, li, belly[j]), (belly[i], belly[j], li), (belly[j], belly[i], foot[j]), (foot[i], foot[j], belly[i])];
        for (f, &(a, b, e)) in faces.iter().enumerate() {
            let nrm = {
                let m = norm(cross(sub(b, a), sub(e, a)));
                if dot(m, out) < 0.0 { mul(m, -1.0) } else { m }
            };
            let at = |s: f32, t: f32| add(add(a, mul(sub(b, a), s)), add(mul(sub(e, a), t), mul(nrm, PROUD)));
            for _ in 0..((rng.range(1.0, 4.0) * job.pen) as usize) {
                let s = rng.range(0.06, 0.9);
                let t0 = rng.range(0.0, 0.5) * (1.0 - s);
                let t1 = (t0 + rng.range(0.3, 1.0)).min(0.97 - s);
                if t1 - t0 > 0.08 {
                    let tone = if rng.unit() < 0.7 { Tone::Ink } else { Tone::Scratch };
                    stroke(&mut bins[tone as usize], at(s, t0), at(s, t1), nrm, rng.range(0.000_7, 0.001_6));
                }
            }
            if f == 0 && rng.unit() < 0.35 * job.wear {
                // A pale chip under the rim, wide at the top.
                let s0 = rng.range(0.0, 0.6);
                let s1 = s0 + rng.range(0.12, 0.35);
                let sm = lerp(s0, s1, rng.range(0.3, 0.7));
                bins[Tone::Wear as usize].tri([at(s0, 0.0), at(s1, 0.0), at(sm, (1.0 - sm) * rng.range(0.12, 0.4))], nrm);
            }
        }
    }
}

/// The pen work on one stone's top: dark and pale hatching along the grain,
/// ink cracks across the bigger stones (now and then right across one),
/// specks, and pale nicks along the rim.
fn pen(bins: &mut Bins, stone: &Stone, k: usize, job: &Job) {
    let mut rng = Rng(hash(job.seed ^ (k as u32 + 1).wrapping_mul(0x68e3_1da4)));
    let nrm = stone.plane.normal();
    let on = |p: P2, lift: f32| stone.plane.on(warp(p, job.seed), lift);
    let count = |per_m2: f32| (per_m2 * stone.area * job.pen * job.density).round() as usize;
    // Hatching: short strokes along the grain.
    for _ in 0..count(3000.0) {
        let Some(a) = spot(&mut rng, &stone.hs, stone.lo, stone.hi, 0.0) else { continue };
        let th = HATCH + rng.range(-0.2, 0.2);
        let b = along(a, [th.cos(), th.sin()], 0.008 + 0.04 * rng.unit().powi(2));
        if let Some((a, b)) = keep_line(a, b, &stone.hs) {
            let tone = if rng.unit() < 0.55 { Tone::Ink } else { Tone::Scratch };
            stroke(&mut bins[tone as usize], on(a, PROUD), on(b, PROUD), nrm, rng.range(0.000_6, 0.001_4));
        }
    }
    // Ink cracks: on the bigger stones, from near the rim inwards, turning
    // as they go; a big flag may be split right across.
    let mid = [0.5 * (stone.lo[0] + stone.hi[0]), 0.5 * (stone.lo[1] + stone.hi[1])];
    let cracks = if stone.r > 0.09 { 2 + rng.pick(3) } else if stone.r > 0.055 { rng.pick(3) } else { usize::from(rng.unit() < 0.3) };
    for c in 0..((cracks as f32 * job.pen).round() as usize) {
        let from = stone.rim[rng.pick(stone.rim.len())].q;
        let mut a = along(from, sub2(mid, from), rng.range(0.02, 0.12));
        let aim = sub2(mid, a);
        let mut th = aim[1].atan2(aim[0]) + rng.range(-0.5, 0.5);
        let across = c == 0 && stone.r > 0.1;
        let links = if across { 14 + rng.pick(6) } else { 3 + rng.pick(6) };
        for l in 0..links {
            let b = along(a, [th.cos(), th.sin()], rng.range(0.008, 0.018));
            let Some((a0, b0)) = keep_line(a, b, &stone.hs) else { break };
            let w = if across { lerp(0.0022, 0.0012, l as f32 / links as f32) } else { lerp(0.0017, 0.0006, l as f32 / links as f32) };
            stroke(&mut bins[Tone::Ink as usize], on(a0, PROUD), on(b0, PROUD), nrm, w);
            // A pale lip beside the crack, as if light caught its edge.
            if rng.unit() < 0.4 {
                let side = unit2(left(sub2(b0, a0)));
                stroke(&mut bins[Tone::Scratch as usize], on(along(a0, side, 0.0018), PROUD), on(along(b0, side, 0.0018), PROUD), nrm, w * 0.5);
            }
            a = b;
            th += rng.range(-0.55, 0.55);
        }
    }
    // Specks, pale and dark.
    for _ in 0..count(1800.0) {
        let Some(a) = spot(&mut rng, &stone.hs, stone.lo, stone.hi, 0.001) else { continue };
        let tone = if rng.unit() < 0.6 { Tone::Scratch } else { Tone::Ink };
        let th = rng.range(0.0, TAU);
        fleck(&mut bins[tone as usize], on(a, PROUD), [th.cos(), 0.0, th.sin()], nrm, rng.range(0.000_8, 0.002));
    }
}

/// The bed under the stones: a dark slab a little in from the slab's edge,
/// its top the floor of the joints.
fn bed(bins: &mut Bins, job: &Job) {
    let base = square(job.seed, BED_IN);
    let mut ring: Vec<P2> = Vec::new();
    for k in 0..base.len() {
        let (a, d) = (base[k], sub2(base[(k + 1) % base.len()], base[k]));
        let steps = ((len2(d) / 0.03 * job.density).ceil() as usize).max(1);
        for s in 0..steps {
            ring.push(warp(along(a, d, s as f32 / steps as f32), job.seed));
        }
    }
    let n = ring.len();
    for k in 0..n {
        let (a, b) = (ring[k], ring[(k + 1) % n]);
        bins[Tone::Bed as usize].tri([[0.0, BED, 0.0], up(a, BED), up(b, BED)], UP);
        let out = unit2(left(sub2(a, b)));
        bins[Tone::Bed as usize].quad([up(a, BED), up(b, BED), up(b, 0.0), up(a, 0.0)], [out[0], 0.0, out[1]]);
    }
}

/// A pebble at `c`: a faceted lump about `r` across, two rings of corners
/// between a top and a bottom point.
fn pebble(bin: &mut Bin, c: V3, r: f32, rng: &mut Rng) {
    let sides = if r > 0.004 { 5 } else { 4 };
    let turn = rng.range(0.0, TAU);
    let ring = |rng: &mut Rng, y: f32, wide: f32, half: f32| -> Vec<V3> {
        (0..sides)
            .map(|i| {
                let th = turn + TAU * (i as f32 + half) / sides as f32;
                let w = r * wide * rng.range(0.78, 1.12);
                [c[0] + th.cos() * w, c[1] + r * y * rng.range(0.8, 1.2), c[2] + th.sin() * w]
            })
            .collect()
    };
    let (high, low) = (ring(rng, 0.38, 0.8, 0.0), ring(rng, -0.3, 1.0, 0.5));
    let (top, bottom) = (add(c, [0.0, r * rng.range(0.7, 0.95), 0.0]), add(c, [0.0, -r * 0.8, 0.0]));
    for i in 0..sides {
        let j = (i + 1) % sides;
        bin.tri([top, high[i], high[j]], sub(high[i], sub(c, [0.0, r, 0.0])));
        bin.tri([high[i], low[i], high[j]], sub(low[i], c));
        bin.tri([high[j], low[i], low[j]], sub(low[j], c));
        bin.tri([bottom, low[j], low[i]], sub(low[i], add(c, [0.0, r, 0.0])));
    }
}

/// The pebbles: loose stones on the bed wherever no stone lies, each as wide
/// as the joint round it lets it be.
fn pebbles(bins: &mut Bins, stones: &[Stone], job: &Job) {
    let mut rng = Rng(hash(job.seed ^ 0x0b5e_55ed));
    let loops: Vec<Vec<P2>> = stones.iter().map(|p| p.rim.iter().map(|r| r.p).collect()).collect();
    let boxes: Vec<(P2, P2)> = loops
        .iter()
        .map(|l| l.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])])))
        .collect();
    let reach = HALF - BED_IN - 0.006;
    let mut laid: Vec<(P2, f32)> = Vec::new();
    for _ in 0..((16_000.0 * job.density) as usize) {
        let q = [rng.range(-reach, reach), rng.range(-reach, reach)];
        let p = warp(q, job.seed);
        if p[0].abs() > reach || p[1].abs() > reach {
            continue;
        }
        let near = |k: usize, pad: f32| p[0] > boxes[k].0[0] - pad && p[0] < boxes[k].1[0] + pad && p[1] > boxes[k].0[1] - pad && p[1] < boxes[k].1[1] + pad;
        if (0..loops.len()).any(|k| near(k, 0.0) && inside(&loops[k], p)) {
            continue;
        }
        let clear = (0..loops.len()).filter(|k| near(*k, 0.02)).map(|k| off(&loops[k], p)).fold(0.02, f32::min);
        let r = (clear * 0.95).min(0.007) * rng.range(0.6, 1.0);
        if r < 0.0022 || laid.iter().any(|(c, s)| len2(sub2(*c, p)) < (r + s) * 0.9) {
            continue;
        }
        laid.push((p, r));
        let tone = if rng.unit() < 0.55 { Tone::Pebble } else { Tone::PebbleB };
        pebble(&mut bins[tone as usize], up(p, BED + r * 0.4), r, &mut rng);
    }
}

/// A tone's paint under `look`: the stone recipe's layered stone in the
/// tone's colour, its veins a shade darker. Ink, scratches, the joints and
/// the bed are plain.
fn paint(tone: Tone, seed: u32, look: &Look) -> Surface {
    let lin = |c: [u8; 3], k: f32| -> [f32; 3] { std::array::from_fn(|i| (srgb_to_linear(c[i]) * look.gain * k).clamp(0.0, 1.0)) };
    let plain = matches!(tone, Tone::Ink | Tone::Scratch | Tone::Bed | Tone::Joint);
    let c = PALETTE[tone as usize];
    let grain = if plain { 0.0 } else { look.grain.clamp(0.0, 1.0) };
    let mut s = presets::ROCK_SLATE
        .extras(0)
        .set_colour(0, lin(c, 1.0))
        .set_colour(1, lin(c, 0.86))
        .set_colour(2, lin(c, 0.7))
        .number(0, look.rough)
        .number(1, 0.35 * grain)
        .number(4, grain)
        .number(5, 0.0)
        .seed(seed ^ (tone as u32 + 1).wrapping_mul(0x9e37))
        .scale(1.0);
    s.roughness = look.rough;
    s
}

/// The cobblestones as a paint for any mesh (a street, a yard, a square):
/// the catalogue's own row, the masonry recipe laying its cobbles. A game
/// lists the `masonry` recipe to draw it.
pub fn surface(seed: u32) -> Surface {
    presets::STONEWORK_COBBLE.seed(seed)
}

/// [`piece`] under a look of your own.
pub fn piece_with(seed: u32, density: f32, look: &Look) -> Vec<Part> {
    let density = density.clamp(0.25, 1.0);
    let job = Job { seed, density, wear: look.wear.clamp(0.0, 1.5), pen: look.pen.clamp(0.0, 1.5) };
    let mut stones: Vec<(usize, Stone)> = Vec::new();
    for (k, c) in cells(seed).iter().enumerate() {
        let (rim, round) = outline(c, k, seed, density);
        if rim.len() < 3 {
            continue;
        }
        let size = area(&rim.iter().map(|x| x.p).collect::<Vec<P2>>());
        if size < MIN_AREA {
            continue;
        }
        // How far in from its rim the stone's middle lies: a small stone
        // takes a smaller share of the roll-over's insets.
        let mid = round.iter().fold([0.0f32; 2], |m, p| along(m, *p, 1.0 / round.len() as f32));
        let inner = off(&round, mid);
        let flat = (inner / (FLAT_IN * 1.8)).clamp(0.3, 1.0);
        let roll = lerp(1.25, 1.0, flat);
        let mut rng = Rng(hash(seed ^ (k as u32 + 1).wrapping_mul(0x7f4a_7c15)));
        let (tx, tz) = (rng.range(-0.012, 0.012), rng.range(-0.012, 0.012));
        let y = THICK - 0.003 + rng.range(-0.003, 0.003);
        let tone = [Tone::Top, Tone::TopB, Tone::TopC, Tone::Top][rng.pick(4)];
        let plane = Plane { y: y - tx * mid[0] - tz * mid[1], tx, tz };
        let (lo, hi) = round.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
        let hs = halves(&round, FLAT_IN * flat + 0.002);
        stones.push((k, Stone { rim, plane, tone, hs, flat, roll, lo, hi, area: size, r: c.r }));
    }
    let mut bins: Bins = Default::default();
    bed(&mut bins, &job);
    for (k, s) in &stones {
        mottle(&mut bins, s, *k, &job);
        build(&mut bins, s, *k, &job);
        pen(&mut bins, s, *k, &job);
    }
    let stones: Vec<Stone> = stones.into_iter().map(|(_, s)| s).collect();
    pebbles(&mut bins, &stones, &job);
    bins.into_iter().zip(ALL).filter(|(b, _)| !b.mesh.indices.is_empty()).map(|(b, t)| Part::surfaced_uv(b.mesh, paint(t, seed, look), b.uvs)).collect()
}

/// The slab of cobblestones: standing on y = 0 with its middle at the
/// origin, its sides along x and z. `density` thins the mesh (1 = the
/// default, the High tier).
pub fn piece(seed: u32, density: f32) -> Vec<Part> {
    piece_with(seed, density, &Look::DEFAULT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tris(v: &[Part]) -> u32 {
        v.iter().map(|p| p.mesh.triangles()).sum()
    }

    #[test]
    fn the_slab_is_whole_and_within_the_budget() {
        let parts = piece(SEED, 1.0);
        assert_eq!(parts.len(), TONES, "every tone drawn");
        let n = tris(&parts);
        println!("cobblestones triangles: {n}");
        assert!(n > 20_000 && n < 96_000, "triangles {n}");
        for p in &parts {
            assert_eq!(p.uvs.len(), p.mesh.vertices.len(), "a uv for every corner");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())));
            assert!(p.uvs.iter().all(|u| u.iter().all(|x| x.is_finite())));
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            assert!(p.mesh.vertices.iter().all(|v| v[0].abs() < HALF + 0.03 && v[2].abs() < HALF + 0.03 && v[1] > -0.001 && v[1] < THICK + 0.012), "inside its box");
        }
    }

    #[test]
    fn the_stones_come_in_three_sizes_with_open_joints_that_never_overlap() {
        let loops = outlines(SEED, 1.0);
        let sizes: Vec<f32> = loops.iter().map(|l| area(l)).collect();
        let big = sizes.iter().filter(|a| **a > 0.025).count();
        let small = sizes.iter().filter(|a| **a < 0.006).count();
        println!("stones: {}, big {big}, small {small}", loops.len());
        assert!(loops.len() >= 40 && big >= 4 && small >= 6, "stones {} big {big} small {small}", loops.len());
        let (mut open, mut all) = (0, 0);
        for i in 0..160 {
            for j in 0..160 {
                let p = [-0.46 + 0.92 * i as f32 / 159.0, -0.46 + 0.92 * j as f32 / 159.0];
                let hits = loops.iter().filter(|l| inside(l, p)).count();
                assert!(hits <= 1, "two stones overlap at {p:?}");
                all += 1;
                open += usize::from(hits == 0);
            }
        }
        let share = open as f32 / all as f32;
        println!("joints: {share} of the top");
        assert!(share > 0.05 && share < 0.3, "the joints' share of the top: {share}");
        // The stones stand over the bed; the bed and its pebbles lie under
        // the stones' tops.
        let parts = piece(SEED, 1.0);
        let high = |t: Tone| parts[t as usize].mesh.vertices.iter().map(|v| v[1]).fold(f32::MIN, f32::max);
        let low = |t: Tone| parts[t as usize].mesh.vertices.iter().map(|v| v[1]).fold(f32::MAX, f32::min);
        assert!(low(Tone::Top) > BED + 0.005 && high(Tone::Top) <= THICK + 0.01);
        assert!((high(Tone::Bed) - BED).abs() < 1e-5);
        assert!(low(Tone::Pebble) > BED - 0.008 && high(Tone::Pebble) < THICK - 0.01, "the pebbles lie in the joints");
        assert!(low(Tone::Side) < 0.001, "the edge stones reach the floor");
    }

    #[test]
    fn the_same_seed_makes_the_same_slab() {
        let (a, b) = (piece(5, 0.5), piece(5, 0.5));
        assert_eq!(a.len(), b.len());
        for (p, q) in a.iter().zip(&b) {
            assert_eq!(p.mesh.vertices, q.mesh.vertices);
            assert_eq!(p.mesh.indices, q.mesh.indices);
        }
        let c = piece(6, 0.5);
        assert!(a.iter().zip(&c).any(|(p, q)| p.mesh.vertices != q.mesh.vertices), "another seed, another slab");
        assert!(tris(&piece(SEED, 0.5)) < tris(&piece(SEED, 1.0)), "a thinner mesh at a lower density");
    }

    #[test]
    fn the_paint_is_one_cold_slate_from_ink_to_a_pale_streak() {
        let look = Look::DEFAULT;
        let lum = |t: Tone| {
            let c = paint(t, SEED, &look).colour(0);
            0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
        };
        let order = [Tone::Ink, Tone::Bed, Tone::Joint, Tone::SideB, Tone::Side, Tone::SideC, Tone::TopB, Tone::Top, Tone::TopC, Tone::Wear, Tone::Scratch];
        assert!(order.windows(2).all(|w| lum(w[0]) < lum(w[1])), "from ink to a pale streak");
        assert_eq!(paint(Tone::Top, SEED, &look).block[0], presets::ROCK_SLATE.block[0], "the stone recipe");
        let s = surface(SEED);
        assert_eq!(s.block[0], presets::STONEWORK_COBBLE.block[0], "the catalogue's cobbles for any mesh");
        // A cold slate: blue over red in every tone.
        assert!(PALETTE.iter().all(|c| c[2] > c[0]));
        // No pen work without the pen, no worn streaks without the wear.
        let bare = piece_with(SEED, 1.0, &Look { pen: 0.0, ..look });
        assert!(tris(&bare) + 8000 < tris(&piece(SEED, 1.0)), "the pen work is geometry");
        let fresh = piece_with(SEED, 1.0, &Look { wear: 0.0, pen: 0.0, ..look });
        assert!(tris(&fresh) + 300 < tris(&bare), "the wear is geometry");
    }
}
