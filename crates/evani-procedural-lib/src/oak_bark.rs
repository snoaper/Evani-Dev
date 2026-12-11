// evani-block material: material-bark-oak 40
// evani-block seed: oak_bark::SEED
// evani-block heap: oak_bark::piece(seed, 1.0)
// evani-block styled: oak_bark_gothic::STYLE => oak_bark_gothic::piece(oak_bark_gothic::SEED ^ (seed ^ oak_bark::SEED), 1.0)
//! Oak bark (Evani.commons column 121, photoreal, 2026-11-25): the
//! catalogue's `bark.oak` ("Bark, oak": deep grey furrows and ridges, the
//! bark recipe's furrowed variant) shown the way a studio shows a loose
//! material, as a thick broken chunk of an old oak's bark lying on a floor,
//! so a studio shot, the Material library or a game shows the material at
//! its real scale. Its build (a body with laminated cut sides, plates laid
//! over a height map, crusts in the fissures) is adapted from the pine bark
//! slab of column 96 (`pine_bark.rs` on its branch); the shape, the ridges
//! and the paint are oak's own.
//!
//! The chunk is real geometry. Its body is a thick lump, domed across (its
//! long edges thinner than its middle) and nearly flat underneath, lying
//! along the floor, bowing faintly between its ends, thickest at its
//! broken low end. Its ends are broken across the grain and its long edges
//! torn; its cut sides are fibrous laminae, stepping in and out most at the
//! splintered low end.
//!
//! Its back is covered in the ridges an old oak has: long blocky ridges
//! along the grain between deep furrows that meander across, open and
//! pinch along their length, each ridge cut into blocks by slanted cross
//! breaks at uneven spacing.
//! Each ridge is a stack of thick blocks: a tan base block, a slightly
//! smaller block leaning to one side, then two to four small scales of
//! grey crust on top, some with a chip on them, each thinner at its edge
//! than its middle. Small tufts of moss sit in a few furrows.
//!
//! The paint is the catalogue row itself ([`presets::BARK_OAK`], a game that
//! lists the `bark` recipe draws it the same) in a few tones: the crust's
//! scales a fine dry crackle (the plated pattern at a few millimetres) in
//! weathered greys and grey-browns; the blocks' faces and sides the same
//! crackle in warm tan; the furrows' floors dark brown fibres; the cut
//! sides and the broken end orange-tan fibrous laminae; the underside a
//! light fibrous inner bark.
//!
//! [`piece`] is the whole chunk at the origin, its long axis on x, standing
//! on y = 0.

use std::f32::consts::{PI, TAU};

use evani_procedural::Part;
use evani_procedural::noise::{fbm2, hash, value2};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

/// The chunk's length along its spine (m).
pub const LENGTH: f32 = 0.9;
/// Its widest across (m).
pub const WIDTH: f32 = 0.36;
/// The seed Evani.commons builds it with.
pub const SEED: u32 = 121;

/// The spine's slope at its low end and at its far end (degrees), and how
/// late along the length it bends (a power of the share of the length): a
/// faint bow, so it rests on both ends with a thin shadow under its middle.
const RISE: f32 = 3.0;
const FALL: f32 = -6.0;
const BEND: f32 = 1.6;
/// How far the back drops towards the long edges (a share of the
/// thickness) and how far the underside rises to them: the back is a broad
/// dome, so the ridges run down the long sides nearly to the floor.
const DOME: f32 = 0.85;
const KEEL: f32 = 0.12;
/// The body's thickness at the broken low end and at the far end (m): the
/// far end is the thicker, the low end broken off thinner.
const THICK: [f32; 2] = [0.14, 0.165];
/// Samples along the spine.
const SPINE: usize = 160;
/// Laminae in the body's cut sides (the top and bottom ones flush with the
/// back and the underside).
const LAYERS: usize = 7;
/// The ridges' height map: its cell (m) and how far it reaches across (m).
const CELL: f32 = 0.003;
const REACH: f32 = 0.3;
/// How stiffly a block lies over what is under it (0 drapes, 1 rests flat
/// on its highest point).
const STIFF: f32 = 0.55;
/// The furrow lines' spacing across (m), how far they meander across (m),
/// and the spacing of the cross breaks along each ridge (m), each from the
/// least to the most.
const SPACING: [f32; 2] = [0.05, 0.075];
const MEANDER: f32 = 0.022;
const SEGMENT: [f32; 2] = [0.07, 0.21];
/// The furrows' widths (m): the long furrows between the ridges and the
/// cross breaks along them, each from its narrowest to its widest.
const FURROW: [f32; 2] = [0.004, 0.017];
const BREAK: [f32; 2] = [0.003, 0.008];
/// How far a block may overhang the long edges (m).
const OVERHANG: f32 = 0.008;
/// The rings of each block's top, as shares of the way out.
const RINGS: [f32; 3] = [0.5, 0.84, 1.0];

/// The paints, by part.
const UNDER: usize = 0;
const INNER: usize = 1;
const SIDE: usize = 2;
const EDGE: usize = 3;
const TAN: usize = 4;
const GREY: usize = 5;
const ASH: usize = 6;
const DUN: usize = 7;
const MOSS: usize = 8;
const TONES: usize = 9;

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

/// The paint of each part of the chunk (index: [`UNDER`] ... [`MOSS`]).
fn surfaces(seed: u32) -> [Surface; TONES] {
    let oak = presets::BARK_OAK.seed(seed);
    // Dry crackle: the plated pattern at a few millimetres (a cell `cell`
    // uv across, `stretch` times as long along the grain, the uv in units
    // of `scale` m), narrow cracks `depth` deep, no peeling strips, the fine
    // grain at half strength (just under the far detail's switch).
    let crackle = |a, b, c, scale: f32, cell: f32, stretch: f32, depth: f32| {
        paint(oak.variant(1), a, b, c)
            .number(1, depth)
            .number(2, 0.39)
            .number(3, ((cell - 0.02) / 0.98).clamp(0.0, 1.0))
            .number(4, ((stretch - 0.5) / 3.5).clamp(0.0, 1.0))
            .number(5, 0.0)
            .number(6, 0.0)
            .number(7, 0.498)
            .scale(scale)
    };
    // Rough fibrous bark: the furrowed pattern at a few millimetres (`cells`
    // furrows per uv across, each `stretch` times as long along the grain),
    // short meandering furrows `depth` deep.
    let furrow = |a, b, c, scale: f32, cells: f32, stretch: f32, depth: f32| {
        paint(oak.variant(0), a, b, c)
            .number(1, depth)
            .number(2, ((cells - 1.0) / 49.0).clamp(0.0, 1.0))
            .number(4, ((stretch - 0.5) / 3.5).clamp(0.0, 1.0))
            .number(5, 0.0)
            .number(6, 0.0)
            .number(7, 0.498)
            .scale(scale)
    };
    // Fibrous strands along the layers (the fibrous variant, `scale` m a uv
    // unit), `depth` deep.
    let fibres = |a, b, c, scale: f32, depth: f32| {
        paint(oak.variant(4), a, b, c)
            .number(1, depth)
            .number(2, 0.6)
            .number(5, 0.0)
            .number(6, 0.0)
            .scale(scale)
    };
    [
        // The furrows' floors: dark brown fibres, warm tan in places
        // (colour C).
        furrow(
            [52, 42, 34],
            [26, 21, 17],
            [72, 58, 46],
            0.06,
            30.0,
            4.0,
            0.4,
        ),
        // The underside: light inner bark, fine fibres along the length.
        paint(oak.variant(4), [132, 108, 86], [92, 74, 58], [148, 122, 96])
            .number(1, 0.4)
            .number(2, 0.7)
            .number(5, 0.0)
            .number(6, 0.0)
            .scale(0.04),
        // The body's cut sides and the broken end: fibrous laminae,
        // tan-brown.
        fibres([114, 90, 70], [62, 48, 38], [134, 108, 84], 0.05, 0.6),
        // The blocks' sides: tan-brown fibres along the layers.
        fibres([116, 94, 74], [72, 58, 46], [132, 106, 82], 0.03, 0.5),
        // The blocks' faces: tan-brown crackle under the crust.
        crackle(
            [120, 100, 82],
            [98, 82, 66],
            [110, 92, 76],
            0.1,
            0.035,
            2.0,
            0.15,
        ),
        // The crust's scales: weathered grey, pale ash grey and grey-brown,
        // rough with short meandering fissures (colour C a neighbouring
        // tone, so its scales differ).
        furrow(
            [120, 114, 106],
            [78, 72, 66],
            [108, 102, 94],
            0.05,
            26.0,
            1.6,
            0.35,
        ),
        furrow(
            [140, 134, 124],
            [94, 88, 80],
            [128, 122, 112],
            0.05,
            26.0,
            1.6,
            0.35,
        ),
        furrow(
            [126, 112, 98],
            [84, 74, 64],
            [114, 102, 90],
            0.05,
            26.0,
            1.6,
            0.35,
        ),
        // Moss: dull olive tufts.
        crackle(
            [76, 80, 48],
            [48, 52, 30],
            [88, 92, 56],
            0.04,
            0.05,
            1.0,
            0.6,
        ),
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

/// A seeded number in [0, 1) from a hash.
fn unit(x: u32) -> f32 {
    (hash(x) >> 8) as f32 / (1u32 << 24) as f32
}

/// A broken outline's notch from a spoke's hash: now and then a bite out of
/// the edge (a share of the reach kept).
fn notch(h: u32) -> f32 {
    let x = unit(h ^ 0x6a09_e667);
    if x < 0.06 { 0.76 + 3.0 * x } else { 1.0 }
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

/// The spine: the chunk's mid line along its length, in the x-y plane.
struct Spine {
    p: Vec<[f32; 2]>,
    a: Vec<f32>,
}

impl Spine {
    fn new(seed: u32) -> Self {
        // The slope falls slowly and unevenly: a slow wobble along the
        // length so the back is not a regular curve.
        let slope = |s: f32| {
            (RISE + (FALL - RISE) * s.powf(BEND) + 3.0 * wave(s * 2.4, 0.4, seed + 3)).to_radians()
        };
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
    /// far end).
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

/// The chunk's body: where its back, underside and edges are.
struct Slab {
    spine: Spine,
    seed: u32,
}

impl Slab {
    fn thick(&self, s: f32) -> f32 {
        let s = s.clamp(0.0, 1.0);
        (THICK[0] + (THICK[1] - THICK[0]) * s.powf(0.8))
            * (1.0 + 0.1 * fbm2(s * 3.0, 0.2, self.seed + 5, 2, 2.0, 0.5))
    }

    /// Half its width at `s` before the torn edges: widest a little past the
    /// middle, narrowing to both broken ends.
    fn half(&self, s: f32) -> f32 {
        let s = s.clamp(0.0, 1.0);
        0.5 * WIDTH * (0.8 + 0.2 * (PI * s.powf(0.85)).sin())
    }

    /// The far (-z) and near (+z) edges at `s`: torn, in long waves and
    /// short teeth.
    fn edges(&self, s: f32) -> (f32, f32) {
        let h = self.half(s);
        let rag = |k: u32| {
            0.09 * fbm2(s * 5.0, 0.37 * k as f32, self.seed + k, 3, 2.0, 0.5)
                + 0.03 * wave(s * 36.0, 1.3 * k as f32, self.seed + 10 + k)
        };
        (-h * (1.0 + rag(1)), h * (1.0 + rag(2)))
    }

    /// The broken ends at `b` across (0 the far edge, 1 the near): where the
    /// low end starts and the far end stops (shares of the length). Both are
    /// broken across the grain; the low end is splintered: strands of the
    /// grain stand out of it unevenly.
    fn ends(&self, b: f32) -> (f32, f32) {
        let splinter = ((value2(b * 9.0, 0.9, self.seed + 25) - 0.45).max(0.0) / 0.55).powi(2);
        // Broken in steps across: whole bundles of layers snapped off at
        // different places.
        let steps = (value2(b * 6.0, 4.4, self.seed + 26) * 4.0).floor() / 4.0;
        let s0 = (0.02
            + 0.04 * (0.5 + 0.5 * fbm2(b * 3.0, 0.7, self.seed + 21, 3, 2.0, 0.5))
            + 0.03 * steps
            + 0.012 * value2(b * 30.0, 0.3, self.seed + 22)
            - 0.03 * splinter)
            .max(0.0);
        let s1 = 1.0
            - 0.04 * (0.5 + 0.5 * fbm2(b * 3.0, 1.9, self.seed + 23, 3, 2.0, 0.5))
            - 0.012 * value2(b * 30.0, 2.1, self.seed + 24);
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

    /// How far across `z` lies at `s`, squared (1 at the untorn edge).
    fn q2(&self, s: f32, z: f32) -> f32 {
        let q = (z / self.half(s)).clamp(-1.0, 1.0);
        q * q
    }

    /// The back's height off the spine (m): domed across, with broad
    /// ripples.
    fn top(&self, s: f32, z: f32) -> f32 {
        self.thick(s) * (0.5 - DOME * self.q2(s, z))
            + 0.006 * fbm2(s * LENGTH * 7.0, z * 7.0, self.seed + 30, 3, 2.0, 0.5)
    }

    /// The underside's height off the spine (m): nearly flat, rising a
    /// little to the long edges, fibres along the length.
    fn bottom(&self, s: f32, z: f32) -> f32 {
        self.thick(s) * (-0.5 + KEEL * self.q2(s, z))
            + 0.003 * fbm2(s * LENGTH * 9.0, z * 9.0, self.seed + 31, 2, 2.0, 0.5)
            + 0.0012 * wave(s * LENGTH * 4.0, z * 70.0, self.seed + 32)
    }

    /// The point at `s`, `z`, `h` m off the spine along its normal.
    fn at(&self, s: f32, z: f32, h: f32) -> [f32; 3] {
        let (c, a) = self.spine.at(s);
        [c[0] - a.sin() * h, c[1] + a.cos() * h, z]
    }

    /// The way the back faces at `s`, `z`.
    fn up(&self, s: f32, z: f32) -> [f32; 3] {
        let e = 0.004;
        let ds = e / LENGTH;
        let p = |s: f32, z: f32| self.at(s, z, self.top(s, z));
        let (p0, pz, ps) = (p(s, z), p(s, z + e), p(s + ds, z));
        let n = norm(cross(sub(pz, p0), sub(ps, p0)));
        if n[1] > 0.0 { n } else { [-n[0], -n[1], -n[2]] }
    }

    /// `u`, `z` (m along, m across) moved inside the body by `m` (m) from its
    /// ends and by `me` (m; under 0 standing out) from its long edges.
    fn inside(&self, u: f32, z: f32, m: f32, me: f32) -> (f32, f32) {
        let s = u / LENGTH;
        let (zf, zn) = self.edges(s);
        let z = z.clamp(zf + me, (zn - me).max(zf + me));
        let (s0, s1) = self.ends(((z - zf) / (zn - zf).max(1e-4)).clamp(0.0, 1.0));
        let s = s.clamp(s0 + m / LENGTH, (s1 - m / LENGTH).max(s0 + m / LENGTH));
        (s * LENGTH, z)
    }

    /// Whether `u`, `z` lies on the body with room `m` (m) to its ends and
    /// `me` to its long edges.
    fn holds(&self, u: f32, z: f32, m: f32, me: f32) -> bool {
        let (iu, iz) = self.inside(u, z, m, me);
        (iu - u).abs() < 1e-6 && (iz - z).abs() < 1e-6
    }
}

/// The ridges' height map: how high (m) the blocks laid so far stand over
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

/// The ridges' pattern: long furrow lines along the grain, each meandering
/// across as it goes and opening and pinching along its length, a ridge
/// between each two, cut into blocks by slanted cross breaks at uneven
/// spacing.
struct Ridges {
    /// Each furrow line's place across (m), from the far side.
    lines: Vec<f32>,
    /// Per ridge (between lines k and k + 1): its cross breaks' place along
    /// (m) and slant (m along per m across).
    breaks: Vec<Vec<(f32, f32)>>,
    seed: u32,
}

impl Ridges {
    fn new(seed: u32) -> Self {
        let mut rng = Rng(hash(seed ^ 0x27d4_eb2f));
        let mut lines = vec![-REACH];
        let mut z = -REACH;
        while z < REACH {
            z += rng.range(SPACING[0], SPACING[1]);
            lines.push(z);
        }
        let breaks = (1..lines.len())
            .map(|_| {
                let mut b = Vec::new();
                let mut u = -rng.range(0.0, SEGMENT[1]);
                while u < LENGTH + SEGMENT[1] {
                    b.push((u, rng.range(-0.8, 0.8)));
                    u += rng.range(SEGMENT[0], SEGMENT[1]);
                }
                b.push((u, rng.range(-0.8, 0.8)));
                b
            })
            .collect();
        Self {
            lines,
            breaks,
            seed,
        }
    }

    /// Furrow line `k`'s place across at `u`.
    fn line(&self, k: usize, u: f32) -> f32 {
        self.lines[k]
            + MEANDER * fbm2(u * 3.2, k as f32 * 1.73, self.seed + 60, 3, 2.0, 0.5)
            + 0.003 * wave(u * 30.0, k as f32 * 2.9, self.seed + 62)
    }

    /// The ridge `u`, `z` lies on, and the furrow lines either side of it.
    fn ridge(&self, u: f32, z: f32) -> (usize, f32, f32) {
        let n = self.lines.len();
        let mut k = 0;
        while k + 2 < n && z >= self.line(k + 1, u) {
            k += 1;
        }
        (k, self.line(k, u), self.line(k + 1, u))
    }

    /// The block of ridge `k` that `u` lies in, `dz` off the ridge's middle,
    /// and the cross breaks either side of it.
    fn segment(&self, k: usize, u: f32, dz: f32) -> (usize, f32, f32) {
        let b = &self.breaks[k];
        let at = |j: usize| b[j].0 + b[j].1 * dz;
        let mut j = 0;
        while j + 2 < b.len() && u >= at(j + 1) {
            j += 1;
        }
        (j, at(j), at(j + 1))
    }

    /// The block `u`, `z` lies in.
    fn owner(&self, u: f32, z: f32) -> usize {
        let (k, a, b) = self.ridge(u, z);
        k * 64 + self.segment(k, u, z - 0.5 * (a + b)).0
    }

    /// Furrow line `k`'s width at `u` (m): opening and pinching along it.
    fn furrow_width(&self, k: usize, u: f32) -> f32 {
        let n = (0.5 + 0.5 * fbm2(u * 6.0, k as f32 * 3.7, self.seed + 64, 2, 2.0, 0.5))
            .clamp(0.0, 1.0);
        FURROW[0] + (FURROW[1] - FURROW[0]) * n
    }

    /// Cross break `j` of ridge `k`'s width (m).
    fn break_width(&self, k: usize, j: usize) -> f32 {
        let h = unit(self.seed ^ (k as u32).wrapping_mul(977).wrapping_add(j as u32 * 31));
        BREAK[0] + (BREAK[1] - BREAK[0]) * h
    }

    /// Whether `u`, `z` lies on block `id` clear of the furrows round it:
    /// half a furrow's width from the lines either side, half a cross
    /// break's from the breaks along.
    fn solid(&self, u: f32, z: f32, id: usize) -> bool {
        let (k, a, b) = self.ridge(u, z);
        let mid = 0.5 * (a + b);
        let (j, ua, ub) = self.segment(k, u, z - mid);
        if k * 64 + j != id {
            return false;
        }
        let across =
            (z - a - 0.5 * self.furrow_width(k, u)).min(b - z - 0.5 * self.furrow_width(k + 1, u));
        let slant = |j: usize| 1.0 / (1.0 + self.breaks[k][j].1 * self.breaks[k][j].1).sqrt();
        let along = ((u - ua) * slant(j) - 0.5 * self.break_width(k, j))
            .min((ub - u) * slant(j + 1) - 0.5 * self.break_width(k, j + 1));
        across > 0.0 && along > 0.0
    }

    /// Whether `u`, `z` lies in a furrow or a cross break.
    fn furrow(&self, u: f32, z: f32) -> bool {
        !self.solid(u, z, self.owner(u, z))
    }

    /// Every block's id and a point well inside it on the chunk (blocks off
    /// the chunk left out).
    fn cells(&self, slab: &Slab) -> Vec<(usize, [f32; 2])> {
        let mut out = Vec::new();
        for (k, b) in self.breaks.iter().enumerate() {
            for j in 0..b.len() - 1 {
                let id = k * 64 + j;
                let u = 0.5 * (b[j].0 + b[j + 1].0);
                let z = 0.5 * (self.line(k, u) + self.line(k + 1, u));
                let (u, z) = slab.inside(u, z, 0.025, 0.012);
                // Near the chunk's ends and edges the block's middle may lie
                // off it: walk along the ridge to a point that is its own.
                let found = [0.0f32, 0.02, -0.02, 0.04, -0.04, 0.06, -0.06]
                    .iter()
                    .map(|d| (u + d, z))
                    .find(|(u, z)| self.solid(*u, *z, id) && slab.holds(*u, *z, 0.02, 0.0));
                if let Some((u, z)) = found {
                    out.push((id, [u, z]));
                }
            }
        }
        out
    }
}

/// One block of a ridge: its centre (m along, m across), its reach (m) per
/// spoke round it, its thickness, paint, lift and seed.
struct Block {
    c: [f32; 2],
    layer: usize,
    reach: Vec<f32>,
    thick: f32,
    tone: usize,
    curl: f32,
    curl_at: f32,
    seed: u32,
}

impl Block {
    fn spokes(&self) -> usize {
        self.reach.len()
    }

    /// Its reach at angle `t`, between the spokes.
    fn reach_at(&self, t: f32) -> f32 {
        let n = self.spokes();
        let x = t.rem_euclid(TAU) / TAU * n as f32;
        let i = (x.floor() as usize) % n;
        let f = x - x.floor();
        self.reach[i] + (self.reach[(i + 1) % n] - self.reach[i]) * f
    }

    /// The point `rho` of the way out along spoke `k`.
    fn spot(&self, rho: f32, k: usize) -> (f32, f32) {
        let t = k as f32 / self.spokes() as f32 * TAU;
        let r = rho * self.reach[k];
        (self.c[0] + r * t.cos(), self.c[1] + r * t.sin())
    }

    /// How far out (1 its outline) and at what angle `u`, `z` lies.
    fn local(&self, u: f32, z: f32) -> (f32, f32) {
        let (du, dz) = (u - self.c[0], z - self.c[1]);
        let t = dz.atan2(du);
        ((du * du + dz * dz).sqrt() / self.reach_at(t).max(1e-4), t)
    }

    /// Its thickness `rho` of the way out: a rounded block, highest in its
    /// middle, rounding off at its edge.
    fn body(&self, rho: f32) -> f32 {
        let r2 = rho * rho;
        self.thick * (1.15 - 0.15 * r2 - 0.5 * r2 * r2)
    }

    /// How far it lifts off what is under it `rho` of the way out at angle
    /// `t`: one end standing up a little.
    fn lift(&self, rho: f32, t: f32) -> f32 {
        let l = (t - self.curl_at).cos().max(0.0);
        self.curl * rho * rho * rho * l * l
    }
}

/// Lay `f` on the chunk: its face into `top`, its edge into `side`, and
/// raise the height map under it.
fn lay(slab: &Slab, hm: &mut Heights, f: &Block, top: &mut Sub, side: &mut Sub) {
    let n = f.spokes();
    // Every corner on the back: the centre, then ring by ring.
    let mut spots = vec![(f.c[0], f.c[1])];
    for rho in RINGS {
        for k in 0..n {
            let (u, z) = f.spot(rho, k);
            spots.push(slab.inside(u, z, 0.004, -OVERHANG));
        }
    }
    let under: Vec<f32> = spots.iter().map(|(u, z)| hm.get(*u, *z)).collect();
    let most = under.iter().fold(0.0f32, |m, h| m.max(*h));
    // The crust's scales are rougher than the blocks under them.
    let grain = 0.0006 + 0.0002 * f.layer.min(3) as f32;
    let rough = |u: f32, z: f32| grain * wave(u * 220.0, z * 220.0, f.seed + 7);
    let off = [unit(f.seed) * 7.0, unit(f.seed ^ 0x51) * 5.0];
    let ring_of = |i: usize| -> (f32, f32) {
        if i == 0 {
            (0.0, 0.0)
        } else {
            (RINGS[(i - 1) / n], ((i - 1) % n) as f32 / n as f32 * TAU)
        }
    };
    let mut ids = Vec::with_capacity(spots.len());
    let mut lows = Vec::with_capacity(spots.len());
    for (i, ((u, z), h)) in spots.iter().zip(&under).enumerate() {
        let (rho, t) = ring_of(i);
        let s = u / LENGTH;
        let lift = f.lift(rho, t);
        let base = slab.top(s, *z) + h + (most - h) * STIFF + lift;
        lows.push(slab.top(s, *z) + h + lift);
        ids.push(top.v(
            slab.at(s, *z, base + f.body(rho) + rough(*u, *z)),
            [z + off[0], u + off[1]],
        ));
    }
    let out = slab.up(f.c[0] / LENGTH, f.c[1]);
    for k in 0..n {
        let k1 = (k + 1) % n;
        top.tri(ids[0], ids[1 + k], ids[1 + k1], out);
        for r in 0..RINGS.len() - 1 {
            let (i0, i1) = (1 + r * n, 1 + (r + 1) * n);
            top.quad(ids[i0 + k], ids[i1 + k], ids[i1 + k1], ids[i0 + k1], out);
        }
    }
    // The edge: from the outline down to what the block rests on (a lifted
    // end stands off it, so the edge shows a gap below).
    let centre = top.p[ids[0] as usize];
    let edge = 1 + (RINGS.len() - 1) * n;
    let (mut ring, mut along) = (Vec::with_capacity(n + 1), 0.0f32);
    for k in 0..=n {
        let i = edge + k % n;
        let (u, z) = spots[i];
        let s = u / LENGTH;
        let hi = top.p[ids[i] as usize];
        let lo = slab.at(s, z, lows[i] - 0.0008);
        if k > 0 {
            let prev: [f32; 3] = top.p[ids[edge + (k - 1) % n] as usize];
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
    // Raise the height map under the block.
    let span = f.reach.iter().fold(0.0f32, |m, r| m.max(*r)) * 1.05;
    let (i0, i1) = (
        ((f.c[0] - span) / CELL).floor().max(0.0) as usize,
        (((f.c[0] + span) / CELL).ceil().max(0.0) as usize).min(hm.nu - 1),
    );
    let (j0, j1) = (
        ((f.c[1] - span + REACH) / CELL).floor().max(0.0) as usize,
        (((f.c[1] + span + REACH) / CELL).ceil().max(0.0) as usize).min(hm.nz - 1),
    );
    for j in j0..=j1 {
        for i in i0..=i1 {
            let (u, z) = (i as f32 * CELL, j as f32 * CELL - REACH);
            let (rho, t) = f.local(u, z);
            if rho <= 1.0 {
                let at = j * hm.nu + i;
                let h = hm.h[at];
                hm.h[at] = h.max(h + (most - h) * STIFF + f.body(rho) + f.lift(rho, t));
            }
        }
    }
}

/// A block of its own centred at `c` lying inside `under` (out to `room` of
/// its reach): about `a` along the grain and `b` across (m, half sizes),
/// squarish and broken; its reach per spoke, or none if it hardly fits.
fn nested(
    under: &Block,
    c: [f32; 2],
    a: f32,
    b: f32,
    room: f32,
    n: usize,
    fs: u32,
) -> Option<Vec<f32>> {
    if under.local(c[0], c[1]).0 > room * 0.85 {
        return None;
    }
    let mut reach = Vec::with_capacity(n);
    for k in 0..n {
        let t = k as f32 / n as f32 * TAU;
        let (ct, st) = (t.cos(), t.sin());
        let lobe = 1.0
            + 0.12 * wave(ct * 1.7 + 4.0, st * 1.7, fs)
            + 0.05 * wave(ct * 9.0 + 1.0, st * 9.0, fs + 2);
        // A rounded rectangle (a superellipse), not an ellipse: the crust
        // breaks into blocks.
        let (ca, sa) = ((ct / a).abs().powf(3.2), (st / b).abs().powf(3.2));
        let own = (ca + sa).powf(-1.0 / 3.2).min(a.max(b)) * lobe;
        let fits = |r: f32| under.local(c[0] + r * ct, c[1] + r * st).0 < room;
        let mut lo = own;
        if !fits(own) {
            let (mut l, mut h, mut r) = (0.0f32, own, 0.0f32);
            while r < own {
                if !fits(r) {
                    h = r;
                    break;
                }
                l = r;
                r += 0.002;
            }
            for _ in 0..4 {
                let mid = 0.5 * (l + h);
                if fits(mid) {
                    l = mid;
                } else {
                    h = mid;
                }
            }
            lo = l;
        }
        let h = hash(fs ^ (k as u32).wrapping_mul(0x85eb_ca6b));
        reach.push((lo * notch(h) - 0.003 * unit(h)).max(0.0));
    }
    let mean = reach.iter().sum::<f32>() / n as f32;
    (mean > 0.005).then_some(reach)
}

/// The ridges, each a stack of blocks, in the order they are laid.
fn ridges(slab: &Slab, seed: u32, density: f32) -> Vec<Block> {
    let pattern = Ridges::new(seed);
    let mut rng = Rng(hash(seed ^ 0x5bd1_e995));
    let spokes = |base: f32| ((base * density.sqrt()).round() as usize).clamp(8, 72);
    let mut out = Vec::new();
    for (id, m) in pattern.cells(slab) {
        // The base block: out along each spoke to the furrow (or the
        // chunk's end, or past its long edges by the overhang).
        let n = spokes(48.0);
        let mut reach = Vec::with_capacity(n);
        let inside = |u: f32, z: f32| pattern.solid(u, z, id) && slab.holds(u, z, 0.004, -OVERHANG);
        for k in 0..n {
            let t = k as f32 / n as f32 * TAU;
            let (dc, ds) = (t.cos(), t.sin());
            let (mut lo, mut hi) = (0.0f32, 0.0f32);
            let mut r = 0.002;
            while r < 0.3 {
                if !inside(m[0] + r * dc, m[1] + r * ds) {
                    hi = r;
                    break;
                }
                lo = r;
                r += 0.003;
            }
            if hi == 0.0 {
                hi = lo;
            }
            for _ in 0..4 {
                let mid = 0.5 * (lo + hi);
                if inside(m[0] + mid * dc, m[1] + mid * ds) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            // Broken: short bites along the outline.
            let h = hash(seed ^ (id as u32).wrapping_mul(977).wrapping_add(k as u32));
            reach.push((lo * notch(h) - 0.003 * unit(h)).max(0.0));
        }
        // Smooth spikes where a spoke slips along a furrow.
        let raw = reach.clone();
        for (k, r) in reach.iter_mut().enumerate() {
            let (a, b) = (raw[(k + n - 1) % n], raw[(k + 1) % n]);
            *r = r.min(a.max(b) * 1.25 + 0.003);
        }
        let mean = reach.iter().sum::<f32>() / n as f32;
        if mean < 0.011 {
            continue;
        }
        let big = (mean / 0.04).clamp(0.6, 1.6);
        let s = m[0] / LENGTH;
        // Weathering: the crust goes greyer on the crest of the back and
        // browner towards the long edges and the ends.
        let crest = (1.0 - (s - 0.5).abs() * 1.6).clamp(0.0, 1.0)
            * (1.0 - (m[1] / slab.half(s)).abs()).clamp(0.0, 1.0);
        let grey = 0.38 + 0.2 * crest;
        let pick_top = |x: f32| {
            if x < grey {
                GREY
            } else if x < grey + 0.16 {
                ASH
            } else if x < 0.9 {
                DUN
            } else {
                TAN
            }
        };
        let curl = |rng: &mut Rng, chance: f32, most: f32| {
            if rng.unit() < chance {
                rng.range(0.001, most)
            } else {
                0.0
            }
        };
        let (long, wide) = (
            0.5 * (reach[0] + reach[n / 2]),
            0.5 * (reach[n / 4] + reach[3 * n / 4]),
        );
        let base = Block {
            c: m,
            layer: 0,
            reach,
            thick: rng.range(0.01, 0.018) * big.sqrt(),
            tone: if rng.unit() < 0.8 { TAN } else { DUN },
            curl: curl(&mut rng, 0.2, 0.003),
            curl_at: rng.range(0.0, TAU),
            seed: hash(seed ^ (out.len() as u32).wrapping_mul(0x9e37_79b9)),
        };
        let mut stack = vec![base];
        // The block over it on most ridges: a little smaller, off to one
        // side, its own broken outline.
        if rng.unit() < 0.6 {
            let under = &stack[0];
            let n = spokes(32.0);
            let shrink = rng.range(0.9, 0.97);
            let side = rng.range(0.0, TAU);
            let lean = rng.range(0.06, 0.14);
            let fs = seed ^ (id as u32).wrapping_mul(131).wrapping_add(17);
            let reach = (0..n)
                .map(|k| {
                    let t = k as f32 / n as f32 * TAU;
                    let f = shrink
                        + lean * (t - side).cos()
                        + 0.08 * wave(t.cos() * 1.7 + 4.0, t.sin() * 1.7, fs)
                        + 0.04 * wave(t.cos() * 9.0 + 1.0, t.sin() * 9.0, fs + 2);
                    let h = hash(fs ^ (k as u32).wrapping_mul(0x85eb_ca6b));
                    (under.reach_at(t) * f.clamp(0.3, 0.96) * notch(h) - 0.003 * unit(h)).max(0.0)
                })
                .collect::<Vec<f32>>();
            let x = rng.unit();
            stack.push(Block {
                c: m,
                layer: 1,
                reach,
                thick: rng.range(0.005, 0.01),
                tone: if x < 0.3 {
                    TAN
                } else if x < 0.7 {
                    DUN
                } else {
                    GREY
                },
                curl: curl(&mut rng, 0.25, 0.003),
                curl_at: rng.range(0.0, TAU),
                seed: hash(fs ^ 0x51),
            });
        }
        // The crust: a run of scales of their own along the ridge (more on
        // a longer ridge), each weathered its own way, some with a chip of a
        // scale on it.
        let tops = ((long / 0.028).round() as usize + (rng.unit() < 0.5) as usize).clamp(2, 7);
        let floor = stack.len() - 1;
        for j in 0..tops {
            let fs = seed
                ^ (id as u32)
                    .wrapping_mul(131)
                    .wrapping_add(40 + j as u32 * 7);
            // Spread along the ridge, one after another.
            let along = (j as f32 + 0.5) / tops as f32 - 0.5;
            let c = [
                m[0] + (along * 1.5 + rng.range(-0.15, 0.15)) * long,
                m[1] + rng.range(-0.3, 0.3) * wide,
            ];
            let (a, b) = (
                long * rng.range(1.05, 1.4) / tops as f32,
                wide * rng.range(0.8, 1.05),
            );
            let Some(reach) = nested(&stack[floor], c, a, b, 0.96, spokes(24.0), fs) else {
                continue;
            };
            let top = Block {
                c,
                layer: 2,
                reach,
                thick: rng.range(0.004, 0.008),
                tone: pick_top(rng.unit()),
                curl: curl(&mut rng, 0.3, 0.003),
                curl_at: rng.range(0.0, TAU),
                seed: hash(fs ^ 0x51),
            };
            let chip = if rng.unit() < 0.25 {
                let cc = [
                    c[0] + rng.range(-0.25, 0.25) * a,
                    c[1] + rng.range(-0.25, 0.25) * b,
                ];
                let (ca, cb) = (a * rng.range(0.35, 0.55), b * rng.range(0.4, 0.65));
                nested(&top, cc, ca, cb, 0.9, spokes(16.0), fs ^ 0x77).map(|reach| Block {
                    c: cc,
                    layer: 3,
                    reach,
                    thick: rng.range(0.002, 0.004),
                    tone: pick_top(rng.unit()),
                    curl: 0.0,
                    curl_at: 0.0,
                    seed: hash(fs ^ 0x93),
                })
            } else {
                None
            };
            stack.push(top);
            stack.extend(chip);
        }
        out.extend(stack);
    }
    out
}

/// Moss tufts in the furrows: small clusters of bumps strung along a
/// furrow, most on the crest of the back.
fn moss(slab: &Slab, hm: &Heights, seed: u32, density: f32, out: &mut Sub) {
    let mut rng = Rng(hash(seed ^ 0x3c6e_f372));
    let pattern = Ridges::new(seed);
    let clusters = (40.0 * density.sqrt()).round() as usize;
    let mut placed = 0;
    let mut tries = 0;
    while placed < clusters && tries < clusters * 40 {
        tries += 1;
        let (u, z) = (rng.range(0.06, LENGTH - 0.06), rng.range(-REACH, REACH));
        if !slab.holds(u, z, 0.03, 0.03) {
            continue;
        }
        // In the furrows, mostly on the far half of the back.
        if !pattern.furrow(u, z) || (z > 0.04 && rng.unit() < 0.5) {
            continue;
        }
        placed += 1;
        let bumps = 5 + (rng.unit() * 6.0) as usize;
        for _ in 0..bumps {
            let (bu, bz) = (u + rng.range(-0.03, 0.03), z + rng.range(-0.005, 0.005));
            if !slab.holds(bu, bz, 0.01, 0.005) {
                continue;
            }
            let r = rng.range(0.003, 0.0065);
            let s = bu / LENGTH;
            let base = slab.top(s, bz) + hm.get(bu, bz);
            let up = slab.up(s, bz);
            let off = [rng.range(0.0, 3.0), rng.range(0.0, 3.0)];
            let c = out.v(slab.at(s, bz, base + r * 0.9), [bz + off[0], bu + off[1]]);
            let n = 7;
            let ring: Vec<u32> = (0..n)
                .map(|k| {
                    let t = k as f32 / n as f32 * TAU;
                    let rr = r * rng.range(0.7, 1.15);
                    let (pu, pz) = (bu + rr * t.cos(), bz + rr * t.sin());
                    let ps = pu / LENGTH;
                    let h = slab.top(ps, pz) + hm.get(pu, pz).max(hm.get(bu, bz) - 0.003);
                    out.v(slab.at(ps, pz, h + 0.0002), [pz + off[0], pu + off[1]])
                })
                .collect();
            for (k, a) in ring.iter().enumerate() {
                out.tri(c, *a, ring[(k + 1) % n], up);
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
    // The cut sides, once round: the far edge, the far end, the near edge,
    // the low end; each point with the way inwards on the grid.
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
    // between them (shares of the thickness from the underside). The broken
    // ends are splintered, the low end most: their layers step far in and
    // out.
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
        // At the broken ends (the low end most) the layers snapped off at
        // different lengths: each layer's edge stands well in or out of the
        // next, in broad steps.
        let end = (1.0 - s * 8.0).max(0.0) + 0.6 * (s * 8.0 - 7.0).max(0.0);
        let mut inset = [0.0f32; LAYERS + 2];
        for (l, d) in inset.iter_mut().enumerate().take(LAYERS).skip(2) {
            let broad = fbm2(
                along * 28.0,
                l as f32 * 1.7,
                slab.seed + 40 + l as u32,
                3,
                2.0,
                0.5,
            );
            let snap = wave(along * 16.0, l as f32 * 2.3, slab.seed + 60 + l as u32)
                + 0.35 * wave(along * 40.0, l as f32 * 1.1, slab.seed + 70 + l as u32);
            *d = (0.002 + 0.006 * broad) * (1.0 + end) + 0.026 * end * snap;
        }
        let mut level = [0.0f32; LAYERS + 1];
        for (l, f) in level.iter_mut().enumerate() {
            *f = if l == 0 || l == LAYERS {
                l as f32 / LAYERS as f32
            } else {
                l as f32 / LAYERS as f32
                    + 0.05 * fbm2(along * 12.0, l as f32 * 2.3, slab.seed + 50, 2, 2.0, 0.5)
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

/// The whole chunk at mesh density `density` (1: the High tier), seed
/// `seed`: its parts at the origin, the long axis on x, standing on y = 0.
pub fn piece(seed: u32, density: f32) -> Vec<Part> {
    let density = density.clamp(0.25, 2.0);
    let slab = Slab {
        spine: Spine::new(seed),
        seed,
    };
    let (na, nb) = (
        ((80.0 * density).round() as usize).max(24),
        ((32.0 * density).round() as usize).max(10),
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
    for f in ridges(&slab, seed, density) {
        let (mut top, mut side) = (Sub::default(), Sub::default());
        lay(&slab, &mut hm, &f, &mut top, &mut side);
        outs[f.tone].add(&top);
        outs[EDGE].add(&side);
    }
    {
        let mut tufts = Sub::default();
        moss(&slab, &hm, seed, density, &mut tufts);
        outs[MOSS].add(&tufts);
    }
    // Settle it on both ends: tip it about z until the lowest points of the
    // low end and of the far end lie level, then stand it on the floor,
    // centred.
    let bounds = |outs: &[Out]| {
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for v in outs.iter().flat_map(|o| o.mesh.vertices.iter()) {
            lo = std::array::from_fn(|k| lo[k].min(v[k]));
            hi = std::array::from_fn(|k| hi[k].max(v[k]));
        }
        (lo, hi)
    };
    // Each tip moves which points are lowest: tip again until it settles.
    for _ in 0..4 {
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
            lowest(&|x| x > hi[0] - 0.25 * span),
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

    /// The chunk builds within Evani.commons' object budget, every part with
    /// a uv per corner, sound indices and unit normals.
    #[test]
    fn the_chunk_builds_within_its_budget() {
        let parts = piece(SEED, 1.0);
        let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        println!("oak bark: {tris} triangles in {} parts", parts.len());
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

    /// It is a thick chunk lying along the floor: it rests on both ends, it
    /// stands a good deal thicker than a pine slab's shell, and it lies low
    /// (no arch).
    #[test]
    fn the_chunk_lies_thick_on_the_floor() {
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
        assert!(span > 0.8 && span < 1.0, "it is {span} m long");
        assert!(
            low(&|x| x < lo + 0.25 * span) < 0.004,
            "the low end rests on the floor"
        );
        assert!(
            low(&|x| x > hi - 0.25 * span) < 0.004,
            "the far end rests on the floor"
        );
        let top = vs.iter().fold(0.0f32, |t, v| t.max(v[1]));
        assert!(top > 0.12 && top < 0.26, "it stands {top} m");
        let under = low(&|x| (x - (lo + 0.5 * span)).abs() < 0.03);
        assert!(under < 0.03, "it lies low under its middle: {under}");
    }

    /// The ridges are long blocky ridges, not scattered discs: a few dozen,
    /// longer along the grain than across, most of them stacked in three or
    /// more blocks.
    #[test]
    fn the_ridges_are_long_and_stacked() {
        let slab = Slab {
            spine: Spine::new(SEED),
            seed: SEED,
        };
        let blocks = ridges(&slab, SEED, 1.0);
        let bases: Vec<&Block> = blocks.iter().filter(|f| f.layer == 0).collect();
        assert!((20..=120).contains(&bases.len()), "{} ridges", bases.len());
        assert!(
            blocks.len() as f32 > bases.len() as f32 * 2.8,
            "{} blocks",
            blocks.len()
        );
        // Along the grain (spokes near 0 and pi) a ridge reaches further than
        // across it (spokes near pi/2 and 3pi/2), on average.
        let (mut along, mut across) = (0.0, 0.0);
        for f in &bases {
            let n = f.spokes();
            along += f.reach[0] + f.reach[n / 2];
            across += f.reach[n / 4] + f.reach[3 * n / 4];
        }
        assert!(along > 1.4 * across, "along {along}, across {across}");
    }

    /// The same seed builds the same chunk; another seed another.
    #[test]
    fn the_chunk_follows_its_seed() {
        let (a, b, c) = (
            all(&piece(SEED, 1.0)),
            all(&piece(SEED, 1.0)),
            all(&piece(SEED + 1, 1.0)),
        );
        assert_eq!(a, b);
        assert_ne!(a, c);
    }
}
