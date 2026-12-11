// evani-block material: material-soil-dark-loam 0
// evani-block seed: soil::SEED
// evani-block heap: soil::heap(soil::RADIUS, soil::HEIGHT, seed, 1.0)
// evani-block styled: "WK08" => soil::voxel::block(soil::voxel::CELLS, soil::voxel::SIZE, soil::voxel::SEED ^ (seed ^ soil::SEED))
// evani-block styled: "WK16" => soil::gothic::heap(soil::RADIUS, soil::HEIGHT, seed, 1.0)
//! Dark loam (the Asset Studio dark loam session, column 69, 2026-11-10): the
//! catalogue's `ground.soil.loam` ("Soil, dark loam": crumbly dark brown with
//! small clods) shown the way a studio shows a soil, as a tipped heap on a
//! floor, so a studio shot, the Material library or a game shows the
//! material at its real scale.
//!
//! The heap is real geometry at three scales. Its body is one surface: a
//! rounded peak a little off centre, sides at a moist loam's angle of
//! repose, a thin apron at the foot that runs out under the floor, with
//! broad slumps, clods half sunk in it (blocks of three sizes, more on the
//! lower slopes) and low lumps of about two centimetres. Past the rim the
//! surface dips under the floor and only its clods and lumps stand out of
//! it, so the foot breaks up into loose bits instead of ending in a line.
//! On it and round it lie separate lumps: a few big clods broken to broad
//! flat faces, medium ones, a few hundred crumbs and grains scattered over
//! the slopes and out over the floor, and short pale bits of root and straw.
//!
//! The paint is the catalogue row itself ([`presets::GROUND_SOIL_LOAM`], a
//! game that lists the `ground` recipe draws it the same) in a few tones, as
//! the recipe's crumb (its cracks at their finest with clump over 0.8: fine
//! porous earth, a pattern in space, so it keeps its size on every slope:
//! lumps of 7 and 3 mm, crumbs, grains of 2 mm with a tone each, pores, and
//! the relief's own shade towards the light), so everything under a
//! centimetre comes from the recipe and everything over it is geometry,
//! smooth at the size of its faces (round 3: a mesh that tried to hold the
//! grain read as folded flakes). Two kinds of paint keep the soil's parts
//! apart: loose earth (clump 1) on the body, the crumbs and the grains, a
//! compact face (clump 0.85: low lumps, few pores) on the clods.
//!
//! [`heap`] is the whole heap at the origin, standing on y = 0.
//!
//! Evani.commons, photoreal (column 69, 2026-11-24, its locked reference: a
//! broad dumped pile of near-black loam on a warm grey sweep): the heap is
//! lower and broader than the studio's first one (30 cm on an oval foot
//! about 96 by 77 cm, [`STRETCH`]), its soil a darker, less orange brown with
//! pale mineral grains, its clods rounder lumps (fewer flat fractures), and
//! dry leaves, bits of bark and small twigs lie on it as real geometry.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use evani_procedural::Part;
use evani_procedural::noise::{cells2_id, fbm, hash, perlin2, perlin3, smoothstep};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

/// The heap's base radius (m) at the default size: the mean of its oval
/// foot's two half widths (longer along x, [`STRETCH`]).
pub const RADIUS: f32 = 0.43;
/// Its height (m).
pub const HEIGHT: f32 = 0.3;
/// How much longer the foot is along x than across it (a dumped pile, not a
/// poured cone): the half widths are `RADIUS * SQ` and `RADIUS / SQ`.
pub const STRETCH: f32 = 1.25;
/// The square root of [`STRETCH`].
const SQ: f32 = 1.118_034;
/// Where the peak stands off the base's centre (m: x, z, on the foot drawn
/// round, before the stretch), so one side is longer and gentler than the
/// other, as a tipped heap's.
pub const PEAK: [f32; 2] = [-0.025, 0.01];
/// A low shoulder on the long side (+x), half way down: where it stands (m,
/// x and z), how high it lifts the soil (a share of the height) and how wide
/// it is (m).
const SHOULDER: [f32; 4] = [0.2, -0.05, 0.12, 0.1];

/// How many paints the heap uses.
const TONES: usize = 6;

/// Which paint a part takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tone {
    /// The heap's body and the lumps of its own colour.
    Body = 0,
    /// Drier, a little lighter clods.
    Clod = 1,
    /// Damp, darker clods and grains.
    Damp = 2,
    /// Pale bits of root and straw.
    Fleck = 3,
    /// Dry leaves and bits of bark.
    Leaf = 4,
    /// Small dead twigs.
    Twig = 5,
}

/// A colour from sRGB bytes into colour `k` of `s`.
fn col(s: Surface, k: usize, c: [u8; 3]) -> Surface {
    s.set_colour(k, [srgb_to_linear(c[0]), srgb_to_linear(c[1]), srgb_to_linear(c[2])])
}

/// The soil's colours (sRGB bytes): the body, the drier clods, the damp
/// ones, the fibres of root and straw, the dry leaves and bark, the twigs.
/// A darker, less orange brown than the studio's first heap (its reference
/// measured: the shaded top about 44, 33, 27 and the lit flank 74, 53, 42 as
/// drawn), each with pale mineral grains as its colour B.
const BODY: [u8; 3] = [102, 84, 73];
const CLOD: [u8; 3] = [110, 91, 79];
const DAMP: [u8; 3] = [82, 68, 59];
const SPECK: [[u8; 3]; 3] = [[134, 113, 97], [142, 119, 102], [114, 96, 83]];
const FIBRE: [u8; 3] = [168, 138, 104];
const LEAF: [u8; 3] = [116, 90, 70];
const TWIG: [u8; 3] = [92, 70, 54];
/// The Turf mix's soil keeps the paint it was folded with (the body's loose
/// earth and its grains as the studio's first heap had them).
const TURF_BODY: [[u8; 3]; 2] = [[104, 83, 68], [158, 117, 93]];

/// The paint of each part (index = [`Tone`]): the catalogue's loam, fully
/// rough and without stones, as the ground recipe's crumb (its cracks extra
/// at the finest crack scale, 50 per metre, with clump over 0.8: fine
/// porous earth, lumps of 7 and 3 mm under crumbs and 2 mm grains, dark
/// pores and hollows, the pale grains in colour B, a warm dry earth). Clump
/// at 1 is the loose earth of the body and the damp patches; the clods take
/// it at 0.85, a compact face with the grain and few pores, so a clod reads
/// apart from the earth it lies in. The fibres, leaves and twigs take the
/// plain soil paint in their own colours.
fn surfaces(seed: u32) -> [Surface; TONES] {
    let plain = |c: [u8; 3], clump: f32| col(loam(seed), 0, c).extras(0).number(6, clump);
    [
        crumb(seed, BODY, SPECK[0], 1.0),
        crumb(seed, CLOD, SPECK[1], 0.85),
        crumb(seed, DAMP, SPECK[2], 1.0),
        plain(FIBRE, 0.3),
        plain(LEAF, 0.45),
        plain(TWIG, 0.2),
    ]
}

/// The catalogue's loam, fully rough and without stones.
fn loam(seed: u32) -> Surface {
    presets::GROUND_SOIL_LOAM.seed(seed).number(0, 1.0).number(1, 0.0).number(2, 0.0)
}

/// The ground recipe's crumb in colours `a` (the earth) and `b` (its pale
/// grains), at `clump`.
fn crumb(seed: u32, a: [u8; 3], b: [u8; 3], clump: f32) -> Surface {
    col(col(loam(seed), 0, a), 1, b).extras(0x04).number(6, clump).number(7, 1.0)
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

/// Add a triangle with these corner normals, wound to agree with them.
fn tri(m: &mut Mesh, p: [[f32; 3]; 3], n: [[f32; 3]; 3]) {
    let f = cross(sub(p[1], p[0]), sub(p[2], p[0]));
    if dot(f, f) < 1e-24 {
        return;
    }
    let order = if dot(f, add(add(n[0], n[1]), n[2])) < 0.0 { [0, 2, 1] } else { [0, 1, 2] };
    for i in order {
        m.indices.push(m.vertices.len() as u32);
        m.vertices.push([p[i][0], p[i][1], p[i][2], n[i][0], n[i][1], n[i][2]]);
    }
}

/// A unit lump: an icosahedron split `splits` times, its corners on the unit
/// sphere, every face wound outwards.
fn ball(splits: u32) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    let p = (1.0 + 5f32.sqrt()) * 0.5;
    let mut v: Vec<[f32; 3]> = [
        [-1.0, p, 0.0],
        [1.0, p, 0.0],
        [-1.0, -p, 0.0],
        [1.0, -p, 0.0],
        [0.0, -1.0, p],
        [0.0, 1.0, p],
        [0.0, -1.0, -p],
        [0.0, 1.0, -p],
        [p, 0.0, -1.0],
        [p, 0.0, 1.0],
        [-p, 0.0, -1.0],
        [-p, 0.0, 1.0],
    ]
    .iter()
    .map(|&q| norm(q))
    .collect();
    let mut f: Vec<[u32; 3]> = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    for _ in 0..splits {
        let mut mid: HashMap<(u32, u32), u32> = HashMap::new();
        let mut next = Vec::with_capacity(f.len() * 4);
        for t in &f {
            let mut m = [0u32; 3];
            for (e, slot) in m.iter_mut().enumerate() {
                let (a, b) = (t[e], t[(e + 1) % 3]);
                *slot = *mid.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    let (pa, pb) = (v[a as usize], v[b as usize]);
                    v.push(norm(add(pa, pb)));
                    (v.len() - 1) as u32
                });
            }
            next.extend([[t[0], m[0], m[2]], [t[1], m[1], m[0]], [t[2], m[2], m[1]], [m[0], m[1], m[2]]]);
        }
        f = next;
    }
    for t in &mut f {
        let (a, b, c) = (v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]);
        if dot(cross(sub(b, a), sub(c, a)), add(add(a, b), c)) < 0.0 {
            t.swap(1, 2);
        }
    }
    (v, f)
}

/// How far the base reaches from the peak along the unit direction
/// (`eu`, `ev`), in metres at the default size.
fn reach(eu: f32, ev: f32) -> f32 {
    let ae = PEAK[0] * eu + PEAK[1] * ev;
    (-ae + (ae * ae + RADIUS * RADIUS - PEAK[0] * PEAK[0] - PEAK[1] * PEAK[1]).max(0.0).sqrt()).max(1e-4)
}

/// The heap's smooth profile over how far out a point is (0 the peak, 1 the
/// base's rim), as a share of its height: a rounded top whose sides steepen
/// downwards (a tipped mound, fuller than a cone), a short thin apron at the
/// foot, under the floor past the rim.
fn profile(t: f32) -> f32 {
    let q = t / 0.92;
    let cone = 1.08 - (0.49 * q * q + 0.0064).sqrt() - 0.3754 * q * q;
    let apron = 0.09 * (1.0 - t);
    0.5 * (cone + apron + ((cone - apron) * (cone - apron) + 0.0009).sqrt())
}

/// One kind of loose lump and where it lies.
struct Scatter {
    /// How many at the default density.
    count: f32,
    /// How finely its ball is split (0: 20 faces, 1: 80, 2: 320).
    splits: usize,
    /// Its half size (m), smallest and largest.
    size: [f32; 2],
    /// How far out it lies (0 the peak, 1 the rim), nearest and furthest.
    out: [f32; 2],
    /// Over 1: more of them near, under 1: more of them far.
    bias: f32,
}

/// The loose lumps: big clods on the lower slopes and at the foot, a few on
/// the peak, medium clods, crumbs over the slopes and the floor, and grains
/// on the floor round the foot.
const SCATTER: [Scatter; 5] = [
    Scatter { count: 30.0, splits: 2, size: [0.016, 0.032], out: [0.3, 1.04], bias: 0.7 },
    Scatter { count: 8.0, splits: 1, size: [0.008, 0.016], out: [0.0, 0.2], bias: 1.0 },
    Scatter { count: 90.0, splits: 1, size: [0.007, 0.016], out: [0.12, 1.14], bias: 0.7 },
    Scatter { count: 420.0, splits: 0, size: [0.004, 0.009], out: [0.1, 1.16], bias: 0.7 },
    Scatter { count: 400.0, splits: 0, size: [0.002, 0.0055], out: [0.96, 1.32], bias: 2.0 },
];

/// How far the grain lifts or sinks each corner of the body (m): very
/// little (round 3: at 2 mm every face of the mesh showed as a folded
/// flake; the grain is the paint's).
const GRAIN: f32 = 0.0006;
/// How far the grain moves a corner sideways, as a share of the grid's
/// step, so the mesh's corners don't line up in rows.
const SHUFFLE: f32 = 0.36;
/// How much of a face's own normal the body's corners take (0: smooth;
/// more: every face a facet). Little: the body's grain is the paint's.
const FACET: f32 = 0.06;
/// A loose lump is smooth across an edge whose two faces lie within this
/// (the cosine of 38 degrees) and keeps the edge beyond it: its fracture
/// faces are cut into its shape and stay flat.
const CREASE: f32 = 0.788;

/// A seeded number in [-0.5, 0.5) for corner `q`, channel `c`.
fn jitter(seed: u32, q: usize, c: u32) -> f32 {
    let r = hash(seed ^ (q as u32).wrapping_mul(0x9e37_79b9) ^ c.wrapping_mul(0x85eb_ca6b));
    (r >> 8) as f32 / (1u32 << 24) as f32 - 0.5
}

/// Add a triangle whose corners lean from their smooth normals `n` to the
/// face's own by `lean`.
fn facet(m: &mut Mesh, p: [[f32; 3]; 3], n: [[f32; 3]; 3], lean: f32) {
    let f = norm(cross(sub(p[1], p[0]), sub(p[2], p[0])));
    let f = if dot(f, add(add(n[0], n[1]), n[2])) < 0.0 { [-f[0], -f[1], -f[2]] } else { f };
    tri(m, p, n.map(|s| norm(add(norm(s), [f[0] * lean, f[1] * lean, f[2] * lean]))));
}

/// The heap: its size and seed.
#[derive(Debug, Clone, Copy)]
struct Heap {
    /// Its size over the default.
    k: f32,
    /// Its height over the default's at that size.
    hk: f32,
    seed: u32,
}

impl Heap {
    fn new(radius: f32, height: f32, seed: u32) -> Self {
        let k = (radius / RADIUS).max(1e-3);
        Self { k, hk: height / (HEIGHT * k), seed }
    }

    /// How far out (`u`, `v`) is (m at the default size): 0 at the peak, 1
    /// on the base's rim, more beyond; the rim wanders a little. The oval
    /// foot is drawn round first ([`STRETCH`]).
    fn out(&self, u: f32, v: f32) -> f32 {
        let s = self.seed;
        let wu = u + 0.05 * perlin2(u * 2.4 + 3.1, v * 2.4, s ^ 0x11);
        let wv = v + 0.05 * perlin2(u * 2.4, v * 2.4 + 7.7, s ^ 0x12);
        let (du, dv) = (wu / SQ - PEAK[0], wv * SQ - PEAK[1]);
        let d = (du * du + dv * dv).sqrt();
        if d < 1e-6 {
            return 0.0;
        }
        d / reach(du / d, dv / d)
    }

    /// Clods half sunk in the surface, three sizes: more on the lower
    /// slopes and at the foot, thinning out past the rim. Each is a block: a
    /// broad top that leans its own way, straight where it meets a
    /// neighbour, as tall as its width allows (no flank steeper than the
    /// mesh holds without long thin faces). Returns its height (m) and how
    /// far the point is on a clod of the two larger sizes (0..1), which
    /// takes the compact paint.
    fn clods(&self, u: f32, v: f32, t: f32) -> (f32, f32) {
        let place = (0.12 + 0.88 * smoothstep(0.2, 0.75, t)) * (1.0 - smoothstep(1.02, 1.38, t));
        let (mut h, mut on) = (0.0, 0.0f32);
        for (n, (freq, share)) in [(8.0f32, 0.3f32), (17.0, 0.34), (36.0, 0.4)].into_iter().enumerate() {
            let (f1, f2, id) = cells2_id(u * freq, v * freq, self.seed ^ (0x31 + n as u32));
            if id > share * place {
                continue;
            }
            let (r, r2) = ((id * 91.7).fract(), (id * 517.3).fract());
            let rad = 0.26 + 0.2 * r;
            let d = f1 / rad;
            if d < 1.0 {
                // A straight flank up to a top with an edge, not a dome.
                let flank = ((1.0 - d) / if n == 2 { 0.7 } else { 0.5 }).min((f2 - f1) / 0.28).clamp(0.0, 1.0);
                let lean = 1.0 + 0.25 * perlin2(u * freq * 1.7 + 3.0 * n as f32, v * freq * 1.7, self.seed ^ 0x37);
                h += 0.6 * rad / freq * (0.7 + 0.3 * r2) * flank * lean;
                if n < 2 {
                    on = on.max(smoothstep(0.15, 0.45, flank));
                }
            }
        }
        (h, on)
    }

    /// The breaks between the soil's aggregates (m, how far the surface
    /// sinks): the body parts along stretches of the bent borders of cells
    /// of two sizes (about 7 and 3 cm), a soft-sided gap here, a closed
    /// contact there, never a line round a whole cell; every small
    /// aggregate stands a little proud of its border.
    fn breaks(&self, u: f32, v: f32) -> f32 {
        let s = self.seed;
        let (wu, wv) = (u + 0.011 * perlin2(u * 31.0, v * 31.0, s ^ 0x51), v + 0.011 * perlin2(u * 31.0 + 9.0, v * 31.0, s ^ 0x52));
        let mut h = 0.0;
        for (n, (freq, deep, wide)) in [(15.0f32, 0.011f32, 0.24f32), (36.0, 0.006, 0.3)].into_iter().enumerate() {
            let (f1, f2, id) = cells2_id(wu * freq, wv * freq, s ^ (0x53 + n as u32));
            let open = smoothstep(-0.05, 0.25, perlin2(u * freq * 0.8 + 4.0, v * freq * 0.8, s ^ (0x55 + n as u32)));
            h += deep * (1.0 - smoothstep(0.0, wide, f2 - f1)) * open * (0.35 + 0.65 * (id * 7.3).fract());
            if n == 1 {
                h -= 0.004 * (id * 13.7).fract() * smoothstep(0.0, 0.3, f2 - f1);
            }
        }
        h
    }

    /// The crumb: a low rounded lump in six of ten cells of a 2 cm lattice,
    /// none far past the rim (the finer crumb is the paint's).
    fn crumbs(&self, u: f32, v: f32, t: f32) -> f32 {
        let (f1, f2, id) = cells2_id(u * 48.0, v * 48.0, self.seed ^ 0x41);
        if id > 0.6 * (1.0 - smoothstep(1.0, 1.22, t)) {
            return 0.0;
        }
        let (r, r2) = ((id * 91.7).fract(), (id * 517.3).fract());
        let d = f1 / (0.3 + 0.18 * r);
        if d >= 1.0 {
            return 0.0;
        }
        0.008 * (0.5 + 0.5 * r2) * (1.0 - smoothstep(0.25, 1.0, d)) * smoothstep(0.0, 0.2, f2 - f1)
    }

    /// The surface at (x, z): its height in metres over the floor (under 0:
    /// no soil stands there) and how far the point is on a clod (0..1).
    fn relief(&self, x: f32, z: f32) -> (f32, f32) {
        let (u, v) = (x / self.k, z / self.k);
        let t = self.out(u, v);
        let s = self.seed;
        // The smooth heap, and a low shoulder on its long side.
        let [sx, sz, lift, wide] = SHOULDER;
        let shoulder = lift * (-((u - sx) * (u - sx) + (v - sz) * (v - sz)) / (wide * wide)).exp() * smoothstep(1.0, 0.6, t);
        let body = HEIGHT * self.hk * (profile(t) + shoulder);
        // Slumps and lumps, fading out as the layer thins.
        let thick = smoothstep(0.0, 0.03, body);
        let big = 0.05 * fbm(u * 4.5 + 1.7, v * 4.5 - 2.3, s ^ 0x21, 3, 2.0, 0.5);
        // The lumps are read in space, at the point on the smooth heap, so
        // one is as long down a steep side as it is wide (read over the
        // floor plan it stretched into a ridge down the slope).
        let at = |f: f32, o: f32| [u * f + o, body * f, v * f];
        let mid = 0.02 * perlin3(at(21.0, 0.0), s ^ 0x22) + 0.008 * perlin3(at(43.0, 5.0), s ^ 0x23);
        // Clumps: the earth lies in lumps of about three and one and a half
        // centimetres, creased where two of them meet (a crease here, a
        // closed contact there: the creases are the zero lines of a noise).
        let clumps = 0.016 * perlin3(at(30.0, 2.0), s ^ 0x24).abs() + 0.008 * perlin3(at(70.0, 6.0), s ^ 0x25).abs();
        let (clods, on) = self.clods(u, v, t);
        ((body + (big + mid + clumps - self.breaks(u, v)) * thick + clods + self.crumbs(u, v, t)) * self.k, on)
    }

    /// The surface's height at (x, z) in metres over the floor.
    fn at(&self, x: f32, z: f32) -> f32 {
        self.relief(x, z).0
    }

    /// The point `t` out from the peak (0 the peak, 1 the rim) at heading
    /// `a`: (x, z) in metres.
    fn spot(&self, a: f32, t: f32) -> (f32, f32) {
        let (eu, ev) = (a.cos(), a.sin());
        let d = t * reach(eu, ev);
        ((PEAK[0] + eu * d) * SQ * self.k, (PEAK[1] + ev * d) / SQ * self.k)
    }

    /// The body: a grid over the heap and its foot, drawn wherever soil
    /// stands above the floor. Three paints: the loose earth, the compact
    /// one on the clods sunk in it, and the damp (darker) one in a few
    /// patches low on the heap, where the soil lies thin on the floor.
    fn surface(&self, density: f32, bins: &mut [Mesh; TONES]) {
        let cell = 0.005 * self.k / density.clamp(0.25, 2.0).sqrt();
        let half = RADIUS * SQ * self.k * 1.42;
        let n = ((2.0 * half / cell).round() as usize).clamp(16, 420);
        let step = 2.0 * half / n as f32;
        let w = n + 1;
        // Every corner: the surface there, then the grain (lifted or sunk and
        // moved a little sideways, each on its own), and whether it is on a
        // clod.
        let s = self.seed ^ 0x6a17;
        let (ps, on): (Vec<[f32; 3]>, Vec<bool>) = (0..w * w)
            .map(|q| {
                let x = -half + ((q % w) as f32 + SHUFFLE * jitter(s, q, 1)) * step;
                let z = -half + ((q / w) as f32 + SHUFFLE * jitter(s, q, 2)) * step;
                let (y, on) = self.relief(x, z);
                ([x, y + 2.0 * GRAIN * self.k * jitter(s, q, 3), z], on > 0.5)
            })
            .unzip();
        // A corner's smooth normal, from its neighbours' heights.
        let smooth = |i: usize, j: usize| {
            let (i0, i1) = (i.saturating_sub(1), (i + 1).min(n));
            let (j0, j1) = (j.saturating_sub(1), (j + 1).min(n));
            let (sx, sz) = ((i1 - i0) as f32 * step, (j1 - j0) as f32 * step);
            norm([-(ps[j * w + i1][1] - ps[j * w + i0][1]) / sx, 1.0, -(ps[j1 * w + i][1] - ps[j0 * w + i][1]) / sz])
        };
        for j in 0..n {
            for i in 0..n {
                let (a, b, c, d) = (ps[j * w + i], ps[j * w + i + 1], ps[(j + 1) * w + i], ps[(j + 1) * w + i + 1]);
                if a[1].max(b[1]).max(c[1]).max(d[1]) <= 0.0 {
                    continue;
                }
                let (na, nb, nc, nd) = (smooth(i, j), smooth(i + 1, j), smooth(i, j + 1), smooth(i + 1, j + 1));
                // Damp: patches of the lowest soil, a third of the foot.
                let line = 0.07 * smoothstep(0.08, 0.3, perlin2(a[0] / self.k * 9.0, a[2] / self.k * 9.0, self.seed ^ 0x71)) * self.k;
                let tone = if on[j * w + i] {
                    Tone::Clod
                } else if a[1] < line {
                    Tone::Damp
                } else {
                    Tone::Body
                };
                let m = &mut bins[tone as usize];
                // Split along the diagonal that bends less.
                if (a[1] - d[1]).abs() <= (b[1] - c[1]).abs() {
                    facet(m, [a, c, d], [na, nc, nd], FACET);
                    facet(m, [a, d, b], [na, nd, nb], FACET);
                } else {
                    facet(m, [a, c, b], [na, nc, nb], FACET);
                    facet(m, [b, c, d], [nb, nc, nd], FACET);
                }
            }
        }
    }

    /// The loose lumps ([`SCATTER`]), each a ball squashed, turned and
    /// roughened, some broken to flat faces; on the heap they sit partly
    /// sunk, on the floor they rest flat.
    fn lumps(&self, density: f32, bins: &mut [Mesh; TONES]) {
        let k = self.k;
        let mut rng = Rng(hash(self.seed ^ 0x5011));
        let balls = [ball(0), ball(1), ball(2)];
        for (kind, sc) in SCATTER.iter().enumerate() {
            let count = (sc.count * density.clamp(0.25, 2.0)).round() as usize;
            let (unit, faces) = &balls[sc.splits.min(2)];
            for _ in 0..count {
                let a = rng.range(0.0, TAU);
                let t = sc.out[0] + (sc.out[1] - sc.out[0]) * rng.unit().powf(sc.bias);
                let (x, z) = self.spot(a, t);
                // Many small ones, a few large; none of them round.
                let share = rng.unit();
                let size = k * (sc.size[0] + (sc.size[1] - sc.size[0]) * share * share);
                let half = [size * rng.range(0.7, 1.4), size * rng.range(0.5, 0.95), size * rng.range(0.7, 1.4)];
                let ground = self.at(x, z);
                let on_floor = ground <= 0.0015 * k;
                // A clod stands proud of the earth it lies in (most of it
                // shows); the crumbs lie deeper.
                let sunk = if kind < 3 { rng.range(0.15, 0.6) } else { rng.range(-0.2, 0.4) };
                let cy = if on_floor { half[1] * 0.8 } else { ground + half[1] * sunk };
                let (ys, yc) = rng.range(0.0, TAU).sin_cos();
                let (ts, tc) = rng.range(-0.5, 0.5).sin_cos();
                // Broken: flat faces cut into the ball, on a third of the
                // clods (the rest are rounded crumbly lumps, as a dug loam's
                // aggregates are) and a third of the crumbs.
                let clod = kind < 3;
                let broken = if rng.unit() < 0.34 { rng.range(0.5, 0.9) } else { 0.0 };
                let cuts: [([f32; 3], f32); 5] = std::array::from_fn(|_| {
                    let n = norm([rng.range(-1.0, 1.0), rng.range(-0.6, 1.0), rng.range(-1.0, 1.0)]);
                    (n, rng.range(0.5, 0.82) * if clod { 0.82 } else { 1.0 })
                });
                let ls = hash(self.seed ^ (rng.unit() * 16_000_000.0) as u32);
                let o = (ls % 97) as f32 * 0.37;
                let pick = rng.unit();
                // The clods take the compact paint; the crumbs and grains
                // are loose earth, some of it damp.
                let tone = if clod {
                    Tone::Clod
                } else if pick < 0.6 {
                    Tone::Body
                } else if pick < 0.8 && kind == 3 {
                    Tone::Clod
                } else {
                    Tone::Damp
                };
                // A clod is knobbly: smaller crumbs stuck together.
                let (lumpy, knobs) = if clod { (0.22, 0.2) } else { (0.3, 0.15) };
                let pts: Vec<[f32; 3]> = unit
                    .iter()
                    .map(|d| {
                        let mut r = 1.0
                            + lumpy * perlin3([d[0] * 1.7 + o, d[1] * 1.7, d[2] * 1.7], ls)
                            + knobs * perlin3([d[0] * 4.1, d[1] * 4.1 + o, d[2] * 4.1], ls ^ 1)
                            + 0.06 * perlin3([d[0] * 9.3, d[1] * 9.3, d[2] * 9.3 + o], ls ^ 2);
                        if broken > 0.0 {
                            for (n, off) in &cuts {
                                let c = dot(*d, *n);
                                if c > 0.05 {
                                    r = r.min(r + (off / c - r) * broken);
                                }
                            }
                        }
                        let l = [d[0] * r * half[0], d[1] * r * half[1], d[2] * r * half[2]];
                        let l = [l[0], l[1] * tc - l[2] * ts, l[1] * ts + l[2] * tc];
                        let l = [l[0] * yc + l[2] * ys, l[1], l[2] * yc - l[0] * ys];
                        let y = cy + l[1];
                        [x + l[0], if on_floor { y.max(0.0004 * k) } else { y }, z + l[2]]
                    })
                    .collect();
                // Each face's own normal (by area), and the faces round
                // every corner.
                let fnm: Vec<[f32; 3]> = faces.iter().map(|f| cross(sub(pts[f[1] as usize], pts[f[0] as usize]), sub(pts[f[2] as usize], pts[f[0] as usize]))).collect();
                let mut round: Vec<Vec<u32>> = vec![Vec::new(); pts.len()];
                for (q, f) in faces.iter().enumerate() {
                    for &i in f {
                        round[i as usize].push(q as u32);
                    }
                }
                // A corner's normal on a face: the faces round the corner
                // that lie within 38 degrees of this one, so a fracture
                // keeps its edge and the rest of the lump is smooth. A crumb
                // is smooth all round (its few faces would show as a gem's).
                let crease = if clod { CREASE } else { -2.0 };
                let m = &mut bins[tone as usize];
                for (q, f) in faces.iter().enumerate() {
                    let own = norm(fnm[q]);
                    let at = |i: u32| {
                        let mut n = [0.0f32; 3];
                        for &g in &round[i as usize] {
                            if dot(norm(fnm[g as usize]), own) > crease {
                                n = add(n, fnm[g as usize]);
                            }
                        }
                        norm(n)
                    };
                    tri(m, [pts[f[0] as usize], pts[f[1] as usize], pts[f[2] as usize]], [at(f[0]), at(f[1]), at(f[2])]);
                }
            }
        }
    }

    /// Fine roots and bits of straw, a few of them: thin strips lying on the
    /// surface, the roots long, hair thin and bent with both ends in the
    /// soil, the straws short and straight.
    fn flecks(&self, density: f32, m: &mut Mesh) {
        let k = self.k;
        let mut rng = Rng(hash(self.seed ^ 0xf1ec));
        let count = (70.0 * density.clamp(0.25, 2.0)).round() as usize;
        for _ in 0..count {
            let (mut x, mut z) = self.spot(rng.range(0.0, TAU), rng.unit().sqrt() * 1.03);
            let root = rng.unit() < 0.65;
            let (len, wid, segs) =
                if root { (k * rng.range(0.012, 0.03), k * rng.range(0.0005, 0.0008), 4usize) } else { (k * rng.range(0.004, 0.01), k * rng.range(0.0008, 0.0013), 1) };
            let mut heading = rng.range(0.0, TAU);
            let bend = if root { rng.range(-0.5, 0.5) } else { 0.0 };
            let mut last: Option<[[f32; 3]; 2]> = None;
            for i in 0..=segs {
                let (dz, dx) = heading.sin_cos();
                // A root's ends dip into the soil; its middle lies on it.
                let lift = k * if root && (i == 0 || i == segs) { -0.0006 } else { 0.0013 };
                let side = |w: f32| {
                    let (sx, sz) = (x - dz * w * wid * 0.5, z + dx * w * wid * 0.5);
                    [sx, self.at(sx, sz) + lift, sz]
                };
                let here = [side(-1.0), side(1.0)];
                if let Some(back) = last {
                    let n = norm(cross(sub(here[0], back[0]), sub(back[1], back[0])));
                    let n = if n[1] < 0.0 { [-n[0], -n[1], -n[2]] } else { n };
                    tri(m, [back[0], here[0], back[1]], [n; 3]);
                    tri(m, [here[0], here[1], back[1]], [n; 3]);
                }
                last = Some(here);
                x += dx * len / segs as f32;
                z += dz * len / segs as f32;
                heading += bend + rng.range(-0.22, 0.22);
            }
        }
    }

    /// The plane the soil leans in under a thing lying at (`x`, `z`) along
    /// heading (`dx`, `dz`), `reach` long: its height there and its rise per
    /// metre along and across, and how far the soil's bumps stand over it.
    fn lean(&self, x: f32, z: f32, dx: f32, dz: f32, reach: f32) -> (f32, f32, f32, f32) {
        let r = reach * 0.5;
        let h = |a: f32, c: f32| self.at(x + dx * a - dz * c, z + dz * a + dx * c);
        let (y, fa, ba, lc, rc) = (h(0.0, 0.0), h(r, 0.0), h(-r, 0.0), h(0.0, r * 0.5), h(0.0, -r * 0.5));
        let (ga, gc) = ((fa - ba) / (2.0 * r), (lc - rc) / r);
        let mut over = 0.0f32;
        for q in 0..15 {
            let (a, c) = ((q % 5) as f32 * 0.5 * r - r, (q / 5) as f32 * 0.5 * r - 0.5 * r);
            over = over.max(h(a, c) - (y + ga * a + gc * c));
        }
        (y, ga, gc, over)
    }

    /// Dry leaves and bits of bark lying on the heap, a few dozen: each a
    /// stiff curled blade (cupped, bent along its midrib, a crinkled edge,
    /// some with the tip broken off) lying in the slope's plane, partly
    /// under the crumbs, seen from both sides.
    fn leaves(&self, density: f32, bins: &mut [Mesh; TONES]) {
        const ALONG: usize = 6;
        const ACROSS: usize = 4;
        let k = self.k;
        let mut rng = Rng(hash(self.seed ^ 0x1eaf));
        let count = (LEAVES * density.clamp(0.25, 2.0)).round() as usize;
        for _ in 0..count {
            let (cx, cz) = self.spot(rng.range(0.0, TAU), rng.range(0.03, 0.95).sqrt());
            // A whole leaf, or a narrow bit of bark.
            let bark = rng.unit() < 0.3;
            let len = k * if bark { rng.range(0.012, 0.028) } else { rng.range(0.024, 0.05) };
            let wid = len * if bark { rng.range(0.25, 0.4) } else { rng.range(0.42, 0.62) };
            let (dz, dx) = rng.range(0.0, TAU).sin_cos();
            let cup = rng.range(0.12, 0.4) * if bark { 0.4 } else { 1.0 };
            let bend = rng.range(-0.18, 0.18);
            let tip = if !bark && rng.unit() < 0.35 { rng.range(0.6, 0.85) } else { 1.0 };
            // How deep it lies: a little of it under the soil's bumps (a
            // bump through the blade read as a hole).
            let bury = rng.range(0.0, 0.3);
            let (y0, ga, gc, over) = self.lean(cx, cz, dx, dz, len);
            let lift = 0.002 * k + over * (1.0 - bury);
            let ls = hash(self.seed ^ (rng.unit() * 16_000_000.0) as u32);
            let w = ACROSS + 1;
            let pts: Vec<[f32; 3]> = (0..(ALONG + 1) * w)
                .map(|q| {
                    let (i, j) = (q / w, q % w);
                    let s = i as f32 / ALONG as f32 * tip;
                    let c = j as f32 / ACROSS as f32 * 2.0 - 1.0;
                    // A pointed oval, narrow at the stalk; bark is a strip.
                    let half = if bark { 0.5 * wid * (0.75 + 0.25 * (PI * s).sin()) } else { 0.5 * wid * (PI * s).sin().max(0.0).powf(0.75) * (1.0 - 0.3 * s) + 0.0004 * k };
                    let ragged = 1.0 + 0.18 * perlin2(s * 7.0, c * 0.5, ls);
                    let (a, c) = ((s - 0.5 * tip) * len, c * half * ragged);
                    let crinkle = 0.0012 * k * perlin2(s * 9.0 + 2.0, c / wid * 6.0, ls ^ 7);
                    let y = y0 + ga * a + gc * c + lift + cup * (c * c) / (0.5 * wid) + bend * len * (2.0 * s / tip - 1.0).powi(2) + crinkle;
                    [cx + dx * a - dz * c, y, cz + dz * a + dx * c]
                })
                .collect();
            // Corner normals from the grid, then both faces; bark takes
            // the twigs' darker paint.
            let m = &mut bins[if bark { Tone::Twig } else { Tone::Leaf } as usize];
            let at = |i: usize, j: usize| pts[i.min(ALONG) * w + j.min(ACROSS)];
            let normal = |i: usize, j: usize| {
                let ta = sub(at(i + 1, j), at(i.saturating_sub(1), j));
                let tc = sub(at(i, j + 1), at(i, j.saturating_sub(1)));
                let n = norm(cross(tc, ta));
                if n[1] < 0.0 { [-n[0], -n[1], -n[2]] } else { n }
            };
            for i in 0..ALONG {
                for j in 0..ACROSS {
                    let q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
                    let p = q.map(|(a, b)| at(a, b));
                    let n = q.map(|(a, b)| normal(a, b));
                    for (t, u) in [([0, 1, 2], 1.0f32), ([0, 2, 3], 1.0), ([0, 1, 2], -1.0), ([0, 2, 3], -1.0)] {
                        tri(m, t.map(|v| p[v]), t.map(|v| [n[v][0] * u, n[v][1] * u, n[v][2] * u]));
                    }
                }
            }
        }
    }

    /// A few small dead twigs: thin bent sticks of five sides lying along
    /// the slope, one end in the soil, the other a little proud of it.
    fn twigs(&self, density: f32, m: &mut Mesh) {
        const SEGS: usize = 4;
        const SIDES: usize = 5;
        let k = self.k;
        let mut rng = Rng(hash(self.seed ^ 0x7a19));
        let count = (TWIGS * density.clamp(0.25, 2.0)).round() as usize;
        for _ in 0..count {
            let (mut x, mut z) = self.spot(rng.range(0.0, TAU), rng.range(0.15, 1.0));
            let len = k * rng.range(0.04, 0.11);
            let rad = k * rng.range(0.0011, 0.0024);
            let mut heading = rng.range(0.0, TAU);
            let rise = rng.range(-0.3, 1.0);
            let mut spine = Vec::with_capacity(SEGS + 1);
            for i in 0..=SEGS {
                let s = i as f32 / SEGS as f32;
                // One end sunk, the other lifted clear by `rise` radii.
                let y = self.at(x, z) + rad * (0.4 + rise * 2.5 * s) - rad * 1.6 * (1.0 - s) * (1.0 - s);
                spine.push([x, y, z]);
                let (sz, sx) = heading.sin_cos();
                x += sx * len / SEGS as f32;
                z += sz * len / SEGS as f32;
                heading += rng.range(-0.3, 0.3);
            }
            let ring = |i: usize| -> Vec<([f32; 3], [f32; 3])> {
                let t = norm(sub(spine[(i + 1).min(SEGS)], spine[i.saturating_sub(1)]));
                let side = norm(cross(t, [0.0, 1.0, 0.0]));
                let up = cross(side, t);
                let r = rad * (1.0 - 0.35 * i as f32 / SEGS as f32);
                (0..SIDES)
                    .map(|q| {
                        let (s, c) = (q as f32 / SIDES as f32 * TAU).sin_cos();
                        let n = add([side[0] * c, side[1] * c, side[2] * c], [up[0] * s, up[1] * s, up[2] * s]);
                        (add(spine[i], [n[0] * r, n[1] * r, n[2] * r]), n)
                    })
                    .collect()
            };
            let rings: Vec<_> = (0..=SEGS).map(ring).collect();
            for i in 0..SEGS {
                for q in 0..SIDES {
                    let (a, b) = (rings[i][q], rings[i][(q + 1) % SIDES]);
                    let (c, d) = (rings[i + 1][q], rings[i + 1][(q + 1) % SIDES]);
                    tri(m, [a.0, c.0, d.0], [a.1, c.1, d.1]);
                    tri(m, [a.0, d.0, b.0], [a.1, d.1, b.1]);
                }
            }
            // The broken end that stands proud: a flat cap.
            let end = &rings[SEGS];
            let t = norm(sub(spine[SEGS], spine[SEGS - 1]));
            for q in 1..SIDES - 1 {
                tri(m, [end[0].0, end[q].0, end[q + 1].0], [t; 3]);
            }
        }
    }
}

/// How many dry leaves and bits of bark lie on the heap at the default
/// density, and how many twigs.
const LEAVES: f32 = 26.0;
const TWIGS: f32 = 10.0;

/// The seed the folded loam was scored at (column 69's heap).
pub const SEED: u32 = 69;

/// The folded loam's paint for a ground it covers (the heap body's loose
/// earth, [`Tone::Body`]): what a surface link to `material:ground.soil.loam`
/// (the Turf mix's soil) dresses a parent's bare parts in.
pub fn ground() -> Surface {
    crumb(SEED, TURF_BODY[0], TURF_BODY[1], 1.0)
}

/// The heap of dark loam: `radius` at its base (m), `height` high, standing
/// on y = 0 with its base's centre at the origin. `density` thins the mesh
/// (1 = the default: about 4.6 mm between the body's corners, the whole heap
/// under 100,000 triangles; more goes over that).
pub fn heap(radius: f32, height: f32, seed: u32, density: f32) -> Vec<Part> {
    painted(radius, height, seed, density, surfaces(seed))
}

/// The heap's geometry in `paints` (one per [`Tone`]).
fn painted(radius: f32, height: f32, seed: u32, density: f32, paints: [Surface; TONES]) -> Vec<Part> {
    let h = Heap::new(radius, height, seed);
    let mut bins: [Mesh; TONES] = Default::default();
    h.surface(density, &mut bins);
    h.lumps(density, &mut bins);
    h.flecks(density, &mut bins[Tone::Fleck as usize]);
    h.leaves(density, &mut bins);
    h.twigs(density, &mut bins[Tone::Twig as usize]);
    bins.into_iter().zip(paints).filter(|(m, _)| !m.indices.is_empty()).map(|(m, s)| Part::surfaced(m, s)).collect()
}

/// Dark loam in the Gothic Hand-Drawn style (Evani.commons column 183,
/// `WK16`, 2026-12-03): the same heap as [`heap`] (the same geometry and
/// triangles: its clods, lumps, crumbs, grains, fibres and twigs), painted
/// as its locked reference draws it: a near-black, cold blue-grey loam
/// (measured on the reference: the shaded body about 38, 41, 48 and the lit
/// clod tops 55 to 76, 58 to 80, 66 to 92 as drawn), pale blue-grey grains
/// for the style's pale highlights, and the fibres and twigs as pale bone
/// roots. The scene adds the style's ink outline on every edge.
pub mod gothic {
    use super::*;

    /// Gothic Hand-Drawn's style id.
    pub const STYLE: &str = "WK16";

    /// The Gothic loam's colours (sRGB bytes): the body, the clods (a little
    /// lighter, so their faces catch the key), the damp crumbs, the pale
    /// roots (fibres and twigs) and the grains (colour B of the crumb, kept
    /// close to the earth so the surface reads as fine pen texture, not
    /// salt): a near-neutral charcoal, which the crumb paint and the cold
    /// set draw about half as bright and a little blue.
    pub const BODY: [u8; 3] = [91, 90, 93];
    pub const CLOD: [u8; 3] = [112, 111, 114];
    pub const DAMP: [u8; 3] = [70, 69, 72];
    pub const ROOT: [u8; 3] = [150, 150, 154];
    pub const GRAIN: [[u8; 3]; 3] = [[104, 103, 108], [124, 123, 128], [82, 81, 85]];

    /// The paint of each part (index = [`Tone`]): the same crumb recipe as
    /// the photoreal heap in the Gothic colours; the dry leaves read as dark
    /// flakes of the soil itself (the reference has no leaves) and the
    /// fibres and twigs as pale roots.
    pub fn surfaces(seed: u32) -> [Surface; TONES] {
        let plain = |c: [u8; 3], clump: f32| col(loam(seed), 0, c).extras(0).number(6, clump);
        [
            crumb(seed, BODY, GRAIN[0], 1.0),
            crumb(seed, CLOD, GRAIN[1], 0.85),
            crumb(seed, DAMP, GRAIN[2], 1.0),
            plain(ROOT, 0.3),
            crumb(seed, DAMP, GRAIN[2], 0.85),
            plain(ROOT, 0.2),
        ]
    }

    /// The Gothic loam's paint for a ground it covers (the heap body's,
    /// [`Tone::Body`] in [`surfaces`]): what a surface link to
    /// `material:ground.soil.loam` dresses a Gothic parent's bare parts in
    /// (the Gothic rolling hills, Evani.commons column 202), as
    /// [`super::ground`] is the photoreal loam's.
    pub fn ground() -> Surface {
        crumb(SEED, BODY, GRAIN[0], 1.0)
    }

    /// The Gothic heap: [`heap`]'s geometry in [`surfaces`].
    pub fn heap(radius: f32, height: f32, seed: u32, density: f32) -> Vec<Part> {
        painted(radius, height, seed, density, surfaces(seed))
    }
}

/// Dark loam in the Voxel style (the Asset Studio dark loam session, column
/// 83, 2026-11-22): a block of the soil cut out of the ground, built of
/// cubes, with clods, aggregates, crumbs and small stones as real geometry
/// (see [`voxel::block`]); each cube's paint is flat and fully rough.
pub mod voxel {
    use super::*;
    use evani_procedural::noise::hash3;
    use std::collections::HashSet;

    /// Cubes along each side of the block by default.
    pub const CELLS: usize = 44;
    /// The block's default seed (column 83's own).
    pub const SEED: u32 = 83;
    /// One cube's edge (m): 1.6 cm, so the block is about 70 cm wide.
    pub const SIZE: f32 = 0.016;

    /// Steps in each brown ramp.
    const RAMP: u8 = 10;
    /// The first of the cut sides' muted ramp.
    const DEEP: u8 = RAMP;
    /// The stones' three tones: a pale cap, a grey body, a shaded body.
    const STONE: u8 = 2 * RAMP;

    /// The soil's tones (sRGB albedo): the top's dark-to-dry brown ramp in
    /// ten fine steps (so neighbouring cubes differ by a little, as grains
    /// do), the same ramp muted for the cut sides (less orange, the same
    /// values), and the stones' pale, grey and shaded tones.
    pub const TONES: [[u8; 3]; 23] = [
        [34, 25, 24],
        [44, 32, 30],
        [54, 39, 36],
        [64, 46, 42],
        [75, 53, 48],
        [86, 60, 53],
        [98, 67, 58],
        [110, 74, 62],
        [122, 81, 66],
        [136, 89, 70],
        [33, 26, 24],
        [42, 33, 30],
        [51, 40, 36],
        [61, 47, 42],
        [71, 54, 47],
        [81, 61, 52],
        [92, 68, 57],
        [103, 75, 62],
        [114, 82, 67],
        [126, 90, 72],
        [132, 121, 106],
        [108, 101, 92],
        [86, 80, 74],
    ];

    /// A flat, fully rough paint in one tone: the matte wall paint with all
    /// three of its colours set to the tone, so a cube's face is one colour.
    fn paint(c: [u8; 3], seed: u32) -> Surface {
        let s = presets::WALL_PAINT_MATTE.seed(seed);
        col(col(col(s, 0, c), 1, c), 2, c).extras(0)
    }

    /// The block's cells: which stand, and each one's tone.
    struct Grid {
        n: usize,
        /// Cells along x and z (with a one-cell margin each side for the
        /// proud cells) and up y (with room for the clods on top).
        w: usize,
        h: usize,
        cells: Vec<u8>,
    }

    /// No cube.
    const EMPTY: u8 = 0xff;

    impl Grid {
        fn inside(&self, x: i32, y: i32, z: i32) -> bool {
            x >= 0 && z >= 0 && y >= 0 && x < self.w as i32 && z < self.w as i32 && y < self.h as i32
        }

        fn at(&self, x: i32, y: i32, z: i32) -> u8 {
            if !self.inside(x, y, z) {
                return EMPTY;
            }
            self.cells[(y as usize * self.w + z as usize) * self.w + x as usize]
        }

        fn set(&mut self, x: i32, y: i32, z: i32, t: u8) {
            if !self.inside(x, y, z) {
                return;
            }
            let w = self.w;
            self.cells[(y as usize * w + z as usize) * w + x as usize] = t;
        }
    }

    /// Clustered noise in [0, 1] at cell `p` (cells), feature size `scale`.
    fn blob(p: [f32; 3], scale: f32, seed: u32) -> f32 {
        (perlin3([p[0] / scale, p[1] / scale, p[2] / scale], seed) * 0.5 + 0.5).clamp(0.0, 1.0)
    }

    /// A jittered grid of points `step` cells apart on a plane, at (u, v):
    /// the distance to the nearest point, to the second nearest, and a hash
    /// of the nearest (which clod or aggregate the cell belongs to).
    fn cells2(u: f32, v: f32, step: f32, seed: u32) -> (f32, f32, f32) {
        let (cu, cv) = ((u / step).floor() as i32, (v / step).floor() as i32);
        let (mut d1, mut d2, mut id) = (f32::MAX, f32::MAX, 0.0);
        for j in -1..=1 {
            for i in -1..=1 {
                let (a, b) = (cu + i, cv + j);
                let pu = (a as f32 + 0.15 + 0.7 * hash3(a, b, 1, seed)) * step;
                let pv = (b as f32 + 0.15 + 0.7 * hash3(a, b, 2, seed)) * step;
                let d = ((u - pu).powi(2) + (v - pv).powi(2)).sqrt();
                if d < d1 {
                    d2 = d1;
                    d1 = d;
                    id = hash3(a, b, 3, seed);
                } else if d < d2 {
                    d2 = d;
                }
            }
        }
        (d1, d2, id)
    }

    /// A cell's tone (0 to RAMP - 1, plus DEEP on the cut sides): patches a
    /// few cubes wide carry it, each cube a fine step lighter or darker than
    /// its neighbours (the grain), a few drier warm clods. `lift` is how
    /// proud the cell stands (-1 a cube back in a hollow, 0 flush, 1 and up
    /// a clod): hollows a little damper, clods drier.
    fn tone(p: [i32; 3], lift: i32, deep: bool, seed: u32) -> u8 {
        let f = [p[0] as f32, p[1] as f32, p[2] as f32];
        let patch = blob(f, 2.6, seed ^ 0x10a1) * 0.6 + blob(f, 6.5, seed ^ 0x20b2) * 0.4;
        let r = hash3(p[0], p[1], p[2], seed ^ 0x30c3);
        let r2 = hash3(p[0], p[1], p[2], seed ^ 0x40d4);
        let lifted = if lift < 0 { lift as f32 * 0.35 } else { lift as f32 * 0.55 };
        let mut v = (patch - 0.5) * 7.5 + 3.8 + (r - 0.5) * 2.2 + lifted;
        if r2 > 0.988 {
            v = v.max(6.0) + 1.2;
        }
        let t = v.round().clamp(0.0, f32::from(RAMP - 1)) as u8;
        if deep { t + DEEP } else { t }
    }

    /// The same tone a fine step lighter or darker (a crumb against its bed).
    fn nudge(t: u8, up: bool) -> u8 {
        let base = if t >= DEEP { DEEP } else { 0 };
        let i = t - base;
        base + if up { (i + 1).min(RAMP - 1) } else { i.saturating_sub(1) }
    }

    /// The block of voxel dark loam: `cells` cubes of `size` (m) along each
    /// side, standing on y = 0 with its base's centre at the origin. Its top
    /// is the ground's surface broken into clods (a few cubes across, one or
    /// two cubes high, rounded, with a groove a cube deep where two meet)
    /// and smaller aggregates over gently uneven ground; its sides are the
    /// cut, broken into plates by recessed joins, with cubes a step back and
    /// clods a cube proud; half-size crumbs lie on the top and cling to the
    /// sides, and a few small stones stand out as faceted lumps.
    pub fn block(cells: usize, size: f32, seed: u32) -> Vec<Part> {
        let n = cells.clamp(8, 64);
        let (w, h) = (n + 2, n + 6);
        let mut g = Grid { n, w, h, cells: vec![EMPTY; w * w * h] };
        let ni = n as i32;
        // The top, in cells above the body: broad low undulation, clods
        // about five cubes across, aggregates about three across, grooves
        // a cube deep where they meet.
        let top = |x: i32, z: i32| -> i32 {
            let (u, v) = (x as f32 + 0.5, z as f32 + 0.5);
            let broad = blob([u, 0.0, v], 7.0, seed ^ 0x52) - 0.5;
            let mut t = (broad * 2.4).round() as i32;
            let (d1, d2, id) = cells2(u, v, 5.0, seed ^ 0x53);
            let clod = if id < 0.4 {
                0
            } else if id < 0.8 {
                1
            } else {
                2
            };
            let rim = d1 > 2.0 + hash3(x, 7, z, seed ^ 0x54) * 0.8;
            if clod > 0 {
                t += clod - rim as i32;
            }
            if d2 - d1 < 0.9 {
                t -= 1;
            }
            let (e1, e2, aid) = cells2(u, v, 2.6, seed ^ 0x55);
            if clod == 0 && aid > 0.55 && e1 < 1.1 {
                t += 1;
            }
            if clod == 0 && e2 - e1 < 0.6 && aid > 0.3 {
                t -= 1;
            }
            t.clamp(-2, 3)
        };
        let mut tops = vec![0i32; n * n];
        for z in 0..ni {
            for x in 0..ni {
                let edge = x == 0 || z == 0 || x == ni - 1 || z == ni - 1;
                let corner = (x == 0 || x == ni - 1) && (z == 0 || z == ni - 1);
                let mut t = top(x, z);
                // The rim crumbles: lower at the edge, more at the corners.
                if edge {
                    let r = hash3(x, 0, z, seed ^ 0x61);
                    t = t.min(if r < 0.4 { -1 } else { 0 });
                    if corner {
                        t = t.min(-1 - (r < 0.5) as i32);
                    }
                }
                let ytop = ni - 1 + t;
                tops[(z * ni + x) as usize] = ytop;
                for y in 0..=ytop {
                    // Cells on the cut sides: flush, or a cube back where a
                    // crumb fell out or along a join between two plates.
                    if edge && y > 0 {
                        let f = [x as f32, y as f32, z as f32];
                        let along = if x == 0 || x == ni - 1 { z } else { x } as f32 + 0.5;
                        let face: u32 = if x == 0 {
                            1
                        } else if x == ni - 1 {
                            2
                        } else if z == 0 {
                            3
                        } else {
                            4
                        };
                        let (p1, p2, _) = cells2(along, y as f32 + 0.5, 4.5, seed ^ (0x90 + face));
                        let join = p2 - p1 < 0.55 && hash3(x, y, z, seed ^ 0x73) < 0.6;
                        if join || blob(f, 2.3, seed ^ 0x71) > 0.76 || hash3(x, y, z, seed ^ 0x72) < 0.04 {
                            continue;
                        }
                    }
                    let lift = if y > ni - 1 { y - (ni - 1) } else { 0 };
                    g.set(x + 1, y, z + 1, tone([x, y, z], lift, y < ytop - 1, seed));
                }
            }
        }
        // Proud cells: clods standing one cube out of the cut sides, in
        // clusters (few lone ones), below the rim.
        for y in 1..ni - 1 {
            for i in 0..ni {
                for (x, z, ox, oz) in [(i, -1, 0, 1), (i, ni, 0, -1), (-1, i, 1, 0), (ni, i, -1, 0)] {
                    let f = [x as f32, y as f32, z as f32];
                    let proud = blob(f, 2.0, seed ^ 0x81) > 0.76 || hash3(x, y, z, seed ^ 0x82) < 0.003;
                    let (bx, bz) = ((x + ox).clamp(0, ni - 1), (z + oz).clamp(0, ni - 1));
                    let behind = tops[(bz * ni + bx) as usize];
                    if proud && y < behind - 1 && g.at(x + 1 + ox, y, z + 1 + oz) != EMPTY {
                        g.set(x + 1, y, z + 1, tone([x, y, z], 1, true, seed));
                    }
                }
            }
        }
        // A cube back where the side is gone: tone the newly bared cell as
        // a hollow (a little damper, its grain still showing).
        for y in 1..ni {
            for z in 1..ni - 1 {
                for x in 1..ni - 1 {
                    if g.at(x + 1, y, z + 1) == EMPTY {
                        continue;
                    }
                    let bared = (x == 1 && g.at(1, y, z + 1) == EMPTY)
                        || (x == ni - 2 && g.at(ni, y, z + 1) == EMPTY)
                        || (z == 1 && g.at(x + 1, y, 1) == EMPTY)
                        || (z == ni - 2 && g.at(x + 1, y, ni) == EMPTY);
                    if bared {
                        let ytop = tops[(z * ni + x) as usize];
                        g.set(x + 1, y, z + 1, tone([x, y, z], -1, y < ytop - 1, seed));
                    }
                }
            }
        }
        g.mesh(size, seed)
    }

    const DIRS: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

    /// The two axes across a face whose normal is `d`.
    fn across(d: [i32; 3]) -> ([i32; 3], [i32; 3]) {
        match d {
            [_, 0, 0] => ([0, 1, 0], [0, 0, 1]),
            [0, _, 0] => ([1, 0, 0], [0, 0, 1]),
            _ => ([1, 0, 0], [0, 1, 0]),
        }
    }

    /// A box from `lo` to `hi` (m), every face but the one towards `skip`
    /// (the face it sits on), wound as the grid's faces are.
    fn boxed(m: &mut Mesh, lo: [f32; 3], hi: [f32; 3], skip: [i32; 3]) {
        for d in DIRS {
            if d == skip {
                continue;
            }
            let (a, b) = across(d);
            let c = |i: i32, j: i32| -> [f32; 3] {
                let mut p = [0.0; 3];
                for k in 0..3 {
                    let s = (d[k] > 0) as i32 + a[k] * i + b[k] * j;
                    p[k] = if s > 0 { hi[k] } else { lo[k] };
                }
                p
            };
            let nn = [d[0] as f32, d[1] as f32, d[2] as f32];
            tri(m, [c(0, 0), c(1, 0), c(1, 1)], [nn; 3]);
            tri(m, [c(0, 0), c(1, 1), c(0, 1)], [nn; 3]);
        }
    }

    impl Grid {
        /// Every cube face that is open to the air, in its cell's tone, and
        /// the crumbs and stones lying on them.
        fn mesh(&self, size: f32, seed: u32) -> Vec<Part> {
            let mut bins: Vec<Mesh> = (0..TONES.len()).map(|_| Mesh::default()).collect();
            let half = self.n as f32 * 0.5;
            let p = |x: f32, y: f32, z: f32| [(x - 1.0 - half) * size, y * size, (z - 1.0 - half) * size];
            // Air cells already holding a crumb (one per cell).
            let mut used: HashSet<(i32, i32, i32)> = HashSet::new();
            for y in 0..self.h as i32 {
                for z in 0..self.w as i32 {
                    for x in 0..self.w as i32 {
                        let t = self.at(x, y, z);
                        if t == EMPTY {
                            continue;
                        }
                        for (di, d) in DIRS.into_iter().enumerate() {
                            // The floor hides the bottom faces.
                            if d[1] == -1 && y == 0 {
                                continue;
                            }
                            let air = (x + d[0], y + d[1], z + d[2]);
                            if self.at(air.0, air.1, air.2) != EMPTY {
                                continue;
                            }
                            let (a, b) = across(d);
                            let o = [x + (d[0] > 0) as i32, y + (d[1] > 0) as i32, z + (d[2] > 0) as i32];
                            let c = |i: i32, j: i32| {
                                let q = [o[0] + a[0] * i + b[0] * j, o[1] + a[1] * i + b[1] * j, o[2] + a[2] * i + b[2] * j];
                                p(q[0] as f32, q[1] as f32, q[2] as f32)
                            };
                            let nn = [d[0] as f32, d[1] as f32, d[2] as f32];
                            tri(&mut bins[t as usize], [c(0, 0), c(1, 0), c(1, 1)], [nn; 3]);
                            tri(&mut bins[t as usize], [c(0, 0), c(1, 1), c(0, 1)], [nn; 3]);
                            // Crumbs: half-size cubes lying on the top and
                            // clinging to the sides; now and then a stone.
                            if d[1] == -1 || used.contains(&air) {
                                continue;
                            }
                            let r = hash3(x * 7 + di as i32, y, z, seed ^ 0xc1);
                            let (chance, stone) = if d[1] == 1 { (0.2, 0.004) } else { (0.06, 0.002) };
                            if r >= chance {
                                continue;
                            }
                            used.insert(air);
                            let q = hash3(x, y * 3 + di as i32, z, seed ^ 0xc2);
                            let (qi, qj) = ((q * 2.0) as i32 % 2, ((q * 4.0) as i32 / 2) % 2);
                            let skip = [-d[0], -d[1], -d[2]];
                            // A box `s` cubes across standing `s` out of the
                            // face, its corner (oi, oj) cubes along the face.
                            let foot = |s: f32, oi: f32, oj: f32| -> ([f32; 3], [f32; 3]) {
                                let (mut lo, mut hi) = ([0.0; 3], [0.0; 3]);
                                for k in 0..3 {
                                    let start = o[k] as f32 + a[k] as f32 * oi + b[k] as f32 * oj;
                                    let end = start + (a[k] + b[k]) as f32 * s + d[k] as f32 * s;
                                    lo[k] = start.min(end);
                                    hi[k] = start.max(end);
                                }
                                (p(lo[0], lo[1], lo[2]), p(hi[0], hi[1], hi[2]))
                            };
                            if r < stone {
                                // A small stone: a grey body 0.6 of a cube (a
                                // shaded one on the sides) under a smaller
                                // pale cap set off its centre.
                                let (lo, hi) = foot(0.6, 0.1 + 0.3 * qi as f32, 0.1 + 0.3 * qj as f32);
                                let body = if d[1] == 1 { STONE + 1 } else { STONE + 2 };
                                boxed(&mut bins[body as usize], lo, hi, skip);
                                let (mut clo, mut chi) = (lo, hi);
                                for k in 0..3 {
                                    let e = (hi[k] - lo[k]) * 0.25;
                                    if d[k] == 0 {
                                        clo[k] += e * (1 + qi) as f32 * 0.5;
                                        chi[k] -= e * (2 - qi) as f32 * 0.5;
                                    } else if d[k] > 0 {
                                        clo[k] = hi[k];
                                        chi[k] = hi[k] + e * 1.2;
                                    } else {
                                        chi[k] = lo[k];
                                        clo[k] = lo[k] - e * 1.2;
                                    }
                                }
                                boxed(&mut bins[STONE as usize], clo, chi, skip);
                            } else {
                                let (lo, hi) = foot(0.5, 0.5 * qi as f32, 0.5 * qj as f32);
                                boxed(&mut bins[nudge(t, q > 0.35) as usize], lo, hi, skip);
                            }
                        }
                    }
                }
            }
            bins.into_iter()
                .zip(TONES)
                .enumerate()
                .filter(|(_, (m, _))| !m.indices.is_empty())
                .map(|(i, (m, c))| Part::surfaced(m, paint(c, seed.wrapping_add(i as u32))))
                .collect()
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_gothic_heap_is_the_same_geometry_in_its_own_paint() {
        let (a, b) = (super::heap(super::RADIUS, super::HEIGHT, 69, 1.0), super::gothic::heap(super::RADIUS, super::HEIGHT, 69, 1.0));
        let tris = |p: &[super::Part]| p.iter().map(|p| p.mesh.triangles()).sum::<u32>();
        assert_eq!(tris(&a), tris(&b), "the Gothic heap is counted as the heap");
        assert_eq!(a.len(), b.len());
        assert!(tris(&b) < 100_000, "under the object budget");
    }

    use super::*;

    #[test]
    fn the_voxel_block_is_whole_and_within_the_budget() {
        let parts = voxel::block(voxel::CELLS, voxel::SIZE, 83);
        assert!(parts.len() >= 8, "most tones drawn: {}", parts.len());
        let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        println!("voxel soil block triangles: {tris}");
        let verts: usize = parts.iter().map(|p| p.mesh.vertices.len()).sum();
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for v in parts.iter().flat_map(|p| p.mesh.vertices.iter()) {
            for k in 0..3 {
                lo[k] = lo[k].min(v[k]);
                hi[k] = hi[k].max(v[k]);
            }
        }
        println!(
            "evani-field-stats {{\"triangles\":{tris},\"vertices\":{verts},\"assets\":1,\"bbox_min\":[{},{},{}],\"bbox_max\":[{},{},{}],\"counted\":\"native\",\"style\":\"voxel\"}}",
            lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]
        );
        assert!(tris > 10_000 && tris < 100_000, "triangles {tris}");
        let side = voxel::CELLS as f32 * voxel::SIZE;
        for p in &parts {
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            assert!(p.mesh.vertices.iter().all(|v| v[1] >= 0.0 && v[1] < side + 0.1 && v[0].abs() <= side * 0.5 + voxel::SIZE * 1.6 && v[2].abs() <= side * 0.5 + voxel::SIZE * 1.6), "inside its box (a proud cube and a crumb on it)");
        }
        let again = voxel::block(voxel::CELLS, voxel::SIZE, 83);
        assert_eq!(parts.len(), again.len());
        assert!(parts.iter().zip(&again).all(|(a, b)| a.mesh.vertices == b.mesh.vertices), "the same seed makes the same block");
    }

    #[test]
    fn the_heap_is_whole_and_within_the_budget() {
        let parts = heap(RADIUS, HEIGHT, 69, 1.0);
        assert_eq!(parts.len(), TONES, "every tone drawn");
        let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        println!("soil heap triangles: {tris}");
        for (p, name) in parts.iter().zip(["body", "clods", "damp", "flecks", "leaves", "twigs"]) {
            println!("  {name}: {}", p.mesh.triangles());
        }
        assert!(tris > 40_000 && tris < 100_000, "triangles {tris}");
        for p in &parts {
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())));
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            assert!(p.mesh.vertices.iter().all(|v| v[1] < HEIGHT * 1.4 && v[0].abs() < RADIUS * 1.7 && v[2].abs() < RADIUS * 1.7), "inside its box");
        }
    }

    #[test]
    fn the_heap_peaks_and_runs_out_under_the_floor() {
        let h = Heap::new(RADIUS, HEIGHT, 69);
        let (px, pz) = h.spot(0.0, 0.0);
        let top = h.at(px, pz);
        assert!((top - HEIGHT).abs() < 0.09, "top {top}");
        // Half way down every side the soil stands well above the floor.
        for q in 0..12 {
            let (x, z) = h.spot(q as f32 / 12.0 * TAU, 0.5);
            assert!(h.at(x, z) > 0.08, "side {q}");
        }
        // Far past the rim nothing stands.
        for q in 0..24 {
            let (x, z) = h.spot(q as f32 / 24.0 * TAU, 1.6);
            assert!(h.at(x, z) < 0.0, "beyond {q}");
        }
    }

    #[test]
    fn the_same_seed_makes_the_same_heap() {
        let (a, b) = (heap(RADIUS, HEIGHT, 5, 0.5), heap(RADIUS, HEIGHT, 5, 0.5));
        assert_eq!(a.len(), b.len());
        for (p, q) in a.iter().zip(&b) {
            assert_eq!(p.mesh.vertices, q.mesh.vertices);
            assert_eq!(p.mesh.indices, q.mesh.indices);
        }
        let c = heap(RADIUS, HEIGHT, 6, 0.5);
        assert_ne!(a[0].mesh.vertices, c[0].mesh.vertices, "another seed, another heap");
    }

    #[test]
    fn every_lump_faces_outwards() {
        for splits in 0..3 {
            let (v, f) = ball(splits);
            assert_eq!(f.len(), 20 * 4usize.pow(splits));
            for t in &f {
                let (a, b, c) = (v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]);
                assert!(dot(cross(sub(b, a), sub(c, a)), add(add(a, b), c)) > 0.0);
            }
        }
    }
}
