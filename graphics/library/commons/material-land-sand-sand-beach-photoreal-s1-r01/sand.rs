//! Beach sand (Evani.commons column 151, photoreal, 2026-12-01): the
//! catalogue's `ground.sand.beach` ("Sand, beach": fine pale gold sand) shown
//! the way a studio shows a loose material, as a tipped heap on a floor, so a
//! studio shot, the Material library or a game shows the material at its
//! real scale. Adapted from the dark loam's heap (`soil.rs`, column 69) and
//! the fresh powder's (`snow.rs`, column 76); the shape, the slides and the
//! paint's grain are new.
//!
//! The heap is real geometry down to a millimetre. Its body is one surface:
//! a low broad mound on an oval foot with its top off centre, and spurs
//! running down from the top, each a tongue of sand with a long gentle side
//! and a short slip face. The whole of it is then let slide, as dry sand
//! does: wherever a slope stands steeper than the angle of repose (about 33
//! degrees) sand moves to the lower neighbour, over and over, so every slip
//! face comes to lie within a few degrees of that one angle under a crisp
//! crest, and the sand it shed lies in a soft fan at its foot. The foot thins to a ragged edge a grain
//! or two thick (never a feathered sheet). Loose grains are separate
//! pieces: a frill of coarse grains along the foot's line, where the
//! coarsest of a tipped sand always rolls to, thinning out over the floor;
//! bits of shell and coarse quartz half sunk in the slopes; and a few larger
//! shell fragments and small pebbles at the foot.
//!
//! The paint is the catalogue row itself ([`presets::GROUND_SAND_BEACH`], a
//! game that lists the `ground` recipe draws it the same) as the recipe's
//! drawn grain ([`surface`]: on sand, the cracks extra with clump over 0.8
//! draws the sand's own grains, a pattern in space that keeps its size on
//! every slope: fine grains of about a millimetre, each a tone of its own,
//! shade in the gaps between them, a few dark mineral grains, pale bits of
//! shell, and a rare glint), so everything under two millimetres comes from
//! the recipe and everything over it is geometry.
//!
//! [`heap`] is the whole heap at the origin, standing on y = 0.

use std::f32::consts::{PI, SQRT_2, TAU};

use evani_procedural::Part;
use evani_procedural::noise::{fbm, hash, perlin2, smoothstep};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

/// The heap's base radius (m) at the default size: the mean of its oval
/// foot's two half widths (longer along x, [`STRETCH`]).
pub const RADIUS: f32 = 0.25;
/// Its height (m): low and broad, a tipped and slumped heap.
pub const HEIGHT: f32 = 0.105;
/// How much longer the foot is along x than across it: the half widths are
/// `RADIUS * SQ` and `RADIUS / SQ`.
pub const STRETCH: f32 = 1.45;
/// The square root of [`STRETCH`].
const SQ: f32 = 1.204_159;
/// Where the top stands off the base's centre (m: x, z, on the foot drawn
/// round, before the stretch), so the near right side is the long one.
pub const PEAK: [f32; 2] = [-0.045, -0.025];
/// The share of the height the smooth mound stands to; the spurs stand on
/// it for the rest.
const MOUND: f32 = 0.74;
/// The seed the heap is scored at (column 151).
pub const SEED: u32 = 151;
/// The tangent of dry sand's angle of repose (about 33 degrees): the heap's
/// slopes slide towards it (none is left more than a few degrees steeper).
pub const REPOSE: f32 = 0.65;

/// How many paints the heap uses.
const TONES: usize = 4;

/// Which paint a part takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tone {
    /// The heap's body: the drawn grain.
    Body = 0,
    /// Loose grains of the sand's own colour.
    Grain = 1,
    /// Pale grains: bits of shell and clear quartz.
    Pale = 2,
    /// Dark mineral grains and small pebbles.
    Dark = 3,
}

/// The sand's own colour (sRGB bytes): a pale warm gold.
pub const SAND: [u8; 3] = [202, 171, 138];
/// Its pale grains: bits of shell and clear quartz.
pub const SHELL: [u8; 3] = [240, 226, 200];
/// Its dark grains: heavy minerals.
pub const MINERAL: [u8; 3] = [112, 90, 70];
/// The loose grains' colours: the sand's own a shade deeper (a grain alone
/// on the floor has no pale neighbours), pale shell and dark mineral.
const LOOSE: [[u8; 3]; 3] = [[198, 166, 130], [232, 218, 192], [142, 118, 96]];

/// The paint's fine grains per metre are sixteen times this (the recipe's
/// crack scale, at its top): grains of about a millimetre.
pub const GRAINS: f32 = 50.0;
/// How much the grains glint (the recipe's sparkle): little, dry beach sand
/// under a soft light shows a glint here and there.
pub const SPARKLE: f32 = 0.3;

/// A colour from sRGB bytes into colour `k` of `s`.
fn col(s: Surface, k: usize, c: [u8; 3]) -> Surface {
    s.set_colour(k, [srgb_to_linear(c[0]), srgb_to_linear(c[1]), srgb_to_linear(c[2])])
}

/// The beach sand as a paint for any mesh (a beach, a dune, a sand pit):
/// the catalogue's `ground.sand.beach` drawn as the ground recipe's grain
/// (the sand variant, the cracks extra with clump at 1, the crack scale at
/// its top), fully rough, without the row's stones and ripple bands, with
/// its sparkle. A game lists the `ground` recipe to draw it.
pub fn surface(seed: u32) -> Surface {
    let s = presets::GROUND_SAND_BEACH.seed(seed).extras(0x06).number(0, 1.0).number(1, 0.0).number(2, 0.0).number(3, 0.0).number(5, SPARKLE).number(6, 1.0).number(7, (GRAINS - 1.0) / 49.0);
    col(col(col(s, 0, MINERAL), 1, SHELL), 2, SAND)
}

/// One loose grain's paint: the row's sand in colour `c`, plain (a grain a
/// millimetre across carries no grains of its own).
fn plain(seed: u32, c: [u8; 3]) -> Surface {
    col(presets::GROUND_SAND_BEACH.seed(seed).extras(0).number(0, 1.0).number(1, 0.0).number(2, 0.0).number(3, 0.0).number(5, 0.0), 2, c)
}

/// The paint of each part (index = [`Tone`]).
fn surfaces(seed: u32) -> [Surface; TONES] {
    [surface(seed), plain(seed, LOOSE[0]), plain(seed, LOOSE[1]), plain(seed, LOOSE[2])]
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
    if dot(f, f) < 1e-26 {
        return;
    }
    let order = if dot(f, add(add(n[0], n[1]), n[2])) < 0.0 { [0, 2, 1] } else { [0, 1, 2] };
    for i in order {
        m.indices.push(m.vertices.len() as u32);
        m.vertices.push([p[i][0], p[i][1], p[i][2], n[i][0], n[i][1], n[i][2]]);
    }
}

/// The six corners of a small grain (unit) and its eight faces.
const BEAD: [[f32; 3]; 6] = [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]];
const BEAD_FACES: [[usize; 3]; 8] = [[0, 2, 4], [4, 2, 1], [1, 2, 5], [5, 2, 0], [4, 3, 0], [1, 3, 4], [5, 3, 1], [0, 3, 5]];
/// The twelve corners of a coarse grain (unit) and its twenty faces.
const LUMP: [[f32; 3]; 12] = [
    [-0.525_731, 0.850_651, 0.0],
    [0.525_731, 0.850_651, 0.0],
    [-0.525_731, -0.850_651, 0.0],
    [0.525_731, -0.850_651, 0.0],
    [0.0, -0.525_731, 0.850_651],
    [0.0, 0.525_731, 0.850_651],
    [0.0, -0.525_731, -0.850_651],
    [0.0, 0.525_731, -0.850_651],
    [0.850_651, 0.0, -0.525_731],
    [0.850_651, 0.0, 0.525_731],
    [-0.850_651, 0.0, -0.525_731],
    [-0.850_651, 0.0, 0.525_731],
];
const LUMP_FACES: [[usize; 3]; 20] = [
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

/// How far the base reaches from the top along the unit direction
/// (`eu`, `ev`), in metres at the default size.
fn reach(eu: f32, ev: f32) -> f32 {
    let ae = PEAK[0] * eu + PEAK[1] * ev;
    (-ae + (ae * ae + RADIUS * RADIUS - PEAK[0] * PEAK[0] - PEAK[1] * PEAK[1]).max(0.0).sqrt()).max(1e-4)
}

/// The heap's smooth profile over how far out a point is (0 the top, 1 the
/// base's rim), as a share of its height: a rounded top, a slope that
/// eases out to a short thin apron at the foot, falling away under the
/// floor past the rim.
fn profile(t: f32) -> f32 {
    if t >= 1.0 {
        return -0.35 * (t - 1.0);
    }
    let bell = 0.5 * (1.0 + (PI * t).cos());
    0.5 * bell + 0.5 * (1.0 - t).powf(1.2)
}

/// A spur: a tongue of sand running down the heap from near its top, with
/// a long gentle side and a short steep one that slides to a slip face.
#[derive(Debug, Clone, Copy)]
struct Spur {
    /// Where its crest starts (m: u, v) and the unit direction it runs in.
    from: [f32; 2],
    dir: [f32; 2],
    /// How long its crest is (m).
    len: f32,
    /// How high it lifts the sand (m).
    lift: f32,
    /// The half width of its gentle side (m).
    wide: f32,
    /// Which side of the crest slips: 1 its left (looking along it), -1
    /// its right.
    lee: f32,
}

/// The spurs at the default size: the heading each runs in off the top
/// (degrees from +x towards +z, the camera's side), where along the way to
/// the rim its crest starts and ends, its lift (m) and its gentle side's
/// half width (m). A long shoulder to the right, three broad lobes down
/// the front, two down the back.
const SPURS: [[f32; 5]; 6] = [
    [-8.0, 0.06, 0.86, 0.036, 0.12],
    [32.0, 0.14, 0.86, 0.04, 0.125],
    [70.0, 0.1, 0.8, 0.036, 0.115],
    [124.0, 0.16, 0.86, 0.034, 0.13],
    [200.0, 0.2, 0.84, 0.028, 0.12],
    [282.0, 0.18, 0.8, 0.03, 0.12],
];
/// The way the slip faces look (x, z; unit): away from the studio's key
/// light, so every crest reads as a lit side over a shaded one.
const LEE: [f32; 2] = [0.94, -0.34];

/// The body's grid step (m) at the default size: the sand slides between
/// its corners.
const CELL: f32 = 0.003;
/// How many times the sand is let slide.
const SLIDES: usize = 160;
/// The body's mesh step (m) at the default size and density.
const STEP: f32 = 0.0038;
/// The grid's half widths over the foot's.
const MARGIN: f32 = 1.16;
/// The height (m) of the rounded edge the sand ends in at its foot: a
/// grain or two.
const EDGE: f32 = 0.001;
/// How far a corner of the body's mesh moves sideways, as a share of the
/// mesh's step, so the corners don't line up in rows.
const SHUFFLE: f32 = 0.3;

/// The eight neighbours of a grid corner and how far off each is (steps).
const NEAR: [(i32, i32, f32); 8] = [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (1, 1, SQRT_2), (1, -1, SQRT_2), (-1, 1, SQRT_2), (-1, -1, SQRT_2)];

/// A seeded number in [-0.5, 0.5) for corner `q`, channel `c`.
fn jitter(seed: u32, q: usize, c: u32) -> f32 {
    let r = hash(seed ^ (q as u32).wrapping_mul(0x9e37_79b9) ^ c.wrapping_mul(0x85eb_ca6b));
    (r >> 8) as f32 / (1u32 << 24) as f32 - 0.5
}

/// Let the sand slide: wherever a corner stands more than the angle of
/// repose allows over a neighbour, a share of the excess moves down to it at
/// once, corner after corner across the grid, forwards on one pass and
/// backwards on the next (so a slide runs the whole way down in a pass or
/// two), [`SLIDES`] passes (the slopes end within a few degrees of rest).
/// `h` is the sand's height over the floor at each corner of an `nx` wide
/// grid of `cell` metres (under 0: no sand; the floor holds whatever slides
/// onto it).
fn slide(h: &mut [f32], nx: usize, cell: f32) {
    let nz = h.len() / nx.max(1);
    if nx < 3 || nz < 3 {
        return;
    }
    let inner = (nx - 2) * (nz - 2);
    for pass in 0..SLIDES {
        for step in 0..inner {
            let n = if pass % 2 == 0 { step } else { inner - 1 - step };
            let (i, j) = (1 + n % (nx - 2), 1 + n / (nx - 2));
            let q = j * nx + i;
            if h[q] <= 0.0 {
                continue;
            }
            for (di, dj, far) in NEAR {
                let p = (j as i32 + dj) as usize * nx + (i as i32 + di) as usize;
                let over = h[q] - h[p].max(0.0) - REPOSE * cell * far;
                if over > 0.0 {
                    h[q] -= over * 0.5;
                    h[p] = h[p].max(0.0) + over * 0.5;
                }
            }
        }
    }
}

/// The heap: its size, seed and its surface after the slides.
#[derive(Debug, Clone)]
struct Heap {
    /// Its size over the default.
    k: f32,
    seed: u32,
    /// The grid's width in corners, and its half widths (m, default size).
    nx: usize,
    half: [f32; 2],
    /// The sand's height at each corner (m, default size; under 0: none).
    h: Vec<f32>,
}

impl Heap {
    fn new(radius: f32, height: f32, seed: u32) -> Self {
        let k = (radius / RADIUS).max(1e-3);
        let hk = height / (HEIGHT * k);
        let half = [RADIUS * SQ * MARGIN, RADIUS / SQ * MARGIN];
        let nx = (2.0 * half[0] / CELL).round() as usize + 1;
        let nz = (2.0 * half[1] / CELL).round() as usize + 1;
        let mut heap = Self { k, seed, nx, half, h: Vec::new() };
        let at = |q: usize| (-half[0] + (q % nx) as f32 * CELL, -half[1] + (q / nx) as f32 * CELL);
        let mut h = heap.slid(nz, hk);
        // The foot: the thin apron breaks off in a ragged line and ends in
        // a rounded edge a grain or two high; low dimples over the rest.
        let s = seed;
        for (q, y) in h.iter_mut().enumerate() {
            let (u, v) = at(q);
            let rag = 0.0036 * (0.5 + 0.5 * perlin2(u * 30.0, v * 30.0, s ^ 0x61)) + 0.0036 * (0.5 + 0.5 * perlin2(u * 85.0 + 3.0, v * 85.0, s ^ 0x62));
            let whole = *y - rag * (1.0 - smoothstep(0.003, 0.02, *y));
            if whole > 0.0 {
                let dimples = 0.0011 * fbm(u * 55.0, v * 55.0, s ^ 0x63, 3, 2.0, 0.5) * smoothstep(0.0, 0.008, whole);
                *y = whole + EDGE * (1.0 - (-whole / EDGE).exp()) + dimples;
            } else {
                *y = whole.min(-0.0004);
            }
        }
        heap.h = h;
        heap
    }

    /// The tipped sand after it slid: its height at each corner of the grid
    /// (`nz` rows; m at the default size; under 0: none), before the foot
    /// is finished.
    fn slid(&self, nz: usize, hk: f32) -> Vec<f32> {
        let spurs = self.spurs();
        let mut h: Vec<f32> = (0..self.nx * nz).map(|q| self.tipped(-self.half[0] + (q % self.nx) as f32 * CELL, -self.half[1] + (q / self.nx) as f32 * CELL, hk, &spurs)).collect();
        slide(&mut h, self.nx, CELL);
        h
    }

    /// How far out (`u`, `v`) is: 0 at the top, 1 on the base's rim, more
    /// beyond; the rim wanders a little. The oval foot is drawn round first
    /// ([`STRETCH`]).
    fn out(&self, u: f32, v: f32) -> f32 {
        let s = self.seed;
        let wu = u + 0.035 * perlin2(u * 3.1 + 3.1, v * 3.1, s ^ 0x11) + 0.008 * perlin2(u * 11.0, v * 11.0 + 5.0, s ^ 0x13);
        let wv = v + 0.035 * perlin2(u * 3.1, v * 3.1 + 7.7, s ^ 0x12) + 0.008 * perlin2(u * 11.0 + 9.0, v * 11.0, s ^ 0x14);
        let (du, dv) = (wu / SQ - PEAK[0], wv * SQ - PEAK[1]);
        let d = (du * du + dv * dv).sqrt();
        if d < 1e-6 {
            return 0.0;
        }
        d / reach(du / d, dv / d)
    }

    /// The point `t` out from the top (0 the top, 1 the rim) at heading `a`
    /// (from +x towards +z): (u, v) in metres at the default size.
    fn spot_uv(a: f32, t: f32) -> (f32, f32) {
        let (ev, eu) = a.sin_cos();
        let d = t * reach(eu, ev);
        ((PEAK[0] + eu * d) * SQ, (PEAK[1] + ev * d) / SQ)
    }

    /// The same point in metres at the heap's size: (x, z).
    fn spot(&self, a: f32, t: f32) -> (f32, f32) {
        let (u, v) = Self::spot_uv(a, t);
        (u * self.k, v * self.k)
    }

    /// The heap's spurs for its seed: [`SPURS`], each turned, moved and
    /// sized a little its own way.
    fn spurs(&self) -> Vec<Spur> {
        let mut rng = Rng(hash(self.seed ^ 0x5b0c));
        SPURS
            .iter()
            .map(|&[heading, t0, t1, lift, wide]| {
                let a = (heading + rng.range(-9.0, 9.0)).to_radians();
                let (t0, t1) = (t0 + rng.range(-0.04, 0.04), t1 + rng.range(-0.05, 0.05));
                let (from, to) = (Self::spot_uv(a, t0), Self::spot_uv(a + rng.range(-0.2, 0.2), t1));
                let (du, dv) = (to.0 - from.0, to.1 - from.1);
                let len = (du * du + dv * dv).sqrt().max(1e-4);
                let dir = [du / len, dv / len];
                // The left normal of the crest is (-dir.v, dir.u).
                let lee = if -dir[1] * LEE[0] + dir[0] * LEE[1] > 0.0 { 1.0 } else { -1.0 };
                Spur { from: [from.0, from.1], dir, len, lift: lift * rng.range(0.82, 1.18), wide: wide * rng.range(0.85, 1.15), lee }
            })
            .collect()
    }

    /// How high spur `sp` lifts the sand at (`u`, `v`) (m): it rises out of
    /// the heap, runs level and ends in a rounded nose; across, a long
    /// gentle side and a short steep one, its crest wandering a little.
    fn spur(&self, sp: &Spur, u: f32, v: f32) -> f32 {
        let (x, y) = (u - sp.from[0], v - sp.from[1]);
        let along = (x * sp.dir[0] + y * sp.dir[1]) / sp.len;
        if !(-0.3..=1.2).contains(&along) {
            return 0.0;
        }
        let across = -x * sp.dir[1] + y * sp.dir[0] + 0.012 * perlin2(u * 8.0, v * 8.0, self.seed ^ 0x41);
        let wide = if across * sp.lee > 0.0 { sp.wide * 0.5 } else { sp.wide };
        let q = across / wide;
        if q.abs() >= 1.0 {
            return 0.0;
        }
        let e = 1.0 - q * q;
        sp.lift * (1.0 - 0.3 * along.clamp(0.0, 1.0)) * smoothstep(-0.3, 0.25, along) * (1.0 - smoothstep(0.72, 1.2, along)) * e * e
    }

    /// The tipped sand at (`u`, `v`) before it slides: its height over the
    /// floor (m at the default size; under 0: none). A spur pushes the foot
    /// out where it runs down to it, so the foot's line is lobed.
    fn tipped(&self, u: f32, v: f32, hk: f32, spurs: &[Spur]) -> f32 {
        let lift = spurs.iter().map(|sp| self.spur(sp, u, v)).fold(0.0f32, f32::max);
        let body = HEIGHT * MOUND * hk * profile(self.out(u, v) / (1.0 + 2.6 * lift));
        if body <= 0.0 {
            return body;
        }
        // Spurs and broad slumps, fading out as the layer thins.
        let thick = smoothstep(0.0, 0.03, body);
        let slumps = 0.006 * fbm(u * 5.5 + 1.7, v * 5.5 - 2.3, self.seed ^ 0x21, 3, 2.0, 0.5);
        body + (lift * hk + slumps) * thick
    }

    /// The surface's height at (x, z) in metres over the floor (under 0: no
    /// sand stands there).
    fn at(&self, x: f32, z: f32) -> f32 {
        let (fx, fz) = ((x / self.k + self.half[0]) / CELL, (z / self.k + self.half[1]) / CELL);
        let nz = self.h.len() / self.nx;
        if fx < 0.0 || fz < 0.0 || fx >= (self.nx - 1) as f32 || fz >= (nz - 1) as f32 {
            return -0.002 * self.k;
        }
        let (i, j) = (fx as usize, fz as usize);
        let (a, b) = (fx - i as f32, fz - j as f32);
        let q = j * self.nx + i;
        let low = self.h[q] * (1.0 - a) + self.h[q + 1] * a;
        let high = self.h[q + self.nx] * (1.0 - a) + self.h[q + self.nx + 1] * a;
        (low * (1.0 - b) + high * b) * self.k
    }

    /// How far out the sand's edge lies at heading `a` (the last point,
    /// looking in from beyond the rim, where sand stands).
    fn rim(&self, a: f32) -> f32 {
        let mut t = 1.3;
        while t > 0.5 {
            let (x, z) = self.spot(a, t);
            if self.at(x, z) > 0.0009 * self.k {
                break;
            }
            t -= 0.004;
        }
        t
    }

    /// The body: a grid over the heap and its foot, drawn wherever sand
    /// stands above the floor.
    fn surface(&self, density: f32, m: &mut Mesh) {
        let step = STEP * self.k / density.clamp(0.25, 2.0).sqrt();
        let half = [self.half[0] * self.k, self.half[1] * self.k];
        let nx = ((2.0 * half[0] / step).round() as usize).clamp(12, 420);
        let nz = ((2.0 * half[1] / step).round() as usize).clamp(12, 420);
        let (sx, sz) = (2.0 * half[0] / nx as f32, 2.0 * half[1] / nz as f32);
        let w = nx + 1;
        let s = self.seed ^ 0x6a17;
        let ps: Vec<[f32; 3]> = (0..w * (nz + 1))
            .map(|q| {
                let x = -half[0] + ((q % w) as f32 + SHUFFLE * jitter(s, q, 1)) * sx;
                let z = -half[1] + ((q / w) as f32 + SHUFFLE * jitter(s, q, 2)) * sz;
                [x, self.at(x, z), z]
            })
            .collect();
        // A corner's smooth normal, from its neighbours' heights.
        let smooth = |i: usize, j: usize| {
            let (i0, i1) = (i.saturating_sub(1), (i + 1).min(nx));
            let (j0, j1) = (j.saturating_sub(1), (j + 1).min(nz));
            let (a, b, c, d) = (ps[j * w + i0], ps[j * w + i1], ps[j0 * w + i], ps[j1 * w + i]);
            norm([-(b[1] - a[1]) / (b[0] - a[0]).max(1e-6), 1.0, -(d[1] - c[1]) / (d[2] - c[2]).max(1e-6)])
        };
        for j in 0..nz {
            for i in 0..nx {
                let (a, b, c, d) = (ps[j * w + i], ps[j * w + i + 1], ps[(j + 1) * w + i], ps[(j + 1) * w + i + 1]);
                if a[1].max(b[1]).max(c[1]).max(d[1]) <= 0.0 {
                    continue;
                }
                let (na, nb, nc, nd) = (smooth(i, j), smooth(i + 1, j), smooth(i, j + 1), smooth(i + 1, j + 1));
                // Split along the diagonal that bends less.
                if (a[1] - d[1]).abs() <= (b[1] - c[1]).abs() {
                    tri(m, [a, c, d], [na, nc, nd]);
                    tri(m, [a, d, b], [na, nd, nb]);
                } else {
                    tri(m, [a, c, b], [na, nc, nb]);
                    tri(m, [b, c, d], [nb, nc, nd]);
                }
            }
        }
    }

    /// One loose grain round `at` (x, z): `half` its half sizes (m), lying
    /// on the sand (sunk in it by the share `sunk` of its height) or flat on
    /// the floor; `fine` splits a coarse one's faces once (a shell
    /// fragment, a pebble).
    fn grain(&self, m: &mut Mesh, rng: &mut Rng, at: (f32, f32), half: [f32; 3], sunk: f32, fine: bool) {
        let (x, z) = at;
        let k = self.k;
        let ground = self.at(x, z);
        let cy = if ground <= 0.0006 * k { half[1] * 0.86 } else { ground + half[1] * (1.0 - 2.0 * sunk) };
        let (ys, yc) = rng.range(0.0, TAU).sin_cos();
        let (ts, tc) = rng.range(-0.45, 0.45).sin_cos();
        let o = rng.range(0.0, 40.0);
        let ls = hash(self.seed ^ (rng.unit() * 16_000_000.0) as u32);
        // A corner of the grain: out along `d`, uneven, turned, set down.
        let put = |d: [f32; 3]| {
            let r = 1.0 + 0.34 * perlin2(d[0] * 1.9 + o + d[1] * 2.3, d[2] * 1.9 - d[1] * 1.3, ls);
            let l = [d[0] * r * half[0], d[1] * r * half[1], d[2] * r * half[2]];
            let l = [l[0], l[1] * tc - l[2] * ts, l[1] * ts + l[2] * tc];
            let l = [l[0] * yc + l[2] * ys, l[1], l[2] * yc - l[0] * ys];
            [x + l[0], (cy + l[1]).max(0.000_15 * k), z + l[2]]
        };
        let c = [x, cy, z];
        // Rounded: every corner's normal points out of the grain.
        let face = |m: &mut Mesh, p: [[f32; 3]; 3]| tri(m, p, [norm(sub(p[0], c)), norm(sub(p[1], c)), norm(sub(p[2], c))]);
        if half[0].max(half[2]) < 0.0015 * k {
            let ps = BEAD.map(put);
            for f in BEAD_FACES {
                face(m, [ps[f[0]], ps[f[1]], ps[f[2]]]);
            }
        } else {
            let ps = LUMP.map(put);
            for f in LUMP_FACES {
                if fine {
                    let mid = |a: usize, b: usize| put(norm(add(LUMP[a], LUMP[b])));
                    let (ab, bc, ca) = (mid(f[0], f[1]), mid(f[1], f[2]), mid(f[2], f[0]));
                    face(m, [ps[f[0]], ab, ca]);
                    face(m, [ps[f[1]], bc, ab]);
                    face(m, [ps[f[2]], ca, bc]);
                    face(m, [ab, bc, ca]);
                } else {
                    face(m, [ps[f[0]], ps[f[1]], ps[f[2]]]);
                }
            }
        }
    }

    /// Which paint a loose grain takes: most the sand's own, many pale
    /// (shell, quartz), a few dark.
    fn pick(rng: &mut Rng, pale: f32) -> Tone {
        let p = rng.unit();
        if p < pale {
            Tone::Pale
        } else if p > 0.93 {
            Tone::Dark
        } else {
            Tone::Grain
        }
    }

    /// The loose grains: the frill of coarse grains along the foot's line,
    /// the grains that rolled out over the floor, the bits of shell and
    /// quartz on the slopes, and a few shell fragments and pebbles.
    fn grains(&self, density: f32, bins: &mut [Mesh; TONES]) {
        let k = self.k;
        let dens = density.clamp(0.25, 2.0);
        let mut rng = Rng(hash(self.seed ^ 0x5a4d));
        // The foot's line, heading by heading.
        let rims: Vec<f32> = (0..RIMS).map(|i| self.rim(i as f32 / RIMS as f32 * TAU)).collect();
        // The point `off` metres past the foot's line at heading `a` (under
        // 0: on the sand inside it).
        let past = |a: f32, off: f32| {
            let t = rims[((a / TAU * RIMS as f32) as usize).min(RIMS - 1)];
            let (x, z) = self.spot(a, t);
            let (bx, bz) = self.spot(a, t - 0.1);
            let l = ((x - bx) * (x - bx) + (z - bz) * (z - bz)).sqrt().max(1e-6);
            (x + (x - bx) / l * off, z + (z - bz) / l * off)
        };
        // The frill: coarse grains crowd the foot's line, two deep, in
        // groups with gaps between.
        let frill = (FRILL * dens).round() as usize;
        for _ in 0..frill {
            let a = rng.range(0.0, TAU);
            let crowd = 0.5 + 0.5 * perlin2(a.cos() * 7.0, a.sin() * 7.0, self.seed ^ 0x71);
            if rng.unit() > 0.45 + 0.55 * crowd {
                continue;
            }
            let (x, z) = past(a, k * (rng.range(-0.012, 0.006) + rng.range(-0.004, 0.004)));
            let size = k * (0.0007 + 0.0012 * rng.unit().powi(2));
            let half = [size * rng.range(0.8, 1.3), size * rng.range(0.6, 0.95), size * rng.range(0.8, 1.3)];
            let (tone, sunk) = (Self::pick(&mut rng, 0.42), rng.range(0.1, 0.4));
            self.grain(&mut bins[tone as usize], &mut rng, (x, z), half, sunk, false);
        }
        // The skirt: grains that rolled out over the floor, most of them
        // near, a few a hand's width off.
        let skirt = (SKIRT * dens).round() as usize;
        for _ in 0..skirt {
            let a = rng.range(0.0, TAU);
            let far = 0.004 - 0.016 * (1.0 - rng.unit()).max(1e-4).ln();
            let (x, z) = past(a, k * far.min(0.11));
            let size = k * (0.0005 + 0.0011 * rng.unit().powi(2));
            let half = [size * rng.range(0.8, 1.3), size * rng.range(0.6, 0.95), size * rng.range(0.8, 1.3)];
            let tone = Self::pick(&mut rng, 0.4);
            self.grain(&mut bins[tone as usize], &mut rng, (x, z), half, 0.0, false);
        }
        // Bits of shell and coarse quartz on the slopes, more of them low
        // down, each half sunk in the sand.
        let bits = (BITS * dens).round() as usize;
        for _ in 0..bits {
            let (x, z) = self.spot(rng.range(0.0, TAU), 0.12 + 0.84 * rng.unit().powf(0.55));
            if self.at(x, z) <= 0.002 * k {
                continue;
            }
            let size = k * (0.0008 + 0.0013 * rng.unit().powi(2));
            let half = [size * rng.range(0.8, 1.35), size * rng.range(0.5, 0.9), size * rng.range(0.8, 1.35)];
            let (tone, sunk) = (Self::pick(&mut rng, 0.62), rng.range(0.3, 0.55));
            self.grain(&mut bins[tone as usize], &mut rng, (x, z), half, sunk, false);
        }
        // A few shell fragments (flat, pale) and small pebbles at the foot
        // and low on the slopes.
        let big = (BIG * dens).round() as usize;
        for _ in 0..big {
            let (x, z) = past(rng.range(0.0, TAU), k * rng.range(-0.06, 0.03));
            let size = k * rng.range(0.0022, 0.0042);
            let shell = rng.unit() < 0.6;
            let flat = if shell { rng.range(0.28, 0.45) } else { rng.range(0.6, 0.85) };
            let half = [size * rng.range(0.85, 1.3), size * flat, size * rng.range(0.7, 1.1)];
            let tone = if shell {
                Tone::Pale
            } else if rng.unit() < 0.25 {
                Tone::Dark
            } else {
                Tone::Grain
            };
            let sunk = rng.range(0.15, 0.4);
            self.grain(&mut bins[tone as usize], &mut rng, (x, z), half, sunk, true);
        }
    }
}

/// How many headings the foot's line is found at.
const RIMS: usize = 1440;
/// How many grains stand in the frill at the default density, lie in the
/// skirt and on the slopes, and how many shell fragments and pebbles.
const FRILL: f32 = 4600.0;
const SKIRT: f32 = 950.0;
const BITS: f32 = 420.0;
const BIG: f32 = 30.0;

/// The heap of beach sand: `radius` at its base (m), `height` high, standing
/// on y = 0 with its base's centre at the origin. `density` thins the mesh
/// (1 = the default: about 3.8 mm between the body's corners, the whole heap
/// under 100,000 triangles; more goes over that).
pub fn heap(radius: f32, height: f32, seed: u32, density: f32) -> Vec<Part> {
    let h = Heap::new(radius, height, seed);
    let mut bins: [Mesh; TONES] = Default::default();
    h.surface(density, &mut bins[Tone::Body as usize]);
    h.grains(density, &mut bins);
    bins.into_iter().zip(surfaces(seed)).filter(|(m, _)| !m.indices.is_empty()).map(|(m, s)| Part::surfaced(m, s)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heap_is_whole_and_within_the_budget() {
        let parts = heap(RADIUS, HEIGHT, SEED, 1.0);
        assert_eq!(parts.len(), TONES, "every tone drawn");
        let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        println!("sand heap triangles: {tris}");
        for (p, name) in parts.iter().zip(["body", "grains", "pale", "dark"]) {
            println!("  {name}: {}", p.mesh.triangles());
        }
        assert!(tris > 50_000 && tris < 94_000, "triangles {tris}");
        for p in &parts {
            assert!(p.mesh.vertices.iter().all(|v| v.iter().all(|x| x.is_finite())));
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            assert!(p.mesh.vertices.iter().all(|v| v[1] < HEIGHT * 1.5 && v[0].abs() < RADIUS * 2.0 && v[2].abs() < RADIUS * 2.0), "inside its box");
        }
        // Nothing loose hangs under the floor.
        for p in &parts[1..] {
            assert!(p.mesh.vertices.iter().all(|v| v[1] > 0.0), "a grain under the floor");
        }
    }

    #[test]
    fn the_heap_peaks_and_runs_out_under_the_floor() {
        let h = Heap::new(RADIUS, HEIGHT, SEED);
        let top = h.h.iter().copied().fold(f32::MIN, f32::max);
        println!("sand heap top: {top}");
        assert!(top > HEIGHT * 0.75 && top < HEIGHT * 1.25, "top {top}");
        // Half way down every side the sand stands well above the floor.
        for q in 0..12 {
            let (x, z) = h.spot(q as f32 / 12.0 * TAU, 0.5);
            assert!(h.at(x, z) > 0.02, "side {q}: {}", h.at(x, z));
        }
        // Far past the rim nothing stands.
        for q in 0..24 {
            let (x, z) = h.spot(q as f32 / 24.0 * TAU, 1.6);
            assert!(h.at(x, z) < 0.0, "beyond {q}");
        }
    }

    #[test]
    fn no_slope_stands_steeper_than_the_angle_of_repose() {
        let heap = Heap::new(RADIUS, HEIGHT, SEED);
        let nz = heap.h.len() / heap.nx;
        let h = heap.slid(nz, 1.0);
        let (mut steepest, mut slips) = (0.0f32, 0usize);
        for j in 1..nz - 1 {
            for i in 1..heap.nx - 1 {
                let q = j * heap.nx + i;
                if h[q] <= 0.0 {
                    continue;
                }
                let mut s = 0.0f32;
                for (di, dj, far) in NEAR {
                    let p = (j as i32 + dj) as usize * heap.nx + (i as i32 + di) as usize;
                    s = s.max((h[q] - h[p].max(0.0)) / (CELL * far));
                }
                steepest = steepest.max(s);
                if s > REPOSE * 0.9 {
                    slips += 1;
                }
            }
        }
        println!("sand heap steepest slope: {steepest} (repose {REPOSE}), slip face corners: {slips}");
        // The slides stop a few degrees short of rest (37 degrees at most).
        assert!(steepest < REPOSE * 1.17, "a slope of {steepest} stands");
        assert!(slips > 300, "the spurs slid to slip faces: {slips}");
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
    fn the_paint_is_the_rows_sand_as_drawn_grain() {
        let s = surface(SEED);
        let c = s.colour(2);
        assert!((c[0] - srgb_to_linear(SAND[0])).abs() < 0.01, "the sand's own colour is the body's");
        assert!(s.colour(1)[0] > c[0] && s.colour(0)[0] < c[0], "pale shell over it, dark mineral under");
    }
}
