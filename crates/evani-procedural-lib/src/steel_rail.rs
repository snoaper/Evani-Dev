// evani-block material: material-steel-rail 60
// evani-block seed: steel_rail::SEED
// evani-block heap: steel_rail::piece(seed, 1.0)
//! Steel rail (Evani.commons column 156, Gothic Hand-Drawn, 2026-12-01): the
//! catalogue's `car.rail` ("Steel rail", vehicles, metal trim) shown the way
//! its reference shows it: one length of rail, about a metre long, lying on
//! the floor, forged in the Gothic manner. A material item, so a studio
//! shot, the Material library or a game shows the steel on a real piece at
//! its real scale.
//!
//! The piece is real geometry down to a third of a millimetre:
//!
//! - **The section** is a rail's (a head, a web, a foot), drawn once and
//!   run along the length: a foot with an upright face and a sloping ledge,
//!   a thin web whose near side is a flat panel sunk between two coves,
//!   each under a low lip, and whose far side is one deep round hollow cut
//!   past the middle, and a broad head with an upright side, a wide
//!   chamfered shoulder and a gently rounded running top. Every arris is a
//!   narrow facet of its own in a pale, rubbed-bright steel, here and there
//!   missing (a nick), so each edge reads as a pale drawn line; both ends
//!   are chamfered to a pale lip round the section.
//! - **The running top** is laid in plates of three tones, each a little
//!   longer or shorter than the next, with a scribed line (a real V groove)
//!   across the top at each joint.
//! - **The panel carries a blind arcade** in low relief: five bays of
//!   pointed arches, each a flat-topped rib up two sides that spring
//!   steeply beside a spear, turn over a haunch and meet in a point under
//!   the head; inside each arch a thinner rib follows three foils (two side
//!   lobes and a pointed top lobe) that meet in two cusps, each ending in a
//!   spur, and a small dagger hangs under the point. Between the bays, and
//!   at both ends, stands a spear: a shaft on a foot, a collar, two leaves
//!   curling out and down from it, and a long leaf-shaped head (a
//!   fleur-de-lis).
//! - **Pen work** is geometry too: thousands of thin lens-shaped strokes a
//!   third of a millimetre proud of the steel, pale scratches along the
//!   running top and the faces, dark hatching slanting down the panel under
//!   the head and upright on the ends.
//!
//! The paint is the catalogue's metal recipe (the brushed steel row,
//! [`presets::METAL_STEEL_BRUSHED`], its streak run along each face as a pen
//! hatches it) in ten tones of one cold blue-grey ([`PALETTE`]), so a game
//! that lists the `metal` recipe draws it the same; [`surface`] is the
//! steel for any other mesh.
//!
//! [`piece`] is the whole length at the origin, standing on y = 0, running
//! along x, its arcade facing +z.

use std::f32::consts::PI;

use evani_procedural::Part;
use evani_procedural::noise::hash;
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The piece's length, height and half width (m).
pub const LENGTH: f32 = 0.96;
pub const HEIGHT: f32 = 0.165;
pub const HALF: f32 = 0.058;
/// The seed the piece is scored at (column 156).
pub const SEED: u32 = 156;
/// How many bays the arcade has.
pub const BAYS: usize = 5;

/// How far each end is chamfered back (m).
const LIP: f32 = 0.004;
/// The panel's plane (m from the middle) and its lower and upper edges.
pub const PANEL: f32 = 0.030;
pub const PANEL_LOW: f32 = 0.046;
pub const PANEL_HIGH: f32 = 0.114;
/// The foot's upright face ends here; its ledge slopes in to this point
/// (z, y), where a low lip stands under the lower cove.
const FOOT_HIGH: f32 = 0.026;
const LEDGE: P2 = [0.044, 0.034];
const LEDGE_LIP: f32 = 0.004;
/// The upper cove ends at this point (z, y), under a low lip; the head's
/// upright side runs between these two heights; the shoulder ends at this
/// height, this far in.
const COVE: P2 = [0.047, 0.1225];
const COVE_LIP: f32 = 0.004;
const HEAD_LOW: f32 = 0.131;
const HEAD_HIGH: f32 = 0.141;
const SHOULDER_HIGH: f32 = 0.1615;
const SHOULDER_IN: f32 = 0.028;
/// The far side's hollow: where it opens (m from the middle), its middle's
/// height, how deep it is cut and its half height.
const HOLLOW_FROM: f32 = 0.050;
const HOLLOW_AT: f32 = 0.079;
const HOLLOW_DEEP: f32 = 0.059;
const HOLLOW_HALF: f32 = 0.045;
/// An arris facet's width (m).
const ARRIS: f32 = 0.0016;
/// How far a pen stroke stands off the steel (m).
const PROUD: f32 = 0.000_3;
/// How wide the ends' pale lip is (m).
const RIM: f32 = 0.0035;

/// How many paints the piece uses.
pub const TONES: usize = 10;

/// Which paint a face takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// The running top's plates, three tones.
    Top = 0,
    TopB = 1,
    TopC = 2,
    /// The upright faces and the undersides.
    Side = 3,
    /// The panel behind the arcade and the far hollow.
    Panel = 4,
    /// The arcade's ribs, spears and lips.
    Rib = 5,
    /// The arrises and the ends' lips, rubbed bright.
    Edge = 6,
    /// Ink: the scribed lines and the dark pen strokes.
    Ink = 7,
    /// The pale pen strokes (scratches).
    Scratch = 8,
    /// The two cut ends.
    End = 9,
}

/// The tones in their bins' order.
const ALL: [Tone; TONES] = [Tone::Top, Tone::TopB, Tone::TopC, Tone::Side, Tone::Panel, Tone::Rib, Tone::Edge, Tone::Ink, Tone::Scratch, Tone::End];

/// The tones' colours (sRGB bytes): one cold blue-grey from ink to a pale
/// rubbed edge. The panel's paint is paler than the upright faces': it is
/// sunk under the head and lies in its shade.
pub const PALETTE: [[u8; 3]; TONES] = [
    [98, 100, 107],
    [86, 88, 95],
    [110, 112, 119],
    [63, 65, 72],
    [114, 115, 120],
    [148, 151, 160],
    [186, 189, 198],
    [15, 16, 21],
    [150, 153, 162],
    [90, 92, 99],
];

/// How the steel is painted: every value a game or a studio may tune.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// A multiplier on every tone (1: [`PALETTE`] as it is).
    pub gain: f32,
    /// The steel's roughness and how metallic it draws (0..1).
    pub rough: f32,
    pub metal: f32,
    /// How strongly the brushed streak shows (0..1).
    pub grain: f32,
    /// How fine the streak is (0: one a metre across the streak, 1: 200).
    pub fine: f32,
    /// How far convex edges rub bright (the recipe's edge polish, 0..1).
    pub polish: f32,
    /// How much pen work is drawn (1: all of it, 0: none).
    pub pen: f32,
}

impl Look {
    /// The look the piece is scored at.
    pub const DEFAULT: Look = Look { gain: 1.0, rough: 0.62, metal: 0.25, grain: 0.75, fine: 0.3, polish: 0.5, pen: 0.6 };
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

fn unit2(v: P2) -> P2 {
    let l = v[0].hypot(v[1]);
    if l > 1e-12 { [v[0] / l, v[1] / l] } else { [1.0, 0.0] }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Seeded numbers in [0, 1), one after another.
struct Rng(u32);

impl Rng {
    fn unit(&mut self) -> f32 {
        self.0 = hash(self.0.wrapping_add(0x9e37_79b9));
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

/// One paint's triangles, each corner with its uv (metres).
#[derive(Default)]
struct Bin {
    mesh: Mesh,
    uvs: Vec<P2>,
}

impl Bin {
    /// A triangle with these corner normals, wound to agree with them, its
    /// uv laid so the paint's streak runs along `grain`.
    fn tri(&mut self, p: [V3; 3], n: [V3; 3], grain: V3) {
        let f = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        if dot(f, f) < 1e-22 {
            return;
        }
        let mean = norm(add(add(n[0], n[1]), n[2]));
        let order = if dot(f, mean) < 0.0 { [0, 2, 1] } else { [0, 1, 2] };
        let along = sub(grain, mul(mean, dot(grain, mean)));
        let u = if dot(along, along) > 1e-8 { norm(along) } else { norm(cross(mean, [0.3, 0.9, 0.31])) };
        let v = cross(mean, u);
        for i in order {
            self.mesh.indices.push(self.mesh.vertices.len() as u32);
            self.mesh.vertices.push([p[i][0], p[i][1], p[i][2], n[i][0], n[i][1], n[i][2]]);
            self.uvs.push([dot(p[i], u), dot(p[i], v)]);
        }
    }

    /// A flat triangle facing `out`'s side.
    fn flat3(&mut self, p: [V3; 3], out: V3, grain: V3) {
        let f = norm(cross(sub(p[1], p[0]), sub(p[2], p[0])));
        let n = if dot(f, out) < 0.0 { mul(f, -1.0) } else { f };
        self.tri(p, [n, n, n], grain);
    }

    /// A flat quad (corners in order round it) facing `out`'s side.
    fn flat(&mut self, p: [V3; 4], out: V3, grain: V3) {
        self.flat3([p[0], p[1], p[2]], out, grain);
        self.flat3([p[0], p[2], p[3]], out, grain);
    }

    /// A quad with a normal at each corner.
    fn smooth(&mut self, p: [V3; 4], n: [V3; 4], grain: V3) {
        self.tri([p[0], p[1], p[2]], [n[0], n[1], n[2]], grain);
        self.tri([p[0], p[2], p[3]], [n[0], n[2], n[3]], grain);
    }
}

type Bins = [Bin; TONES];

const X: V3 = [1.0, 0.0, 0.0];
const Y: V3 = [0.0, 1.0, 0.0];
const Z: V3 = [0.0, 0.0, 1.0];

/// One face of the section: from `a` to `b` (z across, y up), the outward
/// normals at its two ends (the same on a flat face), its paint and whether
/// it is part of the running top (plates and scribed lines).
#[derive(Debug, Clone, Copy)]
struct Face {
    a: P2,
    b: P2,
    na: P2,
    nb: P2,
    tone: Tone,
    top: bool,
}

/// A corner of the section: the point (z, y), the paint of the face that
/// leaves it, whether the corner is an arris (a pale facet of its own) and
/// how far that face is coved (0: flat; else an arc hollowed by this share
/// of its length).
type Corner = (P2, Tone, bool, f32);

/// One side of the section from the floor to the crown.
struct Chain {
    faces: Vec<Face>,
    /// +1 for the near side (+z), -1 for the far side.
    side: f32,
}

impl Chain {
    fn new(corners: &[Corner], side: f32) -> Self {
        let mut pts: Vec<(P2, Tone, f32)> = Vec::new();
        for (i, &(p, tone, arris, cove)) in corners.iter().enumerate() {
            if arris && i > 0 && i + 1 < corners.len() {
                let (before, after) = (corners[i - 1].0, corners[i + 1].0);
                let (back, on) = (unit2([before[0] - p[0], before[1] - p[1]]), unit2([after[0] - p[0], after[1] - p[1]]));
                pts.push(([p[0] + back[0] * ARRIS, p[1] + back[1] * ARRIS], Tone::Edge, 0.0));
                pts.push(([p[0] + on[0] * ARRIS, p[1] + on[1] * ARRIS], tone, cove));
            } else {
                pts.push((p, tone, cove));
            }
        }
        let mut chain = Self { faces: Vec::new(), side };
        for w in pts.windows(2) {
            let ((a, tone, cove), b) = (w[0], w[1].0);
            if cove == 0.0 {
                chain.push(a, b, tone, false);
            } else {
                // A cove: an arc hollowed into the corner, smooth.
                let curve = arc(a, b, cove * side, 7);
                let n = curve.len();
                let normal = |i: usize| {
                    let (p, q) = (curve[i.saturating_sub(1)], curve[(i + 1).min(n - 1)]);
                    let d = unit2([q[0] - p[0], q[1] - p[1]]);
                    [d[1] * side, -d[0] * side]
                };
                for i in 0..n - 1 {
                    chain.faces.push(Face { a: curve[i], b: curve[i + 1], na: normal(i), nb: normal(i + 1), tone, top: false });
                }
            }
        }
        chain
    }

    /// A flat face from `a` to `b`: going up the near side the outside is
    /// to the right of travel.
    fn push(&mut self, a: P2, b: P2, tone: Tone, top: bool) {
        let d = unit2([b[0] - a[0], b[1] - a[1]]);
        let n = [d[1] * self.side, -d[0] * self.side];
        self.faces.push(Face { a, b, na: n, nb: n, tone, top });
    }

    /// Carry on straight to `p` in `tone`.
    fn line(&mut self, p: P2, tone: Tone, top: bool) {
        if let Some(a) = self.faces.last().map(|f| f.b) {
            self.push(a, p, tone, top);
        }
    }

    /// Add an arc of an ellipse from the chain's last point round `centre`
    /// (its half widths `radii` across and up) through `sweep` radians in
    /// `n` faces, smooth, in `tone`; `out` is +1 when the outside is away
    /// from the centre (a convex face), -1 for a hollow.
    #[allow(clippy::too_many_arguments)]
    fn arc(&mut self, centre: P2, radii: P2, sweep: f32, n: usize, tone: Tone, out: f32, top: bool) {
        let Some(last) = self.faces.last().map(|f| f.b) else { return };
        let a0 = ((last[1] - centre[1]) / radii[1]).atan2((last[0] - centre[0]) / radii[0]);
        let at = |k: usize| {
            let a = a0 + sweep * k as f32 / n as f32;
            let normal = unit2([a.cos() / radii[0], a.sin() / radii[1]]);
            ([centre[0] + radii[0] * a.cos(), centre[1] + radii[1] * a.sin()], [normal[0] * out, normal[1] * out])
        };
        for k in 0..n {
            let ((a, na), (b, nb)) = (at(k), at(k + 1));
            self.faces.push(Face { a, b, na, nb, tone, top });
        }
    }

    /// The chain's corner points, floor to crown.
    fn points(&self) -> Vec<P2> {
        let mut v: Vec<P2> = self.faces.iter().map(|f| f.a).collect();
        if let Some(f) = self.faces.last() {
            v.push(f.b);
        }
        v
    }

    /// The chain's points moved [`RIM`] in from the outside (the ends'
    /// inner outline), still climbing from the floor to the crown.
    fn inset(&self) -> Vec<P2> {
        let n = self.faces.len();
        let mut out: Vec<P2> = Vec::with_capacity(n + 1);
        let mut high = f32::MIN;
        for i in 0..=n {
            // The outsides of the faces that meet here (under the foot the
            // floor's is the other one; at the crown the two sides meet).
            let (Some(last), Some(here)) = (self.faces.get(i.saturating_sub(1)), self.faces.get(i.min(n.saturating_sub(1)))) else { break };
            let before = if i == 0 { [0.0, -1.0] } else { last.nb };
            let after = if i == n { before } else { here.na };
            let p = if i == n { last.b } else { here.a };
            let sum = [before[0] + after[0], before[1] + after[1]];
            let l = sum[0].hypot(sum[1]);
            let (m, reach) = if l > 1e-4 { ([sum[0] / l, sum[1] / l], RIM / (0.5 * l).max(0.6)) } else { (after, RIM) };
            high = high.max(p[1] - m[1] * reach);
            out.push([p[0] - m[0] * reach, high]);
        }
        out
    }
}

/// The running top's arc: its radius and its centre's height, so that it
/// passes through the shoulders' tops and the crown.
fn crown() -> (f32, f32) {
    let (c, s) = (HALF - SHOULDER_IN, HEIGHT - SHOULDER_HIGH);
    let r = (c * c + s * s) / (2.0 * s);
    (r, HEIGHT - r)
}

/// The section's two sides, each from the floor to the crown: the near
/// side (+z, the arcade's) and the far side (the hollow's).
fn section() -> (Chain, Chain) {
    let (r, cy) = crown();
    let half = ((HALF - SHOULDER_IN) / r).asin();
    let mut near = Chain::new(
        &[
            ([HALF, 0.0], Tone::Side, false, 0.0),
            ([HALF, FOOT_HIGH], Tone::TopB, true, 0.0),
            (LEDGE, Tone::Side, true, 0.0),
            ([LEDGE[0], LEDGE[1] + LEDGE_LIP], Tone::TopB, true, 0.12),
            ([PANEL, PANEL_LOW], Tone::Panel, false, 0.0),
            ([PANEL, PANEL_HIGH], Tone::Side, false, 0.1),
            (COVE, Tone::Rib, true, 0.0),
            ([COVE[0], COVE[1] + COVE_LIP], Tone::Side, true, 0.0),
            ([HALF, HEAD_LOW], Tone::Side, true, 0.0),
            ([HALF, HEAD_HIGH], Tone::TopB, true, 0.0),
            ([HALF - SHOULDER_IN, SHOULDER_HIGH], Tone::Top, false, 0.0),
        ],
        1.0,
    );
    // The running top: from the shoulder (its angle from straight up is
    // `half`) round to the crown.
    near.arc([0.0, cy], [r, r], half, 8, Tone::Top, 1.0, true);
    let mut far = Chain::new(&[([-HALF, 0.0], Tone::Side, false, 0.0), ([-HALF, FOOT_HIGH], Tone::TopB, true, 0.0), ([-HOLLOW_FROM, HOLLOW_AT - HOLLOW_HALF], Tone::Panel, false, 0.0)], -1.0);
    // The hollow: half an ellipse cut into the web past its middle, its
    // outside towards its own centre.
    far.arc([-HOLLOW_FROM, HOLLOW_AT], [HOLLOW_DEEP, HOLLOW_HALF], PI, 18, Tone::Panel, -1.0, false);
    far.line([-HALF, HEAD_LOW], Tone::Side, false);
    far.line([-HALF, HEAD_HIGH], Tone::Side, false);
    far.line([-(HALF - SHOULDER_IN), SHOULDER_HIGH], Tone::TopB, true);
    far.arc([0.0, cy], [r, r], -half, 8, Tone::Top, 1.0, true);
    // The shoulders are part of the running top (the plates' joints cross
    // them).
    for c in [&mut near, &mut far] {
        for f in &mut c.faces {
            if f.tone == Tone::TopB && f.a[1] > HEAD_HIGH - 0.003 {
                f.top = true;
            }
        }
    }
    (near, far)
}

/// How far out a chain stands at height `y` (its points go up).
fn across(points: &[P2], y: f32) -> f32 {
    let Some(first) = points.first() else { return 0.0 };
    if y <= first[1] {
        return first[0];
    }
    for w in points.windows(2) {
        if y <= w[1][1] {
            let span = w[1][1] - w[0][1];
            return if span > 1e-9 { lerp(w[0][0], w[1][0], (y - w[0][1]) / span) } else { w[1][0] };
        }
    }
    points.last().map_or(0.0, |p| p[0])
}

/// Where the plates of the running top meet (x, m), for the seed: four to
/// five joints, unevenly spaced.
fn joints(seed: u32) -> Vec<f32> {
    let mut rng = Rng(hash(seed ^ 0x7a11));
    let (x0, x1) = (-LENGTH * 0.5 + LIP, LENGTH * 0.5 - LIP);
    let mut out = Vec::new();
    let mut x = x0 + rng.range(0.13, 0.2);
    while x < x1 - 0.1 {
        out.push(x);
        x += rng.range(0.15, 0.25);
    }
    out
}

/// The stations along the piece the section is run through: (x, how deep a
/// scribed line cuts the running top there, m).
fn stations(seed: u32, density: f32) -> Vec<(f32, f32)> {
    let (x0, x1) = (-LENGTH * 0.5 + LIP, LENGTH * 0.5 - LIP);
    let n = ((64.0 * density).round() as usize).max(16);
    let cuts = joints(seed);
    let mut out: Vec<(f32, f32)> = Vec::new();
    for i in 0..=n {
        let x = lerp(x0, x1, i as f32 / n as f32);
        // Leave room for a joint's three stations.
        if cuts.iter().all(|c| (c - x).abs() > 0.002) {
            out.push((x, 0.0));
        }
    }
    for c in cuts {
        out.extend([(c - 0.000_9, 0.0), (c, 0.000_7), (c + 0.000_9, 0.0)]);
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// The section run along the piece: every face between each pair of
/// stations, in its paint.
fn body(bins: &mut Bins, near: &Chain, far: &Chain, seed: u32, density: f32) {
    let st = stations(seed, density);
    let cuts = joints(seed);
    // Each plate's tone: never the one before it.
    let mut rng = Rng(hash(seed ^ 0x91a7));
    let mut tones = vec![Tone::Top];
    for _ in 0..cuts.len() {
        let last = tones.last().copied().unwrap_or(Tone::Top);
        let pick = [Tone::Top, Tone::TopB, Tone::TopC].into_iter().filter(|t| *t != last).nth((rng.unit() * 2.0) as usize);
        tones.push(pick.unwrap_or(Tone::TopC));
    }
    // Which plate of the running top x lies on.
    let plate = |x: f32| tones.get(cuts.iter().filter(|c| **c < x).count()).copied().unwrap_or(Tone::Top);
    for (c, chain) in [near, far].into_iter().enumerate() {
        for (k, f) in chain.faces.iter().enumerate() {
            for (i, w) in st.windows(2).enumerate() {
                let ((x0, d0), (x1, d1)) = (w[0], w[1]);
                let at = |x: f32, p: P2, n: P2, cut: f32| -> (V3, V3) {
                    let cut = if f.top { cut } else { 0.0 };
                    ([x, p[1] - n[1] * cut, p[0] - n[0] * cut], [0.0, n[1], n[0]])
                };
                let (a0, na0) = at(x0, f.a, f.na, d0);
                let (b0, nb0) = at(x0, f.b, f.nb, d0);
                let (a1, na1) = at(x1, f.a, f.na, d1);
                let (b1, nb1) = at(x1, f.b, f.nb, d1);
                let scribed = f.top && (d0 > 0.0 || d1 > 0.0);
                let nick = hash(seed ^ 0xed6e ^ ((c * 131 + k) as u32).wrapping_mul(0x9e37) ^ (i as u32).wrapping_mul(0x85eb)) % 100 < 7;
                let tone = if scribed {
                    Tone::Ink
                } else if f.top && f.tone == Tone::Top {
                    plate(0.5 * (x0 + x1))
                } else if f.tone == Tone::Edge && nick {
                    // A nick: the arris is not rubbed bright here.
                    Tone::Side
                } else {
                    f.tone
                };
                let bin = &mut bins[tone as usize];
                if scribed {
                    let out = [0.0, f.na[1] + f.nb[1], f.na[0] + f.nb[0]];
                    bin.flat([a0, b0, b1, a1], out, X);
                } else {
                    bin.smooth([a0, b0, b1, a1], [na0, nb0, nb1, na1], X);
                }
            }
        }
    }
    // The underside.
    if let (Some(first), Some(last)) = (st.first(), st.last()) {
        bins[Tone::Side as usize].flat([[first.0, 0.0, -HALF], [first.0, 0.0, HALF], [last.0, 0.0, HALF], [last.0, 0.0, -HALF]], [0.0, -1.0, 0.0], X);
    }
}

/// The two ends: a pale lip chamfered round the section and the cut face
/// inside it.
fn ends(bins: &mut Bins, near: &Chain, far: &Chain) {
    let (np, fp) = (near.points(), far.points());
    let (ni, fi) = (near.inset(), far.inset());
    for side in [-1.0f32, 1.0] {
        let (lip, face) = (side * (LENGTH * 0.5 - LIP), side * LENGTH * 0.5);
        let out = [side, 0.0, 0.0];
        // The lip, face by face up both sides, and under the foot.
        for (outer, inn, sgn) in [(&np, &ni, 1.0f32), (&fp, &fi, -1.0)] {
            for (o, i) in outer.windows(2).zip(inn.windows(2)) {
                let d = unit2([o[1][0] - o[0][0], o[1][1] - o[0][1]]);
                let n = [side * 0.7, -d[0] * sgn, d[1] * sgn];
                bins[Tone::Edge as usize].flat([[lip, o[0][1], o[0][0]], [lip, o[1][1], o[1][0]], [face, i[1][1], i[1][0]], [face, i[0][1], i[0][0]]], n, Y);
            }
        }
        if let (Some(a), Some(b), Some(c), Some(d)) = (fp.first(), np.first(), ni.first(), fi.first()) {
            bins[Tone::Edge as usize].flat([[lip, a[1], a[0]], [lip, b[1], b[0]], [face, c[1], c[0]], [face, d[1], d[0]]], [side * 0.7, -1.0, 0.0], Y);
        }
        // The cut face: strips between the two inner outlines, level by
        // level.
        let mut levels: Vec<f32> = ni.iter().chain(fi.iter()).map(|p| p[1]).collect();
        levels.sort_by(f32::total_cmp);
        levels.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        for w in levels.windows(2) {
            let (y0, y1) = (w[0], w[1]);
            bins[Tone::End as usize].flat([[face, y0, across(&fi, y0)], [face, y0, across(&ni, y0)], [face, y1, across(&ni, y1)], [face, y1, across(&fi, y1)]], out, Y);
        }
    }
}

/// A point of the panel (x along, y up), `lift` out of it.
fn on_panel(p: P2, lift: f32) -> V3 {
    [p[0], p[1], PANEL + lift]
}

/// A raised band along `path` on the panel: `w(t)` wide and `h(t)` high (t
/// from 0 at its start to 1 at its end), flat-topped over two sloping
/// sides, closed at both ends.
fn ridge(bins: &mut Bins, path: &[P2], w: impl Fn(f32) -> f32, h: impl Fn(f32) -> f32) {
    let n = path.len();
    if n < 2 {
        return;
    }
    // At each point: the foot's two sides and the top's two sides.
    let ring = |i: usize| -> ([V3; 4], P2) {
        let (a, b) = (path[i.saturating_sub(1)], path[(i + 1).min(n - 1)]);
        let d = unit2([b[0] - a[0], b[1] - a[1]]);
        let nrm = [-d[1], d[0]];
        let t = i as f32 / (n - 1) as f32;
        let (hw, top, up) = (0.5 * w(t), 0.2 * w(t), h(t));
        let p = path[i];
        let off = |k: f32, lift: f32| on_panel([p[0] + nrm[0] * k, p[1] + nrm[1] * k], lift);
        ([off(hw, 0.0), off(top, up), off(-top, up), off(-hw, 0.0)], d)
    };
    let bin = &mut bins[Tone::Rib as usize];
    for i in 0..n - 1 {
        let ((a, d), (b, _)) = (ring(i), ring(i + 1));
        let grain = [d[0], d[1], 0.0];
        bin.flat([a[0], b[0], b[1], a[1]], [-d[1], d[0], 0.6], grain);
        bin.flat([a[1], b[1], b[2], a[2]], Z, grain);
        bin.flat([a[2], b[2], b[3], a[3]], [d[1], -d[0], 0.6], grain);
    }
    let ((a, d), (b, e)) = (ring(0), ring(n - 1));
    bin.flat(a, [-d[0], -d[1], 0.5], Z);
    bin.flat(b, [e[0], e[1], 0.5], Z);
}

/// A small raised kite on the panel round `at`: `half` wide either side,
/// reaching `down` below and `up` above, rising to a point `h` high over
/// `at`.
fn stud(bins: &mut Bins, at: P2, half: f32, down: f32, up: f32, h: f32) {
    let rim = [[at[0] - half, at[1]], [at[0], at[1] - down], [at[0] + half, at[1]], [at[0], at[1] + up]];
    let top = on_panel(at, h);
    for i in 0..4 {
        let (a, b) = (rim[i], rim[(i + 1) % 4]);
        let out = [0.5 * (a[0] + b[0]) - at[0], 0.5 * (a[1] + b[1]) - at[1], h];
        bins[Tone::Rib as usize].flat3([on_panel(a, 0.0), on_panel(b, 0.0), top], out, Y);
    }
}

/// The arc from `a` to `b` that bulges `sag` of their distance to the left
/// of the way from `a` to `b`, in `n` steps (`n + 1` points).
pub fn arc(a: P2, b: P2, sag: f32, n: usize) -> Vec<P2> {
    let chord = [b[0] - a[0], b[1] - a[1]];
    let l = chord[0].hypot(chord[1]);
    let n = n.max(1);
    if l < 1e-9 || sag.abs() < 1e-4 {
        return (0..=n).map(|i| [lerp(a[0], b[0], i as f32 / n as f32), lerp(a[1], b[1], i as f32 / n as f32)]).collect();
    }
    let left = [-chord[1] / l, chord[0] / l];
    let s = sag * l;
    let r = (l * l * 0.25 + s * s) / (2.0 * s.abs());
    let k = s.signum() * (s.abs() - r);
    let c = [0.5 * (a[0] + b[0]) + left[0] * k, 0.5 * (a[1] + b[1]) + left[1] * k];
    let (a0, a1) = ((a[1] - c[1]).atan2(a[0] - c[0]), (b[1] - c[1]).atan2(b[0] - c[0]));
    // Bulging to the left of travel, the centre is on the right: the angle
    // falls.
    let mut sweep = a1 - a0;
    if s > 0.0 {
        while sweep > 0.0 {
            sweep -= 2.0 * PI;
        }
    } else {
        while sweep < 0.0 {
            sweep += 2.0 * PI;
        }
    }
    (0..=n)
        .map(|i| {
            let t = a0 + sweep * i as f32 / n as f32;
            [c[0] + r * t.cos(), c[1] + r * t.sin()]
        })
        .collect()
}

/// A curve from `a` to `b` pulled towards `via`, in `n` steps.
fn bent(a: P2, via: P2, b: P2, n: usize) -> Vec<P2> {
    let n = n.max(1);
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let (u, v, w) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
            [a[0] * u + via[0] * v + b[0] * w, a[1] * u + via[1] * v + b[1] * w]
        })
        .collect()
}

/// Where the spears stand along the piece (x, m): one at each end of the
/// arcade and one between each two bays.
pub fn spears() -> [f32; BAYS + 1] {
    let reach = LENGTH * 0.5 - LIP - 0.018;
    std::array::from_fn(|k| lerp(-reach, reach, k as f32 / BAYS as f32))
}

/// A bay's arch: where it springs (left), its point, and where it springs
/// (right).
pub fn arch(bay: usize) -> [P2; 3] {
    let s = spears();
    let bay = bay.min(BAYS - 1);
    let (xa, xb) = (s[bay], s[bay + 1]);
    [[xa + 0.004, PANEL_LOW + 0.003], [0.5 * (xa + xb), PANEL_HIGH - 0.004], [xb - 0.004, PANEL_LOW + 0.003]]
}

/// The angles an arch's side leaves its springing at and comes to its point
/// at (degrees above level): steep at the foot, then nearly straight to the
/// point, so the two sides meet in a point and not in a round top.
const SPRING: f32 = 68.0;
const POINT: f32 = 27.0;

/// One side of a pointed arch from its springing `a` (the left one) up to
/// its point `b`, in `n` steps: it leaves `a` at [`SPRING`], turns over a
/// haunch and comes to `b` at [`POINT`].
pub fn arch_side(a: P2, b: P2, n: usize) -> Vec<P2> {
    let (s, p) = (SPRING.to_radians(), POINT.to_radians());
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    // Where the line leaving `a` meets the line coming to `b`.
    let det = s.cos() * p.sin() - s.sin() * p.cos();
    let t = if det.abs() > 1e-6 { (dx * p.sin() - dy * p.cos()) / det } else { 0.0 };
    let via = if t > 0.0 && t * s.sin() < dy { [a[0] + t * s.cos(), a[1] + t * s.sin()] } else { [a[0] + 0.25 * dx, a[1] + 0.6 * dy] };
    bent(a, via, b, n)
}

/// The blind arcade on the panel: the arches with their foils, cusps and
/// daggers, and the spears between them.
fn arcade(bins: &mut Bins, density: f32) {
    let steps = |n: f32| ((n * density).round() as usize).max(6);
    for bay in 0..BAYS {
        let [sl, apex, sr] = arch(bay);
        let (span, rise) = (sr[0] - sl[0], apex[1] - sl[1]);
        // The arch: two sides that meet in a point (the right one is the
        // left one in a mirror).
        let left = arch_side(sl, apex, steps(24.0));
        let right: Vec<P2> = left.iter().rev().map(|p| [2.0 * apex[0] - p[0], p[1]]).collect();
        ridge(bins, &left, |_| 0.0065, |_| 0.0045);
        ridge(bins, &right, |_| 0.0065, |_| 0.0045);
        // The foils inside it: a side lobe and half the pointed top lobe on
        // each side, meeting in a cusp.
        let top = [apex[0], apex[1] - 0.014];
        for side in [-1.0f32, 1.0] {
            let foot = [apex[0] + side * (0.5 * span - 0.016), sl[1] + 0.002];
            let cusp = [apex[0] + side * 0.17 * span, sl[1] + 0.5 * rise];
            let (lobe, head) = if side < 0.0 { (arc(foot, cusp, 0.3, steps(16.0)), arc(cusp, top, 0.1, steps(12.0))) } else { (arc(cusp, foot, 0.3, steps(16.0)), arc(top, cusp, 0.1, steps(12.0))) };
            ridge(bins, &lobe, |_| 0.0036, |_| 0.003);
            ridge(bins, &head, |_| 0.0036, |_| 0.003);
            // The cusp's spur, pointing in and down.
            let tip = [cusp[0] - side * 0.008, cusp[1] - 0.011];
            ridge(bins, &[cusp, tip], |t| 0.0042 * (1.0 - t), |t| 0.003 * (1.0 - 0.7 * t));
        }
        // The dagger under the point.
        stud(bins, [top[0], top[1] - 0.012], 0.0032, 0.011, 0.007, 0.003);
    }
    for x in spears() {
        let y = PANEL_LOW;
        // The shaft on its foot, the collar, the two leaves and the head.
        ridge(bins, &[[x, y + 0.001], [x, y + 0.046]], |_| 0.004, |_| 0.0035);
        stud(bins, [x, y + 0.005], 0.0062, 0.004, 0.007, 0.0042);
        stud(bins, [x, y + 0.031], 0.0082, 0.0028, 0.0028, 0.0046);
        for side in [-1.0f32, 1.0] {
            let leaf = bent([x + side * 0.0015, y + 0.032], [x + side * 0.0148, y + 0.047], [x + side * 0.0136, y + 0.025], steps(10.0));
            ridge(bins, &leaf, |t| lerp(0.0044, 0.0004, t), |t| lerp(0.0032, 0.001, t));
        }
        stud(bins, [x, y + 0.05], 0.0068, 0.011, 0.021, 0.0046);
    }
}

/// A pen stroke from `a` to `b` on a face whose outside is `n`: a thin
/// lens `w` wide, a third of a millimetre proud of the steel.
fn stroke(bin: &mut Bin, a: V3, b: V3, n: V3, w: f32) {
    let (a, b) = (add(a, mul(n, PROUD)), add(b, mul(n, PROUD)));
    let side = mul(norm(cross(n, sub(b, a))), 0.5 * w);
    let mid = mul(add(a, b), 0.5);
    let along = sub(b, a);
    bin.tri([a, add(mid, side), b], [n, n, n], along);
    bin.tri([a, b, sub(mid, side)], [n, n, n], along);
}

/// The pen work: pale scratches and dark hatching on every face that
/// shows.
fn pen(bins: &mut Bins, near: &Chain, far: &Chain, seed: u32, amount: f32) {
    if amount <= 0.0 {
        return;
    }
    let mut rng = Rng(hash(seed ^ 0x9e4));
    let count = |n: f32| (n * amount).round() as usize;
    let (x0, x1) = (-LENGTH * 0.5 + LIP + 0.002, LENGTH * 0.5 - LIP - 0.002);
    let (r, cy) = crown();
    let half = ((HALF - SHOULDER_IN) / r).asin() * 0.94;
    // The running top: strokes along it, a few slanting across.
    for _ in 0..count(2600.0) {
        let len = 0.008 + 0.05 * rng.unit().powi(2);
        let x = rng.range(x0, x1 - len);
        let (t0, slant) = (rng.range(-half, half), if rng.unit() < 0.3 { rng.range(-0.05, 0.05) } else { rng.range(-0.008, 0.008) });
        let t1 = (t0 + slant).clamp(-half, half);
        let at = |x: f32, t: f32| [x, cy + r * t.cos(), r * t.sin()];
        let n = norm([0.0, (0.5 * (t0 + t1)).cos(), (0.5 * (t0 + t1)).sin()]);
        let (tone, w) = if rng.unit() < 0.62 { (Tone::Scratch, rng.range(0.000_35, 0.000_9)) } else { (Tone::Ink, rng.range(0.000_35, 0.000_8)) };
        stroke(&mut bins[tone as usize], at(x, t0), at(x + len, t1), n, w);
    }
    // The flat faces that run the length: strokes along them. Each: the
    // face's two edges (z, y), how many, and the share that is pale.
    let runs: [(P2, P2, f32, f32); 6] = [
        ([HALF, 0.003], [HALF, FOOT_HIGH - 0.003], 700.0, 0.45),
        ([HALF - 0.002, FOOT_HIGH + 0.0015], [LEDGE[0] + 0.002, LEDGE[1] - 0.0012], 380.0, 0.7),
        ([HALF, HEAD_LOW + 0.002], [HALF, HEAD_HIGH - 0.002], 420.0, 0.5),
        ([HALF - 0.002, HEAD_HIGH + 0.0015], [HALF - SHOULDER_IN + 0.002, SHOULDER_HIGH - 0.0015], 620.0, 0.7),
        ([-HALF, HEAD_LOW + 0.002], [-HALF, HEAD_HIGH - 0.002], 160.0, 0.5),
        ([-(HALF - 0.002), HEAD_HIGH + 0.0015], [-(HALF - SHOULDER_IN + 0.002), SHOULDER_HIGH - 0.0015], 260.0, 0.7),
    ];
    for (a, b, n, pale) in runs {
        let d = unit2([b[0] - a[0], b[1] - a[1]]);
        let side = if a[0] + b[0] > 0.0 { 1.0 } else { -1.0 };
        let out = [0.0, -d[0] * side, d[1] * side];
        for _ in 0..count(n) {
            let len = 0.006 + 0.04 * rng.unit().powi(2);
            let x = rng.range(x0, x1 - len);
            let k0 = rng.unit();
            let k1 = (k0 + rng.range(-0.08, 0.08)).clamp(0.0, 1.0);
            let at = |x: f32, k: f32| [x, lerp(a[1], b[1], k), lerp(a[0], b[0], k)];
            let (tone, w) = if rng.unit() < pale { (Tone::Scratch, rng.range(0.000_3, 0.000_8)) } else { (Tone::Ink, rng.range(0.000_3, 0.000_8)) };
            stroke(&mut bins[tone as usize], at(x, k0), at(x + len, k1), out, w);
        }
    }
    // The panel: dark hatching slanting down from under the head, thickest
    // at the top, and a few pale ticks.
    let tall = PANEL_HIGH - PANEL_LOW;
    for _ in 0..count(2400.0) {
        let dark = rng.unit() < 0.85;
        let y = if dark { PANEL_HIGH - 0.002 - (tall - 0.006) * rng.unit().powf(2.2) } else { rng.range(PANEL_LOW + 0.004, PANEL_HIGH - 0.004) };
        let len = rng.range(0.004, 0.014).min(y - PANEL_LOW - 0.002).max(0.002);
        let x = rng.range(x0 + 0.006, x1);
        let lean = rng.range(0.25, 0.5);
        let (tone, w) = if dark { (Tone::Ink, rng.range(0.000_3, 0.000_75)) } else { (Tone::Scratch, rng.range(0.000_3, 0.000_6)) };
        stroke(&mut bins[tone as usize], on_panel([x, y], 0.0), on_panel([x - len * lean, y - len], 0.0), Z, w);
    }
    // The ends: upright hatching inside the lip.
    let (ni, fi) = (near.inset(), far.inset());
    for side in [-1.0f32, 1.0] {
        let face = side * LENGTH * 0.5;
        let mut made = 0;
        for _ in 0..count(1200.0) {
            if made >= count(280.0) {
                break;
            }
            let y = rng.range(0.012, HEIGHT - 0.012);
            let len = rng.range(0.006, 0.022);
            let (lo, hi) = (across(&fi, y).max(across(&fi, y - len)) + 0.002, across(&ni, y).min(across(&ni, y - len)) - 0.002);
            if hi - lo < 0.004 || y - len < 0.008 {
                continue;
            }
            let z = rng.range(lo, hi);
            let (tone, w) = if rng.unit() < 0.6 { (Tone::Ink, rng.range(0.000_3, 0.000_7)) } else { (Tone::Scratch, rng.range(0.000_3, 0.000_7)) };
            stroke(&mut bins[tone as usize], [face, y, z], [face, y - len, z + rng.range(-0.001, 0.001)], [side, 0.0, 0.0], w);
            made += 1;
        }
    }
}

/// A tone's paint under `look`: the catalogue's brushed steel in the
/// tone's colour, its streak along each face's own run.
fn paint(tone: Tone, seed: u32, look: &Look) -> Surface {
    let lin = |c: [u8; 3]| -> [f32; 3] { std::array::from_fn(|i| (srgb_to_linear(c[i]) * look.gain).clamp(0.0, 1.0)) };
    let (rough, metal, grain) = match tone {
        Tone::Ink => (1.0, 0.0, 0.0),
        Tone::Edge | Tone::Scratch => (look.rough * 0.75, look.metal, look.grain * 0.3),
        Tone::Panel => ((look.rough * 1.2).min(1.0), look.metal * 0.6, look.grain),
        _ => (look.rough, look.metal, look.grain),
    };
    let mut s = presets::METAL_STEEL_BRUSHED
        .variant(1)
        .extras(if grain > 0.0 { 1 } else { 0 })
        .set_colour(0, lin(PALETTE[tone as usize]))
        .set_colour(1, lin(PALETTE[Tone::Edge as usize]))
        .number(0, rough)
        .number(1, metal)
        .number(2, 0.12)
        .number(3, look.fine)
        .number(4, grain)
        .number(5, if tone == Tone::Ink { 0.0 } else { look.polish })
        .seed(seed ^ (tone as u32 + 1).wrapping_mul(0x9e37))
        .scale(1.0);
    s.roughness = rough;
    s.metallic = metal;
    s
}

/// The rail's steel as a paint for any mesh (a rail, a girder, a forged
/// bar): the running top's tone under the default look. A game lists the
/// `metal` recipe to draw it.
pub fn surface(seed: u32) -> Surface {
    paint(Tone::Top, seed, &Look::DEFAULT)
}

/// [`piece`] under a look of your own.
pub fn piece_with(seed: u32, density: f32, look: &Look) -> Vec<Part> {
    let density = density.clamp(0.25, 1.0);
    let (near, far) = section();
    let mut bins: Bins = Default::default();
    body(&mut bins, &near, &far, seed, density);
    ends(&mut bins, &near, &far);
    arcade(&mut bins, density);
    pen(&mut bins, &near, &far, seed, look.pen.clamp(0.0, 1.0) * density);
    bins.into_iter().zip(ALL).filter(|(b, _)| !b.mesh.indices.is_empty()).map(|(b, t)| Part::surfaced_uv(b.mesh, paint(t, seed, look), b.uvs)).collect()
}

/// The length of steel rail: standing on y = 0 with its middle at the
/// origin, running along x, its arcade facing +z. `density` thins the mesh
/// (1 = the default, the High tier).
pub fn piece(seed: u32, density: f32) -> Vec<Part> {
    piece_with(seed, density, &Look::DEFAULT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_piece_is_whole_and_within_the_budget() {
        let parts = piece(SEED, 1.0);
        assert_eq!(parts.len(), TONES, "every tone drawn");
        let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        println!("steel rail triangles: {tris}");
        assert!(tris > 15_000 && tris < 96_000, "triangles {tris}");
        for p in &parts {
            assert_eq!(p.uvs.len(), p.mesh.vertices.len(), "a uv for every corner");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())));
            assert!(p.uvs.iter().all(|u| u.iter().all(|x| x.is_finite())));
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            assert!(p.mesh.vertices.iter().all(|v| v[0].abs() <= LENGTH * 0.5 + 0.001 && v[1] > -0.001 && v[1] < HEIGHT + 0.001 && v[2].abs() < HALF + 0.001), "inside its box");
        }
    }

    #[test]
    fn the_section_is_a_rails_head_web_and_foot() {
        let (near, far) = section();
        let (np, fp) = (near.points(), far.points());
        // Both sides climb from the floor to the one crown.
        for pts in [&np, &fp] {
            assert!(pts.windows(2).all(|w| w[1][1] >= w[0][1] - 1e-6), "a side climbs");
            assert!(pts[0][1].abs() < 1e-6);
            let top = pts[pts.len() - 1];
            assert!(top[0].abs() < 1e-4 && (top[1] - HEIGHT).abs() < 1e-4, "the crown {top:?}");
        }
        // The web is thin between a full foot and head; the far side is
        // hollowed deeper than the near side's panel is sunk.
        let thick = |y: f32| across(&np, y) - across(&fp, y);
        assert!(thick(0.01) > 0.11 && thick(0.136) > 0.11, "foot and head");
        assert!(thick(HOLLOW_AT) > 0.015 && thick(HOLLOW_AT) < 0.03, "the web: {}", thick(HOLLOW_AT));
        assert!(HALF + across(&fp, HOLLOW_AT) > 2.0 * (HALF - across(&np, HOLLOW_AT)), "the far hollow is the deeper");
        // The ends' inner outline climbs too and lies inside the section.
        let (ni, fi) = (near.inset(), far.inset());
        assert_eq!((ni.len(), fi.len()), (np.len(), fp.len()));
        for pts in [&ni, &fi] {
            assert!(pts.windows(2).all(|w| w[1][1] >= w[0][1]), "an inner side climbs");
            assert!(pts.iter().all(|p| p[0] < across(&np, p[1]) + 0.0015 && p[0] > across(&fp, p[1]) - 0.0015), "inside the section");
        }
        for y in [0.02, 0.06, 0.1, 0.14] {
            assert!(across(&ni, y) > across(&fi, y) + 0.01, "at {y}");
        }
    }

    #[test]
    fn the_arches_are_pointed_and_stand_between_the_spears() {
        let s = spears();
        for bay in 0..BAYS {
            let [sl, apex, sr] = arch(bay);
            assert!(sl[0] > s[bay] && sr[0] < s[bay + 1], "bay {bay} between its spears");
            assert!((apex[0] - 0.5 * (sl[0] + sr[0])).abs() < 1e-5 && apex[1] > sl[1] + 0.05, "its point over its middle");
            // Each side is one curve that rises all the way to the point and
            // bulges outwards (over the straight line from spring to point).
            let left = arch_side(sl, apex, 20);
            assert!(left.windows(2).all(|w| w[1][1] > w[0][1] && w[1][0] > w[0][0]), "the left side climbs to the point");
            let mid = left[10];
            let line = lerp(sl[1], apex[1], (mid[0] - sl[0]) / (apex[0] - sl[0]));
            assert!(mid[1] > line + 0.004, "it bulges: {} over {line}", mid[1]);
            // It leaves its foot steeply and the two sides meet at an angle:
            // a point, not a round top.
            assert!((left[1][1] - left[0][1]) / (left[1][0] - left[0][0]) > 1.5, "a steep foot");
            let (a, b) = (left[19], left[20]);
            assert!((b[1] - a[1]) / (b[0] - a[0]) > 0.4, "a pointed top");
            assert!(apex[1] < PANEL_HIGH && sl[1] > PANEL_LOW);
        }
        let ends = arc([0.0, 0.0], [1.0, 0.0], 0.25, 8);
        assert!((ends[0][0]).abs() < 1e-5 && (ends[8][0] - 1.0).abs() < 1e-5 && (ends[4][1] - 0.25).abs() < 1e-4, "an arc keeps its ends and its bulge: {ends:?}");
    }

    #[test]
    fn the_same_seed_makes_the_same_piece() {
        let (a, b) = (piece(5, 0.5), piece(5, 0.5));
        assert_eq!(a.len(), b.len());
        for (p, q) in a.iter().zip(&b) {
            assert_eq!(p.mesh.vertices, q.mesh.vertices);
            assert_eq!(p.mesh.indices, q.mesh.indices);
        }
        let c = piece(6, 0.5);
        assert!(a.iter().zip(&c).any(|(p, q)| p.mesh.vertices != q.mesh.vertices), "another seed, another piece");
    }

    #[test]
    fn the_paint_is_the_metal_recipes_steel_from_ink_to_a_pale_edge() {
        let look = Look::DEFAULT;
        let lum = |t: Tone| {
            let c = paint(t, SEED, &look).colour(0);
            0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
        };
        assert!(lum(Tone::Ink) < lum(Tone::Side) && lum(Tone::Side) < lum(Tone::Top) && lum(Tone::Top) < lum(Tone::Rib) && lum(Tone::Rib) < lum(Tone::Edge));
        // The sunk panel lies in the head's shade, so its paint is paler
        // than the upright faces' and still darker than its ribs.
        assert!(lum(Tone::Panel) > lum(Tone::Side) && lum(Tone::Panel) < lum(Tone::Rib));
        let s = surface(SEED);
        assert_eq!(s.block[0], presets::METAL_STEEL_BRUSHED.block[0], "the metal recipe");
        assert_eq!(s.block[1], 1, "brushed");
        // A cold grey: blue over red in every tone.
        assert!(PALETTE.iter().all(|c| c[2] > c[0]));
        // No pen work without the pen.
        let bare = piece_with(SEED, 1.0, &Look { pen: 0.0, ..look });
        let tris = |v: &[Part]| v.iter().map(|p| p.mesh.triangles()).sum::<u32>();
        assert!(tris(&bare) + 5000 < tris(&piece(SEED, 1.0)), "the pen work is geometry");
    }
}
