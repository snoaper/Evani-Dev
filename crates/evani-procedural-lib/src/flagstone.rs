// evani-block material: material-flagstone-paving 90
// evani-block seed: flagstone::SEED
// evani-block heap: flagstone::piece(seed, 1.0)
//! Flagstone paving (Evani.commons column 187, Gothic Hand-Drawn, 2026-12-02):
//! the catalogue's `stonework.flagstone` ("Flagstone paving", buildings,
//! stonework) shown the way its reference shows it: one square of laid
//! paving, a metre and a fifth across, lifted out whole and set on the
//! floor, drawn in ink. A material item, so a studio shot, the Material
//! library or a game shows the flagstones on a real piece at their real
//! scale.
//!
//! The paving is real geometry down to half a millimetre:
//!
//! - **The flags.** Big irregular slabs, about a quarter to a third of a
//!   metre across, with small stones filling the room between them: one
//!   power diagram (a Voronoi diagram whose cells grow with their points'
//!   weights), heavy points for the big flags on a loose grid and light
//!   points for the fillers wherever a gap is left. Every cell is cut a
//!   joint's half-width short of its neighbour and its corners are rounded
//!   off, so the joints run one to one and a half centimetres wide and open
//!   out where three stones meet. The whole plan is drawn out by one slow
//!   noise, so the joints wander and both sides of a joint wander together.
//! - **Each flag** lies a few millimetres higher or lower than its
//!   neighbours and tilts a little; its top is gently domed and its rim falls
//!   away in a rounded bevel before its side drops into the joint. On the
//!   square's edge a flag's side falls to the floor in upright facets.
//! - **The joints** are filled nearly to the top with a dark bed and loose
//!   grit: faceted pebbles from a few millimetres to a centimetre.
//! - **The wear.** Pale flaked patches lie on the flags, most near a rim,
//!   each a ragged blot with a scatter of pale flecks round it and its edge
//!   partly inked; a few flags carry a hairline crack.
//! - **Pen work** is geometry too: thousands of thin lens-shaped strokes
//!   half a millimetre proud of the stone, dark and pale streaks along each
//!   flag's own grain, specks and pits, and upright hatching down the sides.
//!
//! The paint is the catalogue row ([`presets::STONEWORK_FLAGSTONE`], the
//! masonry recipe's flagstones) in thirteen tones of one cold blue-grey slate
//! ([`PALETTE`]), so a game that lists the `masonry` recipe draws it the same;
//! the recipe's own drawn joints are hidden (every colour the same, no joint
//! depth), the joints being real. [`surface`] is the flagstone for any other
//! mesh, the recipe's joints on.
//!
//! [`piece`] is the whole square, its middle at the origin, standing on y = 0.

use std::f32::consts::TAU;

use evani_procedural::Part;
use evani_procedural::noise::{hash, value2};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The square's side, half of it and its thickness (m).
pub const SIDE: f32 = 1.2;
pub const HALF: f32 = 0.6;
pub const THICK: f32 = 0.07;
/// The height of the joints' bed of grit (m).
pub const BED: f32 = 0.052;
/// The seed the paving is scored at (column 187).
pub const SEED: u32 = 187;

/// Big flags along a side.
const FLAGS: usize = 4;
/// How many filler stones are tried for, at most.
const FILLERS: usize = 34;
/// A rim point every so far along a joint (m).
const STEP: f32 = 0.012;
/// The rounded rim: how far in the flat top starts and the bevel's middle
/// ring lies, and how far each drops (m).
const BEVEL: f32 = 0.011;
const BEVEL_MID: f32 = 0.0042;
const DROP_MID: f32 = 0.0022;
const DROP: f32 = 0.0068;
/// How far a flag's middle stands above its rim's flat (m).
const DOME: f32 = 0.0035;
/// How far the mottling, the pale patches over it and the pen strokes over
/// those stand off the stone (m).
const MOTTLE: f32 = 0.000_3;
const PATCH: f32 = 0.000_6;
const PROUD: f32 = 0.000_9;
/// How far in from the square's edge the bed's own side stands (m).
const BED_IN: f32 = 0.014;
/// The heading most flags' grain runs along (radians from +x towards +z).
const GRAIN: f32 = 0.75;

/// How many paints the paving uses.
pub const TONES: usize = 13;

/// Which paint a face takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// The flags' tops, three tones.
    Top = 0,
    TopB = 1,
    TopC = 2,
    /// The pale flaked patches and flecks.
    Wear = 3,
    /// The sides on the square's edge, three tones.
    Side = 4,
    SideB = 5,
    SideC = 6,
    /// The flags' sides down into the joints.
    Joint = 7,
    /// The bed of the joints.
    Bed = 8,
    /// The grit in the joints, two tones.
    Grit = 9,
    GritB = 10,
    /// Ink: the dark pen strokes.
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
    Tone::Grit,
    Tone::GritB,
    Tone::Ink,
    Tone::Scratch,
];

/// The tones' colours (sRGB bytes): one cold blue-grey slate from ink to a
/// pale flaked patch, each as dark as its paint must be to draw at the
/// reference's tone under the studio's key and fill.
pub const PALETTE: [[u8; 3]; TONES] = [
    [70, 75, 89],
    [61, 66, 79],
    [80, 85, 100],
    [146, 152, 168],
    [44, 47, 57],
    [37, 40, 49],
    [52, 56, 66],
    [20, 22, 27],
    [11, 12, 15],
    [74, 78, 90],
    [50, 53, 63],
    [8, 9, 12],
    [128, 134, 150],
];

/// How the flagstones are painted and drawn: every value a game or a studio
/// may tune.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// A multiplier on every tone (1: [`PALETTE`] as it is).
    pub gain: f32,
    /// The stone's roughness (0..1).
    pub rough: f32,
    /// How much the recipe's own surface noise mottles each tone (0..1).
    pub mottle: f32,
    /// How much of the tops is flaked pale (1: as scored, 0: none).
    pub wear: f32,
    /// How much pen work is drawn (1: all of it, 0: none).
    pub pen: f32,
    /// How much grit lies in the joints (1: as scored, 0: none).
    pub grit: f32,
}

impl Look {
    /// The look the paving is scored at.
    pub const DEFAULT: Look = Look { gain: 1.0, rough: 0.85, mottle: 0.6, wear: 1.0, pen: 1.0, grit: 1.0 };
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

fn mix2(a: P2, b: P2, t: f32) -> P2 {
    along(a, sub2(b, a), t)
}

fn dot2(a: P2, b: P2) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

fn unit2(v: P2) -> P2 {
    let l = v[0].hypot(v[1]);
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

/// One side of a cell: on the square's edge, or along a joint with this
/// much of the joint's width cut from the cell (m).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Edge {
    border: bool,
    gap: f32,
}

/// One stone before its outline is drawn out: its corners (each with the
/// side that starts there), from +x towards +z, and whether it is a big
/// flag.
struct Cell {
    big: bool,
    poly: Vec<(P2, Edge)>,
}

/// `poly` cut back to the side of the line through `m` that `n` points away
/// from, `off` short of it; the cut is a side of kind `edge`.
fn cut(poly: &[(P2, Edge)], m: P2, n: P2, off: f32, edge: Edge) -> Vec<(P2, Edge)> {
    let d = |p: P2| dot2(sub2(p, m), n) + off;
    let mut out = Vec::with_capacity(poly.len() + 2);
    for (k, &(a, ea)) in poly.iter().enumerate() {
        let b = poly[(k + 1) % poly.len()].0;
        let (da, db) = (d(a), d(b));
        if da <= 0.0 {
            out.push((a, ea));
            if db > 0.0 {
                out.push((along(a, sub2(b, a), da / (da - db)), edge));
            }
        } else if db <= 0.0 {
            out.push((along(a, sub2(b, a), da / (da - db)), ea));
        }
    }
    out
}

/// The square's outline: its corners cut back a little, from +x towards +z.
fn square(seed: u32, inset: f32) -> Vec<P2> {
    let h = HALF - inset;
    let corners: [P2; 4] = [[-h, -h], [h, -h], [h, h], [-h, h]];
    let mut out = Vec::with_capacity(8);
    for k in 0..4 {
        let c = 0.012 + 0.016 * unit(hash(seed ^ (k as u32 + 1).wrapping_mul(0x51f1)));
        let (prev, here, next) = (corners[(k + 3) % 4], corners[k], corners[(k + 1) % 4]);
        out.push(along(here, unit2(sub2(prev, here)), c));
        out.push(along(here, unit2(sub2(next, here)), c));
    }
    out
}

/// How much of a joint's width is cut from each of the two stones it parts
/// (m): half a joint of about one to one and a quarter centimetres.
fn gap(seed: u32, a: usize, b: usize) -> f32 {
    let h = hash(seed ^ ((a.min(b) * 977 + a.max(b) + 1) as u32).wrapping_mul(0x85eb_ca6b));
    lerp(0.0038, 0.006, unit(h))
}

/// A stone's point: where it is and how heavy (its weight, m2: a power
/// diagram's squared radius).
#[derive(Debug, Clone, Copy)]
struct Site {
    p: P2,
    w: f32,
    big: bool,
}

/// The stones' points for `seed`: a loose grid of heavy flags and light
/// fillers wherever a gap is left between them.
fn sites(seed: u32) -> Vec<Site> {
    let mut rng = Rng(hash(seed ^ 0xf1a6));
    let pitch = SIDE / FLAGS as f32;
    let mut out: Vec<Site> = Vec::with_capacity(FLAGS * FLAGS + FILLERS);
    for i in 0..FLAGS {
        for j in 0..FLAGS {
            let p = [-HALF + (i as f32 + 0.5 + rng.range(-0.24, 0.24)) * pitch, -HALF + (j as f32 + 0.5 + rng.range(-0.24, 0.24)) * pitch];
            let r = pitch * rng.range(0.36, 0.52);
            out.push(Site { p, w: r * r, big: true });
        }
    }
    // Fillers: tried at random, kept where they lie outside every flag's
    // circle and clear of the other fillers.
    let mut tries = 0;
    while out.len() < FLAGS * FLAGS + FILLERS && tries < 4000 {
        tries += 1;
        let p = [rng.range(-HALF + 0.02, HALF - 0.02), rng.range(-HALF + 0.02, HALF - 0.02)];
        let r = rng.range(0.045, 0.085);
        let clear = out.iter().all(|s| {
            let d = (s.p[0] - p[0]).hypot(s.p[1] - p[1]);
            if s.big { d * d - s.w > (r * 1.4) * (r * 1.4) } else { d > (r + s.w.sqrt()) * 1.25 }
        });
        if clear {
            out.push(Site { p, w: r * r, big: false });
        }
    }
    out
}

/// The square's stones for `seed`: each the power cell of its point, cut
/// back half a joint from each neighbour.
fn cells(seed: u32) -> Vec<Cell> {
    let sites = sites(seed);
    let outline = square(seed, 0.0);
    let mut out = Vec::with_capacity(sites.len());
    for (i, s) in sites.iter().enumerate() {
        let mut poly: Vec<(P2, Edge)> = outline.iter().map(|p| (*p, Edge { border: true, gap: 0.0 })).collect();
        for (j, t) in sites.iter().enumerate() {
            let d = sub2(t.p, s.p);
            let len = d[0].hypot(d[1]);
            if i == j || poly.len() < 3 || len < 1e-5 {
                continue;
            }
            // The radical axis: where both points' power is the same.
            let x = (len * len + s.w - t.w) / (2.0 * len);
            let g = gap(seed, i, j);
            poly = cut(&poly, along(s.p, unit2(d), x), unit2(d), g, Edge { border: false, gap: g });
        }
        if poly.len() >= 3 {
            out.push(Cell { big: s.big, poly: round(&poly, if s.big { 1 } else { 2 }) });
        }
    }
    out
}

/// `poly`'s corners rounded off by cutting each corner `times` times (a
/// fifth of each side either side of it): a corner cut joins two joints and
/// is a joint. A corner on the square's edge (either side of it the edge)
/// stays sharp, so the flags along the edge keep their whole outer side and
/// the square's edge runs straight, broken only by the joints' notches.
fn round(poly: &[(P2, Edge)], times: usize) -> Vec<(P2, Edge)> {
    let mut p = poly.to_vec();
    for _ in 0..times {
        let n = p.len();
        let mut out = Vec::with_capacity(n * 2);
        for k in 0..n {
            let (prev, before) = p[(k + n - 1) % n];
            let (here, e) = p[k];
            let next = p[(k + 1) % n].0;
            if before.border || e.border {
                out.push((here, e));
                continue;
            }
            out.push((mix2(prev, here, 0.8), Edge { border: false, gap: before.gap.max(e.gap) }));
            out.push((mix2(here, next, 0.2), e));
        }
        p = out;
    }
    p
}

/// The plan drawn out: every point moved by one slow noise (and finer ones
/// over it), so the joints wander and both sides of a joint wander together.
fn warp(p: P2, seed: u32) -> P2 {
    let w = |f: f32, a: f32, s: u32| -> P2 {
        [(value2(p[0] * f + 3.1, p[1] * f + 7.7, seed ^ s) - 0.5) * 2.0 * a, (value2(p[0] * f + 11.3, p[1] * f + 1.9, seed ^ s ^ 0x55) - 0.5) * 2.0 * a]
    };
    let (a, b, c) = (w(4.0, 0.011, 0x1a), w(11.0, 0.005, 0x2b), w(29.0, 0.0018, 0x3c));
    [p[0] + a[0] + b[0] + c[0], p[1] + a[1] + b[1] + c[1]]
}

/// How far a joint's lip is chipped back, at most, for the width cut from
/// its stone (m).
fn chip(gap: f32) -> f32 {
    (gap * 0.4).min(0.003)
}

/// One point of a stone's drawn-out outline.
#[derive(Debug, Clone, Copy)]
struct Rim {
    /// Where it is on the square, and where it was before the plan was
    /// drawn out.
    p: P2,
    q: P2,
    /// The side that starts here: on the square's edge, or along a joint.
    border: bool,
}

/// A stone's outline drawn out: a point every [`STEP`] along a joint, its
/// lip chipped back a little; on the square's edge a point every two to
/// four centimetres, each set in a little (the side's facets).
fn outline(cell: &Cell, k: usize, seed: u32, density: f32) -> Vec<Rim> {
    let mut rng = Rng(hash(seed ^ (k as u32 + 1).wrapping_mul(0x2c1b_3c6d)));
    let n = cell.poly.len();
    let mut rim = Vec::new();
    let mut carry = 0.0f32;
    for (i, &(a, e)) in cell.poly.iter().enumerate() {
        let d = sub2(cell.poly[(i + 1) % n].0, a);
        let len = d[0].hypot(d[1]);
        if len < 1e-6 {
            continue;
        }
        let (d, inn) = (unit2(d), unit2(left(d)));
        // Rounded corners are many short sides: a point only every step.
        if carry <= 0.0 || e.border {
            rim.push(Rim { p: warp(a, seed), q: a, border: e.border });
            carry = STEP / density;
        }
        if e.border {
            let mut t = rng.range(0.014, 0.03) / density;
            while t < len - 0.01 {
                let q = along(along(a, d, t), inn, rng.range(0.0, 0.006));
                rim.push(Rim { p: warp(q, seed), q, border: true });
                t += rng.range(0.018, 0.04) / density;
            }
            carry = 0.0;
        } else {
            let mut t = carry;
            while t < len {
                let on = along(a, d, t);
                let q = along(on, inn, value2(on[0] * 80.0, on[1] * 80.0, seed ^ (k as u32 * 31 + 5)) * chip(e.gap));
                rim.push(Rim { p: warp(q, seed), q, border: false });
                t += STEP / density;
            }
            carry = t - len;
        }
    }
    rim
}

/// The area a closed outline holds (m2).
fn area(rim: &[Rim]) -> f32 {
    let n = rim.len();
    (0..n).map(|k| rim[k].p[0] * rim[(k + 1) % n].p[1] - rim[(k + 1) % n].p[0] * rim[k].p[1]).sum::<f32>().abs() * 0.5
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
        let c = along(a, d, t);
        best = best.min((p[0] - c[0]).hypot(p[1] - c[1]));
    }
    best
}

/// The drawn-out outlines of the paving's stones for `seed` at mesh density
/// `density`: closed loops that never overlap, the joints between them.
pub fn outlines(seed: u32, density: f32) -> Vec<Vec<P2>> {
    let density = density.clamp(0.25, 1.0);
    cells(seed).iter().enumerate().map(|(k, c)| outline(c, k, seed, density)).filter(|r| r.len() >= 3 && area(r) > MIN_AREA).map(|r| r.iter().map(|x| x.p).collect()).collect()
}

/// A stone smaller than this is left out: grit lies where it was (m2).
const MIN_AREA: f32 = 0.0012;

/// A flag's top: a plane a little off level.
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

/// A side of a stone before it was drawn out, as a line a point must keep
/// this far inside of to lie well on the stone's flat.
#[derive(Debug, Clone, Copy)]
struct Half {
    a: P2,
    inn: P2,
    margin: f32,
}

/// The lines that keep a point on the flat of `cell`'s top (its corners
/// before rounding are cut back by the rounding itself, so the halves are
/// taken from the rounded outline's longer sides).
fn halves(cell: &Cell) -> Vec<Half> {
    let n = cell.poly.len();
    (0..n)
        .filter_map(|i| {
            let (a, e) = cell.poly[i];
            let d = sub2(cell.poly[(i + 1) % n].0, a);
            (d[0].hypot(d[1]) > 1e-5).then(|| Half { a, inn: unit2(left(d)), margin: if e.border { 0.014 } else { chip(e.gap) + BEVEL + 0.004 } })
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
/// `lo`..`hi` round the stone), if one is found.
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

/// A speck at `c` on a face whose outside is `n`: a small diamond, `r` from
/// its middle to its points along `d`.
fn speck(bin: &mut Bin, c: V3, d: V3, n: V3, r: f32) {
    let side = mul(norm(cross(n, d)), r * 0.7);
    let d = mul(norm(d), r);
    bin.quad([add(c, d), add(c, side), sub(c, d), sub(c, side)], n);
}

/// A fleck at `c` on a face whose outside is `n`: a small three-cornered
/// chip pointing along `d`, about `r` across.
fn fleck(bin: &mut Bin, c: V3, d: V3, n: V3, r: f32) {
    let side = mul(norm(cross(n, d)), r * 0.6);
    let d = mul(norm(d), r);
    bin.tri([add(c, d), sub(add(c, side), mul(d, 0.5)), sub(sub(c, side), mul(d, 0.5))], n);
}

/// A pale patch on a stone, before the plan was drawn out.
#[derive(Debug, Clone, Copy)]
struct Blot {
    c: P2,
    r: f32,
}

/// What every part of the paving is built for.
#[derive(Debug, Clone, Copy)]
struct Job {
    seed: u32,
    density: f32,
    wear: f32,
    pen: f32,
    grit: f32,
}

/// One stone, ready to build.
struct Stone {
    rim: Vec<Rim>,
    plane: Plane,
    tone: Tone,
    hs: Vec<Half>,
    /// The box round it before the plan was drawn out, its area (m2) and
    /// its grain's heading.
    lo: P2,
    hi: P2,
    area: f32,
    grain: f32,
    big: bool,
    /// The middle of its top and the ring where its flat meets the bevel
    /// (drawn out), with each rim point's way in.
    c: P2,
    flat: Vec<P2>,
    inn: Vec<P2>,
}

impl Stone {
    /// The stone with its rings worked out from its rim.
    fn new(rim: Vec<Rim>, plane: Plane, tone: Tone, hs: Vec<Half>, frame: (P2, P2, f32), grain: f32, big: bool) -> Stone {
        let n = rim.len();
        let mut c = [0.0f32; 2];
        for r in &rim {
            c = along(c, r.p, 1.0 / n as f32);
        }
        let inn: Vec<P2> = (0..n)
            .map(|i| {
                let (prev, here, next) = (rim[(i + n - 1) % n].p, rim[i].p, rim[(i + 1) % n].p);
                let (a, b) = (unit2(left(sub2(here, prev))), unit2(left(sub2(next, here))));
                let v = [a[0] + b[0], a[1] + b[1]];
                if v[0].hypot(v[1]) > 0.2 { unit2(v) } else { unit2(sub2(c, here)) }
            })
            .collect();
        let flat = (0..n).map(|i| along(rim[i].p, inn[i], BEVEL)).collect();
        let (lo, hi, area) = frame;
        Stone { rim, plane, tone, hs, lo, hi, area, grain, big, c, flat, inn }
    }

    /// How far `p` (drawn out) lies from the middle to the flat's ring, 0 to
    /// 1, along the ray through it.
    fn reach(&self, p: P2) -> f32 {
        let d = sub2(p, self.c);
        let dl = d[0].hypot(d[1]);
        if dl < 1e-6 {
            return 0.0;
        }
        let n = self.flat.len();
        let mut best = f32::MAX;
        for k in 0..n {
            let (a, b) = (sub2(self.flat[k], self.c), sub2(self.flat[(k + 1) % n], self.c));
            // Where the ray along d crosses the side a..b: c + s d = a + u (b - a).
            let e = sub2(b, a);
            let den = d[0] * e[1] - d[1] * e[0];
            if den.abs() < 1e-12 {
                continue;
            }
            let s = (a[0] * e[1] - a[1] * e[0]) / den;
            let u = (a[0] * d[1] - a[1] * d[0]) / den;
            if s > 0.0 && (-1e-4..=1.0001).contains(&u) {
                best = best.min(s);
            }
        }
        if best == f32::MAX { 1.0 } else { (1.0 / best).min(1.0) }
    }

    /// The point on the stone's domed top over `p` (drawn out), `lift` off
    /// it: the same dome the mesh is built as (the middle [`DOME`] up, the
    /// ring halfway three quarters of it, the flat's ring level), so pen
    /// work and patches lie on it.
    fn top(&self, p: P2, lift: f32) -> V3 {
        let t = self.reach(p);
        let h = if t < 0.5 { DOME * (1.0 - 0.5 * t) } else { DOME * 1.5 * (1.0 - t) };
        self.plane.on(p, lift + h)
    }
}

/// One ragged blot on a stone's top: round `at.0`, about `at.1` across and
/// drawn out `at.2` times along a heading of its own, in the tone `paint.0`,
/// `paint.1` off the top. Returns its ring (plan points) if any of it lies
/// on the stone.
fn blot(bins: &mut Bins, stone: &Stone, job: &Job, at: (P2, f32, f32), key: f32, paint: (Tone, f32), rng: &mut Rng) -> Option<Vec<P2>> {
    let ((c, r, long), (tone, lift)) = (at, paint);
    let turn = rng.range(0.0, TAU);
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
        return None;
    }
    let nrm = stone.plane.normal();
    let centre = stone.top(warp(c, job.seed), lift);
    let drawn: Vec<P2> = ring.iter().map(|p| warp(*p, job.seed)).collect();
    for i in 0..drawn.len() {
        let (a, d) = (drawn[i], drawn[(i + 1) % drawn.len()]);
        bins[tone as usize].tri([centre, stone.top(a, lift), stone.top(d, lift)], nrm);
    }
    Some(drawn)
}

/// The paint of one stone's top: broad blots a tone darker or paler than
/// the stone (a wash is never even), and over them the pale flaked patches,
/// ragged blots most of them near the rim, each with a scatter of pale
/// flecks round it and part of its edge inked. Returns the pale patches (a
/// bevel under one is pale too).
fn wear(bins: &mut Bins, stone: &Stone, k: usize, job: &Job) -> Vec<Blot> {
    let mut rng = Rng(hash(job.seed ^ (k as u32 + 1).wrapping_mul(0x3b9a_ca07)));
    let n = stone.rim.len();
    let mid = [0.5 * (stone.lo[0] + stone.hi[0]), 0.5 * (stone.lo[1] + stone.hi[1])];
    let others: Vec<Tone> = [Tone::Top, Tone::TopB, Tone::TopC].into_iter().filter(|t| *t != stone.tone).collect();
    for b in 0..((stone.area / 0.007 * rng.range(0.7, 1.3)).round() as usize) {
        if let Some(c) = spot(&mut rng, &stone.hs, stone.lo, stone.hi, 0.0) {
            let at = (c, rng.range(0.03, 0.08), rng.range(1.0, 2.4));
            let tone = others[rng.pick(others.len())];
            blot(bins, stone, job, at, (k * 64 + b) as f32 * 2.3 + 0.5, (tone, MOTTLE), &mut rng);
        }
    }
    let count = (stone.area / 0.02 * job.wear * rng.range(0.4, 1.6)).round() as usize;
    let mut blots = Vec::new();
    let nrm = stone.plane.normal();
    for b in 0..count {
        // Near the rim: most of the way from the middle to a rim point.
        let towards = stone.rim[rng.pick(n)].q;
        let c = along(mid, sub2(towards, mid), rng.range(0.4, 0.95));
        let (r, long) = (rng.range(0.01, 0.028), rng.range(1.0, 1.8));
        if within(&stone.hs, c) < 0.002 {
            continue;
        }
        let Some(ring) = blot(bins, stone, job, (c, r, long), (k * 64 + b) as f32 * 3.7, (Tone::Wear, PATCH), &mut rng) else { continue };
        // Part of its edge inked: the flake's broken step.
        let m = ring.len();
        let from = rng.pick(m);
        let span = (m as f32 * rng.range(0.25, 0.6) * job.pen) as usize;
        for s in 0..span {
            let (a, d) = (ring[(from + s) % m], ring[(from + s + 1) % m]);
            stroke(&mut bins[Tone::Ink as usize], stone.top(a, PROUD), stone.top(d, PROUD), nrm, 0.0011);
        }
        // The flecks round it.
        for _ in 0..((rng.range(5.0, 12.0) * job.density) as usize) {
            let (th, far) = (rng.range(0.0, TAU), r * rng.range(0.7, 1.7));
            let at = [c[0] + th.cos() * far * long.sqrt(), c[1] + th.sin() * far];
            if within(&stone.hs, at) > 0.003 {
                fleck(&mut bins[Tone::Wear as usize], stone.top(warp(at, job.seed), PATCH), [th.sin(), 0.0, th.cos()], nrm, rng.range(0.0012, 0.003));
            }
        }
        blots.push(Blot { c, r: r * long.sqrt() });
    }
    blots
}

/// One stone: its domed top, its rounded rim (pale where a patch reaches
/// it), and its sides: down into the joint, or broken facets to the floor
/// on the square's edge with their own hatching and chips.
fn build(bins: &mut Bins, stone: &Stone, blots: &[Blot], k: usize, job: &Job) {
    let mut rng = Rng(hash(job.seed ^ (k as u32 + 1).wrapping_mul(0x1b87_3593)));
    let rim = &stone.rim;
    let n = rim.len();
    let (c, inn) = (stone.c, &stone.inn);
    // Each rim point: the flat's edge, the bevel's middle, the lip, and on
    // the square's edge the belly and the foot under it; the flat's ring and
    // a ring halfway to the middle make the dome ([`Stone::top`]).
    let flat: Vec<V3> = stone.flat.iter().map(|p| stone.plane.on(*p, 0.0)).collect();
    let half_way: Vec<V3> = stone.flat.iter().map(|p| stone.plane.on(mix2(*p, c, 0.5), DOME * 0.75)).collect();
    let mid: Vec<V3> = (0..n).map(|i| stone.plane.on(along(rim[i].p, inn[i], BEVEL_MID), -DROP_MID)).collect();
    let lip: Vec<V3> = (0..n).map(|i| stone.plane.on(rim[i].p, -DROP)).collect();
    let free = |i: usize| rim[i].border && rim[(i + n - 1) % n].border;
    let belly: Vec<V3> = (0..n)
        .map(|i| {
            let (y, out) = if free(i) { (THICK * rng.range(0.38, 0.62), rng.range(-0.003, 0.004)) } else { (THICK * 0.5, 0.0) };
            up(along(rim[i].p, inn[i], -out), y)
        })
        .collect();
    let foot: Vec<V3> = (0..n).map(|i| up(along(rim[i].p, inn[i], if free(i) { rng.range(0.003, 0.01) } else { 0.0 }), 0.0)).collect();
    let centre = stone.plane.on(c, DOME);
    let worn = |q: P2| blots.iter().any(|b| (q[0] - b.c[0]).hypot(q[1] - b.c[1]) < b.r * 0.95);
    for i in 0..n {
        let j = (i + 1) % n;
        let out2 = unit2(left(sub2(rim[i].p, rim[j].p)));
        let out = [out2[0], 0.0, out2[1]];
        bins[stone.tone as usize].tri([centre, half_way[i], half_way[j]], UP);
        bins[stone.tone as usize].quad([half_way[i], half_way[j], flat[j], flat[i]], UP);
        let edge = if worn(rim[i].q) && worn(rim[j].q) { Tone::Wear } else { stone.tone };
        bins[edge as usize].quad([flat[i], flat[j], mid[j], mid[i]], add(mul(out, 0.5), UP));
        bins[stone.tone as usize].quad([mid[i], mid[j], lip[j], lip[i]], add(out, mul(UP, 0.5)));
        if !rim[i].border {
            bins[Tone::Joint as usize].quad([lip[i], lip[j], up(rim[j].p, BED - 0.004), up(rim[i].p, BED - 0.004)], out);
            continue;
        }
        let sides = [Tone::Side, Tone::SideB, Tone::SideC, Tone::Side];
        let (high, low) = (sides[rng.pick(4)], sides[rng.pick(4)]);
        bins[high as usize].quad([lip[i], lip[j], belly[j], belly[i]], out);
        bins[low as usize].quad([belly[i], belly[j], foot[j], foot[i]], out);
        // Pen work on the facet's four triangles: upright hatching and a
        // pale chip.
        let faces = [(lip[j], lip[i], belly[j]), (belly[i], belly[j], lip[i]), (belly[j], belly[i], foot[j]), (foot[i], foot[j], belly[i])];
        for (f, &(a, b, e)) in faces.iter().enumerate() {
            let nrm = {
                let m = norm(cross(sub(b, a), sub(e, a)));
                if dot(m, out) < 0.0 { mul(m, -1.0) } else { m }
            };
            let at = |s: f32, t: f32| add(add(a, mul(sub(b, a), s)), add(mul(sub(e, a), t), mul(nrm, PROUD)));
            for _ in 0..((rng.range(2.0, 6.5) * job.pen) as usize) {
                let s = rng.range(0.06, 0.9);
                let t0 = rng.range(0.0, 0.5) * (1.0 - s);
                let t1 = (t0 + rng.range(0.3, 1.0)).min(0.97 - s);
                if t1 - t0 > 0.08 {
                    let tone = if rng.unit() < 0.75 { Tone::Ink } else { Tone::Scratch };
                    stroke(&mut bins[tone as usize], at(s, t0), at(s, t1), nrm, rng.range(0.000_7, 0.001_4));
                }
            }
            if f >= 1 && rng.unit() < 0.12 * job.wear {
                let (s, t) = (rng.range(0.2, 0.4), rng.range(0.2, 0.4));
                let r = (0.16 * sub(e, a)[1].abs()).clamp(0.002, 0.006);
                speck(&mut bins[Tone::Wear as usize], at(s, t), sub(e, a), nrm, r);
            }
        }
    }
}

/// The pen work on one stone's top: streaks along the stone's grain, a
/// hairline crack on some, specks and pits.
fn pen(bins: &mut Bins, stone: &Stone, k: usize, job: &Job) {
    let mut rng = Rng(hash(job.seed ^ (k as u32 + 1).wrapping_mul(0x68e3_1da4)));
    let nrm = stone.plane.normal();
    let on = |p: P2, lift: f32| stone.top(warp(p, job.seed), lift);
    let count = |per_m2: f32| (per_m2 * stone.area * job.pen * job.density).round() as usize;
    // Streaks along the grain, longer ones in bands.
    for _ in 0..count(4600.0) {
        let Some(a) = spot(&mut rng, &stone.hs, stone.lo, stone.hi, 0.0) else { continue };
        let band = value2(a[0] * 9.0 + k as f32, a[1] * 9.0, job.seed ^ 0x3e);
        let th = stone.grain + rng.range(-0.12, 0.12);
        let b = along(a, [th.cos(), th.sin()], 0.008 + (0.03 + 0.05 * band) * rng.unit().powi(2));
        if let Some((a, b)) = keep_line(a, b, &stone.hs) {
            let tone = if rng.unit() < 0.5 + 0.25 * band { Tone::Ink } else { Tone::Scratch };
            stroke(&mut bins[tone as usize], on(a, PROUD), on(b, PROUD), nrm, rng.range(0.000_6, 0.001_3));
        }
    }
    // A hairline crack on one stone in three: from near the rim inwards,
    // turning as it goes.
    if stone.big && rng.unit() < 0.4 * job.pen.min(1.0) {
        let mid = [0.5 * (stone.lo[0] + stone.hi[0]), 0.5 * (stone.lo[1] + stone.hi[1])];
        let from = stone.rim[rng.pick(stone.rim.len())].q;
        let mut a = along(from, sub2(mid, from), 0.06);
        let aim = sub2(mid, a);
        let mut th = aim[1].atan2(aim[0]) + rng.range(-0.5, 0.5);
        let links = 6 + rng.pick(8);
        for l in 0..links {
            let b = along(a, [th.cos(), th.sin()], rng.range(0.008, 0.018));
            let Some((a0, b0)) = keep_line(a, b, &stone.hs) else { break };
            stroke(&mut bins[Tone::Ink as usize], on(a0, PROUD), on(b0, PROUD), nrm, lerp(0.0018, 0.0007, l as f32 / links as f32));
            a = b;
            th += rng.range(-0.6, 0.6);
        }
    }
    // Specks, pale and dark, and a few pits.
    for _ in 0..count(1300.0) {
        let Some(a) = spot(&mut rng, &stone.hs, stone.lo, stone.hi, 0.001) else { continue };
        let tone = if rng.unit() < 0.6 { Tone::Scratch } else { Tone::Ink };
        let th = rng.range(0.0, TAU);
        fleck(&mut bins[tone as usize], on(a, PROUD), [th.cos(), 0.0, th.sin()], nrm, rng.range(0.000_9, 0.002));
    }
    for _ in 0..count(12.0) {
        let Some(a) = spot(&mut rng, &stone.hs, stone.lo, stone.hi, 0.01) else { continue };
        let th = rng.range(0.0, TAU);
        speck(&mut bins[Tone::Ink as usize], on(a, PROUD), [th.cos(), 0.0, th.sin()], nrm, rng.range(0.002, 0.004));
    }
}

/// The joints' bed: a dark slab a little in from the square's edge, its top
/// the floor of the joints.
fn bed(bins: &mut Bins, job: &Job) {
    let base = square(job.seed, BED_IN);
    let mut ring: Vec<P2> = Vec::new();
    for k in 0..base.len() {
        let (a, d) = (base[k], sub2(base[(k + 1) % base.len()], base[k]));
        let steps = ((d[0].hypot(d[1]) / 0.03 * job.density).ceil() as usize).max(1);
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

/// A grain of grit at `c`: a faceted lump about `r` across, two rings of
/// corners between a top and a bottom point.
fn pebble(bin: &mut Bin, c: V3, r: f32, rng: &mut Rng) {
    let sides = if r > 0.0045 { 5 } else { 4 };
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

/// The grit: loose grains on the bed wherever no stone lies, each as wide as
/// the joint round it lets it be.
fn grit(bins: &mut Bins, stones: &[Stone], job: &Job) {
    let mut rng = Rng(hash(job.seed ^ 0x0b5e_55ed));
    let loops: Vec<Vec<P2>> = stones.iter().map(|p| p.rim.iter().map(|r| r.p).collect()).collect();
    let boxes: Vec<(P2, P2)> = loops
        .iter()
        .map(|l| l.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])])))
        .collect();
    let reach = HALF - BED_IN - 0.006;
    let mut laid: Vec<(P2, f32)> = Vec::new();
    for _ in 0..((26_000.0 * job.density * job.grit) as usize) {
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
        let r = (clear * 0.9).min(0.0065) * rng.range(0.55, 1.0);
        if r < 0.0016 || laid.iter().any(|(c, s)| (c[0] - p[0]).hypot(c[1] - p[1]) < (r + s) * 0.9) {
            continue;
        }
        laid.push((p, r));
        let tone = if rng.unit() < 0.55 { Tone::Grit } else { Tone::GritB };
        pebble(&mut bins[tone as usize], up(p, BED + r * 0.4), r, &mut rng);
    }
}

/// A tone's paint under `look`: the catalogue's flagstone (the masonry
/// recipe) in the tone's colour. The recipe's own drawn joints are hidden:
/// stone, mortar and tint all the tone's colour, no joint depth and no
/// colour change from stone to stone, so only its surface noise shows.
fn paint(tone: Tone, seed: u32, look: &Look) -> Surface {
    let lin = |c: [u8; 3]| -> [f32; 3] { std::array::from_fn(|i| (srgb_to_linear(c[i]) * look.gain).clamp(0.0, 1.0)) };
    let c = lin(PALETTE[tone as usize]);
    let mut s = presets::STONEWORK_FLAGSTONE
        .extras(0)
        .set_colour(0, c)
        .set_colour(1, c)
        .set_colour(2, c)
        .number(0, 1.0)
        .number(1, 1.0)
        .number(2, 0.0)
        .number(3, look.mottle.clamp(0.0, 1.0))
        .number(4, look.rough)
        .number(5, 0.0)
        .number(6, 0.0)
        .seed(seed ^ (tone as u32 + 1).wrapping_mul(0x9e37))
        .scale(1.0);
    s.roughness = look.rough;
    s
}

/// The flagstone as a paint for any mesh (a path, a yard, a floor): the
/// catalogue's own flagstone pattern, its joints drawn, in the flags' tone
/// and the joints' (a plain mesh has none of its own). A game lists the
/// `masonry` recipe to draw it.
pub fn surface(seed: u32) -> Surface {
    let lin = |c: [u8; 3]| -> [f32; 3] { std::array::from_fn(|i| srgb_to_linear(c[i])) };
    let mut s = presets::STONEWORK_FLAGSTONE
        .set_colour(0, lin(PALETTE[Tone::Top as usize]))
        .set_colour(1, lin(PALETTE[Tone::Bed as usize]))
        .set_colour(2, lin(PALETTE[Tone::TopC as usize]))
        .seed(seed);
    s.roughness = Look::DEFAULT.rough;
    s
}

/// [`piece`] under a look of your own.
pub fn piece_with(seed: u32, density: f32, look: &Look) -> Vec<Part> {
    let density = density.clamp(0.25, 1.0);
    let job = Job { seed, density, wear: look.wear.clamp(0.0, 1.5), pen: look.pen.clamp(0.0, 1.5), grit: look.grit.clamp(0.0, 1.5) };
    let cells = cells(seed);
    let mut stones: Vec<(usize, Stone)> = Vec::with_capacity(cells.len());
    for (k, c) in cells.iter().enumerate() {
        let rim = outline(c, k, seed, density);
        let size = area(&rim);
        if rim.len() < 3 || size < MIN_AREA {
            continue;
        }
        let (lo, hi) = c.poly.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), (p, _)| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
        let centre = [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])];
        let mut rng = Rng(hash(seed ^ (k as u32 + 1).wrapping_mul(0x7f4a_7c15)));
        let (tx, tz) = if c.big { (rng.range(-0.012, 0.012), rng.range(-0.012, 0.012)) } else { (rng.range(-0.02, 0.02), rng.range(-0.02, 0.02)) };
        let y = THICK - DOME - if c.big { rng.range(0.0, 0.006) } else { rng.range(0.002, 0.009) };
        let mut plane = Plane { y: y - tx * centre[0] - tz * centre[1], tx, tz };
        // Every flag stands proud of its joint: its lowest lip stays 4 mm
        // above the bed, however it is sunk and tilted.
        let lowest = rim.iter().map(|r| plane.at(r.p)).fold(f32::MAX, f32::min);
        plane.y += (BED + 0.004 + DROP - lowest).max(0.0);
        let tone = [Tone::Top, Tone::TopB, Tone::TopC, Tone::Top][rng.pick(4)];
        let grain = GRAIN + rng.range(-0.45, 0.45);
        stones.push((k, Stone::new(rim, plane, tone, halves(c), (lo, hi, size), grain, c.big)));
    }
    let mut bins: Bins = Default::default();
    bed(&mut bins, &job);
    for (k, s) in &stones {
        let blots = wear(&mut bins, s, *k, &job);
        build(&mut bins, s, &blots, *k, &job);
        pen(&mut bins, s, *k, &job);
    }
    let stones: Vec<Stone> = stones.into_iter().map(|(_, s)| s).collect();
    grit(&mut bins, &stones, &job);
    bins.into_iter().zip(ALL).filter(|(b, _)| !b.mesh.indices.is_empty()).map(|(b, t)| Part::surfaced_uv(b.mesh, paint(t, seed, look), b.uvs)).collect()
}

/// The square of flagstone paving: standing on y = 0 with its middle at the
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
    fn the_paving_is_whole_and_within_the_budget() {
        let parts = piece(SEED, 1.0);
        assert_eq!(parts.len(), TONES, "every tone drawn");
        let n = tris(&parts);
        println!("flagstone paving triangles: {n}");
        assert!(n > 20_000 && n < 96_000, "triangles {n}");
        for p in &parts {
            assert_eq!(p.uvs.len(), p.mesh.vertices.len(), "a uv for every corner");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())));
            assert!(p.uvs.iter().all(|u| u.iter().all(|x| x.is_finite())));
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            assert!(p.mesh.vertices.iter().all(|v| v[0].abs() < HALF + 0.03 && v[2].abs() < HALF + 0.03 && v[1] > -0.001 && v[1] < THICK + 0.004), "inside its box");
        }
    }

    #[test]
    fn big_flags_and_small_fillers_with_real_joints_that_never_overlap() {
        let loops = outlines(SEED, 1.0);
        let areas: Vec<f32> = loops
            .iter()
            .map(|l| {
                let n = l.len();
                (0..n).map(|k| l[k][0] * l[(k + 1) % n][1] - l[(k + 1) % n][0] * l[k][1]).sum::<f32>().abs() * 0.5
            })
            .collect();
        let big = areas.iter().filter(|a| **a > 0.03).count();
        let small = areas.iter().filter(|a| **a < 0.015).count();
        println!("stones {}, big {big}, small {small}", loops.len());
        assert!(big >= 10 && small >= 8, "big flags and small fillers: {big} big, {small} small");
        let (mut on, mut open, mut all) = (0, 0, 0);
        for i in 0..160 {
            for j in 0..160 {
                let p = [-0.55 + 1.1 * i as f32 / 159.0, -0.55 + 1.1 * j as f32 / 159.0];
                let hits = loops.iter().filter(|l| inside(l, p)).count();
                assert!(hits <= 1, "two stones overlap at {p:?}");
                all += 1;
                on += hits;
                open += usize::from(hits == 0);
            }
        }
        let share = open as f32 / all as f32;
        println!("joints: {share} of the top");
        assert!(share > 0.03 && share < 0.2, "the joints' share of the top: {share}");
        assert!(on > all * 3 / 4);
        let parts = piece(SEED, 1.0);
        let high = |t: Tone| parts[t as usize].mesh.vertices.iter().map(|v| v[1]).fold(f32::MIN, f32::max);
        let low = |t: Tone| parts[t as usize].mesh.vertices.iter().map(|v| v[1]).fold(f32::MAX, f32::min);
        assert!(low(Tone::Top) > BED && high(Tone::Top) <= THICK + 0.001, "the flags' tops lie between the bed and the top: {} to {}", low(Tone::Top), high(Tone::Top));
        assert!((high(Tone::Bed) - BED).abs() < 1e-5);
        assert!(low(Tone::Grit) > BED - 0.008 && high(Tone::Grit) < THICK, "the grit lies in the joints");
        assert!(low(Tone::Side) < 0.001, "the edge's sides reach the floor");
    }

    #[test]
    fn the_same_seed_makes_the_same_paving() {
        let (a, b) = (piece(5, 0.5), piece(5, 0.5));
        assert_eq!(a.len(), b.len());
        for (p, q) in a.iter().zip(&b) {
            assert_eq!(p.mesh.vertices, q.mesh.vertices);
            assert_eq!(p.mesh.indices, q.mesh.indices);
        }
        let c = piece(6, 0.5);
        assert!(a.iter().zip(&c).any(|(p, q)| p.mesh.vertices != q.mesh.vertices), "another seed, another paving");
        assert!(tris(&piece(SEED, 0.5)) < tris(&piece(SEED, 1.0)), "a thinner mesh at a lower density");
    }

    #[test]
    fn the_paint_is_the_masonry_recipes_flagstone_from_ink_to_a_pale_patch() {
        let look = Look::DEFAULT;
        let lum = |t: Tone| {
            let c = paint(t, SEED, &look).colour(0);
            0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
        };
        let order = [Tone::Ink, Tone::Bed, Tone::Joint, Tone::SideB, Tone::Side, Tone::SideC, Tone::TopB, Tone::Top, Tone::TopC, Tone::Scratch, Tone::Wear];
        assert!(order.windows(2).all(|w| lum(w[0]) < lum(w[1])), "from ink to a pale patch");
        let s = surface(SEED);
        assert_eq!(s.block[0], presets::STONEWORK_FLAGSTONE.block[0], "the masonry recipe");
        assert_eq!(s.block[1], presets::STONEWORK_FLAGSTONE.block[1], "its flagstones");
        let p = paint(Tone::Top, SEED, &look);
        assert_eq!(p.colour(0), p.colour(1), "the recipe's joints are hidden: mortar as the stone");
        assert!(p.number_of(6) < 0.01, "no drawn joint depth");
        // A cold grey: blue over red in every tone.
        assert!(PALETTE.iter().all(|c| c[2] > c[0]));
        // No pen work without the pen, no pale patches without the wear, no
        // grit without the grit.
        let bare = piece_with(SEED, 1.0, &Look { pen: 0.0, ..look });
        assert!(tris(&bare) + 8000 < tris(&piece(SEED, 1.0)), "the pen work is geometry");
        let fresh = piece_with(SEED, 1.0, &Look { wear: 0.0, pen: 0.0, ..look });
        assert!(tris(&fresh) + 300 < tris(&bare), "the wear is geometry");
        let swept = piece_with(SEED, 1.0, &Look { grit: 0.0, ..look });
        assert!(tris(&swept) + 3000 < tris(&piece(SEED, 1.0)), "the grit is geometry");
    }
}
