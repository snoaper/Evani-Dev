// evani-block material: material-leaf-litter-autumn 120
// evani-block seed: leaf_litter::SEED
// evani-block heap: leaf_litter::piece(seed, 1.0)
//! Leaf litter, autumn (Evani.commons column 176, Gothic Hand-Drawn,
//! 2026-12-02): the catalogue's `ground.leaf_litter` ("Leaf litter, autumn",
//! land, grass and ground) shown the way its reference shows it: a patch of
//! dark woodland soil a metre across, lifted out and set on the floor, deep in
//! fallen maple leaves, with dry grass, twigs and a few budding stems, drawn
//! in ink. A material item, so a studio shot, the Material library or a game
//! shows the litter as real leaves at their real size.
//!
//! Everything is real geometry down to half a millimetre:
//!
//! - **The bed.** A rounded square of soil with a ragged rim, about two
//!   centimetres thick, lumpy on top and falling to the floor all round, in
//!   three dark tones. Clods stand along its rim and pebbles lie wherever no
//!   leaf covers the soil, and a few just off it on the floor.
//! - **The leaves.** A hundred-odd maple leaves in three sizes (a span of ten
//!   to thirty centimetres), each grown on its own: five lobes fanning from
//!   the stalk, every lobe with its own length, heading and saw teeth, deep
//!   sinuses between them, here and there a bite torn out of the edge. A leaf
//!   is a thin sheet, drawn from both sides: folded a little along each main
//!   vein, wavy at the margin, its lobes curled up dry (some of them a good
//!   way), and it lies stiff on whatever is under it, tilted as that lies, so
//!   the leaves stack and leave dark gaps between them. Its stalk lies out
//!   behind it.
//! - **Twigs, grass and buds.** Dead twigs with knuckles and a snapped end
//!   lie across the leaves; tufts of dry grass stand up through them, each
//!   blade folded along its middle and arching over; thin stems carry a row
//!   of buds.
//! - **Pen work** is geometry too: an ink line round every leaf's edge and a
//!   pale one inside it where the edge faces the light, pale veins (the five
//!   main ones, the side veins out to the teeth, finer ones between) with an
//!   ink line beside the big leaves' main veins, hair-fine veinlets, blots
//!   and specks of rot, and hatching on the shaded half of each lobe.
//!
//! The paint is the catalogue row ([`presets::GROUND_LEAF_LITTER`], the
//! foliage recipe) in the Gothic style's cold blue-greys ([`PALETTE`]): each
//! real leaf takes the recipe's single leaf in one flat tone with a paler
//! underside (the recipe's own drawn leaves and veins are off, the leaves and
//! veins being real), and the soil, pebbles and twigs take the ground
//! recipe's forest floor. [`surface`] is the litter as a paint for any other
//! mesh. A game lists the `foliage` and `ground` recipes to draw the piece.
//!
//! [`piece`] is the whole patch, its middle at the origin, standing on y = 0.

use std::f32::consts::{FRAC_1_SQRT_2, PI, TAU};

use evani_procedural::Part;
use evani_procedural::noise::{hash, value2};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

type V3 = [f32; 3];
type P2 = [f32; 2];

/// Half the bed's width along x or z (m), and how square it is (2: a disc).
pub const RADIUS: f32 = 0.5;
pub const POWER: f32 = 2.8;
/// The bed's thickness at its middle (m).
pub const BED: f32 = 0.018;
/// Nothing of the piece lies further from its middle than this in x or z, or
/// stands higher than this (m).
pub const REACH: f32 = 1.0;
pub const TALL: f32 = 0.4;
/// The seed the patch is scored at (column 176).
pub const SEED: u32 = 176;

/// The patch's own frame in plan (x, z): `ACROSS` runs to the right of its
/// reference view, `AWAY` into it. The tufts, twigs and stems are set out in
/// it, and the pen takes its light from the left of it.
const ACROSS: P2 = [FRAC_1_SQRT_2, -FRAC_1_SQRT_2];
const AWAY: P2 = [-FRAC_1_SQRT_2, -FRAC_1_SQRT_2];

/// How wide the ink line round a leaf is, and the pale line inside it (m).
const INK_RIM: f32 = 0.001_3;
const PALE_RIM: f32 = 0.001_0;
/// How far the pen work stands off a leaf (m): veinlets and hatching, the
/// rot, the ink beside a vein, the veins.
const HAIR_UP: f32 = 0.000_3;
const ROT_UP: f32 = 0.000_4;
const TWIN_UP: f32 = 0.000_45;
const VEIN_UP: f32 = 0.000_55;

/// How many paints the patch uses.
pub const TONES: usize = 17;

/// Which paint a face takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// The leaves: slate, a darker slate, a paler one, a mauve grey and an
    /// old dark one.
    Leaf = 0,
    LeafB = 1,
    LeafC = 2,
    LeafD = 3,
    LeafE = 4,
    /// The veins, the lit edges, the stalks and the buds.
    Pale = 5,
    /// Ink: the line round each leaf, the rot and the pen strokes.
    Ink = 6,
    /// The soil, three tones.
    Soil = 7,
    SoilB = 8,
    SoilC = 9,
    /// The pebbles, two tones.
    Crumb = 10,
    CrumbB = 11,
    /// The twigs and stems, and their snapped ends.
    Twig = 12,
    TwigB = 13,
    /// The dry grass, three tones.
    Grass = 14,
    GrassB = 15,
    GrassC = 16,
}

/// The tones in their bins' order.
const ALL: [Tone; TONES] = [
    Tone::Leaf,
    Tone::LeafB,
    Tone::LeafC,
    Tone::LeafD,
    Tone::LeafE,
    Tone::Pale,
    Tone::Ink,
    Tone::Soil,
    Tone::SoilB,
    Tone::SoilC,
    Tone::Crumb,
    Tone::CrumbB,
    Tone::Twig,
    Tone::TwigB,
    Tone::Grass,
    Tone::GrassB,
    Tone::GrassC,
];

impl Tone {
    /// A leaf's own tone (it has a paler underside).
    fn leaf(self) -> bool {
        (self as usize) <= Tone::LeafE as usize
    }

    /// Plant matter and the pen on it: the foliage recipe's leaf, drawn from
    /// both sides. The rest is the ground recipe's forest floor.
    fn plant(self) -> bool {
        self.leaf()
            || matches!(
                self,
                Tone::Pale | Tone::Ink | Tone::Grass | Tone::GrassB | Tone::GrassC
            )
    }
}

/// The tones' colours (sRGB bytes): the Gothic style's cold blue-greys from
/// ink to a pale vein, each as dark as its paint must be to draw at the
/// reference's tone under the studio's key and fill.
pub const PALETTE: [[u8; 3]; TONES] = [
    [92, 97, 110],
    [76, 81, 94],
    [110, 116, 130],
    [90, 85, 100],
    [62, 66, 78],
    [172, 177, 190],
    [7, 8, 11],
    [60, 62, 72],
    [44, 46, 54],
    [78, 81, 92],
    [100, 104, 116],
    [140, 145, 158],
    [96, 97, 108],
    [146, 148, 161],
    [150, 155, 168],
    [112, 117, 130],
    [76, 80, 92],
];

/// A leaf's underside (sRGB bytes): paler and flatter than its top.
pub const UNDER: [u8; 3] = [118, 123, 136];

/// How the litter is painted and drawn: every value a game or a studio may
/// tune.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// A multiplier on every tone (1: [`PALETTE`] as it is).
    pub gain: f32,
    /// How glossy the leaves and grass are (0: dry and matt, as scored).
    pub gloss: f32,
    /// The soil's, pebbles' and twigs' roughness (0..1).
    pub rough: f32,
    /// How far the leaves' lobes curl up (1: as scored, 0: only their folds).
    pub curl: f32,
    /// How many leaves lie on the bed (1: as scored).
    pub cover: f32,
    /// How much pen work is drawn (1: all of it, 0: none but the leaves' own
    /// outline and veins).
    pub pen: f32,
}

impl Look {
    /// The look the patch is scored at.
    pub const DEFAULT: Look = Look {
        gain: 1.0,
        gloss: 0.0,
        rough: 0.95,
        curl: 1.0,
        cover: 1.0,
        pen: 1.0,
    };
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
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(v: V3) -> V3 {
    let l = dot(v, v).sqrt();
    if l > 1e-12 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0, 1.0, 0.0]
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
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
    if l > 1e-12 {
        [v[0] / l, v[1] / l]
    } else {
        [1.0, 0.0]
    }
}

/// `d` turned a quarter to its left.
fn left(d: P2) -> P2 {
    [-d[1], d[0]]
}

/// `v` turned by `a` (radians).
fn spin(v: P2, a: f32) -> P2 {
    let (s, c) = a.sin_cos();
    [v[0] * c - v[1] * s, v[0] * s + v[1] * c]
}

/// The point `r` out along heading `a`.
fn polar(a: f32, r: f32) -> P2 {
    [a.cos() * r, a.sin() * r]
}

/// An angle wrapped to (-pi, pi].
fn wrap(a: f32) -> f32 {
    let a = a.rem_euclid(TAU);
    if a > PI { a - TAU } else { a }
}

/// The plan point `p` at height `y`.
fn up(p: P2, y: f32) -> V3 {
    [p[0], y, p[1]]
}

const UP: V3 = [0.0, 1.0, 0.0];

/// A place in the patch's own frame: `a` to the right of its reference view
/// and `b` into it, 1 the bed's corner.
fn place(a: f32, b: f32) -> P2 {
    let k = RADIUS * 1.08;
    [
        (ACROSS[0] * a + AWAY[0] * b) * k,
        (ACROSS[1] * a + AWAY[1] * b) * k,
    ]
}

/// The heading the pen takes the light from, in plan: the left of the
/// reference view and a little beyond the patch.
fn key() -> P2 {
    unit2([
        -0.85 * ACROSS[0] + 0.5 * AWAY[0],
        -0.85 * ACROSS[1] + 0.5 * AWAY[1],
    ])
}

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

    /// True `share` of the time.
    fn chance(&mut self, share: f32) -> bool {
        self.unit() < share
    }
}

/// One paint's triangles, each corner with its uv (the plan, in metres: the
/// foliage recipe tells a leaf's underside by the way its uv turns).
#[derive(Default)]
struct Bin {
    mesh: Mesh,
    uvs: Vec<P2>,
}

impl Bin {
    fn corner(&mut self, q: V3, n: V3) {
        self.mesh.indices.push(self.mesh.vertices.len() as u32);
        self.mesh
            .vertices
            .push([q[0], q[1], q[2], n[0], n[1], n[2]]);
        self.uvs.push([q[0], q[2]]);
    }

    /// A flat triangle facing `out`'s side.
    fn tri(&mut self, p: [V3; 3], out: V3) {
        let f = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        if dot(f, f) < 1e-22 {
            return;
        }
        let f = norm(f);
        let (n, order) = if dot(f, out) < 0.0 {
            (mul(f, -1.0), [0, 2, 1])
        } else {
            (f, [0, 1, 2])
        };
        for i in order {
            self.corner(p[i], n);
        }
    }

    /// A quad (corners in order round it) as two flat triangles.
    fn quad(&mut self, p: [V3; 4], out: V3) {
        self.tri([p[0], p[1], p[2]], out);
        self.tri([p[0], p[2], p[3]], out);
    }

    /// A triangle shaded smooth: each corner with its own normal, wound to
    /// face the way they point.
    fn round(&mut self, p: [V3; 3], n: [V3; 3]) {
        let f = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        if dot(f, f) < 1e-22 {
            return;
        }
        let order = if dot(f, add(add(n[0], n[1]), n[2])) < 0.0 {
            [0, 2, 1]
        } else {
            [0, 1, 2]
        };
        for i in order {
            self.corner(p[i], n[i]);
        }
    }
}

type Bins = [Bin; TONES];

/// What every part of the patch is built for.
#[derive(Debug, Clone, Copy)]
struct Job {
    seed: u32,
    density: f32,
    curl: f32,
    cover: f32,
    pen: f32,
}

/// The bed's rim along heading `th` (radians from +x towards +z): how far
/// from the middle it lies (m). A rounded square, ragged.
pub fn rim(th: f32, seed: u32) -> f32 {
    let (s, c) = th.sin_cos();
    let square = (c.abs().powf(POWER) + s.abs().powf(POWER)).powf(-1.0 / POWER);
    let slow = value2(c * 1.7 + 5.0, s * 1.7 + 5.0, seed ^ 0x51) - 0.5;
    let fast = value2(c * 6.5 + 9.0, s * 6.5 + 9.0, seed ^ 0x52) - 0.5;
    RADIUS * square * (1.0 + 0.1 * slow + 0.05 * fast)
}

/// How far out `p` lies: 0 the bed's middle, 1 its rim.
fn out(p: P2, seed: u32) -> f32 {
    let r = p[0].hypot(p[1]);
    if r < 1e-6 {
        0.0
    } else {
        r / rim(p[1].atan2(p[0]), seed)
    }
}

/// The soil's height at plan point `p` (m): the lumpy bed, falling to the
/// floor at its rim; 0 off it.
pub fn ground(p: P2, seed: u32) -> f32 {
    let t = out(p, seed);
    if t >= 1.0 {
        return 0.0;
    }
    let body = BED * (0.72 + 0.56 * value2(p[0] * 2.6 + 3.0, p[1] * 2.6 + 7.0, seed ^ 0x61));
    let clod = 0.007 * (value2(p[0] * 13.0 + 1.0, p[1] * 13.0 + 2.0, seed ^ 0x62) - 0.35);
    ((body + clod) * (1.0 - smooth(0.8, 1.0, t)).powf(0.7)).max(0.0)
}

/// The bed: rings of facets from its middle to its rim, each in one of the
/// soil's three tones.
fn bed(bins: &mut Bins, job: &Job) {
    let sectors = ((112.0 * job.density) as usize).max(24);
    let rings = ((13.0 * job.density) as usize).max(4);
    let at = |j: usize, k: usize| -> V3 {
        let th = TAU * (j % sectors) as f32 / sectors as f32;
        let t = (k as f32 / rings as f32).powf(0.75);
        let p = polar(th, rim(th, job.seed) * t);
        up(p, if k == rings { 0.0 } else { ground(p, job.seed) })
    };
    let mut lay = |p: [V3; 3], t: f32| {
        let c = mul(add(add(p[0], p[1]), p[2]), 1.0 / 3.0);
        let n = value2(c[0] * 9.0 + 4.0, c[2] * 9.0 + 4.0, job.seed ^ 0x63)
            + 0.25 * smooth(0.82, 1.0, t)
            - 0.1;
        let tone = if n < 0.38 {
            Tone::SoilC
        } else if n < 0.7 {
            Tone::Soil
        } else {
            Tone::SoilB
        };
        bins[tone as usize].tri(p, UP);
    };
    for j in 0..sectors {
        for k in 0..rings {
            let t = (k as f32 + 0.5) / rings as f32;
            lay([at(j, k), at(j, k + 1), at(j + 1, k + 1)], t);
            if k > 0 {
                lay([at(j, k), at(j + 1, k + 1), at(j + 1, k)], t);
            }
        }
    }
}

/// The height of whatever lies on the bed so far, over a grid of plan cells:
/// what the next leaf or twig comes to rest on.
struct Stack {
    top: Vec<f32>,
}

/// The stack's cells along a side, and the half-width they cover (m).
const CELLS: usize = 88;
const SPREAD: f32 = 0.79;

impl Stack {
    fn new(seed: u32) -> Self {
        let side = 2.0 * SPREAD / CELLS as f32;
        let top = (0..CELLS * CELLS)
            .map(|i| {
                ground(
                    [
                        -SPREAD + ((i % CELLS) as f32 + 0.5) * side,
                        -SPREAD + ((i / CELLS) as f32 + 0.5) * side,
                    ],
                    seed,
                )
            })
            .collect();
        Self { top }
    }

    fn cell(p: P2) -> Option<(usize, usize)> {
        let side = 2.0 * SPREAD / CELLS as f32;
        let (i, j) = (
            ((p[0] + SPREAD) / side).floor(),
            ((p[1] + SPREAD) / side).floor(),
        );
        (i >= 0.0 && j >= 0.0 && (i as usize) < CELLS && (j as usize) < CELLS)
            .then_some((i as usize, j as usize))
    }

    /// The height in `p`'s own cell.
    fn here(&self, p: P2) -> f32 {
        Self::cell(p).map_or(0.0, |(i, j)| self.top[j * CELLS + i])
    }

    /// The height a stiff thing resting at `p` meets: the highest of `p`'s
    /// cell and the eight round it.
    fn at(&self, p: P2) -> f32 {
        let Some((i, j)) = Self::cell(p) else {
            return 0.0;
        };
        let mut h = 0.0f32;
        for b in j.saturating_sub(1)..=(j + 1).min(CELLS - 1) {
            for a in i.saturating_sub(1)..=(i + 1).min(CELLS - 1) {
                h = h.max(self.top[b * CELLS + a]);
            }
        }
        h
    }

    fn raise(&mut self, p: V3) {
        if let Some((i, j)) = Self::cell([p[0], p[2]]) {
            let h = &mut self.top[j * CELLS + i];
            *h = h.max(p[1]);
        }
    }
}

/// One side of a lobe as its maker draws it, from the tip down: how far
/// along the lobe and how far out from its midrib each corner lies (the
/// lobe's length 1), and whether it is the point of a tooth.
type Side = [(f32, f32, bool)];

/// A full lobe: three teeth a side, the middle one its shoulder.
const SAW: &Side = &[
    (0.82, 0.055, false),
    (0.78, 0.145, true),
    (0.6, 0.115, false),
    (0.56, 0.27, true),
    (0.42, 0.215, false),
    (0.34, 0.27, true),
    (0.2, 0.19, false),
];
/// A small leaf's lobe: only its shoulder tooth.
const SAW_SMALL: &Side = &[
    (0.66, 0.11, false),
    (0.56, 0.27, true),
    (0.42, 0.21, false),
    (0.2, 0.19, false),
];

/// One size of leaf.
#[derive(Debug, Clone, Copy)]
struct Class {
    /// The main lobe's length, from and to (m).
    scale: (f32, f32),
    /// How many lie on the bed, how far apart their middles keep (m) and how
    /// far out on the bed they may lie (1: its rim).
    count: usize,
    apart: f32,
    reach: f32,
    /// The rings of its sheet between the stalk and the edge (1: the edge).
    levels: &'static [f32],
    saw: &'static Side,
    /// Whether a pale line runs inside its ink edge.
    pale: bool,
    /// Its main veins' width at the stalk and at the tip (m).
    vein: (f32, f32),
    /// An ink line beside each main vein.
    twin: bool,
    /// Finer veins between the side veins, a side of each lobe.
    extra: usize,
    /// Veinlets, blots of rot, specks, and hatching strokes a lobe.
    veinlets: usize,
    blots: usize,
    specks: usize,
    hatch: usize,
}

const CLASSES: [Class; 3] = [
    Class {
        scale: (0.185, 0.225),
        count: 12,
        apart: 0.19,
        reach: 0.88,
        levels: &[0.26, 0.5, 0.72, 0.89, 1.0],
        saw: SAW,
        pale: true,
        vein: (0.002, 0.000_55),
        twin: true,
        extra: 2,
        veinlets: 26,
        blots: 9,
        specks: 22,
        hatch: 6,
    },
    Class {
        scale: (0.112, 0.15),
        count: 42,
        apart: 0.092,
        reach: 1.0,
        levels: &[0.4, 0.76, 1.0],
        saw: SAW,
        pale: true,
        vein: (0.001_5, 0.000_45),
        twin: false,
        extra: 1,
        veinlets: 10,
        blots: 5,
        specks: 10,
        hatch: 3,
    },
    Class {
        scale: (0.068, 0.09),
        count: 56,
        apart: 0.06,
        reach: 1.06,
        levels: &[0.55, 1.0],
        saw: SAW_SMALL,
        pale: false,
        vein: (0.001_1, 0.000_4),
        twin: false,
        extra: 0,
        veinlets: 0,
        blots: 2,
        specks: 3,
        hatch: 0,
    },
];

/// One lobe of a leaf, in the leaf's own plan (the stalk end at the origin,
/// the main lobe along +x).
struct Lobe {
    /// Its heading (radians) and length (m).
    axis: f32,
    len: f32,
    /// How far its tip curls up (m).
    curl: f32,
    /// Its two sides (towards a greater heading, and a lesser), each from the
    /// tip down: how far off the lobe's heading each corner lies (radians)
    /// and how far from the stalk end (m).
    sides: [Vec<P2>; 2],
}

impl Lobe {
    /// How far the lobe reaches along a heading `d` off its own (m; 0 past
    /// its sides): where that ray meets the straight edge between two of its
    /// corners.
    fn reach(&self, d: f32) -> f32 {
        let (a, keys) = (d.abs(), &self.sides[usize::from(d < 0.0)]);
        let mut prev = [0.0, self.len];
        for k in keys {
            if a <= k[0] {
                let (p, q) = (polar(prev[0], prev[1]), polar(k[0], k[1]));
                let (e, dir) = (sub2(q, p), polar(a, 1.0));
                let den = dir[0] * e[1] - dir[1] * e[0];
                return if den.abs() < 1e-9 {
                    prev[1].min(k[1])
                } else {
                    ((p[0] * e[1] - p[1] * e[0]) / den).max(0.0)
                };
            }
            prev = *k;
        }
        0.0
    }
}

/// A leaf's outline before anything tore it: its lobes, and the round heel
/// behind the stalk end.
struct Shape {
    lobes: Vec<Lobe>,
    heel: f32,
    /// The main lobe's length (m): the leaf's size.
    scale: f32,
}

impl Shape {
    /// How far the leaf reaches along heading `phi` (m), and which lobe
    /// reaches furthest there (the lobes' count: the heel).
    fn radius(&self, phi: f32) -> (f32, usize) {
        let mut best = (self.heel, self.lobes.len());
        for (i, l) in self.lobes.iter().enumerate() {
            let r = l.reach(wrap(phi - l.axis));
            if r > best.0 {
                best = (r, i);
            }
        }
        best
    }
}

/// A maple leaf's five lobes: the main one, a pair beside it and a small
/// pair behind, each with its own heading, length and teeth.
fn shape(class: &Class, scale: f32, rng: &mut Rng) -> Shape {
    let spread = rng.range(0.86, 1.0);
    let low = rng.range(1.85, 2.05);
    let plan = [
        (0.0, rng.range(0.95, 1.08), 1.0),
        (spread + rng.range(-0.05, 0.05), rng.range(0.78, 0.9), 1.0),
        (-spread + rng.range(-0.05, 0.05), rng.range(0.78, 0.9), 1.0),
        (low + rng.range(-0.06, 0.06), rng.range(0.42, 0.56), 0.9),
        (-low + rng.range(-0.06, 0.06), rng.range(0.42, 0.56), 0.9),
    ];
    let lobes = plan
        .iter()
        .map(|&(axis, len, wide)| {
            let len = len * scale;
            let side = |rng: &mut Rng| -> Vec<P2> {
                let mut last = 0.0f32;
                class
                    .saw
                    .iter()
                    .map(|&(a, b, _)| {
                        let (x, y) = (
                            (a + rng.range(-0.025, 0.025)) * len,
                            b * wide * rng.range(0.85, 1.2) * len,
                        );
                        let ang = y.atan2(x).max(last + 0.012);
                        last = ang;
                        [ang, x.hypot(y)]
                    })
                    .collect()
            };
            let sides = [side(rng), side(rng)];
            Lobe {
                axis,
                len,
                curl: 0.0,
                sides,
            }
        })
        .collect();
    Shape {
        lobes,
        heel: 0.14 * scale,
        scale,
    }
}

/// One corner of a leaf's edge: its heading and distance from the stalk end,
/// the lobe it belongs to (the lobes' count: the heel), and whether it is a
/// lobe's tip or the point of a tooth.
#[derive(Debug, Clone, Copy)]
struct Rim {
    phi: f32,
    r: f32,
    lobe: usize,
    tip: bool,
    tooth: bool,
}

/// The leaf's edge, corner by corner round it: every lobe's corners that no
/// other lobe covers, the bottom of each sinus between two lobes, and
/// `bites` stretches torn short.
fn edge(shape: &Shape, saw: &Side, bites: usize, rng: &mut Rng) -> Vec<Rim> {
    let mut rim: Vec<Rim> = Vec::new();
    let heel = shape.lobes.len();
    for (i, l) in shape.lobes.iter().enumerate() {
        rim.push(Rim {
            phi: wrap(l.axis),
            r: l.len,
            lobe: i,
            tip: true,
            tooth: false,
        });
        for (s, keys) in l.sides.iter().enumerate() {
            for (k, key) in keys.iter().enumerate() {
                let phi = wrap(l.axis + if s == 0 { key[0] } else { -key[0] });
                let (r, owner) = shape.radius(phi);
                if owner == i || key[1] >= r - 1e-5 {
                    rim.push(Rim {
                        phi,
                        r: key[1].max(r),
                        lobe: i,
                        tip: false,
                        tooth: saw.get(k).is_some_and(|c| c.2),
                    });
                }
            }
        }
    }
    // The heel, where no lobe reaches.
    for m in 0..14 {
        let phi = wrap(-PI + (m as f32 + 0.5) * TAU / 14.0);
        let (r, owner) = shape.radius(phi);
        if owner == heel {
            rim.push(Rim {
                phi,
                r,
                lobe: heel,
                tip: false,
                tooth: false,
            });
        }
    }
    rim.sort_by(|a, b| a.phi.total_cmp(&b.phi));
    rim.dedup_by(|b, a| (b.phi - a.phi).abs() < 0.004);
    // The bottom of each sinus: where one lobe's edge gives way to the next.
    let n = rim.len();
    let mut more = Vec::new();
    for i in 0..n {
        let (a, b) = (rim[i], rim[(i + 1) % n]);
        if a.lobe == b.lobe {
            continue;
        }
        let (mut lo, mut hi) = (a.phi, if b.phi > a.phi { b.phi } else { b.phi + TAU });
        for _ in 0..14 {
            let mid = 0.5 * (lo + hi);
            if shape.radius(wrap(mid)).1 == a.lobe {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let phi = wrap(0.5 * (lo + hi));
        let (r, owner) = shape.radius(phi);
        more.push(Rim {
            phi,
            r,
            lobe: owner,
            tip: false,
            tooth: false,
        });
    }
    rim.extend(more);
    rim.sort_by(|a, b| a.phi.total_cmp(&b.phi));
    rim.dedup_by(|b, a| (b.phi - a.phi).abs() < 0.002);
    // Bites: a stretch of the edge torn short, raggedly.
    for _ in 0..bites {
        let (c, half) = (rng.range(-PI, PI), rng.range(0.1, 0.28));
        for p in rim
            .iter_mut()
            .filter(|p| p.lobe != heel && wrap(p.phi - c).abs() < half)
        {
            p.r *= rng.range(0.55, 0.9);
        }
    }
    rim
}

/// A leaf as it grew, before it fell: its outline, where it lies in plan and
/// how it dried.
struct Grown {
    class: usize,
    shape: Shape,
    rim: Vec<Rim>,
    /// Its stalk end in plan and its heading (radians from +x towards +z).
    base: P2,
    turn: f32,
    /// How far the blade bulges between its main veins, its margin's wave
    /// (height, waves round the leaf, where they start) and its ripple (m).
    bulge: f32,
    wave: [f32; 3],
    ripple: f32,
    /// Its tone, and its stalk's length (m).
    tone: Tone,
    stalk: f32,
    /// It lies under the others.
    under: bool,
    key: u32,
}

impl Grown {
    /// The leaf's own plan point `q` in the patch's plan.
    fn plan(&self, q: P2) -> P2 {
        let p = spin(q, self.turn);
        [self.base[0] + p[0], self.base[1] + p[1]]
    }

    /// How far the dried blade stands off the flat at its own plan point `q`
    /// (m): its lobes' curl, the fold along each main vein, the margin's
    /// wave and the blade's ripple.
    fn rise(&self, q: P2) -> f32 {
        let rho = q[0].hypot(q[1]);
        if rho < 1e-6 {
            return 0.0;
        }
        let phi = q[1].atan2(q[0]);
        let t = (rho / self.shape.radius(phi).0.max(1e-5)).min(1.0);
        // The stalk lies in a fold of its own.
        let (mut lift, mut sum, mut fold) = (0.0, 0.0, (-(wrap(phi - PI) / 0.3).powi(2)).exp());
        for l in &self.shape.lobes {
            let d = wrap(phi - l.axis);
            let w = (-(d / 0.45).powi(2)).exp();
            lift += w * l.curl;
            sum += w;
            fold = fold.max((-(d / 0.15).powi(2)).exp());
        }
        let s = self.shape.scale;
        lift / f32::max(sum, 1e-3) * t.powf(2.6)
            + self.bulge * t * (1.0 - fold)
            + self.wave[0] * t * t * (self.wave[1] * phi + self.wave[2]).sin()
            + self.ripple
                * t
                * (value2(q[0] / s * 2.5 + 11.0, q[1] / s * 2.5 + 11.0, self.key) - 0.5)
    }
}

/// Where a leaf lies: the middle of its blade in plan, its size and heading.
#[derive(Debug, Clone, Copy)]
struct Spot {
    at: P2,
    class: usize,
    turn: f32,
    under: bool,
}

/// Where every leaf lies, in the order they fell: over half of the small
/// and middling ones first, then the big ones, then the rest.
fn layout(job: &Job) -> Vec<Spot> {
    let mut rng = Rng(hash(job.seed ^ 0x001e_af00));
    let mut spots: [Vec<P2>; 3] = Default::default();
    for (c, class) in CLASSES.iter().enumerate() {
        let want = (class.count as f32 * job.cover * job.density.sqrt()).round() as usize;
        let mut tries = 0;
        while spots[c].len() < want && tries < want * 90 {
            tries += 1;
            let p = [rng.range(-1.2, 1.2) * RADIUS, rng.range(-1.2, 1.2) * RADIUS];
            if out(p, job.seed) > class.reach
                || spots[c]
                    .iter()
                    .any(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < class.apart)
            {
                continue;
            }
            spots[c].push(p);
        }
    }
    let mut order: Vec<(usize, P2, bool)> = Vec::new();
    let cut = |v: &Vec<P2>| v.len() * 55 / 100;
    let (mid, small) = (cut(&spots[1]), cut(&spots[2]));
    for i in 0..mid.max(small) {
        order.extend(spots[2].get(i).filter(|_| i < small).map(|p| (2, *p, true)));
        order.extend(spots[1].get(i).filter(|_| i < mid).map(|p| (1, *p, true)));
    }
    order.extend(spots[0].iter().map(|p| (0, *p, false)));
    for i in 0..spots[1].len().max(spots[2].len()) {
        order.extend(spots[1].get(i).filter(|_| i >= mid).map(|p| (1, *p, false)));
        order.extend(
            spots[2]
                .get(i)
                .filter(|_| i >= small)
                .map(|p| (2, *p, false)),
        );
    }
    order
        .into_iter()
        .map(|(class, at, under)| Spot {
            at,
            class,
            turn: rng.range(0.0, TAU),
            under,
        })
        .collect()
}

/// Leaf `k` of the patch as it grew and dried.
fn grow(spot: &Spot, k: usize, job: &Job) -> Grown {
    let key = hash(job.seed ^ 0x51ed ^ (k as u32 + 1).wrapping_mul(0x9e37_79b9));
    let mut rng = Rng(key);
    let class = &CLASSES[spot.class];
    let scale = rng.range(class.scale.0, class.scale.1);
    let mut shape = shape(class, scale, &mut rng);
    for l in &mut shape.lobes {
        // A leaf under the others was pressed flat; on top a lobe in five
        // curls a good way up.
        l.curl = job.curl
            * scale
            * if spot.under {
                rng.range(0.01, 0.04)
            } else if rng.chance(0.12) {
                rng.range(0.16, 0.3)
            } else {
                rng.range(0.02, 0.09)
            };
    }
    let bites = usize::from(rng.chance(0.4)) + usize::from(rng.chance(0.15));
    let rim = edge(&shape, class.saw, bites, &mut rng);
    let pick = rng.unit() + if spot.under { 0.12 } else { 0.0 };
    let tone = if pick < 0.2 {
        Tone::LeafC
    } else if pick < 0.52 {
        Tone::Leaf
    } else if pick < 0.67 {
        Tone::LeafD
    } else if pick < 0.9 {
        Tone::LeafB
    } else {
        Tone::LeafE
    };
    Grown {
        class: spot.class,
        base: along(spot.at, polar(spot.turn, 1.0), -0.3 * scale),
        turn: spot.turn,
        bulge: scale * rng.range(0.018, 0.04),
        wave: [
            scale * rng.range(0.01, 0.03),
            (5.0 + (rng.unit() * 5.0).floor()).min(9.0),
            rng.range(0.0, TAU),
        ],
        ripple: scale * 0.02,
        tone,
        stalk: scale * rng.range(0.28, 0.5),
        under: spot.under,
        key,
        shape,
        rim,
    }
}

/// Every leaf's outline in plan (x, z), corner by corner, in the order the
/// leaves fell: for a game that wants to know where the litter lies.
pub fn outlines(seed: u32, density: f32) -> Vec<Vec<P2>> {
    let job = Job {
        seed,
        density: density.clamp(0.25, 1.0),
        curl: 1.0,
        cover: 1.0,
        pen: 1.0,
    };
    layout(&job)
        .iter()
        .enumerate()
        .map(|(k, s)| grow(s, k, &job))
        .map(|g| g.rim.iter().map(|r| g.plan(polar(r.phi, r.r))).collect())
        .collect()
}

/// A grown leaf where it came to rest: on the plane `y = a + b (x - base.x)
/// + c (z - base.z)`.
struct Leaf<'a> {
    g: &'a Grown,
    plane: [f32; 3],
}

impl Leaf<'_> {
    /// The blade at the leaf's own plan point `q`.
    fn at(&self, q: P2) -> V3 {
        let p = self.g.plan(q);
        up(
            p,
            self.plane[0]
                + self.plane[1] * (p[0] - self.g.base[0])
                + self.plane[2] * (p[1] - self.g.base[1])
                + self.g.rise(q),
        )
    }
}

/// The plane a stiff leaf comes to rest on: the best fit to what lies under
/// it, no steeper than it would stay, raised until it clears all of it.
fn rest(g: &Grown, stack: &Stack) -> [f32; 3] {
    let mut at: Vec<P2> = vec![[0.0, 0.0]];
    let n = g.shape.lobes.len();
    for (i, l) in g.shape.lobes.iter().enumerate() {
        at.extend([0.35, 0.7, 0.98].map(|f| polar(l.axis, l.len * f)));
        let next = &g.shape.lobes[(i + 1) % n];
        at.push(polar(
            l.axis + 0.5 * wrap(next.axis - l.axis),
            0.3 * g.shape.scale,
        ));
    }
    // What the flat leaf must clear at each point: the stack, less the
    // blade's own rise there.
    let pts: Vec<(P2, f32)> = at
        .iter()
        .map(|q| {
            let p = g.plan(*q);
            (
                [p[0] - g.base[0], p[1] - g.base[1]],
                stack.at(p) - g.rise(*q),
            )
        })
        .collect();
    let k = 1.0 / pts.len() as f32;
    let mean = pts.iter().fold([0.0f32; 3], |m, (p, h)| {
        [m[0] + p[0] * k, m[1] + p[1] * k, m[2] + h * k]
    });
    let (mut sxx, mut sxz, mut szz, mut sxh, mut szh) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (p, h) in &pts {
        let (x, z, h) = (p[0] - mean[0], p[1] - mean[1], h - mean[2]);
        sxx += x * x;
        sxz += x * z;
        szz += z * z;
        sxh += x * h;
        szh += z * h;
    }
    let det = sxx * szz - sxz * sxz;
    let (b, c) = if det.abs() < 1e-10 {
        (0.0, 0.0)
    } else {
        (
            ((sxh * szz - szh * sxz) / det).clamp(-0.1, 0.1),
            ((szh * sxx - sxh * sxz) / det).clamp(-0.1, 0.1),
        )
    };
    let a = mean[2] - b * mean[0] - c * mean[1];
    let clear = 0.001 + 0.012 * g.shape.scale;
    let short = pts
        .iter()
        .map(|(p, h)| h + clear - (a + b * p[0] + c * p[1]))
        .fold(f32::MIN, f32::max);
    [a + short, b, c]
}

/// A leaf's blade as a mesh: its corners in the leaf's own plan and in the
/// patch, their normals, and its triangles with their tones.
struct Sheet {
    flat: Vec<P2>,
    pts: Vec<V3>,
    nrm: Vec<V3>,
    tris: Vec<([usize; 3], Tone)>,
}

impl Sheet {
    /// The blade under the leaf's own plan point `q`: the point on it and
    /// its normal there. None: `q` lies off the blade.
    fn on(&self, q: P2) -> Option<(V3, V3)> {
        for (t, _) in &self.tris {
            let [a, b, c] = t.map(|i| self.flat[i]);
            if (q[0] < a[0] && q[0] < b[0] && q[0] < c[0])
                || (q[0] > a[0] && q[0] > b[0] && q[0] > c[0])
                || (q[1] < a[1] && q[1] < b[1] && q[1] < c[1])
                || (q[1] > a[1] && q[1] > b[1] && q[1] > c[1])
            {
                continue;
            }
            let d = (b[1] - c[1]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[1] - c[1]);
            if d.abs() < 1e-14 {
                continue;
            }
            let u = ((b[1] - c[1]) * (q[0] - c[0]) + (c[0] - b[0]) * (q[1] - c[1])) / d;
            let v = ((c[1] - a[1]) * (q[0] - c[0]) + (a[0] - c[0]) * (q[1] - c[1])) / d;
            let w = 1.0 - u - v;
            if u < -1e-4 || v < -1e-4 || w < -1e-4 {
                continue;
            }
            let mix = |k: &Vec<V3>| add(add(mul(k[t[0]], u), mul(k[t[1]], v)), mul(k[t[2]], w));
            return Some((mix(&self.pts), norm(mix(&self.nrm))));
        }
        None
    }
}

/// The leaf's blade: a fan of rings from the stalk end out to the edge, the
/// last ring the ink line round it and the one before, on a leaf that has
/// it, the pale line where the edge faces the light.
fn sheet(leaf: &Leaf, class: &Class) -> Sheet {
    let g = leaf.g;
    let m = g.rim.len();
    let edge: Vec<P2> = g.rim.iter().map(|r| polar(r.phi, r.r)).collect();
    // Each corner's way in, and how square to its two sides that way lies.
    let inward: Vec<(P2, f32)> = (0..m)
        .map(|j| {
            let (a, b, c) = (edge[(j + m - 1) % m], edge[j], edge[(j + 1) % m]);
            let (n1, n2) = (left(unit2(sub2(b, a))), left(unit2(sub2(c, b))));
            let n = unit2([n1[0] + n2[0], n1[1] + n2[1]]);
            (n, dot2(n, n1).max(0.45))
        })
        .collect();
    let inset = |j: usize, w: f32| -> P2 {
        along(
            edge[j],
            inward[j].0,
            (w / inward[j].1).min(0.35 * g.rim[j].r),
        )
    };
    let pale = if class.pale { PALE_RIM } else { 0.0 };
    let inner: Vec<P2> = (0..m).map(|j| inset(j, INK_RIM + pale)).collect();
    let mut flat: Vec<P2> = vec![[0.0, 0.0]];
    for t in class.levels {
        flat.extend(inner.iter().map(|q| [q[0] * t, q[1] * t]));
    }
    if class.pale {
        flat.extend((0..m).map(|j| inset(j, INK_RIM)));
    }
    flat.extend(edge.iter().copied());
    let rows = class.levels.len() + usize::from(class.pale) + 1;
    let pts: Vec<V3> = flat.iter().map(|q| leaf.at(*q)).collect();
    let at = |row: usize, j: usize| 1 + row * m + j % m;
    let light = key();
    let mut tris: Vec<([usize; 3], Tone)> = Vec::with_capacity(m * (2 * rows - 1));
    for j in 0..m {
        tris.push(([0, at(0, j), at(0, j + 1)], g.tone));
        for row in 0..rows - 1 {
            let (a, b, c, d) = (
                at(row, j),
                at(row + 1, j),
                at(row + 1, j + 1),
                at(row, j + 1),
            );
            let tone = if row + 2 == rows {
                Tone::Ink
            } else if class.pale && row + 3 == rows {
                // The pale line: where the edge looks at the light.
                let e = unit2(sub2(edge[(j + 1) % m], edge[j]));
                let lit = dot2(spin([e[1], -e[0]], g.turn), light) > 0.15
                    && value2(g.rim[j].phi * 2.3 + 31.0, 0.5, g.key ^ 0x78) > 0.22;
                if lit { Tone::Pale } else { g.tone }
            } else {
                g.tone
            };
            tris.push(([a, b, c], tone));
            tris.push(([a, c, d], tone));
        }
    }
    // Smooth normals: each corner's from the faces round it, the blade's
    // top side up.
    let mut nrm = vec![[0.0f32; 3]; pts.len()];
    for (t, _) in &tris {
        let f = cross(sub(pts[t[1]], pts[t[0]]), sub(pts[t[2]], pts[t[0]]));
        let f = if f[1] < 0.0 { mul(f, -1.0) } else { f };
        for i in t {
            nrm[*i] = add(nrm[*i], f);
        }
    }
    let nrm = nrm.into_iter().map(norm).collect();
    Sheet {
        flat,
        pts,
        nrm,
        tris,
    }
}

/// A pen stroke on a leaf from its own plan point `a` to `b`: a ribbon as
/// wide as `wide` (at `a`, at `b`), standing `rise.0` off the blade, with a
/// corner every `rise.1` (m). It stops where the blade does.
fn stroke(bin: &mut Bin, sheet: &Sheet, a: P2, b: P2, wide: (f32, f32), rise: (f32, f32)) {
    let d = sub2(b, a);
    let n = ((d[0].hypot(d[1]) / rise.1).ceil() as usize).max(1);
    let mut last: Option<(V3, V3, f32)> = None;
    for i in 0..=n {
        let s = i as f32 / n as f32;
        let Some((p, nrm)) = sheet.on(along(a, d, s)) else {
            break;
        };
        let here = (add(p, mul(nrm, rise.0)), nrm, lerp(wide.0, wide.1, s));
        if let Some(prev) = last {
            let dir = sub(here.0, prev.0);
            let (sa, sb) = (
                mul(norm(cross(prev.1, dir)), 0.5 * prev.2),
                mul(norm(cross(here.1, dir)), 0.5 * here.2),
            );
            let q = [
                add(prev.0, sa),
                add(here.0, sb),
                sub(here.0, sb),
                sub(prev.0, sa),
            ];
            bin.round([q[0], q[1], q[2]], [prev.1, here.1, here.1]);
            bin.round([q[0], q[2], q[3]], [prev.1, here.1, prev.1]);
        }
        last = Some(here);
    }
}

/// A blot on a leaf at its own plan point `q`: a ragged patch about `r`
/// across with `sides` corners, `rise` off the blade.
fn blot(bin: &mut Bin, sheet: &Sheet, q: P2, r: f32, sides: usize, rise: f32, rng: &mut Rng) {
    let Some((p, n)) = sheet.on(q) else { return };
    let c = add(p, mul(n, rise));
    let u = norm(cross(
        n,
        if n[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 0.0, 1.0]
        },
    ));
    let v = cross(n, u);
    let turn = rng.range(0.0, TAU);
    let ring: Vec<V3> = (0..sides)
        .map(|i| {
            let (s, co) = (turn + TAU * i as f32 / sides as f32).sin_cos();
            let w = r * rng.range(0.55, 1.25);
            add(c, add(mul(u, co * w), mul(v, s * w)))
        })
        .collect();
    for i in 0..sides {
        bin.round([c, ring[i], ring[(i + 1) % sides]], [n, n, n]);
    }
}

/// The pen work on a leaf: its veins, the ink beside them, veinlets, rot
/// and hatching.
fn pen(bins: &mut Bins, sheet: &Sheet, g: &Grown, job: &Job, rng: &mut Rng) {
    let class = &CLASSES[g.class];
    let s = g.shape.scale;
    let light = key();
    let fine = !g.under && job.pen > 0.0;
    let share = |n: usize| (n as f32 * job.pen * job.density).round() as usize;
    for (i, l) in g.shape.lobes.iter().enumerate() {
        // The lobe's tip as the edge left it (a bite may have taken it).
        let tip = g
            .rim
            .iter()
            .find(|r| r.tip && r.lobe == i)
            .map_or(l.len * 0.6, |r| r.r);
        let dir = polar(l.axis, 1.0);
        let small = if i >= 3 { 0.7 } else { 1.0 };
        let (w0, w1) = (class.vein.0 * small, class.vein.1);
        stroke(
            &mut bins[Tone::Pale as usize],
            sheet,
            [0.0, 0.0],
            polar(l.axis, tip * 0.97),
            (w0, w1),
            (VEIN_UP, 0.014),
        );
        // The shaded side of the lobe: the one turned from the light.
        let shade = if dot2(spin(left(dir), g.turn), light) < 0.0 {
            1.0
        } else {
            -1.0
        };
        if class.twin && fine {
            let off = mul2(left(dir), shade * (0.5 * w0 + 0.000_45));
            stroke(
                &mut bins[Tone::Ink as usize],
                sheet,
                along(off, dir, 0.08 * tip),
                along(off, dir, tip * 0.9),
                (0.000_55, 0.000_3),
                (TWIN_UP, 0.014),
            );
        }
        if g.under {
            continue;
        }
        // A side vein out to each tooth.
        for r in g.rim.iter().filter(|r| r.tooth && r.lobe == i) {
            let point = polar(r.phi, r.r);
            let from = mul2(
                dir,
                (dot2(point, dir) - 0.22 * l.len).clamp(0.08 * l.len, 0.9 * l.len),
            );
            stroke(
                &mut bins[Tone::Pale as usize],
                sheet,
                from,
                along(from, sub2(point, from), 0.94),
                (w0 * 0.45, 0.000_3),
                (VEIN_UP, 0.011),
            );
        }
        // Finer veins between them.
        for e in 0..class.extra {
            for side in [-1.0f32, 1.0] {
                let f =
                    (e as f32 + 1.0) / (class.extra as f32 + 1.0) * 0.8 + rng.range(-0.06, 0.06);
                let from = mul2(dir, f * l.len);
                let to = along(
                    from,
                    spin(dir, side * rng.range(0.65, 0.9)),
                    0.2 * l.len * (1.05 - f),
                );
                stroke(
                    &mut bins[Tone::Pale as usize],
                    sheet,
                    from,
                    to,
                    (w0 * 0.3, 0.000_25),
                    (VEIN_UP, 0.012),
                );
            }
        }
        // Hatching on the three big lobes' shaded halves.
        if fine && i < 3 {
            let n = share(class.hatch);
            for h in 0..n {
                let f = 0.24 + 0.58 * (h as f32 + rng.unit()) / n as f32;
                let from = along(
                    mul2(dir, f * l.len),
                    left(dir),
                    shade * (0.012 + 0.03 * rng.unit()) * s / 0.2,
                );
                let to = along(
                    from,
                    spin(dir, shade * 0.55),
                    0.075 * l.len * rng.range(0.7, 1.3),
                );
                stroke(
                    &mut bins[Tone::Ink as usize],
                    sheet,
                    from,
                    to,
                    (0.000_5, 0.000_3),
                    (HAIR_UP, 0.008),
                );
            }
        }
    }
    // A point somewhere on the blade.
    let any = |rng: &mut Rng, lo: f32, hi: f32| -> P2 {
        let phi = rng.range(-PI, PI);
        polar(phi, g.shape.radius(phi).0 * rng.range(lo, hi))
    };
    if fine {
        // Veinlets: hair-fine ink between the veins.
        for _ in 0..share(class.veinlets) {
            let from = any(rng, 0.2, 0.9);
            let to = along(
                from,
                polar(rng.range(0.0, TAU), 1.0),
                rng.range(0.005, 0.012) * s / 0.2,
            );
            stroke(
                &mut bins[Tone::Ink as usize],
                sheet,
                from,
                to,
                (0.000_45, 0.000_3),
                (HAIR_UP, 0.02),
            );
        }
        for _ in 0..share(class.specks) {
            let q = any(rng, 0.15, 0.95);
            blot(
                &mut bins[Tone::Ink as usize],
                sheet,
                q,
                rng.range(0.000_6, 0.001_1),
                4,
                ROT_UP,
                rng,
            );
        }
    }
    // Rot: blots of ink, gathered round one spot, and a pale one or two.
    let (heart, n) = (
        any(rng, 0.3, 0.7),
        if g.under {
            class.blots / 2
        } else {
            class.blots
        },
    );
    for k in 0..n {
        let q = if k % 3 == 0 {
            any(rng, 0.2, 0.9)
        } else {
            along(
                heart,
                polar(rng.range(0.0, TAU), 1.0),
                rng.range(0.0, 0.3) * s,
            )
        };
        let tone = if k % 5 == 4 { Tone::Pale } else { Tone::Ink };
        blot(
            &mut bins[tone as usize],
            sheet,
            q,
            rng.range(0.001_3, 0.004) * (s / 0.2).sqrt(),
            6,
            ROT_UP,
            rng,
        );
    }
}

fn mul2(a: P2, k: f32) -> P2 {
    [a[0] * k, a[1] * k]
}

/// A tube along `path`, `rad` wide at each point, with `sides` sides,
/// shaded round.
fn tube(bin: &mut Bin, path: &[V3], rad: &[f32], sides: usize) {
    let n = path.len().min(rad.len());
    if n < 2 {
        return;
    }
    let rings: Vec<Vec<(V3, V3)>> = (0..n)
        .map(|i| {
            let t = norm(sub(path[(i + 1).min(n - 1)], path[i.saturating_sub(1)]));
            let u = norm(cross(
                t,
                if t[1].abs() > 0.92 {
                    [1.0, 0.0, 0.0]
                } else {
                    UP
                },
            ));
            let v = cross(t, u);
            (0..sides)
                .map(|k| {
                    let (s, c) = (TAU * k as f32 / sides as f32).sin_cos();
                    let d = add(mul(u, c), mul(v, s));
                    (add(path[i], mul(d, rad[i])), d)
                })
                .collect()
        })
        .collect();
    for i in 0..n - 1 {
        for k in 0..sides {
            let j = (k + 1) % sides;
            let (a, b, c, d) = (rings[i][k], rings[i + 1][k], rings[i + 1][j], rings[i][j]);
            bin.round([a.0, b.0, c.0], [a.1, b.1, c.1]);
            bin.round([a.0, c.0, d.0], [a.1, c.1, d.1]);
        }
    }
}

/// A leaf, fallen: it comes to rest on the stack, its blade, stalk and pen
/// work are drawn, and the stack rises under it.
fn leaf(bins: &mut Bins, stack: &mut Stack, g: &Grown, job: &Job) {
    let class = &CLASSES[g.class];
    if g.rim.len() < 8 {
        return;
    }
    let leaf = Leaf {
        g,
        plane: rest(g, stack),
    };
    let sheet = sheet(&leaf, class);
    for (t, tone) in &sheet.tris {
        bins[*tone as usize].round(t.map(|i| sheet.pts[i]), t.map(|i| sheet.nrm[i]));
    }
    // The stalk: out behind the blade along its fold, lifting a little.
    let (r, steps) = (0.000_9 + 0.002 * g.shape.scale, 5);
    let path: Vec<V3> = (0..=steps)
        .map(|i| {
            let f = i as f32 / steps as f32;
            let q = [
                -(0.02 * g.shape.scale + f * g.stalk),
                0.12 * g.stalk * f * f * if g.key & 1 == 0 { 1.0 } else { -1.0 },
            ];
            add(leaf.at(q), [0.0, r + 0.000_6 + 0.01 * f * f, 0.0])
        })
        .collect();
    let rad: Vec<f32> = (0..=steps)
        .map(|i| r * (1.0 - 0.25 * i as f32 / steps as f32))
        .collect();
    tube(&mut bins[Tone::Pale as usize], &path, &rad, 4);
    let mut rng = Rng(hash(g.key ^ 0x0000_9e17));
    pen(bins, &sheet, g, job, &mut rng);
    // The stack rises to the blade (its corners, and points across each
    // face), but no higher than a little over the plane it lies on: a curled
    // lobe holds nothing up.
    for (t, _) in &sheet.tris {
        let [a, b, c] = t.map(|i| sheet.pts[i]);
        for (u, v) in [
            (1.0, 0.0),
            (0.0, 1.0),
            (0.0, 0.0),
            (0.5, 0.5),
            (0.5, 0.0),
            (0.0, 0.5),
            (0.34, 0.33),
            (0.6, 0.2),
            (0.2, 0.6),
            (0.2, 0.2),
        ] {
            let p = add(add(mul(a, u), mul(b, v)), mul(c, 1.0 - u - v));
            let flat = leaf.plane[0]
                + leaf.plane[1] * (p[0] - g.base[0])
                + leaf.plane[2] * (p[2] - g.base[1]);
            stack.raise([p[0], p[1].min(flat + 0.004), p[2]]);
        }
    }
}

/// A lump at `c`: a faceted stone or clod about `r` across, `tall` of that
/// high, its foot sunk under `c`.
fn lump(bin: &mut Bin, c: V3, r: f32, tall: f32, rng: &mut Rng) {
    let sides = if r > 0.007 { 6 } else { 5 };
    let turn = rng.range(0.0, TAU);
    let ring = |rng: &mut Rng, wide: f32, y: f32, half: f32| -> Vec<V3> {
        (0..sides)
            .map(|i| {
                let (s, co) = (turn + TAU * (i as f32 + half) / sides as f32).sin_cos();
                let w = r * wide * rng.range(0.78, 1.15);
                [
                    c[0] + co * w,
                    c[1] + r * y * rng.range(0.7, 1.2),
                    c[2] + s * w,
                ]
            })
            .collect()
    };
    let (high, low) = (ring(rng, 0.8, 0.45 * tall, 0.0), ring(rng, 1.0, -0.45, 0.5));
    let top = add(
        c,
        [
            r * rng.range(-0.2, 0.2),
            r * tall * rng.range(0.8, 1.05),
            r * rng.range(-0.2, 0.2),
        ],
    );
    for i in 0..sides {
        let j = (i + 1) % sides;
        bin.tri(
            [top, high[i], high[j]],
            sub(mul(add(high[i], high[j]), 0.5), sub(c, [0.0, r, 0.0])),
        );
        bin.tri([high[i], low[i], high[j]], sub(low[i], c));
        bin.tri([high[j], low[i], low[j]], sub(low[j], c));
    }
}

/// The clods along the bed's rim and the pebbles on the soil and beside it:
/// only where no leaf covers them.
fn crumbs(bins: &mut Bins, stack: &Stack, job: &Job) {
    let mut rng = Rng(hash(job.seed ^ 0x000c_0b1e));
    let clods = (150.0 * job.density) as usize;
    for i in 0..clods {
        let th = TAU * (i as f32 + rng.unit()) / clods as f32;
        let (t, r) = (rng.range(0.9, 1.01), rng.range(0.006, 0.016));
        let p = polar(th, rim(th, job.seed) * t);
        let y = ground(p, job.seed);
        if stack.here(p) > y + 0.004 {
            continue;
        }
        let tone =
            [Tone::Soil, Tone::SoilB, Tone::SoilC, Tone::Crumb][(rng.unit() * 4.0) as usize % 4];
        lump(
            &mut bins[tone as usize],
            up(p, y - 0.1 * r),
            r,
            0.8,
            &mut rng,
        );
    }
    let mut laid: Vec<(P2, f32)> = Vec::new();
    for _ in 0..((2600.0 * job.density) as usize) {
        let p = [rng.range(-1.2, 1.2) * RADIUS, rng.range(-1.2, 1.2) * RADIUS];
        let (t, r) = (out(p, job.seed), rng.range(0.002_6, 0.008));
        let y = ground(p, job.seed);
        if t > 1.07
            || (t > 1.0 && rng.chance(0.6))
            || stack.here(p) > y + 0.003
            || laid
                .iter()
                .any(|(c, s)| (c[0] - p[0]).hypot(c[1] - p[1]) < (r + s) * 0.9)
        {
            continue;
        }
        laid.push((p, r));
        let pick = rng.unit();
        let tone = if pick < 0.42 {
            Tone::Crumb
        } else if pick < 0.62 {
            Tone::CrumbB
        } else if pick < 0.84 {
            Tone::SoilC
        } else {
            Tone::Soil
        };
        lump(
            &mut bins[tone as usize],
            up(p, y + 0.15 * r),
            r,
            0.75,
            &mut rng,
        );
    }
}

/// A twig: its two ends in the patch's own frame ([`place`]), and how thick
/// it is at its snapped end (m).
type Twig = ((f32, f32), (f32, f32), f32);

/// The twigs.
const TWIGS: [Twig; 6] = [
    ((-0.31, 0.26), (-0.01, 0.62), 0.005),
    ((-0.27, -0.21), (0.0, -0.08), 0.004_6),
    ((0.3, -0.12), (0.56, -0.36), 0.004_4),
    ((0.31, 0.21), (0.45, 0.12), 0.003_4),
    ((0.5, 0.7), (0.63, 0.8), 0.003),
    ((-0.63, 0.24), (-0.45, 0.41), 0.003_6),
];

/// The dead twigs: each lies stiff across whatever is under it, bowed a
/// little, with knuckles, a snapped pale end and a stub of a side shoot.
fn twigs(bins: &mut Bins, stack: &Stack, job: &Job) {
    let mut rng = Rng(hash(job.seed ^ 0x0007_1166));
    for (a, b, r0) in TWIGS {
        let jig = |rng: &mut Rng, p: (f32, f32)| {
            place(p.0 + rng.range(-0.03, 0.03), p.1 + rng.range(-0.03, 0.03))
        };
        let (a, b) = (jig(&mut rng, a), jig(&mut rng, b));
        let d = sub2(b, a);
        let (len, side) = (d[0].hypot(d[1]), left(unit2(d)));
        let steps = ((len / 0.016).ceil() as usize).clamp(4, 22);
        let bow = len * rng.range(-0.06, 0.06);
        let knots = [rng.range(0.2, 0.4), rng.range(0.55, 0.8)];
        let plan: Vec<P2> = (0..=steps)
            .map(|i| {
                let f = i as f32 / steps as f32;
                along(
                    along(a, d, f),
                    side,
                    bow * (PI * f).sin() + 0.004 * (value2(f * 5.0, 0.5, job.seed ^ 0x99) - 0.5),
                )
            })
            .collect();
        let rad: Vec<f32> = (0..=steps)
            .map(|i| {
                let f = i as f32 / steps as f32;
                let knot = knots
                    .iter()
                    .map(|k| (-((f - k) / 0.035).powi(2)).exp())
                    .fold(0.0, f32::max);
                r0 * (1.0 - 0.5 * f) * (1.0 + 0.4 * knot)
            })
            .collect();
        // It rests on the two highest things under it.
        let need: Vec<f32> = plan
            .iter()
            .zip(&rad)
            .map(|(p, r)| stack.at(*p) + r)
            .collect();
        let (y0, y1) = (need[0], need[steps]);
        let short = (0..=steps)
            .map(|i| need[i] - lerp(y0, y1, i as f32 / steps as f32))
            .fold(0.0, f32::max);
        let path: Vec<V3> = (0..=steps)
            .map(|i| {
                up(
                    plan[i],
                    lerp(y0, y1, i as f32 / steps as f32) + short + 0.000_5,
                )
            })
            .collect();
        tube(&mut bins[Tone::Twig as usize], &path, &rad, 6);
        // The snapped end, pale, and the thin end closed.
        for (end, next, tone) in [(0, 1, Tone::TwigB), (steps, steps - 1, Tone::Twig)] {
            let t = norm(sub(path[end], path[next]));
            let u = norm(cross(t, UP));
            let v = cross(t, u);
            let ring: Vec<V3> = (0..6)
                .map(|k| {
                    let (s, c) = (TAU * k as f32 / 6.0).sin_cos();
                    add(path[end], mul(add(mul(u, c), mul(v, s)), rad[end]))
                })
                .collect();
            let tipped = add(path[end], mul(t, rad[end] * 0.5));
            for k in 0..6 {
                bins[tone as usize].tri([tipped, ring[k], ring[(k + 1) % 6]], t);
            }
        }
        // A stub of a side shoot at the first knuckle.
        let at = (knots[0] * steps as f32).round() as usize;
        let out = if rng.chance(0.5) { 1.0 } else { -1.0 };
        let (root, reach) = (path[at.min(steps)], len.min(0.2) * rng.range(0.14, 0.24));
        let lean = add(
            add(mul(up(side, 0.0), out * 0.75), mul(up(unit2(d), 0.0), 0.5)),
            [0.0, 0.42, 0.0],
        );
        let shoot: Vec<V3> = (0..4)
            .map(|i| add(root, mul(lean, reach * i as f32 / 3.0)))
            .collect();
        let thin: Vec<f32> = (0..4)
            .map(|i| rad[at.min(steps)] * (0.55 - 0.1 * i as f32))
            .collect();
        tube(&mut bins[Tone::Twig as usize], &shoot, &thin, 5);
        let ring_top = *shoot.last().unwrap_or(&root);
        lump(
            &mut bins[Tone::TwigB as usize],
            ring_top,
            thin[3] * 1.1,
            0.9,
            &mut rng,
        );
    }
}

/// A blade of dry grass from `root`, heading `az` in plan: `len` long and
/// `wide` at its foot, folded along its middle, leaning `lean.0` off upright
/// at the foot and `lean.1` at the tip (radians), in `segs` lengths.
fn blade(bin: &mut Bin, root: V3, az: f32, size: (f32, f32), lean: (f32, f32), segs: usize) {
    let (len, wide) = size;
    let (dir, side) = ([az.cos(), 0.0, az.sin()], [-az.sin(), 0.0, az.cos()]);
    let mut p = root;
    let mut last: Option<(V3, V3, f32)> = None;
    for i in 0..=segs {
        let s = i as f32 / segs as f32;
        let beta = lerp(lean.0, lean.1, s.powf(1.3));
        let t = add(mul(dir, beta.sin()), mul(UP, beta.cos()));
        let n = norm(cross(side, t));
        let here = (p, n, wide * (1.0 - s.powf(1.6)).max(0.03));
        if let Some(prev) = last {
            // Two halves, the middle sunk: the blade's fold.
            let (a, b) = (
                sub(prev.0, mul(prev.1, 0.28 * prev.2)),
                sub(here.0, mul(here.1, 0.28 * here.2)),
            );
            for sign in [-0.5f32, 0.5] {
                let (c, d) = (
                    add(prev.0, mul(side, sign * prev.2)),
                    add(here.0, mul(side, sign * here.2)),
                );
                bin.quad([a, b, d, c], n);
            }
        }
        last = Some(here);
        p = add(p, mul(t, len / segs as f32));
    }
}

/// The tufts of dry grass in the patch's own frame ([`place`]), and how big
/// each is.
const TUFTS: [(f32, f32, f32); 9] = [
    (0.33, 0.82, 1.2),
    (0.72, 0.46, 1.25),
    (-0.55, 0.66, 1.0),
    (-0.18, 0.12, 0.85),
    (-0.84, -0.1, 0.85),
    (0.12, -0.6, 0.95),
    (0.6, -0.3, 0.7),
    (-0.32, -0.72, 0.6),
    (0.86, 0.1, 0.6),
];

/// The dry grass: each tuft a dozen and a half long blades arching out of
/// one root and a ring of short dead ones round it.
fn tufts(bins: &mut Bins, job: &Job) {
    let mut rng = Rng(hash(job.seed ^ 0x0060_a550));
    for (a, b, size) in TUFTS {
        let c = place(a + rng.range(-0.04, 0.04), b + rng.range(-0.04, 0.04));
        let blades = (17.0 * size * job.density).round() as usize;
        for k in 0..blades + 9 {
            let long = k < blades;
            let (az, off) = (
                rng.range(0.0, TAU),
                rng.range(0.0, if long { 0.022 } else { 0.035 }) * size,
            );
            let p = along(c, polar(rng.range(0.0, TAU), 1.0), off);
            let root = up(p, ground(p, job.seed) - 0.002);
            let pick = rng.unit();
            let tone = if pick < 0.5 {
                Tone::Grass
            } else if pick < 0.84 {
                Tone::GrassB
            } else {
                Tone::GrassC
            };
            if long {
                let len = size * rng.range(0.1, 0.24);
                blade(
                    &mut bins[tone as usize],
                    root,
                    az,
                    (len, rng.range(0.005, 0.008_5)),
                    (rng.range(0.03, 0.4), rng.range(0.8, 1.2) + 5.0 * len),
                    6,
                );
            } else {
                blade(
                    &mut bins[tone as usize],
                    root,
                    az,
                    (size * rng.range(0.03, 0.07), rng.range(0.003_5, 0.005)),
                    (rng.range(0.2, 0.8), rng.range(0.6, 1.5)),
                    3,
                );
            }
        }
    }
}

/// Where the budding stems stand in the patch's own frame ([`place`]).
const STEMS: [(f32, f32); 3] = [(-0.46, 0.78), (0.76, 0.4), (-0.02, 0.9)];

/// The budding stems: two or three thin stems together, each standing a
/// little off upright with a row of buds up its top half and one at its tip.
fn stems(bins: &mut Bins, job: &Job) {
    let mut rng = Rng(hash(job.seed ^ 0x0000_b0d5));
    for (a, b) in STEMS {
        let c = place(a + rng.range(-0.03, 0.03), b + rng.range(-0.03, 0.03));
        for _ in 0..2 + usize::from(rng.chance(0.6)) {
            let p = along(c, polar(rng.range(0.0, TAU), 1.0), rng.range(0.0, 0.025));
            let (tall, az, lean) = (
                rng.range(0.12, 0.21),
                rng.range(0.0, TAU),
                rng.range(0.03, 0.16),
            );
            let steps = 8;
            let at = |f: f32| -> V3 {
                add(
                    up(p, ground(p, job.seed) - 0.002 + tall * f),
                    mul(up(polar(az, 1.0), 0.0), tall * lean * f * f),
                )
            };
            let path: Vec<V3> = (0..=steps).map(|i| at(i as f32 / steps as f32)).collect();
            let rad: Vec<f32> = (0..=steps)
                .map(|i| 0.001_7 - 0.000_7 * i as f32 / steps as f32)
                .collect();
            tube(&mut bins[Tone::Twig as usize], &path, &rad, 4);
            // Buds: one a side by turns up the top half, and the tip's.
            let buds = 3 + (rng.unit() * 3.0) as usize;
            for k in 0..=buds {
                let f = if k == buds {
                    1.0
                } else {
                    0.5 + 0.44 * k as f32 / buds as f32
                };
                let out = polar(
                    az + PI * k as f32 + rng.range(-0.5, 0.5),
                    if k == buds { 0.0 } else { 0.004 },
                );
                let r = if k == buds {
                    0.004
                } else {
                    rng.range(0.002_4, 0.003_4)
                };
                lump(
                    &mut bins[Tone::Pale as usize],
                    add(add(at(f), up(out, 0.0)), [0.0, 0.3 * r, 0.0]),
                    r,
                    1.9,
                    &mut rng,
                );
            }
        }
    }
}

/// A tone's paint under `look`. Plant matter is the catalogue's leaf litter
/// as one real leaf: the foliage recipe's single leaf in the tone's flat
/// colour, drawn from both sides, a leaf's underside paler; the recipe's own
/// drawn leaves, veins and dry edge are off, the leaves and veins being
/// real. The rest is the ground recipe's forest floor in the tone's colour,
/// its drawn cover off.
fn paint(tone: Tone, seed: u32, look: &Look) -> Surface {
    let lin = |c: [u8; 3]| -> [f32; 3] {
        std::array::from_fn(|i| (srgb_to_linear(c[i]) * look.gain).clamp(0.0, 1.0))
    };
    let c = lin(PALETTE[tone as usize]);
    let seed = seed ^ (tone as u32 + 1).wrapping_mul(0x9e37);
    if tone.plant() {
        let gloss = look.gloss.clamp(0.0, 1.0);
        let mut s = presets::GROUND_LEAF_LITTER
            .variant(0)
            .extras(0)
            .set_colour(0, c)
            .set_colour(1, c)
            .set_colour(2, if tone.leaf() { lin(UNDER) } else { c })
            .number(0, 0.0)
            .number(1, 1.0)
            .number(2, 0.0)
            .number(3, gloss)
            .number(4, 0.0)
            .number(6, 0.0)
            .number(7, 1.0)
            .number(8, 0.0)
            .number(9, 0.0)
            .seed(seed)
            .scale(1.0)
            .cards();
        s.roughness = lerp(0.72, 0.2, gloss);
        s
    } else {
        let mut s = presets::GROUND_SOIL_FOREST_FLOOR
            .extras(0)
            .set_colour(0, c)
            .set_colour(1, lin(PALETTE[Tone::Crumb as usize]))
            .set_colour(2, lin(PALETTE[Tone::SoilB as usize]))
            .number(0, look.rough)
            .number(2, 0.0)
            .number(3, 0.0)
            .number(5, 0.0)
            .seed(seed)
            .scale(1.0);
        s.roughness = look.rough;
        s
    }
}

/// The leaf litter as a paint for any other mesh (a forest floor, a verge,
/// a yard): the catalogue row as it is, the foliage recipe drawing its own
/// fallen leaves, in the Gothic style's tones. A game lists the `foliage`
/// recipe to draw it.
pub fn surface(seed: u32) -> Surface {
    let lin = |c: [u8; 3]| -> [f32; 3] { std::array::from_fn(|i| srgb_to_linear(c[i])) };
    presets::GROUND_LEAF_LITTER
        .set_colour(0, lin(PALETTE[Tone::Leaf as usize]))
        .set_colour(1, lin(PALETTE[Tone::LeafC as usize]))
        .set_colour(2, lin(PALETTE[Tone::Soil as usize]))
        .seed(seed)
}

/// [`piece`] under a look of your own.
pub fn piece_with(seed: u32, density: f32, look: &Look) -> Vec<Part> {
    let job = Job {
        seed,
        density: density.clamp(0.25, 1.0),
        curl: look.curl.clamp(0.0, 2.0),
        cover: look.cover.clamp(0.0, 1.5),
        pen: look.pen.clamp(0.0, 1.5),
    };
    let mut bins: Bins = Default::default();
    let mut stack = Stack::new(seed);
    bed(&mut bins, &job);
    for (k, spot) in layout(&job).iter().enumerate() {
        leaf(&mut bins, &mut stack, &grow(spot, k, &job), &job);
    }
    twigs(&mut bins, &stack, &job);
    tufts(&mut bins, &job);
    stems(&mut bins, &job);
    crumbs(&mut bins, &stack, &job);
    bins.into_iter()
        .zip(ALL)
        .filter(|(b, _)| !b.mesh.indices.is_empty())
        .map(|(b, t)| Part::surfaced_uv(b.mesh, paint(t, seed, look), b.uvs))
        .collect()
}

/// The patch of leaf litter: standing on y = 0 with its middle at the
/// origin. `density` thins the mesh and the litter (1 = the default, the
/// High tier).
pub fn piece(seed: u32, density: f32) -> Vec<Part> {
    piece_with(seed, density, &Look::DEFAULT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tris(v: &[Part]) -> u32 {
        v.iter().map(|p| p.mesh.triangles()).sum()
    }

    /// Whether plan point `p` lies inside the outline `poly`.
    fn inside(poly: &[P2], p: P2) -> bool {
        let mut hit = false;
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            if (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1])
            {
                hit = !hit;
            }
        }
        hit
    }

    #[test]
    fn the_patch_is_whole_and_within_the_budget() {
        let parts = piece(SEED, 1.0);
        assert_eq!(parts.len(), TONES, "every tone drawn");
        let n = tris(&parts);
        println!("leaf litter triangles: {n}");
        for (p, t) in parts.iter().zip(ALL) {
            println!("  {t:?}: {}", p.mesh.triangles());
        }
        assert!(n > 40_000 && n < 96_000, "triangles {n}");
        for p in &parts {
            assert_eq!(p.uvs.len(), p.mesh.vertices.len(), "a uv for every corner");
            assert!(
                p.mesh
                    .vertices
                    .iter()
                    .all(|v| v.iter().all(|x| x.is_finite()))
            );
            assert!(p.uvs.iter().all(|u| u.iter().all(|x| x.is_finite())));
            assert!(
                p.mesh
                    .indices
                    .iter()
                    .all(|&i| (i as usize) < p.mesh.vertices.len())
            );
            assert!(
                p.mesh.vertices.iter().all(|v| v[0].abs() < REACH
                    && v[2].abs() < REACH
                    && v[1] > -0.01
                    && v[1] < TALL),
                "inside its box"
            );
            assert!(
                p.mesh
                    .vertices
                    .iter()
                    .all(|v| (v[3] * v[3] + v[4] * v[4] + v[5] * v[5] - 1.0).abs() < 1e-3),
                "unit normals"
            );
        }
        // The bed stands on the floor and the litter on the bed.
        let top = |t: Tone| {
            parts[t as usize]
                .mesh
                .vertices
                .iter()
                .map(|v| v[1])
                .fold(f32::MIN, f32::max)
        };
        let low = |t: Tone| {
            parts[t as usize]
                .mesh
                .vertices
                .iter()
                .map(|v| v[1])
                .fold(f32::MAX, f32::min)
        };
        assert!(
            low(Tone::Soil) > -0.012
                && low(Tone::Soil) < 1e-4
                && top(Tone::Soil) > 0.012
                && top(Tone::Soil) < 0.06
        );
        assert!(top(Tone::Leaf) > top(Tone::Soil), "leaves lie on the soil");
        assert!(top(Tone::Grass) > 0.1, "the grass stands up through them");
    }

    #[test]
    fn the_leaves_are_real_maple_leaves_that_cover_the_bed() {
        let leaves = outlines(SEED, 1.0);
        assert!(leaves.len() >= 55, "leaves: {}", leaves.len());
        let job = Job {
            seed: SEED,
            density: 1.0,
            curl: 1.0,
            cover: 1.0,
            pen: 1.0,
        };
        for (k, spot) in layout(&job).iter().enumerate() {
            let g = grow(spot, k, &job);
            // Five lobes round the stalk end, each with a tip on the edge,
            // and saw teeth between them.
            assert_eq!(g.shape.lobes.len(), 5);
            assert_eq!(
                g.rim.iter().filter(|r| r.tip).count(),
                5,
                "leaf {k}: five lobe tips"
            );
            assert!(
                g.rim.iter().filter(|r| r.tooth).count() >= 4,
                "leaf {k}: teeth"
            );
            assert!(g.rim.len() >= 20, "leaf {k}: {} corners", g.rim.len());
            assert!(
                g.rim.windows(2).all(|w| w[0].phi < w[1].phi),
                "leaf {k}: its edge runs once round"
            );
            // Deep sinuses: the edge comes well in between two lobes.
            let far = g.rim.iter().map(|r| r.r).fold(0.0, f32::max);
            let sinus = g
                .rim
                .iter()
                .filter(|r| !r.tip && !r.tooth && r.lobe < 5)
                .map(|r| r.r)
                .fold(f32::MAX, f32::min);
            assert!(sinus < 0.62 * far, "leaf {k}: sinus {sinus} of {far}");
        }
        // Most of the bed lies under a leaf.
        let (mut on, mut all) = (0, 0);
        for i in 0..90 {
            for j in 0..90 {
                let p = [-0.5 + i as f32 / 89.0, -0.5 + j as f32 / 89.0];
                if out(p, SEED) < 0.9 {
                    all += 1;
                    on += usize::from(leaves.iter().any(|l| inside(l, p)));
                }
            }
        }
        let share = on as f32 / all as f32;
        println!("leaves: {}, cover {share}", leaves.len());
        assert!(
            share > 0.55 && share < 0.97,
            "the leaves' share of the bed: {share}"
        );
    }

    #[test]
    fn the_same_seed_makes_the_same_patch() {
        let (a, b) = (piece(5, 0.5), piece(5, 0.5));
        assert_eq!(a.len(), b.len());
        for (p, q) in a.iter().zip(&b) {
            assert_eq!(p.mesh.vertices, q.mesh.vertices);
            assert_eq!(p.mesh.indices, q.mesh.indices);
        }
        let c = piece(6, 0.5);
        assert!(
            a.iter()
                .zip(&c)
                .any(|(p, q)| p.mesh.vertices != q.mesh.vertices),
            "another seed, another patch"
        );
        assert!(
            tris(&piece(SEED, 0.5)) < tris(&piece(SEED, 1.0)),
            "a thinner mesh at a lower density"
        );
    }

    #[test]
    fn the_paint_is_the_catalogues_litter_from_ink_to_a_pale_vein() {
        let look = Look::DEFAULT;
        let lum = |t: Tone| {
            let c = paint(t, SEED, &look).colour(0);
            0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
        };
        let order = [
            Tone::Ink,
            Tone::SoilB,
            Tone::Soil,
            Tone::LeafE,
            Tone::LeafB,
            Tone::Leaf,
            Tone::LeafC,
            Tone::Pale,
        ];
        assert!(
            order.windows(2).all(|w| lum(w[0]) < lum(w[1])),
            "from ink to a pale vein"
        );
        assert!(
            lum(Tone::SoilC) > lum(Tone::Soil)
                && lum(Tone::CrumbB) > lum(Tone::Crumb)
                && lum(Tone::Grass) > lum(Tone::GrassB)
        );
        // A cold grey: blue over red and green in every tone.
        assert!(PALETTE.iter().all(|c| c[2] > c[0] && c[2] > c[1]));
        let s = surface(SEED);
        assert_eq!(
            s.block[0],
            presets::GROUND_LEAF_LITTER.block[0],
            "the foliage recipe"
        );
        assert_eq!(
            s.block[1],
            presets::GROUND_LEAF_LITTER.block[1],
            "its litter"
        );
        assert_eq!(s.block[2], presets::GROUND_LEAF_LITTER.block[2]);
        // A real leaf is the recipe's single leaf, flat, from both sides,
        // its underside paler.
        let leaf = paint(Tone::Leaf, SEED, &look);
        assert_eq!(leaf.block[0], presets::GROUND_LEAF_LITTER.block[0]);
        assert_eq!(leaf.block[1], 0, "one leaf, not a drawn litter");
        assert_eq!(leaf.block[2], 0, "no drawn veins: they are real");
        assert!(leaf.card);
        assert!(leaf.colour(2)[1] > leaf.colour(0)[1], "a paler underside");
        let soil = paint(Tone::Soil, SEED, &look);
        assert_eq!(
            soil.block[0],
            presets::GROUND_SOIL_FOREST_FLOOR.block[0],
            "the ground recipe"
        );
        assert!(!soil.card);
        // The pen work is geometry, and so are the leaves.
        let bare = piece_with(SEED, 1.0, &Look { pen: 0.0, ..look });
        assert!(
            tris(&bare) + 3000 < tris(&piece(SEED, 1.0)),
            "the pen work is geometry"
        );
        let thin = piece_with(SEED, 1.0, &Look { cover: 0.4, ..look });
        assert!(
            tris(&thin) + 10_000 < tris(&piece(SEED, 1.0)),
            "fewer leaves, fewer triangles"
        );
    }
}
