// evani-block material: material-sand-beach 50
// evani-block seed: sand::SEED
// evani-block heap: sand::heap(sand::RADIUS, sand::HEIGHT, seed, 1.0)
//! Beach sand (Evani.commons column 151, photoreal, 2026-12-01): the
//! catalogue's `ground.sand.beach` ("Sand, beach": fine pale gold sand) shown
//! the way a studio shows a loose material, as a tipped heap on a floor, so a
//! studio shot, the Material library or a game shows the material at its
//! real scale. Adapted from the dark loam's heap (`soil.rs`, column 69) and
//! the fresh powder's (`snow.rs`, column 76); the shape, the slides and the
//! paint's grain are new.
//!
//! The heap is real geometry down to a millimetre. Its body is one surface:
//! a low cone with its top left of the centre (round 2: a cone, not a dome,
//! so the outline falls in near straight lines from the top, a long way to
//! the right), on a foot whose line is drawn round the top heading by
//! heading ([`FOOT`]), cut by ridges and hollows that start near the top
//! and run right down to the foot, each ridge a long gentle side towards
//! the light and a short steep one away from it, and each pushing the foot
//! out into a lobe with a bay either side; and a second, low mound tipped
//! against its front right, with a hollow between the two. The whole of it
//! is then
//! let slide, as dry sand does: wherever a slope stands steeper than the
//! angle of repose (about 33 degrees) sand moves to the lower neighbour, over
//! and over, so every steep side comes to lie within a few degrees of that
//! one angle, and the crests are then eased (a soft crest, as poured sand
//! has). The foot breaks off in a ragged line a grain or two thick (never a
//! feathered sheet). Loose grains are separate pieces: angular chips of the
//! sand's own colour, most under a millimetre, the coarsest a millimetre and
//! a half, crowded in a band along the foot's line, where the coarsest of a
//! tipped sand always rolls to (thickest on the long side), thinning out
//! within two centimetres, a handful beyond, and a few on the slopes.
//!
//! The paint is the catalogue row itself ([`presets::GROUND_SAND_BEACH`], a
//! game that lists the `ground` recipe draws it the same) as the recipe's
//! drawn grain ([`surface`]: on sand, the cracks extra with clump over 0.8
//! draws the sand's own grains, a pattern in space that keeps its size on
//! every slope: fine grains of about a millimetre, each a tone of its own,
//! soft clumps a centimetre wide, a few dark mineral grains, pale bits of
//! shell, and a rare glint), so everything under a millimetre comes from
//! the recipe and everything over it is geometry.
//!
//! [`heap`] is the whole heap at the origin, standing on y = 0.

use std::f32::consts::{PI, SQRT_2, TAU};

use evani_procedural::Part;
use evani_procedural::noise::{fbm, hash, perlin2, smoothstep};
use evani_procedural::surface::{Surface, presets, srgb_to_linear};
use evani_render::mesh::Mesh;

/// The heap's base radius (m) at the default size: the mean of its foot's
/// two half widths (longer along x).
pub const RADIUS: f32 = 0.24;
/// Its height (m): low and broad, a tipped and slumped heap.
pub const HEIGHT: f32 = 0.102;
/// Where the top stands (m: x, z): left of the centre and a little back, so
/// the right side is the long one.
pub const TOP: [f32; 2] = [-0.029, -0.026];
/// The foot's line round the top at the default size: at each heading
/// (degrees from +x towards +z, the camera's side) how far out the foot
/// lies (m), before the ridges push it out and the bays pull it in. Long to
/// the right, full across the front right, cut back across the front left.
const FOOT: [[f32; 2]; 16] = [
    [0.0, 0.325],
    [23.0, 0.236],
    [41.0, 0.262],
    [54.0, 0.245],
    [67.0, 0.225],
    [80.0, 0.208],
    [94.0, 0.196],
    [111.0, 0.19],
    [130.0, 0.2],
    [148.0, 0.235],
    [183.0, 0.262],
    [215.0, 0.25],
    [250.0, 0.2],
    [290.0, 0.19],
    [325.0, 0.215],
    [345.0, 0.24],
];
/// The second mound, tipped against the cone's front right: its centre
/// (m: x, z), its radius (m) and its height (m).
const SECOND_AT: [f32; 2] = [0.1, 0.08];
const SECOND: f32 = 0.09;
const SECOND_HIGH: f32 = 0.04;
/// How softly the two run into each other in the hollow between (m).
const SADDLE: f32 = 0.01;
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
pub const SAND: [u8; 3] = [202, 174, 145];
/// Its pale grains: bits of shell and clear quartz.
pub const SHELL: [u8; 3] = [240, 226, 200];
/// Its dark grains: heavy minerals.
pub const MINERAL: [u8; 3] = [112, 90, 70];
/// The loose grains' colours: the sand's own a shade deeper (a grain alone
/// on the floor has no pale neighbours), and the few pale (shell) and dark
/// (mineral) ones, both toned towards the sand.
const LOOSE: [[u8; 3]; 3] = [[204, 176, 146], [224, 204, 176], [160, 134, 108]];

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

/// How far the foot lies from the top at heading `a` (radians from +x
/// towards +z), in metres at the default size: [`FOOT`], eased from each
/// heading to the next.
fn reach(a: f32) -> f32 {
    let deg = a.to_degrees().rem_euclid(360.0);
    let n = FOOT.len();
    for i in 0..n {
        let [h0, r0] = FOOT[i];
        let [h1, r1] = FOOT[(i + 1) % n];
        let h1 = if i + 1 == n { h1 + 360.0 } else { h1 };
        if deg >= h0 && deg < h1 {
            return r0 + (r1 - r0) * smoothstep(h0, h1, deg);
        }
    }
    FOOT[0][1]
}

/// The heap's profile over how far out a point is (0 the top, 1 the foot's
/// line), as a share of its height: a cone with a rounded top and sides
/// `full` (1: straight), ending on the floor at an angle (no apron),
/// falling away under the floor past the foot.
fn profile(t: f32, full: f32) -> f32 {
    if t >= 1.0 {
        return -0.9 * (t - 1.0);
    }
    1.0 - t.powf(full)
}

/// How full the cone's sides are at heading `a`: full round the left and
/// the front, a little hollow down the long fall to the right.
fn full(a: f32) -> f32 {
    let right = 0.5 + 0.5 * (a - 350.0f32.to_radians()).cos();
    1.32 - 0.5 * right * right
}

/// The ridges at the default size, each: the heading it runs down in off
/// the top (degrees from +x towards +z, the camera's side), how far it
/// pushes the sand out (a share of the way to the rim: its lobe at the
/// foot), the angles its gentle and its steep side take (degrees), how far
/// out it starts to stand (a share of the way to the rim) and how far its
/// heading turns on the way down (degrees). The long tail to the right,
/// five down the front round to the left shoulder, three down the back.
const RIDGES: [[f32; 6]; 9] = [
    [352.0, 0.14, 26.0, 12.0, 0.25, 6.0],
    [34.0, 0.18, 22.0, 10.0, 0.3, -8.0],
    [66.0, 0.2, 24.0, 10.0, 0.12, 6.0],
    [96.0, 0.19, 22.0, 10.0, 0.26, 8.0],
    [124.0, 0.18, 22.0, 10.0, 0.16, -7.0],
    [156.0, 0.19, 24.0, 11.0, 0.24, 6.0],
    [190.0, 0.16, 26.0, 12.0, 0.2, -5.0],
    [246.0, 0.18, 28.0, 12.0, 0.2, -6.0],
    [300.0, 0.15, 26.0, 12.0, 0.24, 8.0],
];
/// How far the sand is pulled in between two ridges (a share of the way to
/// the rim: the bays of the foot's line).
const BAY: f32 = 0.13;

/// A ridge of the heap for its seed (radians and shares).
#[derive(Debug, Clone, Copy)]
struct Ridge {
    heading: f32,
    out: f32,
    gentle: f32,
    steep: f32,
    start: f32,
    turn: f32,
}

/// The way the steep sides look (x, z; unit): away from the studio's key
/// light, so every crest reads as a lit side over a shaded one.
const LEE: [f32; 2] = [0.94, -0.34];

/// The body's grid step (m) at the default size: the sand slides between
/// its corners.
const CELL: f32 = 0.003;
/// How many times the sand is let slide.
const SLIDES: usize = 160;
/// How many times its crests are eased after the slides.
const EASES: usize = 5;
/// The body's mesh step (m) at the default size and density.
const STEP: f32 = 0.0031;
/// The grid's half widths (m) at the default size: the whole heap, its
/// lobes and its tail.
const HALF: [f32; 2] = [0.342, 0.27];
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

/// Ease the crests: each corner where sand stands moves a share of the way to
/// the mean of its four neighbours, [`EASES`] times, so a slip face's crest
/// and its foot are soft (poured dry sand keeps no knife edge).
fn ease(h: &mut [f32], nx: usize) {
    let nz = h.len() / nx.max(1);
    if nx < 3 || nz < 3 {
        return;
    }
    for _ in 0..EASES {
        let was = h.to_vec();
        for j in 1..nz - 1 {
            for i in 1..nx - 1 {
                let q = j * nx + i;
                if was[q] <= 0.0 {
                    continue;
                }
                let mean = 0.25 * (was[q - 1].max(0.0) + was[q + 1].max(0.0) + was[q - nx].max(0.0) + was[q + nx].max(0.0));
                h[q] = was[q] + 0.5 * (mean - was[q]);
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
        let half = HALF;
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
            let rag = 0.004 * (0.5 + 0.5 * perlin2(u * 34.0, v * 34.0, s ^ 0x61)) + 0.0045 * (0.5 + 0.5 * perlin2(u * 110.0 + 3.0, v * 110.0, s ^ 0x62));
            let whole = *y - rag * (1.0 - smoothstep(0.003, 0.016, *y));
            if whole > 0.0 {
                let dimples = 0.0009 * fbm(u * 55.0, v * 55.0, s ^ 0x63, 3, 2.0, 0.5) * smoothstep(0.0, 0.008, whole);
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
        let ridges = self.ridges();
        let mut h: Vec<f32> = (0..self.nx * nz).map(|q| self.tipped(-self.half[0] + (q % self.nx) as f32 * CELL, -self.half[1] + (q / self.nx) as f32 * CELL, hk, &ridges)).collect();
        slide(&mut h, self.nx, CELL);
        ease(&mut h, self.nx);
        h
    }

    /// (`u`, `v`) moved a little its own way, so no line of the heap is
    /// drawn with a compass.
    fn warp(&self, u: f32, v: f32) -> (f32, f32) {
        let s = self.seed;
        (
            u + 0.022 * perlin2(u * 3.1 + 3.1, v * 3.1, s ^ 0x11) + 0.007 * perlin2(u * 11.0, v * 11.0 + 5.0, s ^ 0x13),
            v + 0.022 * perlin2(u * 3.1, v * 3.1 + 7.7, s ^ 0x12) + 0.007 * perlin2(u * 11.0 + 9.0, v * 11.0, s ^ 0x14),
        )
    }

    /// Where the (warped) point (`wu`, `wv`) lies round the top: how far out
    /// (0 at the top, 1 on the foot's line, more beyond) and its heading
    /// (radians from +x towards +z).
    fn polar(wu: f32, wv: f32) -> (f32, f32) {
        let (du, dv) = (wu - TOP[0], wv - TOP[1]);
        let d = (du * du + dv * dv).sqrt();
        if d < 1e-6 {
            return (0.0, 0.0);
        }
        let a = dv.atan2(du);
        (d / reach(a), a)
    }

    /// The point `t` out from the top (0 the top, 1 the foot's line) at
    /// heading `a` (from +x towards +z): (u, v) in metres at the default
    /// size.
    fn spot_uv(a: f32, t: f32) -> (f32, f32) {
        let (ev, eu) = a.sin_cos();
        let d = t * reach(a);
        (TOP[0] + eu * d, TOP[1] + ev * d)
    }

    /// The same point in metres at the heap's size: (x, z).
    fn spot(&self, a: f32, t: f32) -> (f32, f32) {
        let (u, v) = Self::spot_uv(a, t);
        (u * self.k, v * self.k)
    }

    /// The heap's ridges for its seed: [`RIDGES`], each turned and sized a
    /// little its own way.
    fn ridges(&self) -> Vec<Ridge> {
        let mut rng = Rng(hash(self.seed ^ 0x5b0c));
        RIDGES
            .iter()
            .map(|&[heading, out, gentle, steep, start, turn]| Ridge {
                heading: (heading + rng.range(-5.0, 5.0)).to_radians(),
                out: out * rng.range(0.88, 1.12),
                gentle: (gentle * rng.range(0.9, 1.1)).to_radians(),
                steep: (steep * rng.range(0.9, 1.1)).to_radians(),
                start: start + rng.range(-0.03, 0.03),
                turn: (turn + rng.range(-3.0, 3.0)).to_radians(),
            })
            .collect()
    }

    /// How far the ridges push the sand out at heading `a`, `t` of the way
    /// to the rim (a share of that way; under 0 in a bay between two): each
    /// ridge has its gentle side towards the light and its steep side away
    /// from it ([`LEE`]), stands out more the further down it runs, and
    /// wanders a little.
    fn pushed(&self, ridges: &[Ridge], a: f32, t: f32, wander: f32) -> f32 {
        let mut push = 0.0f32;
        for r in ridges {
            let c = r.heading + r.turn * t.min(1.3) + wander;
            let d = (a - c + PI).rem_euclid(TAU) - PI;
            // The steep side is the one the lee lies on: turning that way
            // from the crest heads more nearly along [`LEE`].
            let (cs, cc) = c.sin_cos();
            let lee = if -cs * LEE[0] + cc * LEE[1] > 0.0 { 1.0 } else { -1.0 };
            let q = d / if d * lee > 0.0 { r.steep } else { r.gentle };
            if q.abs() >= 1.0 {
                continue;
            }
            let e = 1.0 - q * q;
            push = push.max(r.out * e * e * smoothstep(r.start, r.start + 0.34, t));
        }
        push - BAY * smoothstep(0.08, 0.5, t)
    }

    /// The tipped sand at (`u`, `v`) before it slides: its height over the
    /// floor (m at the default size; under 0: none). A ridge pushes the foot
    /// out where it runs down to it, and a bay pulls it in, so the foot's
    /// line is lobed; the second mound leans on the cone's front right.
    fn tipped(&self, u: f32, v: f32, hk: f32, ridges: &[Ridge]) -> f32 {
        let (wu, wv) = self.warp(u, v);
        let (t, a) = Self::polar(wu, wv);
        let wander = 0.16 * perlin2(u * 6.0 + 2.0, v * 6.0, self.seed ^ 0x41);
        let main = HEIGHT * profile(t / (1.0 + self.pushed(ridges, a, t, wander)), full(a));
        // The second mound: a low cone, its foot lobed its own way.
        let (su, sv) = ((wu - SECOND_AT[0]) / 1.08, (wv - SECOND_AT[1]) * 1.08);
        let lobed = SECOND * (1.0 + 0.16 * perlin2(u * 12.0 + 4.0, v * 12.0, self.seed ^ 0x31) + 0.1 * perlin2(u * 27.0, v * 27.0 + 6.0, self.seed ^ 0x32));
        let st = (su * su + sv * sv).sqrt() / lobed;
        let second = SECOND_HIGH * if st >= 1.0 { -0.9 * (st - 1.0) } else { 1.0 - st.powf(1.3) };
        // The higher of the two, run together softly where they meet.
        let d = main - second;
        let body = hk * 0.5 * (main + second + (d * d + SADDLE * SADDLE).sqrt());
        if body <= 0.0 {
            return body;
        }
        // Broad slumps, fading out as the layer thins.
        let slumps = 0.006 * fbm(u * 6.5 + 1.7, v * 6.5 - 2.3, self.seed ^ 0x21, 3, 2.0, 0.5);
        body + slumps * smoothstep(0.0, 0.03, body)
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
        let mut t = 1.6;
        while t > 0.4 {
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

    /// One loose grain round `at` (x, z): an angular chip `size` across (m)
    /// and `tall` high, three flat faces up to a corner near its middle, its
    /// base lying on the sand (sunk in it by the share `sunk` of its
    /// height) or flat on the floor.
    fn chip(&self, m: &mut Mesh, rng: &mut Rng, at: (f32, f32), size: f32, tall: f32, sunk: f32) {
        let (x, z) = at;
        let k = self.k;
        let turn = rng.range(0.0, TAU);
        let mut base = [[0.0f32; 3]; 3];
        for (i, b) in base.iter_mut().enumerate() {
            let a = turn + (i as f32 + rng.range(-0.2, 0.2)) * TAU / 3.0;
            let r = 0.5 * size * rng.range(0.75, 1.3);
            let (bx, bz) = (x + r * a.cos(), z + r * a.sin());
            *b = [bx, (self.at(bx, bz) - tall * sunk).max(0.000_1 * k), bz];
        }
        let lean = (rng.range(-0.1, 0.1) * size, rng.range(-0.1, 0.1) * size);
        let low = (base[0][1] + base[1][1] + base[2][1]) / 3.0;
        let top = [x + lean.0, low + tall, z + lean.1];
        let mid = [x, low, z];
        for i in 0..3 {
            let (a, b) = (base[i], base[(i + 1) % 3]);
            let n = norm(cross(sub(b, a), sub(top, a)));
            // Out of the chip, eased towards up (a worn chip's face).
            let n = if dot(n, sub(a, mid)) + dot(n, sub(b, mid)) < 0.0 { [-n[0], -n[1], -n[2]] } else { n };
            let n = norm([n[0], n[1] + 0.5, n[2]]);
            tri(m, [a, b, top], [n, n, n]);
        }
    }

    /// One lump of packed sand round `at` (x, z), where the heap's foot
    /// breaks up: a low rounded mound `size` across (m) and `tall` high,
    /// five uneven sides, standing on the sand or the floor, in the body's
    /// own paint.
    fn lump(&self, m: &mut Mesh, rng: &mut Rng, at: (f32, f32), size: f32, tall: f32) {
        let (x, z) = at;
        let k = self.k;
        let turn = rng.range(0.0, TAU);
        let mut rim = [[0.0f32; 3]; 5];
        let mut out = [[0.0f32; 3]; 5];
        for i in 0..5 {
            let a = turn + (i as f32 + rng.range(-0.25, 0.25)) * TAU / 5.0;
            let r = 0.5 * size * rng.range(0.65, 1.3);
            let (bx, bz) = (x + r * a.cos(), z + r * a.sin());
            rim[i] = [bx, self.at(bx, bz).max(0.000_1 * k), bz];
            out[i] = norm([a.cos(), 0.55, a.sin()]);
        }
        let low = rim.iter().map(|p| p[1]).sum::<f32>() / 5.0;
        let top = [x + rng.range(-0.12, 0.12) * size, low.max(self.at(x, z)) + tall, z + rng.range(-0.12, 0.12) * size];
        for i in 0..5 {
            let j = (i + 1) % 5;
            tri(m, [rim[i], rim[j], top], [out[i], out[j], [0.0, 1.0, 0.0]]);
        }
    }

    /// Which paint a loose grain takes: nearly all the sand's own, a few
    /// pale (shell, quartz), fewer dark.
    fn pick(rng: &mut Rng) -> Tone {
        let p = rng.unit();
        if p < 0.028 {
            Tone::Pale
        } else if p > 0.983 {
            Tone::Dark
        } else {
            Tone::Grain
        }
    }

    /// The loose grains: the band of coarse grains along the foot's line
    /// (thickest on the long side, front right), thinning out within two
    /// centimetres, a handful beyond, and a few on the slopes.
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
        // A chip's size (m): most under three quarters of a millimetre, the
        // coarsest a millimetre and a half.
        let size = |rng: &mut Rng| k * (0.000_6 + 0.000_9 * rng.unit().powf(2.2));
        // How crowded the foot's line is at heading `a`: in groups with
        // thinner stretches between, more where the long side's sand ran
        // out (front right).
        let crowded = |a: f32| {
            let crowd = 0.5 + 0.5 * perlin2(a.cos() * 9.0, a.sin() * 9.0, self.seed ^ 0x71);
            let side = 0.5 + 0.5 * (a - THICK.to_radians()).cos();
            (0.35 + 0.65 * crowd) * (0.5 + 0.5 * side * side)
        };
        // The foot breaks up: lumps of packed sand two to four millimetres
        // across stand on the foot's line and just off it, so the line is
        // never a clean edge.
        let lumps = (LUMPS * dens).round() as usize;
        for _ in 0..lumps {
            let a = rng.range(0.0, TAU);
            if rng.unit() > 0.4 + 0.6 * crowded(a) {
                continue;
            }
            let (x, z) = past(a, k * (rng.range(-0.003, 0.003) - 0.0022 * rng.unit().max(1e-4).ln()).min(0.014));
            let s = k * rng.range(0.0018, 0.0042);
            let tall = s * rng.range(0.16, 0.3);
            self.lump(&mut bins[Tone::Body as usize], &mut rng, (x, z), s, tall);
        }
        // The band: chips crowd the foot's line, on its last sand and just
        // off it.
        let band = (BAND * dens).round() as usize;
        for _ in 0..band {
            let a = rng.range(0.0, TAU);
            if rng.unit() > crowded(a) {
                continue;
            }
            // Most within a few millimetres of the line, the rest thinning
            // out over two centimetres.
            let off = if rng.unit() < 0.7 { rng.range(-0.004, 0.003) - 0.003 * rng.unit().max(1e-4).ln() } else { -0.008 * rng.unit().max(1e-4).ln() };
            let (x, z) = past(a, k * (off.min(0.03) + rng.range(-0.0015, 0.0015)));
            let s = size(&mut rng);
            let (tone, tall, sunk) = (Self::pick(&mut rng), s * rng.range(0.22, 0.4), rng.range(0.0, 0.2));
            self.chip(&mut bins[tone as usize], &mut rng, (x, z), s, tall, sunk);
        }
        // A handful that rolled further out over the floor.
        let strays = (STRAYS * dens).round() as usize;
        for _ in 0..strays {
            let a = rng.range(0.0, TAU);
            let (x, z) = past(a, k * (0.02 - 0.022 * rng.unit().max(1e-4).ln()).min(0.12));
            let s = size(&mut rng);
            let (tone, tall) = (Self::pick(&mut rng), s * rng.range(0.22, 0.4));
            self.chip(&mut bins[tone as usize], &mut rng, (x, z), s, tall, 0.0);
        }
        // A few coarse grains on the slopes, more of them low down, each
        // half sunk in the sand.
        let bits = (BITS * dens).round() as usize;
        for _ in 0..bits {
            let (x, z) = self.spot(rng.range(0.0, TAU), 0.2 + 0.9 * rng.unit().powf(0.45));
            if self.at(x, z) <= 0.002 * k {
                continue;
            }
            let s = size(&mut rng);
            let (tone, tall, sunk) = (Self::pick(&mut rng), s * rng.range(0.22, 0.4), rng.range(0.1, 0.3));
            self.chip(&mut bins[tone as usize], &mut rng, (x, z), s, tall, sunk);
        }
    }
}

/// How many headings the foot's line is found at.
const RIMS: usize = 1440;
/// How many chips are tried for the band along the foot's line at the
/// default density (under half stand), how many roll further out, and how
/// many lie on the slopes.
const BAND: f32 = 22000.0;
const STRAYS: f32 = 260.0;
const BITS: f32 = 400.0;
/// How many lumps of packed sand are tried along the foot's line.
const LUMPS: f32 = 4200.0;
/// The heading the band is thickest at (degrees from +x towards +z).
const THICK: f32 = 40.0;

/// The heap of beach sand: `radius` at its base (m), `height` high, standing
/// on y = 0 with its base's centre at the origin. `density` thins the mesh
/// (1 = the default: about 3 mm between the body's corners, the whole heap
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
        assert!(tris > 50_000 && tris < 96_000, "triangles {tris}");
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
            assert!(h.at(x, z) > 0.015, "side {q}: {}", h.at(x, z));
        }
        // Far past the rim nothing stands.
        for q in 0..24 {
            let (x, z) = h.spot(q as f32 / 24.0 * TAU, 1.75);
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
