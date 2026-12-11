// evani-block mod: feature = "roads-cobblestone-roads"
//! Cobblestone roads, Gothic Hand-Drawn (roads-cobblestone-roads;
//! Evani.commons column 157): a cobbled road as its reference draws one, a
//! broad field of worn stone setts running away from a walker, laid on the
//! ground with y up.
//!
//! Built from its blocks (`catalog/procedural/blocks.json`), never drawing
//! their content:
//!
//! - **The cobblestones** (`material:stonework.cobble`, a surface link) are
//!   what the stones wear: the block's folded paint
//!   ([`crate::cobbles::surface`], the masonry recipe's cobbles) in the
//!   block's own tones ([`crate::cobbles::PALETTE`]). On the real stones the
//!   recipe's cells are laid small, as the facets a palette knife leaves
//!   (each a tone of its own, a pale line between them), and far from the
//!   walker the paint lays its own cobbles on a flat ground. A build without
//!   the block leaves the stones bare.
//! - **The packed dirt** (`material:ground.soil.packed`, a layer in the
//!   hollows) is the grit in the joints: the bed under the stones wears the
//!   block's folded paint ([`crate::packed_dirt::surface`], the ground
//!   recipe's soil with its own small stones drawn) in the block's tones
//!   ([`crate::packed_dirt::PALETTE`]), and so do the pebbles that lie in the
//!   joints near the walker. The joints are real hollows, so the layer is
//!   laid part by part (`evani_procedural::compose`: a layer the parent
//!   wears on parts of its own). A build without the block leaves them bare.
//!
//! What is the road's own is its shape. The stones are laid in courses
//! across the road, each course a depth of its own (setts are sorted into
//! courses by size) and each stone one to one and a half depths long, so the joints
//! break from course to course; the whole plan wanders with one slow noise,
//! both sides of a joint together. A stone is a rounded oblong with a corner
//! radius of its own for each corner, its rim knocked in here and there, a
//! flat top that tilts a little and stands a few millimetres higher or lower
//! than the next, a worn arris that rolls over in two steps (the upper one
//! pale where it is worn) and a dark side down to the bed. The road is laid
//! to a camber: its crown stands over its edges.
//!
//! The hand's marks are thin real geometry on the tops, under two
//! millimetres proud so the ink does not outline them: a broad paler wash
//! over the worn middle and a brighter one inside it, small bright facets, a
//! bundle of brush strokes along the stone's own grain, darker patches out
//! by the rim, a jagged ink crack on some with a pale lip, and pits. They
//! are fullest in front of the walker at the near end (+z) and thin out with
//! distance and to the sides, as a drawing's far ground is laid in with
//! fewer strokes, so the whole stays inside Evani.commons' triangle budget:
//! a stone further off has fewer rim points, then one bevel, then is a flat
//! top with a skirt, and beyond that the road is one flat ground in the
//! cobblestones' own paint ([`level`](Lay::level)).
//!
//! The road's middle is over the origin: it runs along z, its near end at
//! +z, the walker on its crown (x = 0). `photoreal` 1 gives the plain road
//! the asset was before this column.

use evani_procedural::geo::{Mesh, MeshBuilder, normalize};
use evani_procedural::surface::Surface;
use evani_procedural::{Output, ParamSpec as P, Part, Values, noise, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the road's width and length (wide and long enough to fill a
/// walker's view from two metres ahead to fifty), a course's depth, a
/// joint's width and how far the crown stands over the edges (m).
pub const WIDTH: f32 = 64.0;
pub const LENGTH: f32 = 62.0;
pub const COBBLE: f32 = 0.5;
pub const JOINT: f32 = 0.03;
pub const CAMBER: f32 = 0.3;
pub const COLOR: V3 = [0.5, 0.48, 0.45];
/// The height of the stones' tops over the ground at the road's edge and how
/// far under the tops the joints' bed lies (m).
pub const TOP: f32 = 0.14;
pub const DEEP: f32 = 0.034;
/// The paint: a multiplier on the blocks' tones, how strongly the cobble
/// paint's cells show as facets and how pale the lines between them are, how
/// many brush dashes it lays, the size its pattern is laid at (metres per
/// unit) and how polished the worn tops are.
pub const TONE: f32 = 0.6;
pub const FACET: f32 = 0.75;
pub const LINES: f32 = 0.12;
pub const DASHES: f32 = 0.7;
pub const GRAIN: f32 = 0.7;
pub const POLISH: f32 = 0.5;

pub const PARAMS: [P; 15] = [
    P::num("width", WIDTH, 1.0, 80.0).unit("m").describe("Road width (m)"),
    P::num("length", LENGTH, 2.0, 80.0).unit("m").describe("Length (m)"),
    P::num("cobble", COBBLE, 0.12, 0.6).unit("m").describe("A course's depth along the road (m); a stone is one to two of it long across the road"),
    P::num("joint", JOINT, 0.01, 0.09).unit("m").describe("Joint width (m)"),
    P::num("camber", CAMBER, 0.0, 1.0).unit("m").describe("How far the road's crown stands over its edges (m)"),
    P::num("wear", 1.0, 0.0, 1.5).describe("How much of the hand's marks is drawn: washes, facets, brush strokes, dark patches, cracks and pits (1: as scored)"),
    P::num("grit", 1.0, 0.0, 1.5).describe("How much grit lies in the joints: pebbles near the walker and the packed dirt's own small stones (1: as scored)"),
    P::num("tone", TONE, 0.3, 4.0).describe("A multiplier on the cobblestone block's tones (1: as the block paints its own piece)"),
    P::num("facet", FACET, 0.0, 1.0).describe("How strongly the cobblestone paint's cells show on the tops as a palette knife's facets (0: plain)"),
    P::num("lines", LINES, 0.0, 1.0).describe("How pale the lines between the facets are drawn (0: none)"),
    P::num("dashes", DASHES, 0.0, 1.0).describe("How many brush dashes the cobblestone paint lays on the tops (0: none)"),
    P::num("grain", GRAIN, 0.3, 4.0).describe("The size the cobblestone paint's pattern is laid at on the stones (metres per unit of the pattern)"),
    P::num("polish", POLISH, 0.0, 1.0).describe("How polished the worn tops are (0: as matt as the rest of the stone)"),
    P::color("color", COLOR).describe("Stone colour: a tint over the cobblestones' tones (the default leaves them as they are)"),
    P::num("photoreal", 0.0, 0.0, 1.0).step(1.0).describe("1: the plain road (its own defaults) instead of the Gothic one"),
];

/// The plain road's own params (the asset before column 157).
const PLAIN: [P; 4] = [P::num("width", 4.0, 1.0, 14.0), P::num("length", 8.0, 2.0, 40.0), P::num("cobble", 0.2, 0.08, 0.5), P::color("color", [0.38, 0.36, 0.34])];

/// The tones the road is laid in: the tops' three tones, the paler wash of a
/// worn middle, the bright facets and strokes and the brightest glints, a
/// dark patch, the stones' sides in two tones and ink (the cobblestones'
/// paint); the far ground in the cobblestones' paint with its own cobbles
/// drawn; the joints' bed and the pebbles in two tones (the packed dirt's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum T {
    Top = 0,
    TopB = 1,
    TopC = 2,
    Sheen = 3,
    Light = 4,
    Glint = 5,
    Dark = 6,
    Side = 7,
    SideB = 8,
    Ink = 9,
    Far = 10,
    Bed = 11,
    Pebble = 12,
    PebbleB = 13,
}

const BINS: usize = 14;
const ALL: [T; BINS] = [T::Top, T::TopB, T::TopC, T::Sheen, T::Light, T::Glint, T::Dark, T::Side, T::SideB, T::Ink, T::Far, T::Bed, T::Pebble, T::PebbleB];
type Bins = [MeshBuilder; BINS];

/// How far ahead of the near end a stone lies (m) to be drawn with all of
/// the hand's marks, with half of them, as a plain rounded stone, as a flat
/// top; beyond the last the road is the cobblestones' paint on a flat ground.
const NEAR: [f32; 4] = [4.6, 8.5, 14.0, 24.0];
/// The level of the flat painted ground.
const PAINTED: usize = 4;
/// Stones nearer the near end than this lie under the walker's feet, out of
/// a walker's view: half the marks (m).
const FEET: f32 = 1.6;
/// The most triangles the road may take (Evani.commons' budget is 100,000).
const ROOM: usize = 95_000;
/// The rim's roll-over: how far in from the outline the worn arris starts
/// and the flat top starts, and how far under the top the outline and the
/// arris' lower edge lie (m).
const ARRIS_IN: f32 = 0.016;
const FLAT_IN: f32 = 0.05;
const LIP_DOWN: f32 = 0.018;
const ARRIS_DOWN: f32 = 0.008;
/// How far the marks stand off a stone's top at each level (m): a little
/// further for the far ones, which are seen from further.
const LIFT: [f32; 4] = [0.0006, 0.0008, 0.001, 0.001];
/// How far under the stones' tops the far painted ground lies, how far it
/// laps under the last real stones and the longest piece it is laid in
/// across the road, so it follows the camber (m).
const SINK: f32 = 0.012;
const LAP: f32 = 0.03;
const PIECE: f32 = 4.0;
/// How far under a far stone's top the flat joint beside it lies (m).
const FAR_JOINT: f32 = 0.003;
/// Far off, a joint across the road is drawn as a drawing draws it, wide
/// enough to show as a line from a walker's eye: `FAR_LINE` times the square
/// of the distance ahead (m), and never more than `FAR_SHARE` of the course.
const FAR_LINE: f32 = 0.00042;
const FAR_SHARE: f32 = 0.4;
/// The size of the cobblestone paint's cells on the tops (m): a palette
/// knife's facets.
#[cfg(feature = "material-cobblestones")]
const FACET_SIZE: f32 = 0.07;
/// How far a stone's outline wanders inwards at each level (m), and the most
/// the flat top's own edge wanders in from where the arris starts (times the
/// stone's inset): the worn rim is a ragged band, never an even one.
const WOBBLE: [f32; 4] = [0.02, 0.01, 0.0, 0.0];
const RAGGED: f32 = 1.3;
/// How far a top's normals lean outwards at its edge: a worn top is a low
/// pillow, paler towards the light and darker away from it.
const PILLOW: f32 = 0.24;

fn add2(a: P2, b: P2) -> P2 {
    [a[0] + b[0], a[1] + b[1]]
}

fn rot2(p: P2, a: f32) -> P2 {
    let (s, c) = a.sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}

/// How the road is laid out.
#[derive(Debug, Clone, Copy)]
struct Lay {
    /// Its half width and half length (m).
    hw: f32,
    hl: f32,
    cobble: f32,
    joint: f32,
    camber: f32,
    /// How much of the hand's marks and of the grit is drawn, the seed and
    /// how far the full detail reaches (1: [`NEAR`]).
    wear: f32,
    grit: f32,
    seed: u32,
    far: f32,
}

impl Lay {
    fn new(v: &Values, seed: u32) -> Lay {
        let cobble = v.f("cobble").clamp(0.12, 0.6);
        Lay {
            hw: v.f("width").clamp(1.0, 80.0) * 0.5,
            hl: v.f("length").clamp(2.0, 80.0) * 0.5,
            cobble,
            joint: v.f("joint").clamp(0.01, 0.09).min(cobble * 0.3),
            camber: v.f("camber").clamp(0.0, 1.0),
            wear: v.f("wear").clamp(0.0, 1.5),
            grit: v.f("grit").clamp(0.0, 1.5),
            seed,
            far: v.density().clamp(0.25, 1.0),
        }
    }

    /// The height of the stones' tops at `x` across the road: the camber.
    fn ground(&self, x: f32) -> f32 {
        let t = (x / self.hw).clamp(-1.0, 1.0);
        TOP + self.camber * (1.0 - t * t)
    }

    /// The camber's slope at `x`.
    fn slope(&self, x: f32) -> f32 {
        -2.0 * self.camber * x / (self.hw * self.hw)
    }

    /// The plan drawn out by slow noise: the courses wander, both sides of a
    /// joint together; nothing moves at the road's own edges.
    fn warp(&self, p: P2) -> P2 {
        let (x, z, s, k) = (p[0], p[1], self.seed, self.cobble / COBBLE);
        let dx = (noise::value2(x * 0.83, z * 0.83, s ^ 0x51) - 0.5) * 0.03 * k;
        let dz = (noise::value2(x * 0.71 + 7.3, z * 0.71, s ^ 0x52) - 0.5) * 0.05 * k + (noise::value2(x * 0.19, z * 0.27 + 3.1, s ^ 0x53) - 0.5) * 0.09 * k;
        let e = ((self.hw - x.abs()) / 0.5).clamp(0.0, 1.0) * ((self.hl - z.abs()) / 0.5).clamp(0.0, 1.0);
        [x + dx * e, z + dz * e]
    }

    /// How fully a stone `x` across the road and `ahead` metres from the
    /// near end is drawn: 0 all of the hand's marks, 3 a flat top, 4
    /// ([`PAINTED`]) the painted ground. A stone outside a walker's view
    /// (wider than the view's cone) is drawn a level or more plainer.
    fn level(&self, x: f32, ahead: f32) -> usize {
        let r = ahead / self.far.max(0.01);
        let mut l = NEAR.iter().filter(|n| r >= **n).count();
        if l == 0 && ahead < FEET {
            l = 1;
        }
        let out = x.abs() - (0.6 * ahead.max(0.0) + 1.0);
        if out > 0.0 {
            l += 1 + (out / 1.5) as usize;
        }
        l.min(PAINTED)
    }

    /// The courses from the near end: each one's near edge (z) and depth.
    fn courses(&self) -> Vec<P2> {
        let mut out: Vec<P2> = Vec::new();
        let mut z = self.hl;
        let mut j = 0u32;
        while z > -self.hl + 1e-4 {
            let mut d = self.cobble * sh::range(self.seed ^ 0x0c0b, j, 1, 0.84, 1.18);
            if z - d < -self.hl + self.cobble * 0.5 {
                d = z + self.hl;
            }
            out.push([z, d]);
            z -= d;
            j += 1;
        }
        out
    }

    /// The stones of course `j` across the road: each one's two edges (x).
    /// One in six is a short stone, the others one to one and a half depths
    /// long.
    fn cells(&self, j: u32) -> Vec<P2> {
        let s = self.seed ^ 0x5e77;
        let mut out: Vec<P2> = Vec::new();
        let mut x = -self.hw - self.cobble * sh::range(s, j, 0, 0.0, 1.2);
        let mut k = 1u32;
        while x < self.hw - 1e-4 {
            let key = j.wrapping_mul(7919).wrapping_add(k);
            let len = self.cobble * if sh::rnd(s, key, 1) < 0.17 { sh::range(s, key, 2, 0.8, 1.0) } else { sh::range(s, key, 2, 1.0, 1.45) };
            let (a, b) = (x.max(-self.hw), (x + len).min(self.hw));
            x += len;
            k += 1;
            if b - a < self.cobble * 0.45 {
                // A sliver at the road's edge goes to its neighbour.
                if let Some(last) = out.last_mut().filter(|_| b >= self.hw) {
                    last[1] = b;
                }
                continue;
            }
            let a = if out.is_empty() { -self.hw } else { a };
            out.push([a, b]);
        }
        if out.is_empty() {
            out.push([-self.hw, self.hw]);
        }
        out
    }
}

/// One stone's own frame: its plane and where its marks may lie.
struct Stone {
    c: P2,
    turn: f32,
    /// The plane's height at the middle and its slopes along x and z.
    h: f32,
    tx: f32,
    tz: f32,
    /// The half sizes of its outline, each corner's radius, and the half
    /// sizes and inset of the room its marks stay in.
    half: P2,
    radius: [f32; 4],
    room: P2,
    inset: f32,
    level: usize,
    tone: T,
    id: u32,
    seed: u32,
}

impl Stone {
    /// Stone `k` of course `j`, between `x` across the road and `z` along it.
    fn new(lay: &Lay, at: (u32, u32), x: P2, z: P2, level: usize) -> Stone {
        let id = at.0.wrapping_mul(4099).wrapping_add(at.1);
        let rn = |n: u32, a: f32, b: f32| sh::range(lay.seed, id, n, a, b);
        let near = level <= 1;
        let lie = |n: u32, a: f32, b: f32| if near { rn(n, a, b) } else { 0.0 };
        let c = [(x[0] + x[1]) * 0.5, (z[0] + z[1]) * 0.5];
        let half = [((x[1] - x[0]) * 0.5 - lay.joint * 0.5 - lie(1, 0.0, 0.004)).max(0.02), ((z[1] - z[0]) * 0.5 - lay.joint * 0.5 - lie(2, 0.0, 0.004)).max(0.02)];
        let small = half[0].min(half[1]);
        let radius: [f32; 4] = std::array::from_fn(|q| small * rn(10 + q as u32, 0.3, 0.58));
        // The tone: one of three, in broad patches of paler and darker stone.
        let patch = noise::value2(c[0] * 0.11, c[1] * 0.11, lay.seed ^ 0x7e);
        let pick = rn(3, 0.0, 1.0) * 0.72 + patch * 0.28;
        let tone = if pick < 0.46 { T::Top } else if pick < 0.74 { T::TopB } else { T::TopC };
        // A small stone rolls over as far in less room; one further off is
        // drawn with a narrower rim.
        let inset = FLAT_IN.min(small * 0.42) * if level == 0 { 1.0 } else { 0.6 };
        Stone {
            c,
            turn: lie(4, -0.035, 0.035),
            h: lay.ground(c[0]) - if level <= 2 { rn(5, 0.0, 0.008) } else { 0.004 },
            tx: lie(6, -0.02, 0.02) + lay.slope(c[0]),
            tz: lie(7, -0.02, 0.02),
            half,
            radius,
            room: [(half[0] - inset * RAGGED - 0.012).max(0.005), (half[1] - inset * RAGGED - 0.012).max(0.005)],
            inset,
            level,
            tone,
            id,
            seed: lay.seed,
        }
    }

    fn rn(&self, n: u32, a: f32, b: f32) -> f32 {
        sh::range(self.seed, self.id, n, a, b)
    }

    /// The point `p` of the stone's frame, `dy` over its top's plane.
    fn at(&self, lay: &Lay, p: P2, dy: f32) -> V3 {
        let q = rot2(p, self.turn);
        let w = lay.warp(add2(self.c, q));
        [w[0], self.h + self.tx * q[0] + self.tz * q[1] + dy, w[1]]
    }

    /// The point of the joints' bed under `p` (never beyond the road's edge).
    fn floor(&self, lay: &Lay, p: P2) -> V3 {
        let q = add2(self.c, rot2(p, self.turn));
        let w = lay.warp([q[0].clamp(-lay.hw, lay.hw), q[1].clamp(-lay.hl, lay.hl)]);
        [w[0], lay.ground(w[0]) - DEEP, w[1]]
    }

    fn normal(&self) -> V3 {
        normalize([-self.tx, 1.0, -self.tz])
    }

    /// The way `o` of the stone's frame, level.
    fn out(&self, o: P2) -> V3 {
        let q = rot2(o, self.turn);
        [q[0], 0.0, q[1]]
    }

    /// `p` kept inside the room for marks: the flat of the top, in from its
    /// rounded corners.
    fn keep(&self, p: P2) -> P2 {
        let (rx, rz) = (self.room[0], self.room[1]);
        let q = [p[0].clamp(-rx, rx), p[1].clamp(-rz, rz)];
        let k = match (q[0] >= 0.0, q[1] >= 0.0) {
            (true, true) => 0,
            (false, true) => 1,
            (false, false) => 2,
            (true, false) => 3,
        };
        let r = (self.radius[k] - self.inset * RAGGED - 0.012).max(0.0).min(rx).min(rz);
        let (sx, sz) = (if q[0] >= 0.0 { 1.0 } else { -1.0 }, if q[1] >= 0.0 { 1.0 } else { -1.0 });
        let c = [sx * (rx - r), sz * (rz - r)];
        let d = [q[0] - c[0], q[1] - c[1]];
        let l = d[0].hypot(d[1]);
        if d[0] * sx > 0.0 && d[1] * sz > 0.0 && l > r && l > 1e-6 { [c[0] + d[0] / l * r, c[1] + d[1] / l * r] } else { q }
    }

    fn lift(&self, layer: f32) -> f32 {
        LIFT[self.level.min(3)] * layer
    }
}

/// A stone's rim in its own frame: each point and the way out of the stone
/// there. Four rounded corners, each a radius of its own, and sides that
/// wander; near the walker a point in three along a side is a chip knocked
/// out of it, and the whole outline is drawn with an unsteady hand
/// ([`WOBBLE`]). Fewer points for a stone further off.
fn rim(s: &Stone) -> Vec<(P2, P2)> {
    let (segs, long, short) = [(4u32, 7u32, 3u32), (3, 2, 1), (1, 0, 0), (1, 0, 0)][s.level.min(3)];
    let signs = [[1.0f32, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
    let corner = |k: usize, t: f32| -> (P2, P2) {
        let r = s.radius[k];
        let a = (k as f32 + t) * std::f32::consts::FRAC_PI_2;
        let o = [a.cos(), a.sin()];
        let c = [signs[k][0] * (s.half[0] - r), signs[k][1] * (s.half[1] - r)];
        (add2(c, [o[0] * r, o[1] * r]), o)
    };
    let rough = s.level == 0;
    let mut out = Vec::new();
    for k in 0..4usize {
        for q in 0..=segs {
            let (p, o) = corner(k, q as f32 / segs as f32);
            // A near stone's corner is not a clean arc.
            let dent = if rough { s.rn(300 + (k as u32) * 8 + q, 0.0, 0.005) } else { 0.0 };
            out.push(([p[0] - o[0] * dent, p[1] - o[1] * dent], o));
        }
        // The side to the next corner: points that wander inwards.
        let (from, side) = corner(k, 1.0);
        let (to, _) = corner((k + 1) % 4, 0.0);
        let mids = if k % 2 == 0 { long } else { short };
        for q in 0..mids {
            let t = (q as f32 + 1.0) / (mids as f32 + 1.0);
            let key = 30 + (k as u32) * 8 + q;
            let dent = if rough && s.rn(key + 900, 0.0, 1.0) < 0.3 { s.rn(key, 0.008, 0.022) } else { s.rn(key, 0.0, 0.005) };
            out.push(([from[0] + (to[0] - from[0]) * t - side[0] * dent, from[1] + (to[1] - from[1]) * t - side[1] * dent], side));
        }
    }
    // The unsteady hand: the outline wanders in and out along its way round.
    let wobble = WOBBLE[s.level.min(3)];
    if wobble > 0.0 {
        let k = s.id as f32 * 0.731;
        for (i, (p, o)) in out.iter_mut().enumerate() {
            let d = wobble * noise::value2(i as f32 * 0.83 + k, k * 0.37, s.seed ^ 0x3b);
            *p = [p[0] - o[0] * d, p[1] - o[1] * d];
        }
    }
    out
}

/// A four-sided face with one normal.
fn face(m: &mut MeshBuilder, p: [V3; 4], n: V3) {
    let base = m.vertex(p[0], n);
    m.vertex(p[1], n);
    m.vertex(p[2], n);
    m.vertex(p[3], n);
    m.quad(base, base + 1, base + 2, base + 3);
}

/// The tones from dark to pale: a stone's washes are a step up or down from
/// its own tone.
const LADDER: [T; 7] = [T::Dark, T::TopB, T::Top, T::TopC, T::Sheen, T::Light, T::Glint];

fn step(tone: T, by: i32) -> T {
    let at = LADDER.iter().position(|t| *t == tone).map_or(2, |k| k as i32);
    LADDER[(at + by).clamp(0, 6) as usize]
}

/// A stone near the walker: its flat top, its worn arris in two steps (the
/// upper one pale where it is worn, face by face) and its sides down to the
/// joints' bed. A stone at half detail has one step.
fn stone(bins: &mut Bins, lay: &Lay, s: &Stone) {
    let rim = rim(s);
    let n = rim.len();
    let up = s.normal();
    let k = (s.inset / FLAT_IN).min(1.0);
    let full = s.level == 0;
    let ring = |inset: f32, down: f32| -> Vec<V3> { rim.iter().map(|(p, o)| s.at(lay, [p[0] - o[0] * inset, p[1] - o[1] * inset], -down)).collect() };
    // The flat's own edge wanders: the worn rim is a ragged band.
    let flat: Vec<V3> = rim
        .iter()
        .enumerate()
        .map(|(i, (p, o))| {
            let f = 0.62 + (RAGGED - 0.62) * noise::value2(i as f32 * 1.37 + s.id as f32 * 0.413, s.id as f32 * 0.29, s.seed ^ 0x3c);
            s.at(lay, [p[0] - o[0] * s.inset * f, p[1] - o[1] * s.inset * f], 0.0)
        })
        .collect();
    let lip = ring(0.0, LIP_DOWN * if full { 1.0 } else { 0.8 });
    let foot: Vec<V3> = rim.iter().map(|(p, _)| s.floor(lay, *p)).collect();
    let out: Vec<V3> = rim.iter().map(|(_, o)| s.out(*o)).collect();
    // The top: a fan round its middle, a low pillow.
    let top = &mut bins[s.tone as usize];
    let c = top.vertex(s.at(lay, [0.0, 0.0], 0.0), up);
    let base = top.mesh.vertices.len() as u32;
    for (p, o) in flat.iter().zip(&out) {
        top.vertex(*p, normalize([up[0] + o[0] * PILLOW, up[1], up[2] + o[2] * PILLOW]));
    }
    for i in 0..n as u32 {
        top.tri(c, base + i, base + (i + 1) % n as u32);
    }
    let arris = if full { ring(ARRIS_IN * k, ARRIS_DOWN) } else { Vec::new() };
    for i in 0..n {
        let j = (i + 1) % n;
        let o = normalize([out[i][0] + out[j][0], 0.0, out[i][2] + out[j][2]]);
        let key = 500 + i as u32;
        // The worn arris, in runs along the rim: a step darker than the top
        // on most of its way round, the top's own tone on some, and pale
        // where a chip has worn bright.
        let run = noise::value2(i as f32 * 0.47 + s.id as f32 * 0.619, s.id as f32 * 0.23, s.seed ^ 0x3d);
        let chip = s.rn(key, 0.0, 1.0);
        let tone = if chip < 0.08 { step(s.tone, 2) } else if chip < 0.17 { step(s.tone, 1) } else if run < 0.42 { s.tone } else { step(s.tone, -1) };
        if full {
            face(&mut bins[tone as usize], [flat[i], flat[j], arris[j], arris[i]], normalize([o[0] * 0.35, 0.94, o[2] * 0.35]));
            let low = if s.rn(key + 100, 0.0, 1.0) < 0.7 { T::Side } else { T::Dark };
            face(&mut bins[low as usize], [arris[i], arris[j], lip[j], lip[i]], normalize([o[0] * 0.75, 0.66, o[2] * 0.75]));
        } else {
            face(&mut bins[tone as usize], [flat[i], flat[j], lip[j], lip[i]], normalize([o[0] * 0.6, 0.8, o[2] * 0.6]));
        }
        let side = if s.rn(key + 200, 0.0, 1.0) < 0.6 { T::Side } else { T::SideB };
        face(&mut bins[side as usize], [lip[i], lip[j], foot[j], foot[i]], o);
    }
}

/// A stone further off: a flat eight-sided top and a skirt that falls to
/// the bed half a joint out, so it reads as a rounded stone with a dark gap
/// round it.
fn plain_stone(bins: &mut Bins, lay: &Lay, s: &Stone) {
    let rim = rim(s);
    let n = rim.len();
    let up = s.normal();
    let flat: Vec<V3> = rim.iter().map(|(p, o)| s.at(lay, [p[0] - o[0] * 0.018, p[1] - o[1] * 0.018], 0.0)).collect();
    let foot: Vec<V3> = rim.iter().map(|(p, o)| s.floor(lay, [p[0] + o[0] * lay.joint * 0.3, p[1] + o[1] * lay.joint * 0.3])).collect();
    let top = &mut bins[s.tone as usize];
    let c = top.vertex(s.at(lay, [0.0, 0.0], 0.0), up);
    let base = top.mesh.vertices.len() as u32;
    for p in &flat {
        top.vertex(*p, up);
    }
    for i in 0..n as u32 {
        top.tri(c, base + i, base + (i + 1) % n as u32);
    }
    let side = &mut bins[T::Side as usize];
    let base = side.mesh.vertices.len() as u32;
    for (i, (_, o)) in rim.iter().enumerate() {
        let nb = normalize([s.out(*o)[0] * 0.8, 0.6, s.out(*o)[2] * 0.8]);
        side.vertex(flat[i], nb);
        side.vertex(foot[i], nb);
    }
    for i in 0..n as u32 {
        let j = (i + 1) % n as u32;
        side.quad(base + i * 2, base + j * 2, base + j * 2 + 1, base + i * 2 + 1);
    }
}

/// A stone far off: a flat top, and the joints along its near side and its
/// right side laid flat beside it in the joints' own dark paint (the packed
/// dirt's), the near one as wide as still shows as a line ([`FAR_LINE`]).
/// The far stones are one closed surface, with no step in depth for the ink
/// to speck.
fn far_stone(bins: &mut Bins, lay: &Lay, s: &Stone) {
    let (hx, far, j) = (s.half[0], s.half[1], lay.joint);
    let up = s.normal();
    // The joint on its near side, as wide as shows from the near end.
    let ahead = (lay.hl - s.c[1]).max(0.0);
    let line = (FAR_LINE * ahead * ahead * s.rn(8, 0.7, 1.4)).min((far * 2.0 + j) * FAR_SHARE).max(j);
    let hz = far + j - line;
    // One far stone in five is a worn, paler one.
    let tone = if s.rn(9, 0.0, 1.0) < 0.2 { step(s.tone, 1) } else { s.tone };
    face(&mut bins[tone as usize], [s.at(lay, [hx, hz], 0.0), s.at(lay, [-hx, hz], 0.0), s.at(lay, [-hx, -far], 0.0), s.at(lay, [hx, -far], 0.0)], up);
    let joint = &mut bins[T::Bed as usize];
    let (x0, x1) = (-hx - j * 0.5, hx + j * 0.5);
    // A little under the top, and never beyond the road's own edge.
    let at = |p: P2| s.at(lay, [(s.c[0] + p[0]).clamp(-lay.hw, lay.hw) - s.c[0], (s.c[1] + p[1]).clamp(-lay.hl, lay.hl) - s.c[1]], -FAR_JOINT);
    face(joint, [at([x1, far + j]), at([x0, far + j]), at([x0, hz]), at([x1, hz])], up);
    face(joint, [at([hx + j, hz]), at([hx, hz]), at([hx, -far]), at([hx + j, -far])], up);
}

/// A ragged blot on the stone's top: round `c`, about `size[0]` across,
/// drawn out `size[1]` times along heading `turn`, of `sides` points, kept on
/// the flat of the top; `at` is how far it stands off the top and its own key.
fn blot(m: &mut MeshBuilder, s: &Stone, lay: &Lay, c: P2, size: P2, shape: (u32, f32), at: (f32, u32)) {
    let (lift, key) = at;
    let (sides, turn) = shape;
    let (r, long) = (size[0], size[1]);
    let k = key as f32 * 1.7 + s.id as f32 * 0.37;
    let up = s.normal();
    let centre = m.vertex(s.at(lay, s.keep(c), lift), up);
    let base = m.mesh.vertices.len() as u32;
    // A blot of few points is an angular facet, one of many a torn wash.
    let torn = if sides >= 8 { 0.3 } else { 0.55 };
    for i in 0..sides {
        let th = sh::TAU * i as f32 / sides as f32;
        let (x, z) = (th.cos(), th.sin());
        let rr = r * (0.5 + 0.6 * noise::value2(x * 1.3 + k, z * 1.3 - k, s.seed ^ 0x77) + 0.3 * noise::value2(x * 3.7 - k, z * 3.7 + k, s.seed ^ 0x78)) * (1.0 + torn * s.rn(2000 + key * 40 + i, -0.5, 0.5));
        let p = rot2([x * rr * long, z * rr], turn);
        m.vertex(s.at(lay, s.keep(add2(c, p)), lift), up);
    }
    for i in 0..sides {
        m.tri(centre, base + i, base + (i + 1) % sides);
    }
}

/// A brush or pen stroke from `a` to `b` on the stone's top, `w` wide at its
/// middle.
fn stroke(m: &mut MeshBuilder, s: &Stone, lay: &Lay, ends: [P2; 2], w: f32, lift: f32) {
    let (a, b) = (s.keep(ends[0]), s.keep(ends[1]));
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]);
    if l < 0.006 {
        return;
    }
    let off = [-d[1] / l * w * 0.5, d[0] / l * w * 0.5];
    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    let up = s.normal();
    face(m, [s.at(lay, a, lift), s.at(lay, add2(mid, off), lift), s.at(lay, b, lift), s.at(lay, [mid[0] - off[0], mid[1] - off[1]], lift)], up);
}

/// A crack across the stone from its edge: jagged legs that thin to a
/// point, in ink, with a pale lip along some of them near the walker.
fn crack(bins: &mut Bins, s: &Stone, lay: &Lay) {
    let legs = [8u32, 4, 0, 0][s.level.min(3)];
    if legs == 0 {
        return;
    }
    let side = (s.rn(40, 0.0, 4.0) as usize).min(3);
    let along = s.rn(41, -0.7, 0.7);
    let (mut p, mut th) = match side {
        0 => ([s.room[0], s.room[1] * along], std::f32::consts::PI),
        1 => ([s.room[0] * along, s.room[1]], -std::f32::consts::FRAC_PI_2),
        2 => ([-s.room[0], s.room[1] * along], 0.0),
        _ => ([s.room[0] * along, -s.room[1]], std::f32::consts::FRAC_PI_2),
    };
    th += s.rn(42, -0.5, 0.5);
    let reach = s.rn(43, 0.6, 1.3) * s.half[0].min(s.half[1]) * 2.0;
    let leg = reach / legs as f32;
    for q in 0..legs {
        let t = q as f32 / legs as f32;
        let next = add2(p, [th.cos() * leg, th.sin() * leg]);
        let w = 0.007 * (1.0 - t) + 0.003;
        stroke(&mut bins[T::Ink as usize], s, lay, [p, next], w, s.lift(2.4));
        if s.level == 0 && q % 2 == 0 {
            // The crack's lip catches the light.
            let off = [-(th.sin()) * w * 1.3, th.cos() * w * 1.3];
            stroke(&mut bins[T::Glint as usize], s, lay, [add2(p, off), add2(next, off)], w * 0.8, s.lift(2.2));
        }
        p = next;
        th += s.rn(50 + q, -0.8, 0.8);
    }
}

/// The hand's marks on one stone's top, as many as its level and `wear` ask
/// for: a broad paler wash over the worn middle with a brighter one inside
/// it, bright facets, brush strokes along the stone's grain, darker patches
/// out by the rim, flecks all over, a crack on some, and pits.
fn marks(bins: &mut Bins, lay: &Lay, s: &Stone) {
    let (l, wear) = (s.level, lay.wear);
    if wear <= 0.0 || l > 2 {
        return;
    }
    // `n` marks: a whole number of them, and one more as often as its rest.
    let some = |n: f32, key: u32| -> u32 {
        let n = n * wear;
        n.floor() as u32 + u32::from(s.rn(key, 0.0, 1.0) < n.fract())
    };
    let spot = |key: u32, share: f32| -> P2 { [s.rn(key, -1.0, 1.0) * s.room[0] * share, s.rn(key + 1, -1.0, 1.0) * s.room[1] * share] };
    let small = s.room[0].min(s.room[1]);
    let long = (s.room[0] / s.room[1].max(0.01)).clamp(0.6, 2.4);
    let grain = s.rn(70, 0.25, 1.0) * if s.rn(71, 0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
    if l == 2 {
        // Far enough to be a stroke of wash and no more.
        if s.rn(60, 0.0, 1.0) < 0.75 * wear {
            let c = spot(100, 0.3);
            let d = [s.room[0] * s.rn(103, 0.4, 0.75), s.room[1] * s.rn(104, -0.25, 0.25)];
            stroke(&mut bins[step(s.tone, 1) as usize], s, lay, [[c[0] - d[0], c[1] - d[1]], add2(c, d)], small * s.rn(105, 0.9, 1.5), s.lift(1.0));
        }
        return;
    }
    // The worn middle: a paler wash, a brighter one inside it.
    let c = spot(100, 0.25);
    blot(&mut bins[step(s.tone, 1) as usize], s, lay, c, [small * s.rn(103, 0.85, 1.1), long * 0.85], ([16u32, 8][l], s.rn(104, -0.3, 0.3)), (s.lift(1.0), 105));
    for q in 0..some([1.6, 0.6][l], 61) {
        let key = 120 + q * 8;
        blot(&mut bins[step(s.tone, 2) as usize], s, lay, add2(c, spot(key, 0.35)), [small * s.rn(key + 3, 0.3, 0.55), s.rn(key + 4, 1.0, 1.9)], ([10u32, 6][l], grain + s.rn(key + 5, -0.4, 0.4)), (s.lift(1.3), key + 6));
    }
    // Darker patches out by the rim.
    for q in 0..some([3.5, 1.2][l], 62) {
        let key = 160 + q * 8;
        let p = spot(key, 1.0);
        let out = s.rn(key + 6, 0.75, 1.0);
        let p = if s.rn(key + 2, 0.0, 1.0) < 0.5 { [p[0].signum() * s.room[0] * out, p[1]] } else { [p[0], p[1].signum() * s.room[1] * out] };
        blot(&mut bins[step(s.tone, -1) as usize], s, lay, p, [small * s.rn(key + 3, 0.14, 0.34), s.rn(key + 4, 1.0, 2.0)], ([8u32, 5][l], s.rn(key + 5, 0.0, sh::TAU)), (s.lift(1.15), key + 5));
    }
    // Bright facets, as a palette knife leaves them.
    for q in 0..some([4.0, 1.0][l], 63) {
        let key = 240 + q * 8;
        blot(&mut bins[T::Light as usize], s, lay, spot(key, 0.8), [small * s.rn(key + 3, 0.06, 0.14), s.rn(key + 4, 1.5, 3.0)], ([5u32, 4][l], grain + s.rn(key + 5, -0.5, 0.5)), (s.lift(1.6), key + 6));
    }
    // Brush strokes along the stone's grain: mostly bright, a few dark, the
    // brightest thin.
    for q in 0..some([24.0, 8.0][l], 64) {
        let key = 400 + q * 6;
        let a = spot(key, if q % 3 == 0 { 0.95 } else { 0.6 });
        let th = grain + 0.5 * (a[0] * 11.0 + grain).sin() + s.rn(key + 5, -0.25, 0.25);
        let len = small * s.rn(key + 2, 0.3, 0.95);
        let pick = s.rn(key + 3, 0.0, 1.0);
        let (tone, w) = if pick < 0.55 { (T::Light, s.rn(key + 4, 0.005, 0.011)) } else if pick < 0.8 { (T::Glint, s.rn(key + 4, 0.003, 0.006)) } else { (T::Dark, s.rn(key + 4, 0.004, 0.008)) };
        stroke(&mut bins[tone as usize], s, lay, [a, add2(a, [th.cos() * len, th.sin() * len])], w, s.lift(1.9));
    }
    // Flecks all over the top, as a knife's edge chips the paint: short and
    // broad, a step paler or darker than the stone.
    for q in 0..some([40.0, 8.0][l], 66) {
        let key = 800 + q * 6;
        let a = spot(key, 1.0);
        let th = grain + s.rn(key + 5, -1.2, 1.2);
        let len = s.rn(key + 2, 0.015, 0.045);
        let pick = s.rn(key + 3, 0.0, 1.0);
        let tone = if pick < 0.35 { step(s.tone, 1) } else if pick < 0.55 { step(s.tone, 2) } else { step(s.tone, -1) };
        stroke(&mut bins[tone as usize], s, lay, [a, add2(a, [th.cos() * len, th.sin() * len])], len * s.rn(key + 4, 0.45, 0.8), s.lift(1.45));
    }
    // A crack on some.
    if s.rn(72, 0.0, 1.0) < [0.45, 0.25][l] * wear.min(1.0) {
        crack(bins, s, lay);
    }
    // Pits.
    for q in 0..some([6.0, 0.0][l], 65) {
        let key = 600 + q * 4;
        let a = spot(key, 1.0);
        let th = s.rn(key + 2, 0.0, sh::TAU);
        let r = s.rn(key + 3, 0.003, 0.006);
        stroke(&mut bins[T::Ink as usize], s, lay, [a, add2(a, [th.cos() * r * 2.2, th.sin() * r * 2.2])], r * 1.3, s.lift(2.2));
    }
}

/// A pebble lying in a joint: a low many-sided cap on the bed at `c` (the
/// plan, before it is drawn out), `r` across.
fn pebble(m: &mut MeshBuilder, lay: &Lay, c: P2, r: f32, shape: (u32, f32, f32)) {
    let (sides, turn, long) = shape;
    // None hangs over the road's own edge.
    if c[0].abs() + r * 1.6 > lay.hw || c[1].abs() + r * 1.6 > lay.hl {
        return;
    }
    let w = lay.warp(c);
    let y = lay.ground(w[0]) - DEEP;
    let top = m.vertex([w[0], y + r * 0.55, w[1]], [0.0, 1.0, 0.0]);
    let base = m.mesh.vertices.len() as u32;
    for i in 0..sides {
        let th = sh::TAU * i as f32 / sides as f32;
        let o = rot2([th.cos() * long, th.sin()], turn);
        m.vertex([w[0] + o[0] * r, y - 0.001, w[1] + o[1] * r], normalize([o[0], 0.45, o[1]]));
    }
    for i in 0..sides {
        m.tri(top, base + i, base + (i + 1) % sides);
    }
}

/// The pebbles in the joints along a near stone's near side and its right
/// side, and a few where the corners leave more room; `x` and `z` are the
/// stone's own stretch of its course.
fn pebbles(bins: &mut Bins, lay: &Lay, s: &Stone, x: P2, z: P2) {
    if lay.grit <= 0.0 || s.level > 1 {
        return;
    }
    let near = s.level == 0;
    let (every, sides) = if near { (0.04, 6u32) } else { (0.16, 4u32) };
    let j = lay.joint;
    let big = (j * 0.75).min(0.026);
    let mut lay_one = |key: u32, c: P2, r: f32| {
        let tone = if sh::rnd(s.seed ^ 0x9eb, s.id, key) < 0.6 { T::Pebble } else { T::PebbleB };
        pebble(&mut bins[tone as usize], lay, c, r, (sides, s.rn(key + 1, 0.0, sh::TAU), s.rn(key + 2, 1.0, 1.5)));
    };
    let along = ((x[1] - x[0]) / every * lay.grit).round() as u32;
    for q in 0..along {
        let key = 3000 + q * 4;
        lay_one(key, [x[0] + (x[1] - x[0]) * s.rn(key, 0.0, 1.0), z[1] + j * s.rn(key + 3, -0.3, 0.3)], big * s.rn(key + 2, 0.55, 1.0));
    }
    let across = ((z[1] - z[0]) / every * lay.grit).round() as u32;
    for q in 0..across {
        let key = 3400 + q * 4;
        lay_one(key, [x[1] + j * s.rn(key + 3, -0.3, 0.3), z[0] + (z[1] - z[0]) * s.rn(key, 0.0, 1.0)], big * s.rn(key + 2, 0.55, 1.0));
    }
    if near {
        // Where four corners meet there is room for bigger ones.
        for q in 0..(2.0 * lay.grit).round() as u32 {
            let key = 3800 + q * 4;
            let th = s.rn(key, 0.0, sh::TAU);
            let d = j * s.rn(key + 3, 0.0, 0.55);
            lay_one(key, [x[1] + th.cos() * d, z[1] + th.sin() * d], (big * s.rn(key + 2, 0.85, 1.4)).min(0.03));
        }
    }
}

/// A stretch of the far painted ground from `x[0]` to `x[1]` across the
/// road and `z[0]` to `z[1]` along it, laid in pieces so it follows the
/// camber, a little under the stones' tops.
fn ground(m: &mut MeshBuilder, lay: &Lay, x: P2, z: P2) {
    if x[1] - x[0] < 1e-3 || z[1] - z[0] < 1e-3 {
        return;
    }
    let n = ((x[1] - x[0]) / PIECE).ceil().max(1.0) as u32;
    let base = m.mesh.vertices.len() as u32;
    for i in 0..=n {
        let px = x[0] + (x[1] - x[0]) * i as f32 / n as f32;
        let nb = normalize([-lay.slope(px), 1.0, 0.0]);
        m.vertex([px, lay.ground(px) - SINK, z[1]], nb);
        m.vertex([px, lay.ground(px) - SINK, z[0]], nb);
    }
    for i in 0..n {
        m.quad(base + i * 2, base + i * 2 + 2, base + i * 2 + 3, base + i * 2 + 1);
    }
}

/// The joints' bed under the whole road, following the camber, and the
/// road's own sides down to the ground.
fn bed(bins: &mut Bins, lay: &Lay) {
    let n = ((lay.hw * 2.0) / PIECE).ceil().max(1.0) as u32;
    let xs: Vec<f32> = (0..=n).map(|i| -lay.hw + lay.hw * 2.0 * i as f32 / n as f32).collect();
    let m = &mut bins[T::Bed as usize];
    let base = m.mesh.vertices.len() as u32;
    for x in &xs {
        let nb = normalize([-lay.slope(*x), 1.0, 0.0]);
        m.vertex([*x, lay.ground(*x) - DEEP, lay.hl], nb);
        m.vertex([*x, lay.ground(*x) - DEEP, -lay.hl], nb);
    }
    for i in 0..n {
        m.quad(base + i * 2, base + i * 2 + 2, base + i * 2 + 3, base + i * 2 + 1);
    }
    let m = &mut bins[T::SideB as usize];
    for w in xs.windows(2) {
        for (z, nz) in [(lay.hl, 1.0f32), (-lay.hl, -1.0)] {
            face(m, [[w[0], lay.ground(w[0]) - SINK, z], [w[1], lay.ground(w[1]) - SINK, z], [w[1], 0.0, z], [w[0], 0.0, z]], [0.0, 0.0, nz]);
        }
    }
    for (x, nx) in [(lay.hw, 1.0f32), (-lay.hw, -1.0)] {
        let y = lay.ground(x) - SINK;
        face(m, [[x, y, -lay.hl], [x, y, lay.hl], [x, 0.0, lay.hl], [x, 0.0, -lay.hl]], [nx, 0.0, 0.0]);
    }
}

/// Every stone of the road, the far painted ground and the bed, in their
/// tones' bins.
fn road(lay: &Lay) -> Bins {
    let mut bins: Bins = Default::default();
    bed(&mut bins, lay);
    let mut painted_from = -lay.hl;
    for (j, course) in lay.courses().iter().enumerate() {
        let (z1, z0) = (course[0], course[0] - course[1]);
        let ahead = lay.hl - (z0 + z1) * 0.5;
        if lay.level(0.0, ahead) >= PAINTED {
            // This course and every one beyond it is the painted ground.
            painted_from = z1;
            break;
        }
        let mut drawn: Option<P2> = None;
        for (k, cell) in lay.cells(j as u32).iter().enumerate() {
            let level = lay.level((cell[0] + cell[1]) * 0.5, ahead);
            if level >= PAINTED {
                continue;
            }
            drawn = Some([drawn.map_or(cell[0], |d| d[0]), cell[1]]);
            let s = Stone::new(lay, (j as u32, k as u32), *cell, [z0, z1], level);
            match level {
                0 | 1 => stone(&mut bins, lay, &s),
                2 => plain_stone(&mut bins, lay, &s),
                _ => far_stone(&mut bins, lay, &s),
            }
            marks(&mut bins, lay, &s);
            pebbles(&mut bins, lay, &s, *cell, [z0, z1]);
        }
        let far = &mut bins[T::Far as usize];
        match drawn {
            Some(d) => {
                ground(far, lay, [-lay.hw, (d[0] + LAP).min(lay.hw)], [z0, z1]);
                ground(far, lay, [(d[1] - LAP).max(-lay.hw), lay.hw], [z0, z1]);
            }
            None => ground(far, lay, [-lay.hw, lay.hw], [z0, z1]),
        }
    }
    if painted_from > -lay.hl + 1e-3 {
        let far = &mut bins[T::Far as usize];
        ground(far, lay, [-lay.hw, lay.hw], [-lay.hl, painted_from]);
        // Its near edge closes down to the bed.
        let n = ((lay.hw * 2.0) / PIECE).ceil().max(1.0) as u32;
        for i in 0..n {
            let (a, b) = (-lay.hw + lay.hw * 2.0 * i as f32 / n as f32, -lay.hw + lay.hw * 2.0 * (i + 1) as f32 / n as f32);
            face(&mut bins[T::Side as usize], [[a, lay.ground(a) - SINK, painted_from], [b, lay.ground(b) - SINK, painted_from], [b, lay.ground(b) - DEEP, painted_from], [a, lay.ground(a) - DEEP, painted_from]], [0.0, 0.0, 1.0]);
        }
    }
    bins
}

fn triangles(bins: &Bins) -> usize {
    bins.iter().map(|b| b.mesh.indices.len() / 3).sum()
}

/// The road laid inside the budget: the full detail reaches as far as
/// [`ROOM`] lets it.
fn fitted(v: &Values, seed: u32) -> (Lay, Bins) {
    let mut lay = Lay::new(v, seed);
    let mut bins = road(&lay);
    for _ in 0..12 {
        let n = triangles(&bins);
        if n <= ROOM {
            break;
        }
        lay.far *= (ROOM as f32 / n as f32).sqrt().min(0.97) * 0.99;
        bins = road(&lay);
    }
    (lay, bins)
}

fn done(m: MeshBuilder) -> Mesh {
    let mut m = m.finish();
    sh::fix_winding(&mut m);
    m
}

/// How the road is painted (read by its two blocks' paints: a build
/// without a block leaves some of it unread).
#[derive(Debug, Clone, Copy)]
#[cfg_attr(not(all(feature = "material-cobblestones", feature = "material-packed-dirt")), allow(dead_code))]
struct Look {
    tone: f32,
    tint: V3,
    facet: f32,
    lines: f32,
    dashes: f32,
    grain: f32,
    polish: f32,
    grit: f32,
    cobble: f32,
}

/// The cobblestone block's folded paint in one of the stones' tones (`tone`
/// times the block's own, tinted); `None` for a tone that is not the
/// stones', and in a build without the block. On the tops the recipe's
/// cells are laid small as facets, each a tone of its own with a pale line
/// between them and brush dashes over them; the sides and the pen's marks
/// are plain; the far ground draws the recipe's own cobbles at the stones'
/// size, dark joints between them.
#[cfg(feature = "material-cobblestones")]
fn stone_paint(t: T, look: &Look, seed: u32) -> Option<Surface> {
    use crate::cobbles::{self as cb, Tone as C};
    use evani_procedural::surface::srgb_to_linear as lin;
    // The block's folded paint: what `linked::surface` gives a composition.
    let folded = cb::surface(cb::SEED);
    let base = cb::Look::DEFAULT;
    let rgb = |f: C, gain: f32| -> V3 { std::array::from_fn(|i| (lin(cb::PALETTE[f as usize][i]) * gain * look.tint[i]).clamp(0.0, 1.0)) };
    let times = |c: V3, k: f32| -> V3 { [(c[0] * k).min(1.0), (c[1] * k).min(1.0), (c[2] * k).min(1.0)] };
    let g = look.tone;
    // The tone, whether it is a top (faceted) and how polished it is.
    let (c, top, polish) = match t {
        T::Top => (rgb(C::Top, g), true, 0.0),
        T::TopB => (rgb(C::TopB, g), true, 0.0),
        T::TopC => (rgb(C::TopC, g), true, 0.3),
        T::Sheen => (rgb(C::Wear, g), true, 0.7),
        T::Light => (rgb(C::Scratch, g * 1.05), true, 1.0),
        T::Glint => (rgb(C::Scratch, g * 1.35), false, 1.0),
        T::Dark => (rgb(C::SideB, g * 1.1), false, 0.0),
        T::Side => (rgb(C::Side, g * 1.6), false, 0.0),
        T::SideB => (rgb(C::SideB, g * 1.2), false, 0.0),
        T::Ink => (rgb(C::Ink, 1.0), false, 0.0),
        T::Far => (rgb(C::Top, g * 0.85), false, 0.2),
        _ => return None,
    };
    let rough = (base.rough - 0.4 * look.polish * polish).clamp(0.2, 1.0);
    let unit = |m: f32| ((m - 0.05) / 0.95).clamp(0.0, 1.0);
    let high = |m: f32| ((m - 0.03) / 0.97).clamp(0.0, 1.0);
    let wide = |m: f32| ((m - 0.002) / 0.048).clamp(0.0, 1.0);
    let k = t as u32;
    let mut s = if t == T::Far {
        // The recipe's own cobbles, a stone's size, dark joints between them.
        let size = 1.25 * look.cobble;
        folded
            .extras(1 << 1)
            .set_colour(0, c)
            .set_colour(1, rgb(C::SideB, g * 0.9))
            .set_colour(2, rgb(C::Wear, g * 0.85))
            .number(0, unit(size))
            .number(1, high(size))
            .number(2, wide(0.03))
            .number(3, 0.6)
            .number(4, rough)
            .number(5, 0.8)
            .number(6, 0.5)
            .number(7, 0.0)
            .number(8, 1.0)
            .scale(1.0)
    } else if top {
        let dashed = look.dashes > 0.0;
        folded
            .extras((1 << 1) | if dashed { 1 << 4 } else { 0 })
            .set_colour(0, c)
            .set_colour(1, times(c, 1.0 + 0.9 * look.lines))
            .set_colour(2, times(c, 1.0 + 0.35 * look.facet))
            .number(0, unit(FACET_SIZE))
            .number(1, high(FACET_SIZE))
            .number(2, wide(FACET_SIZE * 0.08))
            .number(3, 0.8)
            .number(4, rough)
            .number(5, look.facet)
            .number(6, 0.25 * look.lines)
            .number(7, 0.5 * look.dashes)
            .scale(look.grain)
    } else {
        folded.extras(0).set_colour(0, c).set_colour(1, c).set_colour(2, c).number(0, 1.0).number(1, 1.0).number(2, 0.0).number(3, 0.3).number(4, rough).number(5, 0.0).number(6, 0.0).number(7, 0.0).scale(look.grain)
    };
    s = s.seed(seed ^ (k + 1).wrapping_mul(0x9e37));
    s.roughness = rough;
    Some(s)
}

#[cfg(not(feature = "material-cobblestones"))]
fn stone_paint(_t: T, _look: &Look, _seed: u32) -> Option<Surface> {
    None
}

/// The packed dirt block's folded paint for the joints: the bed in one of
/// the block's dark tones with the recipe's own small stones drawn in a
/// paler one, the pebbles plain in the block's two pebble tones; `None` for
/// a tone that is not the joints', and in a build without the block.
#[cfg(feature = "material-packed-dirt")]
fn dirt_paint(t: T, look: &Look, seed: u32) -> Option<Surface> {
    use crate::packed_dirt::{self as pd, Tone as D};
    use evani_procedural::surface::srgb_to_linear as lin;
    // The block's folded paint: what `linked::surface` gives a composition.
    let folded = pd::surface(pd::SEED);
    let rgb = |f: D, gain: f32| -> V3 { std::array::from_fn(|i| (lin(pd::PALETTE[f as usize][i]) * gain).clamp(0.0, 1.0)) };
    let s = match t {
        T::Bed => folded.set_colour(0, rgb(D::Top, 0.32)).set_colour(1, rgb(D::Wear, 0.6)).set_colour(2, rgb(D::Bed, 0.4)).number(1, 0.05).number(2, (0.6 * look.grit).clamp(0.0, 1.0)),
        T::Pebble => folded.extras(0).set_colour(0, rgb(D::Pebble, 1.0)).set_colour(1, rgb(D::Wear, 1.0)).number(2, 0.0),
        T::PebbleB => folded.extras(0).set_colour(0, rgb(D::PebbleB, 1.0)).set_colour(1, rgb(D::Pebble, 1.0)).number(2, 0.0),
        _ => return None,
    };
    Some(s.seed(seed ^ (t as u32 + 1).wrapping_mul(0x9e37)).scale(1.0))
}

#[cfg(not(feature = "material-packed-dirt"))]
fn dirt_paint(_t: T, _look: &Look, _seed: u32) -> Option<Surface> {
    None
}

/// The plain road the asset was before column 157: rounded units laid in
/// rows along a gentle bend over a bed.
fn plain(v: &Values, seed: u32) -> Output {
    use evani_procedural::{build as b, geo};
    let (w, c) = (v.f("width"), v.f("cobble"));
    let path = b::s_path(v.f("length"), 1.2, 0.0, 40);
    let bed = b::sweep(&path, &[[-w * 0.5, 0.0], [w * 0.5, 0.0], [w * 0.5, 0.05], [-w * 0.5, 0.05]], true);
    let (size, gap) = ([c, c * 0.5, c * 0.85], c * 0.12);
    let width = w - 0.05;
    let rows = (b::path_len(&path) / (size[0] + gap)).floor().max(1.0) as u32;
    let cols = (width / (size[2] + gap)).floor().max(1.0) as u32;
    let unit = b::rounded_box(size, c * 0.22, 2, [0.0; 3]);
    let mut cobbles = Mesh::default();
    for i in 0..rows {
        let (p, yaw, right) = b::along(&path, (i as f32 + 0.5) / rows as f32);
        let shift = if i % 2 == 1 { 0.5 } else { 0.0 };
        for j in 0..cols {
            let x = ((j as f32 + 0.5 + shift) / cols as f32 - 0.5) * width;
            if x.abs() + size[2] * 0.5 > width * 0.5 {
                continue;
            }
            let k = i * 977 + j;
            let at = [p[0] + right[0] * x, p[1] + sh::range(seed, k, 2, 0.0, size[1] * 0.25) + 0.02, p[2] + right[2] * x];
            geo::merge(&mut cobbles, &sh::place(&unit, 1.0, yaw + sh::range(seed, k, 1, -0.06, 0.06), 0.0, at));
        }
    }
    Output::Parts(vec![Part::new(bed, [0.16, 0.15, 0.14]), Part::new(cobbles, v.color("color"))])
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain(&Values::defaults(&PLAIN), seed);
    }
    let (lay, bins) = fitted(v, seed);
    let colour = v.color("color");
    let look = Look {
        tone: v.f("tone").clamp(0.1, 4.0),
        tint: std::array::from_fn(|i| (colour[i] / COLOR[i]).clamp(0.0, 4.0)),
        facet: v.f("facet").clamp(0.0, 1.0),
        lines: v.f("lines").clamp(0.0, 1.0),
        dashes: v.f("dashes").clamp(0.0, 1.0),
        grain: v.f("grain").clamp(0.3, 4.0),
        polish: v.f("polish").clamp(0.0, 1.0),
        grit: lay.grit,
        cobble: lay.cobble,
    };
    // Bare, the stones draw flat in the stone colour, the joints dark.
    let flat = |k: usize| -> V3 {
        let shade = [0.5, 0.44, 0.56, 0.68, 0.82, 0.95, 0.3, 0.26, 0.16, 0.04, 0.46, 0.08, 0.2, 0.14][k];
        [colour[0] * shade, colour[1] * shade, colour[2] * shade]
    };
    let parts = bins
        .into_iter()
        .zip(ALL)
        .filter(|(m, _)| !m.mesh.indices.is_empty())
        .map(|(m, t)| match stone_paint(t, &look, seed).or_else(|| dirt_paint(t, &look, seed)) {
            Some(s) => Part::surfaced(done(m), s),
            None => Part::new(done(m), flat(t as usize)).material("stone"),
        })
        .collect();
    Output::Parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made(set: &[(&str, f32)], seed: u32, density: f32) -> Vec<Part> {
        let reg = crate::registry();
        let Some(a) = reg.get("roads-cobblestone-roads") else { panic!("the asset is not in this build") };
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

    /// The road stays inside Evani.commons' budget (100,000 triangles at
    /// High) with room to spare, Low draws no more, it lies on the ground
    /// over its middle and every part is sound.
    #[test]
    fn the_road_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("roads-cobblestone-roads: {th} triangles at High, {tl} at Low; the detail reaches {} of its full way", fitted(&Values::defaults(&PARAMS), 1).0.far);
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 40_000 && th < 97_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "a vertex is not finite");
        }
        let (lo, hi) = bounds(&high);
        assert!(lo[1] >= 0.0 && hi[1] < TOP + CAMBER + 0.02, "y {} .. {}", lo[1], hi[1]);
        assert!((lo[0] + WIDTH * 0.5).abs() < 0.02 && (hi[0] - WIDTH * 0.5).abs() < 0.02, "x {} .. {}", lo[0], hi[0]);
        assert!((lo[2] + LENGTH * 0.5).abs() < 0.02 && (hi[2] - LENGTH * 0.5).abs() < 0.02, "z {} .. {}", lo[2], hi[2]);
    }

    /// The stones lie in courses of their own depths, one to one and a half
    /// depths long, never overlapping, and the detail thins out away from the
    /// walker: full in front of the feet, the painted ground far off and
    /// far to the side.
    #[test]
    fn the_stones_lie_in_courses_and_the_detail_thins_out() {
        let lay = Lay::new(&Values::defaults(&PARAMS), 1);
        let courses = lay.courses();
        assert!(courses.len() > 100, "{} courses", courses.len());
        let depth: f32 = courses.iter().map(|c| c[1]).sum();
        assert!((depth - LENGTH).abs() < 0.01, "the courses fill the road: {depth}");
        assert!(courses.iter().all(|c| c[1] > COBBLE * 0.45 && c[1] < COBBLE * 1.7));
        for j in [0u32, 7, 40] {
            let cells = lay.cells(j);
            assert!((cells[0][0] + lay.hw).abs() < 1e-4 && (cells[cells.len() - 1][1] - lay.hw).abs() < 1e-4, "course {j} spans the road");
            assert!(cells.windows(2).all(|w| (w[0][1] - w[1][0]).abs() < 1e-4), "course {j} has a gap or an overlap");
            assert!(cells.iter().all(|c| c[1] - c[0] > COBBLE * 0.44 && c[1] - c[0] < COBBLE * 2.6), "course {j}: a stone's length");
        }
        // The joints break from course to course.
        let (a, b) = (lay.cells(3), lay.cells(4));
        let shared = a.iter().filter(|c| b.iter().any(|d| (c[1] - d[1]).abs() < 0.02)).count();
        assert!(shared * 5 < a.len(), "{shared} of {} joints run through", a.len());
        assert_eq!(lay.level(0.0, 3.0), 0, "in front of the walker");
        assert_eq!(lay.level(0.0, 0.5), 1, "under the feet");
        assert_eq!(lay.level(0.0, 10.0), 2);
        assert_eq!(lay.level(0.0, 40.0), PAINTED, "the far end");
        assert_eq!(lay.level(20.0, 3.0), PAINTED, "far to the side");
        assert!((lay.ground(0.0) - lay.ground(lay.hw) - CAMBER).abs() < 1e-5, "the crown stands over the edges");
    }

    /// The seed moves the stones, wear 0 leaves them bare of marks, grit 0
    /// leaves the joints bare of pebbles; the plain road is its `photoreal` 1.
    #[test]
    fn seed_wear_grit_and_photoreal_shape_the_road() {
        let (a, b) = (made(&[], 1, 1.0), made(&[], 2, 1.0));
        assert_ne!(a[0].mesh.vertices, b[0].mesh.vertices);
        assert!((bounds(&a).0[0] - bounds(&b).0[0]).abs() < 0.005);
        let lay = Lay::new(&Values::defaults(&PARAMS), 1);
        let n = |wear: f32, grit: f32| triangles(&road(&Lay { wear, grit, ..lay }));
        assert!(n(0.0, 1.0) < n(1.0, 1.0) * 4 / 5, "wear 0: {} of {}", n(0.0, 1.0), n(1.0, 1.0));
        assert!(n(1.0, 0.0) < n(1.0, 1.0) * 19 / 20, "grit 0: {} of {}", n(1.0, 0.0), n(1.0, 1.0));
        let plain = made(&[("photoreal", 1.0)], 1, 1.0);
        assert_eq!(plain.len(), 2);
        assert!(plain.iter().all(|p| p.surface.is_none()));
    }

    /// The grit lies in the hollows: the bed and every pebble are under the
    /// stones' tops, between them; far off, where a joint is a flat strip
    /// of the bed's paint beside its stone, it still lies under the top.
    #[test]
    fn the_grit_lies_in_the_joints_under_the_tops() {
        let lay = Lay::new(&Values::defaults(&PARAMS), 1);
        let bins = road(&lay);
        for t in [T::Bed, T::Pebble, T::PebbleB] {
            let m = &bins[t as usize].mesh;
            assert!(!m.vertices.is_empty(), "{t:?} is empty");
            for v in &m.vertices {
                let top = lay.ground(v[0]);
                let under = if t == T::Bed { FAR_JOINT } else { 0.005 };
                assert!(v[1] < top - under && v[1] > top - DEEP - 0.005, "{t:?} at {} under a top at {top}", v[1]);
            }
        }
    }

    /// With its blocks in the build the stones wear the cobblestone block's
    /// folded paint and the joints the packed dirt's, each its own recipe
    /// and variant; without a block its parts are bare.
    #[test]
    fn the_road_wears_its_two_blocks() {
        let look = Look { tone: 1.0, tint: [1.0; 3], facet: FACET, lines: LINES, dashes: DASHES, grain: GRAIN, polish: POLISH, grit: 1.0, cobble: COBBLE };
        for t in ALL {
            let stone = stone_paint(t, &look, 1);
            let dirt = dirt_paint(t, &look, 1);
            let joints = matches!(t, T::Bed | T::Pebble | T::PebbleB);
            assert_eq!(stone.is_some(), cfg!(feature = "material-cobblestones") && !joints, "{t:?}");
            assert_eq!(dirt.is_some(), cfg!(feature = "material-packed-dirt") && joints, "{t:?}");
        }
        #[cfg(feature = "material-cobblestones")]
        {
            let folded = crate::cobbles::surface(crate::cobbles::SEED);
            for t in ALL {
                if let Some(s) = stone_paint(t, &look, 1) {
                    assert_eq!((s.block[0], s.block[1]), (folded.block[0], folded.block[1]), "{t:?}: the masonry recipe's cobbles");
                }
            }
            assert_eq!(crate::linked::surface("material:stonework.cobble", evani_procedural::style::REALISM), Some(folded));
        }
        #[cfg(feature = "material-packed-dirt")]
        {
            let folded = crate::packed_dirt::surface(crate::packed_dirt::SEED);
            for t in [T::Bed, T::Pebble, T::PebbleB] {
                let Some(s) = dirt_paint(t, &look, 1) else { panic!("the block is in this build") };
                assert_eq!((s.block[0], s.block[1]), (folded.block[0], folded.block[1]), "{t:?}: the ground recipe's soil");
            }
            assert_eq!(crate::linked::surface("material:ground.soil.packed", evani_procedural::style::REALISM), Some(folded));
        }
    }

    /// Composed with its blocks compiled in, the road links both and leaves
    /// nothing out: the cobblestones as its surface, the packed dirt as a
    /// layer it wears on its own joints.
    #[cfg(all(feature = "compose", feature = "material-cobblestones", feature = "material-packed-dirt"))]
    #[test]
    fn the_road_links_its_two_blocks() {
        use evani_procedural::compose::Options;
        let style = evani_procedural::style::REALISM;
        let r = crate::registry();
        let mut reg = evani_core::params::ParamRegistry::default();
        assert!(r.register_params(&mut reg).is_ok());
        let Some(g) = r.generate(&reg, "roads-cobblestone-roads", style) else { panic!("compiled in") };
        let before = g.output.clone();
        let a = crate::linked::assemble(&r, &reg, "roads-cobblestone-roads", g.output, style, &Options { max_instances: 0, ..Options::default() });
        assert!(a.missing.is_empty(), "{:?}", a.missing);
        assert_eq!(a.surfaces, vec!["material:stonework.cobble"]);
        assert_eq!(a.layers.len(), 1);
        assert_eq!(a.layers[0].block, "material:ground.soil.packed");
        assert!(a.layers[0].drawn, "the joints wear the packed dirt");
        assert!(a.output == before, "the road is drawn as it draws itself");
    }
}
