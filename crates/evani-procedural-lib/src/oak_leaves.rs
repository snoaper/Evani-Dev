// evani-block mod: feature = "material-leaves-oak"
// The cut sprig of oak leaves (Evani.commons column 154, photoreal).
// evani-block material: material-leaves-oak 100
// evani-block seed: oak_leaves::SEED
// evani-block heap: oak_leaves::sprig(seed, 1.0)
// evani-block styled: "WK16" => oak_leaves_gothic::sprig(oak_leaves_gothic::SEED ^ (seed ^ oak_leaves::SEED), 1.0)
//! Oak leaves (Evani.commons column 154, photoreal, 2026-12-01): the
//! catalogue's `leaf.oak` ("Leaves, oak": lobed mid-green leaves that glow
//! when backlit) shown the way a studio shows a material that grows on a
//! plant: a cut sprig of English oak propped on the floor, so a studio shot,
//! the Material library or a game shows the leaves at their real size, on
//! the twig they grow from. The reference is such a still: a grey-brown twig
//! rising from its cut end on the floor, bending level near its tip, and
//! nine leaves fanned round its upper end, the biggest hanging down to rest
//! its lobes on the floor.
//!
//! Everything down to a millimetre is real geometry. A leaf is a thin shell
//! with two faces, built in rows that run the way its side veins do: each
//! row leaves the midrib at the vein's angle (wide at the base, closer to
//! the midrib toward the tip) and ends on the margin, so a lobe is the rows
//! round one vein and a sinus the rows between two. The lobes are an oak's:
//! three to five a side, round ended, with narrow round sinuses cut a fifth
//! to a third of the way in, a wedge of a base on a short stalk and a broad round end
//! lobe; the two sides of a leaf never match. The blade folds along its
//! midrib, puckers up between its side veins, waves along its margin, lifts
//! or drops each lobe's end and bends and twists along its length; the
//! midrib stands out as a ridge under it. Leaves that reach the floor lie
//! on it. The twig is a tube along a bent spine, swollen at each node, with
//! a bud in every leaf's axil, the oak's cluster of buds at its tip and a
//! cut end of pale wood.
//!
//! The paints are the catalogue's own rows. The blades are `leaf.oak`
//! ([`LEAF_ROW`], the foliage recipe's single leaf with its veins and the
//! light through it) in three greens, and their uv is laid so the recipe's
//! painted midrib and side veins land on the geometry's own: one painted
//! side vein along the row at the middle of each lobe. The stalks are the
//! same row without veins, yellow-green; the twig is `bark.oak` drawn
//! smooth (a young shoot has no furrows yet), the buds the same bark in
//! red-brown, the cut end the wood recipe's end grain. A game lists the
//! `foliage`, `bark` and `wood` recipes to draw it.
//!
//! [`sprig`] is the whole sprig, its cut end to the left (-x), its leaves
//! facing +z, standing on y = 0.

use std::f32::consts::{PI, TAU};

use evani_procedural::Part;
use evani_procedural::noise::{hash, perlin3, smoothstep};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

/// The sprig's default seed (the column's number).
pub const SEED: u32 = 154;
/// A middling leaf's length (m): an English oak's, 10 to 12 cm.
pub const LEAF: f32 = 0.118;
/// The twig's radius at its cut end (m).
pub const RADIUS: f32 = 0.0034;
/// A blade's thickness at its midrib (m).
const THICK: f32 = 0.0005;
/// The lowest a blade's underside reaches (m): lying on the floor.
const FLOOR: f32 = 0.0004;
/// The foliage recipe's side veins per uv unit for the catalogue row's
/// blade scale (its byte 9 of 255 over the recipe's 2 to 200).
const VEINS: f32 = 2.0 + 198.0 * 9.0 / 255.0;
/// The recipe's side veins slant this far toward the tip per uv unit out
/// from the midrib (rc_foliage's leaf variant).
const SLANT: f32 = 0.8;
/// The margin's uv distance from the midrib (the recipe fades its side
/// veins out between 0.3 and 0.48 and dries the edge from about 0.44).
const MARGIN_U: f32 = 0.44;
/// How far along the midrib the last row leaves it (share of the length):
/// the end lobe is the fan of rows beyond.
const FAN: f32 = 0.86;
/// A blade's rows at density 1 for a leaf of [`LEAF`], and its columns from
/// the midrib to the margin.
const ROWS: f32 = 88.0;
const COLS: usize = 13;
/// The twig's rings, one every this far (m) at density 1, and its corners.
const RING: f32 = 0.0013;
const SIDES: usize = 10;

/// How many paints the sprig uses.
const TONES: usize = 7;

/// Which paint a part takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tone {
    /// The leaves: a mid green.
    Leaf = 0,
    /// The older, darker leaves.
    Deep = 1,
    /// The younger, yellower leaves.
    Young = 2,
    /// The leaf stalks.
    Stalk = 3,
    /// The twig's bark.
    Bark = 4,
    /// The buds.
    Bud = 5,
    /// The cut end's wood.
    Wood = 6,
}

/// The catalogue's `leaf.oak` row, as its own encoder writes it (a test
/// checks it against the catalogue).
pub const LEAF_ROW: Surface = presets::LEAF_OAK;
/// The catalogue's `bark.oak` row (checked the same way).
pub const BARK_ROW: Surface = presets::BARK_OAK;

/// The leaves' green (sRGB bytes), the olive it varies to and the light
/// through it (also the underside's paler green).
pub const LEAF_A: [u8; 3] = [73, 87, 41];
pub const LEAF_B: [u8; 3] = [100, 105, 48];
pub const LEAF_C: [u8; 3] = [156, 176, 86];
/// The older leaves' darker green.
pub const DEEP_A: [u8; 3] = [60, 76, 34];
pub const DEEP_B: [u8; 3] = [82, 92, 40];
pub const DEEP_C: [u8; 3] = [136, 164, 78];
/// The younger leaves' yellower green.
pub const YOUNG_A: [u8; 3] = [82, 94, 39];
pub const YOUNG_B: [u8; 3] = [104, 110, 46];
pub const YOUNG_C: [u8; 3] = [170, 188, 88];
/// The stalks' yellow-green and the olive it varies to.
pub const STALK_A: [u8; 3] = [158, 160, 84];
pub const STALK_B: [u8; 3] = [132, 138, 66];
/// The twig's bark: a dull brown, its darker patches and its pale ones.
pub const BARK_A: [u8; 3] = [116, 96, 70];
pub const BARK_B: [u8; 3] = [62, 48, 36];
pub const BARK_C: [u8; 3] = [144, 124, 98];
/// The buds' red-brown, its dark and its pale scale edges.
pub const BUD_A: [u8; 3] = [122, 80, 50];
pub const BUD_B: [u8; 3] = [80, 48, 30];
pub const BUD_C: [u8; 3] = [164, 120, 80];
/// The cut end's pale wood and its darker rings.
pub const WOOD_A: [u8; 3] = [214, 192, 148];
pub const WOOD_B: [u8; 3] = [170, 140, 98];

/// A colour from sRGB bytes into colour `k` of `s`.
fn col(s: Surface, k: usize, c: [u8; 3]) -> Surface {
    s.set_colour(k, [srgb_to_linear(c[0]), srgb_to_linear(c[1]), srgb_to_linear(c[2])])
}

/// The oak leaves' paint: the catalogue's `leaf.oak` as it is (a single
/// leaf, its veins painted, the light through it) with stronger veins (an
/// oak's stand pale against the blade), the fine net of small veins between
/// them (the recipe draws it for a leaf whose `bare` number is set, which no
/// catalogue row does), a soft wax sheen, a thin dry rim and a paler
/// underside, in the greens `a` and `b` and the pale green `c`.
/// Its uv: u across the leaf (0.5 the midrib), v from the tip to the stalk.
fn blade_paint(seed: u32, a: [u8; 3], b: [u8; 3], c: [u8; 3]) -> Surface {
    let s = LEAF_ROW.seed(seed).number(2, 1.0).number(3, 0.56).number(4, 0.12).number(6, 0.45).number(7, 0.55).scale(1.0);
    col(col(col(s, 0, a), 1, b), 2, c)
}

/// The leaves' paint in their middle green.
pub fn leaves(seed: u32) -> Surface {
    blade_paint(seed, LEAF_A, LEAF_B, LEAF_C)
}

/// The stalks' paint: the same row with no veins and no light through it
/// (a stalk is solid), yellow-green.
fn stalks(seed: u32) -> Surface {
    let s = LEAF_ROW.seed(seed ^ 0x51).extras(0).number(0, 0.5).number(1, 1.0).number(3, 0.3).number(4, 0.0).scale(1.0);
    col(col(col(s, 0, STALK_A), 1, STALK_B), 2, STALK_A)
}

/// The twig's bark: the catalogue's `bark.oak` drawn smooth (variant 2: a
/// young shoot has no furrows) in grey-brown with paler patches. Its uv: u
/// once round the twig, v along it in turns of its base girth.
pub fn bark(seed: u32) -> Surface {
    let s = BARK_ROW.seed(seed).variant(2).number(1, 0.2).number(5, 0.0).number(7, 0.0).scale(1.0);
    col(col(col(s, 0, BARK_A), 1, BARK_B), 2, BARK_C)
}

/// The buds' paint: the same bark, red-brown.
fn buds_paint(seed: u32) -> Surface {
    col(col(col(bark(seed ^ 0x71), 0, BUD_A), 1, BUD_B), 2, BUD_C)
}

/// The cut end: the wood recipe's end grain (variant 2: rings round the
/// pith) in pale oak sapwood, no knots. Its uv: metres from the pith over
/// 1 cm.
fn wood(seed: u32) -> Surface {
    let s = presets::TIMBER_OAK.seed(seed).variant(2).extras(0).number(1, 0.056).number(3, 0.45).number(4, 0.0).scale(0.01);
    col(col(s, 0, WOOD_A), 1, WOOD_B)
}

/// The paint of each part (index = [`Tone`]).
fn surfaces(seed: u32) -> [Surface; TONES] {
    [
        leaves(seed),
        blade_paint(seed ^ 0x1d, DEEP_A, DEEP_B, DEEP_C),
        blade_paint(seed ^ 0x2e, YOUNG_A, YOUNG_B, YOUNG_C),
        stalks(seed),
        bark(seed),
        buds_paint(seed),
        wood(seed),
    ]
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
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn norm(v: [f32; 3]) -> [f32; 3] {
    let l = dot(v, v).sqrt();
    if l > 1e-12 { [v[0] / l, v[1] / l, v[2] / l] } else { [0.0, 1.0, 0.0] }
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
    add(add(scale(v, c), scale(cross(axis, v), s)), scale(axis, dot(axis, v) * (1.0 - c)))
}

/// Two unit directions square to the unit `d` and to each other.
fn basis(d: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let e1 = norm(cross(d, if d[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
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
        let (pa, pb, pc) = ([va[0], va[1], va[2]], [vb[0], vb[1], vb[2]], [vc[0], vc[1], vc[2]]);
        let f = cross(sub(pb, pa), sub(pc, pa));
        if dot(f, f) < 1e-28 {
            return;
        }
        let n = [va[3] + vb[3] + vc[3], va[4] + vb[4] + vc[4], va[5] + vb[5] + vc[5]];
        let order = if dot(f, n) < 0.0 { [a, c, b] } else { [a, b, c] };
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
        let t = (0..=n).map(|i| norm(sub(c[(i + 1).min(n)], c[i.saturating_sub(1)]))).collect();
        Spine { c, r, arc, t }
    }

    fn length(&self) -> f32 {
        self.arc.last().copied().unwrap_or(0.0)
    }

    /// The frame at arc length `a` from the start.
    fn at(&self, a: f32) -> Frame {
        let last = self.c.len() - 1;
        let a = a.clamp(0.0, self.length());
        let i = self.arc.partition_point(|&x| x <= a).saturating_sub(1).min(last - 1);
        let k = ((a - self.arc[i]) / (self.arc[i + 1] - self.arc[i]).max(1e-9)).clamp(0.0, 1.0);
        let t = norm(lerp3(self.t[i], self.t[i + 1], k));
        let n = norm(sub([0.0, 1.0, 0.0], scale(t, t[1])));
        Frame { c: lerp3(self.c[i], self.c[i + 1], k), r: self.r[i] + (self.r[i + 1] - self.r[i]) * k, t, n, b: cross(t, n) }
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
        0.5 * (2.0 * p1[c] + (p2[c] - p0[c]) * u + (2.0 * p0[c] - 5.0 * p1[c] + 4.0 * p2[c] - p3[c]) * u * u + (3.0 * p1[c] - p0[c] - 3.0 * p2[c] + p3[c]) * u * u * u)
    })
}

/// One leaf of the sprig: where its stalk leaves the twig (share of the
/// twig's length), where its blade starts (m), the way from there to its
/// tip, the way its upper face looks, its length (m), its width (share of
/// its length), how far it bends over its length toward its underside
/// (rad), how steeply its halves fold up from the midrib, its twist (rad),
/// its lobes a side and its paint.
#[derive(Debug, Clone, Copy)]
struct Spec {
    at: f32,
    base: [f32; 3],
    dir: [f32; 3],
    face: [f32; 3],
    len: f32,
    wide: f32,
    droop: f32,
    fold: f32,
    twist: f32,
    lobes: usize,
    tone: Tone,
}

/// The sprig's nine leaves, as the reference shows them from the front
/// (+z): a tall one up the middle, two up and out to the left, a small one
/// forward on the left, a long one level to the right with one behind it
/// and a small one behind the tip, the biggest hanging forward and right to
/// the floor, and one under the twig.
const LEAVES: [Spec; 9] = [
    Spec { at: 0.74, base: [-0.048, 0.091, 0.004], dir: [0.056, 0.098, -0.034], face: [0.0, 0.5, 0.86], len: 0.113, wide: 0.64, droop: 0.3, fold: 0.13, twist: 0.1, lobes: 4, tone: Tone::Leaf },
    Spec { at: 0.7, base: [-0.059, 0.081, 0.0], dir: [-0.029, 0.073, -0.02], face: [-0.25, 0.45, 0.85], len: 0.084, wide: 0.6, droop: 0.3, fold: 0.2, twist: -0.12, lobes: 4, tone: Tone::Leaf },
    Spec { at: 0.66, base: [-0.0626, 0.0714, 0.004], dir: [-0.063, 0.034, 0.02], face: [-0.1, 0.6, 0.8], len: 0.078, wide: 0.58, droop: 0.25, fold: 0.24, twist: 0.15, lobes: 3, tone: Tone::Young },
    Spec { at: 0.6, base: [-0.064, 0.064, 0.004], dir: [-0.027, 0.012, 0.05], face: [-0.2, 0.85, 0.45], len: 0.062, wide: 0.6, droop: 0.5, fold: 0.2, twist: -0.1, lobes: 3, tone: Tone::Leaf },
    Spec { at: 0.99, base: [-0.002, 0.09, -0.014], dir: [0.128, 0.011, -0.048], face: [0.0, 0.9, 0.42], len: 0.138, wide: 0.62, droop: 0.3, fold: 0.15, twist: -0.15, lobes: 4, tone: Tone::Leaf },
    Spec { at: 0.95, base: [-0.006, 0.091, -0.018], dir: [0.058, -0.012, -0.085], face: [0.0, 0.9, 0.4], len: 0.1, wide: 0.6, droop: 0.5, fold: 0.18, twist: 0.1, lobes: 4, tone: Tone::Deep },
    Spec { at: 0.8, base: [-0.037, 0.081, 0.008], dir: [0.128, -0.078, 0.007], face: [0.176, 0.371, 0.91], len: 0.152, wide: 0.66, droop: 0.25, fold: 0.1, twist: 0.05, lobes: 4, tone: Tone::Deep },
    Spec { at: 0.42, base: [-0.071, 0.043, 0.012], dir: [0.058, 0.004, 0.038], face: [0.0, 0.8, 0.6], len: 0.074, wide: 0.6, droop: 0.35, fold: 0.22, twist: 0.12, lobes: 3, tone: Tone::Young },
    Spec { at: 0.9, base: [-0.012, 0.092, -0.012], dir: [-0.02, 0.04, -0.06], face: [0.2, 0.8, 0.55], len: 0.07, wide: 0.58, droop: 0.4, fold: 0.2, twist: -0.1, lobes: 3, tone: Tone::Leaf },
];

/// The twig's centre line: from its cut end on the floor on the left it
/// rises steeply to the right and back, then bends level toward its tip.
fn twig_spine(rng: &mut Rng) -> Spine {
    let mut p = [
        [-0.109, RADIUS, 0.03],
        [-0.088, 0.04, 0.019],
        [-0.068, 0.07, 0.008],
        [-0.054, 0.084, 0.0],
        [-0.03, 0.09, -0.007],
        [-0.004, 0.091, -0.012],
    ];
    for q in p.iter_mut().skip(1).take(2) {
        q[0] += rng.range(-0.002, 0.002);
        q[2] += rng.range(-0.002, 0.002);
    }
    let ph = rng.range(0.0, TAU);
    Spine::from(160, |s| {
        let mut c = through(&p, s);
        // A young shoot is never straight: it wanders a little between nodes.
        c[2] += 0.0009 * (s * 19.0 + ph).sin() * smoothstep(0.05, 0.3, s);
        (c, RADIUS * (1.0 - 0.42 * s))
    })
}

/// The twig's radius at arc length `a`, swollen a little at each node
/// (`nodes`: arc lengths).
fn swell(a: f32, nodes: &[f32]) -> f32 {
    1.0 + nodes.iter().map(|n| 0.16 * (-((a - n) / 0.0035).powi(2)).exp()).fold(0.0, f32::max)
}

/// A point of the twig's surface at `u` (turns round) at the frame at arc
/// length `a`: a little uneven, with faint ridges running along it.
fn twig_point(f: &Frame, u: f32, a: f32, nodes: &[f32], seed: u32) -> [f32; 3] {
    let (s, c) = (TAU * u).sin_cos();
    let out = add(scale(f.n, c), scale(f.b, s));
    let bump = 0.05 * perlin3([c * 1.8, s * 1.8, a * 70.0], seed) + 0.025 * (5.0 * TAU * u + a * 40.0).sin();
    above(add(f.c, scale(out, f.r * swell(a, nodes) * (1.0 + bump))), 0.0)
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
        let mut ring: Vec<[f32; 3]> = (0..SIDES).map(|j| twig_point(&f, j as f32 / SIDES as f32, a, nodes, seed)).collect();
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
    let tip = bin.vert(add(f.c, scale(f.t, f.r * 0.6)), f.t, [0.5, len / girth + 0.1]);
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
fn spindle(bin: &mut Bin, base: [f32; 3], axis: [f32; 3], len: f32, rad: f32, sides: usize, rings: usize, v0: f32) {
    let (e1, e2) = basis(axis);
    let prof = |t: f32| {
        if t < 0.35 { rad * (0.5 + 0.5 * (t / 0.35).sqrt()) } else { rad * ((1.0 - t) / 0.65).max(0.0).powf(0.7) }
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
                let rib = 1.0 + 0.07 * (5.0 * TAU * (j % sides) as f32 / sides as f32 + t * 9.0).sin();
                let p = add(add(base, scale(axis, t * len)), scale(out, prof(t) * rib));
                bin.vert(above(p, 0.0), norm(sub(out, scale(axis, slope))), [j as f32 / sides as f32, v0 + t * len / girth])
            })
            .collect();
        if !prev.is_empty() {
            for j in 0..sides {
                bin.quad(prev[j], prev[j + 1], ring[j + 1], ring[j]);
            }
        }
        prev = ring;
    }
    let tip = bin.vert(above(add(base, scale(axis, len)), 0.0), axis, [0.5, v0 + len / girth]);
    for j in 0..sides {
        bin.tri(prev[j], prev[j + 1], tip);
    }
}

/// A round tube from `a` to `c`, bowed through `b`, its radius from `r0` to
/// `r1`: a leaf stalk, swollen where it leaves the twig.
fn stalk(bin: &mut Bin, a: [f32; 3], b: [f32; 3], c: [f32; 3], r0: f32, r1: f32) {
    const RINGS: usize = 7;
    const ROUND: usize = 6;
    let at = |t: f32| add(add(scale(a, (1.0 - t) * (1.0 - t)), scale(b, 2.0 * t * (1.0 - t))), scale(c, t * t));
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
                bin.vert(above(add(p, scale(out, r)), 0.0), out, [0.4 + 0.2 * j as f32 / ROUND as f32, 0.5 + 0.2 * t])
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
            return lerp(w[0].1, w[1].1, ((t - w[0].0) / (w[1].0 - w[0].0)).clamp(0.0, 1.0));
        }
    }
    0.14
}

/// The angle a row leaves the midrib at (rad from the way to the tip): the
/// side veins' angle, wide at the base, closing toward the tip, and turning
/// into the midrib's own way over the end lobe's fan.
fn vein_angle(t: f32) -> f32 {
    let th = 60.0 + 18.0 * (1.0 - t.min(0.84)).powi(2);
    let fan = if t > 0.84 { 1.0 - ((t - 0.84) / 0.16).powf(2.5) } else { 1.0 };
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
        let mut c: Vec<f32> = (0..n).map(|k| 0.2 + step * k as f32 + rng.range(-0.22, 0.22) * step).collect();
        // (The end lobe: the oval past the waist.)
        c.push(0.9);
        let g: Vec<f32> = (0..n).map(|_| rng.range(0.9, 1.1)).collect();
        // An English oak's sinuses are cut a fifth to a third of the way in:
        // its lobes are broad and round, not fingers.
        let d: Vec<f32> = (0..n).map(|_| rng.range(0.2, 0.34)).collect();
        let r: Vec<f32> = (0..n).map(|k| envelope(c[k]) * Self::wider(wide, c[k]) * g[k]).collect();
        let s = (0..n)
            .map(|k| if k + 1 < n { (1.0 - d[k]) * r[k].min(r[k + 1]) } else { (1.0 - 0.3 * d[k]) * r[k].min(envelope(c[n])) })
            .collect();
        let curl = (0..=n).map(|_| rng.range(-0.03, 0.03)).collect();
        Side { c, r, s, g0: g[0], curl, wave: rng.range(0.02, 0.04), phase: rng.range(0.0, TAU), wide, seed: (rng.unit() * 65535.0) as u32 }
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
        let env = envelope(t) * Self::wider(self.wide, t) * (1.0 + 0.035 * perlin3([t * 23.0, 0.37, 1.9], self.seed) * (1.0 - smoothstep(0.84, 1.0, t)));
        let th = vein_angle(t);
        let round = |x: f32| (0.5 * PI * x.abs().min(1.0).powi(2)).sin().powi(2);
        if t < c[0] {
            // The wedge of the base runs into the first lobe's near side.
            let x = (t - c[0]) / (0.5 * (c[1] - c[0]));
            let top = self.r[0] - FAN * (t - c[0]) * th.cos();
            return Place { vein: (t - c[0]) / (c[1] - c[0]), lobe: None, between: 0.0, reach: lerp(top, env * self.g0, round(x)).max(0.01) };
        }
        let k = (0..n).rfind(|&k| t >= c[k]).unwrap_or(0);
        let last = k == n - 1;
        let u = ((t - c[k]) / (c[k + 1] - c[k])).min(1.0);
        // The end lobe takes one more pair of veins, two thirds of the way
        // to the tip, and the count ends half way to the next whole number
        // (no painted vein along the tip itself).
        let vein = k as f32 + if last { 1.5 * (t - c[k]) / (1.0 - c[k]) } else { u };
        if u >= 1.0 {
            return Place { vein, lobe: None, between: 0.0, reach: env };
        }
        let (kk, x) = if u < 0.5 { (k, 2.0 * u) } else { (k + 1, 2.0 * (u - 1.0)) };
        let top = if kk == n { env } else { self.r[kk] - FAN * (t - c[kk]) * th.cos() };
        Place { vein, lobe: (kk < n).then_some((kk, x)), between: u.min(1.0 - u), reach: lerp(top, self.s[k], round(x)).max(0.01) }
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
        let (mut c, mut t, mut n, mut s) = (Vec::with_capacity(k + 1), Vec::with_capacity(k + 1), Vec::with_capacity(k + 1), Vec::with_capacity(k + 1));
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
        let (n, s) = (norm(lerp3(self.n[i], self.n[i + 1], k)), norm(lerp3(self.s[i], self.s[i + 1], k)));
        // Past either end (a lobe's tip can reach a little beyond): straight on.
        let over = a - a.clamp(0.0, 1.0);
        let c = add(lerp3(self.c[i], self.c[i + 1], k), scale(self.t[if over > 0.0 { Self::STEPS } else { 0 }], over * self.len()));
        (add(add(c, scale(s, b)), scale(n, z)), n)
    }

    fn len(&self) -> f32 {
        let d = sub(self.c[1], self.c[0]);
        dot(d, d).sqrt() * Self::STEPS as f32
    }
}

/// One leaf blade from `base`: its midrib `len` long starting along the
/// unit `t0`, its upper face looking along the unit `n0`, in paint `tone`.
/// A thin shell with an upper and an under face (the under face's uv turns
/// the other way round on screen, which is how the recipe knows it and
/// paints it paler), closed round its margin.
#[allow(clippy::too_many_arguments)]
fn blade(bin: &mut Bin, sp: &Spec, base: [f32; 3], t0: [f32; 3], n0: [f32; 3], len: f32, density: f32, rng: &mut Rng) {
    let rib = Midrib::new(base, t0, n0, len, sp.droop, sp.twist);
    let rows = ((ROWS * (len / LEAF).sqrt() * density).round() as usize).max(16);
    let size = len / LEAF;
    let top = sp.lobes as f32 + 3.0;
    for sign in [1.0f32, -1.0] {
        let side = Side::new(sp.lobes, sp.wide, rng);
        // The grids: the upper face, the under face, each corner's uv.
        let mut up: Vec<Vec<[f32; 3]>> = Vec::with_capacity(rows + 1);
        let mut under: Vec<Vec<[f32; 3]>> = Vec::with_capacity(rows + 1);
        let mut ways: Vec<Vec<[f32; 3]>> = Vec::with_capacity(rows + 1);
        let mut uvs: Vec<Vec<[f32; 2]>> = Vec::with_capacity(rows + 1);
        for i in 0..=rows {
            let t = i as f32 / rows as f32;
            let pl = side.place(t);
            let th = vein_angle(t);
            let (st, ct) = th.sin_cos();
            let (mut ru, mut rl, mut rw, mut ruv) = (Vec::with_capacity(COLS + 1), Vec::with_capacity(COLS + 1), Vec::with_capacity(COLS + 1), Vec::with_capacity(COLS + 1));
            for j in 0..=COLS {
                let q = (j as f32 / COLS as f32).powf(1.5);
                let r = pl.reach * q;
                let (a, b) = (FAN * t + r * ct, r * st * len);
                // The relief: the halves fold up from the midrib, the blade
                // puckers up between its side veins, the margin waves, each
                // lobe's end lifts or drops, and a fine unevenness.
                let fold = sp.fold * b * (1.0 - 0.35 * q);
                let quilt = 0.0065 * len * (PI * pl.between).sin().powi(2) * 4.0 * q * (1.0 - q) * (1.0 - smoothstep(0.84, 0.97, t));
                // (The wave and the unevenness die out over the end lobe's
                // fan, so the two halves close on the same line at the tip.)
                let meet = (st / 0.8).min(1.0);
                let wave = meet * side.wave * len * q * q * (PI * pl.vein + side.phase).sin();
                let curl = pl.lobe.map_or(0.0, |(k, x)| side.curl[k] * len * q * q * q * (1.0 - x * x));
                let fine = meet * 0.00035 * size * perlin3([a * 14.0, sign * b * 110.0, 0.5], side.seed ^ 0x33) * smoothstep(0.0, 0.2, q);
                let z = fold + quilt + wave + curl + fine;
                let thick = THICK * (1.0 - 0.6 * q);
                // The midrib: a faint groove above, a ridge beneath that
                // thins toward the tip.
                let mid = if j == 0 { 1.0 } else { 0.0 };
                let groove = 0.00025 * size * mid;
                let ridge = 0.0011 * size * (1.0 - 0.85 * t) * mid;
                let (pu, n) = rib.at(a, sign * b, z + 0.5 * thick - groove);
                let (pd, _) = rib.at(a, sign * b, z - 0.5 * thick - ridge);
                ru.push(above(pu, FLOOR + thick));
                rl.push(above(pd, FLOOR));
                rw.push(n);
                let vx = q * MARGIN_U;
                ruv.push([0.5 + sign * vx, (top - pl.vein + 0.5) / VEINS - SLANT * vx]);
            }
            up.push(ru);
            under.push(rl);
            ways.push(rw);
            uvs.push(ruv);
        }
        // Each face's corners with normals from the surface itself.
        let mut ids: [Vec<Vec<u32>>; 2] = [Vec::with_capacity(rows + 1), Vec::with_capacity(rows + 1)];
        for (f, grid) in [&up, &under].into_iter().enumerate() {
            let turn_over = if f == 0 { 1.0 } else { -1.0 };
            for i in 0..=rows {
                let (lo, hi) = (i.saturating_sub(1), (i + 1).min(rows));
                let row = (0..=COLS)
                    .map(|j| {
                        let (jl, jh) = (j.saturating_sub(1), (j + 1).min(COLS));
                        let way = scale(ways[i][j], turn_over);
                        let mut n = cross(sub(grid[hi][j], grid[lo][j]), sub(grid[i][jh], grid[i][jl]));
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
                    bin.quad(face[i][j], face[i][j + 1], face[i + 1][j + 1], face[i + 1][j]);
                }
            }
        }
        // The margin: a strip joining the two faces, looking outward.
        let mut prev = [0u32; 2];
        for i in 0..=rows {
            let (lo, hi) = (i.saturating_sub(1), (i + 1).min(rows));
            let along = sub(up[hi][COLS], up[lo][COLS]);
            let mut out = cross(along, ways[i][COLS]);
            out = if dot(out, out) < 1e-20 { sub(up[i][COLS], up[i][COLS - 1]) } else { out };
            if dot(out, sub(up[i][COLS], up[i][COLS - 1])) < 0.0 {
                out = scale(out, -1.0);
            }
            let out = norm(out);
            let cur = [bin.vert(up[i][COLS], out, uvs[i][COLS]), bin.vert(under[i][COLS], out, uvs[i][COLS])];
            if i > 0 {
                bin.quad(prev[0], prev[1], cur[1], cur[0]);
            }
            prev = cur;
        }
    }
}

/// A unit direction a little off `d` (up to `by` rad).
fn nudge(d: [f32; 3], by: f32, rng: &mut Rng) -> [f32; 3] {
    let (e1, e2) = basis(norm(d));
    let (a, r) = (rng.range(0.0, TAU), rng.range(0.0, by));
    norm(add(norm(d), scale(add(scale(e1, a.cos()), scale(e2, a.sin())), r)))
}

/// One leaf: its stalk from the twig, the bud in its axil and its blade.
fn leaf(bins: &mut [Bin; TONES], sp: &Spec, spine: &Spine, density: f32, rng: &mut Rng) {
    let f = spine.at(sp.at * spine.length());
    let dir = nudge(sp.dir, 0.05, rng);
    let face = norm(sub(sp.face, scale(dir, dot(sp.face, dir))));
    let len = sp.len * rng.range(0.96, 1.04);
    // The blade bends away from its face over its length: start it turned
    // back by half the bend, so its tip still lies along `dir`.
    let side = cross(dir, face);
    let t0 = turn(dir, side, 0.42 * sp.droop);
    let n0 = turn(face, side, 0.42 * sp.droop);
    // The stalk leaves the twig on the blade's side of it.
    let to = sub(sp.base, f.c);
    let out = norm(sub(to, scale(f.t, dot(to, f.t))));
    let from = add(f.c, scale(out, f.r * 0.7));
    let via = add(lerp3(from, sp.base, 0.5), scale(sub(f.t, t0), 0.2 * dot(to, to).sqrt()));
    stalk(&mut bins[Tone::Stalk as usize], from, via, add(sp.base, scale(t0, 0.002)), 0.0012, 0.0009);
    // The bud in the leaf's axil, between the stalk and the twig's way on.
    let bud_dir = norm(add(scale(f.t, 0.8), scale(out, 0.55)));
    let bud_at = add(add(f.c, scale(out, f.r * 0.8)), scale(f.t, 0.0016));
    spindle(&mut bins[Tone::Bud as usize], bud_at, bud_dir, rng.range(0.0058, 0.0076), rng.range(0.0018, 0.0022), 8, 6, rng.range(0.0, 20.0));
    blade(&mut bins[sp.tone as usize], sp, sp.base, t0, n0, len, density, rng);
}

/// The oak's cluster of buds at the twig's tip: one along it and three or
/// four smaller ones round it.
fn tip_buds(bin: &mut Bin, spine: &Spine, rng: &mut Rng) {
    let f = spine.at(spine.length());
    let base = add(f.c, scale(f.t, -f.r * 0.4));
    spindle(bin, base, f.t, 0.0086, f.r * 1.3, 9, 7, rng.range(0.0, 20.0));
    let n = if rng.unit() < 0.5 { 3 } else { 4 };
    let a0 = rng.range(0.0, TAU);
    for i in 0..n {
        let ang = a0 + TAU * i as f32 / n as f32;
        let out = add(scale(f.n, ang.cos()), scale(f.b, ang.sin()));
        let dir = norm(add(scale(f.t, 0.85), scale(out, 0.5)));
        spindle(bin, add(base, scale(out, f.r * 0.7)), dir, rng.range(0.0054, 0.007), f.r * 0.95, 8, 6, rng.range(0.0, 20.0));
    }
}

/// The buds on the twig's bare lower length, where older leaves fell: each
/// on a small swelling, on alternate sides.
fn side_buds(bin: &mut Bin, spine: &Spine, at: &[f32], rng: &mut Rng) {
    for (k, a) in at.iter().enumerate() {
        let f = spine.at(*a);
        let ang = 2.4 * k as f32 + rng.range(-0.4, 0.4);
        let out = add(scale(f.n, ang.cos()), scale(f.b, ang.sin()));
        let dir = norm(add(scale(f.t, 0.75), scale(out, 0.6)));
        spindle(bin, add(f.c, scale(out, f.r * 0.8)), dir, rng.range(0.0046, 0.006), rng.range(0.0016, 0.002), 8, 6, rng.range(0.0, 20.0));
    }
}

/// The cut oak sprig: its twig's cut end on the floor at the left, its
/// leaves fanned round its upper end facing +z, about a quarter of a metre
/// across and a fifth high, standing on y = 0. `density` thins or thickens
/// the blades' rows and the twig's rings (1 = the default: about 82,000
/// triangles).
pub fn sprig(seed: u32, density: f32) -> Vec<Part> {
    let density = density.clamp(0.2, 1.6);
    let mut rng = Rng(hash(seed ^ 0x6f61_6b6c));
    let spine = twig_spine(&mut rng);
    let len = spine.length();
    let bare = [0.2 * len, 0.31 * len];
    let mut nodes: Vec<f32> = LEAVES.iter().map(|l| l.at * len).collect();
    nodes.extend_from_slice(&bare);
    let mut bins: [Bin; TONES] = Default::default();
    twig(&mut bins[Tone::Bark as usize], &spine, &nodes, density, seed);
    cut_end(&mut bins, &spine, &nodes, seed);
    for sp in &LEAVES {
        leaf(&mut bins, sp, &spine, density, &mut rng);
    }
    tip_buds(&mut bins[Tone::Bud as usize], &spine, &mut rng);
    side_buds(&mut bins[Tone::Bud as usize], &spine, &bare, &mut rng);
    bins.into_iter()
        .zip(surfaces(seed))
        .filter(|(b, _)| !b.m.indices.is_empty())
        .map(|(b, s)| {
            let mut p = Part::surfaced(b.m, s);
            p.uvs = b.uv;
            p
        })
        .collect()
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
        println!("oak sprig triangles: {total} (leaf {}, deep {}, young {}, stalk {}, bark {}, bud {}, wood {})", tris[0], tris[1], tris[2], tris[3], tris[4], tris[5], tris[6]);
        assert!(total > 35_000 && total < 95_000, "triangles {total}");
        for p in &parts {
            assert_eq!(p.uvs.len(), p.mesh.vertices.len(), "a uv for every corner");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())));
            assert!(p.uvs.iter().all(|u| u[0].is_finite() && u[1].is_finite()));
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            assert!(p.mesh.vertices.iter().all(|v| ((v[3] * v[3] + v[4] * v[4] + v[5] * v[5]) - 1.0).abs() < 1e-3), "unit normals");
        }
    }

    #[test]
    fn the_sprig_stands_on_the_floor_at_its_real_size() {
        let parts = sprig(SEED, 1.0);
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for v in all(&parts) {
            for k in 0..3 {
                lo[k] = lo[k].min(v[k]);
                hi[k] = hi[k].max(v[k]);
            }
        }
        assert!(lo[1] >= -1e-6, "nothing under the floor: {}", lo[1]);
        assert!(hi[1] > 0.15 && hi[1] < 0.26, "a sprig a hand high: {}", hi[1]);
        assert!(hi[0] - lo[0] > 0.2 && hi[0] - lo[0] < 0.34, "width {}", hi[0] - lo[0]);
        // The cut end rests on the floor, and so does the biggest leaf.
        let wood = &parts[Tone::Wood as usize].mesh;
        assert!(wood.vertices.iter().any(|v| v[1] < RADIUS), "the cut end's wood low by the floor");
        let resting = parts[Tone::Deep as usize].mesh.vertices.iter().filter(|v| v[1] < FLOOR + THICK + 1e-5).count();
        assert!(resting > 20, "the big leaf's lobes lie on the floor: {resting}");
    }

    #[test]
    fn a_leaf_has_an_oaks_round_lobes_and_sinuses() {
        let mut rng = Rng(7);
        for lobes in 3..=5 {
            let side = Side::new(lobes, 0.62, &mut rng);
            assert_eq!(side.lobes(), lobes);
            // Along the leaf the reach rises to each lobe's vein and falls
            // to each sinus, which is cut no more than half way in.
            for k in 0..lobes - 1 {
                let (vein, next) = (side.place(side.c[k]), side.place(side.c[k + 1]));
                let sinus = side.place(0.5 * (side.c[k] + side.c[k + 1]));
                assert!(sinus.reach < vein.reach && sinus.reach < next.reach, "lobe {k}: sinus {} veins {} {}", sinus.reach, vein.reach, next.reach);
                assert!(sinus.reach > 0.3 * vein.reach, "lobe {k}: a sinus cut too deep: {} of {}", sinus.reach, vein.reach);
                // The painted vein falls on the lobe's own row.
                assert!((vein.vein - k as f32).abs() < 1e-4, "lobe {k}'s vein count {}", vein.vein);
            }
            // No painted vein along the tip: the count ends half way
            // between two whole numbers, one pair of veins into the end lobe.
            assert!((side.place(1.0).vein - (lobes as f32 + 0.5)).abs() < 1e-4);
            // A wedge of a base, and an end lobe that closes on the midrib.
            assert!(side.place(0.0).reach < 0.03 && side.place(0.1).reach > 0.08);
            assert!(vein_angle(1.0).abs() < 1e-4 && vein_angle(0.5) > 0.9);
        }
        // The outline: about as long as asked and two thirds as wide.
        let sp = &LEAVES[0];
        let mut bin = Bin::default();
        blade(&mut bin, &Spec { droop: 0.0, twist: 0.0, fold: 0.0, ..*sp }, [0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], sp.len, 1.0, &mut rng);
        let (mut x, mut z) = ((f32::MAX, f32::MIN), (f32::MAX, f32::MIN));
        for v in &bin.m.vertices {
            x = (x.0.min(v[0]), x.1.max(v[0]));
            z = (z.0.min(v[2]), z.1.max(v[2]));
        }
        assert!((x.1 - x.0 - sp.len).abs() < 0.012, "length {}", x.1 - x.0);
        let wide = (z.1 - z.0) / sp.len;
        assert!(wide > 0.5 && wide < 0.8, "width {wide} of the length");
    }

    #[test]
    fn a_blade_is_a_thin_shell_with_two_faces() {
        let mut rng = Rng(11);
        let sp = &LEAVES[0];
        let mut bin = Bin::default();
        blade(&mut bin, &Spec { droop: 0.0, twist: 0.0, ..*sp }, [0.0, 0.05, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], sp.len, 1.0, &mut rng);
        let (up, down) = (bin.m.vertices.iter().filter(|v| v[4] > 0.5).count(), bin.m.vertices.iter().filter(|v| v[4] < -0.5).count());
        assert!(up > 1000 && down > 1000, "an upper face ({up}) and an under face ({down})");
        // The uv keeps to the recipe's leaf: the midrib at u = 0.5, the
        // margin short of where the recipe drops its veins.
        assert!(bin.uv.iter().all(|u| (u[0] - 0.5).abs() <= MARGIN_U + 1e-4));
        assert!(bin.uv.iter().any(|u| (u[0] - 0.5).abs() < 1e-6));
        // It puckers between its veins: the upper face is not flat.
        let (lo, hi) = bin.m.vertices.iter().filter(|v| v[4] > 0.5).fold((f32::MAX, f32::MIN), |a, v| (a.0.min(v[1]), a.1.max(v[1])));
        assert!(hi - lo > 0.003, "relief {}", hi - lo);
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
        assert_ne!(a[0].mesh.vertices, c[0].mesh.vertices, "another seed, another sprig");
        assert!(sprig(SEED, 0.5)[0].mesh.triangles() < sprig(SEED, 1.0)[0].mesh.triangles(), "density thins the blades");
    }

    #[test]
    fn the_paints_are_the_catalogue_rows() {
        use evani_material_recipes::catalog::Catalog;
        use evani_material_recipes::gltf::gltf_material;
        let cat = Catalog::bundled().expect("the bundled catalogue");
        for (id, s) in [("leaf.oak", LEAF_ROW), ("bark.oak", BARK_ROW)] {
            let r = cat.row(id).unwrap_or_else(|| panic!("no catalogue row {id}"));
            let m = gltf_material(&cat, r).unwrap_or_else(|e| panic!("{id}: {e}"));
            assert_eq!(m["extras"]["evani_recipe"].as_str(), Some(s.block_hex().as_str()), "{id}");
        }
        // Every blade stays the foliage recipe's single leaf with its veins
        // and the light through it, at the row's own vein count (the uv is
        // laid for it).
        for s in &surfaces(SEED)[..3] {
            assert_eq!((s.block[0], s.block[1], s.block[2]), (LEAF_ROW.block[0], 0, 0x03));
            assert!((2.0 + 198.0 * s.number_of(5) - VEINS).abs() < 1e-4, "the row's side veins per uv");
        }
        assert_eq!((bark(SEED).block[0], bark(SEED).block[1]), (BARK_ROW.block[0], 2));
    }
}
