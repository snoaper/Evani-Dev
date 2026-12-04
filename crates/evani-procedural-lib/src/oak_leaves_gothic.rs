//! Oak leaves, Gothic Hand-Drawn (Evani.commons column 207, 2026-12-03):
//! the catalogue's `leaf.oak` ("Leaves, oak") drawn the way an ink
//! illustration of a cut sprig draws them: seven lobed oak leaves hanging
//! from a short knotted twig, in one cold violet-grey from ink to a pale
//! vein, with every vein, hatch and fleck of pen work standing on the
//! leaves as real geometry. The reference is such a still: the twig's cut
//! stub at the upper right, the twig running down to the left, a leaf up
//! and out to the left, a long one across the upper left, a broad one down
//! the lower left, the biggest hanging down the middle in front, a dark one
//! behind it and one down to the right on a long stalk.
//!
//! The leaf itself is the photoreal oak leaves' blade (column 154,
//! `asset-studio/col154-material-plants-leaves-leaves-oak-photoreal`,
//! copied and adapted): a thin two-faced shell built in rows that run the
//! way its side veins do, so a lobe is the rows round one vein and a sinus
//! the rows between two. Here the sinuses are cut deeper and every lobe's
//! end hooks forward and its margin rolls up toward the viewer, the
//! engraved oak leaf's flourish. The pen work follows the same rows, as a
//! hatching artist's lines follow the surface: a pale midrib edged in ink,
//! a pale side vein along every lobe's own row with veinlets beside it,
//! ink hatching along the rows into each sinus and in from the margin, and
//! pale flecks between the veins (the tone a drawing gives with line
//! density, not with a painted gradient).
//!
//! The paints are the catalogue's own rows: the blades and the pen work
//! are `leaf.oak` (the foliage recipe's single leaf) with its painted veins
//! off (the veins are geometry) and no light through it (an ink drawing has
//! no glow), the twig and buds `bark.oak` drawn smooth, the cut stub the
//! wood recipe's end grain, all in [`PALETTE`]'s greys. A game lists the
//! `foliage`, `bark` and `wood` recipes to draw it.
//!
//! [`sprig`] is the whole sprig, about 0.3 m across and a quarter high, its
//! leaves facing +z, its cut stub up to the right (+x), lowest point just
//! above y = 0.

use std::f32::consts::{PI, TAU};

use evani_procedural::Part;
use evani_procedural::noise::{hash, perlin3, smoothstep};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

/// The sprig's default seed (the column's number).
pub const SEED: u32 = 207;
/// A middling leaf's length (m): an English oak's, 10 to 12 cm.
pub const LEAF: f32 = 0.118;
/// The twig's radius at its cut end (m).
pub const RADIUS: f32 = 0.0034;
/// Metres per pixel of the reference picture (1536 x 1024): the sprig is
/// laid out from the picture, its middle at the picture's middle.
const PX: f32 = 0.000_25;
/// How high the picture's middle stands (m), so the lowest leaf clears the
/// floor.
pub const MIDDLE: f32 = 0.13;
/// A blade's thickness at its midrib (m).
const THICK: f32 = 0.0005;
/// How far the pen work stands off the blade's upper face (m).
const PROUD: f32 = 0.000_18;
/// How far along the midrib the last row leaves it (share of the length):
/// the end lobe is the fan of rows beyond.
const FAN: f32 = 0.86;
/// A blade's rows at density 1 for a leaf of [`LEAF`], and its columns from
/// the midrib to the margin.
const ROWS: f32 = 76.0;
const COLS: usize = 13;
/// The twig's rings, one every this far (m) at density 1, and its corners.
const RING: f32 = 0.0013;
const SIDES: usize = 10;

/// How many paints the sprig uses.
pub const TONES: usize = 10;

/// Which paint a part takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// The leaves in the middle of the sprig.
    Leaf = 0,
    /// The leaves behind, in shadow.
    Deep = 1,
    /// The leaves in front, catching the key light.
    Pale = 2,
    /// The leaf stalks.
    Stalk = 3,
    /// The twig.
    Bark = 4,
    /// The buds.
    Bud = 5,
    /// The cut stub's wood.
    Wood = 6,
    /// Ink: the hatching and the lines beside the midrib.
    Ink = 7,
    /// The pale veins.
    Vein = 8,
    /// The pale flecks between the veins.
    Fleck = 9,
}

/// The catalogue's `leaf.oak` row, as its own encoder writes it (a test
/// checks it against the catalogue).
pub const LEAF_ROW: Surface = presets::LEAF_OAK;
/// The catalogue's `bark.oak` row (checked the same way).
pub const BARK_ROW: Surface = presets::BARK_OAK;

/// The tones' colours (sRGB bytes), three a tone (colour, its variation,
/// its pale): one cold violet-grey from ink to a pale vein, each as dark as
/// it must be to draw at the reference's tone under the studio's key.
pub const PALETTE: [[[u8; 3]; 3]; TONES] = [
    [[66, 67, 75], [57, 58, 66], [99, 100, 108]],
    [[44, 45, 53], [37, 38, 46], [77, 78, 86]],
    [[78, 79, 87], [66, 67, 75], [116, 117, 125]],
    [[56, 54, 61], [42, 41, 48], [80, 78, 86]],
    [[49, 48, 53], [28, 27, 32], [74, 73, 78]],
    [[44, 42, 49], [27, 26, 31], [69, 67, 74]],
    [[110, 108, 114], [76, 74, 80], [128, 126, 132]],
    [[10, 10, 14], [10, 10, 14], [10, 10, 14]],
    [[142, 144, 154], [134, 136, 146], [142, 144, 154]],
    [[112, 114, 124], [104, 106, 116], [112, 114, 124]],
];

/// How the sprig is painted and drawn: every value a game or a studio may
/// tune.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// A multiplier on every tone of the leaves, stalks and twig (1:
    /// [`PALETTE`] as it is); the pen work keeps its own.
    pub gain: f32,
    /// How much pen work is drawn (1: all of it, 0: none).
    pub pen: f32,
    /// How far each lobe's end hooks forward (1: as scored).
    pub curl: f32,
}

impl Look {
    /// The look the sprig is scored at.
    pub const DEFAULT: Look = Look {
        gain: 1.0,
        pen: 1.0,
        curl: 1.0,
    };
}

/// A colour from sRGB bytes, times `gain`, into colour `k` of `s`.
fn col(s: Surface, k: usize, c: [u8; 3], gain: f32) -> Surface {
    s.set_colour(
        k,
        std::array::from_fn(|i| (srgb_to_linear(c[i]) * gain).clamp(0.0, 1.0)),
    )
}

/// The blades' and the pen work's paint: the catalogue's `leaf.oak` with
/// its painted veins and its light through it off (both drawn otherwise),
/// matt, no dry rim, a paler underside, in tone `t`'s three greys. A pen
/// tone keeps no variation: one flat ink.
fn blade_paint(seed: u32, t: Tone, look: &Look) -> Surface {
    let pen = matches!(t, Tone::Ink | Tone::Vein | Tone::Fleck);
    let s = LEAF_ROW
        .seed(seed ^ (t as u32 + 1).wrapping_mul(0x9e37))
        .extras(0)
        .number(0, if pen { 0.0 } else { 0.45 })
        .number(2, 0.0)
        .number(3, 0.1)
        .number(4, 0.0)
        .number(7, 0.6)
        .scale(1.0);
    let p = PALETTE[t as usize];
    let gain = if pen { 1.0 } else { look.gain };
    col(col(col(s, 0, p[0], gain), 1, p[1], gain), 2, p[2], gain)
}

/// The oak leaves as a paint for any leaf card: the middle tone under the
/// default look. A game lists the `foliage` recipe to draw it.
pub fn leaves(seed: u32) -> Surface {
    blade_paint(seed, Tone::Leaf, &Look::DEFAULT)
}

/// The twig's bark: the catalogue's `bark.oak` drawn smooth (variant 2: a
/// young shoot has no furrows) in tone `t`'s greys. Its uv: u once round
/// the twig, v along it in turns of its base girth.
fn bark_paint(seed: u32, t: Tone, look: &Look) -> Surface {
    let s = BARK_ROW
        .seed(seed ^ (t as u32 + 1).wrapping_mul(0x9e37))
        .variant(2)
        .number(1, 0.2)
        .number(5, 0.0)
        .number(7, 0.0)
        .scale(1.0);
    let p = PALETTE[t as usize];
    col(
        col(col(s, 0, p[0], look.gain), 1, p[1], look.gain),
        2,
        p[2],
        look.gain,
    )
}

/// The cut stub: the wood recipe's end grain (variant 2: rings round the
/// pith), pale grey. Its uv: metres from the pith over 1 cm.
fn wood_paint(seed: u32, look: &Look) -> Surface {
    let s = presets::TIMBER_OAK
        .seed(seed)
        .variant(2)
        .extras(0)
        .number(1, 0.056)
        .number(3, 0.45)
        .number(4, 0.0)
        .scale(0.01);
    let p = PALETTE[Tone::Wood as usize];
    col(col(s, 0, p[0], look.gain), 1, p[1], look.gain)
}

/// The paint of each part (index = [`Tone`]).
fn surfaces(seed: u32, look: &Look) -> [Surface; TONES] {
    [
        blade_paint(seed, Tone::Leaf, look),
        blade_paint(seed, Tone::Deep, look),
        blade_paint(seed, Tone::Pale, look),
        blade_paint(seed, Tone::Stalk, look),
        bark_paint(seed, Tone::Bark, look),
        bark_paint(seed, Tone::Bud, look),
        wood_paint(seed, look),
        blade_paint(seed, Tone::Ink, look),
        blade_paint(seed, Tone::Vein, look),
        blade_paint(seed, Tone::Fleck, look),
    ]
}

/// A point of the reference picture (pixels from its top left) `z` (m)
/// toward the viewer, in the sprig's metres.
fn px(x: f32, y: f32, z: f32) -> [f32; 3] {
    [(x - 768.0) * PX, MIDDLE + (512.0 - y) * PX, z]
}

fn scale(a: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(v: [f32; 3]) -> [f32; 3] {
    let l = dot(v, v).sqrt();
    if l > 1e-12 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0, 1.0, 0.0]
    }
}

fn lerp(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

fn lerp3(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    add(a, scale(sub(b, a), k))
}

/// `p` kept at or above `lo`.
fn above(p: [f32; 3], lo: f32) -> [f32; 3] {
    [p[0], p[1].max(lo), p[2]]
}

/// `v` turned about the unit `axis` by `a` (rad).
fn turn(v: [f32; 3], axis: [f32; 3], a: f32) -> [f32; 3] {
    let (s, c) = a.sin_cos();
    add(
        add(scale(v, c), scale(cross(axis, v), s)),
        scale(axis, dot(axis, v) * (1.0 - c)),
    )
}

/// Two unit directions square to the unit `d` and to each other.
fn basis(d: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let e1 = norm(cross(
        d,
        if d[1].abs() < 0.9 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        },
    ));
    (e1, cross(d, e1))
}

/// A seeded number in [0, 1) from `h`.
fn unit_of(h: u32) -> f32 {
    (h >> 8) as f32 / (1u32 << 24) as f32
}

/// Seeded numbers in [0, 1), one after another.
struct Rng(u32);

impl Rng {
    fn unit(&mut self) -> f32 {
        self.0 = hash(self.0.wrapping_add(0x9e37_79b9));
        unit_of(self.0)
    }

    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}

/// One paint's mesh and the uv of each corner.
#[derive(Default)]
struct Bin {
    m: Mesh,
    uv: Vec<[f32; 2]>,
}

impl Bin {
    fn vert(&mut self, p: [f32; 3], n: [f32; 3], uv: [f32; 2]) -> u32 {
        self.m.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
        self.uv.push(uv);
        (self.m.vertices.len() - 1) as u32
    }

    /// A triangle of these corners, wound to face the way their normals do.
    fn tri(&mut self, a: u32, b: u32, c: u32) {
        let v = |i: u32| self.m.vertices[i as usize];
        let (va, vb, vc) = (v(a), v(b), v(c));
        let (pa, pb, pc) = (
            [va[0], va[1], va[2]],
            [vb[0], vb[1], vb[2]],
            [vc[0], vc[1], vc[2]],
        );
        let f = cross(sub(pb, pa), sub(pc, pa));
        if dot(f, f) < 1e-28 {
            return;
        }
        let n = [
            va[3] + vb[3] + vc[3],
            va[4] + vb[4] + vc[4],
            va[5] + vb[5] + vc[5],
        ];
        let order = if dot(f, n) < 0.0 {
            [a, c, b]
        } else {
            [a, b, c]
        };
        self.m.indices.extend_from_slice(&order);
    }

    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.tri(a, b, c);
        self.tri(a, c, d);
    }
}

/// A point along a spine: its centre, radius, way along (`t`), the way up
/// square to it (`n`) and the side (`b`).
#[derive(Debug, Clone, Copy)]
struct Frame {
    c: [f32; 3],
    r: f32,
    t: [f32; 3],
    n: [f32; 3],
    b: [f32; 3],
}

/// A centre line: points along it with their radius.
struct Spine {
    c: Vec<[f32; 3]>,
    r: Vec<f32>,
    arc: Vec<f32>,
    t: Vec<[f32; 3]>,
}

impl Spine {
    /// `n` + 1 points of `f` over [0, 1] (its centre and radius).
    fn from(n: usize, f: impl Fn(f32) -> ([f32; 3], f32)) -> Spine {
        let n = n.max(1);
        let (mut c, mut r) = (Vec::with_capacity(n + 1), Vec::with_capacity(n + 1));
        for i in 0..=n {
            let (p, rr) = f(i as f32 / n as f32);
            c.push(p);
            r.push(rr);
        }
        let mut arc = vec![0.0; n + 1];
        for i in 1..=n {
            let d = sub(c[i], c[i - 1]);
            arc[i] = arc[i - 1] + dot(d, d).sqrt();
        }
        let t = (0..=n)
            .map(|i| norm(sub(c[(i + 1).min(n)], c[i.saturating_sub(1)])))
            .collect();
        Spine { c, r, arc, t }
    }

    fn length(&self) -> f32 {
        self.arc.last().copied().unwrap_or(0.0)
    }

    /// The frame at arc length `a` from the start.
    fn at(&self, a: f32) -> Frame {
        let last = self.c.len() - 1;
        let a = a.clamp(0.0, self.length());
        let i = self
            .arc
            .partition_point(|&x| x <= a)
            .saturating_sub(1)
            .min(last - 1);
        let k = ((a - self.arc[i]) / (self.arc[i + 1] - self.arc[i]).max(1e-9)).clamp(0.0, 1.0);
        let t = norm(lerp3(self.t[i], self.t[i + 1], k));
        let n = norm(sub([0.0, 1.0, 0.0], scale(t, t[1])));
        Frame {
            c: lerp3(self.c[i], self.c[i + 1], k),
            r: self.r[i] + (self.r[i + 1] - self.r[i]) * k,
            t,
            n,
            b: cross(t, n),
        }
    }
}

/// A point of the smooth curve through `p` at `s` (0 its first point, 1 its
/// last): a Catmull-Rom spline, each span the same share.
fn through(p: &[[f32; 3]], s: f32) -> [f32; 3] {
    let spans = p.len() - 1;
    let x = (s.clamp(0.0, 1.0) * spans as f32).min(spans as f32 - 1e-4);
    let (i, u) = (x.floor() as usize, x.fract());
    let at = |k: isize| p[(i as isize + k).clamp(0, spans as isize) as usize];
    let (p0, p1, p2, p3) = (at(-1), at(0), at(1), at(2));
    std::array::from_fn(|c| {
        0.5 * (2.0 * p1[c]
            + (p2[c] - p0[c]) * u
            + (2.0 * p0[c] - 5.0 * p1[c] + 4.0 * p2[c] - p3[c]) * u * u
            + (3.0 * p1[c] - p0[c] - 3.0 * p2[c] + p3[c]) * u * u * u)
    })
}

/// The twig's radius at arc length `a`, swollen a little at each node
/// (`nodes`: arc lengths).
fn swell(a: f32, nodes: &[f32]) -> f32 {
    1.0 + nodes
        .iter()
        .map(|n| 0.16 * (-((a - n) / 0.0035).powi(2)).exp())
        .fold(0.0, f32::max)
}

/// A point of the twig's surface at `u` (turns round) at the frame at arc
/// length `a`: a little uneven, with faint ridges running along it.
fn twig_point(f: &Frame, u: f32, a: f32, nodes: &[f32], seed: u32) -> [f32; 3] {
    let (s, c) = (TAU * u).sin_cos();
    let out = add(scale(f.n, c), scale(f.b, s));
    let bump = 0.05 * perlin3([c * 1.8, s * 1.8, a * 70.0], seed)
        + 0.025 * (5.0 * TAU * u + a * 40.0).sin();
    above(
        add(f.c, scale(out, f.r * swell(a, nodes) * (1.0 + bump))),
        0.0,
    )
}

/// The twig: a tube along its spine, closed in a point at its tip (inside
/// the buds).
fn twig(bin: &mut Bin, sp: &Spine, nodes: &[f32], density: f32, seed: u32) {
    let len = sp.length();
    let rings = ((len * density / RING).ceil() as usize).max(8);
    let girth = TAU * sp.r[0];
    let mut grid: Vec<Vec<[f32; 3]>> = Vec::with_capacity(rings + 1);
    let mut centres = Vec::with_capacity(rings + 1);
    for i in 0..=rings {
        let a = len * i as f32 / rings as f32;
        let f = sp.at(a);
        let mut ring: Vec<[f32; 3]> = (0..SIDES)
            .map(|j| twig_point(&f, j as f32 / SIDES as f32, a, nodes, seed))
            .collect();
        ring.push(ring[0]);
        grid.push(ring);
        centres.push(f.c);
    }
    let mut prev: Vec<u32> = Vec::new();
    for i in 0..=rings {
        let a = len * i as f32 / rings as f32;
        let (lo, hi) = (i.saturating_sub(1), (i + 1).min(rings));
        let ring: Vec<u32> = (0..=SIDES)
            .map(|j| {
                let p = grid[i][j];
                let along = sub(grid[hi][j], grid[lo][j]);
                let round = sub(grid[i][(j + 1) % SIDES], grid[i][(j + SIDES - 1) % SIDES]);
                let mut n = norm(cross(round, along));
                if dot(n, sub(p, centres[i])) < 0.0 {
                    n = scale(n, -1.0);
                }
                bin.vert(p, n, [j as f32 / SIDES as f32, a / girth])
            })
            .collect();
        if !prev.is_empty() {
            for j in 0..SIDES {
                bin.quad(prev[j], prev[j + 1], ring[j + 1], ring[j]);
            }
        }
        prev = ring;
    }
    let f = sp.at(len);
    let tip = bin.vert(
        add(f.c, scale(f.t, f.r * 0.6)),
        f.t,
        [0.5, len / girth + 0.1],
    );
    for j in 0..SIDES {
        bin.tri(prev[j], prev[j + 1], tip);
    }
}

/// The twig's cut end: a rim of bark from its edge in to the wood, and the
/// wood inside it, cut a little raggedly.
fn cut_end(bins: &mut [Bin; TONES], sp: &Spine, nodes: &[f32], seed: u32) {
    let f = sp.at(0.0);
    let back = scale(f.t, -1.0);
    let rw = 0.82 * f.r;
    let dir = |j: usize| {
        let th = TAU * j as f32 / SIDES as f32;
        (add(scale(f.n, th.cos()), scale(f.b, th.sin())), th)
    };
    let fibre = |q: f32, th: f32| {
        let (s, c) = th.sin_cos();
        0.00018 * perlin3([c * 2.5 * q, s * 2.5 * q, 3.1], seed ^ 0x77) + 0.00012 * q * q
    };
    let rim = &mut bins[Tone::Bark as usize];
    let (mut outer, mut inner) = (Vec::with_capacity(SIDES + 1), Vec::with_capacity(SIDES + 1));
    for j in 0..=SIDES {
        let (out, th) = dir(j % SIDES);
        let p = twig_point(&f, (j % SIDES) as f32 / SIDES as f32, 0.0, nodes, seed);
        let n = norm(add(back, scale(out, 0.35)));
        outer.push(rim.vert(p, n, [j as f32 / SIDES as f32, 0.0]));
        let q = add(add(f.c, scale(out, rw)), scale(back, fibre(1.0, th) * 0.5));
        inner.push(rim.vert(above(q, 0.0), n, [j as f32 / SIDES as f32, 0.05]));
    }
    for j in 0..SIDES {
        rim.quad(outer[j], outer[j + 1], inner[j + 1], inner[j]);
    }
    let wood = &mut bins[Tone::Wood as usize];
    let mut prev: Vec<u32> = Vec::new();
    for q in [1.0f32, 0.66, 0.33] {
        let ring: Vec<u32> = (0..=SIDES)
            .map(|j| {
                let (out, th) = dir(j % SIDES);
                let p = add(add(f.c, scale(out, rw * q)), scale(back, fibre(q, th)));
                let d = sub(p, f.c);
                wood.vert(above(p, 0.0), back, [dot(d, f.n), dot(d, f.b)])
            })
            .collect();
        if !prev.is_empty() {
            for j in 0..SIDES {
                wood.quad(prev[j], prev[j + 1], ring[j + 1], ring[j]);
            }
        }
        prev = ring;
    }
    let pith = wood.vert(add(f.c, scale(back, fibre(0.0, 0.0))), back, [0.0, 0.0]);
    for j in 0..SIDES {
        wood.tri(pith, prev[j], prev[j + 1]);
    }
}

/// A spindle along the unit `axis` from `base`: `len` long, `rad` at its
/// widest (a third of the way), rounded at its base and pointed at its tip,
/// faintly ribbed by its scales, `sides` corners round and `rings` rings (a
/// bud).
#[allow(clippy::too_many_arguments)]
fn spindle(
    bin: &mut Bin,
    base: [f32; 3],
    axis: [f32; 3],
    len: f32,
    rad: f32,
    sides: usize,
    rings: usize,
    v0: f32,
) {
    let (e1, e2) = basis(axis);
    let prof = |t: f32| {
        if t < 0.35 {
            rad * (0.5 + 0.5 * (t / 0.35).sqrt())
        } else {
            rad * ((1.0 - t) / 0.65).max(0.0).powf(0.7)
        }
    };
    let girth = TAU * rad;
    let mut prev: Vec<u32> = Vec::new();
    for i in 0..rings {
        let t = i as f32 / rings as f32;
        let slope = (prof((t + 0.02).min(1.0)) - prof((t - 0.02).max(0.0))) / (0.04 * len);
        let ring: Vec<u32> = (0..=sides)
            .map(|j| {
                let (s, c) = (TAU * j as f32 / sides as f32).sin_cos();
                let out = add(scale(e1, c), scale(e2, s));
                // Overlapping bud scales: five faint ribs spiralling up it.
                let rib =
                    1.0 + 0.07 * (5.0 * TAU * (j % sides) as f32 / sides as f32 + t * 9.0).sin();
                let p = add(add(base, scale(axis, t * len)), scale(out, prof(t) * rib));
                bin.vert(
                    above(p, 0.0),
                    norm(sub(out, scale(axis, slope))),
                    [j as f32 / sides as f32, v0 + t * len / girth],
                )
            })
            .collect();
        if !prev.is_empty() {
            for j in 0..sides {
                bin.quad(prev[j], prev[j + 1], ring[j + 1], ring[j]);
            }
        }
        prev = ring;
    }
    let tip = bin.vert(
        above(add(base, scale(axis, len)), 0.0),
        axis,
        [0.5, v0 + len / girth],
    );
    for j in 0..sides {
        bin.tri(prev[j], prev[j + 1], tip);
    }
}

/// A round tube from `a` to `c`, bowed through `b`, its radius from `r0` to
/// `r1`: a leaf stalk, swollen where it leaves the twig.
fn stalk(bin: &mut Bin, a: [f32; 3], b: [f32; 3], c: [f32; 3], r0: f32, r1: f32) {
    const RINGS: usize = 7;
    const ROUND: usize = 6;
    let at = |t: f32| {
        add(
            add(
                scale(a, (1.0 - t) * (1.0 - t)),
                scale(b, 2.0 * t * (1.0 - t)),
            ),
            scale(c, t * t),
        )
    };
    let mut prev: Vec<u32> = Vec::new();
    for i in 0..=RINGS {
        let t = i as f32 / RINGS as f32;
        let p = at(t);
        let d = norm(sub(at((t + 0.05).min(1.0)), at((t - 0.05).max(0.0))));
        let (e1, e2) = basis(d);
        let r = lerp(r0, r1, t) * (1.0 + 0.5 * (-(t / 0.18).powi(2)).exp());
        let ring: Vec<u32> = (0..=ROUND)
            .map(|j| {
                let (s, co) = (TAU * j as f32 / ROUND as f32).sin_cos();
                let out = add(scale(e1, co), scale(e2, s));
                bin.vert(
                    above(add(p, scale(out, r)), 0.0),
                    out,
                    [0.4 + 0.2 * j as f32 / ROUND as f32, 0.5 + 0.2 * t],
                )
            })
            .collect();
        if !prev.is_empty() {
            for j in 0..ROUND {
                bin.quad(prev[j], prev[j + 1], ring[j + 1], ring[j]);
            }
        }
        prev = ring;
    }
}

/// How far a row reaches from the midrib to the tips of the lobes (share of
/// the leaf's length) at `t` along the leaf (0 its base, 1 its tip): a
/// wedge of a base, widest past the middle, narrowing to a waist and then
/// the end lobe, an oval round the midrib's end (the rows fan round it).
fn envelope(t: f32) -> f32 {
    const E: [(f32, f32); 18] = [
        (0.0, 0.012),
        (0.04, 0.05),
        (0.1, 0.1),
        (0.2, 0.2),
        (0.34, 0.275),
        (0.48, 0.31),
        (0.58, 0.31),
        (0.66, 0.28),
        (0.74, 0.235),
        (0.78, 0.205),
        (0.84, 0.115),
        (0.87, 0.116),
        (0.9, 0.123),
        (0.92, 0.141),
        (0.94, 0.153),
        (0.96, 0.158),
        (0.98, 0.153),
        (1.0, 0.14),
    ];
    for w in E.windows(2) {
        if t <= w[1].0 {
            return lerp(
                w[0].1,
                w[1].1,
                ((t - w[0].0) / (w[1].0 - w[0].0)).clamp(0.0, 1.0),
            );
        }
    }
    0.14
}

/// The angle a row leaves the midrib at (rad from the way to the tip): the
/// side veins' angle, wide at the base, closing toward the tip, and turning
/// into the midrib's own way over the end lobe's fan.
fn vein_angle(t: f32) -> f32 {
    let th = 60.0 + 18.0 * (1.0 - t.min(0.84)).powi(2);
    let fan = if t > 0.84 {
        1.0 - ((t - 0.84) / 0.16).powf(2.5)
    } else {
        1.0
    };
    (th * fan).to_radians()
}

/// One side of a leaf's outline: where its lobes' veins leave the midrib
/// (share of the leaf's length; the last entry closes the end lobe), each
/// lobe's size and how deep the sinus after it is cut, how far each lobe's
/// end lifts or drops, and the margin's wave.
struct Side {
    c: Vec<f32>,
    /// How far each lobe's own vein reaches (share of the leaf's length),
    /// and how far the row at the bottom of the sinus after it does.
    r: Vec<f32>,
    s: Vec<f32>,
    g0: f32,
    curl: Vec<f32>,
    wave: f32,
    phase: f32,
    wide: f32,
    seed: u32,
}

/// Where a row stands among a side's lobes.
#[derive(Debug, Clone, Copy)]
struct Place {
    /// The painted vein count: a whole number on each lobe's own vein (and
    /// once more inside the end lobe).
    vein: f32,
    /// The lobe whose vein is nearest and the offset from it (-1 the sinus
    /// before it, 0 its vein, 1 the sinus after it); `None` before the first
    /// sinus and on the end lobe.
    lobe: Option<(usize, f32)>,
    /// How far between two veins (0 on a vein, 0.5 the sinus).
    between: f32,
    /// How far the row reaches (share of the leaf's length).
    reach: f32,
}

impl Side {
    fn new(lobes: usize, wide: f32, rng: &mut Rng) -> Side {
        let n = lobes.max(2);
        let step = (0.78 - 0.2) / (n - 1) as f32;
        let mut c: Vec<f32> = (0..n)
            .map(|k| 0.2 + step * k as f32 + rng.range(-0.22, 0.22) * step)
            .collect();
        // (The end lobe: the oval past the waist.)
        c.push(0.9);
        let g: Vec<f32> = (0..n).map(|_| rng.range(0.9, 1.1)).collect();
        // The engraved oak's sinuses are cut a quarter to two fifths of the way in:
        // its lobes are broad and round, not fingers.
        let d: Vec<f32> = (0..n).map(|_| rng.range(0.26, 0.42)).collect();
        let r: Vec<f32> = (0..n)
            .map(|k| envelope(c[k]) * Self::wider(wide, c[k]) * g[k])
            .collect();
        let s = (0..n)
            .map(|k| {
                if k + 1 < n {
                    (1.0 - d[k]) * r[k].min(r[k + 1])
                } else {
                    (1.0 - 0.3 * d[k]) * r[k].min(envelope(c[n]))
                }
            })
            .collect();
        let curl = (0..=n).map(|_| rng.range(0.03, 0.09)).collect();
        Side {
            c,
            r,
            s,
            g0: g[0],
            curl,
            wave: rng.range(0.02, 0.04),
            phase: rng.range(0.0, TAU),
            wide,
            seed: (rng.unit() * 65535.0) as u32,
        }
    }

    /// How much wider than the envelope a leaf of width `wide` is at `t`
    /// (not at the tip, where the two sides meet).
    fn wider(wide: f32, t: f32) -> f32 {
        lerp(wide / 0.57, 1.0, smoothstep(0.8, 0.95, t))
    }

    fn lobes(&self) -> usize {
        self.c.len() - 1
    }

    /// The row at `t` along the leaf. A lobe is laid round its own vein:
    /// its end is square to the vein (rows ahead of the vein reach less far,
    /// rows behind it further) and falls away on both sides, as a wave does,
    /// to the rows at the bottoms of the sinuses beside it, so its end and
    /// the sinuses are round and a lobe leans the way its vein runs.
    fn place(&self, t: f32) -> Place {
        let n = self.lobes();
        let c = &self.c;
        // (Uneven, but not at the tip, where the two sides meet.)
        let env = envelope(t)
            * Self::wider(self.wide, t)
            * (1.0
                + 0.035
                    * perlin3([t * 23.0, 0.37, 1.9], self.seed)
                    * (1.0 - smoothstep(0.84, 1.0, t)));
        let th = vein_angle(t);
        let round = |x: f32| (0.5 * PI * x.abs().min(1.0).powi(2)).sin().powi(2);
        if t < c[0] {
            // The wedge of the base runs into the first lobe's near side.
            let x = (t - c[0]) / (0.5 * (c[1] - c[0]));
            let top = self.r[0] - FAN * (t - c[0]) * th.cos();
            return Place {
                vein: (t - c[0]) / (c[1] - c[0]),
                lobe: None,
                between: 0.0,
                reach: lerp(top, env * self.g0, round(x)).max(0.01),
            };
        }
        let k = (0..n).rfind(|&k| t >= c[k]).unwrap_or(0);
        let last = k == n - 1;
        let u = ((t - c[k]) / (c[k + 1] - c[k])).min(1.0);
        // The end lobe takes one more pair of veins, two thirds of the way
        // to the tip, and the count ends half way to the next whole number
        // (no painted vein along the tip itself).
        let vein = k as f32
            + if last {
                1.5 * (t - c[k]) / (1.0 - c[k])
            } else {
                u
            };
        if u >= 1.0 {
            return Place {
                vein,
                lobe: None,
                between: 0.0,
                reach: env,
            };
        }
        let (kk, x) = if u < 0.5 {
            (k, 2.0 * u)
        } else {
            (k + 1, 2.0 * (u - 1.0))
        };
        let top = if kk == n {
            env
        } else {
            self.r[kk] - FAN * (t - c[kk]) * th.cos()
        };
        Place {
            vein,
            lobe: (kk < n).then_some((kk, x)),
            between: u.min(1.0 - u),
            reach: lerp(top, self.s[k], round(x)).max(0.01),
        }
    }
}

/// A leaf blade's centre line: points along its midrib with the way along
/// (`t`), the way its upper face looks (`n`) and its side (`s`), bent toward
/// its underside over its length (more toward the tip) and twisted.
struct Midrib {
    c: Vec<[f32; 3]>,
    t: Vec<[f32; 3]>,
    n: Vec<[f32; 3]>,
    s: Vec<[f32; 3]>,
}

impl Midrib {
    const STEPS: usize = 64;

    fn new(base: [f32; 3], t0: [f32; 3], n0: [f32; 3], len: f32, droop: f32, twist: f32) -> Midrib {
        let s0 = cross(t0, n0);
        let k = Self::STEPS;
        let (mut c, mut t, mut n, mut s) = (
            Vec::with_capacity(k + 1),
            Vec::with_capacity(k + 1),
            Vec::with_capacity(k + 1),
            Vec::with_capacity(k + 1),
        );
        let mut p = base;
        for i in 0..=k {
            let x = i as f32 / k as f32;
            // Two thirds of the bend evenly, a third gathered at the tip.
            let phi = droop * (0.67 * x + 0.33 * x * x * x);
            let (sp, cp) = phi.sin_cos();
            let ti = sub(scale(t0, cp), scale(n0, sp));
            let ni = add(scale(t0, sp), scale(n0, cp));
            let (sw, cw) = (twist * x).sin_cos();
            if i > 0 {
                p = add(p, scale(ti, len / k as f32));
            }
            c.push(p);
            t.push(ti);
            s.push(add(scale(s0, cw), scale(ni, sw)));
            n.push(sub(scale(ni, cw), scale(s0, sw)));
        }
        Midrib { c, t, n, s }
    }

    /// The point `a` (share of the length) along it, `b` (m) to its side and
    /// `z` (m) off its upper face, and the way up there.
    fn at(&self, a: f32, b: f32, z: f32) -> ([f32; 3], [f32; 3]) {
        let x = a.clamp(0.0, 1.0) * Self::STEPS as f32;
        let i = (x.floor() as usize).min(Self::STEPS - 1);
        let k = x - i as f32;
        let (n, s) = (
            norm(lerp3(self.n[i], self.n[i + 1], k)),
            norm(lerp3(self.s[i], self.s[i + 1], k)),
        );
        // Past either end (a lobe's tip can reach a little beyond): straight on.
        let over = a - a.clamp(0.0, 1.0);
        let c = add(
            lerp3(self.c[i], self.c[i + 1], k),
            scale(
                self.t[if over > 0.0 { Self::STEPS } else { 0 }],
                over * self.len(),
            ),
        );
        (add(add(c, scale(s, b)), scale(n, z)), n)
    }

    fn len(&self) -> f32 {
        let d = sub(self.c[1], self.c[0]);
        dot(d, d).sqrt() * Self::STEPS as f32
    }
}

/// One leaf of the sprig: where its stalk leaves the twig (share of the
/// twig's length from the cut stub), where its blade starts and where its
/// tip lies (the reference's pixels), how far toward the viewer it hangs
/// (m), the way its upper face looks, its width (share of its length), how
/// far it bends over its length toward its underside (rad), how steeply its
/// halves fold up from the midrib, its twist (rad), its lobes a side and
/// its paint.
#[derive(Debug, Clone, Copy)]
struct Spec {
    at: f32,
    base: [f32; 2],
    tip: [f32; 2],
    z: f32,
    face: [f32; 3],
    wide: f32,
    droop: f32,
    fold: f32,
    twist: f32,
    lobes: usize,
    tone: Tone,
}

/// The sprig's seven leaves, as the reference shows them: one up and out
/// to the left, a long one across the upper left, a broad one down the
/// lower left, the biggest hanging down the middle in front of a dark one,
/// one down to the right on a long stalk and a small dark one tucked under
/// the twig.
const LEAVES: [Spec; 7] = [
    Spec {
        at: 0.74,
        base: [884.0, 262.0],
        tip: [556.0, 92.0],
        z: -0.004,
        face: [0.05, 0.35, 0.94],
        wide: 0.6,
        droop: 0.22,
        fold: 0.12,
        twist: 0.12,
        lobes: 4,
        tone: Tone::Leaf,
    },
    Spec {
        at: 0.96,
        base: [792.0, 332.0],
        tip: [232.0, 318.0],
        z: 0.008,
        face: [0.0, 0.5, 0.87],
        wide: 0.5,
        droop: 0.2,
        fold: 0.1,
        twist: -0.1,
        lobes: 5,
        tone: Tone::Pale,
    },
    Spec {
        at: 0.93,
        base: [752.0, 402.0],
        tip: [202.0, 652.0],
        z: -0.006,
        face: [-0.1, 0.25, 0.96],
        wide: 0.62,
        droop: 0.25,
        fold: 0.12,
        twist: 0.1,
        lobes: 4,
        tone: Tone::Leaf,
    },
    Spec {
        at: 1.0,
        base: [826.0, 372.0],
        tip: [478.0, 936.0],
        z: 0.02,
        face: [0.0, 0.2, 0.98],
        wide: 0.64,
        droop: 0.3,
        fold: 0.1,
        twist: -0.08,
        lobes: 5,
        tone: Tone::Pale,
    },
    Spec {
        at: 0.88,
        base: [928.0, 392.0],
        tip: [968.0, 892.0],
        z: -0.016,
        face: [0.15, 0.15, 0.98],
        wide: 0.56,
        droop: 0.25,
        fold: 0.15,
        twist: 0.12,
        lobes: 4,
        tone: Tone::Deep,
    },
    Spec {
        at: 0.5,
        base: [1074.0, 318.0],
        tip: [1306.0, 690.0],
        z: -0.002,
        face: [0.1, 0.3, 0.95],
        wide: 0.62,
        droop: 0.25,
        fold: 0.12,
        twist: -0.12,
        lobes: 4,
        tone: Tone::Leaf,
    },
    Spec {
        at: 0.82,
        base: [896.0, 292.0],
        tip: [756.0, 300.0],
        z: -0.022,
        face: [0.0, 0.4, 0.92],
        wide: 0.55,
        droop: 0.2,
        fold: 0.15,
        twist: 0.0,
        lobes: 3,
        tone: Tone::Deep,
    },
];

/// The twig's centre line: from its cut stub at the upper right it runs
/// down to the left, knotted at its nodes, to its tip among the stalks.
fn twig_spine(rng: &mut Rng) -> Spine {
    let mut p = [
        px(1170.0, 158.0, 0.002),
        px(1102.0, 204.0, 0.004),
        px(1032.0, 238.0, 0.006),
        px(966.0, 268.0, 0.008),
        px(906.0, 302.0, 0.01),
        px(856.0, 332.0, 0.012),
    ];
    for q in p.iter_mut().skip(1).take(3) {
        q[1] += rng.range(-0.001, 0.001);
        q[2] += rng.range(-0.001, 0.001);
    }
    let ph = rng.range(0.0, TAU);
    Spine::from(140, |s| {
        let mut c = through(&p, s);
        // An old shoot is never straight: it wanders a little between nodes.
        c[1] += 0.0012 * (s * 17.0 + ph).sin() * smoothstep(0.05, 0.3, s);
        (c, RADIUS * (1.0 - 0.38 * s))
    })
}

/// A ribbon of pen work through `pts` (each a point and the way up there):
/// `w` wide (m) in its middle, tapering to a point at both ends, a lens of
/// ink as a pen draws it.
fn ribbon(bin: &mut Bin, pts: &[([f32; 3], [f32; 3])], w: f32) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let mut prev: Option<(u32, u32)> = None;
    for (i, (p, up)) in pts.iter().enumerate() {
        let along = sub(pts[(i + 1).min(n - 1)].0, pts[i.saturating_sub(1)].0);
        let side = norm(cross(*up, along));
        let k = i as f32 / (n - 1) as f32;
        let half = 0.5 * w * (PI * k).sin().max(0.12);
        let a = bin.vert(add(*p, scale(side, half)), *up, [0.5, 0.5]);
        let b = bin.vert(sub(*p, scale(side, half)), *up, [0.5, 0.5]);
        if let Some((pa, pb)) = prev {
            bin.quad(pa, pb, b, a);
        }
        prev = Some((a, b));
    }
}

/// What a blade is drawn with.
struct Pens<'a> {
    ink: &'a mut Bin,
    vein: &'a mut Bin,
    fleck: &'a mut Bin,
    pen: f32,
    curl: f32,
}

/// One leaf blade from `base`: its midrib `len` long starting along the
/// unit `t0`, its upper face looking along the unit `n0`, and the pen work
/// on its upper face. A thin shell with an upper and an under face (the
/// under face's uv turns the other way round on screen, which is how the
/// recipe knows it and paints it paler), closed round its margin.
#[allow(clippy::too_many_arguments)]
fn blade(
    bin: &mut Bin,
    pens: &mut Pens,
    sp: &Spec,
    base: [f32; 3],
    t0: [f32; 3],
    n0: [f32; 3],
    len: f32,
    density: f32,
    rng: &mut Rng,
) {
    let rib = Midrib::new(base, t0, n0, len, sp.droop, sp.twist);
    let rows = ((ROWS * (len / LEAF).sqrt() * density).round() as usize).max(16);
    let size = len / LEAF;
    for sign in [1.0f32, -1.0] {
        let side = Side::new(sp.lobes, sp.wide, rng);
        // The grids: the upper face, the under face, each corner's way up,
        // the pen's layer just over the upper face, and each row's place.
        let mut up: Vec<Vec<[f32; 3]>> = Vec::with_capacity(rows + 1);
        let mut under: Vec<Vec<[f32; 3]>> = Vec::with_capacity(rows + 1);
        let mut ways: Vec<Vec<[f32; 3]>> = Vec::with_capacity(rows + 1);
        let mut ink: Vec<Vec<[f32; 3]>> = Vec::with_capacity(rows + 1);
        let mut uvs: Vec<Vec<[f32; 2]>> = Vec::with_capacity(rows + 1);
        let mut places = Vec::with_capacity(rows + 1);
        for i in 0..=rows {
            let t = i as f32 / rows as f32;
            let pl = side.place(t);
            let th = vein_angle(t);
            let (st, ct) = th.sin_cos();
            let (mut ru, mut rl, mut rw, mut rp, mut ruv) = (
                Vec::with_capacity(COLS + 1),
                Vec::with_capacity(COLS + 1),
                Vec::with_capacity(COLS + 1),
                Vec::with_capacity(COLS + 1),
                Vec::with_capacity(COLS + 1),
            );
            for j in 0..=COLS {
                let q = (j as f32 / COLS as f32).powf(1.5);
                let r = pl.reach * q;
                let (a, b) = (FAN * t + r * ct, r * st * len);
                // The relief: the halves fold up from the midrib, the blade
                // puckers up between its side veins, the margin waves and
                // rolls up toward the viewer, each lobe's end hooks forward,
                // and a fine unevenness.
                let fold = sp.fold * b * (1.0 - 0.35 * q);
                let quilt = 0.007
                    * len
                    * (PI * pl.between).sin().powi(2)
                    * 4.0
                    * q
                    * (1.0 - q)
                    * (1.0 - smoothstep(0.84, 0.97, t));
                // (The wave, the roll and the unevenness die out over the
                // end lobe's fan, so the two halves close on the same line
                // at the tip.)
                let meet = (st / 0.8).min(1.0);
                let wave = meet * side.wave * len * q * q * (PI * pl.vein + side.phase).sin();
                let roll = meet * pens.curl * 0.035 * len * smoothstep(0.7, 1.0, q).powi(2);
                let curl = pens.curl
                    * pl.lobe
                        .map_or(0.0, |(k, x)| side.curl[k] * len * q * q * q * (1.0 - x * x));
                let fine = meet
                    * 0.00035
                    * size
                    * perlin3([a * 14.0, sign * b * 110.0, 0.5], side.seed ^ 0x33)
                    * smoothstep(0.0, 0.2, q);
                let z = fold + quilt + wave + roll + curl + fine;
                let thick = THICK * (1.0 - 0.6 * q);
                // The midrib: a faint groove above, a ridge beneath that
                // thins toward the tip.
                let mid = if j == 0 { 1.0 } else { 0.0 };
                let groove = 0.00025 * size * mid;
                let ridge = 0.0011 * size * (1.0 - 0.85 * t) * mid;
                let (pu, n) = rib.at(a, sign * b, z + 0.5 * thick - groove);
                let (pd, _) = rib.at(a, sign * b, z - 0.5 * thick - ridge);
                let (pp, _) = rib.at(a, sign * b, z + 0.5 * thick + PROUD);
                ru.push(above(pu, THICK));
                rl.push(above(pd, 0.0));
                rp.push(above(pp, THICK + PROUD));
                rw.push(n);
                let vx = q * 0.44;
                ruv.push([0.5 + sign * vx, 1.0 - t]);
            }
            up.push(ru);
            under.push(rl);
            ways.push(rw);
            ink.push(rp);
            uvs.push(ruv);
            places.push(pl);
        }
        // Each face's corners with normals from the surface itself.
        let mut ids: [Vec<Vec<u32>>; 2] =
            [Vec::with_capacity(rows + 1), Vec::with_capacity(rows + 1)];
        for (f, grid) in [&up, &under].into_iter().enumerate() {
            let turn_over = if f == 0 { 1.0 } else { -1.0 };
            for i in 0..=rows {
                let (lo, hi) = (i.saturating_sub(1), (i + 1).min(rows));
                let row = (0..=COLS)
                    .map(|j| {
                        let (jl, jh) = (j.saturating_sub(1), (j + 1).min(COLS));
                        let way = scale(ways[i][j], turn_over);
                        let mut n =
                            cross(sub(grid[hi][j], grid[lo][j]), sub(grid[i][jh], grid[i][jl]));
                        n = if dot(n, n) < 1e-20 { way } else { norm(n) };
                        if dot(n, way) < 0.0 {
                            n = scale(n, -1.0);
                        }
                        // Never far from the face's own way (the fan's thin rows).
                        bin.vert(grid[i][j], norm(add(n, scale(way, 0.25))), uvs[i][j])
                    })
                    .collect();
                ids[f].push(row);
            }
        }
        for face in &ids {
            for i in 0..rows {
                for j in 0..COLS {
                    bin.quad(
                        face[i][j],
                        face[i][j + 1],
                        face[i + 1][j + 1],
                        face[i + 1][j],
                    );
                }
            }
        }
        // The margin: a strip joining the two faces, looking outward.
        let mut prev = [0u32; 2];
        for i in 0..=rows {
            let (lo, hi) = (i.saturating_sub(1), (i + 1).min(rows));
            let along = sub(up[hi][COLS], up[lo][COLS]);
            let mut out = cross(along, ways[i][COLS]);
            out = if dot(out, out) < 1e-20 {
                sub(up[i][COLS], up[i][COLS - 1])
            } else {
                out
            };
            if dot(out, sub(up[i][COLS], up[i][COLS - 1])) < 0.0 {
                out = scale(out, -1.0);
            }
            let out = norm(out);
            let cur = [
                bin.vert(up[i][COLS], out, uvs[i][COLS]),
                bin.vert(under[i][COLS], out, uvs[i][COLS]),
            ];
            if i > 0 {
                bin.quad(prev[0], prev[1], cur[1], cur[0]);
            }
            prev = cur;
        }
        pen_work(pens, &ink, &ways, &places, rows, size, rng);
    }
}

/// The pen work on one half of a blade, on the layer `ink` just over its
/// upper face (rows of corners, their ways up and places): the pale midrib
/// with an ink line beside it, a pale vein along each lobe's own row with
/// veinlets either side, ink hatching along the rows into each sinus and
/// in from the margin, and pale flecks between the veins.
fn pen_work(
    pens: &mut Pens,
    ink: &[Vec<[f32; 3]>],
    ways: &[Vec<[f32; 3]>],
    places: &[Place],
    rows: usize,
    size: f32,
    rng: &mut Rng,
) {
    if pens.pen <= 0.0 {
        return;
    }
    let at = |i: usize, j: usize| (ink[i][j], ways[i][j]);
    let fan = ((FAN * rows as f32) as usize).min(rows);
    // The midrib: pale, broad at the base and thinning to the tip, and an
    // ink line along its side.
    let mid: Vec<_> = (0..=rows).step_by(2).map(|i| at(i, 0)).collect();
    ribbon(pens.vein, &mid, 0.0016 * size);
    let edge: Vec<_> = (1..=fan).step_by(2).map(|i| at(i, 1)).collect();
    ribbon(pens.ink, &edge, 0.0005 * size);
    // Each lobe's own vein: the row whose count is nearest a whole number.
    let lobes = places.iter().map(|p| p.vein).fold(0.0f32, f32::max).floor() as usize;
    for k in 0..=lobes {
        let Some(i) = (0..=rows)
            .filter(|&i| (places[i].vein - k as f32).abs() < 0.5)
            .min_by(|&a, &b| {
                (places[a].vein - k as f32)
                    .abs()
                    .total_cmp(&(places[b].vein - k as f32).abs())
            })
        else {
            continue;
        };
        let vein: Vec<_> = (1..COLS - 1).map(|j| at(i, j)).collect();
        ribbon(pens.vein, &vein, 0.0009 * size);
        // Veinlets: short pale lines leaving the vein on both sides.
        for d in [-2isize, 2] {
            let r = (i as isize + d).clamp(0, rows as isize) as usize;
            let j0 = 3 + (rng.unit() * 3.0) as usize;
            let line: Vec<_> = (j0..(j0 + 4).min(COLS)).map(|j| at(r, j)).collect();
            ribbon(pens.fleck, &line, 0.00045 * size);
        }
    }
    // Hatching along the rows: thick toward each sinus, where the blade
    // turns away, crossed there by a second hatch, and in from the margin
    // all round.
    for (i, &pl) in places.iter().enumerate().take(rows).skip(1) {
        let toward_sinus = smoothstep(0.18, 0.45, pl.between);
        if rng.unit() < pens.pen * (0.12 + 0.8 * toward_sinus) {
            let j0 = COLS / 3 + (rng.unit() * (COLS / 2) as f32) as usize;
            let line: Vec<_> = (j0..(j0 + 4).min(COLS + 1)).map(|j| at(i, j)).collect();
            ribbon(pens.ink, &line, 0.0005 * size);
        }
        if toward_sinus > 0.5 && i + 4 <= rows && rng.unit() < pens.pen * 0.5 * toward_sinus {
            let j = COLS / 2 + (rng.unit() * (COLS / 2) as f32) as usize;
            let line: Vec<_> = (i..i + 4).map(|r| at(r, j.min(COLS))).collect();
            ribbon(pens.ink, &line, 0.00045 * size);
        }
        if rng.unit() < pens.pen * 0.5 {
            let line: Vec<_> = (COLS - 3..=COLS).map(|j| at(i, j)).collect();
            ribbon(pens.ink, &line, 0.0004 * size);
        }
        // Pale flecks in the lit middle of a lobe, near its vein.
        if pl.between < 0.3 && rng.unit() < pens.pen * 0.4 {
            let j0 = 2 + (rng.unit() * (COLS / 2) as f32) as usize;
            let line: Vec<_> = (j0..(j0 + 3).min(COLS)).map(|j| at(i, j)).collect();
            ribbon(pens.fleck, &line, 0.0003 * size);
        }
    }
}

/// One leaf: its stalk from the twig, the bud in its axil and its blade.
fn leaf(
    bins: &mut [Bin; TONES],
    sp: &Spec,
    spine: &Spine,
    density: f32,
    look: &Look,
    rng: &mut Rng,
) {
    let f = spine.at(sp.at * spine.length());
    let (b0, tip) = (
        px(sp.base[0], sp.base[1], sp.z),
        px(sp.tip[0], sp.tip[1], sp.z),
    );
    let dir = norm(sub(tip, b0));
    let face = norm(sub(norm(sp.face), scale(dir, dot(norm(sp.face), dir))));
    let len = dot(sub(tip, b0), sub(tip, b0)).sqrt() * rng.range(0.97, 1.03);
    // The blade bends away from its face over its length: start it turned
    // back by half the bend, so its tip still lies toward `tip`.
    let side = cross(dir, face);
    let t0 = turn(dir, side, 0.42 * sp.droop);
    let n0 = turn(face, side, 0.42 * sp.droop);
    // The stalk leaves the twig on the blade's side of it.
    let to = sub(b0, f.c);
    let out = norm(sub(to, scale(f.t, dot(to, f.t))));
    let from = add(f.c, scale(out, f.r * 0.7));
    let via = add(
        lerp3(from, b0, 0.5),
        scale(sub(f.t, t0), 0.15 * dot(to, to).sqrt()),
    );
    stalk(
        &mut bins[Tone::Stalk as usize],
        from,
        via,
        add(b0, scale(t0, 0.002)),
        0.0013,
        0.001,
    );
    // The bud in the leaf's axil, between the stalk and the twig's way on.
    let bud_dir = norm(add(scale(f.t, 0.8), scale(out, 0.55)));
    let bud_at = add(add(f.c, scale(out, f.r * 0.8)), scale(f.t, 0.0016));
    spindle(
        &mut bins[Tone::Bud as usize],
        bud_at,
        bud_dir,
        rng.range(0.0058, 0.0076),
        rng.range(0.0018, 0.0022),
        8,
        6,
        rng.range(0.0, 20.0),
    );
    let [leaf_bins @ .., ink, vein, fleck] = bins;
    let mut pens = Pens {
        ink,
        vein,
        fleck,
        pen: look.pen.clamp(0.0, 1.5),
        curl: look.curl.clamp(0.0, 2.0),
    };
    blade(
        &mut leaf_bins[sp.tone as usize],
        &mut pens,
        sp,
        b0,
        t0,
        n0,
        len,
        density,
        rng,
    );
}

/// The oak's cluster of buds at the twig's tip: one along it and three or
/// four smaller ones round it.
fn tip_buds(bin: &mut Bin, spine: &Spine, rng: &mut Rng) {
    let f = spine.at(spine.length());
    let base = add(f.c, scale(f.t, -f.r * 0.4));
    spindle(
        bin,
        base,
        f.t,
        0.0086,
        f.r * 1.3,
        9,
        7,
        rng.range(0.0, 20.0),
    );
    let n = if rng.unit() < 0.5 { 3 } else { 4 };
    let a0 = rng.range(0.0, TAU);
    for i in 0..n {
        let ang = a0 + TAU * i as f32 / n as f32;
        let out = add(scale(f.n, ang.cos()), scale(f.b, ang.sin()));
        let dir = norm(add(scale(f.t, 0.85), scale(out, 0.5)));
        spindle(
            bin,
            add(base, scale(out, f.r * 0.7)),
            dir,
            rng.range(0.0054, 0.007),
            f.r * 0.95,
            8,
            6,
            rng.range(0.0, 20.0),
        );
    }
}

/// The knots on the twig's bare upper length, where older leaves fell:
/// each a stubby bud on a swelling, on alternate sides.
fn side_buds(bin: &mut Bin, spine: &Spine, at: &[f32], rng: &mut Rng) {
    for (k, a) in at.iter().enumerate() {
        let f = spine.at(*a);
        let ang = 2.4 * k as f32 + rng.range(-0.4, 0.4);
        let out = add(scale(f.n, ang.cos()), scale(f.b, ang.sin()));
        let dir = norm(add(scale(f.t, 0.75), scale(out, 0.6)));
        spindle(
            bin,
            add(f.c, scale(out, f.r * 0.8)),
            dir,
            rng.range(0.0046, 0.006),
            rng.range(0.0018, 0.0024),
            8,
            6,
            rng.range(0.0, 20.0),
        );
    }
}

/// [`sprig`] under a look of your own.
pub fn sprig_with(seed: u32, density: f32, look: &Look) -> Vec<Part> {
    let density = density.clamp(0.2, 1.6);
    let mut rng = Rng(hash(seed ^ 0x6f61_6b67));
    let spine = twig_spine(&mut rng);
    let len = spine.length();
    let bare = [0.2 * len, 0.36 * len];
    let mut nodes: Vec<f32> = LEAVES.iter().map(|l| l.at * len).collect();
    nodes.extend_from_slice(&bare);
    let mut bins: [Bin; TONES] = Default::default();
    twig(
        &mut bins[Tone::Bark as usize],
        &spine,
        &nodes,
        density,
        seed,
    );
    cut_end(&mut bins, &spine, &nodes, seed);
    for sp in &LEAVES {
        leaf(&mut bins, sp, &spine, density, look, &mut rng);
    }
    tip_buds(&mut bins[Tone::Bud as usize], &spine, &mut rng);
    side_buds(&mut bins[Tone::Bud as usize], &spine, &bare, &mut rng);
    bins.into_iter()
        .zip(surfaces(seed, look))
        .filter(|(b, _)| !b.m.indices.is_empty())
        .map(|(b, s)| {
            let mut p = Part::surfaced(b.m, s);
            p.uvs = b.uv;
            p
        })
        .collect()
}

/// The cut oak sprig drawn in ink: its stub up to the right, its leaves
/// hanging down to the left facing +z, about 0.3 m across, its lowest leaf
/// just above y = 0. `density` thins or thickens the blades' rows and the
/// twig's rings (1 = the default, the High tier: under 95,000 triangles).
pub fn sprig(seed: u32, density: f32) -> Vec<Part> {
    sprig_with(seed, density, &Look::DEFAULT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(parts: &[Part]) -> impl Iterator<Item = &[f32; 6]> {
        parts.iter().flat_map(|p| p.mesh.vertices.iter())
    }

    #[test]
    fn the_sprig_is_whole_and_within_the_budget() {
        let parts = sprig(SEED, 1.0);
        assert_eq!(parts.len(), TONES, "every paint drawn");
        let tris: Vec<u32> = parts.iter().map(|p| p.mesh.triangles()).collect();
        let total: u32 = tris.iter().sum();
        println!("gothic oak sprig triangles: {total} {tris:?}");
        assert!(total > 40_000 && total < 95_000, "triangles {total}");
        for p in &parts {
            assert_eq!(p.uvs.len(), p.mesh.vertices.len(), "a uv for every corner");
            assert!(
                p.mesh
                    .vertices
                    .iter()
                    .all(|v| v.iter().all(|x| x.is_finite()))
            );
            assert!(p.uvs.iter().all(|u| u[0].is_finite() && u[1].is_finite()));
            assert!(
                p.mesh
                    .indices
                    .iter()
                    .all(|&i| (i as usize) < p.mesh.vertices.len())
            );
            assert!(
                p.mesh
                    .vertices
                    .iter()
                    .all(|v| ((v[3] * v[3] + v[4] * v[4] + v[5] * v[5]) - 1.0).abs() < 1e-3),
                "unit normals"
            );
        }
    }

    #[test]
    fn the_sprig_hangs_as_the_reference_lays_it_out() {
        let parts = sprig(SEED, 1.0);
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for v in all(&parts) {
            for k in 0..3 {
                lo[k] = lo[k].min(v[k]);
                hi[k] = hi[k].max(v[k]);
            }
        }
        assert!(lo[1] >= -1e-6, "nothing under the floor: {}", lo[1]);
        assert!(
            hi[0] - lo[0] > 0.24 && hi[0] - lo[0] < 0.34,
            "width {}",
            hi[0] - lo[0]
        );
        assert!(
            hi[1] - lo[1] > 0.17 && hi[1] - lo[1] < 0.27,
            "height {}",
            hi[1] - lo[1]
        );
        // The cut stub is the sprig's top right.
        let wood = &parts[Tone::Wood as usize].mesh;
        let stub = wood
            .vertices
            .iter()
            .fold([0.0f32; 2], |a, v| [a[0].max(v[0]), a[1].max(v[1])]);
        assert!(
            stub[0] > 0.08 && stub[1] > MIDDLE + 0.08,
            "the stub up to the right: {stub:?}"
        );
    }

    #[test]
    fn a_leaf_has_an_oaks_round_lobes_and_sinuses() {
        let mut rng = Rng(7);
        for lobes in 3..=5 {
            let side = Side::new(lobes, 0.62, &mut rng);
            assert_eq!(side.lobes(), lobes);
            for k in 0..lobes - 1 {
                let (vein, next) = (side.place(side.c[k]), side.place(side.c[k + 1]));
                let sinus = side.place(0.5 * (side.c[k] + side.c[k + 1]));
                assert!(
                    sinus.reach < vein.reach && sinus.reach < next.reach,
                    "lobe {k}: sinus {} veins {} {}",
                    sinus.reach,
                    vein.reach,
                    next.reach
                );
                assert!(
                    sinus.reach > 0.3 * vein.reach,
                    "lobe {k}: a sinus cut too deep: {} of {}",
                    sinus.reach,
                    vein.reach
                );
            }
        }
    }

    #[test]
    fn the_pen_work_is_geometry_over_the_leaves() {
        let full = sprig(SEED, 1.0);
        let bare = sprig_with(
            SEED,
            1.0,
            &Look {
                pen: 0.0,
                ..Look::DEFAULT
            },
        );
        let tris = |p: &[Part]| p.iter().map(|p| p.mesh.triangles()).sum::<u32>();
        assert!(
            tris(&bare) + 5000 < tris(&full),
            "pen work {} vs {}",
            tris(&bare),
            tris(&full)
        );
        assert!(
            bare.len() < full.len(),
            "no ink, vein or fleck parts without the pen"
        );
        // The ink is the darkest paint and the veins the palest.
        let luma = |c: [u8; 3]| c[0] as u32 + c[1] as u32 + c[2] as u32;
        assert!(
            PALETTE
                .iter()
                .all(|p| luma(p[0]) >= luma(PALETTE[Tone::Ink as usize][0]))
        );
        assert!(
            PALETTE
                .iter()
                .all(|p| luma(p[0]) <= luma(PALETTE[Tone::Vein as usize][0]))
        );
    }

    #[test]
    fn the_same_seed_makes_the_same_sprig() {
        let (a, b) = (sprig(5, 0.5), sprig(5, 0.5));
        assert_eq!(a.len(), b.len());
        for (p, q) in a.iter().zip(&b) {
            assert_eq!(p.mesh.vertices, q.mesh.vertices);
            assert_eq!(p.mesh.indices, q.mesh.indices);
        }
        let c = sprig(6, 0.5);
        assert_ne!(
            a[0].mesh.vertices, c[0].mesh.vertices,
            "another seed, another sprig"
        );
        assert!(
            sprig(SEED, 0.5)[0].mesh.triangles() < sprig(SEED, 1.0)[0].mesh.triangles(),
            "density thins the blades"
        );
    }

    #[test]
    fn the_paints_are_the_catalogue_rows() {
        use evani_material_recipes::catalog::Catalog;
        use evani_material_recipes::gltf::gltf_material;
        let cat = Catalog::bundled().expect("the bundled catalogue");
        for (id, s) in [("leaf.oak", LEAF_ROW), ("bark.oak", BARK_ROW)] {
            let r = cat
                .row(id)
                .unwrap_or_else(|| panic!("no catalogue row {id}"));
            let m = gltf_material(&cat, r).unwrap_or_else(|e| panic!("{id}: {e}"));
            assert_eq!(
                m["extras"]["evani_recipe"].as_str(),
                Some(s.block_hex().as_str()),
                "{id}"
            );
        }
        // Every blade stays the foliage recipe's single leaf, its painted
        // veins and glow off (the veins are geometry, a drawing has no glow).
        let s = surfaces(SEED, &Look::DEFAULT);
        for t in [Tone::Leaf, Tone::Deep, Tone::Pale, Tone::Ink, Tone::Vein] {
            assert_eq!(
                (
                    s[t as usize].block[0],
                    s[t as usize].block[1],
                    s[t as usize].block[2]
                ),
                (LEAF_ROW.block[0], 0, 0)
            );
        }
        assert_eq!(
            (
                s[Tone::Bark as usize].block[0],
                s[Tone::Bark as usize].block[1]
            ),
            (BARK_ROW.block[0], 2)
        );
    }
}
