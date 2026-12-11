// evani-block material: material-needles-pine 30
// evani-block seed: pine_needles::SEED
// evani-block heap: pine_needles::twig(seed, 1.0)
//! Pine needles (Evani.commons column 108, photoreal, 2026-11-25): the
//! catalogue's `needle.pine` ("Needles, pine": long clustered dark green
//! needles) shown the way a studio shows a material that grows on a plant:
//! a cut pine twig lying on the floor, so a studio shot, the Material
//! library or a game shows the needles at their real size, on the twig they
//! grow from. The reference is such a still: a main shoot about a third of
//! a metre long rising from its cut end on the floor, a side shoot fanning
//! up to the left and one to the right, and every shoot a dense brush of
//! long olive and blue-green needles in bundles out of brown papery sheaths
//! on a scaly brown stem.
//!
//! Everything down to a millimetre is real geometry. Each shoot is a tube
//! along a gently bent spine, tapering to its tip, the main one kinked a
//! little at the node where the side shoots leave and held a few
//! centimetres off the floor by the needles under it, its cut end resting
//! on the floor. Its bark is raised in overlapping scale plates (the old
//! leaf bases, in rows offset by half a plate), each a lens rising to its
//! upper end, which stands proud over the base of the next. Along it, in
//! the pine's spiral (the golden angle), every bundle of two to five
//! needles stands on a small leaf-base knob and comes out of a short papery
//! sheath; each needle is a flat blade, its broad face turned up, a little
//! curved and twisted, full width to near its tip, which tapers to a point
//! over its last sixth, and a pale band (the waxy rows of pores) runs along
//! its upper face. Needles that would reach under the floor lie on it
//! instead. The needles lean forward along the shoot, closer to it and
//! shorter near the tip, where the young growth gathers round the buds and
//! their scales. The cut end shows a rim of bark round ragged, fibrous pale
//! wood.
//!
//! The paints are the catalogue's own rows: the needles are `needle.pine`
//! ([`NEEDLE_ROW`]) drawn as single leaves (its spray variant paints a
//! whole sprig on one card; a real needle carries its own shape), in three
//! tones (olive sage, yellow-olive on the upper side of the brush where the
//! light falls, grey blue-green under it) plus the young growth's and the
//! pale band's; the stem `bark.pine` ([`BARK_ROW`]) drawn smooth, its scales
//! being geometry, in a warm grey-brown; the knobs, sheaths and buds the
//! same bark, browner; the cut end the wood recipe's end grain in pale
//! pine. A game lists the `foliage`, `bark` and `wood` recipes to draw it.
//!
//! [`twig`] is the whole twig, its main shoot along +x, lying on y = 0.

use std::f32::consts::{PI, TAU};

use evani_procedural::Part;
use evani_procedural::noise::{hash, perlin3, smoothstep};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

pub mod gothic;

/// The twig's default seed (the column's number).
pub const SEED: u32 = 108;
/// The main shoot's length from its cut end to its bud (m).
pub const LENGTH: f32 = 0.34;
/// The main shoot's radius at its cut end (m).
pub const RADIUS: f32 = 0.0055;
/// How high the needles under it hold the main shoot off the floor (m).
pub const LIFT: f32 = 0.04;
/// A needle's length in the middle of a shoot (m).
pub const NEEDLE: f32 = 0.085;
/// A needle's width and thickness (m): a flat blade.
const WIDTH: f32 = 0.003;
const THICK: f32 = 0.0009;
/// Bundles of needles along a shoot, one every this far (m) at density 1:
/// a dense brush, as the reference's.
const STEP: f32 = 0.0034;
/// The stem's rings, one every this far (m) at density 1: fine enough to
/// carry the bark's scale plates.
const RING: f32 = 0.0011;
/// The pine's spiral: the golden angle (rad).
const GOLDEN: f32 = 2.399_963;
/// The lowest a needle reaches (m): lying on the floor.
const FLOOR: f32 = 0.0006;
/// A needle's rings along it (share of its length): full width from just
/// past its sheath to 0.85, then narrowing to its point.
const TS: [f32; 7] = [0.0, 0.08, 0.26, 0.46, 0.66, 0.85, 0.93];
/// A needle's paint pattern: one uv unit is this long (m).
const NEEDLE_UV: f32 = 0.08;
/// The pale band along a needle's upper face: its half width (share of the
/// needle's half width).
const BAND: f32 = 0.3;
/// The bark's scale plates: a plate's length (m), its rows' spacing (share
/// of a plate's length: the rows overlap), how high its raised end stands
/// (share of the stem's radius) and how many go round a shoot of
/// [`RADIUS`].
const SCALE_LEN: f32 = 0.0065;
const SCALE_ROWS: f32 = 0.55;
const SCALE_RISE: f32 = 0.36;
const SCALES_ROUND: f32 = 7.0;
/// The stem's corners per scale plate round it.
const SIDES_PER_SCALE: usize = 4;

/// How many paints the twig uses.
const TONES: usize = 8;

/// Which paint a part takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tone {
    /// The needles in the body of the brush: olive sage.
    Needle = 0,
    /// The needles on the brush's upper side, where the light falls:
    /// yellow-olive.
    Lit = 1,
    /// The needles under the shoots: grey blue-green.
    Shade = 2,
    /// The young needles near the shoots' tips: a lighter, yellower green.
    Young = 3,
    /// The pale band along every needle's upper face.
    Band = 4,
    /// The stems' bark.
    Bark = 5,
    /// The leaf-base knobs, the needles' sheaths, the buds and their scales,
    /// and the bark's rim round the cut end.
    Scale = 6,
    /// The cut end's wood.
    Wood = 7,
}

/// The catalogue's `needle.pine` row, as its own encoder writes it (a test
/// checks it against the catalogue).
pub const NEEDLE_ROW: Surface = Surface::hex("1401030d1e3a1e2e4a227a9a404d994d590dff00000000020000000000000000", 0.5, 0.0);
/// The catalogue's `bark.pine` row (checked the same way).
pub const BARK_ROW: Surface = Surface::hex("050101cd8a4e302a1a12a86a48e6b3241a491a00000000a10000000000000000", 0.902, 0.0);

/// The needles' colour (sRGB bytes): an olive sage, the waxy green of a
/// pine's needles in the reference.
pub const NEEDLE_A: [u8; 3] = [76, 88, 68];
/// Their second colour: an olive some needles lean to.
pub const NEEDLE_B: [u8; 3] = [96, 100, 62];
/// The light through them.
pub const NEEDLE_C: [u8; 3] = [110, 136, 74];
/// The lit needles on the brush's upper side and their second colour.
pub const LIT_A: [u8; 3] = [102, 108, 62];
pub const LIT_B: [u8; 3] = [116, 118, 64];
/// The needles under the shoots and their second colour.
pub const SHADE_A: [u8; 3] = [58, 76, 76];
pub const SHADE_B: [u8; 3] = [70, 86, 74];
/// The young needles' colour and second colour.
pub const YOUNG_A: [u8; 3] = [102, 110, 62];
pub const YOUNG_B: [u8; 3] = [116, 118, 66];
/// The pale band's colour and second colour.
pub const BAND_A: [u8; 3] = [122, 136, 120];
pub const BAND_B: [u8; 3] = [114, 128, 110];
/// The stem's bark: a warm grey-brown, its dark and its tan patches.
pub const BARK_A: [u8; 3] = [122, 106, 88];
pub const BARK_B: [u8; 3] = [62, 50, 40];
pub const BARK_C: [u8; 3] = [160, 142, 112];
/// The knobs', sheaths' and buds' brown, its dark and its pale papery tan.
pub const SCALE_A: [u8; 3] = [112, 92, 72];
pub const SCALE_B: [u8; 3] = [60, 46, 36];
pub const SCALE_C: [u8; 3] = [156, 136, 108];
/// The cut end's pale early wood and its darker late wood.
pub const WOOD_A: [u8; 3] = [222, 202, 158];
pub const WOOD_B: [u8; 3] = [184, 150, 104];

/// A colour from sRGB bytes into colour `k` of `s`.
fn col(s: Surface, k: usize, c: [u8; 3]) -> Surface {
    s.set_colour(k, [srgb_to_linear(c[0]), srgb_to_linear(c[1]), srgb_to_linear(c[2])])
}

/// The pine needles as a paint for real needles: the catalogue's
/// `needle.pine` as single leaves (variant 0) with the light through them
/// and no painted veins (a needle's veins are under a pixel at any distance
/// that shows the needle), its colours an olive sage with olive among them.
/// Its gloss stays under 0.3, the most the recipe draws without its sun glints
/// (a glint's pin-point on a needle's narrow ridge breaks into a dotted
/// line); the wax shows as the soft sheen of that gloss. Its uv: u across
/// the needle, v along it, one unit every [`NEEDLE_UV`].
pub fn needles(seed: u32) -> Surface {
    let s = NEEDLE_ROW.seed(seed).variant(0).extras(0x01).number(0, 0.6).number(1, 0.65).number(3, 0.29).scale(1.0);
    col(col(col(s, 0, NEEDLE_A), 1, NEEDLE_B), 2, NEEDLE_C)
}

/// [`needles`] in colours `a` and `b`.
fn needles_in(seed: u32, a: [u8; 3], b: [u8; 3]) -> Surface {
    col(col(needles(seed), 0, a), 1, b)
}

/// The twig's bark: the catalogue's `bark.pine` drawn smooth (variant 2:
/// its scale plates are geometry, so the paint only mottles them) in the
/// warm grey-brown of a young shoot, tan patches over it. Its uv: u once
/// round the stem, v along it in turns of the shoot's base girth.
pub fn bark(seed: u32) -> Surface {
    let s = BARK_ROW.seed(seed).variant(2).number(1, 0.2).number(5, 0.0).number(7, 0.0).scale(1.0);
    col(col(col(s, 0, BARK_A), 1, BARK_B), 2, BARK_C)
}

/// The knobs', sheaths' and buds' paint: the same bark, browner.
fn scales(seed: u32) -> Surface {
    col(col(col(bark(seed ^ 0x71), 0, SCALE_A), 1, SCALE_B), 2, SCALE_C)
}

/// The cut end: the wood recipe's end grain (variant 2: rings round the
/// pith) in pale pine, about three rings across the twig, no knots. Its uv:
/// metres from the pith over 1 cm.
fn wood(seed: u32) -> Surface {
    let s = presets::TIMBER_OAK.seed(seed).variant(2).extras(0).number(1, 0.056).number(3, 0.45).number(4, 0.0).scale(0.01);
    col(col(s, 0, WOOD_A), 1, WOOD_B)
}

/// The paint of each part (index = [`Tone`]).
fn surfaces(seed: u32) -> [Surface; TONES] {
    [
        needles(seed),
        needles_in(seed ^ 0x1d, LIT_A, LIT_B),
        needles_in(seed ^ 0x2e, SHADE_A, SHADE_B),
        needles_in(seed ^ 0x3c, YOUNG_A, YOUNG_B),
        needles_in(seed ^ 0x4b, BAND_A, BAND_B),
        bark(seed),
        scales(seed),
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

fn lerp3(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    add(a, scale(sub(b, a), k))
}

/// `p` kept on or above the floor.
fn above(p: [f32; 3], lo: f32) -> [f32; 3] {
    [p[0], p[1].max(lo), p[2]]
}

/// `v` turned about the up axis by `a` (rad; +x turns toward -z).
fn turn_y(v: [f32; 3], a: f32) -> [f32; 3] {
    let (s, c) = a.sin_cos();
    [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c]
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

/// A shoot's centre line: points along it with their radius.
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

/// A shoot: its spine, where its needles start (share of its length), how
/// far its older base keeps only some of its bundles (share of its length),
/// the stem's corners round and its scale plates round.
struct Shoot {
    spine: Spine,
    needles_from: f32,
    sparse_to: f32,
    sides: usize,
    plates: f32,
}

impl Shoot {
    fn new(spine: Spine, needles_from: f32, sparse_to: f32) -> Shoot {
        let plates = (SCALES_ROUND * spine.r[0] / RADIUS).round().max(4.0);
        Shoot { spine, needles_from, sparse_to, sides: plates as usize * SIDES_PER_SCALE, plates }
    }
}

/// The twig's three shoots: the main one along +x, its cut end on the
/// floor, rising over its first half to [`LIFT`], bowing a little toward +z
/// and kinked a few degrees at its node; one side shoot fanning away and up
/// to the left (toward -z) a fifth of the way along, the other to the right
/// (toward +z) two fifths of the way, each curving back toward the main one's
/// way.
fn layout(rng: &mut Rng) -> Vec<Shoot> {
    let ph = [rng.range(0.0, TAU), rng.range(0.0, TAU)];
    let bow = rng.range(0.006, 0.011);
    let node = 0.32;
    let main = Spine::from(170, |s| {
        // A taper, and a slight swelling at the node.
        let swell = 1.0 + 0.1 * (-((s - node) / 0.06).powi(2)).exp();
        let r = RADIUS * (1.0 - 0.42 * s) * swell;
        let x = -0.5 * LENGTH + s * LENGTH;
        // Past the node the shoot turns a few degrees away and up: a soft
        // max(0, metres past the node).
        let kx = (s - node) * LENGTH;
        let kink = 0.5 * (kx + (kx * kx + 0.0004).sqrt());
        let z = bow * (PI * s).sin() + 0.0018 * (s * 13.0 + ph[0]).sin() - 0.13 * kink;
        let y = r + LIFT * smoothstep(0.02, 0.55, s) + 0.002 * (s * 9.0 + ph[1]).sin() * smoothstep(0.1, 0.5, s) + 0.04 * kink;
        ([x, y, z], r)
    });
    let a = side(&main, 0.22 + rng.range(-0.02, 0.02), 1.0 + rng.range(-0.06, 0.06), 0.15 * rng.range(0.92, 1.08), 0.02, rng);
    let b = side(&main, 0.4 + rng.range(-0.02, 0.02), -0.72 + rng.range(-0.06, 0.06), 0.13 * rng.range(0.92, 1.08), 0.006, rng);
    vec![Shoot::new(main, 0.13, 0.36), Shoot::new(a, 0.05, 0.0), Shoot::new(b, 0.05, 0.0)]
}

/// A side shoot out of the main one at `s0` (share of its length), turned
/// `ang` from its way (rad; + toward -z), `len` long, rising `rise` (m)
/// over its length.
fn side(main: &Spine, s0: f32, ang: f32, len: f32, rise: f32, rng: &mut Rng) -> Spine {
    let f = main.at(s0 * main.length());
    let d = norm(turn_y([f.t[0], 0.0, f.t[2]], ang));
    let back = norm([f.t[0], 0.0, f.t[2]]);
    let ph = rng.range(0.0, TAU);
    let r0 = f.r * 0.78;
    Spine::from(90, |s| {
        let mut p = add(add(f.c, scale(d, s * len)), scale(sub(back, d), 0.22 * s * s * len));
        p[1] += rise * s + 0.0015 * (s * 8.0 + ph).sin() * s;
        (p, r0 * (1.0 - 0.45 * s))
    })
}

/// The bark's raised scale plates at `u` (turns round the stem) and `a` (m
/// along it), `plates` round: overlapping leaf-base plates in rows offset by
/// half a plate, each a lens longer than wide rising to its upper end,
/// which stands proud over the base of the next row's plate. 0 the furrow
/// between plates, about 1 a plate's raised end.
fn scale_relief(u: f32, a: f32, plates: f32, seed: u32) -> f32 {
    let rs = SCALE_LEN * SCALE_ROWS;
    let top = (a / rs).floor() as i32;
    let mut h = 0.0f32;
    for j in [top, top - 1] {
        let y = (a - j as f32 * rs) / SCALE_LEN;
        if !(0.0..=1.0).contains(&y) {
            continue;
        }
        let hj = hash(seed ^ (j as u32).wrapping_mul(0x9e37_79b1));
        let off = 0.5 * j.rem_euclid(2) as f32 + 0.12 * (unit_of(hj) - 0.5);
        let s = u * plates - off;
        let i = s.round();
        let x = s - i;
        let w = 0.46 * (PI * y).sin().max(0.0).powf(0.5);
        if x.abs() >= w {
            continue;
        }
        let lens = (1.0 - (x / w) * (x / w)).max(0.0).sqrt();
        let hi = hash(hj ^ ((i as i32).rem_euclid(plates as i32) as u32).wrapping_mul(0x85eb_ca6b));
        let k = 0.8 + 0.4 * unit_of(hi);
        h = h.max(lens * (0.3 + 0.7 * y.powf(1.4)) * k);
    }
    h
}

/// A point of the stem's surface at `u` (turns round) at the frame at arc
/// length `a`, its bark raised in scale plates, `plates` round.
fn stem_point(f: &Frame, u: f32, a: f32, plates: f32, seed: u32) -> [f32; 3] {
    let (s, c) = (TAU * u).sin_cos();
    let out = add(scale(f.n, c), scale(f.b, s));
    let bump = 0.03 * perlin3([c * 2.2, s * 2.2, a * 55.0], seed);
    let rel = SCALE_RISE * scale_relief(u, a, plates, seed) - 0.06;
    above(add(f.c, scale(out, f.r * (1.0 + bump + rel))), 0.0)
}

/// The shoot's stem: a tube along its spine, its bark raised in scale
/// plates (its normals from the raised surface itself, so the plates shade
/// as relief), closed in a point at its tip (inside the buds).
fn stem(bin: &mut Bin, sh: &Shoot, density: f32, seed: u32) {
    let len = sh.spine.length();
    let k = sh.sides;
    let rings = ((len * density / RING).ceil() as usize).max(4);
    let girth = TAU * sh.spine.r[0];
    let mut grid: Vec<Vec<[f32; 3]>> = Vec::with_capacity(rings + 1);
    let mut centres = Vec::with_capacity(rings + 1);
    for i in 0..=rings {
        let a = len * i as f32 / rings as f32;
        let f = sh.spine.at(a);
        let mut ring: Vec<[f32; 3]> = (0..k).map(|j| stem_point(&f, j as f32 / k as f32, a, sh.plates, seed)).collect();
        ring.push(ring[0]);
        grid.push(ring);
        centres.push(f.c);
    }
    let mut prev: Vec<u32> = Vec::new();
    for i in 0..=rings {
        let a = len * i as f32 / rings as f32;
        let (lo, hi) = (i.saturating_sub(1), (i + 1).min(rings));
        let ring: Vec<u32> = (0..=k)
            .map(|j| {
                let p = grid[i][j];
                let along = sub(grid[hi][j], grid[lo][j]);
                let round = sub(grid[i][(j + 1) % k], grid[i][(j + k - 1) % k]);
                let mut n = norm(cross(round, along));
                if dot(n, sub(p, centres[i])) < 0.0 {
                    n = scale(n, -1.0);
                }
                bin.vert(p, n, [j as f32 / k as f32, a / girth])
            })
            .collect();
        if !prev.is_empty() {
            for j in 0..k {
                bin.quad(prev[j], prev[j + 1], ring[j + 1], ring[j]);
            }
        }
        prev = ring;
    }
    let f = sh.spine.at(len);
    let tip = bin.vert(add(f.c, scale(f.t, f.r * 0.6)), f.t, [0.5, len / girth + 0.1]);
    for j in 0..k {
        bin.tri(prev[j], prev[j + 1], tip);
    }
}

/// The main shoot's cut end: a rim of bark (the scale paint) from the
/// stem's edge in to the wood, and the wood inside it, cut a little
/// raggedly: its fibres stand unevenly out of the cut, ridged along the
/// radii.
fn cut_end(bins: &mut [Bin; TONES], sh: &Shoot, seed: u32) {
    let f = sh.spine.at(0.0);
    let k = sh.sides;
    let back = scale(f.t, -1.0);
    let rw = 0.8 * f.r;
    let dir = |j: usize| {
        let (s, c) = (TAU * j as f32 / k as f32).sin_cos();
        (add(scale(f.n, c), scale(f.b, s)), TAU * j as f32 / k as f32)
    };
    // How far the wood stands out of the cut at a share `q` of the way out
    // and angle `th`: ragged, fibrous, ridged along the radii.
    let fibre = |q: f32, th: f32| {
        let (s, c) = th.sin_cos();
        let n = perlin3([c * 2.5 * q, s * 2.5 * q, 3.1], seed ^ 0x77);
        let ridge = (th * 19.0 + 3.0 * perlin3([c, s, q * 2.0], seed ^ 0x78)).sin();
        0.00028 * n + 0.00012 * ridge * q + 0.0002 * q * q
    };
    // The rim.
    let rim = &mut bins[Tone::Scale as usize];
    let mut outer = Vec::with_capacity(k + 1);
    let mut inner = Vec::with_capacity(k + 1);
    for j in 0..=k {
        let (out, th) = dir(j % k);
        let p = stem_point(&f, (j % k) as f32 / k as f32, 0.0, sh.plates, seed);
        let n = norm(add(back, scale(out, 0.35)));
        outer.push(rim.vert(p, n, [j as f32 / k as f32, 0.0]));
        let q = add(add(f.c, scale(out, rw)), scale(back, fibre(1.0, th) * 0.5));
        inner.push(rim.vert(above(q, 0.0), n, [j as f32 / k as f32, 0.05]));
    }
    for j in 0..k {
        rim.quad(outer[j], outer[j + 1], inner[j + 1], inner[j]);
    }
    // The wood: rings in from the rim to the pith.
    let wood = &mut bins[Tone::Wood as usize];
    let qs = [1.0f32, 0.72, 0.45, 0.2];
    let mut prev: Vec<u32> = Vec::new();
    for (ri, &q) in qs.iter().enumerate() {
        let ring: Vec<u32> = (0..=k)
            .map(|j| {
                let (out, th) = dir(j % k);
                let p = add(add(f.c, scale(out, rw * q)), scale(back, fibre(q, th)));
                let h = hash(seed ^ ((ri * 97 + j % k) as u32).wrapping_mul(0x2545_f491));
                let tilt = add(scale(f.n, unit_of(h) - 0.5), scale(f.b, unit_of(hash(h)) - 0.5));
                let n = norm(add(back, scale(tilt, 0.5)));
                let d = sub(p, f.c);
                wood.vert(above(p, 0.0), n, [dot(d, f.n), dot(d, f.b)])
            })
            .collect();
        if !prev.is_empty() {
            for j in 0..k {
                wood.quad(prev[j], prev[j + 1], ring[j + 1], ring[j]);
            }
        }
        prev = ring;
    }
    let pith = wood.vert(add(f.c, scale(back, fibre(0.0, 0.0))), back, [0.0, 0.0]);
    for j in 0..k {
        wood.tri(pith, prev[j], prev[j + 1]);
    }
}

/// A closed lump (an ellipsoid) round `c`: half-sizes `h` along the axes
/// `ax` (the first its long one), `around` corners round it and `bands`
/// bands from end to end, nothing under the floor.
fn lump(bin: &mut Bin, c: [f32; 3], ax: [[f32; 3]; 3], h: [f32; 3], around: usize, bands: usize, v0: f32) {
    let girth = TAU * h[1].max(h[2]);
    let at = |sp: f32, cp: f32, ct: f32, st: f32| {
        let p = add(c, add(scale(ax[0], h[0] * sp), add(scale(ax[1], h[1] * cp * ct), scale(ax[2], h[2] * cp * st))));
        let n = norm(add(scale(ax[0], sp / h[0]), add(scale(ax[1], cp * ct / h[1]), scale(ax[2], cp * st / h[2]))));
        (above(p, 0.0), n)
    };
    let (p0, n0) = at(-1.0, 0.0, 1.0, 0.0);
    let start = bin.vert(p0, n0, [0.5, v0]);
    let (p1, n1) = at(1.0, 0.0, 1.0, 0.0);
    let end = bin.vert(p1, n1, [0.5, v0 + 2.0 * h[0] / girth]);
    let mut rings: Vec<Vec<u32>> = Vec::with_capacity(bands);
    for i in 1..bands {
        let (sp, cp) = (-PI / 2.0 + PI * i as f32 / bands as f32).sin_cos();
        let ring = (0..=around)
            .map(|j| {
                let (st, ct) = (TAU * j as f32 / around as f32).sin_cos();
                let (p, n) = at(sp, cp, ct, st);
                bin.vert(p, n, [j as f32 / around as f32, v0 + h[0] * (sp + 1.0) / girth])
            })
            .collect();
        rings.push(ring);
    }
    let (Some(first), Some(last)) = (rings.first(), rings.last()) else { return };
    let (first, last) = (first.clone(), last.clone());
    for j in 0..around {
        bin.tri(start, first[j], first[j + 1]);
        bin.tri(end, last[j], last[j + 1]);
    }
    for w in rings.windows(2) {
        for j in 0..around {
            bin.quad(w[0][j], w[0][j + 1], w[1][j + 1], w[1][j]);
        }
    }
}

/// A spindle along the unit `axis` from `base`: `len` long, `rad` at its
/// widest (a third of the way), rounded at its base and pointed at its tip,
/// `sides` corners round and `rings` rings (a bud, a sheath, a bud scale).
#[allow(clippy::too_many_arguments)]
fn spindle(bin: &mut Bin, base: [f32; 3], axis: [f32; 3], len: f32, rad: f32, sides: usize, rings: usize, v0: f32) {
    let (e1, e2) = basis(axis);
    let prof = |t: f32| {
        if t < 0.35 { rad * (0.55 + 0.45 * (t / 0.35).sqrt()) } else { rad * ((1.0 - t) / 0.65).max(0.0).powf(0.75) }
    };
    let girth = TAU * rad;
    let mut prev: Vec<u32> = Vec::new();
    for i in 0..rings {
        let t = i as f32 / rings as f32;
        let slope = (prof((t + 0.02).min(1.0)) - prof((t - 0.02).max(0.0))) / (0.04 * len);
        let r = prof(t);
        let ring: Vec<u32> = (0..=sides)
            .map(|j| {
                let (s, c) = (TAU * j as f32 / sides as f32).sin_cos();
                let out = add(scale(e1, c), scale(e2, s));
                let p = add(add(base, scale(axis, t * len)), scale(out, r));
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

/// A needle's width along it (share of its full width at `t`, 0 the base,
/// 1 the tip): a little narrower where it leaves the sheath, full width to
/// 0.85, then narrowing to its point.
fn taper(t: f32) -> f32 {
    if t < 0.08 {
        0.72 + 0.28 * t / 0.08
    } else if t < 0.85 {
        1.0
    } else {
        ((1.0 - t) / 0.15).max(0.0).powf(0.7)
    }
}

/// The corners of a needle's cross-section round it (its edge, the pale
/// band's two sides on its upper face, its other edge, its underside).
const NEEDLE_RING: usize = 5;

/// One needle from `base` along the unit `d`, `len` long, in paint `tone`:
/// a flat blade [`WIDTH`] wide and [`THICK`] thick, its broad upper face
/// turned up (toward `sd`, its way out of the bundle, where it faces
/// sideways), a pale band along that face, a little curved away from the
/// shoot (`out` the way out from it) and twisted, its tip a point; any of
/// it that would reach under the floor lies on it.
#[allow(clippy::too_many_arguments)]
fn needle(bins: &mut [Bin; TONES], tone: Tone, base: [f32; 3], d: [f32; 3], sd: [f32; 3], out: [f32; 3], len: f32, rng: &mut Rng) {
    let (e1, e2) = basis(d);
    let ba = rng.range(0.0, TAU);
    // A gentle curve, mostly away from the shoot (a pine needle bows out
    // from its twig), never wild.
    let away = norm(sub(out, scale(d, dot(out, d))));
    let wild = scale(add(scale(e1, ba.cos()), scale(e2, ba.sin())), rng.range(0.0, 0.05));
    let bend = add(add(scale(away, rng.range(0.06, 0.16)), wild), [0.0, -0.04, 0.0]);
    let twist = rng.range(-0.5, 0.5);
    let v0 = rng.range(0.0, 40.0);
    let at = |t: f32| add(base, scale(add(scale(d, t), scale(bend, 0.5 * t * t)), len));
    let mut ps = [[0.0f32; 3]; TS.len() + 1];
    for (i, &t) in TS.iter().enumerate() {
        ps[i] = at(t);
    }
    ps[TS.len()] = above(at(1.0), FLOOR);
    // The ring corners (position, normal, u) along it.
    let mut rings = [[([0.0f32; 3], [0.0f32; 3], 0.0f32); NEEDLE_RING]; TS.len()];
    let mut last_t = d;
    for (i, &t) in TS.iter().enumerate() {
        let tan = norm(sub(ps[i + 1], ps[i.saturating_sub(1)]));
        last_t = tan;
        // The broad face up: the way up square to the needle, leaning to
        // its way out of the bundle.
        let up = sub([0.0, 1.0, 0.0], scale(tan, tan[1]));
        let side = sub(sd, scale(tan, dot(sd, tan)));
        let u0 = norm(add(up, scale(side, 0.6)));
        let (s, c) = (twist * t).sin_cos();
        let u = norm(add(scale(u0, c), scale(cross(tan, u0), s)));
        let w = norm(cross(tan, u));
        let k = taper(t);
        let (hw, hh) = (WIDTH * 0.5 * k, THICK * 0.5 * k);
        let p = ps[i];
        let mut ring = [
            (add(p, scale(w, hw)), norm(add(w, scale(u, 0.2))), 0.0),
            (add(p, add(scale(w, BAND * hw), scale(u, hh))), norm(add(u, scale(w, 0.35))), 0.35),
            (add(p, add(scale(w, -BAND * hw), scale(u, hh))), norm(sub(u, scale(w, 0.35))), 0.65),
            (add(p, scale(w, -hw)), norm(sub(scale(w, -1.0), scale(u, -0.2))), 1.0),
            (add(p, scale(u, -0.9 * hh)), scale(u, -1.0), 0.5),
        ];
        // Lying on the floor where it reaches it.
        let low = ring.iter().map(|c| c.0[1]).fold(f32::MAX, f32::min);
        if low < FLOOR {
            for c in ring.iter_mut() {
                c.0[1] += FLOOR - low;
            }
        }
        rings[i] = ring;
    }
    // The blade (every face but the band's) in its tone, the band in its own.
    let tip_p = ps[TS.len()];
    let tip_v = v0 + len / NEEDLE_UV;
    let bin = &mut bins[tone as usize];
    let mut prev: [u32; NEEDLE_RING] = [0; NEEDLE_RING];
    for (i, ring) in rings.iter().enumerate() {
        let v = v0 + TS[i] * len / NEEDLE_UV;
        let mut cur = [0u32; NEEDLE_RING];
        for (j, c) in ring.iter().enumerate() {
            cur[j] = bin.vert(c.0, c.1, [c.2, v]);
        }
        if i > 0 {
            for j in [0usize, 2, 3, 4] {
                let n = (j + 1) % NEEDLE_RING;
                bin.quad(prev[j], prev[n], cur[n], cur[j]);
            }
        }
        prev = cur;
    }
    let tip = bin.vert(tip_p, last_t, [0.5, tip_v]);
    for j in [0usize, 2, 3, 4] {
        bin.tri(prev[j], prev[(j + 1) % NEEDLE_RING], tip);
    }
    let band = &mut bins[Tone::Band as usize];
    let mut prev = [0u32; 2];
    for (i, ring) in rings.iter().enumerate() {
        let v = v0 + TS[i] * len / NEEDLE_UV;
        let cur = [band.vert(ring[1].0, ring[1].1, [ring[1].2, v]), band.vert(ring[2].0, ring[2].1, [ring[2].2, v])];
        if i > 0 {
            band.quad(prev[0], prev[1], cur[1], cur[0]);
        }
        prev = cur;
    }
    let tip = band.vert(tip_p, last_t, [0.5, tip_v]);
    band.tri(prev[0], prev[1], tip);
}

/// The way out from the stem at frame `f` toward `phi` round it: the
/// bundles under a lying shoot splay to its sides, and those over it lean
/// to its sides too, so each shoot's needles open in a V-shaped fan with
/// its stem showing along the middle.
fn outward(f: &Frame, phi: f32) -> [f32; 3] {
    let mut out = add(scale(f.n, phi.cos()), scale(f.b, phi.sin()));
    out[1] *= if out[1] < 0.0 { 0.5 } else { 0.6 };
    norm(sub(out, scale(f.t, dot(out, f.t))))
}

/// A leaf-base knob on the stem at frame `f`, on its side `out`: a low,
/// long lump along the stem, standing a little proud where a bundle comes (or
/// came) out; `k` its size. Returns where it meets the stem.
fn stub(bin: &mut Bin, f: &Frame, out: [f32; 3], k: f32, rng: &mut Rng) -> [f32; 3] {
    let surf = add(f.c, scale(out, f.r * 0.95));
    let lean = norm(add(scale(f.t, 0.95), scale(out, 0.3)));
    let across = norm(cross(lean, out));
    let up = cross(across, lean);
    let k = k * rng.range(0.85, 1.15);
    lump(bin, add(surf, scale(f.t, 0.0006)), [lean, across, up], [0.0032 * k, 0.0014 * k, 0.0009 * k], 6, 4, rng.range(0.0, 20.0));
    surf
}

/// One bundle of needles on the stem at frame `f` (`s` the share of the
/// shoot's length), at `phi` round it: its leaf-base knob, its papery
/// sheath and two to five needles fanning out of it.
fn bundle(bins: &mut [Bin; TONES], f: &Frame, s: f32, phi: f32, from: f32, rng: &mut Rng) {
    let out = outward(f, phi);
    let surf = stub(&mut bins[Tone::Scale as usize], f, out, 0.85, rng);
    let v0 = rng.range(0.0, 20.0);
    // The way the needles start: swept forward along the shoot, closer to
    // it near the tip, where the young growth is.
    let youth = smoothstep(0.72, 1.0, s);
    let alpha = (0.76 - 0.3 * youth + rng.range(-0.13, 0.13)).clamp(0.3, 1.1);
    let d0 = norm(add(scale(f.t, alpha.cos()), scale(out, alpha.sin())));
    let count = match rng.unit() {
        x if x < 0.15 => 2,
        x if x < 0.5 => 3,
        x if x < 0.8 => 4,
        _ => 5,
    };
    // The sheath: a slim papery sleeve round the needles' bases, wider
    // round a bigger bundle.
    let sb = add(surf, add(scale(out, 0.0008), scale(f.t, 0.001)));
    let sl = rng.range(0.0055, 0.0075);
    spindle(&mut bins[Tone::Scale as usize], sb, d0, sl * 1.12, 0.0008 + 0.00012 * count as f32, 6, 4, v0 + 1.0);
    let top = add(sb, scale(d0, sl));
    // The tone: the young growth near the tips, yellow-olive on the
    // brush's upper side, blue-green under it.
    let tone = if rng.unit() < youth * 0.45 {
        Tone::Young
    } else if out[1] > 0.25 + 0.25 * rng.unit() {
        Tone::Lit
    } else if out[1] < -0.15 - 0.2 * rng.unit() {
        Tone::Shade
    } else {
        Tone::Needle
    };
    // Shorter needles on the shoot's older base, the long brush toward its
    // growing end: so each shoot reads as its own spray.
    let grown = 0.55 + 0.45 * smoothstep(from, from + 0.4, s);
    let len = NEEDLE * grown * (1.0 - 0.3 * youth) * rng.range(0.85, 1.15);
    let (e1, e2) = basis(d0);
    let a0 = rng.range(0.0, TAU);
    for i in 0..count {
        let ang = a0 + TAU * i as f32 / count as f32;
        let sd = add(scale(e1, ang.cos()), scale(e2, ang.sin()));
        let d = norm(add(d0, scale(sd, rng.range(0.08, 0.24))));
        let l = len * rng.range(0.93, 1.07);
        needle(bins, tone, add(top, scale(sd, 0.0005)), d, sd, out, l, rng);
    }
}

/// Every bundle along a shoot, in the pine's spiral, from where its needles
/// start (a few missing at first, and only some on the main shoot's older
/// base, below its side shoots) to its tip; below that, on the older wood,
/// only some of the knobs the fallen bundles left.
fn bundles(bins: &mut [Bin; TONES], sh: &Shoot, density: f32, rng: &mut Rng) {
    let len = sh.spine.length();
    let mut a = 0.05 * len;
    let mut q = 0u32;
    while a < len * 0.985 {
        let s = a / len;
        let phi = q as f32 * GOLDEN + rng.range(-0.25, 0.25);
        q += 1;
        let keep = (0.5 + 0.5 * smoothstep(sh.needles_from, sh.needles_from + 0.05, s)) * if s < sh.sparse_to { 0.6 } else { 1.0 };
        let f = sh.spine.at(a);
        if s < sh.needles_from || rng.unit() >= keep {
            if rng.unit() < 0.6 {
                stub(&mut bins[Tone::Scale as usize], &f, outward(&f, phi), 1.0, rng);
            }
        } else {
            bundle(bins, &f, s, phi, sh.needles_from, rng);
        }
        a += STEP / density.max(0.05) * rng.range(0.8, 1.2);
    }
}

/// The buds at a shoot's tip: one along it and two or three smaller ones
/// round it, with a collar of small pointed bud scales round their base.
fn buds(bin: &mut Bin, sh: &Shoot, rng: &mut Rng) {
    let f = sh.spine.at(sh.spine.length());
    let base = add(f.c, scale(f.t, -f.r * 0.5));
    spindle(bin, base, f.t, 0.0085, f.r * 1.25, 8, 6, rng.range(0.0, 20.0));
    let n = if rng.unit() < 0.5 { 2 } else { 3 };
    let a0 = rng.range(0.0, TAU);
    for i in 0..n {
        let ang = a0 + TAU * i as f32 / n as f32;
        let out = add(scale(f.n, ang.cos()), scale(f.b, ang.sin()));
        let dir = norm(add(scale(f.t, 0.9), scale(out, 0.45)));
        spindle(bin, add(base, scale(out, f.r * 0.6)), dir, rng.range(0.0045, 0.006), f.r * 0.8, 7, 5, rng.range(0.0, 20.0));
    }
    let a1 = rng.range(0.0, TAU);
    for i in 0..6 {
        let ang = a1 + TAU * i as f32 / 6.0;
        let out = add(scale(f.n, ang.cos()), scale(f.b, ang.sin()));
        let dir = norm(add(scale(f.t, 0.75), scale(out, 0.65)));
        let at = add(add(f.c, scale(f.t, -f.r * 1.2)), scale(out, f.r * 0.85));
        spindle(bin, at, dir, rng.range(0.0028, 0.0038), 0.0008, 4, 2, rng.range(0.0, 20.0));
    }
}

/// The cut pine twig: its main shoot [`LENGTH`] long along +x, centred on
/// the origin, lying on y = 0 (its cut end and the needles under it on the
/// floor). `density` thins or thickens the needles and the stem's rings
/// (1 = the default: about 550 needles, under 100,000 triangles).
pub fn twig(seed: u32, density: f32) -> Vec<Part> {
    let density = density.clamp(0.2, 2.0);
    let mut rng = Rng(hash(seed ^ 0x6e65_6564));
    let shoots = layout(&mut rng);
    let mut bins: [Bin; TONES] = Default::default();
    for (k, sh) in shoots.iter().enumerate() {
        let bark_seed = seed.wrapping_add(k as u32 * 7919);
        stem(&mut bins[Tone::Bark as usize], sh, density, bark_seed);
        if k == 0 {
            cut_end(&mut bins, sh, bark_seed);
        }
        bundles(&mut bins, sh, density, &mut rng);
        buds(&mut bins[Tone::Scale as usize], sh, &mut rng);
    }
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

    /// The needle tones (the ones a bundle can take).
    const NEEDLE_TONES: [Tone; 4] = [Tone::Needle, Tone::Lit, Tone::Shade, Tone::Young];

    /// The corners of one needle in its tone's mesh.
    const PER_NEEDLE: usize = NEEDLE_RING * TS.len() + 1;

    #[test]
    fn the_twig_is_whole_and_within_the_budget() {
        let parts = twig(SEED, 1.0);
        assert_eq!(parts.len(), TONES, "every paint drawn");
        let tris: Vec<u32> = parts.iter().map(|p| p.mesh.triangles()).collect();
        let total: u32 = tris.iter().sum();
        println!("pine twig triangles: {total} (needles {}, lit {}, shade {}, young {}, band {}, bark {}, scales {}, wood {})", tris[0], tris[1], tris[2], tris[3], tris[4], tris[5], tris[6], tris[7]);
        assert!(total > 40_000 && total < 95_000, "triangles {total}");
        let needles: usize = NEEDLE_TONES.iter().map(|t| parts[*t as usize].mesh.vertices.len() / PER_NEEDLE).sum();
        println!("pine twig needles: {needles}");
        assert!(needles > 480, "needles {needles}");
        // Every needle carries its pale band.
        assert_eq!(parts[Tone::Band as usize].mesh.vertices.len(), needles * (2 * TS.len() + 1));
        for p in &parts {
            assert_eq!(p.uvs.len(), p.mesh.vertices.len(), "a uv for every corner");
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())));
            assert!(p.uvs.iter().all(|u| u[0].is_finite() && u[1].is_finite()));
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            assert!(p.mesh.vertices.iter().all(|v| ((v[3] * v[3] + v[4] * v[4] + v[5] * v[5]) - 1.0).abs() < 1e-3), "unit normals");
        }
    }

    #[test]
    fn the_twig_lies_on_the_floor_at_its_real_size() {
        let parts = twig(SEED, 1.0);
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for v in all(&parts) {
            for k in 0..3 {
                lo[k] = lo[k].min(v[k]);
                hi[k] = hi[k].max(v[k]);
            }
        }
        assert!(lo[1] >= -1e-6, "nothing under the floor: {}", lo[1]);
        assert!(hi[1] < 0.15, "a twig lying down, not standing: {}", hi[1]);
        assert!(hi[0] - lo[0] > 0.3 && hi[0] - lo[0] < 0.5, "length {}", hi[0] - lo[0]);
        assert!(hi[2] - lo[2] > 0.15 && hi[2] - lo[2] < 0.45, "spread {}", hi[2] - lo[2]);
        // The cut end rests on the floor, and needles lie on it.
        let wood = &parts[Tone::Wood as usize].mesh;
        assert!(wood.vertices.iter().any(|v| v[1] < 0.25 * RADIUS), "the cut end's wood low by the floor");
        let foot = all(&parts).filter(|v| v[0] < -0.5 * LENGTH + 0.002 && v[1] < 0.001).count();
        assert!(foot > 0, "the cut end's rim on the floor");
        let resting = NEEDLE_TONES.iter().flat_map(|t| parts[*t as usize].mesh.vertices.iter()).filter(|v| v[1] < FLOOR + THICK).count();
        assert!(resting > 50, "needles lying on the floor: {resting}");
    }

    #[test]
    fn the_bark_is_raised_in_scale_plates() {
        // Round a stem the relief runs from the furrows to the plates' raised
        // ends, and along it each plate rises to its upper end.
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for i in 0..400 {
            for j in 0..28 {
                let h = scale_relief(j as f32 / 28.0, i as f32 * 0.0002, 7.0, 5);
                lo = lo.min(h);
                hi = hi.max(h);
            }
        }
        assert!(lo < 0.05 && hi > 0.85, "relief {lo}..{hi}");
        // The seam: the relief at u = 0 and u = 1 is the same.
        for i in 0..50 {
            let a = i as f32 * 0.0013;
            assert!((scale_relief(0.0, a, 7.0, 9) - scale_relief(1.0, a, 7.0, 9)).abs() < 1e-4);
        }
        // The stem's normals follow the plates: not all of them square to
        // the spine.
        let parts = twig(SEED, 1.0);
        let bark = &parts[Tone::Bark as usize].mesh;
        assert!(bark.triangles() > 15_000, "a fine stem: {}", bark.triangles());
    }

    #[test]
    fn the_needles_lean_forward_and_bundle_in_sheaths() {
        let mut rng = Rng(3);
        let shoots = layout(&mut rng);
        let main = &shoots[0];
        let f = main.spine.at(0.5 * main.spine.length());
        for trial in 0..12 {
            let mut bins: [Bin; TONES] = Default::default();
            bundle(&mut bins, &f, 0.5, 0.3 + trial as f32, main.needles_from, &mut rng);
            let tone = NEEDLE_TONES.iter().find(|t| !bins[**t as usize].m.vertices.is_empty()).copied().unwrap_or(Tone::Needle);
            let n = &bins[tone as usize];
            let count = n.m.vertices.len() / PER_NEEDLE;
            assert!((2..=5).contains(&count), "a bundle of two to five: {count}");
            for k in 0..count {
                let (b, tip) = (n.m.vertices[k * PER_NEEDLE], n.m.vertices[(k + 1) * PER_NEEDLE - 1]);
                let d = norm(sub([tip[0], tip[1], tip[2]], [b[0], b[1], b[2]]));
                assert!(dot(d, f.t) > 0.1, "needle {k} leans toward the tip");
                let l = dot(sub([tip[0], tip[1], tip[2]], [b[0], b[1], b[2]]), sub([tip[0], tip[1], tip[2]], [b[0], b[1], b[2]])).sqrt();
                assert!(l > 0.04 && l < 0.11, "needle {k} length {l}");
            }
            assert!(!bins[Tone::Scale as usize].m.indices.is_empty(), "a knob and a sheath");
            assert!(!bins[Tone::Band as usize].m.indices.is_empty(), "the needles' pale band");
        }
    }

    #[test]
    fn the_needles_are_full_width_to_near_the_tip() {
        assert!((taper(0.5) - 1.0).abs() < 1e-6 && (taper(0.84) - 1.0).abs() < 1e-6);
        assert!(taper(0.93) < 0.7 && taper(0.999) < 0.05);
    }

    #[test]
    fn the_same_seed_makes_the_same_twig() {
        let (a, b) = (twig(5, 0.5), twig(5, 0.5));
        assert_eq!(a.len(), b.len());
        for (p, q) in a.iter().zip(&b) {
            assert_eq!(p.mesh.vertices, q.mesh.vertices);
            assert_eq!(p.mesh.indices, q.mesh.indices);
        }
        let c = twig(6, 0.5);
        assert_ne!(a[0].mesh.vertices, c[0].mesh.vertices, "another seed, another twig");
        assert!(twig(SEED, 0.5)[0].mesh.triangles() < twig(SEED, 1.0)[0].mesh.triangles(), "density thins the needles");
    }

    #[test]
    fn the_paints_are_the_catalogue_rows() {
        use evani_material_recipes::catalog::Catalog;
        use evani_material_recipes::gltf::gltf_material;
        let cat = Catalog::bundled().expect("the bundled catalogue");
        for (id, s) in [("needle.pine", NEEDLE_ROW), ("bark.pine", BARK_ROW)] {
            let r = cat.row(id).unwrap_or_else(|| panic!("no catalogue row {id}"));
            let m = gltf_material(&cat, r).unwrap_or_else(|e| panic!("{id}: {e}"));
            assert_eq!(m["extras"]["evani_recipe"].as_str(), Some(s.block_hex().as_str()), "{id}");
            let rough = m["pbrMetallicRoughness"]["roughnessFactor"].as_f64().unwrap_or(1.0) as f32;
            assert!((rough - s.roughness).abs() < 1e-3, "{id} roughness {rough}");
        }
        // Every needle tone stays the foliage recipe, drawn as single leaves
        // with the light through them and no glints (gloss under 0.3); the
        // stem stays the bark recipe, drawn smooth (its plates are geometry).
        for s in &surfaces(SEED)[..5] {
            assert_eq!((s.block[0], s.block[1], s.block[2]), (NEEDLE_ROW.block[0], 0, 0x01));
            assert!(s.number_of(3) <= 0.3, "no glints on a needle");
        }
        assert_eq!((bark(SEED).block[0], bark(SEED).block[1]), (BARK_ROW.block[0], 2));
    }
}
