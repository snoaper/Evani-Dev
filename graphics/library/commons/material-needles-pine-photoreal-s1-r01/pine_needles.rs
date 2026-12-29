//! Pine needles (Evani.commons column 108, photoreal, 2026-11-25): the
//! catalogue's `needle.pine` ("Needles, pine": long clustered dark green
//! needles) shown the way a studio shows a material that grows on a plant:
//! a cut pine twig lying on the floor, so a studio shot, the Material
//! library or a game shows the needles at their real size, on the twig they
//! grow from. The reference is such a still: a main shoot about a third of
//! a metre long rising from its cut end on the floor, two side shoots, and
//! every shoot a brush of long blue-green needles in bundles of two and
//! three out of brown scale stubs on a scaly brown stem.
//!
//! Everything down to a millimetre is real geometry. Each shoot is a tube
//! along a gently bent spine (the main one held a couple of centimetres off
//! the floor by the needles under it, its cut end resting on the floor),
//! its bark raised in long ridges. Along it, in the pine's spiral (the
//! golden angle), every bundle of needles stands on its own leaf-base stub
//! (a small lump leaning toward the tip) and comes out of a short papery
//! sheath; each needle is a thin tapered blade, a little curved and
//! twisted, its tip a point. Needles that would reach under the floor lie
//! on it instead. The needles lean forward along the shoot, closer to it
//! and shorter near the tip, where the young growth gathers in a brush
//! round the buds. The cut end shows pale wood.
//!
//! The paints are the catalogue's own rows: the needles are `needle.pine`
//! ([`NEEDLE_ROW`]) drawn as single leaves (its spray variant paints a
//! whole sprig on one card; a real needle carries its own shape), the stem
//! `bark.pine` ([`BARK_ROW`]) in the twig's thin brown, the stubs, sheaths
//! and buds the same bark redder, and the cut end the wood recipe's end
//! grain in pale pine. A game lists the `foliage`, `bark` and `wood`
//! recipes to draw it.
//!
//! [`twig`] is the whole twig, its main shoot along +x, lying on y = 0.

use std::f32::consts::{PI, TAU};

use evani_procedural::Part;
use evani_procedural::noise::{hash, perlin3, smoothstep};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

/// The twig's default seed (the column's number).
pub const SEED: u32 = 108;
/// The main shoot's length from its cut end to its bud (m).
pub const LENGTH: f32 = 0.34;
/// The main shoot's radius at its cut end (m).
pub const RADIUS: f32 = 0.0075;
/// How high the needles under it hold the main shoot off the floor (m).
pub const LIFT: f32 = 0.02;
/// A needle's length in the middle of a shoot (m).
pub const NEEDLE: f32 = 0.08;
/// A needle's width and thickness (m).
const WIDTH: f32 = 0.0026;
const THICK: f32 = 0.0012;
/// Bundles of needles along a shoot, one every this far (m) at density 1:
/// few enough that each shoot reads as its own brush, the floor showing
/// between its needles.
const STEP: f32 = 0.004;
/// The stem's rings, one every this far (m) at density 1.
const RING: f32 = 0.0016;
/// The pine's spiral: the golden angle (rad).
const GOLDEN: f32 = 2.399_963;
/// The lowest a needle reaches (m): lying on the floor.
const FLOOR: f32 = 0.0006;
/// A needle's rings along it (share of its length); its tip is a point.
const TS: [f32; 8] = [0.0, 0.1, 0.24, 0.4, 0.56, 0.7, 0.82, 0.92];
/// A needle's paint pattern: one uv unit is this long (m).
const NEEDLE_UV: f32 = 0.08;

/// How many paints the twig uses.
const TONES: usize = 5;

/// Which paint a part takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tone {
    /// The needles.
    Needle = 0,
    /// The young needles near the shoots' tips: a lighter, yellower green.
    Young = 1,
    /// The stems' bark.
    Bark = 2,
    /// The leaf-base stubs, the needles' sheaths and the buds.
    Scale = 3,
    /// The cut end's wood.
    Wood = 4,
}

/// The catalogue's `needle.pine` row, as its own encoder writes it (a test
/// checks it against the catalogue).
pub const NEEDLE_ROW: Surface = Surface::hex("1401030d1e3a1e2e4a227a9a404d994d590dff00000000020000000000000000", 0.5, 0.0);
/// The catalogue's `bark.pine` row (checked the same way).
pub const BARK_ROW: Surface = Surface::hex("050101cd8a4e302a1a12a86a48e6b3241a491a00000000a10000000000000000", 0.902, 0.0);

/// The needles' colour (sRGB bytes): a greyed blue-green, the sage of a
/// pine's waxy needles.
pub const NEEDLE_A: [u8; 3] = [82, 100, 86];
/// Their second colour: an olive some needles lean to.
pub const NEEDLE_B: [u8; 3] = [120, 124, 80];
/// The light through them.
pub const NEEDLE_C: [u8; 3] = [110, 138, 90];
/// The young needles' colour and second colour.
pub const YOUNG_A: [u8; 3] = [92, 108, 80];
pub const YOUNG_B: [u8; 3] = [118, 124, 80];
/// The stem's bark, its furrows and its grey patches.
pub const BARK_A: [u8; 3] = [92, 74, 58];
pub const BARK_B: [u8; 3] = [44, 31, 22];
pub const BARK_C: [u8; 3] = [140, 130, 114];
/// The stubs', sheaths' and buds' red-brown, its dark and its pale edges.
pub const SCALE_A: [u8; 3] = [88, 60, 42];
pub const SCALE_B: [u8; 3] = [42, 28, 19];
pub const SCALE_C: [u8; 3] = [132, 112, 90];
/// The cut end's pale early wood and its darker late wood.
pub const WOOD_A: [u8; 3] = [222, 200, 152];
pub const WOOD_B: [u8; 3] = [178, 142, 92];

/// A colour from sRGB bytes into colour `k` of `s`.
fn col(s: Surface, k: usize, c: [u8; 3]) -> Surface {
    s.set_colour(k, [srgb_to_linear(c[0]), srgb_to_linear(c[1]), srgb_to_linear(c[2])])
}

/// The pine needles as a paint for real needles: the catalogue's
/// `needle.pine` as single leaves (variant 0) with the light through them
/// and no painted veins (a needle's veins are under a pixel at any distance
/// that shows the needle), its colours a muted blue-green with olive among
/// them, a little more varied and waxier than the row. Its uv: u across the
/// needle, v along it, one unit every [`NEEDLE_UV`].
pub fn needles(seed: u32) -> Surface {
    let s = NEEDLE_ROW.seed(seed).variant(0).extras(0x01).number(0, 0.6).number(1, 0.65).number(3, 0.7).scale(1.0);
    col(col(col(s, 0, NEEDLE_A), 1, NEEDLE_B), 2, NEEDLE_C)
}

/// The young needles' paint: [`needles`] lighter and yellower.
fn young(seed: u32) -> Surface {
    col(col(needles(seed ^ 0x3c), 0, YOUNG_A), 1, YOUNG_B)
}

/// The twig's bark: the catalogue's `bark.pine` (plated) in the thin brown
/// of a young shoot. Its uv: u once round the stem, v along it in turns of
/// the shoot's base girth.
pub fn bark(seed: u32) -> Surface {
    let s = BARK_ROW.seed(seed).scale(1.0);
    col(col(col(s, 0, BARK_A), 1, BARK_B), 2, BARK_C)
}

/// The stubs', sheaths' and buds' paint: the same bark, redder.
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
    [needles(seed), young(seed), bark(seed), scales(seed), wood(seed)]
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

/// A shoot: its spine, where its needles start (share of its length) and
/// the stem's corners round.
struct Shoot {
    spine: Spine,
    needles_from: f32,
    sides: usize,
}

/// The twig's three shoots: the main one along +x, its cut end on the
/// floor, rising over its first half to [`LIFT`] and bowing a little toward
/// +z; one side shoot toward -z a quarter of the way along, the other toward
/// +z a third of the way, each curving back toward the main one's way.
fn layout(rng: &mut Rng) -> Vec<Shoot> {
    let ph = [rng.range(0.0, TAU), rng.range(0.0, TAU)];
    let bow = rng.range(0.007, 0.013);
    let main = Spine::from(160, |s| {
        let r = RADIUS * (1.0 - 0.3 * s);
        let x = -0.5 * LENGTH + s * LENGTH;
        let z = bow * (PI * s).sin() + 0.0022 * (s * 13.0 + ph[0]).sin();
        let y = r + LIFT * smoothstep(0.02, 0.5, s) + 0.0025 * (s * 9.0 + ph[1]).sin() * smoothstep(0.1, 0.5, s);
        ([x, y, z], r)
    });
    let a = side(&main, 0.235 + rng.range(-0.02, 0.02), 0.86 + rng.range(-0.08, 0.08), 0.14 * rng.range(0.92, 1.08), rng);
    let b = side(&main, 0.355 + rng.range(-0.02, 0.02), -0.72 + rng.range(-0.08, 0.08), 0.165 * rng.range(0.92, 1.08), rng);
    vec![
        Shoot { spine: main, needles_from: 0.2, sides: 14 },
        Shoot { spine: a, needles_from: 0.07, sides: 10 },
        Shoot { spine: b, needles_from: 0.07, sides: 10 },
    ]
}

/// A side shoot out of the main one at `s0` (share of its length), turned
/// `ang` from its way (rad; + toward -z), `len` long.
fn side(main: &Spine, s0: f32, ang: f32, len: f32, rng: &mut Rng) -> Spine {
    let f = main.at(s0 * main.length());
    let d = norm(turn_y([f.t[0], 0.0, f.t[2]], ang));
    let back = norm([f.t[0], 0.0, f.t[2]]);
    let ph = rng.range(0.0, TAU);
    let r0 = f.r * 0.78;
    Spine::from(90, |s| {
        let mut p = add(add(f.c, scale(d, s * len)), scale(sub(back, d), 0.22 * s * s * len));
        p[1] += 0.004 * s + 0.0015 * (s * 8.0 + ph).sin() * s;
        (p, r0 * (1.0 - 0.45 * s))
    })
}

/// A point of the stem's surface: corner `j` of `k` round the frame at arc
/// length `a`, the bark raised in long ridges; and its outward normal.
fn stem_point(f: &Frame, j: usize, k: usize, a: f32, seed: u32) -> ([f32; 3], [f32; 3]) {
    let th = TAU * j as f32 / k as f32;
    let (s, c) = th.sin_cos();
    let out = add(scale(f.n, c), scale(f.b, s));
    let bump = 0.06 * perlin3([c * 2.2, s * 2.2, a * 55.0], seed) + 0.035 * perlin3([c * 5.0, s * 5.0, a * 170.0], seed ^ 0x51);
    (above(add(f.c, scale(out, f.r * (1.0 + bump))), 0.0), out)
}

/// The shoot's stem: a tube along its spine, closed in a point at its tip
/// (inside the buds).
fn stem(bin: &mut Bin, sh: &Shoot, density: f32, seed: u32) {
    let len = sh.spine.length();
    let k = sh.sides;
    let rings = ((len * density / RING).ceil() as usize).max(4);
    let girth = TAU * sh.spine.r[0];
    let mut prev: Vec<u32> = Vec::new();
    for i in 0..=rings {
        let a = len * i as f32 / rings as f32;
        let f = sh.spine.at(a);
        let ring: Vec<u32> = (0..=k)
            .map(|j| {
                let (p, n) = stem_point(&f, j, k, a, seed);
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

/// The main shoot's cut end: a disc of wood across its first ring.
fn cut_end(bin: &mut Bin, sh: &Shoot, seed: u32) {
    let f = sh.spine.at(0.0);
    let k = sh.sides;
    let back = scale(f.t, -1.0);
    let centre = bin.vert(f.c, back, [0.0, 0.0]);
    let ring: Vec<u32> = (0..=k)
        .map(|j| {
            let (p, _) = stem_point(&f, j, k, 0.0, seed);
            let d = sub(p, f.c);
            bin.vert(p, back, [dot(d, f.n), dot(d, f.b)])
        })
        .collect();
    for j in 0..k {
        bin.tri(centre, ring[j], ring[j + 1]);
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
/// `sides` corners round and `rings` rings (a bud, a sheath's end).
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
/// 1 the tip): nearly full to past half way, then narrowing to its point.
fn taper(t: f32) -> f32 {
    if t < 0.55 { 0.88 + 0.12 * t / 0.55 } else { ((1.0 - t) / 0.45).max(0.0).powf(0.8) }
}

/// One needle from `base` along the unit `d`, `len` long: a thin blade
/// [`WIDTH`] wide and [`THICK`] thick (its thin side toward `sd`, the way to
/// its neighbour in the bundle), a little curved away from the shoot (`out`
/// the way out from it) and twisted, its tip a point; any of it that would
/// reach under the floor lies on it.
fn needle(bin: &mut Bin, base: [f32; 3], d: [f32; 3], sd: [f32; 3], out: [f32; 3], len: f32, rng: &mut Rng) {
    let (e1, e2) = basis(d);
    let ba = rng.range(0.0, TAU);
    // A little curved, mostly away from the shoot (a pine needle bows out
    // from its twig), never wildly.
    let away = norm(sub(out, scale(d, dot(out, d))));
    let wild = scale(add(scale(e1, ba.cos()), scale(e2, ba.sin())), rng.range(0.0, 0.07));
    let bend = add(add(scale(away, rng.range(0.04, 0.12)), wild), [0.0, -0.03, 0.0]);
    let twist = rng.range(-0.7, 0.7);
    let v0 = rng.range(0.0, 40.0);
    let lo = FLOOR + WIDTH * 0.5;
    let at = |t: f32| above(add(base, scale(add(scale(d, t), scale(bend, 0.5 * t * t)), len)), lo);
    let mut ps = [[0.0f32; 3]; TS.len() + 1];
    for (i, &t) in TS.iter().enumerate() {
        ps[i] = at(t);
    }
    ps[TS.len()] = above(at(1.0), FLOOR);
    let mut prev: [u32; 5] = [0; 5];
    let mut last_t = d;
    for (i, &t) in TS.iter().enumerate() {
        let tan = norm(sub(ps[i + 1], ps[i.saturating_sub(1)]));
        last_t = tan;
        let u0 = norm(sub(sd, scale(tan, dot(sd, tan))));
        let (s, c) = (twist * t).sin_cos();
        let u = norm(add(scale(u0, c), scale(cross(tan, u0), s)));
        let w = norm(cross(tan, u));
        let k = taper(t);
        let (hw, hh) = (WIDTH * 0.5 * k, THICK * 0.5 * k);
        let v = v0 + t * len / NEEDLE_UV;
        let ring = [
            bin.vert(add(ps[i], scale(w, hw)), w, [0.0, v]),
            bin.vert(add(ps[i], scale(u, hh)), u, [0.5, v]),
            bin.vert(add(ps[i], scale(w, -hw)), scale(w, -1.0), [1.0, v]),
            bin.vert(add(ps[i], scale(u, -hh)), scale(u, -1.0), [0.5, v]),
        ];
        let ring = [ring[0], ring[1], ring[2], ring[3], ring[0]];
        if i > 0 {
            for j in 0..4 {
                bin.quad(prev[j], prev[j + 1], ring[j + 1], ring[j]);
            }
        }
        prev = ring;
    }
    let tip = bin.vert(ps[TS.len()], last_t, [0.5, v0 + len / NEEDLE_UV]);
    for j in 0..4 {
        bin.tri(prev[j], prev[j + 1], tip);
    }
}

/// The way out from the stem at frame `f` toward `phi` round it, laid
/// flatter: a lying shoot's bundles splay to its sides, those under it most.
fn outward(f: &Frame, phi: f32) -> [f32; 3] {
    let mut out = add(scale(f.n, phi.cos()), scale(f.b, phi.sin()));
    out[1] *= if out[1] < 0.0 { 0.55 } else { 0.75 };
    norm(sub(out, scale(f.t, dot(out, f.t))))
}

/// A leaf-base stub on the stem at frame `f`, on its side `out`: a low knob
/// along the stem, its upper end standing a little proud where a bundle
/// comes (or came) out. Returns where it meets the stem.
fn stub(bin: &mut Bin, f: &Frame, out: [f32; 3], rng: &mut Rng) -> [f32; 3] {
    let surf = add(f.c, scale(out, f.r));
    let lean = norm(add(scale(f.t, 0.95), scale(out, 0.3)));
    let across = norm(cross(lean, out));
    let up = cross(across, lean);
    let k = rng.range(0.85, 1.15);
    lump(bin, add(surf, scale(f.t, 0.0005)), [lean, across, up], [0.0036 * k, 0.0021 * k, 0.0015 * k], 7, 5, rng.range(0.0, 20.0));
    surf
}

/// One bundle of needles on the stem at frame `f` (`s` the share of the
/// shoot's length), at `phi` round it: its leaf-base stub, its sheath and
/// two or three needles.
fn bundle(bins: &mut [Bin; TONES], f: &Frame, s: f32, phi: f32, from: f32, rng: &mut Rng) {
    let out = outward(f, phi);
    let surf = stub(&mut bins[Tone::Scale as usize], f, out, rng);
    let v0 = rng.range(0.0, 20.0);
    // The way the needles start: swept forward along the shoot, closer to
    // it near the tip, where the young growth is.
    let youth = smoothstep(0.72, 1.0, s);
    let alpha = (0.74 - 0.32 * youth + rng.range(-0.12, 0.12)).clamp(0.25, 1.1);
    let d0 = norm(add(scale(f.t, alpha.cos()), scale(out, alpha.sin())));
    // The sheath: short and papery.
    let sb = add(surf, add(scale(out, 0.0014), scale(f.t, 0.002)));
    let sl = rng.range(0.003, 0.004);
    spindle(&mut bins[Tone::Scale as usize], sb, d0, sl * 1.15, 0.0012, 6, 3, v0 + 1.0);
    let top = add(sb, scale(d0, sl));
    // The needles.
    let count = if rng.unit() < 0.3 { 3 } else { 2 };
    let tone = if rng.unit() < youth * 0.35 { Tone::Young } else { Tone::Needle };
    let len = NEEDLE * (1.0 - 0.32 * youth) * rng.range(0.82, 1.18) * if s < from + 0.05 { 0.85 } else { 1.0 };
    let (e1, e2) = basis(d0);
    let a0 = rng.range(0.0, TAU);
    for i in 0..count {
        let ang = a0 + TAU * i as f32 / count as f32;
        let sd = add(scale(e1, ang.cos()), scale(e2, ang.sin()));
        let d = norm(add(d0, scale(sd, rng.range(0.04, 0.12))));
        let l = len * rng.range(0.93, 1.07);
        needle(&mut bins[tone as usize], add(top, scale(sd, 0.0004)), d, sd, out, l, rng);
    }
}

/// Every bundle along a shoot, in the pine's spiral, from where its needles
/// start (a few missing at first) to its tip; below that, on the older wood,
/// only the stubs the fallen bundles left.
fn bundles(bins: &mut [Bin; TONES], sh: &Shoot, density: f32, rng: &mut Rng) {
    let len = sh.spine.length();
    let mut a = 0.05 * len;
    let mut q = 0u32;
    while a < len * 0.985 {
        let s = a / len;
        let phi = q as f32 * GOLDEN + rng.range(-0.25, 0.25);
        q += 1;
        let keep = 0.35 + 0.65 * smoothstep(sh.needles_from, sh.needles_from + 0.08, s);
        let f = sh.spine.at(a);
        if s < sh.needles_from || rng.unit() >= keep {
            stub(&mut bins[Tone::Scale as usize], &f, outward(&f, phi), rng);
        } else {
            bundle(bins, &f, s, phi, sh.needles_from, rng);
        }
        a += STEP / density.max(0.05) * rng.range(0.8, 1.2);
    }
}

/// The buds at a shoot's tip: one along it and two or three smaller ones
/// round it.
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
}

/// The cut pine twig: its main shoot [`LENGTH`] long along +x, centred on
/// the origin, lying on y = 0 (its cut end and the needles under it on the
/// floor). `density` thins or thickens the needles and the stem's rings
/// (1 = the default: about 300 needles, under 100,000 triangles).
pub fn twig(seed: u32, density: f32) -> Vec<Part> {
    let density = density.clamp(0.2, 2.0);
    let mut rng = Rng(hash(seed ^ 0x6e65_6564));
    let shoots = layout(&mut rng);
    let mut bins: [Bin; TONES] = Default::default();
    for (k, sh) in shoots.iter().enumerate() {
        let bark_seed = seed.wrapping_add(k as u32 * 7919);
        stem(&mut bins[Tone::Bark as usize], sh, density, bark_seed);
        if k == 0 {
            cut_end(&mut bins[Tone::Wood as usize], sh, bark_seed);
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

    #[test]
    fn the_twig_is_whole_and_within_the_budget() {
        let parts = twig(SEED, 1.0);
        assert_eq!(parts.len(), TONES, "every paint drawn");
        let tris: Vec<u32> = parts.iter().map(|p| p.mesh.triangles()).collect();
        let total: u32 = tris.iter().sum();
        println!("pine twig triangles: {total} (needles {}, young {}, bark {}, scales {}, wood {})", tris[0], tris[1], tris[2], tris[3], tris[4]);
        assert!(total > 25_000 && total < 100_000, "triangles {total}");
        let needles = (tris[0] + tris[1]) / (8 * (TS.len() as u32 - 1) + 4);
        assert!(needles > 250, "needles {needles}");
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
        assert!(hi[1] < 0.12, "a twig lying down, not standing: {}", hi[1]);
        assert!(hi[0] - lo[0] > 0.3 && hi[0] - lo[0] < 0.5, "length {}", hi[0] - lo[0]);
        assert!(hi[2] - lo[2] > 0.15 && hi[2] - lo[2] < 0.45, "spread {}", hi[2] - lo[2]);
        // The cut end rests on the floor, and needles lie on it.
        let wood = &parts[Tone::Wood as usize].mesh;
        assert!(wood.vertices.iter().any(|v| v[1] < 0.001), "the cut end on the floor");
        let resting = all(&parts[..2]).filter(|v| v[1] < FLOOR + THICK).count();
        assert!(resting > 50, "needles lying on the floor: {resting}");
    }

    #[test]
    fn the_needles_lean_forward_and_bundle_on_stubs() {
        let mut rng = Rng(3);
        let shoots = layout(&mut rng);
        let main = &shoots[0];
        let mut bins: [Bin; TONES] = Default::default();
        let f = main.spine.at(0.5 * main.spine.length());
        bundle(&mut bins, &f, 0.5, 0.3, main.needles_from, &mut rng);
        let n = &bins[Tone::Needle as usize];
        let per = 4 * TS.len() + 1;
        let count = n.m.vertices.len() / per;
        assert!(count == 2 || count == 3, "a bundle of two or three: {count}");
        for k in 0..count {
            let (b, tip) = (n.m.vertices[k * per], n.m.vertices[(k + 1) * per - 1]);
            let d = norm(sub([tip[0], tip[1], tip[2]], [b[0], b[1], b[2]]));
            assert!(dot(d, f.t) > 0.1, "needle {k} leans toward the tip");
            let l = dot(sub([tip[0], tip[1], tip[2]], [b[0], b[1], b[2]]), sub([tip[0], tip[1], tip[2]], [b[0], b[1], b[2]])).sqrt();
            assert!(l > 0.04 && l < 0.1, "needle {k} length {l}");
        }
        assert!(!bins[Tone::Scale as usize].m.indices.is_empty(), "a stub and a sheath");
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
        // The needles stay the foliage recipe, drawn as single leaves with
        // the light through them; the stem stays the plated bark.
        let n = needles(SEED);
        assert_eq!((n.block[0], n.block[1], n.block[2]), (NEEDLE_ROW.block[0], 0, 0x01));
        assert_eq!((bark(SEED).block[0], bark(SEED).block[1]), (BARK_ROW.block[0], BARK_ROW.block[1]));
    }
}
