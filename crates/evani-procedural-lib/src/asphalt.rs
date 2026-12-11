// evani-block material: material-asphalt-cracked 70
// evani-block seed: asphalt::SEED
// evani-block heap: asphalt::piece(seed, 1.0)
//! Cracked asphalt (Evani.commons column 164, Gothic Hand-Drawn, 2026-12-01):
//! the catalogue's `asphalt.cracked` ("Asphalt, cracked", buildings, plaster
//! and concrete) shown the way its reference shows it: one square slab of old
//! road, a metre across and fifteen centimetres thick, lifted out and set on
//! the floor, drawn in ink. A material item, so a studio shot, the Material
//! library or a game shows the asphalt on a real piece at its real scale.
//!
//! The slab is real geometry down to half a millimetre:
//!
//! - **The plates.** The top is broken the way old asphalt breaks (block
//!   cracking: shrinkage splits it into many-sided pieces): thirty-odd cells
//!   round scattered points, gathered into a dozen plates. Between two plates
//!   runs a wide crack, an open gap one to three centimetres across with
//!   upright sides; inside a plate its cells are parted by hairline cracks, a
//!   few millimetres wide. Every crack wanders (the whole plan is drawn out
//!   by one slow noise, so both sides of a crack wander together) and its lips
//!   are chipped a little. Each plate lies a few millimetres higher or lower
//!   than its neighbours and tilts a little, and its rim is chamfered.
//! - **The bed and its rubble.** Under the plates lies a dark bed, three and
//!   a half centimetres down, and on it, in every wide crack, loose stones:
//!   faceted lumps from a few millimetres to two centimetres, each as wide as
//!   the crack lets it be.
//! - **The broken sides.** Where a plate meets the slab's edge it was broken
//!   off: its side falls to the floor in upright facets two to four
//!   centimetres wide, each set in or out a little, bellied halfway down and
//!   tucked under at the foot, in three dark tones. The wide cracks open
//!   through the sides down to the floor.
//! - **The wear.** Pale worn patches lie on the plates, most of them near a
//!   crack, each a ragged blot with a scatter of pale dots round it; where one
//!   reaches a plate's rim the chamfer is pale too. A few small chips stand
//!   proud of the top, and pale drips run down the sides from the rim.
//! - **Pen work** is geometry too: thousands of thin lens-shaped strokes half
//!   a millimetre proud of the asphalt, dark and pale hatching slanting across
//!   the top, short ink cracks running in from the plates' rims, pale and dark
//!   specks of aggregate, and upright hatching down the broken sides.
//!
//! The paint is the catalogue row ([`presets::ASPHALT_CRACKED`], the ground
//! recipe's road) in thirteen tones of one cold blue-grey ([`PALETTE`]), so a
//! game that lists the `ground` recipe draws it the same; the recipe's own
//! drawn cracks are off, the cracks being real. [`surface`] is the asphalt
//! for any other mesh.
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
pub const THICK: f32 = 0.15;
/// The height of the bed the wide cracks open down to (m).
pub const BED: f32 = 0.113;
/// The seed the slab is scored at (column 164).
pub const SEED: u32 = 164;

/// Cells along a side, and plate centres along a side (and a few more).
const CELLS: usize = 6;
const PLATES: usize = 3;
const MORE_PLATES: usize = 3;
/// A rim point every so far along a crack (m).
const STEP: f32 = 0.012;
/// How wide a plate's chamfer is, and how far it drops (m).
const CHAMFER: f32 = 0.0022;
const DROP: f32 = 0.0018;
/// How far the top's mottling, the worn patches over it and the pen strokes
/// over those stand off the asphalt (m).
const MOTTLE: f32 = 0.000_3;
const PATCH: f32 = 0.000_6;
const PROUD: f32 = 0.000_9;
/// How far in from the slab's edge the bed's own side stands (m).
const BED_IN: f32 = 0.028;
/// The heading the top's hatching slants along (radians from +x towards +z).
const HATCH: f32 = 1.2;

/// How many paints the slab uses.
pub const TONES: usize = 13;

/// Which paint a face takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// The plates' tops, three tones.
    Top = 0,
    TopB = 1,
    TopC = 2,
    /// The pale worn patches, chips and drips.
    Wear = 3,
    /// The broken sides, three tones.
    Side = 4,
    SideB = 5,
    SideC = 6,
    /// The cracks' upright sides.
    Crack = 7,
    /// The bed under the plates.
    Tar = 8,
    /// The loose stones in the cracks, two tones.
    Rubble = 9,
    RubbleB = 10,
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
    Tone::Crack,
    Tone::Tar,
    Tone::Rubble,
    Tone::RubbleB,
    Tone::Ink,
    Tone::Scratch,
];

/// The tones' colours (sRGB bytes): one cold blue-grey from ink to a pale
/// worn patch, each as dark as its paint must be to draw at the reference's
/// tone under the studio's key and fill.
pub const PALETTE: [[u8; 3]; TONES] = [
    [58, 61, 68],
    [50, 53, 60],
    [66, 69, 77],
    [98, 102, 111],
    [38, 41, 47],
    [31, 34, 40],
    [46, 49, 56],
    [14, 15, 18],
    [10, 11, 13],
    [54, 57, 64],
    [41, 44, 50],
    [7, 8, 10],
    [116, 120, 130],
];

/// How the asphalt is painted and drawn: every value a game or a studio may
/// tune.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// A multiplier on every tone (1: [`PALETTE`] as it is).
    pub gain: f32,
    /// The asphalt's roughness (0..1).
    pub rough: f32,
    /// How much of the asphalt the recipe draws as small round stones (its
    /// stone amount; none as scored: a pen draws specks, not pebbles).
    pub stones: f32,
    /// How much its grains glint (the recipe's sparkle; none as scored).
    pub sparkle: f32,
    /// How much of the top is worn pale (1: as scored, 0: none).
    pub wear: f32,
    /// How much pen work is drawn (1: all of it, 0: none).
    pub pen: f32,
}

impl Look {
    /// The look the slab is scored at.
    pub const DEFAULT: Look = Look { gain: 1.0, rough: 0.9, stones: 0.0, sparkle: 0.0, wear: 1.0, pen: 1.0 };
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

/// One side of a cell: on the slab's edge, or along a crack with this much
/// of the crack's width cut from the cell (m).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Edge {
    border: bool,
    gap: f32,
}

/// One cell of the slab before its outline is drawn out: its plate, and its
/// corners (each with the side that starts there), from +x towards +z.
struct Cell {
    plate: usize,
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

/// The slab's outline before it is drawn out: a square `inset` in from the
/// slab's own, its corners cut back, from +x towards +z.
fn square(seed: u32, inset: f32) -> Vec<P2> {
    let h = HALF - inset;
    let corners: [P2; 4] = [[-h, -h], [h, -h], [h, h], [-h, h]];
    let mut out = Vec::with_capacity(8);
    for k in 0..4 {
        let c = 0.022 + 0.03 * unit(hash(seed ^ (k as u32 + 1).wrapping_mul(0x51f1)));
        let (prev, here, next) = (corners[(k + 3) % 4], corners[k], corners[(k + 1) % 4]);
        out.push(along(here, unit2(sub2(prev, here)), c));
        out.push(along(here, unit2(sub2(next, here)), c));
    }
    out
}

/// How much of a crack's width is cut from each of the two cells it parts:
/// a wide crack between two plates, a hairline inside one.
fn gap(seed: u32, plates: (usize, usize), cells: (usize, usize)) -> f32 {
    let key = |a: usize, b: usize, k: u32| hash(seed ^ ((a.min(b) * 977 + a.max(b) + 1) as u32).wrapping_mul(k));
    if plates.0 != plates.1 {
        // One plate pair in four is parted by a narrow crack.
        let h = key(plates.0, plates.1, 0x9e37_79b9);
        if unit(h) < 0.25 { lerp(0.0026, 0.004, unit(hash(h))) } else { lerp(0.0045, 0.011, unit(hash(h)).powf(1.3)) }
    } else {
        lerp(0.0011, 0.0026, unit(key(cells.0, cells.1, 0x85eb_ca6b)))
    }
}

/// The slab's cells for `seed`, each cut from the slab's outline by its
/// neighbours, with the cracks' widths left between them.
fn cells(seed: u32) -> Vec<Cell> {
    let mut rng = Rng(hash(seed ^ 0xa5f1));
    let pitch = SIDE / CELLS as f32;
    let mut seeds: Vec<P2> = Vec::with_capacity(CELLS * CELLS);
    for i in 0..CELLS {
        for j in 0..CELLS {
            seeds.push([-HALF + (i as f32 + 0.5 + rng.range(-0.38, 0.38)) * pitch, -HALF + (j as f32 + 0.5 + rng.range(-0.38, 0.38)) * pitch]);
        }
    }
    let wide = SIDE / PLATES as f32;
    let mut centres: Vec<P2> = Vec::with_capacity(PLATES * PLATES + MORE_PLATES);
    for i in 0..PLATES {
        for j in 0..PLATES {
            centres.push([-HALF + (i as f32 + 0.5 + rng.range(-0.42, 0.42)) * wide, -HALF + (j as f32 + 0.5 + rng.range(-0.42, 0.42)) * wide]);
        }
    }
    for _ in 0..MORE_PLATES {
        centres.push([rng.range(-0.4, 0.4), rng.range(-0.4, 0.4)]);
    }
    let plate_of = |s: P2| {
        let mut best = (0, f32::MAX);
        for (k, c) in centres.iter().enumerate() {
            let d = (c[0] - s[0]).hypot(c[1] - s[1]);
            if d < best.1 {
                best = (k, d);
            }
        }
        best.0
    };
    let plates: Vec<usize> = seeds.iter().map(|s| plate_of(*s)).collect();
    let outline = square(seed, 0.0);
    let mut out = Vec::with_capacity(seeds.len());
    for (i, &s) in seeds.iter().enumerate() {
        let mut poly: Vec<(P2, Edge)> = outline.iter().map(|p| (*p, Edge { border: true, gap: 0.0 })).collect();
        for (j, &t) in seeds.iter().enumerate() {
            let d = sub2(t, s);
            if i == j || poly.len() < 3 || d[0].hypot(d[1]) < 1e-5 {
                continue;
            }
            let g = gap(seed, (plates[i], plates[j]), (i, j));
            poly = cut(&poly, along(s, d, 0.5), unit2(d), g, Edge { border: false, gap: g });
        }
        if poly.len() >= 3 {
            out.push(Cell { plate: plates[i], poly });
        }
    }
    out
}

/// The plan drawn out: every point moved by one slow noise (and a finer one
/// over it), so the cracks wander and both sides of a crack wander together.
fn warp(p: P2, seed: u32) -> P2 {
    let w = |f: f32, a: f32, s: u32| -> P2 {
        [(value2(p[0] * f + 3.1, p[1] * f + 7.7, seed ^ s) - 0.5) * 2.0 * a, (value2(p[0] * f + 11.3, p[1] * f + 1.9, seed ^ s ^ 0x55) - 0.5) * 2.0 * a]
    };
    let (a, b, c) = (w(6.0, 0.013, 0x1a), w(14.0, 0.0065, 0x2b), w(33.0, 0.0028, 0x3c));
    [p[0] + a[0] + b[0] + c[0], p[1] + a[1] + b[1] + c[1]]
}

/// How far a crack's lip is chipped back, at most, for the width cut from
/// its cell (m).
fn chip(gap: f32) -> f32 {
    (gap * 0.45).min(0.004)
}

/// How far a crack's lip stands back at `on`, on top of its chips: here and
/// there the crack opens to nearly twice its width (m).
fn swell(on: P2, gap: f32, seed: u32) -> f32 {
    (value2(on[0] * 11.0 + 5.3, on[1] * 11.0 + 2.9, seed ^ 0x91) - 0.45).max(0.0) * 1.7 * gap
}

/// The most a crack's lip stands back from the line cut for it (m).
fn back(gap: f32) -> f32 {
    chip(gap) + 0.94 * gap
}

/// One point of a cell's drawn-out outline.
#[derive(Debug, Clone, Copy)]
struct Rim {
    /// Where it is on the slab, and where it was before the plan was drawn
    /// out.
    p: P2,
    q: P2,
    /// The side that starts here: on the slab's edge, or how much of a
    /// crack's width it cut.
    border: bool,
    gap: f32,
}

/// A cell's outline drawn out: a point every [`STEP`] along a crack, its lip
/// chipped back; on the slab's edge a point every three to five centimetres,
/// each set in a little (the broken side's facets).
fn outline(cell: &Cell, k: usize, seed: u32, density: f32) -> Vec<Rim> {
    let mut rng = Rng(hash(seed ^ (k as u32 + 1).wrapping_mul(0x2c1b_3c6d)));
    let n = cell.poly.len();
    let mut rim = Vec::new();
    for (i, &(a, e)) in cell.poly.iter().enumerate() {
        let d = sub2(cell.poly[(i + 1) % n].0, a);
        let len = d[0].hypot(d[1]);
        if len < 1e-5 {
            continue;
        }
        let (d, inn) = (unit2(d), unit2(left(d)));
        rim.push(Rim { p: warp(a, seed), q: a, border: e.border, gap: e.gap });
        if e.border {
            let mut t = rng.range(0.016, 0.034) / density;
            while t < len - 0.011 {
                let q = along(along(a, d, t), inn, rng.range(0.0, 0.009));
                rim.push(Rim { p: warp(q, seed), q, border: true, gap: 0.0 });
                t += rng.range(0.018, 0.04) / density;
            }
        } else {
            let steps = ((len / STEP * density).ceil() as usize).max(1);
            for s in 1..steps {
                let on = along(a, d, len * s as f32 / steps as f32);
                let q = along(on, inn, value2(on[0] * 75.0, on[1] * 75.0, seed ^ (k as u32 * 31 + 5)) * chip(e.gap) + swell(on, e.gap, seed));
                rim.push(Rim { p: warp(q, seed), q, border: false, gap: e.gap });
            }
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

/// The drawn-out outlines of the slab's plates' cells for `seed` at mesh
/// density `density`: closed loops that never overlap, the cracks between
/// them.
pub fn outlines(seed: u32, density: f32) -> Vec<Vec<P2>> {
    let density = density.clamp(0.25, 1.0);
    cells(seed).iter().enumerate().map(|(k, c)| outline(c, k, seed, density)).filter(|r| r.len() >= 3 && area(r) > MIN_AREA).map(|r| r.iter().map(|x| x.p).collect()).collect()
}

/// A cell smaller than this is left out: rubble lies where it was (m2).
const MIN_AREA: f32 = 0.0015;

/// A plate's top: a plane a little off level.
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

/// The plane of plate `plate`'s top (it tilts about `centre`) and its tone.
fn plate_plane(seed: u32, plate: usize, centre: P2) -> (Plane, Tone) {
    let mut rng = Rng(hash(seed ^ (plate as u32 + 1).wrapping_mul(0x7f4a_7c15)));
    let (tx, tz) = (rng.range(-0.008, 0.008), rng.range(-0.008, 0.008));
    let y = THICK - 0.01 + rng.range(-0.0035, 0.0035);
    let tone = [Tone::Top, Tone::TopB, Tone::TopC, Tone::Top][rng.pick(4)];
    (Plane { y: y - tx * centre[0] - tz * centre[1], tx, tz }, tone)
}

/// A side of a cell before it was drawn out, as a line a point must keep
/// this far inside of to lie well on the cell's top.
#[derive(Debug, Clone, Copy)]
struct Half {
    a: P2,
    inn: P2,
    margin: f32,
}

/// The lines that keep a point on the flat of `cell`'s top.
fn halves(cell: &Cell) -> Vec<Half> {
    let n = cell.poly.len();
    (0..n)
        .filter_map(|i| {
            let (a, e) = cell.poly[i];
            let d = sub2(cell.poly[(i + 1) % n].0, a);
            (d[0].hypot(d[1]) > 1e-5).then(|| Half { a, inn: unit2(left(d)), margin: if e.border { 0.0135 } else { back(e.gap) + CHAMFER + 0.001 } })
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

/// A point on the flat of a cell's top, drawn at random (within the box
/// `lo`..`hi` round the cell), if one is found.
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

/// A worn patch on a cell, before the plan was drawn out.
#[derive(Debug, Clone, Copy)]
struct Blot {
    c: P2,
    r: f32,
}

/// What every part of the slab is built for.
#[derive(Debug, Clone, Copy)]
struct Job {
    seed: u32,
    density: f32,
    wear: f32,
    pen: f32,
}

/// One cell of a plate, ready to build.
struct Plate {
    rim: Vec<Rim>,
    plane: Plane,
    tone: Tone,
    hs: Vec<Half>,
    /// The box round it before the plan was drawn out, and its area (m2).
    lo: P2,
    hi: P2,
    area: f32,
}

/// One ragged blot on a cell's top: round `at.0`, about `at.1` across and
/// drawn out `at.2` times along a heading of its own, in the tone `paint.0`,
/// `paint.1` off the top. False: none of it lies on the cell.
fn blot(bins: &mut Bins, plate: &Plate, job: &Job, at: (P2, f32, f32), key: f32, paint: (Tone, f32), rng: &mut Rng) -> bool {
    let ((c, r, long), (tone, lift)) = (at, paint);
    let turn = rng.range(0.0, TAU);
    let sides = ((36.0 * job.density) as usize).max(10);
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
    let ring = keep(&ring, &plate.hs);
    if ring.len() < 3 {
        return false;
    }
    let nrm = plate.plane.normal();
    let centre = plate.plane.on(warp(c, job.seed), lift);
    for i in 0..ring.len() {
        let (a, d) = (warp(ring[i], job.seed), warp(ring[(i + 1) % ring.len()], job.seed));
        bins[tone as usize].tri([centre, plate.plane.on(a, lift), plate.plane.on(d, lift)], nrm);
    }
    true
}

/// The paint of one cell's top: broad blots a tone darker or paler than the
/// plate (a wash is never even), and over them the worn patches, ragged
/// pale blots near its rim (most on the slab's edge, where the cell has
/// one), each with a scatter of pale flecks round it. Returns the worn
/// patches (a rim under one is worn too).
fn wear(bins: &mut Bins, plate: &Plate, k: usize, job: &Job) -> Vec<Blot> {
    let mut rng = Rng(hash(job.seed ^ (k as u32 + 1).wrapping_mul(0x3b9a_ca07)));
    let n = plate.rim.len();
    let mid = [0.5 * (plate.lo[0] + plate.hi[0]), 0.5 * (plate.lo[1] + plate.hi[1])];
    let others: Vec<Tone> = [Tone::Top, Tone::TopB, Tone::TopC].into_iter().filter(|t| *t != plate.tone).collect();
    for b in 0..((plate.area / 0.006 * rng.range(0.7, 1.3)).round() as usize) {
        if let Some(c) = spot(&mut rng, &plate.hs, plate.lo, plate.hi, 0.0) {
            let at = (c, rng.range(0.03, 0.07), rng.range(1.0, 2.2));
            let tone = others[rng.pick(others.len())];
            blot(bins, plate, job, at, (k * 64 + b) as f32 * 2.3 + 0.5, (tone, MOTTLE), &mut rng);
        }
    }
    let edge: Vec<usize> = (0..n).filter(|i| plate.rim[*i].border).collect();
    let count = (plate.area / 0.008 * job.wear * rng.range(0.5, 1.5)).round() as usize;
    let mut blots = Vec::new();
    let nrm = plate.plane.normal();
    for b in 0..count {
        // Near the rim: part of the way from the middle to a rim point.
        let towards = if !edge.is_empty() && rng.unit() < 0.6 { plate.rim[edge[rng.pick(edge.len())]].q } else { plate.rim[rng.pick(n)].q };
        let c = along(mid, sub2(towards, mid), rng.range(0.45, 0.97));
        let (r, long) = (rng.range(0.016, 0.046), rng.range(1.0, 1.9));
        if within(&plate.hs, c) < 0.002 || !blot(bins, plate, job, (c, r, long), (k * 64 + b) as f32 * 3.7, (Tone::Wear, PATCH), &mut rng) {
            continue;
        }
        // The flecks round it.
        for _ in 0..((rng.range(6.0, 13.0) * job.density) as usize) {
            let (th, far) = (rng.range(0.0, TAU), r * rng.range(0.7, 1.6));
            let at = [c[0] + th.cos() * far * long.sqrt(), c[1] + th.sin() * far];
            if within(&plate.hs, at) > 0.003 {
                fleck(&mut bins[Tone::Wear as usize], plate.plane.on(warp(at, job.seed), PATCH), [th.sin(), 0.0, th.cos()], nrm, rng.range(0.0012, 0.0032));
            }
        }
        blots.push(Blot { c, r: r * long.sqrt() });
    }
    blots
}

/// One cell of a plate: its flat top, its chamfered rim (pale where a worn
/// patch reaches it), and its sides: upright down a crack, broken facets on
/// the slab's edge with their own hatching, drips and chips.
fn build(bins: &mut Bins, plate: &Plate, blots: &[Blot], k: usize, job: &Job) {
    let mut rng = Rng(hash(job.seed ^ (k as u32 + 1).wrapping_mul(0x1b87_3593)));
    let rim = &plate.rim;
    let n = rim.len();
    let mut c = [0.0f32; 2];
    for r in rim {
        c = along(c, r.p, 1.0 / n as f32);
    }
    // Each rim point: the way in, the top's inner point, the rim's own point
    // a little lower, and on the slab's edge the belly and the foot under it.
    let inn: Vec<P2> = (0..n)
        .map(|i| {
            let (prev, here, next) = (rim[(i + n - 1) % n].p, rim[i].p, rim[(i + 1) % n].p);
            let (a, b) = (unit2(left(sub2(here, prev))), unit2(left(sub2(next, here))));
            let v = [a[0] + b[0], a[1] + b[1]];
            if v[0].hypot(v[1]) > 0.2 { unit2(v) } else { unit2(sub2(c, here)) }
        })
        .collect();
    let top: Vec<V3> = (0..n).map(|i| plate.plane.on(along(rim[i].p, inn[i], CHAMFER), 0.0)).collect();
    let lip: Vec<V3> = (0..n).map(|i| plate.plane.on(rim[i].p, if rim[i].border || rim[i].gap > 0.003 { -DROP } else { -DROP * 0.45 })).collect();
    let free = |i: usize| rim[i].border && rim[(i + n - 1) % n].border;
    let belly: Vec<V3> = (0..n)
        .map(|i| {
            let (y, out) = if free(i) { (THICK * rng.range(0.34, 0.62), rng.range(-0.004, 0.005)) } else { (THICK * 0.5, 0.0) };
            up(along(rim[i].p, inn[i], -out), y)
        })
        .collect();
    let foot: Vec<V3> = (0..n).map(|i| up(along(rim[i].p, inn[i], if free(i) { rng.range(0.004, 0.013) } else { 0.0 }), 0.0)).collect();
    let centre = plate.plane.on(c, 0.0);
    let worn = |q: P2| blots.iter().any(|b| (q[0] - b.c[0]).hypot(q[1] - b.c[1]) < b.r * 0.95);
    for i in 0..n {
        let j = (i + 1) % n;
        let out2 = unit2(left(sub2(rim[i].p, rim[j].p)));
        let out = [out2[0], 0.0, out2[1]];
        bins[plate.tone as usize].tri([centre, top[i], top[j]], UP);
        let edge = if worn(rim[i].q) && worn(rim[j].q) { Tone::Wear } else { plate.tone };
        bins[edge as usize].quad([top[i], top[j], lip[j], lip[i]], add(out, UP));
        if !rim[i].border {
            bins[Tone::Crack as usize].quad([lip[i], lip[j], up(rim[j].p, 0.0), up(rim[i].p, 0.0)], out);
            continue;
        }
        let sides = [Tone::Side, Tone::SideB, Tone::SideC, Tone::Side];
        let (high, low) = (sides[rng.pick(4)], sides[rng.pick(4)]);
        bins[high as usize].quad([lip[i], lip[j], belly[j], belly[i]], out);
        bins[low as usize].quad([belly[i], belly[j], foot[j], foot[i]], out);
        // Pen work on the facet's four triangles: upright hatching, a pale
        // drip from the rim, a pale chip.
        let faces = [(lip[j], lip[i], belly[j]), (belly[i], belly[j], lip[i]), (belly[j], belly[i], foot[j]), (foot[i], foot[j], belly[i])];
        for (f, &(a, b, e)) in faces.iter().enumerate() {
            let nrm = {
                let m = norm(cross(sub(b, a), sub(e, a)));
                if dot(m, out) < 0.0 { mul(m, -1.0) } else { m }
            };
            let at = |s: f32, t: f32| add(add(a, mul(sub(b, a), s)), add(mul(sub(e, a), t), mul(nrm, PROUD)));
            for _ in 0..((rng.range(2.0, 7.5) * job.pen) as usize) {
                let s = rng.range(0.06, 0.9);
                let t0 = rng.range(0.0, 0.5) * (1.0 - s);
                let t1 = (t0 + rng.range(0.3, 1.0)).min(0.97 - s);
                if t1 - t0 > 0.08 {
                    let tone = if rng.unit() < 0.72 { Tone::Ink } else { Tone::Scratch };
                    stroke(&mut bins[tone as usize], at(s, t0), at(s, t1), nrm, rng.range(0.000_7, 0.001_5));
                }
            }
            if f == 0 && rng.unit() < 0.5 * job.wear {
                // A drip: wide at the rim, running to a point.
                let s0 = rng.range(0.0, 0.5);
                let s1 = s0 + rng.range(0.14, 0.42);
                let sm = lerp(s0, s1, rng.range(0.3, 0.7));
                bins[Tone::Wear as usize].tri([at(s0, 0.0), at(s1, 0.0), at(sm, (1.0 - sm) * rng.range(0.25, 0.85))], nrm);
            }
            if f >= 1 && rng.unit() < 0.16 * job.wear {
                let (s, t) = (rng.range(0.2, 0.4), rng.range(0.2, 0.4));
                let r = (0.16 * sub(e, a)[1].abs()).clamp(0.002, 0.008);
                speck(&mut bins[Tone::Wear as usize], at(s, t), sub(e, a), nrm, r);
            }
        }
    }
}

/// The pen work on one cell's top: hatching slanting across it, short ink
/// cracks running in from its rim, specks of aggregate, and a chip or two
/// standing proud.
fn pen(bins: &mut Bins, plate: &Plate, k: usize, job: &Job) {
    let mut rng = Rng(hash(job.seed ^ (k as u32 + 1).wrapping_mul(0x68e3_1da4)));
    let nrm = plate.plane.normal();
    let on = |p: P2, lift: f32| plate.plane.on(warp(p, job.seed), lift);
    let count = |per_m2: f32| (per_m2 * plate.area * job.pen * job.density).round() as usize;
    // Hatching.
    for _ in 0..count(5200.0) {
        let Some(a) = spot(&mut rng, &plate.hs, plate.lo, plate.hi, 0.0) else { continue };
        let th = HATCH + rng.range(-0.16, 0.16);
        let b = along(a, [th.cos(), th.sin()], 0.01 + 0.05 * rng.unit().powi(2));
        if let Some((a, b)) = keep_line(a, b, &plate.hs) {
            let tone = if rng.unit() < 0.62 { Tone::Ink } else { Tone::Scratch };
            stroke(&mut bins[tone as usize], on(a, PROUD), on(b, PROUD), nrm, rng.range(0.000_7, 0.001_5));
        }
    }
    // Ink cracks: from near the rim inwards, turning as they go.
    let mid = [0.5 * (plate.lo[0] + plate.hi[0]), 0.5 * (plate.lo[1] + plate.hi[1])];
    for _ in 0..count(110.0) {
        let from = plate.rim[rng.pick(plate.rim.len())].q;
        let mut a = along(from, sub2(mid, from), rng.range(0.05, 0.3));
        let aim = sub2(mid, a);
        let mut th = aim[1].atan2(aim[0]) + rng.range(-0.7, 0.7);
        let links = 3 + rng.pick(6);
        for l in 0..links {
            let b = along(a, [th.cos(), th.sin()], rng.range(0.006, 0.014));
            let Some((a0, b0)) = keep_line(a, b, &plate.hs) else { break };
            stroke(&mut bins[Tone::Ink as usize], on(a0, PROUD), on(b0, PROUD), nrm, lerp(0.0016, 0.0006, l as f32 / links as f32));
            a = b;
            th += rng.range(-0.75, 0.75);
        }
    }
    // Specks of aggregate, pale and dark.
    for _ in 0..count(2200.0) {
        let Some(a) = spot(&mut rng, &plate.hs, plate.lo, plate.hi, 0.001) else { continue };
        let tone = if rng.unit() < 0.66 { Tone::Scratch } else { Tone::Ink };
        let th = rng.range(0.0, TAU);
        fleck(&mut bins[tone as usize], on(a, PROUD), [th.cos(), 0.0, th.sin()], nrm, rng.range(0.000_9, 0.002_2));
    }
    // Chips standing proud: a small many-sided flake with upright sides.
    for _ in 0..count(9.0) {
        let Some(a) = spot(&mut rng, &plate.hs, plate.lo, plate.hi, 0.016) else { continue };
        let (r, tall, sides, turn) = (rng.range(0.005, 0.011), rng.range(0.0012, 0.002), 4 + rng.pick(2), rng.range(0.0, TAU));
        let ring: Vec<P2> = (0..sides)
            .map(|i| {
                let th = turn + TAU * (i as f32 + rng.range(-0.3, 0.3)) / sides as f32;
                along(a, [th.cos() * 1.6, th.sin()], r * rng.range(0.6, 1.1))
            })
            .collect();
        for i in 0..sides {
            let (p, q) = (ring[i], ring[(i + 1) % sides]);
            bins[Tone::Wear as usize].tri([on(a, tall), on(p, tall), on(q, tall)], nrm);
            let out = sub(on(p, 0.0), on(a, 0.0));
            bins[Tone::SideC as usize].quad([on(p, tall), on(q, tall), on(q, 0.0), on(p, 0.0)], out);
        }
    }
}

/// The bed under the plates: a dark slab a little in from the slab's edge,
/// its top the floor of the wide cracks.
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
        bins[Tone::Tar as usize].tri([[0.0, BED, 0.0], up(a, BED), up(b, BED)], UP);
        let out = unit2(left(sub2(a, b)));
        bins[Tone::Tar as usize].quad([up(a, BED), up(b, BED), up(b, 0.0), up(a, 0.0)], [out[0], 0.0, out[1]]);
    }
}

/// A loose stone at `c`: a faceted lump about `r` across, two rings of
/// corners between a top and a bottom point.
fn stone(bin: &mut Bin, c: V3, r: f32, rng: &mut Rng) {
    let sides = if r > 0.006 { 6 } else { 4 };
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

/// The rubble: loose stones on the bed wherever no plate lies, each as wide
/// as the crack round it lets it be.
fn rubble(bins: &mut Bins, plates: &[Plate], job: &Job) {
    let mut rng = Rng(hash(job.seed ^ 0x0b5e_55ed));
    let loops: Vec<Vec<P2>> = plates.iter().map(|p| p.rim.iter().map(|r| r.p).collect()).collect();
    let boxes: Vec<(P2, P2)> = loops
        .iter()
        .map(|l| l.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])])))
        .collect();
    let reach = HALF - BED_IN - 0.008;
    let mut laid: Vec<(P2, f32)> = Vec::new();
    for _ in 0..((30_000.0 * job.density) as usize) {
        let q = [rng.range(-reach, reach), rng.range(-reach, reach)];
        if q[0].abs() + q[1].abs() > 2.0 * reach - 0.06 {
            continue;
        }
        let p = warp(q, job.seed);
        let near = |k: usize, pad: f32| p[0] > boxes[k].0[0] - pad && p[0] < boxes[k].1[0] + pad && p[1] > boxes[k].0[1] - pad && p[1] < boxes[k].1[1] + pad;
        if (0..loops.len()).any(|k| near(k, 0.0) && inside(&loops[k], p)) {
            continue;
        }
        let clear = (0..loops.len()).filter(|k| near(*k, 0.03)).map(|k| off(&loops[k], p)).fold(0.03, f32::min);
        let r = (clear * 0.92).min(0.011) * rng.range(0.62, 1.0);
        if r < 0.0022 || laid.iter().any(|(c, s)| (c[0] - p[0]).hypot(c[1] - p[1]) < (r + s) * 0.85) {
            continue;
        }
        laid.push((p, r));
        let tone = if rng.unit() < 0.6 { Tone::Rubble } else { Tone::RubbleB };
        stone(&mut bins[tone as usize], up(p, BED + r * 0.45), r, &mut rng);
    }
}

/// A tone's paint under `look`: the catalogue's cracked asphalt in the
/// tone's colour, its small stones in a paler one. The recipe's own drawn
/// cracks are off: the slab's cracks are real.
fn paint(tone: Tone, seed: u32, look: &Look) -> Surface {
    let lin = |c: [u8; 3]| -> [f32; 3] { std::array::from_fn(|i| (srgb_to_linear(c[i]) * look.gain).clamp(0.0, 1.0)) };
    let plain = matches!(tone, Tone::Ink | Tone::Scratch | Tone::Tar | Tone::Crack);
    let stones = if tone == Tone::Wear { Tone::Scratch } else { Tone::Wear };
    let mut s = presets::ASPHALT_CRACKED
        .extras(if plain || look.sparkle <= 0.0 { 0 } else { 0x02 })
        .set_colour(0, lin(PALETTE[tone as usize]))
        .set_colour(1, lin(PALETTE[stones as usize]))
        .set_colour(2, lin(PALETTE[Tone::Tar as usize]))
        .number(0, look.rough)
        .number(2, if plain { 0.0 } else { look.stones })
        .number(5, if plain { 0.0 } else { look.sparkle })
        .seed(seed ^ (tone as u32 + 1).wrapping_mul(0x9e37))
        .scale(1.0);
    s.roughness = look.rough;
    s
}

/// The cracked asphalt as a paint for any mesh (a road, a yard, a car
/// park): the plates' tone under the default look, with the recipe's own
/// drawn cracks on (a plain mesh has none of its own). A game lists the
/// `ground` recipe to draw it.
pub fn surface(seed: u32) -> Surface {
    paint(Tone::Top, seed, &Look::DEFAULT).extras(0x06)
}

/// [`piece`] under a look of your own.
pub fn piece_with(seed: u32, density: f32, look: &Look) -> Vec<Part> {
    let density = density.clamp(0.25, 1.0);
    let job = Job { seed, density, wear: look.wear.clamp(0.0, 1.5), pen: look.pen.clamp(0.0, 1.5) };
    let cells = cells(seed);
    // Each plate's plane tilts about the middle of its cells.
    let plates_n = PLATES * PLATES + MORE_PLATES;
    let mut mids = vec![([0.0f32; 2], 0.0f32); plates_n];
    for c in &cells {
        for (p, _) in &c.poly {
            let m = &mut mids[c.plate.min(plates_n - 1)];
            *m = ([m.0[0] + p[0], m.0[1] + p[1]], m.1 + 1.0);
        }
    }
    let mut plates: Vec<(usize, Plate)> = Vec::with_capacity(cells.len());
    for (k, c) in cells.iter().enumerate() {
        let rim = outline(c, k, seed, density);
        let size = area(&rim);
        if rim.len() < 3 || size < MIN_AREA {
            continue;
        }
        let m = mids[c.plate.min(plates_n - 1)];
        let (plane, tone) = plate_plane(seed, c.plate, [m.0[0] / m.1.max(1.0), m.0[1] / m.1.max(1.0)]);
        let plane = Plane { y: plane.y + (unit(hash(seed ^ (k as u32 + 9).wrapping_mul(0x045d_9f3b))) - 0.5) * 0.0024, ..plane };
        let (lo, hi) = c.poly.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(lo, hi), (p, _)| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
        plates.push((k, Plate { rim, plane, tone, hs: halves(c), lo, hi, area: size }));
    }
    let mut bins: Bins = Default::default();
    bed(&mut bins, &job);
    for (k, p) in &plates {
        let blots = wear(&mut bins, p, *k, &job);
        build(&mut bins, p, &blots, *k, &job);
        pen(&mut bins, p, *k, &job);
    }
    let plates: Vec<Plate> = plates.into_iter().map(|(_, p)| p).collect();
    rubble(&mut bins, &plates, &job);
    bins.into_iter().zip(ALL).filter(|(b, _)| !b.mesh.indices.is_empty()).map(|(b, t)| Part::surfaced_uv(b.mesh, paint(t, seed, look), b.uvs)).collect()
}

/// The slab of cracked asphalt: standing on y = 0 with its middle at the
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
        println!("cracked asphalt triangles: {n}");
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
    fn the_cracks_are_real_gaps_between_plates_that_never_overlap() {
        let loops = outlines(SEED, 1.0);
        assert!(loops.len() >= 26, "cells: {}", loops.len());
        // Points over the slab: none lies on two cells, and a fair share
        // lies on none (the cracks).
        let (mut on, mut open, mut all) = (0, 0, 0);
        for i in 0..160 {
            for j in 0..160 {
                let p = [-0.44 + 0.88 * i as f32 / 159.0, -0.44 + 0.88 * j as f32 / 159.0];
                let hits = loops.iter().filter(|l| inside(l, p)).count();
                assert!(hits <= 1, "two cells overlap at {p:?}");
                all += 1;
                on += hits;
                open += usize::from(hits == 0);
            }
        }
        let share = open as f32 / all as f32;
        println!("cracks: {share} of the top, cells {}", loops.len());
        assert!(share > 0.04 && share < 0.3, "the cracks' share of the top: {share}");
        assert!(on > all * 2 / 3);
        // The plates stand over the bed; the bed and its stones lie under
        // the plates' tops.
        let parts = piece(SEED, 1.0);
        let high = |t: Tone| parts[t as usize].mesh.vertices.iter().map(|v| v[1]).fold(f32::MIN, f32::max);
        let low = |t: Tone| parts[t as usize].mesh.vertices.iter().map(|v| v[1]).fold(f32::MAX, f32::min);
        assert!(low(Tone::Top) > BED + 0.01 && high(Tone::Top) <= THICK);
        assert!((high(Tone::Tar) - BED).abs() < 1e-5);
        assert!(low(Tone::Rubble) > BED - 0.012 && high(Tone::Rubble) < THICK - 0.008, "the stones lie in the cracks");
        assert!(low(Tone::Crack) < 0.001 && low(Tone::Side) < 0.001, "the sides reach the floor");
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
    fn the_paint_is_the_ground_recipes_road_from_ink_to_a_pale_worn_patch() {
        let look = Look::DEFAULT;
        let lum = |t: Tone| {
            let c = paint(t, SEED, &look).colour(0);
            0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
        };
        let order = [Tone::Ink, Tone::Tar, Tone::Crack, Tone::SideB, Tone::Side, Tone::SideC, Tone::TopB, Tone::Top, Tone::TopC, Tone::Wear, Tone::Scratch];
        assert!(order.windows(2).all(|w| lum(w[0]) < lum(w[1])), "from ink to a pale patch");
        let s = surface(SEED);
        assert_eq!(s.block[0], presets::ASPHALT_CRACKED.block[0], "the ground recipe");
        assert_eq!(s.block[1], presets::ASPHALT_CRACKED.block[1], "the road");
        assert_eq!(s.block[2], 0x06, "a plain mesh keeps the recipe's drawn cracks");
        assert_eq!(paint(Tone::Top, SEED, &look).block[2] & 0x04, 0, "the slab's cracks are real: none drawn");
        // A cold grey: blue over red in every tone.
        assert!(PALETTE.iter().all(|c| c[2] > c[0]));
        // No pen work without the pen, no worn patches without the wear.
        let bare = piece_with(SEED, 1.0, &Look { pen: 0.0, ..look });
        assert!(tris(&bare) + 8000 < tris(&piece(SEED, 1.0)), "the pen work is geometry");
        let fresh = piece_with(SEED, 1.0, &Look { wear: 0.0, pen: 0.0, ..look });
        assert!(tris(&fresh) + 500 < tris(&bare), "the wear is geometry");
        assert!(fresh.len() < TONES, "no pale patches, no pen");
    }
}
