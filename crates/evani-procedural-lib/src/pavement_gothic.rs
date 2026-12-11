// evani-block mod: feature = "roads-pavements"
//! Pavements, Gothic Hand-Drawn (roads-pavements; Evani.commons column 158):
//! a town pavement as its reference draws one, a broad stretch of square
//! paving slabs running away from a walker, a kerb edge along one side, laid
//! on the ground with y up.
//!
//! Built from its blocks (`catalog/procedural/blocks.json`), never drawing
//! their content:
//!
//! - **The flagstone paving** (`material:stonework.flagstone`, a surface
//!   link) is what the slabs wear: the block's folded paint
//!   ([`crate::flagstone::surface`], the masonry recipe's flagstones) in the
//!   block's own tones ([`crate::flagstone::PALETTE`]), with the recipe's
//!   drawn joints off as on the block's own piece, the pavement's joints
//!   being real. A build without the block leaves the slabs bare.
//! - **The road kerbs** (`roads-road-kerbs`, a part) are the kerb edge: the
//!   block's own low kerb, the row of big blocks along the front of its
//!   paved bend, taken from the block's output as it is made and laid block
//!   after block along the pavement's edge ([`kerb_edge`]). A build without
//!   the block has no kerb edge. (The engine's part join places a whole
//!   block at its parent's spot; a kerb set does not edge a pavement that
//!   way, so the pavement lays the block's run itself and a scene that
//!   composes it does not place the set again.)
//!
//! What is the pavement's own is its shape: the slabs. Square flags on one
//! straight grid (stack bond: the joints run through both ways), each cut a
//! joint's half-width short of its neighbours with rounded corners, a
//! bevelled rim worn paler than the stone (a slab in five has a chipped
//! corner, and a point in six along an edge is a chip knocked out of it)
//! and a side down into the joint, lying a few millimetres higher or lower
//! than the next and tilted a little, over a dark bed.
//!
//! The hand's marks are thin real geometry on the slabs' tops, under a
//! millimetre and a half proud so the ink does not outline them: broad
//! washes half a tone paler and darker, dark lichened patches (a torn blot
//! with a second lobe and a scatter of small ones round it), pale flaked
//! patches out by the rim, a few short brush strokes and pale flecks; one
//! slab in seven is stained dark and one in eleven cracked from an edge
//! inwards. Under them the flagstone paint's own surface grain is laid
//! broad and its flecks are a brush's dashes. The marks are fullest along
//! the walker's line at the near end (+z) and thin out with distance and to
//! the sides, as a drawing's far ground is laid in with fewer strokes, so
//! the whole stays inside Evani.commons' triangle budget. Far from the
//! walker a slab is a flat top with a shallow fall to the joints along the
//! walker's line, the far pavement one closed surface ([`far_stone`]).
//!
//! The pavement's middle is over the origin: its kerb along its +x edge,
//! its near end at +z, the walker's line `walk` metres in from the kerb.
//! `photoreal` 1 gives the plain pavement the asset was before this column.

use evani_procedural::geo::{Mesh, MeshBuilder, normalize};
use evani_procedural::surface::Surface;
use evani_procedural::{Output, ParamSpec as P, Part, Values, noise, shapes as sh};

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The defaults: the pavement's width with its kerb and its length (seventy
/// of the kerb block's low blocks, so the run is laid at its own size), a
/// slab's size, how far from the kerb the walker's line runs (m) and the
/// multiplier on the flagstone's tones.
pub const WIDTH: f32 = 30.0;
pub const LENGTH: f32 = 53.62;
pub const SLAB: f32 = 0.78;
pub const WALK: f32 = 3.2;
pub const TONE: f32 = 1.35;
pub const COLOR: V3 = [0.5, 0.48, 0.45];
/// The pavement's slate against the flagstone sample's: a greyer stone, less
/// blue (a multiplier on each tone's red, green and blue).
pub const SLATE: V3 = [1.09, 0.995, 0.8];
/// The size the flagstone paint's own surface grain is laid at on the slabs
/// (metres per unit of the paint's pattern: finer than on the block's own
/// piece, a brushed grain).
#[cfg(feature = "material-flagstone-paving")]
const GRAIN: f32 = 3.0;
/// The paint's own flecks (the masonry recipe's fifth extra), laid as a
/// brush's short dashes across the slabs: how many of the pattern's cells
/// carry one, and their tone against the stone's.
#[cfg(feature = "material-flagstone-paving")]
const DASHES: f32 = 0.6;
#[cfg(feature = "material-flagstone-paving")]
const DASH: f32 = 1.13;
/// The height of the slabs' tops over the ground and of the joints' bed (m).
pub const TOP: f32 = 0.1;
pub const BED: f32 = 0.078;

pub const PARAMS: [P; 8] = [
    P::num("width", WIDTH, 1.0, 40.0).unit("m").describe("Pavement width with its kerb (m)"),
    P::num("length", LENGTH, 2.0, 80.0).unit("m").describe("Length (m)"),
    P::num("slab", SLAB, 0.3, 1.5).unit("m").describe("Paving slab size (m)"),
    P::num("walk", WALK, 0.5, 20.0).unit("m").describe("How far in from the kerb the walker's line runs (m): the hand's marks are fullest along it at the near end and thin out with distance"),
    P::num("wear", 1.0, 0.0, 1.5).describe("How much of the hand's marks is drawn: wash blots, flaked patches, stains, cracks and pen strokes (1: as scored)"),
    P::num("tone", TONE, 0.5, 4.0).describe("A multiplier on the flagstone block's tones (1: as the block paints its own piece)"),
    P::color("color", COLOR).describe("Slab colour: a tint over the flagstone's tones (the default leaves them as they are)"),
    P::num("photoreal", 0.0, 0.0, 1.0).step(1.0).describe("1: the plain pavement (its own defaults) instead of the Gothic one"),
];

/// The plain pavement's own params (the asset before column 158).
const PLAIN: [P; 4] = [P::num("width", 2.4, 1.0, 8.0), P::num("length", 8.0, 2.0, 40.0), P::num("slab", 0.6, 0.2, 1.2), P::color("color", COLOR)];

/// The tones the pavement is laid in: the slabs' three tones, a dark stain,
/// a pale flaked patch, pale flecks and strokes, the slabs' sides in the
/// joints, the joints' bed and ink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum T {
    Top = 0,
    TopB = 1,
    TopC = 2,
    Stain = 3,
    Pale = 4,
    Fleck = 5,
    Joint = 6,
    Bed = 7,
    Ink = 8,
}

const BINS: usize = 9;
type Bins = [MeshBuilder; BINS];

/// A joint's width, the rim's bevel (how far in the flat top starts and how
/// far the lip drops) and how far a slab's middle stands over its rim (m).
const JOINT: f32 = 0.018;
const BEVEL: f32 = 0.013;
const DROP: f32 = 0.007;
const DOME: f32 = 0.002;
/// How far the kerb block's low kerb reaches in from the pavement's edge (m).
const KERB_DEPTH: f32 = 0.3;
/// How far a slab lies from the walker (m, see [`reach`]) to be drawn with
/// all of the hand's marks, with half of them, with a few.
const NEAR: [f32; 3] = [6.5, 14.0, 26.0];
/// About how many triangles a slab takes at each level, and the most the
/// slabs may take together (Evani.commons' budget is 100,000 with the kerb).
const COST: [f32; 4] = [680.0, 110.0, 17.0, 7.5];
const ROOM: f32 = 88_000.0;
/// How far the marks stand off a slab's top at each level (m): a little
/// further for the far ones, which are seen from further.
const LIFT: [f32; 4] = [0.0006, 0.0007, 0.0008, 0.0009];

fn add2(a: P2, b: P2) -> P2 {
    [a[0] + b[0], a[1] + b[1]]
}

fn rot2(p: P2, a: f32) -> P2 {
    let (s, c) = a.sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}

/// How the pavement is laid out.
#[derive(Debug, Clone, Copy)]
struct Lay {
    /// Its half width and half length (m).
    hw: f32,
    hl: f32,
    /// The slabs' right limit (the kerb's inner face) and the walker's line (x).
    edge: f32,
    walk: f32,
    /// Slabs across and along, and a slab's pitch each way (m).
    nx: u32,
    nz: u32,
    px: f32,
    pz: f32,
    /// How much of the hand's marks is drawn, the seed and how far the full
    /// marks reach (1: [`NEAR`]).
    wear: f32,
    seed: u32,
    far: f32,
}

impl Lay {
    fn new(v: &Values, seed: u32, kerb: bool) -> Lay {
        let (w, l, slab) = (v.f("width").clamp(1.0, 40.0), v.f("length").clamp(2.0, 80.0), v.f("slab").clamp(0.3, 1.5));
        let (hw, hl) = (w * 0.5, l * 0.5);
        let edge = if kerb { hw - KERB_DEPTH } else { hw };
        let nx = ((edge + hw) / slab).round().max(1.0) as u32;
        let nz = (l / slab).round().max(1.0) as u32;
        let mut lay = Lay { hw, hl, edge, walk: hw - v.f("walk").clamp(0.0, w), nx, nz, px: (edge + hw) / nx as f32, pz: l / nz as f32, wear: v.f("wear").clamp(0.0, 1.5), seed, far: v.density().clamp(0.25, 1.0) };
        // The marks reach as far as the budget lets them.
        for _ in 0..24 {
            let mut cost = 0.0f32;
            for j in 0..nz {
                for i in 0..nx {
                    cost += COST[lay.level(i, j)];
                }
            }
            if cost <= ROOM {
                break;
            }
            lay.far *= 0.85;
        }
        lay
    }

    /// The middle of slab `i` (from the kerb) in row `j` (from the near end).
    fn middle(&self, i: u32, j: u32) -> P2 {
        [self.edge - (i as f32 + 0.5) * self.px, self.hl - (j as f32 + 0.5) * self.pz]
    }

    /// How fully slab (`i`, `j`) is drawn: 0 all of the hand's marks, 3 none.
    fn level(&self, i: u32, j: u32) -> usize {
        let c = self.middle(i, j);
        let r = reach(self.hl - c[1], c[0] - self.walk) / self.far.max(0.01);
        NEAR.iter().filter(|n| r >= **n).count()
    }
}

/// How far a slab `ahead` metres along the pavement and `aside` metres off
/// the walker's line is from the walker, for the hand's marks: its distance
/// ahead, or more when it lies far to the side (out of a walker's view).
pub fn reach(ahead: f32, aside: f32) -> f32 {
    ahead.max(aside.abs() * 1.8)
}

/// One slab's own frame: its plane and where its marks may lie.
struct Slab {
    c: P2,
    turn: f32,
    /// The plane's height at the middle and its slopes along x and z.
    h: f32,
    tx: f32,
    tz: f32,
    dome: f32,
    /// The half sizes of its outline and of the box its marks stay in.
    half: P2,
    room: P2,
    level: usize,
    tone: T,
    id: u32,
    seed: u32,
}

impl Slab {
    fn rn(&self, n: u32, a: f32, b: f32) -> f32 {
        sh::range(self.seed, self.id, n, a, b)
    }

    /// The point `p` of the slab's frame, `lift` over its top (a near
    /// slab's top is domed: its middle stands `dome` over its rim).
    fn on(&self, p: P2, lift: f32) -> V3 {
        let q = rot2(p, self.turn);
        let t = (p[0].abs() / (self.half[0] - BEVEL)).max(p[1].abs() / (self.half[1] - BEVEL)).min(1.0);
        [self.c[0] + q[0], self.h + self.tx * q[0] + self.tz * q[1] + self.dome * (1.0 - t) + lift, self.c[1] + q[1]]
    }

    fn normal(&self) -> V3 {
        normalize([-self.tx, 1.0, -self.tz])
    }

    fn keep(&self, p: P2) -> P2 {
        [p[0].clamp(-self.room[0], self.room[0]), p[1].clamp(-self.room[1], self.room[1])]
    }

    fn lift(&self, layer: f32) -> f32 {
        LIFT[self.level] * layer
    }
}

/// A slab's rim in its own frame: each point and the way out of the slab
/// there. Rounded corners (one sometimes chipped), sides that wander a
/// little; fewer points for a slab further off. (A far slab has none: see
/// [`far_stone`].)
fn rim(s: &Slab) -> Vec<(P2, P2)> {
    let (segs, mids) = [(4u32, 5u32), (1, 1)][s.level.min(1)];
    let chipped = if s.rn(20, 0.0, 1.0) < 0.2 { (s.rn(21, 0.0, 4.0) as usize).min(3) } else { 4 };
    let radius: Vec<f32> = (0..4)
        .map(|k| {
            let r = s.rn(22 + k as u32, 0.042, 0.072);
            let r = if k == chipped { s.rn(26, 0.09, 0.15) } else { r };
            r.min(s.half[0] * 0.45).min(s.half[1] * 0.45)
        })
        .collect();
    let signs = [[1.0f32, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
    let corner = |k: usize, t: f32| -> (P2, P2) {
        let r = radius[k];
        let a = (k as f32 + t) * std::f32::consts::FRAC_PI_2;
        let o = [a.cos(), a.sin()];
        let c = [signs[k][0] * (s.half[0] - r), signs[k][1] * (s.half[1] - r)];
        (add2(c, [o[0] * r, o[1] * r]), o)
    };
    let mut out = Vec::new();
    for k in 0..4usize {
        for q in 0..=segs {
            out.push(corner(k, q as f32 / segs as f32));
        }
        // The side to the next corner: a few points that wander inwards.
        let (from, side) = corner(k, 1.0);
        let (to, _) = corner((k + 1) % 4, 0.0);
        for q in 0..mids {
            let t = (q as f32 + 1.0) / (mids as f32 + 1.0);
            // One point in six is a chip knocked out of the edge.
            let key = 30 + (k as u32) * 8 + q;
            let dent = if s.rn(key + 900, 0.0, 1.0) < 0.17 { s.rn(key, 0.01, 0.026) } else { s.rn(key, 0.0, 0.004) };
            out.push(([from[0] + (to[0] - from[0]) * t - side[0] * dent, from[1] + (to[1] - from[1]) * t - side[1] * dent], side));
        }
    }
    out
}

/// A slab near the walker: its domed top, its bevelled rim (a worn arris,
/// paler than the slab) and its sides down into the joint.
fn stone(bins: &mut Bins, s: &Slab) {
    let rim = rim(s);
    let n = rim.len() as u32;
    let up = s.normal();
    let flat: Vec<V3> = rim.iter().map(|(p, o)| s.on([p[0] - o[0] * BEVEL, p[1] - o[1] * BEVEL], 0.0)).collect();
    let lip: Vec<V3> = rim.iter().map(|(p, _)| s.on(*p, -DROP)).collect();
    let out: Vec<V3> = rim.iter().map(|(_, o)| { let q = rot2(*o, s.turn); [q[0], 0.0, q[1]] }).collect();
    // The top: a fan round its middle.
    let top = &mut bins[s.tone as usize];
    let c = top.vertex(s.on([0.0, 0.0], 0.0), up);
    let base = top.mesh.vertices.len() as u32;
    for p in &flat {
        top.vertex(*p, up);
    }
    for i in 0..n {
        top.tri(c, base + i, base + (i + 1) % n);
    }
    // The bevel.
    let edge = &mut bins[T::Pale as usize];
    let base = edge.mesh.vertices.len() as u32;
    for i in 0..n as usize {
        let nb = normalize([out[i][0] * 0.6, 0.8, out[i][2] * 0.6]);
        edge.vertex(flat[i], nb);
        edge.vertex(lip[i], nb);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        edge.quad(base + i * 2, base + j * 2, base + j * 2 + 1, base + i * 2 + 1);
    }
    // The sides into the joint.
    let side = &mut bins[T::Joint as usize];
    let base = side.mesh.vertices.len() as u32;
    for i in 0..n as usize {
        side.vertex(lip[i], out[i]);
        side.vertex([lip[i][0], BED, lip[i][2]], out[i]);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        side.quad(base + i * 2, base + j * 2, base + j * 2 + 1, base + i * 2 + 1);
    }
}

/// How far in from its outline a far slab's flat top ends, how far its
/// sides fall to the joint's middle and how far it laps under the next
/// slab's (m).
const FAR_IN: f32 = 0.004;
const FAR_FALL: f32 = 0.005;
const FAR_LAP: f32 = 0.0005;

/// A slab far from the walker: a flat top the grid's whole `pitch` long, a
/// shallow fall on either side that meets the next slab's in the middle of
/// the joint along the walker's line (the ink draws it), and the joint
/// across the line laid flat in the joints' tone at its far end; from the
/// furthest slabs that one has closed up into the even far band. The far
/// pavement is one closed surface, with no thin dark gap to flicker.
fn far_stone(bins: &mut Bins, s: &Slab, pitch: P2) {
    let tx = s.half[0] - FAR_IN;
    let (ox, oz) = (pitch[0] * 0.5 + FAR_LAP, pitch[1] * 0.5 + FAR_LAP);
    let at = |x: f32, z: f32, y: f32| -> V3 { [s.c[0] + x, s.h + y, s.c[1] + z] };
    let up = [0.0, 1.0, 0.0];
    // Where the top ends at the far side: at the across joint, if it is drawn.
    let far = if s.level == 2 { -oz + JOINT + FAR_IN * 2.0 } else { -oz };
    let top = &mut bins[s.tone as usize];
    let base = top.vertex(at(tx, oz, 0.0), up);
    top.vertex(at(-tx, oz, 0.0), up);
    top.vertex(at(-tx, far, 0.0), up);
    top.vertex(at(tx, far, 0.0), up);
    top.quad(base, base + 1, base + 2, base + 3);
    let joint = &mut bins[T::Joint as usize];
    if s.level == 2 {
        let base = joint.vertex(at(tx, far, 0.0), up);
        joint.vertex(at(-tx, far, 0.0), up);
        joint.vertex(at(-tx, -oz, 0.0), up);
        joint.vertex(at(tx, -oz, 0.0), up);
        joint.quad(base, base + 1, base + 2, base + 3);
    }
    for side in [1.0f32, -1.0] {
        let nb = normalize([side * FAR_FALL, FAR_IN + JOINT * 0.5, 0.0]);
        let base = joint.vertex(at(side * tx, oz, 0.0), nb);
        joint.vertex(at(side * tx, -oz, 0.0), nb);
        joint.vertex(at(side * ox, -oz, -FAR_FALL), nb);
        joint.vertex(at(side * ox, oz, -FAR_FALL), nb);
        joint.quad(base, base + 1, base + 2, base + 3);
    }
}

/// A ragged blot on the slab's top: round `c`, about `r` across, drawn out
/// `long` times along a heading of its own, of `sides` points, kept on the
/// slab.
fn blot(m: &mut MeshBuilder, s: &Slab, c: P2, size: P2, sides: u32, lift: f32, key: u32) {
    let (r, long) = (size[0], size[1]);
    let turn = s.rn(key, 0.0, sh::TAU);
    let k = key as f32 * 1.7 + s.id as f32 * 0.37;
    let up = s.normal();
    let centre = m.vertex(s.on(s.keep(c), lift), up);
    let base = m.mesh.vertices.len() as u32;
    // A blot of many points has a torn edge: every point in or out by a
    // draw of its own, as a flaked or lichened patch has.
    let torn = if sides >= 8 { 0.3 } else { 0.2 };
    for i in 0..sides {
        let th = sh::TAU * i as f32 / sides as f32;
        let (x, z) = (th.cos(), th.sin());
        let rr = r * (0.45 + 0.6 * noise::value2(x * 1.3 + k, z * 1.3 - k, s.seed ^ 0x77) + 0.35 * noise::value2(x * 3.7 - k, z * 3.7 + k, s.seed ^ 0x78) + 0.3 * noise::value2(x * 8.0 + k, z * 8.0 + k, s.seed ^ 0x79) - 0.15) * (1.0 + torn * s.rn(2000 + key * 40 + i, -0.5, 0.5));
        let p = rot2([x * rr * long, z * rr], turn);
        m.vertex(s.on(s.keep(add2(c, p)), lift), up);
    }
    for i in 0..sides {
        m.tri(centre, base + i, base + (i + 1) % sides);
    }
}

/// A pen stroke from `a` to `b` on the slab's top, `w` wide at its middle.
fn stroke(m: &mut MeshBuilder, s: &Slab, a: P2, b: P2, w: f32, lift: f32) {
    let (a, b) = (s.keep(a), s.keep(b));
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]);
    if l < 0.01 {
        return;
    }
    let off = [-d[1] / l * w * 0.5, d[0] / l * w * 0.5];
    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    let up = s.normal();
    let base = m.vertex(s.on(a, lift), up);
    m.vertex(s.on(add2(mid, off), lift), up);
    m.vertex(s.on(b, lift), up);
    m.vertex(s.on([mid[0] - off[0], mid[1] - off[1]], lift), up);
    m.quad(base, base + 1, base + 2, base + 3);
}

/// A crack from the slab's edge inwards: jagged legs that thin to a point,
/// near the walker with a branch.
fn crack(m: &mut MeshBuilder, s: &Slab, lift: f32) {
    let legs = [9u32, 6, 4, 0][s.level];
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
    let reach = s.rn(43, 0.55, 1.25) * s.half[0].min(s.half[1]) * 2.0;
    let leg = reach / legs as f32;
    for q in 0..legs {
        let t = q as f32 / legs as f32;
        let next = add2(p, [th.cos() * leg, th.sin() * leg]);
        let w = 0.01 * (1.0 - t) + 0.0035;
        // Each leg a thin four-sided sliver, wider at its start.
        let d = [next[0] - p[0], next[1] - p[1]];
        let l = d[0].hypot(d[1]).max(1e-5);
        let off = [-d[1] / l * w * 0.5, d[0] / l * w * 0.5];
        let up = s.normal();
        let (a, b) = (s.keep(p), s.keep(next));
        let base = m.vertex(s.on(add2(a, off), lift), up);
        m.vertex(s.on([a[0] - off[0], a[1] - off[1]], lift), up);
        m.vertex(s.on([b[0] - off[0] * 0.7, b[1] - off[1] * 0.7], lift), up);
        m.vertex(s.on(add2(b, [off[0] * 0.7, off[1] * 0.7]), lift), up);
        m.quad(base, base + 1, base + 2, base + 3);
        if s.level == 0 && q == legs / 2 {
            let bt = th + s.rn(44, 0.7, 1.1) * if s.rn(45, 0.0, 1.0) < 0.5 { -1.0 } else { 1.0 };
            stroke(m, s, p, add2(p, [bt.cos() * leg * 2.2, bt.sin() * leg * 2.2]), 0.004, lift);
        }
        p = next;
        th += s.rn(50 + q, -0.75, 0.75);
    }
}

/// The tones from dark to pale: a slab's washes are a step down or up from
/// its own tone.
const LADDER: [T; 5] = [T::Stain, T::TopB, T::Top, T::TopC, T::Pale];

fn step(tone: T, by: i32) -> T {
    let at = LADDER.iter().position(|t| *t == tone).map_or(2, |k| k as i32);
    LADDER[(at + by).clamp(0, 4) as usize]
}

/// The hand's marks on one slab's top, as many as its level and `wear` ask
/// for: broad washes half a tone paler and darker, dark lichened patches
/// (each a torn blot with a scatter of small ones round it), pale flaked
/// patches out by the rim, a stain on some, a crack on a few, and short brush
/// strokes that follow the slab's grain as it turns.
fn marks(bins: &mut Bins, s: &Slab, wear: f32) {
    if wear <= 0.0 {
        return;
    }
    let l = s.level;
    let count = |n: f32| (n * wear).round() as u32;
    // `n` marks: a whole number of them, and one more as often as its rest.
    let some = |n: f32, key: u32| -> u32 {
        let n = n * wear;
        n.floor() as u32 + u32::from(s.rn(key, 0.0, 1.0) < n.fract())
    };
    let spot = |key: u32, margin: f32| -> P2 { [s.rn(key, -1.0, 1.0) * (s.room[0] - margin).max(0.0), s.rn(key + 1, -1.0, 1.0) * (s.room[1] - margin).max(0.0)] };
    let scale = s.half[0].min(s.half[1]) / 0.38;
    // The wash is never even: broad blots a tone paler and a tone darker.
    let sides = [18u32, 8, 5, 4][l];
    for q in 0..some([3.0, 1.5, 0.9, 0.2][l], 60) {
        let key = 100 + q * 8;
        blot(&mut bins[step(s.tone, 1) as usize], s, spot(key, 0.03), [s.rn(key + 3, 0.1, 0.2) * scale, s.rn(key + 4, 1.0, 2.0)], sides, s.lift(1.0), key + 5);
    }
    for q in 0..some(if s.tone == T::TopB { 0.0 } else { [3.0, 1.0, 0.0, 0.0][l] }, 61) {
        let key = 140 + q * 8;
        blot(&mut bins[step(s.tone, -1) as usize], s, spot(key, 0.03), [s.rn(key + 3, 0.08, 0.16) * scale, s.rn(key + 4, 1.0, 2.0)], sides, s.lift(1.15), key + 5);
    }
    // A stain on one slab in seven.
    if l <= 2 && s.rn(62, 0.0, 1.0) < 0.14 * wear {
        blot(&mut bins[T::Stain as usize], s, spot(63, 0.1), [s.rn(65, 0.1, 0.2) * scale, s.rn(66, 1.0, 1.6)], [22u32, 10, 5, 0][l], s.lift(1.2), 67);
    }
    // Dark lichened patches: a torn blot with a second lobe, small ones
    // round it.
    let dark = &mut bins[T::Stain as usize];
    let (main, lobe, mites, mite) = [(16u32, 12u32, 5u32, 6u32), (8, 0, 1, 5), (5, 0, 0, 0), (4, 0, 0, 0)][l];
    for q in 0..some([5.0, 2.0, 0.8, 0.15][l], 68) {
        let key = 200 + q * 24;
        let c = spot(key, 0.02);
        let r = s.rn(key + 2, 0.028, 0.07) * scale * if l >= 2 { 1.3 } else { 1.0 };
        blot(dark, s, c, [r, s.rn(key + 3, 1.0, 1.9)], main, s.lift(1.3), key + 4);
        if lobe > 0 {
            let th = s.rn(key + 21, 0.0, sh::TAU);
            blot(dark, s, add2(c, [th.cos() * r * 0.8, th.sin() * r * 0.8]), [r * s.rn(key + 22, 0.5, 0.8), s.rn(key + 23, 1.0, 1.7)], lobe, s.lift(1.3), 560 + q);
        }
        for k in 0..mites {
            let th = s.rn(key + 6 + k * 3, 0.0, sh::TAU);
            let d = r * s.rn(key + 7 + k * 3, 1.0, 2.3);
            blot(dark, s, add2(c, [th.cos() * d, th.sin() * d]), [s.rn(key + 8 + k * 3, 0.007, 0.02) * scale, 1.3], mite, s.lift(1.3), 600 + q * 8 + k);
        }
    }
    // Pale flaked patches out by the rim.
    for q in 0..some([3.0, 1.0, 0.0, 0.0][l], 69) {
        let key = 400 + q * 8;
        let c = spot(key, 0.0);
        let out = s.rn(key + 6, 0.7, 1.0);
        let c = if s.rn(key + 2, 0.0, 1.0) < 0.5 { [c[0].signum() * s.room[0] * out, c[1]] } else { [c[0], c[1].signum() * s.room[1] * out] };
        blot(&mut bins[T::Pale as usize], s, c, [s.rn(key + 3, 0.02, 0.055) * scale, s.rn(key + 4, 1.0, 2.2)], [10u32, 5, 0, 0][l], s.lift(1.45), key + 5);
    }
    // A crack on one slab in eleven.
    if s.rn(72, 0.0, 1.0) < 0.09 * wear.min(1.0) {
        crack(&mut bins[T::Ink as usize], s, s.lift(2.0));
    }
    // Short brush strokes, dark and pale, along the slab's grain as it turns,
    // and a few pale flecks.
    let grain = s.rn(70, 0.0, sh::TAU);
    for q in 0..count([10.0, 0.0, 0.0, 0.0][l]) {
        let key = 700 + q * 6;
        let a = spot(key, 0.02);
        let th = grain + 0.9 * (a[0] * 9.0 + grain).sin() + 0.7 * (a[1] * 8.0 - grain).cos();
        let len = s.rn(key + 2, 0.03, 0.06) * scale;
        let tone = if s.rn(key + 3, 0.0, 1.0) < 0.55 { T::Stain } else { T::Pale };
        stroke(&mut bins[tone as usize], s, a, add2(a, [th.cos() * len, th.sin() * len]), s.rn(key + 4, 0.005, 0.009), s.lift(1.7));
    }
    for q in 0..count([4.0, 0.0, 0.0, 0.0][l]) {
        let key = 1100 + q * 4;
        let a = spot(key, 0.01);
        let th = s.rn(key + 2, 0.0, sh::TAU);
        let r = s.rn(key + 3, 0.004, 0.008);
        stroke(&mut bins[T::Fleck as usize], s, a, add2(a, [th.cos() * r * 2.0, th.sin() * r * 2.0]), r, s.lift(2.0));
    }
}

/// The joints' bed under the slabs and its sides down to the ground.
fn bed(bins: &mut Bins, lay: &Lay) {
    let (x0, x1, z0, z1) = (-lay.hw, lay.edge, -lay.hl, lay.hl);
    let m = &mut bins[T::Bed as usize];
    let base = m.mesh.vertices.len() as u32;
    for p in [[x0, z0], [x0, z1], [x1, z1], [x1, z0]] {
        m.vertex([p[0], BED, p[1]], [0.0, 1.0, 0.0]);
    }
    m.quad(base, base + 1, base + 2, base + 3);
    let m = &mut bins[T::Joint as usize];
    let corners = [[x0, z0], [x0, z1], [x1, z1], [x1, z0]];
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let out = normalize([b[1] - a[1], 0.0, a[0] - b[0]]);
        let base = m.mesh.vertices.len() as u32;
        m.vertex([a[0], BED, a[1]], out);
        m.vertex([b[0], BED, b[1]], out);
        m.vertex([b[0], 0.0, b[1]], out);
        m.vertex([a[0], 0.0, a[1]], out);
        m.quad(base, base + 1, base + 2, base + 3);
    }
}

/// Every slab of the pavement, in its tones' bins.
fn slabs(lay: &Lay) -> Bins {
    let mut bins: Bins = Default::default();
    bed(&mut bins, lay);
    for j in 0..lay.nz {
        for i in 0..lay.nx {
            let id = j * 4099 + i;
            let rn = |n: u32, a: f32, b: f32| sh::range(lay.seed, id, n, a, b);
            let level = lay.level(i, j);
            let near = level <= 1;
            let lie = |n: u32, a: f32, b: f32| if near { rn(n, a, b) } else { 0.0 };
            let half = [lay.px * 0.5 - JOINT * 0.5 - lie(1, 0.0, 0.003), lay.pz * 0.5 - JOINT * 0.5 - lie(2, 0.0, 0.003)];
            let pick = rn(3, 0.0, 1.0);
            let tone = if pick < 0.64 { T::Top } else if pick < 0.84 { T::TopB } else { T::TopC };
            let s = Slab {
                c: lay.middle(i, j),
                turn: lie(4, -0.006, 0.006),
                h: if near { TOP - DOME - rn(5, 0.0, 0.005) } else { TOP - DOME - 0.0025 },
                tx: lie(6, -0.004, 0.004),
                tz: lie(7, -0.004, 0.004),
                dome: if near { DOME } else { 0.0 },
                half,
                room: [half[0] - BEVEL - 0.004, half[1] - BEVEL - 0.004],
                level,
                tone,
                id,
                seed: lay.seed,
            };
            if near {
                stone(&mut bins, &s);
            } else {
                far_stone(&mut bins, &s, [lay.px, lay.pz]);
            }
            marks(&mut bins, &s, lay.wear);
        }
    }
    bins
}

fn done(m: MeshBuilder) -> Mesh {
    let mut m = m.finish();
    sh::fix_winding(&mut m);
    m
}

/// The flagstone block's folded paint in each of the pavement's tones
/// (`tone` times the block's own, tinted `tint`), its drawn joints off as on
/// the block's own piece; `None` in a build without the block.
#[cfg(feature = "material-flagstone-paving")]
fn paints(tone: f32, tint: V3, seed: u32) -> Option<[Surface; BINS]> {
    use crate::flagstone::{self as fs, Tone as F};
    // The block's folded paint: what `linked::surface` gives a composition.
    let folded = fs::surface(fs::SEED);
    let look = fs::Look::DEFAULT;
    let mk = |f: F, gain: f32, k: u32| -> Surface {
        let c: V3 = std::array::from_fn(|i| (evani_procedural::surface::srgb_to_linear(fs::PALETTE[f as usize][i]) * gain * tint[i] * SLATE[i]).clamp(0.0, 1.0));
        // The slabs' tops carry the brush's dashes; the joints do not.
        let dashed = k <= T::Pale as u32;
        let d: V3 = std::array::from_fn(|i| if dashed { (c[i] * DASH).clamp(0.0, 1.0) } else { c[i] });
        let mut s = folded.extras(if dashed { 1 << 4 } else { 0 }).set_colour(0, c).set_colour(1, c).set_colour(2, d).number(0, 1.0).number(1, 1.0).number(2, 0.0).number(3, look.mottle).number(4, look.rough).number(5, 0.0).number(6, 0.0).number(7, if dashed { DASHES } else { 0.0 }).seed(seed ^ (k + 1).wrapping_mul(0x9e37)).scale(GRAIN);
        s.roughness = look.rough;
        s
    };
    Some([
        mk(F::Top, tone, 0),
        mk(F::TopB, tone * 1.06, 1),
        mk(F::TopC, tone * 0.925, 2),
        mk(F::TopB, tone * 0.72, 3),
        mk(F::TopC, tone * 1.14, 4),
        mk(F::Scratch, tone * 0.45, 5),
        mk(F::Side, tone * 0.9, 6),
        mk(F::SideB, tone * 0.8, 7),
        mk(F::Ink, 1.0, 8),
    ])
}

#[cfg(not(feature = "material-flagstone-paving"))]
fn paints(_tone: f32, _tint: V3, _seed: u32) -> Option<[Surface; BINS]> {
    None
}

/// Whether the kerb block is in this build.
const KERB: bool = cfg!(feature = "roads-road-kerbs");

/// The kerb block's low kerb as the block lays it (`kerb_gothic`'s bend):
/// the row of big blocks along the front of its paved bend lies between
/// these z, from the block's far post to its turn, ten blocks at the
/// block's default bays, each this high at most.
#[cfg(feature = "roads-road-kerbs")]
const RUN_Z: P2 = [-1.25, -0.95];
#[cfg(feature = "roads-road-kerbs")]
pub const RUN_BLOCKS: usize = 10;
#[cfg(feature = "roads-road-kerbs")]
const RUN_TOP: f32 = 0.26;

/// The kerb block's low kerb run, cut from the block's own output (its
/// folded version, at its default values): for each of the block's parts
/// that has a share in it, that part and its share of each of the run's
/// blocks, from the block's far post to its turn. Nothing is redrawn: these
/// are the block's triangles.
#[cfg(feature = "roads-road-kerbs")]
pub fn kerb_run(seed: u32, density: f32) -> Vec<(Part, Vec<Mesh>)> {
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

/// The kerb edge: the kerb block's low kerb run laid block after block
/// along the pavement's +x edge from its far end to its near end, the
/// blocks' marked faces to the pavement, each part in the block's own
/// paint. A length that is no whole number of blocks is taken up evenly
/// along the run (under one part in a hundred at the default length: none).
#[cfg(feature = "roads-road-kerbs")]
pub fn kerb_edge(half_width: f32, length: f32, seed: u32, density: f32) -> Vec<Part> {
    use crate::kerb_gothic as kerb;
    let step = (kerb::PW + kerb::BAYS * kerb::BAY) / RUN_BLOCKS as f32;
    let count = (length / step).round().max(1.0) as usize;
    let fit = length / (count as f32 * step);
    let edge = half_width - KERB_DEPTH;
    kerb_run(seed, density)
        .into_iter()
        .map(|(part, blocks)| {
            let mut m = Mesh::default();
            for at in 0..count {
                let Some(b) = blocks.get(at % RUN_BLOCKS) else { continue };
                let base = m.vertices.len() as u32;
                // The block's frame (along the run, up, in from its marked
                // face) turned a quarter: along -> z, in -> x.
                m.vertices.extend(b.vertices.iter().map(|v| [edge + v[2], v[1], -length * 0.5 + (at as f32 * step + v[0]) * fit, v[5], v[4], v[3]]));
                m.indices.extend(b.indices.iter().map(|i| i + base));
            }
            Part { mesh: m, ..part }
        })
        .collect()
}

#[cfg(not(feature = "roads-road-kerbs"))]
fn kerb_edge(_half_width: f32, _length: f32, _seed: u32, _density: f32) -> Vec<Part> {
    Vec::new()
}

/// The plain pavement the asset was before column 158: rows of square slabs
/// over a bed, a plain kerb strip along one side.
fn plain(v: &Values, seed: u32) -> Output {
    let (w, l, k) = (v.f("width"), v.f("length"), v.f("slab"));
    let bed = sh::block([l, 0.08, w], [0.0, 0.04, 0.0]);
    let (rows, cols) = ((l / (k + 0.008)).floor().max(1.0) as u32, (w / (k + 0.008)).floor().max(1.0) as u32);
    let mut slabs = Mesh::default();
    for i in 0..rows {
        for j in 0..cols {
            let at = [((i as f32 + 0.5) / rows as f32 - 0.5) * l, 0.08 + sh::range(seed, i * 977 + j, 2, 0.0, 0.01), ((j as f32 + 0.5) / cols as f32 - 0.5) * w];
            evani_procedural::geo::merge(&mut slabs, &sh::block([k, 0.04, k], at));
        }
    }
    let kerb = sh::block([l, 0.13, 0.15], [0.0, 0.065, w * 0.5 + 0.075]);
    Output::Parts(vec![Part::new(bed, [0.2, 0.2, 0.19]), Part::new(slabs, v.color("color")), Part::new(kerb, [0.5, 0.49, 0.46])])
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain(&Values::defaults(&PLAIN), seed);
    }
    let lay = Lay::new(v, seed, KERB);
    let colour = v.color("color");
    let tint: V3 = std::array::from_fn(|i| (colour[i] / COLOR[i]).clamp(0.0, 4.0));
    let paints = paints(v.f("tone").clamp(0.1, 4.0), tint, seed);
    // Bare, the slabs draw flat in the slab colour, the joints dark.
    let flat = |k: usize| -> V3 {
        let shade = [0.5, 0.44, 0.56, 0.3, 0.75, 0.9, 0.12, 0.06, 0.04][k];
        [colour[0] * shade, colour[1] * shade, colour[2] * shade]
    };
    let mut parts: Vec<Part> = slabs(&lay)
        .into_iter()
        .enumerate()
        .map(|(k, m)| match &paints {
            Some(p) => Part::surfaced(done(m), p[k]),
            None => Part::new(done(m), flat(k)).material("stone"),
        })
        .collect();
    parts.extend(kerb_edge(lay.hw, lay.hl * 2.0, seed, v.density().clamp(0.25, 1.0)));
    parts.retain(|p| !p.mesh.indices.is_empty());
    Output::Parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made(set: &[(&str, f32)], seed: u32, density: f32) -> Vec<Part> {
        let reg = crate::registry();
        let Some(a) = reg.get("roads-pavements") else { panic!("the asset is not in this build") };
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

    /// The pavement stays inside Evani.commons' budget (100,000 triangles
    /// at High) with room to spare, Low draws no more, it lies on the
    /// ground over its middle and every part is sound.
    #[test]
    fn the_pavement_stays_in_budget_and_on_the_ground() {
        let high = made(&[], 1, 1.0);
        let low = made(&[], 1, evani_procedural::detail::Density::for_tier("low"));
        let (th, tl) = (count(&high), count(&low));
        println!("roads-pavements: {th} triangles at High, {tl} at Low; the marks reach {} of their full way", Lay::new(&Values::defaults(&PARAMS), 1, KERB).far);
        for (i, p) in high.iter().enumerate() {
            println!("  part {i}: {} triangles, colour {:?}, painted {}", p.mesh.indices.len() / 3, p.color, p.surface.is_some());
        }
        assert!(th > 30_000 && th < 97_000, "{th} triangles at High");
        assert!(tl <= th, "Low {tl} over High {th}");
        for p in &high {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()), "bad index");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())), "a vertex is not finite");
        }
        let (lo, hi) = bounds(&high);
        assert!(lo[1] >= 0.0 && hi[1] < 0.3, "y {} .. {}", lo[1], hi[1]);
        assert!((lo[0] + WIDTH * 0.5).abs() < 0.02 && (hi[0] - WIDTH * 0.5).abs() < 0.02, "x {} .. {}", lo[0], hi[0]);
        assert!((lo[2] + LENGTH * 0.5).abs() < 0.02 && (hi[2] - LENGTH * 0.5).abs() < 0.02, "z {} .. {}", lo[2], hi[2]);
    }

    /// The slabs are square flags on one straight grid, their tops within
    /// a centimetre of the pavement's height, and the hand's marks thin out
    /// away from the walker: a near slab carries many times a far one's
    /// triangles.
    #[test]
    fn the_slabs_lie_on_a_grid_and_the_marks_thin_out_with_distance() {
        let v = Values::defaults(&PARAMS);
        let lay = Lay::new(&v, 1, KERB);
        assert!((lay.px - SLAB).abs() < 0.03 && (lay.pz - SLAB).abs() < 0.03, "pitch {} x {}", lay.px, lay.pz);
        let walker = ((lay.edge - lay.walk) / lay.px) as u32;
        assert_eq!(lay.level(walker, 1), 0, "the slab at the walker's feet");
        assert_eq!(lay.level(walker, lay.nz - 1), 3, "the far end");
        assert_eq!(lay.level(lay.nx - 1, 1), 3, "far to the side");
        let bins = slabs(&lay);
        let top = bins.iter().flat_map(|b| b.mesh.vertices.iter()).map(|p| p[1]).fold(f32::MIN, f32::max);
        assert!(top > TOP - 0.01 && top < TOP + 0.02, "top {top}");
        assert!(reach(3.0, 0.0) < reach(3.0, 6.0));
    }

    /// The seed moves the slabs' marks and tilt, never the grid; wear 0
    /// leaves bare slabs; the plain pavement is its `photoreal` 1.
    #[test]
    fn seed_wear_and_photoreal_shape_the_pavement() {
        let (a, b) = (made(&[], 1, 1.0), made(&[], 2, 1.0));
        assert_ne!(a[0].mesh.vertices, b[0].mesh.vertices);
        assert!((bounds(&a).0[0] - bounds(&b).0[0]).abs() < 0.005);
        let bare = made(&[("wear", 0.0)], 1, 1.0);
        assert!(count(&bare) < count(&a) * 3 / 4, "wear 0: {} of {}", count(&bare), count(&a));
        let plain = made(&[("photoreal", 1.0)], 1, 1.0);
        assert_eq!(plain.len(), 3);
        assert!(plain.iter().all(|p| p.surface.is_none()));
    }

    /// With the flagstone block in the build the slabs wear its folded
    /// paint in its own tones, the recipe's drawn joints off; without it
    /// they are bare.
    #[test]
    fn the_slabs_wear_the_flagstone_block() {
        let parts = made(&[], 1, 1.0);
        let slabs = &parts[..BINS.min(parts.len())];
        if cfg!(feature = "material-flagstone-paving") {
            assert!(slabs.iter().all(|p| p.surface.is_some()), "a slab part is bare");
        } else {
            assert!(slabs.iter().all(|p| p.surface.is_none()), "painted without its block");
        }
    }

    /// The paint is the flagstone block's own recipe and variant.
    #[cfg(feature = "material-flagstone-paving")]
    #[test]
    fn the_paint_is_the_flagstone_blocks() {
        let folded = crate::flagstone::surface(crate::flagstone::SEED);
        let Some(p) = paints(1.0, [1.0; 3], 1) else { panic!("the block is in this build") };
        for s in p {
            assert_eq!(s.block[0], folded.block[0], "the masonry recipe");
            assert_eq!(s.block[1], folded.block[1], "its flagstone variant");
        }
        assert_eq!(crate::linked::surface("material:stonework.flagstone", evani_procedural::style::REALISM), Some(folded));
    }

    /// The kerb edge is the kerb block's own low kerb: ten blocks cut from
    /// the block's output, every triangle the block's, laid end to end
    /// along the pavement's edge at their own size, in the block's paints.
    #[cfg(feature = "roads-road-kerbs")]
    #[test]
    fn the_kerb_edge_is_the_kerb_blocks_low_kerb() {
        use crate::kerb_gothic as kerb;
        let run = kerb_run(1, 1.0);
        assert!(run.len() >= 4, "{} parts of the block share in its low kerb", run.len());
        let step = (kerb::PW + kerb::BAYS * kerb::BAY) / RUN_BLOCKS as f32;
        let mut per_block = [0usize; RUN_BLOCKS];
        for (_, blocks) in &run {
            assert_eq!(blocks.len(), RUN_BLOCKS);
            for (k, b) in blocks.iter().enumerate() {
                per_block[k] += b.indices.len() / 3;
                for v in &b.vertices {
                    assert!(v[0] > -0.01 && v[0] < step + 0.01, "along {}", v[0]);
                    assert!(v[1] >= 0.0 && v[1] < 0.22, "up {}", v[1]);
                    assert!(v[2] > -0.01 && v[2] < KERB_DEPTH + 0.01, "in {}", v[2]);
                }
            }
        }
        assert!(per_block.iter().all(|n| *n > 30), "{per_block:?}");
        // The whole block has that many more triangles: the cut is a small share of it.
        let Output::Parts(set) = kerb::generate(&Values::defaults(&kerb::PARAMS), 1) else { panic!("parts expected") };
        let cut: usize = per_block.iter().sum();
        assert!(cut * 5 < count(&set), "{cut} of {}", count(&set));
        // Laid along the default pavement: seventy blocks at their own size.
        let edge = kerb_edge(WIDTH * 0.5, LENGTH, 1, 1.0);
        assert_eq!(count(&edge), cut * 7);
        let (lo, hi) = bounds(&edge);
        assert!((hi[0] - WIDTH * 0.5).abs() < 0.01 && (lo[0] - (WIDTH * 0.5 - KERB_DEPTH)).abs() < 0.01, "x {} .. {}", lo[0], hi[0]);
        assert!((lo[2] + LENGTH * 0.5).abs() < 0.02 && (hi[2] - LENGTH * 0.5).abs() < 0.02, "z {} .. {}", lo[2], hi[2]);
        assert_eq!(edge.iter().filter(|p| p.surface.is_some()).count(), run.iter().filter(|(p, _)| p.surface.is_some()).count());
    }

    /// Composed with its blocks compiled in, the pavement links both and
    /// leaves nothing out.
    #[cfg(all(feature = "compose", feature = "material-flagstone-paving", feature = "roads-road-kerbs"))]
    #[test]
    fn the_pavement_links_its_two_blocks() {
        use evani_procedural::compose::Options;
        let style = evani_procedural::style::REALISM;
        let r = crate::registry();
        let mut reg = evani_core::params::ParamRegistry::default();
        assert!(r.register_params(&mut reg).is_ok());
        let Some(g) = r.generate(&reg, "roads-pavements", style) else { panic!("compiled in") };
        let a = crate::linked::assemble(&r, &reg, "roads-pavements", g.output, style, &Options { max_instances: 0, ..Options::default() });
        assert!(a.missing.is_empty(), "{:?}", a.missing);
        assert_eq!(a.surfaces, vec!["material:stonework.flagstone"]);
        assert_eq!(a.parts, vec!["roads-road-kerbs"]);
    }
}
