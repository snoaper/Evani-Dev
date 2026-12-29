//! Pine bark (Evani.commons column 96, photoreal, 2026-11-24): the
//! catalogue's `bark.pine` ("Bark, pine": orange-brown flaking plates, the
//! bark recipe's plated variant) shown the way a studio shows a loose
//! material, as a broken slab of an old pine's bark lying on a floor, so a
//! studio shot, the Material library or a game shows the material at its
//! real scale. Its pine bark preset and the idea of plates laid over a
//! height map come from the first pine bark session (Asset Studio column
//! 40, never folded); the shape and the build are new.
//!
//! The slab is real geometry. Its body is a curved shell (the trunk's curve
//! across it, hollow underneath) bent along its length into an arch: one end
//! lies low on the floor, the spine rises over most of the length and curls
//! down steeply at the other end, so the hollow underside shows through the
//! arch. Its long edges are ragged and its ends broken across the grain; its
//! cut sides are laminae (each middle layer's edge steps in or out of the
//! next). On its back lie a few hundred scale plates in three sizes, each a
//! plate a few millimetres thick with a jagged outline laid along the grain,
//! and on many of them thinner sheets of the same scale stacked a little
//! inset, so the plates step up in layers. Each plate sits stiffly over
//! whatever lies under it (a height map of everything laid so far), its
//! edge thinner than its middle, one side curling up. Between the plates
//! the fresh bark shows orange-red; the plates' tops weather grey or
//! red-brown and their sides show the bright orange layers.
//!
//! The paint is the catalogue row itself ([`presets::BARK_PINE`], a game that
//! lists the `bark` recipe draws it the same) in a few tones: the plated far
//! detail at a fine scale draws the small scales and hairline cracks on each
//! face, the fibrous variant the layered sides and the underside's fibres.
//!
//! [`piece`] is the whole slab at the origin, its long axis on x, standing on
//! y = 0.

use std::f32::consts::{FRAC_PI_2, TAU};

use evani_procedural::Part;
use evani_procedural::noise::{fbm2, hash, value2};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

/// The slab's length along its spine (m).
pub const LENGTH: f32 = 0.95;
/// Its widest across (m).
pub const WIDTH: f32 = 0.44;
/// The seed Evani.commons builds it with.
pub const SEED: u32 = 96;

/// The spine's slope at its low end and at its curled end (degrees), and how
/// late along the length it bends (a power of the share of the length).
const RISE: f32 = 40.0;
const FALL: f32 = -145.0;
const BEND: f32 = 2.8;
/// How far the long edges fall below the spine (m per m squared across):
/// the trunk's curve across the bark.
const CROSS: f32 = 1.2;
/// The body's thickness at the low end and at the curled end (m).
const THICK: [f32; 2] = [0.034, 0.02];
/// Samples along the spine.
const SPINE: usize = 256;
/// Laminae in the body's cut sides (the top and bottom ones flush with the
/// back and the underside).
const LAYERS: usize = 5;
/// The plates' height map: its cell (m) and how far it reaches across (m).
const CELL: f32 = 0.003;
const REACH: f32 = 0.3;
/// How stiffly a plate lies over what is under it (0 drapes, 1 rests flat
/// on its highest point).
const STIFF: f32 = 0.6;

/// The paints, by part.
const UNDER: usize = 0;
const INNER: usize = 1;
const SIDE: usize = 2;
const EDGE: usize = 3;
const GREY: usize = 4;
const DUN: usize = 5;
const RED: usize = 6;
const RUST: usize = 7;
const TONES: usize = 8;

/// A colour from sRGB bytes into colour `k` of `s`.
fn col(s: Surface, k: usize, c: [u8; 3]) -> Surface {
    s.set_colour(
        k,
        [
            srgb_to_linear(c[0]),
            srgb_to_linear(c[1]),
            srgb_to_linear(c[2]),
        ],
    )
}

/// `s` in colours A, B and C.
fn paint(s: Surface, a: [u8; 3], b: [u8; 3], c: [u8; 3]) -> Surface {
    col(col(col(s, 0, a), 1, b), 2, c)
}

/// The paint of each part of the slab (index: [`UNDER`] ... [`RUST`]).
fn surfaces(seed: u32) -> [Surface; TONES] {
    let pine = presets::BARK_PINE.seed(seed);
    // The plates' faces: the catalogue's plated pattern with its far detail
    // (narrow jagged fissures between small scales, rough faces, a fine
    // grain), colour C a neighbouring tone so a face is patched.
    let face = |a, b, c| {
        paint(pine, a, b, c)
            .number(1, 0.45)
            .number(2, 0.39)
            .number(7, 1.0)
            .scale(0.2)
    };
    // The layered sides and the underside: the fibrous variant, strands
    // across the uv's x.
    let fibre = |a, b, c, scale: f32| {
        paint(pine.variant(4), a, b, c)
            .number(1, 0.35)
            .number(2, 0.45)
            .number(5, 0.0)
            .number(6, 0.0)
            .scale(scale)
    };
    [
        // The fresh bark between the plates: orange-red, small scales,
        // patches of grey-green lichen (colour C).
        paint(pine, [132, 70, 46], [48, 26, 18], [112, 112, 82])
            .number(1, 0.55)
            .number(2, 0.5)
            .number(7, 1.0)
            .scale(0.16),
        // The underside: inner bark, fibres along the length.
        fibre([100, 58, 38], [52, 30, 20], [126, 78, 52], 0.06),
        // The body's cut sides: layers along the surface.
        fibre([128, 74, 48], [70, 40, 26], [150, 92, 62], 0.03),
        // The plates' sides: the bright orange layers.
        fibre([140, 78, 50], [78, 44, 28], [160, 100, 66], 0.025),
        face([138, 128, 120], [64, 56, 50], [140, 108, 90]),
        face([122, 102, 90], [56, 44, 38], [138, 124, 112]),
        face([130, 82, 62], [58, 36, 28], [122, 108, 98]),
        face([150, 90, 62], [70, 40, 28], [134, 116, 104]),
    ]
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

/// A seeded number in [-1, 1) from smooth noise.
fn wave(x: f32, y: f32, seed: u32) -> f32 {
    value2(x, y, seed) * 2.0 - 1.0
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

/// One piece of a part as it is built: corners, their uvs (m) and
/// triangles, each wound to face the way it was asked to.
#[derive(Default)]
struct Sub {
    p: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    ix: Vec<u32>,
}

impl Sub {
    fn v(&mut self, p: [f32; 3], uv: [f32; 2]) -> u32 {
        self.p.push(p);
        self.uv.push(uv);
        (self.p.len() - 1) as u32
    }

    /// A triangle facing along `out`.
    fn tri(&mut self, a: u32, b: u32, c: u32, out: [f32; 3]) {
        let (pa, pb, pc) = (self.p[a as usize], self.p[b as usize], self.p[c as usize]);
        let f = cross(sub(pb, pa), sub(pc, pa));
        if dot(f, f) < 1e-22 {
            return;
        }
        if dot(f, out) < 0.0 {
            self.ix.extend([a, c, b]);
        } else {
            self.ix.extend([a, b, c]);
        }
    }

    /// A quad a b c d (in order round it) facing along `out`.
    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32, out: [f32; 3]) {
        self.tri(a, b, c, out);
        self.tri(a, c, d, out);
    }
}

/// A part's mesh and uvs as the pieces are added (each piece's corners take
/// the smooth normal of its own triangles).
struct Out {
    mesh: Mesh,
    uv: Vec<[f32; 2]>,
}

impl Out {
    fn new() -> Self {
        Self {
            mesh: Mesh {
                vertices: Vec::new(),
                indices: Vec::new(),
            },
            uv: Vec::new(),
        }
    }

    fn add(&mut self, s: &Sub) {
        let base = self.mesh.vertices.len() as u32;
        let mut n = vec![[0.0f32; 3]; s.p.len()];
        for t in s.ix.as_chunks::<3>().0 {
            let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
            let f = cross(sub(s.p[b], s.p[a]), sub(s.p[c], s.p[a]));
            for k in [a, b, c] {
                n[k] = add(n[k], f);
            }
        }
        for (p, n) in s.p.iter().zip(&n) {
            let n = norm(*n);
            self.mesh
                .vertices
                .push([p[0], p[1], p[2], n[0], n[1], n[2]]);
        }
        self.uv.extend_from_slice(&s.uv);
        self.mesh.indices.extend(s.ix.iter().map(|i| i + base));
    }
}

/// The spine: the slab's mid line along its length, in the x-y plane.
struct Spine {
    p: Vec<[f32; 2]>,
    a: Vec<f32>,
}

impl Spine {
    fn new() -> Self {
        let slope = |s: f32| (RISE + (FALL - RISE) * s.powf(BEND)).to_radians();
        let step = LENGTH / SPINE as f32;
        let (mut p, mut a) = (Vec::with_capacity(SPINE + 1), Vec::with_capacity(SPINE + 1));
        let mut at = [0.0f32, 0.0];
        for i in 0..=SPINE {
            p.push(at);
            a.push(slope(i as f32 / SPINE as f32));
            let m = slope((i as f32 + 0.5) / SPINE as f32);
            at = [at[0] + m.cos() * step, at[1] + m.sin() * step];
        }
        Self { p, a }
    }

    /// The spine's point and slope (radians) at `s` (0 the low end, 1 the
    /// curled end).
    fn at(&self, s: f32) -> ([f32; 2], f32) {
        let x = s.clamp(0.0, 1.0) * SPINE as f32;
        let i = (x.floor() as usize).min(SPINE - 1);
        let f = x - i as f32;
        let (p, q) = (self.p[i], self.p[i + 1]);
        (
            [p[0] + (q[0] - p[0]) * f, p[1] + (q[1] - p[1]) * f],
            self.a[i] + (self.a[i + 1] - self.a[i]) * f,
        )
    }
}

/// The slab's body: where its back, underside and edges are.
struct Slab {
    spine: Spine,
    seed: u32,
}

impl Slab {
    fn thick(&self, s: f32) -> f32 {
        THICK[0] + (THICK[1] - THICK[0]) * s.clamp(0.0, 1.0)
    }

    /// Half its width at `s` before the ragged edges: a little narrower at
    /// the low end and down the curl.
    fn half(&self, s: f32) -> f32 {
        let grow = 0.7 + 0.3 * (FRAC_PI_2 * (s * 2.2).min(1.0)).sin();
        0.5 * WIDTH * grow * (1.0 - 0.12 * (s - 0.7).max(0.0) / 0.3)
    }

    /// The far (-z) and near (+z) edges at `s`: torn, in long waves and
    /// short teeth.
    fn edges(&self, s: f32) -> (f32, f32) {
        let h = self.half(s);
        let rag = |k: u32| {
            0.11 * fbm2(s * 5.0, 0.37 * k as f32, self.seed + k, 3, 2.0, 0.5)
                + 0.05 * wave(s * 48.0, 1.3 * k as f32, self.seed + 10 + k)
        };
        (-h * (1.0 + rag(1)), h * (1.0 + rag(2)))
    }

    /// The broken ends at `b` across (0 the far edge, 1 the near): where the
    /// low end starts and the curled end stops (shares of the length).
    fn ends(&self, b: f32) -> (f32, f32) {
        let s0 = 0.03 * (0.5 + 0.5 * fbm2(b * 3.5, 0.7, self.seed + 21, 3, 2.0, 0.5))
            + 0.012 * value2(b * 30.0, 0.3, self.seed + 22);
        let s1 = 1.0
            - 0.025 * (0.5 + 0.5 * fbm2(b * 3.5, 1.9, self.seed + 23, 3, 2.0, 0.5))
            - 0.01 * value2(b * 30.0, 2.1, self.seed + 24);
        (s0, s1)
    }

    /// The body's surface coordinates (`s` along, `z` across) at `a`, `b`
    /// in [0, 1] (along, from the far edge across).
    fn st(&self, a: f32, b: f32) -> (f32, f32) {
        let (s0, s1) = self.ends(b);
        let s = s0 + (s1 - s0) * a;
        let (zf, zn) = self.edges(s);
        (s, zf + (zn - zf) * b)
    }

    /// The back's height off the spine (m), with its broad ripples.
    fn top(&self, s: f32, z: f32) -> f32 {
        self.thick(s) * 0.5 + 0.004 * fbm2(s * LENGTH * 9.0, z * 9.0, self.seed + 30, 3, 2.0, 0.5)
    }

    /// The underside's height off the spine (m).
    fn bottom(&self, s: f32, z: f32) -> f32 {
        -self.thick(s) * 0.5
            + 0.002 * fbm2(s * LENGTH * 11.0, z * 11.0, self.seed + 31, 2, 2.0, 0.5)
    }

    /// The point at `s`, `z`, `h` m off the spine along its normal (before
    /// the curve across).
    fn at(&self, s: f32, z: f32, h: f32) -> [f32; 3] {
        let (c, a) = self.spine.at(s);
        let hh = h - CROSS * z * z;
        [c[0] - a.sin() * hh, c[1] + a.cos() * hh, z]
    }

    /// The way the back faces at `s`, `z`.
    fn up(&self, s: f32, z: f32) -> [f32; 3] {
        let (_, a) = self.spine.at(s);
        norm([-a.sin(), a.cos(), 2.0 * CROSS * z])
    }

    /// `u`, `z` (m along, m across) moved inside the body by `m` (m).
    fn inside(&self, u: f32, z: f32, m: f32) -> (f32, f32) {
        let s = u / LENGTH;
        let (zf, zn) = self.edges(s);
        let z = z.clamp(zf + m, (zn - m).max(zf + m));
        let (s0, s1) = self.ends(((z - zf) / (zn - zf).max(1e-4)).clamp(0.0, 1.0));
        let s = s.clamp(s0 + m / LENGTH, (s1 - m / LENGTH).max(s0 + m / LENGTH));
        (s * LENGTH, z)
    }

    /// Whether `u`, `z` lies on the body with room `m` (m) to its edges.
    fn holds(&self, u: f32, z: f32, m: f32) -> bool {
        let (iu, iz) = self.inside(u, z, m);
        (iu - u).abs() < 1e-6 && (iz - z).abs() < 1e-6
    }
}

/// The plates' height map: how high (m) the plates laid so far stand over
/// the back, on a grid along and across.
struct Heights {
    nu: usize,
    nz: usize,
    h: Vec<f32>,
}

impl Heights {
    fn new() -> Self {
        let (nu, nz) = (
            (LENGTH / CELL) as usize + 2,
            (2.0 * REACH / CELL) as usize + 2,
        );
        Self {
            nu,
            nz,
            h: vec![0.0; nu * nz],
        }
    }

    fn cell(&self, i: usize, j: usize) -> f32 {
        self.h[j.min(self.nz - 1) * self.nu + i.min(self.nu - 1)]
    }

    /// The height at `u`, `z`, between the cells.
    fn get(&self, u: f32, z: f32) -> f32 {
        let (x, y) = ((u / CELL).max(0.0), ((z + REACH) / CELL).max(0.0));
        let (i, j) = (x.floor() as usize, y.floor() as usize);
        let (fx, fy) = (x - x.floor(), y - y.floor());
        let a = self.cell(i, j) + (self.cell(i + 1, j) - self.cell(i, j)) * fx;
        let b = self.cell(i, j + 1) + (self.cell(i + 1, j + 1) - self.cell(i, j + 1)) * fx;
        a + (b - a) * fy
    }
}

/// One scale plate (or a sheet on one): where it lies (m along, m across),
/// its turn off the grain, its half length and half width, its thickness,
/// paint, curl and seed.
#[derive(Clone, Copy)]
struct Plate {
    u: f32,
    z: f32,
    turn: f32,
    a: f32,
    b: f32,
    thick: f32,
    tone: usize,
    curl: f32,
    curl_at: f32,
    seed: u32,
    spokes: usize,
}

impl Plate {
    /// Its outline's reach at angle `t` (1 an ellipse): jagged in two sizes.
    fn rim(&self, t: f32) -> f32 {
        let (c, s) = (t.cos(), t.sin());
        1.0 + 0.24 * wave(c * 1.6 + 7.0, s * 1.6 + 3.0, self.seed)
            + 0.12 * wave(c * 4.0 + 1.0, s * 4.0 + 9.0, self.seed + 1)
    }

    /// The point `rho` of the way out at angle `t`, reach `r` (m along, m
    /// across).
    fn spot(&self, rho: f32, t: f32, r: f32) -> (f32, f32) {
        let (x, y) = (rho * r * self.a * t.cos(), rho * r * self.b * t.sin());
        let (ca, sa) = (self.turn.cos(), self.turn.sin());
        (self.u + x * ca - y * sa, self.z + x * sa + y * ca)
    }

    /// How far out (1 its outline) and at what angle `u`, `z` lies.
    fn local(&self, u: f32, z: f32) -> (f32, f32) {
        let (du, dz) = (u - self.u, z - self.z);
        let (ca, sa) = (self.turn.cos(), self.turn.sin());
        let (x, y) = ((du * ca + dz * sa) / self.a, (-du * sa + dz * ca) / self.b);
        let t = y.atan2(x);
        ((x * x + y * y).sqrt() / self.rim(t), t)
    }

    /// Its height over what it rests on, `rho` of the way out at angle `t`:
    /// thinner towards its edge, one side curling up.
    fn rise(&self, rho: f32, t: f32) -> f32 {
        let lift = (t - self.curl_at).cos().max(0.0);
        self.thick * (1.0 - 0.35 * rho * rho) + self.curl * rho * rho * rho * lift * lift
    }
}

/// Lay `p` on the slab: its face into `top`, its sides into `side`, and
/// raise the height map under it.
fn lay(slab: &Slab, hm: &mut Heights, p: &Plate, density: f32, top: &mut Sub, side: &mut Sub) {
    let spokes = ((p.spokes as f32 * density.sqrt()).round() as usize).clamp(8, 40);
    const RINGS: [f32; 3] = [0.42, 0.78, 1.0];
    let reach: Vec<f32> = (0..spokes)
        .map(|k| {
            let t = k as f32 / spokes as f32 * TAU;
            p.rim(t)
                * (1.0
                    + 0.07
                        * (hash(p.seed ^ (k as u32).wrapping_mul(0x85eb_ca6b)) as f32
                            / u32::MAX as f32
                            * 2.0
                            - 1.0))
        })
        .collect();
    // Every corner on the back: the centre, then ring by ring.
    let mut spots = vec![slab.inside(p.u, p.z, 0.002)];
    for rho in RINGS {
        for (k, r) in reach.iter().enumerate() {
            let (u, z) = p.spot(rho, k as f32 / spokes as f32 * TAU, *r);
            spots.push(slab.inside(u, z, -0.003));
        }
    }
    let under: Vec<f32> = spots.iter().map(|(u, z)| hm.get(*u, *z)).collect();
    let most = under.iter().fold(0.0f32, |m, h| m.max(*h));
    let rough = |u: f32, z: f32| 0.0004 * wave(u * 300.0, z * 300.0, p.seed + 7);
    let off = [(p.seed % 977) as f32 * 0.013, (p.seed % 491) as f32 * 0.021];
    let mut ids = Vec::with_capacity(spots.len());
    for (n, ((u, z), h)) in spots.iter().zip(&under).enumerate() {
        let (rho, t) = if n == 0 {
            (0.0, 0.0)
        } else {
            (
                RINGS[(n - 1) / spokes],
                ((n - 1) % spokes) as f32 / spokes as f32 * TAU,
            )
        };
        let s = u / LENGTH;
        let height = slab.top(s, *z) + h + (most - h) * STIFF + p.rise(rho, t) + rough(*u, *z);
        ids.push(top.v(slab.at(s, *z, height), [z + off[0], u + off[1]]));
    }
    let out = slab.up(p.u / LENGTH, p.z);
    for k in 0..spokes {
        let k1 = (k + 1) % spokes;
        top.tri(ids[0], ids[1 + k], ids[1 + k1], out);
        for r in 0..RINGS.len() - 1 {
            let (i0, i1) = (1 + r * spokes, 1 + (r + 1) * spokes);
            top.quad(ids[i0 + k], ids[i1 + k], ids[i1 + k1], ids[i0 + k1], out);
        }
    }
    // The sides: from the outline down to what the plate rests on.
    let centre = top.p[ids[0] as usize];
    let edge = 1 + (RINGS.len() - 1) * spokes;
    let (mut ring, mut along) = (Vec::with_capacity(spokes + 1), 0.0f32);
    for k in 0..=spokes {
        let n = edge + k % spokes;
        let (u, z) = spots[n];
        let s = u / LENGTH;
        let hi = top.p[ids[n] as usize];
        let lo = slab.at(s, z, slab.top(s, z) + under[n] - 0.0008);
        if k > 0 {
            let prev: [f32; 3] = top.p[ids[edge + (k - 1) % spokes] as usize];
            along += dot(sub(hi, prev), sub(hi, prev)).sqrt();
        }
        let depth = dot(sub(hi, lo), sub(hi, lo)).sqrt();
        ring.push((
            side.v(hi, [off[0], along + off[1]]),
            side.v(lo, [depth + off[0], along + off[1]]),
            hi,
        ));
    }
    for w in ring.windows(2) {
        let ((a, b, pa), (c, d, _)) = (w[0], w[1]);
        side.quad(a, b, d, c, sub(pa, centre));
    }
    // Raise the height map under the plate.
    let span = p.a.max(p.b) * 1.4;
    let (i0, i1) = (
        ((p.u - span) / CELL).floor().max(0.0) as usize,
        (((p.u + span) / CELL).ceil().max(0.0) as usize).min(hm.nu - 1),
    );
    let (j0, j1) = (
        ((p.z - span + REACH) / CELL).floor().max(0.0) as usize,
        (((p.z + span + REACH) / CELL).ceil().max(0.0) as usize).min(hm.nz - 1),
    );
    for j in j0..=j1 {
        for i in i0..=i1 {
            let (u, z) = (i as f32 * CELL, j as f32 * CELL - REACH);
            let (rho, t) = p.local(u, z);
            if rho <= 1.0 {
                let at = j * hm.nu + i;
                let h = hm.h[at];
                hm.h[at] = h.max(h + (most - h) * STIFF + p.rise(rho, t));
            }
        }
    }
}

/// The body: its back, its underside and its layered cut sides, on an `na`
/// by `nb` grid.
fn body(slab: &Slab, na: usize, nb: usize, back: &mut Sub, inner: &mut Sub, side: &mut Sub) {
    // The back and the underside on the same grid, so the sides meet both.
    let mut grid = Vec::with_capacity((na + 1) * (nb + 1));
    for i in 0..=na {
        for j in 0..=nb {
            grid.push(slab.st(i as f32 / na as f32, j as f32 / nb as f32));
        }
    }
    let at = |i: usize, j: usize| i * (nb + 1) + j;
    let bv: Vec<u32> = grid
        .iter()
        .map(|(s, z)| back.v(slab.at(*s, *z, slab.top(*s, *z)), [*z, s * LENGTH]))
        .collect();
    let iv: Vec<u32> = grid
        .iter()
        .map(|(s, z)| inner.v(slab.at(*s, *z, slab.bottom(*s, *z)), [*z, s * LENGTH]))
        .collect();
    for i in 0..na {
        for j in 0..nb {
            let (s, z) = grid[at(i, j)];
            let up = slab.up(s, z);
            let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
            back.quad(bv[q[0]], bv[q[1]], bv[q[2]], bv[q[3]], up);
            inner.quad(
                iv[q[0]],
                iv[q[1]],
                iv[q[2]],
                iv[q[3]],
                [-up[0], -up[1], -up[2]],
            );
        }
    }
    // The cut sides, once round: the far edge, the curled end, the near
    // edge, the low end; each point with the way inwards on the grid.
    let mut loop_ab: Vec<(f32, f32, f32, f32)> = Vec::with_capacity(2 * (na + nb));
    for i in 0..na {
        loop_ab.push((i as f32 / na as f32, 0.0, 0.0, 1.0));
    }
    for j in 0..nb {
        loop_ab.push((1.0, j as f32 / nb as f32, -1.0, 0.0));
    }
    for i in (1..=na).rev() {
        loop_ab.push((i as f32 / na as f32, 1.0, 0.0, -1.0));
    }
    for j in (1..=nb).rev() {
        loop_ab.push((0.0, j as f32 / nb as f32, 1.0, 0.0));
    }
    let n = loop_ab.len();
    // Each point's laminae: insets (m; under 0 standing out) and the levels
    // between them (shares of the thickness from the underside).
    let mut along = 0.0f32;
    let (s_start, z_start) = slab.st(0.0, 0.0);
    let mut last = slab.at(s_start, z_start, 0.0);
    let mut rings: Vec<Vec<(u32, u32, [f32; 2])>> = Vec::with_capacity(n + 1);
    let mut outs: Vec<[f32; 3]> = Vec::with_capacity(n + 1);
    let mut ups: Vec<[f32; 3]> = Vec::with_capacity(n + 1);
    for k in 0..=n {
        let (a, b, da, db) = loop_ab[k % n];
        let (s, z) = slab.st(a, b);
        let mid = slab.at(s, z, 0.0);
        along += dot(sub(mid, last), sub(mid, last)).sqrt();
        last = mid;
        // The grid step for an inset of 1 m inwards here.
        let (s0, s1) = slab.ends(b);
        let (zf, zn) = slab.edges(s);
        let (ka, kb) = (
            da / ((s1 - s0) * LENGTH).max(1e-3),
            db / (zn - zf).max(1e-3),
        );
        let move_in = |d: f32| slab.st((a + ka * d).clamp(0.0, 1.0), (b + kb * d).clamp(0.0, 1.0));
        let (so, zo) = move_in(-0.01);
        let (si, zi) = move_in(0.01);
        outs.push(sub(slab.at(so, zo, 0.0), slab.at(si, zi, 0.0)));
        ups.push(slab.up(s, z));
        let mut inset = [0.0f32; LAYERS + 2];
        for (l, d) in inset.iter_mut().enumerate().take(LAYERS).skip(2) {
            *d = 0.0015
                + 0.0045
                    * fbm2(
                        along * 30.0,
                        l as f32 * 1.7,
                        slab.seed + 40 + l as u32,
                        3,
                        2.0,
                        0.5,
                    );
        }
        let mut level = [0.0f32; LAYERS + 1];
        for (l, f) in level.iter_mut().enumerate() {
            *f = if l == 0 || l == LAYERS {
                l as f32 / LAYERS as f32
            } else {
                l as f32 / LAYERS as f32
                    + 0.07 * fbm2(along * 12.0, l as f32 * 2.3, slab.seed + 50, 2, 2.0, 0.5)
            };
        }
        // Per level boundary m: the point below (inset[m]) and above
        // (inset[m + 1]) at that level.
        let mut ring = Vec::with_capacity(LAYERS + 1);
        for (m, f) in level.iter().enumerate() {
            let pair: Vec<u32> = [inset[m], inset[m + 1]]
                .iter()
                .map(|d| {
                    let (ss, zz) = move_in(*d);
                    let (hb, ht) = (slab.bottom(ss, zz), slab.top(ss, zz));
                    side.v(
                        slab.at(ss, zz, hb + (ht - hb) * f),
                        [(1.0 - f) * (ht - hb), along],
                    )
                })
                .collect();
            ring.push((pair[0], pair[1], [inset[m], inset[m + 1]]));
        }
        rings.push(ring);
    }
    for ((w, out), up) in rings.windows(2).zip(&outs).zip(&ups) {
        let (r0, r1, out, up) = (&w[0], &w[1], *out, *up);
        for m in 0..=LAYERS {
            // The ledge at level m (none at the back and the underside,
            // where the insets are both 0).
            if m > 0 && m < LAYERS {
                let face = if r0[m].2[1] > r0[m].2[0] {
                    up
                } else {
                    [-up[0], -up[1], -up[2]]
                };
                side.quad(r0[m].0, r1[m].0, r1[m].1, r0[m].1, face);
            }
            // The wall of layer m, from level m up to level m + 1.
            if m < LAYERS {
                side.quad(r0[m].1, r1[m].1, r1[m + 1].0, r0[m + 1].0, out);
            }
        }
    }
}

/// The plates in three sizes, each with its sheets, in the order they are
/// laid.
fn plates(slab: &Slab, seed: u32) -> Vec<Plate> {
    let mut rng = Rng(hash(seed ^ 0x5bd1_e995));
    // Per size: spacing along and across (m), the share kept, half length
    // and half width ranges (m), thickness range (m), the chance of sheets,
    // the paint weights (grey, dun, red, rust) and the spokes round its
    // outline.
    struct Size {
        step: [f32; 2],
        keep: f32,
        a: [f32; 2],
        b: [f32; 2],
        thick: [f32; 2],
        sheets: f32,
        tones: [f32; 4],
        spokes: usize,
    }
    let sizes = [
        Size {
            step: [0.1, 0.055],
            keep: 1.0,
            a: [0.06, 0.1],
            b: [0.026, 0.042],
            thick: [0.004, 0.007],
            sheets: 0.85,
            tones: [0.3, 0.25, 0.3, 0.15],
            spokes: 28,
        },
        Size {
            step: [0.07, 0.04],
            keep: 0.6,
            a: [0.035, 0.055],
            b: [0.015, 0.025],
            thick: [0.003, 0.005],
            sheets: 0.5,
            tones: [0.4, 0.3, 0.3, 0.0],
            spokes: 22,
        },
        Size {
            step: [0.04, 0.025],
            keep: 0.3,
            a: [0.015, 0.026],
            b: [0.008, 0.013],
            thick: [0.002, 0.0035],
            sheets: 0.2,
            tones: [0.35, 0.25, 0.25, 0.15],
            spokes: 16,
        },
    ];
    let pick = |w: &[f32; 4], x: f32| {
        let (mut acc, tones) = (0.0, [GREY, DUN, RED, RUST]);
        for (t, wt) in tones.iter().zip(w) {
            acc += wt;
            if x < acc {
                return *t;
            }
        }
        RED
    };
    let mut out = Vec::new();
    for size in &sizes {
        let (nu, nz) = (
            (LENGTH / size.step[0]).ceil() as usize,
            (2.0 * REACH / size.step[1]).ceil() as usize,
        );
        for i in 0..nu {
            for j in 0..nz {
                let (u, z) = (
                    (i as f32 + rng.range(0.15, 0.85)) * size.step[0],
                    (j as f32 + rng.range(0.15, 0.85)) * size.step[1] - REACH,
                );
                let (keep, x) = (rng.unit(), rng.unit());
                if keep > size.keep || !slab.holds(u, z, 0.006) {
                    continue;
                }
                let plate = Plate {
                    u,
                    z,
                    turn: rng.range(-0.2, 0.2),
                    a: rng.range(size.a[0], size.a[1]),
                    b: rng.range(size.b[0], size.b[1]),
                    thick: rng.range(size.thick[0], size.thick[1]),
                    tone: pick(&size.tones, x),
                    curl: rng.range(0.0, 0.003),
                    curl_at: rng.range(0.0, TAU),
                    seed: hash(seed ^ (out.len() as u32).wrapping_mul(0x9e37_79b9)),
                    spokes: size.spokes,
                };
                out.push(plate);
                // Thinner sheets of the same scale on it, each a little
                // smaller and off its middle, mostly weathered grey.
                let mut on = plate;
                let n = if rng.unit() < size.sheets {
                    1 + (rng.unit() < 0.4) as usize
                } else {
                    0
                };
                for _ in 0..n {
                    let k = rng.range(0.55, 0.8);
                    let (du, dz) = (rng.range(-0.25, 0.25) * on.a, rng.range(-0.2, 0.2) * on.b);
                    let x = rng.unit();
                    on = Plate {
                        u: on.u + du * on.turn.cos() - dz * on.turn.sin(),
                        z: on.z + du * on.turn.sin() + dz * on.turn.cos(),
                        turn: on.turn + rng.range(-0.15, 0.15),
                        a: on.a * k,
                        b: on.b * k,
                        thick: rng.range(0.0012, 0.0025),
                        tone: if x < 0.55 {
                            GREY
                        } else if x < 0.85 {
                            DUN
                        } else {
                            on.tone
                        },
                        curl: rng.range(0.0, 0.002),
                        curl_at: rng.range(0.0, TAU),
                        seed: hash(seed ^ (out.len() as u32).wrapping_mul(0x9e37_79b9) ^ 0x51),
                        spokes: on.spokes,
                    };
                    out.push(on);
                }
            }
        }
    }
    out
}

/// The whole slab at mesh density `density` (1: the High tier), seed `seed`:
/// its parts at the origin, the long axis on x, standing on y = 0.
pub fn piece(seed: u32, density: f32) -> Vec<Part> {
    let density = density.clamp(0.25, 2.0);
    let slab = Slab {
        spine: Spine::new(),
        seed,
    };
    let (na, nb) = (
        ((100.0 * density).round() as usize).max(24),
        ((32.0 * density).round() as usize).max(8),
    );
    let mut outs: Vec<Out> = (0..TONES).map(|_| Out::new()).collect();
    {
        let (mut back, mut inner, mut side) = (Sub::default(), Sub::default(), Sub::default());
        body(&slab, na, nb, &mut back, &mut inner, &mut side);
        outs[UNDER].add(&back);
        outs[INNER].add(&inner);
        outs[SIDE].add(&side);
    }
    let mut hm = Heights::new();
    for p in plates(&slab, seed) {
        let (mut top, mut side) = (Sub::default(), Sub::default());
        lay(&slab, &mut hm, &p, density, &mut top, &mut side);
        outs[p.tone].add(&top);
        outs[EDGE].add(&side);
    }
    // Settle it on both ends: tip it about z until the lowest points of the
    // low end and of the curled end lie level, then stand it on the floor,
    // centred.
    let bounds = |outs: &[Out]| {
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for v in outs.iter().flat_map(|o| o.mesh.vertices.iter()) {
            lo = std::array::from_fn(|k| lo[k].min(v[k]));
            hi = std::array::from_fn(|k| hi[k].max(v[k]));
        }
        (lo, hi)
    };
    let (lo, hi) = bounds(&outs);
    let span = hi[0] - lo[0];
    let lowest = |keep: &dyn Fn(f32) -> bool| {
        outs.iter()
            .flat_map(|o| o.mesh.vertices.iter())
            .filter(|v| keep(v[0]))
            .fold([0.0f32, f32::MAX], |m, v| {
                if v[1] < m[1] { [v[0], v[1]] } else { m }
            })
    };
    let (a, b) = (
        lowest(&|x| x < lo[0] + 0.25 * span),
        lowest(&|x| x > hi[0] - 0.15 * span),
    );
    let tip = -(b[1] - a[1]).atan2(b[0] - a[0]);
    let (c, s) = (tip.cos(), tip.sin());
    for v in outs.iter_mut().flat_map(|o| o.mesh.vertices.iter_mut()) {
        let (dx, dy) = (v[0] - a[0], v[1] - a[1]);
        let (nx, ny) = (v[3], v[4]);
        *v = [
            a[0] + dx * c - dy * s,
            a[1] + dx * s + dy * c,
            v[2],
            nx * c - ny * s,
            nx * s + ny * c,
            v[5],
        ];
    }
    let (lo, hi) = bounds(&outs);
    let shift = [-(lo[0] + hi[0]) * 0.5, -lo[1], -(lo[2] + hi[2]) * 0.5];
    let paints = surfaces(seed);
    outs.into_iter()
        .zip(paints)
        .filter(|(o, _)| !o.mesh.indices.is_empty())
        .map(|(mut o, s)| {
            for v in &mut o.mesh.vertices {
                for (x, d) in v.iter_mut().zip(shift) {
                    *x += d;
                }
            }
            Part::surfaced_uv(o.mesh, s, o.uv)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(parts: &[Part]) -> Vec<[f32; 6]> {
        parts
            .iter()
            .flat_map(|p| p.mesh.vertices.iter().copied())
            .collect()
    }

    /// The slab builds within Evani.commons' object budget, every part with a
    /// uv per corner, sound indices and unit normals.
    #[test]
    fn the_slab_builds_within_its_budget() {
        let parts = piece(SEED, 1.0);
        let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        println!("pine bark: {tris} triangles in {} parts", parts.len());
        assert!(tris > 30_000 && tris < 95_000, "{tris} triangles");
        for p in &parts {
            assert_eq!(p.uvs.len(), p.mesh.vertices.len());
            assert!(
                p.mesh
                    .indices
                    .iter()
                    .all(|&i| (i as usize) < p.mesh.vertices.len())
            );
            for v in &p.mesh.vertices {
                let l = (v[3] * v[3] + v[4] * v[4] + v[5] * v[5]).sqrt();
                assert!(
                    v.iter().all(|x| x.is_finite()) && (l - 1.0).abs() < 1e-3,
                    "bad corner {v:?}"
                );
            }
        }
        assert_eq!(parts.len(), TONES, "every paint is used");
    }

    /// It stands on the floor at both ends and arches between them: the
    /// hollow under the arch's top is open to the floor.
    #[test]
    fn the_slab_arches_over_the_floor() {
        let vs = all(&piece(SEED, 1.0));
        let low = |f: &dyn Fn(f32) -> bool| {
            vs.iter()
                .filter(|v| f(v[0]))
                .fold(f32::MAX, |m, v| m.min(v[1]))
        };
        let (lo, hi) = vs
            .iter()
            .fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v[0]), h.max(v[0])));
        let span = hi - lo;
        assert!(
            low(&|x| x < lo + 0.25 * span) < 0.004,
            "the low end stands on the floor"
        );
        assert!(
            low(&|x| x > hi - 0.15 * span) < 0.004,
            "the curled end stands on the floor"
        );
        let top = vs
            .iter()
            .fold(vs[0], |t, v| if v[1] > t[1] { *v } else { t });
        assert!(top[1] > 0.2 && top[1] < 0.45, "it rises {}", top[1]);
        let under = low(&|x| (x - top[0]).abs() < 0.02);
        assert!(under > 0.04, "the hollow under the arch's top: {under}");
    }

    /// The same seed builds the same slab; another seed another.
    #[test]
    fn the_slab_follows_its_seed() {
        let (a, b, c) = (
            all(&piece(SEED, 1.0)),
            all(&piece(SEED, 1.0)),
            all(&piece(SEED + 1, 1.0)),
        );
        assert_eq!(a, b);
        assert_ne!(a, c);
    }
}
