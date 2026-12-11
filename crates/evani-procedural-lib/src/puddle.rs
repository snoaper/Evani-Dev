// evani-block mod: feature = "material-puddle"
// evani-block material: material-puddle 17700
// evani-block seed: puddle::SEED
// evani-block heap: puddle::piece(seed, 1.0)
//! Puddle (Evani.commons column 177, Gothic Hand-Drawn, 2026-12-02): the
//! catalogue's `water.puddle` ("Puddle", elements, water: thin mirror water
//! on the ground) shown the way its reference shows it: one rain puddle
//! lying on the floor, a little under a metre across, drawn in ink and wash
//! with a moonlit night in it. A material item, so a studio shot, the
//! Material library or a game shows the water on a real piece at its real
//! scale.
//!
//! The puddle is real geometry down to a tenth of a millimetre:
//!
//! - **The outline.** A lobed pool with bays and arms, the reference's own
//!   for the seed it is scored at; another seed draws the lobes out or in.
//! - **The lip.** The water stands five millimetres deep and its edge is a
//!   rounded bead, a little higher than the water inside it: an ink foot on
//!   the floor, a pale glassy body with drawn highlights along it (white
//!   and moon-blue), and a dark line where it meets the water.
//! - **What the water shows** is paint laid in thin sheets, each tone at its
//!   own height a tenth of a millimetre over the last, so nothing flickers:
//!   broad washes (the dark far bank, the pale sky round the moon, the bed
//!   near the eye), mottling with a reflection's sideways ripple in its
//!   edges, a skyline of spires hanging into the water, clouds, a halo and
//!   the moon's disc, and under the near water the stones of the bed, each
//!   with its ink outline and a pale edge.
//! - **The rings.** A drop has just fallen: seven rings stand round one
//!   point, each a dark line with a pale one inside it, broken into dashes,
//!   with moon-blue arcs where a ring catches the light, and fine hatching
//!   that follows the rings.
//! - **The moon's road.** From the disc towards the eye runs a broken streak
//!   of light: white strokes near the moon, moon-blue ones with white hearts
//!   further on.
//! - **Round it** lie drops of water, each a low dome with an ink foot, a
//!   white highlight and a dark crescent, and specks of ink spatter.
//!
//! A reflection belongs to where it is seen from. The painting is laid out
//! in the reference view's picture ([`seen`] carries a point of that picture
//! down onto the water), so from that view it reads as the reference does;
//! from any other it is the same water with the moon drawn out along it, as
//! a low moon on rippled water is.
//!
//! The paint is the paint recipe's solid colour under a clear coat (the
//! catalogue row names the nature module's `water`, which draws a whole
//! water body and has no recipe block of its own: see [`surface`]) in
//! eighteen tones of one cold blue-grey ([`PALETTE`]), so a game that lists
//! the `paint` recipe draws it the same.
//!
//! [`piece`] is the whole puddle lying on y = 0, its middle at the origin.

use std::f32::consts::TAU;

use evani_procedural::Part;
use evani_procedural::noise::{hash, value2};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

type V3 = [f32; 3];
type P2 = [f32; 2];

/// The seed the puddle is scored at (column 177).
pub const SEED: u32 = 177;
/// How deep the water stands, how high its lip's crest is and how wide the
/// lip is (m).
pub const LEVEL: f32 = 0.005;
pub const CREST: f32 = 0.0062;
pub const BEAD: f32 = 0.016;
/// How far the puddle and its drops reach from the origin (m).
pub const REACH: f32 = 0.66;
/// The reference view the painting is laid out in: the camera's elevation
/// (degrees), its distance from its aim (m), its vertical field of view
/// (degrees) and the point it looks at (m). It looks along -z.
pub const VIEW_EL: f32 = 20.0;
pub const VIEW_DIST: f32 = 3.3;
pub const VIEW_FOV: f32 = 10.0;
pub const VIEW_AIM: V3 = [0.002, 0.0, 0.078];
/// The reference view's picture (px).
pub const PICTURE: P2 = [1672.0, 941.0];

/// One sheet of paint over the last (m).
const LIFT: f32 = 0.000_12;
/// The ink round the lip's foot and the spatter: how far over the floor (m).
const FLOOR: f32 = 0.000_2;
/// The middle of the puddle in the picture, the point the rings stand
/// round, and the moon's middle and radius (px).
const HUB: P2 = [856.0, 485.0];
const RINGS: P2 = [995.0, 468.0];
const MOON: P2 = [1118.0, 262.0];
const MOON_R: f32 = 56.0;

/// The rings' radii on the water (m).
const RING_R: [f32; 7] = [0.037, 0.061, 0.093, 0.126, 0.174, 0.221, 0.268];

/// The outline in the picture (px), from the right-hand tip round by the
/// near side.
const OUTLINE: [P2; 64] = [
    [1554.0, 485.0],
    [1520.0, 526.0],
    [1474.0, 552.0],
    [1421.0, 565.0],
    [1383.0, 599.0],
    [1369.0, 650.0],
    [1343.0, 694.0],
    [1295.0, 719.0],
    [1244.0, 736.0],
    [1190.0, 743.0],
    [1135.0, 744.0],
    [1082.0, 737.0],
    [1034.0, 754.0],
    [987.0, 735.0],
    [937.0, 721.0],
    [883.0, 722.0],
    [833.0, 741.0],
    [784.0, 764.0],
    [730.0, 774.0],
    [676.0, 774.0],
    [624.0, 761.0],
    [574.0, 741.0],
    [521.0, 731.0],
    [469.0, 716.0],
    [438.0, 676.0],
    [404.0, 639.0],
    [350.0, 634.0],
    [296.0, 635.0],
    [243.0, 626.0],
    [206.0, 587.0],
    [161.0, 557.0],
    [113.0, 532.0],
    [106.0, 483.0],
    [140.0, 441.0],
    [188.0, 416.0],
    [240.0, 400.0],
    [285.0, 374.0],
    [301.0, 322.0],
    [351.0, 301.0],
    [404.0, 294.0],
    [458.0, 297.0],
    [511.0, 309.0],
    [565.0, 316.0],
    [617.0, 306.0],
    [640.0, 270.0],
    [689.0, 248.0],
    [740.0, 229.0],
    [791.0, 216.0],
    [844.0, 206.0],
    [898.0, 202.0],
    [951.0, 190.0],
    [1004.0, 182.0],
    [1058.0, 174.0],
    [1112.0, 177.0],
    [1164.0, 190.0],
    [1218.0, 196.0],
    [1262.0, 227.0],
    [1303.0, 262.0],
    [1349.0, 291.0],
    [1359.0, 339.0],
    [1395.0, 369.0],
    [1448.0, 381.0],
    [1498.0, 403.0],
    [1541.0, 435.0],
];

/// The drops round the puddle: where each lies in the picture and how wide
/// it is there (px).
const DROPS: [[f32; 3]; 21] = [
    [235.0, 357.0, 58.0],
    [277.0, 333.0, 32.0],
    [308.0, 315.0, 28.0],
    [367.0, 290.0, 26.0],
    [643.0, 262.0, 24.0],
    [668.0, 240.0, 13.0],
    [526.0, 296.0, 15.0],
    [259.0, 386.0, 11.0],
    [1277.0, 203.0, 26.0],
    [1316.0, 230.0, 30.0],
    [198.0, 602.0, 28.0],
    [290.0, 650.0, 64.0],
    [345.0, 655.0, 16.0],
    [926.0, 746.0, 26.0],
    [970.0, 770.0, 40.0],
    [1014.0, 778.0, 66.0],
    [1480.0, 575.0, 66.0],
    [1442.0, 590.0, 20.0],
    [1400.0, 640.0, 26.0],
    [1420.0, 668.0, 30.0],
    [424.0, 700.0, 12.0],
];

/// The moon's road in the picture, from the disc towards the eye (px).
const ROAD: [P2; 11] = [
    [1118.0, 322.0],
    [1116.0, 360.0],
    [1108.0, 400.0],
    [1090.0, 432.0],
    [1068.0, 470.0],
    [1045.0, 505.0],
    [1040.0, 540.0],
    [1035.0, 575.0],
    [1022.0, 610.0],
    [1012.0, 645.0],
    [1004.0, 690.0],
];

/// How many paints the puddle uses.
pub const TONES: usize = 18;

/// Which paint a face takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// The water, and its darker and paler mottling.
    Water = 0,
    WaterDark = 1,
    WaterLight = 2,
    /// The dark the water shows: the far bank, the spires, the stones'
    /// outlines, the rings' dark lines.
    Deep = 3,
    /// The night sky round the moon, and the rings' pale lines.
    Sky = 4,
    /// The clouds and the halo.
    Cloud = 5,
    /// The moon's disc and its shaded seas.
    Moon = 6,
    MoonShade = 7,
    /// The bed under the near water and its stones, two tones.
    Bed = 8,
    Stone = 9,
    StoneLight = 10,
    /// The lip: its glassy body, its paler shoulder and the dark line where
    /// it meets the water.
    RimBody = 11,
    RimTop = 12,
    RimIn = 13,
    /// Ink: the lip's foot, the drops' feet and the spatter.
    Ink = 14,
    /// The drawn highlights: white, and the moon's blue.
    White = 15,
    Glint = 16,
    /// The drops lying round the puddle.
    Drop = 17,
}

/// The tones in their bins' order.
const ALL: [Tone; TONES] = [
    Tone::Water,
    Tone::WaterDark,
    Tone::WaterLight,
    Tone::Deep,
    Tone::Sky,
    Tone::Cloud,
    Tone::Moon,
    Tone::MoonShade,
    Tone::Bed,
    Tone::Stone,
    Tone::StoneLight,
    Tone::RimBody,
    Tone::RimTop,
    Tone::RimIn,
    Tone::Ink,
    Tone::White,
    Tone::Glint,
    Tone::Drop,
];

/// The tones' colours (sRGB bytes): one cold blue-grey from ink to the
/// moon, each as dark as its paint must be to draw at the reference's tone
/// under the studio's key and fill.
///
/// Measured against the reference in the studio (column 177, round 1): the
/// water reads as one low-contrast mid grey (the far bank only a little
/// darker than the open water, the bed a little lighter), so the dark tones
/// stand close to the water and every tone is a little less blue than it
/// draws (the studio's cool fill and the coat add blue).
pub const PALETTE: [[u8; 3]; TONES] = [
    [67, 72, 80],
    [52, 58, 65],
    [90, 94, 101],
    [47, 53, 61],
    [90, 99, 112],
    [123, 131, 146],
    [207, 212, 226],
    [182, 188, 204],
    [70, 76, 86],
    [76, 81, 90],
    [84, 88, 97],
    [64, 69, 78],
    [86, 92, 104],
    [22, 26, 32],
    [6, 7, 9],
    [214, 222, 238],
    [116, 168, 226],
    [128, 132, 142],
];

/// The sheets of paint, from the water up: each tone lies on its own (two
/// tones never share one, so no two paints lie at one height).
const S_BED: u32 = 1;
const S_DEEP: u32 = 2;
const S_SKY: u32 = 3;
const S_DARK: u32 = 4;
const S_MID: u32 = 5;
const S_LIGHT: u32 = 6;
const S_SHAPE: u32 = 7;
const S_CLOUD: u32 = 8;
const S_STONE: u32 = 9;
const S_STONE2: u32 = 10;
const S_MOON: u32 = 11;
const S_SHADE: u32 = 12;
const S_LINE: u32 = 13;
const S_PALE: u32 = 14;
const S_GLINT: u32 = 15;
const S_WHITE: u32 = 16;

/// How the puddle is painted and drawn: every value a game or a studio may
/// tune.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// A multiplier on every tone (1: [`PALETTE`] as it is).
    pub gain: f32,
    /// The water's roughness under its coat (0..1).
    pub rough: f32,
    /// How strong the water's clear coat is (0: none, a matt wash).
    pub coat: f32,
    /// How much light is drawn on the water: the moon's road, the rings'
    /// blue arcs and the lip's highlights (1: as scored, 0: none).
    pub glints: f32,
    /// How much pen work is drawn: the rings' lines and the hatching (1: all
    /// of it, 0: none).
    pub pen: f32,
    /// How much of the bed shows under the near water (1: as scored, 0: no
    /// stones).
    pub bed: f32,
}

impl Look {
    /// The look the puddle is scored at.
    pub const DEFAULT: Look = Look { gain: 1.0, rough: 0.35, coat: 0.5, glints: 1.0, pen: 1.0, bed: 1.0 };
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

fn cross2(a: P2, b: P2) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}

fn len2(a: P2) -> f32 {
    a[0].hypot(a[1])
}

fn unit2(v: P2) -> P2 {
    let l = len2(v);
    if l > 1e-12 { [v[0] / l, v[1] / l] } else { [1.0, 0.0] }
}

/// The side of `d` the puddle's inside lies on (its outline runs from +x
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

/// The plan point (x, z) that the point `px` of the reference view's
/// picture shows at height `y`: the painting is laid out through it, so the
/// reference view sees each mark where its picture has it.
pub fn seen(px: P2, y: f32) -> P2 {
    let (e, t) = (VIEW_EL.to_radians(), (VIEW_FOV * 0.5).to_radians().tan());
    let u = (px[0] - PICTURE[0] * 0.5) / (PICTURE[1] * 0.5) * t;
    let v = -(px[1] - PICTURE[1] * 0.5) / (PICTURE[1] * 0.5) * t;
    // The ray through the pixel, from a camera looking along -z and down.
    let d = [u, -e.sin() + v * e.cos(), -e.cos() - v * e.sin()];
    let eye = [0.0, VIEW_DIST * e.sin(), VIEW_DIST * e.cos()];
    let s = (y - eye[1]) / d[1].min(-1e-4);
    [eye[0] + s * d[0] + VIEW_AIM[0], eye[2] + s * d[2] + VIEW_AIM[2]]
}

/// The height of sheet `k` of the painting (m).
fn lay(k: u32) -> f32 {
    LEVEL + LIFT * k as f32
}

/// One paint's triangles, each corner with its uv (metres).
#[derive(Default)]
struct Bin {
    mesh: Mesh,
    uvs: Vec<P2>,
}

impl Bin {
    fn corner(&mut self, q: V3, n: V3) {
        self.mesh.indices.push(self.mesh.vertices.len() as u32);
        self.mesh.vertices.push([q[0], q[1], q[2], n[0], n[1], n[2]]);
        self.uvs.push([q[0], q[2]]);
    }

    /// A flat triangle facing `out`'s side.
    fn tri(&mut self, p: [V3; 3], out: V3) {
        let f = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        if dot(f, f) < 1e-22 {
            return;
        }
        let f = norm(f);
        let (n, order) = if dot(f, out) < 0.0 { (mul(f, -1.0), [0, 2, 1]) } else { (f, [0, 1, 2]) };
        for i in order {
            self.corner(p[i], n);
        }
    }

    /// A quad (corners in order round it) as two flat triangles.
    fn quad(&mut self, p: [V3; 4], out: V3) {
        self.tri([p[0], p[1], p[2]], out);
        self.tri([p[0], p[2], p[3]], out);
    }

    /// A triangle of a rounded face: each corner keeps its own normal.
    fn round(&mut self, p: [V3; 3], n: [V3; 3]) {
        let f = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        if dot(f, f) < 1e-22 {
            return;
        }
        let order = if dot(f, add(add(n[0], n[1]), n[2])) < 0.0 { [0, 2, 1] } else { [0, 1, 2] };
        for i in order {
            self.corner(p[i], n[i]);
        }
    }

    /// A quad of a rounded face (corners in order round it).
    fn round_quad(&mut self, p: [V3; 4], n: [V3; 4]) {
        self.round([p[0], p[1], p[2]], [n[0], n[1], n[2]]);
        self.round([p[0], p[2], p[3]], [n[0], n[2], n[3]]);
    }
}

type Bins = [Bin; TONES];

fn bin(bins: &mut Bins, tone: Tone) -> &mut Bin {
    &mut bins[tone as usize]
}

/// What a puddle is made for.
struct Job {
    seed: u32,
    density: f32,
    /// 0 at the seed the puddle is scored at (the reference's own puddle),
    /// 1 at any other (its lobes and marks drawn out of place).
    vary: f32,
    glints: f32,
    pen: f32,
    bed: f32,
}

impl Job {
    /// How many of `n` marks this mesh density and amount `k` draw.
    fn count(&self, n: usize, k: f32) -> usize {
        (n as f32 * self.density * k).round() as usize
    }

    /// The picture point `p` moved up to `by` px for another seed.
    fn jig(&self, p: P2, by: f32, key: u32) -> P2 {
        let h = hash(self.seed ^ key.wrapping_mul(0x045d_9f3b));
        [p[0] + self.vary * by * (2.0 * unit(h) - 1.0), p[1] + self.vary * by * 0.4 * (2.0 * unit(hash(h)) - 1.0)]
    }
}

/// The puddle's outline on the floor (m), from +x towards +z: the
/// reference's own at [`SEED`], its lobes drawn out or in at another seed.
/// `density` thins it.
pub fn outline(seed: u32, density: f32) -> Vec<P2> {
    let vary = if seed == SEED { 0.0 } else { 1.0 };
    let n = OUTLINE.len();
    let ctrl: Vec<P2> = OUTLINE
        .iter()
        .enumerate()
        .map(|(k, p)| {
            let a = TAU * k as f32 / n as f32;
            let s = 1.0 + vary * 0.24 * (value2(a.cos() * 1.7 + 7.1, a.sin() * 1.7 + 3.3, seed) - 0.5);
            seen([HUB[0] + (p[0] - HUB[0]) * s, HUB[1] + (p[1] - HUB[1]) * s], 0.0)
        })
        .collect();
    // A smooth closed curve through the points.
    let steps = ((6.0 * density.clamp(0.25, 1.0)).round() as usize).max(2);
    let mut out = Vec::with_capacity(n * steps);
    for i in 0..n {
        let (p0, p1, p2, p3) = (ctrl[(i + n - 1) % n], ctrl[i], ctrl[(i + 1) % n], ctrl[(i + 2) % n]);
        for j in 0..steps {
            let t = j as f32 / steps as f32;
            let (t2, t3) = (t * t, t * t * t);
            out.push(std::array::from_fn(|c| {
                0.5 * (2.0 * p1[c] + (p2[c] - p0[c]) * t + (2.0 * p0[c] - 5.0 * p1[c] + 4.0 * p2[c] - p3[c]) * t2 + (3.0 * p1[c] - p0[c] - 3.0 * p2[c] + p3[c]) * t3)
            }));
        }
    }
    out
}

/// Whether `p` lies inside the closed outline `poly`.
fn inside(poly: &[P2], p: P2) -> bool {
    let mut hit = false;
    for (k, a) in poly.iter().enumerate() {
        let b = poly[(k + 1) % poly.len()];
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            hit = !hit;
        }
    }
    hit
}

/// How far `p` is from the outline `poly` (m).
fn off(poly: &[P2], p: P2) -> f32 {
    let mut best = f32::MAX;
    for (k, &a) in poly.iter().enumerate() {
        let b = poly[(k + 1) % poly.len()];
        let d = sub2(b, a);
        let t = (dot2(sub2(p, a), d) / dot2(d, d).max(1e-12)).clamp(0.0, 1.0);
        best = best.min(len2(sub2(p, along(a, d, t))));
    }
    best
}

/// The lip: each point of the outline with the way in from it and how wide
/// the lip is there.
struct Rim {
    foot: Vec<P2>,
    inn: Vec<P2>,
    wide: Vec<f32>,
}

/// The lip's section, from its foot in: how far in (of its width) and how
/// high (m).
const SECTION: [(f32, f32); 6] = [(0.0, 0.0), (0.07, 0.0022), (0.2, 0.0042), (0.38, 0.0056), (0.58, CREST), (1.0, LEVEL)];
/// The paint of each stretch of the section.
const SECTION_TONE: [Tone; 5] = [Tone::Ink, Tone::RimBody, Tone::RimTop, Tone::RimBody, Tone::RimIn];

impl Rim {
    fn new(foot: Vec<P2>) -> Self {
        let n = foot.len();
        let mut inn = Vec::with_capacity(n);
        let mut wide = Vec::with_capacity(n);
        for i in 0..n {
            let (a, b, c) = (foot[(i + n - 1) % n], foot[i], foot[(i + 1) % n]);
            inn.push(left(unit2(sub2(c, a))));
            // A tight tip takes a narrower lip, so its inner edge never
            // folds over itself.
            let (u, v) = (sub2(b, a), sub2(c, b));
            let turn = cross2(u, v) / (len2(u) * len2(v)).max(1e-12);
            let radius = if turn > 1e-4 { 0.5 * (len2(u) + len2(v)) / turn.min(1.0).asin() } else { f32::MAX };
            wide.push(BEAD.min(0.6 * radius).max(0.25 * BEAD));
        }
        // The narrowest nearby, then evened out along the lip.
        let reach = (n / 60).max(2);
        let least: Vec<f32> = (0..n).map(|i| (0..=2 * reach).map(|k| wide[(i + n + k - reach) % n]).fold(f32::MAX, f32::min)).collect();
        let wide = (0..n).map(|i| (0..=2 * reach).map(|k| least[(i + n + k - reach) % n]).sum::<f32>() / (2 * reach + 1) as f32).collect();
        Self { foot, inn, wide }
    }

    /// The point `f` of the lip's width in from outline point `i`.
    fn at(&self, i: usize, f: f32) -> P2 {
        along(self.foot[i], self.inn[i], self.wide[i] * f)
    }

    /// The lip's height and the way its face looks (in, up) at `f` of its
    /// width.
    fn section(f: f32) -> (f32, P2) {
        let k = SECTION.iter().rposition(|s| s.0 <= f).unwrap_or(0).min(SECTION.len() - 2);
        let (a, b) = (SECTION[k], SECTION[k + 1]);
        let t = ((f - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
        (lerp(a.1, b.1, t), unit2([a.1 - b.1, (b.0 - a.0) * BEAD]))
    }

    /// The lip's face at `f` of its width in from outline point `i`: the
    /// point and the way it looks.
    fn face(&self, i: usize, f: f32, proud: f32) -> (V3, V3) {
        let (y, n) = Self::section(f);
        let normal = norm([self.inn[i][0] * n[0], n[1], self.inn[i][1] * n[0]]);
        (add(up(self.at(i, f), y), mul(normal, proud)), normal)
    }

    /// The way the lip's rounded face looks at section point `k`, from
    /// outline point `i`: the mean of the stretches either side of it.
    fn rounded(&self, i: usize, k: usize) -> V3 {
        let before = Self::section(SECTION[k.saturating_sub(1)].0 + 1e-4).1;
        let after = Self::section((SECTION[k].0 + 1e-4).min(0.999)).1;
        let n = unit2([before[0] + after[0], before[1] + after[1]]);
        norm([self.inn[i][0] * n[0], n[1], self.inn[i][1] * n[0]])
    }

    /// The water's edge: the lip's inner side.
    fn inner(&self) -> Vec<P2> {
        (0..self.foot.len()).map(|i| self.at(i, 1.0)).collect()
    }
}

/// The water inside the lip.
struct Pool {
    edge: Vec<P2>,
}

impl Pool {
    /// Whether `p` lies on the water, at least `margin` in from its edge.
    fn within(&self, p: P2, margin: f32) -> bool {
        inside(&self.edge, p) && off(&self.edge, p) >= margin
    }

    /// `p`, or the last point towards it from `from` (on the water) that
    /// still lies `margin` in from the edge.
    fn pull(&self, p: P2, from: P2, margin: f32) -> P2 {
        if self.within(p, margin) {
            return p;
        }
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..11 {
            let mid = 0.5 * (lo + hi);
            if self.within(along(from, sub2(p, from), mid), margin) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        along(from, sub2(p, from), lo)
    }
}

/// The triangles of the closed outline `poly` (ears cut off one by one).
fn ears(poly: &[P2]) -> Vec<[usize; 3]> {
    let mut idx: Vec<usize> = (0..poly.len()).collect();
    let mut out = Vec::with_capacity(poly.len());
    let turn = |a: P2, b: P2, c: P2| cross2(sub2(b, a), sub2(c, a));
    while idx.len() > 3 {
        let n = idx.len();
        let ear = (0..n).find(|&k| {
            let (ia, ib, ic) = (idx[(k + n - 1) % n], idx[k], idx[(k + 1) % n]);
            let (a, b, c) = (poly[ia], poly[ib], poly[ic]);
            turn(a, b, c) > 1e-12
                && idx.iter().all(|&j| {
                    let p = poly[j];
                    j == ia || j == ib || j == ic || turn(a, b, p) < 0.0 || turn(b, c, p) < 0.0 || turn(c, a, p) < 0.0
                })
        });
        // A flat stretch has no ear to find: cut its first corner.
        let k = ear.unwrap_or(0);
        out.push([idx[(k + n - 1) % n], idx[k], idx[(k + 1) % n]]);
        idx.remove(k);
    }
    if let [a, b, c] = idx[..] {
        out.push([a, b, c]);
    }
    out
}

/// The lip all round: its ink skirt on the floor, its rounded section and
/// the highlights drawn along it.
fn bead(bins: &mut Bins, rim: &Rim, job: &Job) {
    let n = rim.foot.len();
    for i in 0..n {
        let j = (i + 1) % n;
        // The ink skirt on the floor, round the foot.
        let skirt = |k: usize, d: f32| up(along(rim.foot[k], rim.inn[k], d), FLOOR);
        bin(bins, Tone::Ink).quad([skirt(i, -0.0022), skirt(j, -0.0022), skirt(j, 0.0005), skirt(i, 0.0005)], UP);
        for (k, tone) in SECTION_TONE.iter().enumerate() {
            let at = |o: usize, s: usize| up(rim.at(o, SECTION[s].0), SECTION[s].1);
            bin(bins, *tone).round_quad([at(i, k), at(j, k), at(j, k + 1), at(i, k + 1)], [rim.rounded(i, k), rim.rounded(j, k), rim.rounded(j, k + 1), rim.rounded(i, k + 1)]);
        }
    }
    if job.glints <= 0.0 {
        return;
    }
    // The highlights: a broad one low on the lip's shoulder, a fine one
    // near its crest and a low one on its outer face; each comes and goes
    // along the lip in broken runs (the reference's are strokes, never one
    // line all round), and a little more of it is drawn towards the eye.
    for (line, (mid, half, freq)) in [(0.25f32, 0.085f32, 31.0f32), (0.47, 0.035, 47.0), (0.13, 0.03, 23.0)].into_iter().enumerate() {
        let key = job.seed ^ (line as u32 + 1).wrapping_mul(0xa1b3);
        let show = |k: usize| -> f32 {
            let s = TAU * k as f32 / n as f32;
            let near = -rim.inn[k][1];
            let h = value2(s.cos() * freq * 0.16 + 3.0, s.sin() * freq * 0.16 + 8.0, key) + 0.05 * near + 0.1 * (job.glints - 1.0);
            ((h - 0.58) * 9.0).clamp(0.0, 1.0)
        };
        for i in 0..n {
            let j = (i + 1) % n;
            let (a, b) = (show(i), show(j));
            if a <= 0.0 && b <= 0.0 {
                continue;
            }
            let s = TAU * i as f32 / n as f32;
            // The low line on the lip's outer face is always white: a blue one
            // there ran round the whole near side as one hard stripe.
            let blue = line < 2 && value2(s.cos() * 2.3 + 1.0, s.sin() * 2.3 + 5.0, key ^ 0x77) > 0.56;
            let tone = if blue { Tone::Glint } else { Tone::White };
            let (a0, an) = rim.face(i, mid - half * a, 0.000_15);
            let (a1, _) = rim.face(i, mid + half * a, 0.000_15);
            let (b0, bn) = rim.face(j, mid - half * b, 0.000_15);
            let (b1, _) = rim.face(j, mid + half * b, 0.000_15);
            bin(bins, tone).round_quad([a0, b0, b1, a1], [an, bn, bn, an]);
        }
    }
}

/// A blot of wash drawn in the picture: a many-sided blob about `c` (px),
/// `r` across and down (px), its edge wandering by `wob` and rippling
/// sideways by `wave` px as a reflection does; laid on sheet `k` and kept
/// on the water. False: its middle is off the water, nothing drawn.
fn blot(bin: &mut Bin, pool: &Pool, at: (P2, P2), edge: (f32, f32), k: u32, key: u32) -> bool {
    let ((c, r), (wob, wave)) = (at, edge);
    let y = lay(k);
    let mid = seen(c, y);
    if !pool.within(mid, 0.003) {
        return false;
    }
    let n = ((r[0].max(r[1]) * 0.9) as usize).clamp(8, 44);
    let pts: Vec<P2> = (0..n)
        .map(|i| {
            let a = TAU * i as f32 / n as f32;
            let w = 1.0 + wob * (2.0 * value2(a.cos() * 1.3 + 5.0, a.sin() * 1.3 + 9.0, key) - 1.0) + 0.45 * wob * (2.0 * value2(a.cos() * 4.1 + 2.0, a.sin() * 4.1 + 6.0, key ^ 0x51) - 1.0);
            let py = c[1] + r[1] * w * a.sin();
            let px = c[0] + r[0] * w * a.cos() + wave * (py * 0.23 + (key % 7) as f32).sin();
            pool.pull(seen([px, py], y), mid, 0.0015)
        })
        .collect();
    let m = up(mid, y);
    for i in 0..n {
        bin.tri([m, up(pts[i], y), up(pts[(i + 1) % n], y)], UP);
    }
    true
}

/// A pen stroke drawn in the picture from `a` to `b` (px), `t` px thick at
/// its middle and pointed at its ends, on sheet `k`. False: an end is off
/// the water, nothing drawn.
fn dash(bin: &mut Bin, pool: &Pool, a: P2, b: P2, t: f32, k: u32) -> bool {
    let y = lay(k);
    let (pa, pb) = (seen(a, y), seen(b, y));
    if !pool.within(pa, 0.002) || !pool.within(pb, 0.002) {
        return false;
    }
    let side = left(unit2(sub2(b, a)));
    let mid = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
    let (m1, m2) = (seen(along(mid, side, 0.5 * t), y), seen(along(mid, side, -0.5 * t), y));
    bin.tri([up(pa, y), up(m1, y), up(pb, y)], UP);
    bin.tri([up(pa, y), up(pb, y), up(m2, y)], UP);
    true
}

/// An arc of a ring on the water round `c` (m), `r` out, from `a0` to `a1`
/// (radians from +x towards +z), pointed at its ends, on sheet `k`: `w`
/// wide where it runs across the view, and as thick in the reference view
/// all the way round.
fn arc(bin: &mut Bin, pool: &Pool, ring: (P2, f32), span: (f32, f32), w: f32, k: u32) {
    let ((c, r), (a0, a1)) = (ring, span);
    let y = lay(k);
    let n = (((a1 - a0).abs() * r / 0.007).ceil() as usize).clamp(2, 96);
    let tilt = VIEW_EL.to_radians().sin();
    let at = |a: f32, s: f32| -> P2 {
        let u = ((a - a0) / (a1 - a0)).clamp(0.0, 1.0);
        let wide = w * (4.0 * u * (1.0 - u)).sqrt().min(1.0) / a.cos().hypot(a.sin() * tilt);
        [c[0] + (r + 0.5 * s * wide) * a.cos(), c[1] + (r + 0.5 * s * wide) * a.sin()]
    };
    for i in 0..n {
        let (b0, b1) = (lerp(a0, a1, i as f32 / n as f32), lerp(a0, a1, (i + 1) as f32 / n as f32));
        let q = [at(b0, -1.0), at(b1, -1.0), at(b1, 1.0), at(b0, 1.0)];
        if q.iter().all(|p| pool.within(*p, 0.002)) {
            bin.quad(q.map(|p| up(p, y)), UP);
        }
    }
}

/// The water's flat top, inside the lip.
fn water(bins: &mut Bins, pool: &Pool) {
    for [a, b, c] in ears(&pool.edge) {
        bin(bins, Tone::Water).tri([up(pool.edge[a], LEVEL), up(pool.edge[b], LEVEL), up(pool.edge[c], LEVEL)], UP);
    }
}

/// What the water shows at the picture point `p`: -1 the dark of the far
/// bank and its spires, 1 the sky round the moon, 0 the open water.
fn mood(p: P2) -> i32 {
    let moon = ((p[0] - MOON[0]) / 290.0).hypot((p[1] - MOON[1] - 40.0) / 150.0);
    if moon < 1.0 {
        1
    } else if (p[0] < 680.0 && p[1] < 440.0) || p[1] < 252.0 || p[0] < 330.0 || (p[0] > 1270.0 && p[1] > 345.0 && p[1] < 470.0) {
        -1
    } else {
        0
    }
}

/// The broad washes and the mottling over them.
fn washes(bins: &mut Bins, pool: &Pool, job: &Job) {
    const BROAD: [(Tone, u32, [f32; 4]); 14] = [
        (Tone::Sky, S_SKY, [1085.0, 330.0, 250.0, 120.0]),
        (Tone::Sky, S_SKY, [975.0, 300.0, 175.0, 66.0]),
        (Tone::Sky, S_SKY, [1150.0, 232.0, 120.0, 40.0]),
        (Tone::Deep, S_DEEP, [770.0, 250.0, 150.0, 28.0]),
        (Tone::Deep, S_DEEP, [470.0, 362.0, 215.0, 52.0]),
        (Tone::Deep, S_DEEP, [330.0, 420.0, 120.0, 42.0]),
        (Tone::Deep, S_DEEP, [1400.0, 410.0, 118.0, 40.0]),
        (Tone::Deep, S_DEEP, [1335.0, 335.0, 38.0, 26.0]),
        (Tone::WaterDark, S_DARK, [215.0, 472.0, 95.0, 38.0]),
        (Tone::WaterDark, S_DARK, [1480.0, 470.0, 60.0, 26.0]),
        (Tone::Bed, S_BED, [760.0, 668.0, 330.0, 84.0]),
        (Tone::Bed, S_BED, [1150.0, 672.0, 190.0, 58.0]),
        (Tone::Bed, S_BED, [545.0, 640.0, 120.0, 60.0]),
        (Tone::Bed, S_BED, [330.0, 560.0, 110.0, 44.0]),
    ];
    for (k, (tone, sheet, b)) in BROAD.iter().enumerate() {
        let c = job.jig([b[0], b[1]], 30.0, k as u32 + 11);
        blot(bin(bins, *tone), pool, (c, [b[2], b[3]]), (0.22, 7.0), *sheet, job.seed ^ (k as u32 + 1).wrapping_mul(0x51ed));
    }
    let mut rng = Rng(job.seed ^ 0x3077);
    for k in 0..job.count(150, 1.0) {
        let c = [rng.range(110.0, 1550.0), rng.range(185.0, 770.0)];
        let r = [rng.range(26.0, 105.0), rng.range(6.0, 21.0)];
        let pick = rng.unit();
        let (tone, sheet) = match mood(c) {
            1 if pick < 0.45 => (Tone::Sky, S_SKY),
            1 if pick < 0.8 => (Tone::WaterLight, S_LIGHT),
            -1 if pick < 0.3 => (Tone::Deep, S_DEEP),
            -1 if pick < 0.85 => (Tone::WaterDark, S_DARK),
            0 if pick < 0.36 => (Tone::WaterDark, S_DARK),
            0 if pick < 0.7 => (Tone::WaterLight, S_LIGHT),
            _ => (Tone::Water, S_MID),
        };
        blot(bin(bins, tone), pool, (c, r), (0.36, 5.0), sheet, job.seed ^ (k as u32 + 77).wrapping_mul(0x2f0b));
    }
}

/// The night the water shows: the far bank, the clouds, the halo and the
/// moon.
fn night(bins: &mut Bins, pool: &Pool, job: &Job) {
    const BANK: [[f32; 4]; 3] = [[770.0, 246.0, 160.0, 20.0], [905.0, 222.0, 95.0, 13.0], [650.0, 300.0, 60.0, 16.0]];
    for (k, b) in BANK.iter().enumerate() {
        blot(bin(bins, Tone::Deep), pool, ([b[0], b[1]], [b[2], b[3]]), (0.3, 5.0), S_SHAPE, job.seed ^ (k as u32 + 3).wrapping_mul(0x77a1));
    }
    const CLOUDS: [[f32; 4]; 12] = [
        [960.0, 286.0, 96.0, 17.0],
        [1036.0, 305.0, 62.0, 12.0],
        [903.0, 268.0, 46.0, 9.0],
        [1082.0, 353.0, 150.0, 9.0],
        [1236.0, 318.0, 56.0, 12.0],
        [1198.0, 299.0, 30.0, 8.0],
        [905.0, 240.0, 70.0, 7.0],
        [1010.0, 331.0, 72.0, 8.0],
        [1282.0, 292.0, 30.0, 7.0],
        [850.0, 300.0, 40.0, 7.0],
        [1150.0, 380.0, 70.0, 7.0],
        [940.0, 362.0, 84.0, 7.0],
    ];
    for (k, b) in CLOUDS.iter().enumerate() {
        let c = job.jig([b[0], b[1]], 24.0, k as u32 + 31);
        blot(bin(bins, Tone::Cloud), pool, (c, [b[2], b[3]]), (0.42, 7.0), S_CLOUD, job.seed ^ (k as u32 + 5).wrapping_mul(0x1c69));
    }
    let moon = job.jig(MOON, 30.0, 51);
    // The halo: two broken rings round the moon, seen on edge.
    for (ring, scale) in [1.0f32, 0.8].into_iter().enumerate() {
        for (side, from) in [140.0f32, -38.0].into_iter().enumerate() {
            for step in 0..6usize {
                if (ring + side + step) % 4 == 3 {
                    continue;
                }
                let at = |deg: f32| -> P2 {
                    let a = deg.to_radians();
                    [moon[0] - 10.0 + 128.0 * scale * a.cos(), moon[1] + 5.0 + 30.0 * scale * a.sin()]
                };
                let a = from + 13.0 * step as f32;
                dash(bin(bins, Tone::Cloud), pool, at(a), at(a + 12.0), 2.6, S_CLOUD);
            }
        }
    }
    blot(bin(bins, Tone::Moon), pool, (moon, [MOON_R, MOON_R]), (0.025, 0.0), S_MOON, job.seed ^ 0x600d);
    for (k, s) in [[-17.0f32, -12.0, 17.0, 11.0], [16.0, 12.0, 13.0, 9.0], [-7.0, 22.0, 11.0, 6.0], [20.0, -20.0, 8.0, 6.0]].iter().enumerate() {
        blot(bin(bins, Tone::MoonShade), pool, ([moon[0] + s[0], moon[1] + s[1]], [s[2], s[3]]), (0.3, 0.0), S_SHADE, job.seed ^ (k as u32 + 9).wrapping_mul(0x33d7));
    }
    // The water breaks the disc's lower edge.
    for s in [[-44.0f32, 37.0, 30.0, 4.0], [-30.0, 47.0, 44.0, 3.5], [8.0, 52.0, 30.0, 3.0]] {
        dash(bin(bins, Tone::Sky), pool, [moon[0] + s[0], moon[1] + s[1]], [moon[0] + s[0] + s[2], moon[1] + s[1] + 1.5], s[3], S_PALE);
    }
}

/// The skyline the water shows: dark masses along the far left and the
/// right arm, and spires hanging from them towards the eye.
fn spires(bins: &mut Bins, pool: &Pool, job: &Job) {
    const MASS: [[f32; 4]; 5] = [[470.0, 352.0, 200.0, 28.0], [330.0, 405.0, 105.0, 36.0], [250.0, 440.0, 88.0, 28.0], [1400.0, 405.0, 112.0, 28.0], [560.0, 335.0, 80.0, 18.0]];
    for (k, b) in MASS.iter().enumerate() {
        blot(bin(bins, Tone::Deep), pool, ([b[0], b[1]], [b[2], b[3]]), (0.3, 6.0), S_SHAPE, job.seed ^ (k as u32 + 13).wrapping_mul(0x4b1d));
    }
    // Each spire: where it hangs from, how far down the picture its tip
    // reaches, and how wide it is (px).
    const SPIRES: [[f32; 4]; 15] = [
        [345.0, 385.0, 472.0, 22.0],
        [388.0, 370.0, 506.0, 18.0],
        [428.0, 360.0, 456.0, 26.0],
        [470.0, 350.0, 522.0, 24.0],
        [505.0, 355.0, 442.0, 16.0],
        [548.0, 345.0, 474.0, 20.0],
        [590.0, 340.0, 432.0, 14.0],
        [628.0, 335.0, 402.0, 12.0],
        [300.0, 420.0, 502.0, 18.0],
        [255.0, 440.0, 506.0, 14.0],
        [1340.0, 380.0, 470.0, 16.0],
        [1385.0, 395.0, 502.0, 20.0],
        [1430.0, 400.0, 482.0, 14.0],
        [1470.0, 415.0, 472.0, 12.0],
        [445.0, 380.0, 486.0, 10.0],
    ];
    let y = lay(S_SHAPE);
    for (k, s) in SPIRES.iter().enumerate() {
        let x = job.jig([s[0], 0.0], 26.0, k as u32 + 71)[0];
        let slices = (((s[2] - s[1]) / 5.0) as usize).max(4);
        let phase = unit(hash(job.seed ^ (k as u32 + 1).wrapping_mul(0x6e2f))) * TAU;
        // A tower's body, its narrower head and its spike, rippling more
        // the further it hangs.
        let side = |i: usize| -> (P2, P2) {
            let t = i as f32 / slices as f32;
            let half = 0.5 * s[3] * if t < 0.48 { 1.0 } else if t < 0.72 { 0.62 } else { 0.62 * (1.0 - (t - 0.72) / 0.28) };
            let py = lerp(s[1], s[2], t);
            let sway = (1.5 + 4.5 * t) * (py * 0.31 + phase).sin();
            ([x - half + sway, py], [x + half + sway, py])
        };
        for i in 0..slices {
            let ((a0, a1), (b0, b1)) = (side(i), side(i + 1));
            let q = [seen(a0, y), seen(a1, y), seen(b1, y), seen(b0, y)];
            if q.iter().all(|p| pool.within(*p, 0.002)) {
                bin(bins, Tone::Deep).quad(q.map(|p| up(p, y)), UP);
            }
        }
    }
}

/// The bed under the near water: stones with ink outlines and pale edges,
/// and grit between them.
fn stones(bins: &mut Bins, pool: &Pool, job: &Job) {
    if job.bed <= 0.0 {
        return;
    }
    let mut rng = Rng(job.seed ^ 0x57e0);
    let mut laid: Vec<(P2, P2)> = Vec::new();
    for k in 0..job.count(420, job.bed) {
        let c = [rng.range(190.0, 1340.0), rng.range(540.0, 770.0)];
        // Few stones far from the eye: the far water mirrors the sky.
        let far = ((690.0 - c[1]) / 150.0).clamp(0.0, 1.0);
        let big = rng.unit();
        let rx = 7.0 + 22.0 * big * big;
        let r = [rx, rx * rng.range(0.46, 0.62)];
        let key = job.seed ^ (k as u32 + 201).wrapping_mul(0x7a3b);
        if rng.unit() < far * far || laid.len() >= 48 || laid.iter().any(|(q, s)| (c[0] - q[0]).abs() < (r[0] + s[0]) * 1.05 + 3.0 && (c[1] - q[1]).abs() < (r[1] + s[1]) * 1.05 + 2.0) {
            continue;
        }
        let pale = rng.unit() < 0.3;
        // All of the stone lies on the water, or none of it is drawn.
        let y = lay(S_SHAPE);
        if ![[-1.3f32, 0.0], [1.3, 0.0], [0.0, -1.4], [0.0, 1.4]].iter().all(|d| pool.within(seen([c[0] + d[0] * r[0], c[1] + d[1] * r[1]], y), 0.003)) {
            continue;
        }
        blot(bin(bins, Tone::Deep), pool, (c, [r[0] + 1.6, r[1] + 1.3]), (0.14, 0.0), S_SHAPE, key);
        let (tone, sheet) = if pale { (Tone::StoneLight, S_STONE2) } else { (Tone::Stone, S_STONE) };
        blot(bin(bins, tone), pool, ([c[0] - 0.4, c[1] - 0.5], r), (0.14, 0.0), sheet, key);
        dash(bin(bins, Tone::Sky), pool, [c[0] - 0.62 * r[0], c[1] - 0.3 * r[1]], [c[0] + 0.15 * r[0], c[1] - 0.68 * r[1]], (0.2 * r[1]).max(1.3), S_PALE);
        laid.push((c, r));
    }
    // Grit.
    for k in 0..job.count(260, job.bed) {
        let c = [rng.range(190.0, 1340.0), rng.range(585.0, 772.0)];
        let r = rng.range(1.6, 4.6);
        if laid.iter().any(|(q, s)| (c[0] - q[0]).abs() < s[0] + r + 2.0 && (c[1] - q[1]).abs() < s[1] + r + 2.0) {
            continue;
        }
        let (tone, sheet) = if k % 3 == 0 { (Tone::Stone, S_STONE) } else { (Tone::Deep, S_SHAPE) };
        blot(bin(bins, tone), pool, (c, [r, r * 0.6]), (0.2, 0.0), sheet, job.seed ^ (k as u32 + 900).wrapping_mul(0x1b57));
    }
}

/// The rings a fallen drop left: dark and pale lines in dashes, soft bands
/// between them, the moon's blue where a ring catches it, and hatching
/// that follows the rings.
fn rings(bins: &mut Bins, pool: &Pool, job: &Job) {
    let c = seen(job.jig(RINGS, 60.0, 91), LEVEL);
    let mut rng = Rng(job.seed ^ 0x0c1c);
    if job.pen > 0.0 {
        for (k, r) in RING_R.iter().enumerate() {
            // Soft bands inside the ring.
            for (tone, sheet) in [(Tone::WaterLight, S_LIGHT), (Tone::WaterDark, S_DARK), (Tone::WaterLight, S_LIGHT)] {
                let a = rng.range(0.0, TAU);
                arc(bin(bins, tone), pool, (c, r - rng.range(0.006, 0.016)), (a, a + rng.range(0.7, 1.9)), rng.range(0.0035, 0.0065), sheet);
            }
            // The ring's dark line and the pale one inside it, in dashes.
            for (tone, sheet, inset, w) in [(Tone::Deep, S_LINE, 0.0f32, 0.0012f32), (Tone::Sky, S_PALE, 0.0032, 0.0009)] {
                let mut a = rng.range(0.0, 1.0);
                let end = a + TAU;
                while a < end {
                    let run = rng.range(0.45, 1.5) * job.pen.min(1.0);
                    arc(bin(bins, tone), pool, (c, r - inset), (a, (a + run).min(end)), w * (1.0 - 0.05 * k as f32), sheet);
                    a += run + rng.range(0.07, 0.4);
                }
            }
        }
        // Hatching: fine strokes that follow the rings, out to the lip.
        for k in 0..job.count(520, job.pen) {
            let r = rng.range(0.02, 0.78);
            let a = rng.range(0.0, TAU);
            let run = rng.range(0.018, 0.075) / r.max(0.05);
            let (tone, sheet) = if k % 10 < 7 { (Tone::Deep, S_LINE) } else { (Tone::Sky, S_PALE) };
            arc(bin(bins, tone), pool, (c, r), (a, a + run), rng.range(0.0005, 0.0009), sheet);
        }
    }
    if job.glints > 0.0 {
        // Where a ring catches the moon: which ring, from and to (degrees
        // from +x towards the eye), how wide (m).
        const CAUGHT: [(usize, f32, f32, f32); 11] = [
            (3, 168.0, 202.0, 0.0021),
            (2, 35.0, 120.0, 0.0019),
            (3, 12.0, 48.0, 0.0017),
            (4, 108.0, 150.0, 0.0017),
            (4, 72.0, 100.0, 0.0019),
            (1, 55.0, 115.0, 0.0015),
            (5, 80.0, 110.0, 0.0016),
            (2, 190.0, 215.0, 0.0012),
            (4, 20.0, 42.0, 0.0015),
            (0, 60.0, 130.0, 0.0012),
            (5, 128.0, 146.0, 0.0013),
        ];
        for (ring, from, to, w) in CAUGHT.iter().take(job.count(11, job.glints.min(1.0)).max(1)) {
            let turn = job.vary * rng.range(-0.6, 0.6);
            arc(bin(bins, Tone::Glint), pool, (c, RING_R[*ring] - 0.0016), (from.to_radians() + turn, to.to_radians() + turn), *w, S_GLINT);
        }
    }
}

/// The moon's road: a broken streak of light from the disc towards the
/// eye, white near the moon, the moon's blue with white hearts further on.
fn road(bins: &mut Bins, pool: &Pool, job: &Job) {
    if job.glints <= 0.0 {
        return;
    }
    let shift = job.jig([0.0, 0.0], 30.0, 51)[0];
    // The road's middle at height `py` of the picture (px).
    let middle = |py: f32| -> f32 {
        let k = ROAD.iter().rposition(|p| p[1] <= py).unwrap_or(0).min(ROAD.len() - 2);
        let t = ((py - ROAD[k][1]) / (ROAD[k + 1][1] - ROAD[k][1])).clamp(0.0, 1.0);
        lerp(ROAD[k][0], ROAD[k + 1][0], t) + shift
    };
    let mut rng = Rng(job.seed ^ 0x60ad);
    for _ in 0..job.count(46, job.glints) {
        let py = rng.range(318.0, 446.0);
        let near = (446.0 - py) / 128.0;
        let x = middle(py) + rng.range(-1.0, 1.0) * (10.0 + 26.0 * (1.0 - near));
        let l = rng.range(22.0, 44.0) + 34.0 * near * rng.unit();
        dash(bin(bins, Tone::White), pool, [x - 0.5 * l, py], [x + 0.5 * l, py + rng.range(-1.5, 1.5)], rng.range(2.6, 4.2) + 3.0 * near, S_WHITE);
    }
    for _ in 0..job.count(64, job.glints) {
        let py = rng.range(440.0, 704.0);
        let x = middle(py) + rng.range(-1.0, 1.0) * rng.range(4.0, 40.0);
        let (l, t) = (rng.range(14.0, 60.0), rng.range(2.0, 4.4));
        let tilt = rng.range(-2.0, 2.0);
        if dash(bin(bins, Tone::Glint), pool, [x - 0.5 * l, py], [x + 0.5 * l, py + tilt], t, S_GLINT) && rng.unit() < 0.45 {
            dash(bin(bins, Tone::White), pool, [x - 0.22 * l, py + 0.28 * tilt], [x + 0.22 * l, py + 0.72 * tilt], 0.5 * t, S_WHITE);
        }
    }
}

/// The drops lying round the puddle: each a low dome with an ink foot, a
/// white highlight towards the light and a dark crescent away from it.
fn drops(bins: &mut Bins, rim: &Rim, job: &Job) {
    // The dome's rings: how far up its side each stands (degrees).
    const RISE: [f32; 5] = [0.0, 20.0, 44.0, 68.0, 90.0];
    for (k, d) in DROPS.iter().enumerate() {
        let at = job.jig([d[0], d[1]], 40.0, k as u32 + 131);
        let mut c = seen(at, 0.0);
        let r = 0.5 * (seen([at[0] + 0.5 * d[2], at[1]], 0.0)[0] - seen([at[0] - 0.5 * d[2], at[1]], 0.0)[0]).abs();
        // A drop lies clear of the puddle: moved out from it until it does.
        let out = unit2(c);
        for _ in 0..60 {
            if !inside(&rim.foot, c) && off(&rim.foot, c) > r + 0.004 {
                break;
            }
            c = along(c, out, 0.004);
        }
        let h = 0.52 * r;
        let seg = if d[2] < 18.0 { 8 } else { ((14.0 * job.density.sqrt()) as usize).max(8) };
        // The point of the dome `rise` degrees up its side at heading `a`,
        // `proud` of it, and the way the dome looks there.
        let on = |a: f32, rise: f32, proud: f32| -> (V3, V3) {
            let e = rise.to_radians();
            let normal = norm([e.cos() * a.cos() / r, e.sin() / h, e.cos() * a.sin() / r]);
            (add([c[0] + r * e.cos() * a.cos(), h * e.sin(), c[1] + r * e.cos() * a.sin()], mul(normal, proud)), normal)
        };
        // A patch on the dome between two headings and two rises.
        let patch = |bin: &mut Bin, a: (f32, f32), e: (f32, f32), proud: f32| {
            let (p0, n0) = on(a.0, e.0, proud);
            let (p1, n1) = on(a.1, e.0, proud);
            let (p2, n2) = on(a.1, e.1, proud);
            let (p3, n3) = on(a.0, e.1, proud);
            bin.round_quad([p0, p1, p2, p3], [n0, n1, n2, n3]);
        };
        for s in 0..seg {
            let a = (TAU * s as f32 / seg as f32, TAU * (s + 1) as f32 / seg as f32);
            for b in 0..RISE.len() - 1 {
                let tone = if b == 0 { Tone::Ink } else { Tone::Drop };
                patch(bin(bins, tone), a, (RISE[b], RISE[b + 1]), 0.0);
            }
        }
        if d[2] < 18.0 {
            continue;
        }
        // The highlight on the side towards the light (far and left), and
        // the dark crescent on the side towards the eye and the right.
        let step = TAU / 28.0;
        for s in 0..5 {
            let a = 3.35 + step * s as f32;
            let wide = |i: usize| 9.0 * (1.0 - (i as f32 / 2.5 - 1.0).powi(2)).max(0.0).sqrt();
            let (w0, w1) = (wide(s), wide(s + 1));
            if job.glints > 0.0 {
                let (p0, n0) = on(a, 52.0 - w0, 0.000_12);
                let (p1, n1) = on(a + step, 52.0 - w1, 0.000_12);
                let (p2, n2) = on(a + step, 52.0 + w1, 0.000_12);
                let (p3, n3) = on(a, 52.0 + w0, 0.000_12);
                bin(bins, Tone::White).round_quad([p0, p1, p2, p3], [n0, n1, n2, n3]);
            }
            let b = 0.2 + 1.3 * step * s as f32;
            let (p0, n0) = on(b, 30.0 - 0.9 * w0, 0.000_12);
            let (p1, n1) = on(b + 1.3 * step, 30.0 - 0.9 * w1, 0.000_12);
            let (p2, n2) = on(b + 1.3 * step, 30.0 + 0.9 * w1, 0.000_12);
            let (p3, n3) = on(b, 30.0 + 0.9 * w0, 0.000_12);
            bin(bins, Tone::RimIn).round_quad([p0, p1, p2, p3], [n0, n1, n2, n3]);
        }
        if job.glints > 0.0 {
            patch(bin(bins, Tone::White), (0.75, 1.15), (56.0, 66.0), 0.000_12);
        }
    }
}

/// Ink spatter on the floor round the puddle: specks close under the lip,
/// fewer further out, and a scatter where the reference has one.
fn spatter(bins: &mut Bins, rim: &Rim, job: &Job) {
    let mut rng = Rng(job.seed ^ 0x5ec5);
    let n = rim.foot.len();
    let mut speck = |c: P2, r: f32, turn: f32| {
        if inside(&rim.foot, c) || off(&rim.foot, c) < 0.0028 {
            return;
        }
        let (d, s) = ([turn.cos() * r, turn.sin() * r], [-turn.sin() * r * 0.6, turn.cos() * r * 0.6]);
        bin(bins, Tone::Ink).quad([up(along(c, d, 1.0), FLOOR), up(along(c, s, 1.0), FLOOR), up(along(c, d, -1.0), FLOOR), up(along(c, s, -1.0), FLOOR)], UP);
    };
    for _ in 0..job.count(300, 1.0) {
        let i = rng.pick(n);
        let far = rng.unit();
        let c = along(along(rim.foot[i], rim.inn[i], -(0.004 + 0.034 * far * far)), left(rim.inn[i]), rng.range(-0.004, 0.004));
        speck(c, rng.range(0.0004, 0.0015), rng.range(0.0, TAU));
    }
    let heap = job.jig([415.0, 668.0], 200.0, 171);
    for _ in 0..job.count(60, 1.0) {
        let c = seen([heap[0] + rng.range(-34.0, 34.0), heap[1] + rng.range(-36.0, 36.0)], 0.0);
        speck(c, rng.range(0.0005, 0.0019), rng.range(0.0, TAU));
    }
}

/// A tone's paint under `look`: the paint recipe's solid colour, the water
/// and the lip under a clear coat, the drawn marks (ink, highlights) matt.
fn paint(tone: Tone, seed: u32, look: &Look) -> Surface {
    let lin = |c: [u8; 3]| -> [f32; 3] { std::array::from_fn(|i| (srgb_to_linear(c[i]) * look.gain).clamp(0.0, 1.0)) };
    let matt = matches!(tone, Tone::Ink | Tone::White | Tone::Glint | Tone::RimIn) || look.coat <= 0.0;
    let rough = if matt { 1.0 } else { look.rough };
    let mut s = presets::FINISH_PAINTED_CREAM
        .variant(0)
        .extras(if matt { 0 } else { 1 })
        .set_colour(0, lin(PALETTE[tone as usize]))
        .set_colour(1, lin(PALETTE[Tone::Deep as usize]))
        .set_colour(2, lin(PALETTE[Tone::White as usize]))
        .number(0, rough)
        .number(1, if matt { 0.0 } else { look.coat })
        .number(2, 0.14)
        .number(3, 0.0)
        .seed(seed ^ (tone as u32 + 1).wrapping_mul(0x9e37))
        .scale(1.0);
    s.roughness = rough;
    s
}

/// The puddle's water as a paint for any mesh (a wet road, a gutter, a
/// flooded floor): the water's tone under the default look's clear coat. A
/// game lists the `paint` recipe to draw it. The catalogue's `water.puddle`
/// names the nature module's `water`, which draws a whole water body and
/// carries no recipe block; this is the same thin mirror water as a paint.
pub fn surface(seed: u32) -> Surface {
    paint(Tone::Water, seed, &Look::DEFAULT)
}

/// [`piece`] under a look of your own.
pub fn piece_with(seed: u32, density: f32, look: &Look) -> Vec<Part> {
    let density = density.clamp(0.25, 1.0);
    let job = Job { seed, density, vary: if seed == SEED { 0.0 } else { 1.0 }, glints: look.glints.clamp(0.0, 1.5), pen: look.pen.clamp(0.0, 1.5), bed: look.bed.clamp(0.0, 1.5) };
    let rim = Rim::new(outline(seed, density));
    let pool = Pool { edge: rim.inner() };
    let mut bins: Bins = Default::default();
    bead(&mut bins, &rim, &job);
    water(&mut bins, &pool);
    washes(&mut bins, &pool, &job);
    night(&mut bins, &pool, &job);
    spires(&mut bins, &pool, &job);
    stones(&mut bins, &pool, &job);
    rings(&mut bins, &pool, &job);
    road(&mut bins, &pool, &job);
    drops(&mut bins, &rim, &job);
    spatter(&mut bins, &rim, &job);
    bins.into_iter().zip(ALL).filter(|(b, _)| !b.mesh.indices.is_empty()).map(|(b, t)| Part::surfaced_uv(b.mesh, paint(t, seed, look), b.uvs)).collect()
}

/// The puddle: lying on y = 0 with its middle at the origin, the side the
/// reference view sees it from towards +z. `density` thins the mesh (1 =
/// the default, the High tier).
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
    fn the_puddle_is_whole_and_within_the_budget() {
        let parts = piece(SEED, 1.0);
        assert_eq!(parts.len(), TONES, "every tone drawn");
        let n = tris(&parts);
        println!("puddle triangles: {n}");
        assert!(n > 15_000 && n < 96_000, "triangles {n}");
        let top = lay(S_WHITE) + 0.001;
        for p in &parts {
            assert_eq!(p.uvs.len(), p.mesh.vertices.len(), "a uv for every corner");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())));
            assert!(p.uvs.iter().all(|u| u.iter().all(|x| x.is_finite())));
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            assert!(p.mesh.vertices.iter().all(|v| v[0].abs() < REACH && v[2].abs() < REACH && v[1] > -0.0001 && v[1] < 0.02), "inside its box");
            // Every face looks up or out, never down.
            assert!(p.mesh.vertices.iter().all(|v| v[4] > -0.2), "no face looks down");
        }
        // The painting lies on the water, thin: under two millimetres of it.
        // The water's own tone is its flat top and the mottling of that
        // tone, one sheet of its own over the darker washes.
        let water = &parts[Tone::Water as usize].mesh;
        assert!(water.vertices.iter().all(|v| (v[1] - LEVEL).abs() < 1e-6 || (v[1] - lay(S_MID)).abs() < 1e-6), "the water is flat");
        assert!(water.vertices.iter().any(|v| (v[1] - LEVEL).abs() < 1e-6), "the water's top is there");
        let moon = &parts[Tone::Moon as usize].mesh;
        assert!(moon.vertices.iter().all(|v| v[1] > LEVEL && v[1] < top));
        assert!(top - LEVEL < 0.0035);
    }

    #[test]
    fn the_outline_is_one_closed_pool_and_the_painting_stays_on_the_water() {
        let foot = outline(SEED, 1.0);
        assert!(foot.len() >= 300, "outline points: {}", foot.len());
        // It runs from +x towards +z all the way round (its area is positive).
        let area: f32 = (0..foot.len()).map(|i| cross2(foot[i], foot[(i + 1) % foot.len()])).sum::<f32>() * 0.5;
        println!("puddle area: {area} m2");
        assert!(area > 0.4 && area < 0.8, "area {area}");
        // No stretch of it crosses another.
        let cuts = |a: P2, b: P2, c: P2, d: P2| cross2(sub2(b, a), sub2(c, a)) * cross2(sub2(b, a), sub2(d, a)) < 0.0 && cross2(sub2(d, c), sub2(a, c)) * cross2(sub2(d, c), sub2(b, c)) < 0.0;
        let rim = Rim::new(foot.clone());
        for ring in [&foot, &rim.inner()] {
            let n = ring.len();
            for i in 0..n {
                for j in i + 2..n {
                    if i == 0 && j == n - 1 {
                        continue;
                    }
                    assert!(!cuts(ring[i], ring[(i + 1) % n], ring[j], ring[(j + 1) % n]), "stretches {i} and {j} cross");
                }
            }
        }
        // The water's edge lies inside the outline, a lip's width in.
        let edge = rim.inner();
        assert!(edge.iter().all(|p| inside(&foot, *p) && off(&foot, *p) > 0.2 * BEAD));
        // Every sheet of paint lies on the water, inside the lip; the drops
        // and the spatter lie on the floor outside it.
        let parts = piece(SEED, 1.0);
        for t in [Tone::Sky, Tone::Cloud, Tone::Moon, Tone::Deep, Tone::Stone, Tone::Bed, Tone::WaterDark, Tone::WaterLight] {
            assert!(parts[t as usize].mesh.vertices.iter().all(|v| inside(&edge, [v[0], v[2]]) || off(&edge, [v[0], v[2]]) < 1e-4), "{t:?} off the water");
        }
        assert!(parts[Tone::Drop as usize].mesh.vertices.iter().all(|v| !inside(&foot, [v[0], v[2]])), "a drop lies in the puddle");
        // The reference view's picture comes back from the water: a point
        // laid through `seen` is seen again at its own pixel.
        let p = seen(MOON, LEVEL);
        let (e, t) = (VIEW_EL.to_radians(), (VIEW_FOV * 0.5).to_radians().tan());
        let eye = [VIEW_AIM[0], VIEW_DIST * e.sin(), VIEW_AIM[2] + VIEW_DIST * e.cos()];
        let d = [p[0] - eye[0], LEVEL - eye[1], p[1] - eye[2]];
        let (right, upward, ahead) = (d[0], d[1] * e.cos() - d[2] * e.sin(), -d[1] * e.sin() - d[2] * e.cos());
        let px = [PICTURE[0] * 0.5 + right / ahead / t * PICTURE[1] * 0.5, PICTURE[1] * 0.5 - upward / ahead / t * PICTURE[1] * 0.5];
        assert!((px[0] - MOON[0]).abs() < 0.5 && (px[1] - MOON[1]).abs() < 0.5, "the moon is seen at {px:?}");
    }

    #[test]
    fn the_same_seed_makes_the_same_puddle() {
        let (a, b) = (piece(5, 0.5), piece(5, 0.5));
        assert_eq!(a.len(), b.len());
        for (p, q) in a.iter().zip(&b) {
            assert_eq!(p.mesh.vertices, q.mesh.vertices);
            assert_eq!(p.mesh.indices, q.mesh.indices);
        }
        let c = piece(6, 0.5);
        assert!(a.iter().zip(&c).any(|(p, q)| p.mesh.vertices != q.mesh.vertices), "another seed, another puddle");
        assert_ne!(outline(5, 1.0), outline(SEED, 1.0), "another seed, another outline");
        assert!(tris(&piece(SEED, 0.5)) < tris(&piece(SEED, 1.0)), "a thinner mesh at a lower density");
    }

    #[test]
    fn the_paint_runs_from_ink_to_the_moon_in_one_cold_grey() {
        let look = Look::DEFAULT;
        let lum = |t: Tone| {
            let c = paint(t, SEED, &look).colour(0);
            0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
        };
        let order = [Tone::Ink, Tone::RimIn, Tone::Deep, Tone::WaterDark, Tone::Water, Tone::Bed, Tone::Stone, Tone::StoneLight, Tone::WaterLight, Tone::Sky, Tone::Cloud, Tone::MoonShade, Tone::Moon, Tone::White];
        assert!(order.windows(2).all(|w| lum(w[0]) < lum(w[1])), "from ink to the moon");
        // A cold grey: blue over red in every tone.
        assert!(PALETTE.iter().all(|c| c[2] > c[0]));
        // The paint recipe's solid colour: the water under a clear coat,
        // the ink matt.
        let s = surface(SEED);
        assert_eq!(s.block[0], presets::FINISH_PAINTED_CREAM.block[0], "the paint recipe");
        assert_eq!(s.block[1], 0, "solid");
        assert_eq!(s.block[2] & 1, 1, "the water is coated");
        assert_eq!(paint(Tone::Ink, SEED, &look).block[2] & 1, 0, "ink is matt");
        // The light, the pen work and the bed are geometry: none without
        // their amounts.
        let all = tris(&piece(SEED, 1.0));
        let dull = piece_with(SEED, 1.0, &Look { glints: 0.0, ..look });
        assert!(dull.len() < TONES && tris(&dull) + 300 < all, "the light is geometry");
        assert!(tris(&piece_with(SEED, 1.0, &Look { pen: 0.0, ..look })) + 3000 < all, "the pen work is geometry");
        assert!(tris(&piece_with(SEED, 1.0, &Look { bed: 0.0, ..look })) + 1500 < all, "the bed's stones are geometry");
    }
}
