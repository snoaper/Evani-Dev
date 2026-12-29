// evani-block mod: feature = "roads-dirt-roads"
//! Dirt roads, Gothic Hand-Drawn (roads-dirt-roads; Evani.commons column
//! 209): a rural dirt road as its reference draws one, packed, rutted earth
//! running straight away from a walker, laid on the ground with y up.
//!
//! Built from its blocks (`catalog/procedural/blocks.json`), never drawing
//! their content:
//!
//! - **The dirt road with ruts** (`material:ground.soil.wagon_ruts`, the
//!   base surface) is what the earth wears: the block's folded paint
//!   ([`crate::rutted_road::surface`], the ground recipe's cracked crust)
//!   in tones of the block's own colour. The ruts here are cut into the
//!   geometry, so the paint's own UV furrows are left off and its plates
//!   kept, as the block's own sample does. A build without the block leaves
//!   the earth in flat tones.
//! - **The small stones** (`rocks-small-stones`, a scatter at 0.4 per m²,
//!   scale 0.6 to 1.4, out to 25 m, none in the puddles) are the chips
//!   pressed into the earth: the block's own generator
//!   ([`crate::small_stones_gothic::generate`]) in a few small groups,
//!   placed, turned and sunk a little into the ground. A build without the
//!   block has none.
//!
//! What is the road's own is its shape: a raised hump down the middle, two
//! wheel ruts with steep crumbling walls, a bare lip on each side and the
//! tyre's tread pressed into their beds as real ribs, berms beyond them,
//! older furrows further out, and shallow hollows holding puddles. The
//! ground is a height field laid in rows that widen with distance from the
//! walker at the near end (+z), each row's columns finest over the ruts,
//! the rows zipped together, so the whole stays inside Evani.commons'
//! triangle budget; the hand's ink strokes and the tread are laid near only,
//! as a drawing's far ground is laid in with fewer strokes.
//!
//! The road runs along z, its near end at +z, its middle over x = 0.
//! `photoreal` 1 gives the plain swept road the asset was before this column.

use evani_procedural::geo::Mesh;
use evani_procedural::noise::{hash2, value2};
use evani_procedural::surface::Surface;
use evani_procedural::{Output, ParamSpec as P, Part, Values, shapes as sh};

type V3 = [f32; 3];

/// The defaults: the field's length and width (long and wide enough to fill
/// a walker's view from two metres ahead to fifty), the ruts' depth, how
/// many puddles there are (1: the reference's) and the stones' scatter per m².
pub const LENGTH: f32 = 62.0;
pub const WIDTH: f32 = 64.0;
pub const RUT_DEPTH: f32 = 0.13;
pub const PUDDLES: f32 = 1.0;
pub const STONES: f32 = 0.4;
/// The road block's crust: its cracks per metre (the block's own sample
/// lays nine; the reference's flakes are smaller than a paving cell).
pub const GRAIN: f32 = 14.0;
/// How many of the small stones block's slates [`STONES`] lays (see [`stones`]).
pub const SLATES: u32 = 14;
/// The earth's colour (a multiplier on the road block's own tones).
pub const COLOR: V3 = [0.5, 0.5, 0.5];
/// How high the ground stands over the scene's floor (m), so the ruts' beds
/// stay above it.
pub const LIFT: f32 = 0.16;
/// How high the hump down the middle stands over the field (m).
pub const HUMP: f32 = 0.16;
/// The ruts' distance from the middle and their half-width (m).
const RUT_X: f32 = 0.95;
const RUT_HW: f32 = 0.25;
/// How far out the water sheet reaches in its hollow (of the hollow's size).
const SHEET: f32 = 0.8;

pub const PARAMS: [P; 7] = [
    P::num("length", LENGTH, 6.0, 120.0)
        .unit("m")
        .describe("Length (m)"),
    P::num("width", WIDTH, 3.0, 120.0)
        .unit("m")
        .describe("Width of the rutted earth (m)"),
    P::num("rut_depth", RUT_DEPTH, 0.0, 0.4)
        .unit("m")
        .describe("How deep the wheel ruts are (m)"),
    P::num("puddles", PUDDLES, 0.0, 3.0)
        .describe("How many puddles lie in the hollows (1: the reference's)"),
    P::num("stones", STONES, 0.0, 3.0).describe("Small stones pressed into the earth, per m²"),
    P::color("color", COLOR).describe("Earth colour (grey: the road block's own)"),
    P::num("photoreal", 0.0, 0.0, 1.0)
        .step(1.0)
        .describe("1: the plain swept road from before"),
];

const PLAIN: [P; 4] = [
    P::num("width", 3.5, 1.0, 12.0),
    P::num("length", 12.0, 3.0, 60.0),
    P::num("curve", 2.0, 0.0, 10.0),
    P::color("color", [0.17, 0.11, 0.06]),
];

fn noise(x: f32, z: f32, seed: u32) -> f32 {
    value2(x, z, seed) * 2.0 - 1.0
}

fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A soft bump that is 1 between `b` and `c`, rising from `a`, gone by `d`.
fn bump(a: f32, b: f32, c: f32, d: f32, x: f32) -> f32 {
    ramp(a, b, x) * (1.0 - ramp(c, d, x))
}

/// The tones the road is painted in (the order its parts come out in).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum T {
    Light,
    Crust,
    Dark,
    Bed,
    Wall,
    Lug,
    Wet,
    Water,
    Ink,
}

const ALL: [T; 9] = [
    T::Light,
    T::Crust,
    T::Dark,
    T::Bed,
    T::Wall,
    T::Lug,
    T::Wet,
    T::Water,
    T::Ink,
];

/// One puddle: its hollow's middle, its half-sizes across and along, and
/// how it is turned.
#[derive(Clone, Copy)]
struct Puddle {
    at: [f32; 2],
    r: [f32; 2],
    turn: f32,
}

impl Puddle {
    /// 0 in the middle, 1 on the hollow's rim.
    fn q(&self, x: f32, z: f32) -> f32 {
        let (dx, dz) = (x - self.at[0], z - self.at[1]);
        let (c, s) = (self.turn.cos(), self.turn.sin());
        let (u, w) = ((dx * c - dz * s) / self.r[0], (dx * s + dz * c) / self.r[1]);
        (u * u + w * w).sqrt()
    }
}

struct Road {
    seed: u32,
    length: f32,
    half: f32,
    depth: f32,
    puddles: Vec<Puddle>,
}

impl Road {
    fn new(v: &Values, seed: u32) -> Self {
        let length = v.f("length").clamp(6.0, 120.0);
        let half = (v.f("width") * 0.5).clamp(1.5, 60.0);
        let mut r = Self {
            seed,
            length,
            half,
            depth: v.f("rut_depth").clamp(0.0, 0.4),
            puddles: Vec::new(),
        };
        let amount = v.f("puddles").clamp(0.0, 3.0);
        // Puddles lie just outside the ruts and out over the old furrows,
        // a few metres apart along the road, more on one side than the other.
        let mut z = r.length * 0.5 - 3.0;
        let mut i = 0u32;
        while z > -r.length * 0.5 + 2.0 && amount > 0.0 {
            for side in [-1.0f32, 1.0] {
                let k = i * 2 + u32::from(side > 0.0);
                if sh::rnd(seed, k, 40) > 0.8 * amount {
                    continue;
                }
                let out = if sh::rnd(seed, k, 41) < 0.6 {
                    sh::range(seed, k, 42, 1.75, 2.6)
                } else {
                    sh::range(seed, k, 43, 3.0, 9.0)
                };
                let zz = z + sh::range(seed, k, 44, -1.0, 1.0);
                let x = r.bend(zz) + side * out;
                if x.abs() > r.half - 1.5 {
                    continue;
                }
                let rx = sh::range(seed, k, 45, 0.45, 0.95);
                let rz = rx * sh::range(seed, k, 46, 1.5, 2.6);
                r.puddles.push(Puddle {
                    at: [x, zz],
                    r: [rx, rz],
                    turn: sh::range(seed, k, 47, -0.15, 0.15),
                });
            }
            z -= sh::range(seed, i, 48, 2.2, 4.4);
            i += 1;
        }
        // A puddle on a slope whose water would lie under its own middle is
        // left out (its hollow goes with it).
        let keep: Vec<bool> = r
            .puddles
            .iter()
            .map(|p| r.water(p) > r.h(p.at[0], p.at[1]) + 0.012)
            .collect();
        let mut k = keep.iter();
        r.puddles.retain(|_| k.next().copied().unwrap_or(false));
        r
    }

    /// The road's slow bend: how far its middle lies off x = 0 at `z`.
    fn bend(&self, z: f32) -> f32 {
        0.18 * (z * 0.045 + 0.4).sin() + 0.08 * noise(3.0, z * 0.09, self.seed + 1)
    }

    /// A rut's distance from the middle and its half-width at `z` on `side`.
    fn rut(&self, z: f32, side: f32) -> (f32, f32) {
        let s = if side > 0.0 { 2 } else { 3 };
        (
            RUT_X + 0.04 * noise(side * 5.0, z * 0.35, self.seed + s),
            RUT_HW + 0.03 * noise(side * 7.0, z * 0.6, self.seed + s + 4),
        )
    }

    /// Distance across the nearer rut in its half-widths (signed: negative
    /// on the hump's side).
    fn rut_r(&self, x: f32, z: f32) -> f32 {
        let xb = x - self.bend(z);
        let side = if xb >= 0.0 { 1.0 } else { -1.0 };
        let (rx, hw) = self.rut(z, side);
        (xb.abs() - rx) / hw
    }

    fn puddle_q(&self, x: f32, z: f32) -> f32 {
        self.puddles
            .iter()
            .map(|p| p.q(x, z))
            .fold(f32::MAX, f32::min)
    }

    /// The ground's height at (x, z).
    fn h(&self, x: f32, z: f32) -> f32 {
        let s = self.seed;
        let xb = x - self.bend(z);
        let a = xb.abs();
        let r = self.rut_r(x, z);
        let ra = r.abs();
        // Broad, slow unevenness and the crust's fine grain.
        let mut y = LIFT
            + 0.02 * noise(x * 0.6, z * 0.5, s + 5)
            + 0.008 * noise(x * 3.0, z * 2.6, s + 6)
            + 0.003 * noise(x * 17.0, z * 15.0, s + 7);
        // The hump down the middle, rounded, a little crumbled.
        y += HUMP
            * (1.0 - ramp(0.15, RUT_X - 0.05, a))
            * (0.85 + 0.15 * noise(x * 4.0, z * 1.2, s + 8));
        // The ruts: flat beds, steep walls, a crumbling lip on each side.
        let cut = 1.0 - ramp(0.72, 1.06, ra + 0.05 * noise(x * 30.0, z * 3.0, s + 9));
        y -= self.depth * cut * (0.92 + 0.08 * noise(x * 3.0, z * 0.8, s + 10));
        y += 0.03
            * bump(0.95, 1.1, 1.35, 1.75, ra)
            * (0.7 + 0.3 * noise(x * 13.0, z * 11.0, s + 11));
        // The berms beyond the ruts, then older furrows further out.
        let berm = bump(RUT_X + 0.35, RUT_X + 0.6, RUT_X + 1.0, RUT_X + 1.6, a);
        y += 0.08 * berm * (0.75 + 0.25 * noise(x * 2.0, z * 0.7, s + 12));
        let far = ramp(2.6, 3.2, a);
        let furrow =
            (std::f32::consts::TAU * (a + 0.12 * noise(x * 0.7, z * 0.2, s + 13)) / 1.05).sin();
        y += 0.03 * far * furrow * furrow.abs().sqrt();
        // The hollows the puddles stand in.
        let q = self.puddle_q(x, z);
        if q < 1.3 {
            // A bowl, and a slight churned rim round it.
            y -= 0.11 * (1.0 - q * q).max(0.0);
            y += 0.012 * bump(0.85, 1.0, 1.1, 1.3, q);
        }
        y
    }

    /// A point of a puddle at (u, w) of its half-sizes, in the road's plan.
    fn puddle_at(p: &Puddle, u: f32, w: f32) -> [f32; 2] {
        let (c, s) = (p.turn.cos(), p.turn.sin());
        let (dx, dz) = (u * p.r[0], w * p.r[1]);
        [p.at[0] + dx * c + dz * s, p.at[1] - dx * s + dz * c]
    }

    /// The water's level in a puddle: just under the lowest ground round the
    /// sheet's edge ([`SHEET`]), so the water never shows outside its hollow.
    fn water(&self, p: &Puddle) -> f32 {
        (0..24)
            .map(|i| {
                let a = i as f32 / 24.0 * std::f32::consts::TAU;
                let q = Self::puddle_at(p, a.cos() * SHEET, a.sin() * SHEET);
                self.h(q[0], q[1])
            })
            .fold(f32::MAX, f32::min)
            - 0.004
    }

    /// The ground's normal at (x, z), its slope measured over `e` metres:
    /// about the mesh's own spacing there, so a far row's normals follow its
    /// facets and not grain it cannot show (grain under the spacing turned
    /// each far normal at random, and the ink drew those as ticks).
    fn normal(&self, x: f32, z: f32, e: f32) -> V3 {
        let dx = self.h(x + e, z) - self.h(x - e, z);
        let dz = self.h(x, z + e) - self.h(x, z - e);
        let n = [-dx, 2.0 * e, -dz];
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-9);
        n.map(|c| c / l)
    }

    /// The tone the ground wears around (x, z), with `ny` its slope.
    fn tone(&self, x: f32, z: f32, ny: f32) -> T {
        let s = self.seed;
        if self.puddle_q(x, z) < SHEET + 0.03 {
            return T::Wet;
        }
        let r = self.rut_r(x, z).abs();
        if r < 0.7 {
            return T::Bed;
        }
        if ny < 0.86 {
            return T::Wall;
        }
        let wash =
            value2(x * 1.4, z * 1.1, s + 20) * 0.65 + value2(x * 6.0, z * 5.0, s + 21) * 0.35;
        let lip = bump(0.95, 1.1, 1.4, 1.7, r);
        let k = wash + 0.25 * lip;
        if k > 0.66 {
            T::Light
        } else if k > 0.36 {
            T::Crust
        } else {
            T::Dark
        }
    }

    /// Row spacing at `s` metres in from the near end (m).
    fn row_step(s: f32, d: f32) -> f32 {
        if s < 1.6 {
            0.3
        } else {
            (0.045f32).max(0.02 * s) / d
        }
    }

    /// The x positions of one row at `z`, `s` in from the near end.
    fn columns(&self, z: f32, s: f32, d: f32) -> Vec<f32> {
        let half = self.half.min(2.6 + 0.62 * s.max(0.0));
        let base = (0.035f32).max(0.014 * s) / d;
        let mut xs = vec![0.0];
        let mut x = 0.0f32;
        loop {
            let out = (x - 2.6f32).max(0.0);
            x += (base * (1.0 + 0.45 * out)).min(2.5);
            if x >= half {
                break;
            }
            xs.push(x);
            xs.push(-x);
        }
        xs.push(half);
        xs.push(-half);
        // Every row keeps the ruts' edges and middles and the hump's crown,
        // so far rows still draw them.
        let b = self.bend(z);
        xs.push(b);
        for side in [-1.0f32, 1.0] {
            let (rx, hw) = self.rut(z, side);
            for k in [-1.15, -0.8, 0.0, 0.8, 1.15, 1.6] {
                xs.push(b + side * (rx + k * hw));
            }
        }
        xs.retain(|x| x.abs() <= half);
        xs.sort_by(f32::total_cmp);
        let min = base * 0.35;
        let mut out: Vec<f32> = Vec::with_capacity(xs.len());
        for x in xs {
            if out.last().is_none_or(|l| x - l > min) {
                out.push(x);
            }
        }
        out
    }
}

/// Meshes by tone, with each ground vertex shared within a tone.
struct Bins {
    meshes: Vec<Mesh>,
}

impl Bins {
    fn new() -> Self {
        Self {
            meshes: ALL.iter().map(|_| Mesh::default()).collect(),
        }
    }

    fn vert(&mut self, t: T, p: V3, n: V3) -> u32 {
        let m = &mut self.meshes[t as usize];
        let i = m.vertices.len() as u32;
        m.vertices.push([p[0], p[1], p[2], n[0], n[1], n[2]]);
        i
    }

    fn tri(&mut self, t: T, a: u32, b: u32, c: u32) {
        self.meshes[t as usize].indices.extend([a, b, c]);
    }

    /// A flat-shaded triangle of its own (the tread's faces, the ink).
    fn face(&mut self, t: T, a: V3, b: V3, c: V3) {
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let w = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let n = [
            u[1] * w[2] - u[2] * w[1],
            u[2] * w[0] - u[0] * w[2],
            u[0] * w[1] - u[1] * w[0],
        ];
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if l < 1e-12 {
            return;
        }
        let n = n.map(|c| c / l);
        let i = self.vert(t, a, n);
        self.vert(t, b, n);
        self.vert(t, c, n);
        self.tri(t, i, i + 1, i + 2);
    }
}

/// The ground: rows from the near end to the far, zipped together.
fn ground(road: &Road, bins: &mut Bins, d: f32) {
    let near = road.length * 0.5;
    let mut rows: Vec<(f32, Vec<f32>)> = Vec::new();
    let mut s = 0.0f32;
    while s < road.length {
        let z = near - s;
        rows.push((z, road.columns(z, s, d)));
        s += Road::row_step(s, d);
    }
    let z = near - road.length;
    rows.push((z, road.columns(z, road.length, d)));
    // One cached vertex per tone per ground point.
    let mut cache: Vec<Vec<[u32; ALL.len()]>> = rows
        .iter()
        .map(|(_, xs)| vec![[u32::MAX; ALL.len()]; xs.len()])
        .collect();
    let pts: Vec<Vec<(V3, V3)>> = rows
        .iter()
        .map(|(z, xs)| {
            let e = (0.012 * (near - z)).clamp(0.01, 0.4);
            xs.iter()
                .map(|&x| ([x, road.h(x, *z), *z], road.normal(x, *z, e)))
                .collect()
        })
        .collect();
    let mut get = |bins: &mut Bins, r: usize, c: usize, t: T| -> u32 {
        let slot = &mut cache[r][c][t as usize];
        if *slot == u32::MAX {
            let (p, n) = pts[r][c];
            *slot = bins.vert(t, p, n);
        }
        *slot
    };
    for r in 0..rows.len() - 1 {
        let (a, b) = (&pts[r], &pts[r + 1]);
        let (mut i, mut j) = (0usize, 0usize);
        while i + 1 < a.len() || j + 1 < b.len() {
            let advance_a = if i + 1 >= a.len() {
                false
            } else if j + 1 >= b.len() {
                true
            } else {
                a[i + 1].0[0] <= b[j + 1].0[0]
            };
            // Each triangle: (a_i, a_i+1, b_j) or (a_i, b_j+1, b_j), up.
            let (p, q, w) = if advance_a {
                ((r, i), (r, i + 1), (r + 1, j))
            } else {
                ((r, i), (r + 1, j + 1), (r + 1, j))
            };
            let pos = |(rr, cc): (usize, usize)| pts[rr][cc].0;
            let (pa, pb, pc) = (pos(p), pos(q), pos(w));
            let (cx, cz) = ((pa[0] + pb[0] + pc[0]) / 3.0, (pa[2] + pb[2] + pc[2]) / 3.0);
            let ny = (pts[p.0][p.1].1[1] + pts[q.0][q.1].1[1] + pts[w.0][w.1].1[1]) / 3.0;
            let t = road.tone(cx, cz, ny);
            let ia = get(bins, p.0, p.1, t);
            let ib = get(bins, q.0, q.1, t);
            let ic = get(bins, w.0, w.1, t);
            bins.tri(t, ia, ib, ic);
            if advance_a {
                i += 1;
            } else {
                j += 1;
            }
        }
    }
}

/// The tyres' tread pressed into each rut's bed: ribs across the rut, each
/// a shallow chevron of two blocks, near the walker only.
fn tread(road: &Road, bins: &mut Bins, d: f32) {
    let near = road.length * 0.5;
    let reach = (26.0 * d).min(road.length - 1.0);
    let pitch = 0.19;
    let n = (reach / pitch) as u32;
    for side in [-1.0f32, 1.0] {
        for i in 0..n {
            let s = 1.2 + i as f32 * pitch;
            let z = near - s;
            let (rx, hw) = road.rut(z, side);
            let mid = road.bend(z) + side * rx;
            let k = i * 2 + u32::from(side > 0.0);
            if sh::rnd(road.seed, k, 60) < 0.08 {
                continue; // a rib smeared away
            }
            let len = 0.068 + 0.012 * sh::rnd(road.seed, k, 61);
            let rise = 0.016 + 0.01 * sh::rnd(road.seed, k, 62);
            for half in [-1.0f32, 1.0] {
                // A block from the rut's middle out to near its wall, swept
                // back a little (the chevron).
                let x0 = mid + half * 0.02;
                let x1 = mid + half * hw * (0.62 + 0.14 * sh::rnd(road.seed, k, 63));
                let back = 0.05;
                let foot = [[x0, z], [x1, z + back], [x1, z + back - len], [x0, z - len]];
                let ground: Vec<f32> = foot.iter().map(|f| road.h(f[0], f[1])).collect();
                let low: Vec<V3> = foot
                    .iter()
                    .zip(&ground)
                    .map(|(f, g)| [f[0], g - 0.01, f[1]])
                    .collect();
                let top: Vec<V3> = foot
                    .iter()
                    .zip(&ground)
                    .map(|(f, g)| [f[0], g + rise, f[1]])
                    .collect();
                // Wind each face up or outwards whichever way the half lies.
                let order: [usize; 4] = if half > 0.0 {
                    [0, 1, 2, 3]
                } else {
                    [1, 0, 3, 2]
                };
                let [a, b, c, e] = order;
                bins.face(T::Lug, top[a], top[b], top[e]);
                bins.face(T::Lug, top[b], top[c], top[e]);
                for (p, q) in [(a, b), (b, c), (c, e), (e, a)] {
                    bins.face(T::Wall, low[p], low[q], top[p]);
                    bins.face(T::Wall, low[q], top[q], top[p]);
                }
            }
        }
    }
}

/// The water in each hollow: a flat sheet at its level, its edge under the
/// ground, and a few pale ripple strokes on it.
fn puddles(road: &Road, bins: &mut Bins) {
    for (k, p) in road.puddles.iter().enumerate() {
        let y = road.water(p);
        let at = |u: f32, w: f32, lift: f32| -> V3 {
            let q = Road::puddle_at(p, u, w);
            [q[0], y + lift, q[1]]
        };
        let n = 24;
        let mid = at(0.0, 0.0, 0.0);
        for i in 0..n {
            let (a0, a1) = (
                i as f32 / n as f32 * std::f32::consts::TAU,
                (i + 1) as f32 / n as f32 * std::f32::consts::TAU,
            );
            let (q0, q1) = (
                SHEET - 0.04 * hash2(k as i32, i as i32, road.seed + 70),
                SHEET - 0.04 * hash2(k as i32, (i + 1) as i32 % n, road.seed + 70),
            );
            let e0 = at(a0.cos() * q0, a0.sin() * q0, 0.0);
            let e1 = at(a1.cos() * q1, a1.sin() * q1, 0.0);
            bins.face(T::Water, mid, e1, e0);
        }
        // Ripples: thin strokes across the water, pale ink.
        for j in 0..5u32 {
            let w = sh::range(road.seed, k as u32 * 8 + j, 71, -0.55, 0.55);
            let u0 = sh::range(road.seed, k as u32 * 8 + j, 72, -0.55, -0.1);
            let u1 = sh::range(road.seed, k as u32 * 8 + j, 73, 0.1, 0.55);
            let t = 0.012 / p.r[1];
            let (a, b) = (at(u0, w - t, 0.002), at(u1, w - t * 0.5, 0.002));
            let (cc, e) = (at(u1, w + t * 0.5, 0.002), at(u0, w + t, 0.002));
            bins.face(T::Light, a, e, b);
            bins.face(T::Light, b, e, cc);
        }
    }
}

/// The hand's ink: short strokes down the ruts' walls, near the walker.
fn ink(road: &Road, bins: &mut Bins, d: f32) {
    let near = road.length * 0.5;
    let n = (1400.0 * d) as u32;
    for i in 0..n {
        let rnd = |c: u32| sh::rnd(road.seed, i, 80 + c);
        let s = 1.5 + 10.0 * rnd(0).powf(1.3);
        let z = near - s;
        let x = road.bend(z) + (rnd(1) * 2.0 - 1.0) * (2.2 + 0.25 * s);
        if road.puddle_q(x, z) < 1.1 {
            continue;
        }
        let r = road.rut_r(x, z).abs();
        // Only down the ruts' walls: elsewhere the crust's own crumb draws
        // the grain (strokes on the flat read as rain from the walker).
        if !(0.7..1.1).contains(&r) {
            continue;
        }
        // Down the wall: across the road.
        let (len, ang) = (0.03 + 0.06 * rnd(3), 1.45 + 0.2 * (rnd(4) - 0.5));
        let wid = (0.0008 + 0.0015 * rnd(5)) * (1.0 + 0.06 * s);
        let (dx, dz) = (ang.sin() * len * 0.5, ang.cos() * len * 0.5);
        let p = |x: f32, z: f32| [x, road.h(x, z) + 0.0016 + 0.0004 * s, z];
        let (a, cc) = (p(x - dx, z - dz), p(x + dx, z + dz));
        let (b, e) = (
            p(x + wid * ang.cos(), z - wid * ang.sin()),
            p(x - wid * ang.cos(), z + wid * ang.sin()),
        );
        bins.face(T::Ink, a, e, b);
        bins.face(T::Ink, e, cc, b);
    }
}

/// The small stones block's own pieces, placed: single split slates made by
/// its generator at its lowest detail, each copy turned, scaled (0.6 to 1.4)
/// and sunk a little into the ground, near the walker, none in the puddles.
/// The block draws each slate with its own breaks and ink (about 2,300
/// triangles even at its lowest detail), so the link's 0.4 per m² out to
/// 25 m would be some 400 slates and over twenty times Evani.commons'
/// budget: [`STONES`] per m² lays [`SLATES`] of them instead (scaled with
/// the param), where the walker sees them closest.
#[cfg(feature = "rocks-small-stones")]
fn stones(road: &Road, per_m2: f32) -> Vec<Part> {
    use crate::small_stones_gothic as ss;
    use evani_procedural::Value;
    let groups: Vec<Vec<Part>> = [0.055f32, 0.07, 0.045]
        .iter()
        .enumerate()
        .map(|(i, &size)| {
            let mut v = Values::defaults(&ss::PARAMS).with_density(0.25);
            v.set("count", Value::F32(1.0));
            v.set("size", Value::F32(size));
            match ss::generate(&v, road.seed.wrapping_add(i as u32 * 97 + 5)) {
                Output::Parts(p) => p,
                _ => Vec::new(),
            }
        })
        .collect();
    let mut out: Vec<Part> = groups
        .first()
        .map(|g| {
            g.iter()
                .map(|p| Part {
                    mesh: Mesh::default(),
                    ..p.clone()
                })
                .collect()
        })
        .unwrap_or_default();
    let near = road.length * 0.5;
    let n = (SLATES as f32 * per_m2 / STONES).round() as u32;
    let mut placed = 0u32;
    let mut i = 0u32;
    while placed < n && i < n * 20 {
        i += 1;
        let rnd = |c: u32| sh::rnd(road.seed, i, 90 + c);
        let s = 2.2 + 9.0 * rnd(0).powf(1.3);
        let z = near - s;
        let x = road.bend(z) + (rnd(1) * 2.0 - 1.0) * (0.8 + 0.3 * s).min(road.half);
        if road.puddle_q(x, z) < 1.15 || road.rut_r(x, z).abs() < 0.6 {
            continue;
        }
        placed += 1;
        let g = &groups[(rnd(2) * groups.len() as f32) as usize % groups.len()];
        let scale = 0.6 + 0.8 * rnd(3);
        let yaw = rnd(4) * std::f32::consts::TAU;
        let (c, sn) = (yaw.cos(), yaw.sin());
        // Laid down on a broad face, as chips pressed into a road lie (the
        // block stands its slate up on its own), then turned.
        let tilt = 1.15 + 0.3 * rnd(5);
        let (tc, ts) = (tilt.cos(), tilt.sin());
        let y = road.h(x, z) + 0.006 * scale;
        for (o, part) in out.iter_mut().zip(g) {
            let base = o.mesh.vertices.len() as u32;
            for vtx in &part.mesh.vertices {
                let (py, pz0) = (vtx[1] * tc - vtx[2] * ts, vtx[1] * ts + vtx[2] * tc);
                let (ny, nz0) = (vtx[4] * tc - vtx[5] * ts, vtx[4] * ts + vtx[5] * tc);
                let (px, pz) = (vtx[0] * c - pz0 * sn, vtx[0] * sn + pz0 * c);
                let (nx, nz) = (vtx[3] * c - nz0 * sn, vtx[3] * sn + nz0 * c);
                o.mesh
                    .vertices
                    .push([x + px * scale, y + py * scale, z + pz * scale, nx, ny, nz]);
            }
            o.mesh
                .indices
                .extend(part.mesh.indices.iter().map(|k| k + base));
        }
    }
    out.retain(|p| !p.mesh.indices.is_empty());
    out
}

#[cfg(not(feature = "rocks-small-stones"))]
fn stones(_road: &Road, _per_m2: f32) -> Vec<Part> {
    Vec::new()
}

/// The road block's folded paint in one of the road's tones (`gain` times
/// the block's own colour, tinted); `None` in a build without the block.
#[cfg(feature = "material-dirt-road-with-ruts")]
fn paint(t: T, tint: V3, seed: u32) -> Option<Surface> {
    use crate::rutted_road as rr;
    // The block's folded paint: what `linked::surface` gives a composition.
    let folded = rr::surface(rr::SEED);
    let c = folded.colour(0);
    let rgb = |gain: f32, blue: f32| -> V3 {
        std::array::from_fn(|i| {
            (c[i] * gain * tint[i] * 2.0 * if i == 2 { blue } else { 1.0 }).clamp(0.0, 1.0)
        })
    };
    // Tone, whether the crust's plates show, its roughness.
    let (col, plated, rough) = match t {
        T::Light => (rgb(1.22, 1.0), true, 0.93),
        T::Crust => (rgb(1.05, 1.0), true, 0.93),
        T::Dark => (rgb(0.88, 1.0), true, 0.93),
        T::Bed => (rgb(0.68, 1.02), false, 0.9),
        T::Wall => (rgb(0.34, 1.04), false, 0.95),
        T::Lug => (rgb(0.9, 1.0), false, 0.92),
        T::Wet => (rgb(0.5, 1.06), false, 0.6),
        T::Water => (rgb(0.72, 1.12), false, 0.2),
        T::Ink => (rgb(0.22, 1.1), false, 1.0),
    };
    // The crust: the block's own cracked plates laid small, the reference's
    // flaky crust (dark gaps between pale-rimmed flakes), the block's own
    // small stones drawn among them; the beds, walls and water plain.
    let mut s = folded
        .extras(if plated { 4 } else { 0 })
        .set_colour(0, col)
        .set_colour(1, col.map(|c| (c * 1.45).min(1.0)))
        .set_colour(2, col.map(|c| c * 0.85))
        .number(2, if plated { 0.18 } else { 0.0 })
        .seed(seed ^ (t as u32 + 1).wrapping_mul(0x9e37))
        .scale(1.0);
    if plated {
        s = s.number(7, (GRAIN - 1.0) / 49.0);
    }
    s.roughness = rough;
    Some(s)
}

#[cfg(not(feature = "material-dirt-road-with-ruts"))]
fn paint(_t: T, _tint: V3, _seed: u32) -> Option<Surface> {
    None
}

/// The plain road the asset was before column 209: a crowned track with
/// two wheel ruts swept along a gentle S-curve.
fn plain(seed: u32) -> Output {
    use evani_procedural::build as b;
    let _ = seed;
    let v = Values::defaults(&PLAIN);
    let w = v.f("width") * 0.5;
    let path = b::s_path(v.f("length"), v.f("curve"), 0.0, 40);
    let prof = [
        [-w - 0.3, 0.0],
        [w + 0.3, 0.0],
        [w, 0.06],
        [w * 0.6, 0.09],
        [w * 0.45, 0.04],
        [w * 0.3, 0.1],
        [-w * 0.3, 0.1],
        [-w * 0.45, 0.04],
        [-w * 0.6, 0.09],
        [-w, 0.06],
    ];
    Output::Mesh(b::sweep(&path, &prof, true))
}

pub fn generate(v: &Values, seed: u32) -> Output {
    if v.f("photoreal") >= 0.5 {
        return plain(seed);
    }
    let d = v.density().clamp(0.3, 1.5);
    let road = Road::new(v, seed);
    let mut bins = Bins::new();
    ground(&road, &mut bins, d);
    tread(&road, &mut bins, d);
    puddles(&road, &mut bins);
    ink(&road, &mut bins, d);
    let colour = v.color("color");
    let tint: V3 = std::array::from_fn(|i| (colour[i] / COLOR[i]).clamp(0.0, 4.0) * 0.5);
    // Bare, the earth draws flat in tones of its colour.
    let flat = |t: T| -> V3 {
        let k = [0.62, 0.5, 0.4, 0.34, 0.24, 0.55, 0.26, 0.7, 0.1][t as usize];
        colour.map(|c| c * k)
    };
    let mut parts: Vec<Part> = bins
        .meshes
        .into_iter()
        .zip(ALL)
        .filter(|(m, _)| !m.indices.is_empty())
        .map(|(m, t)| match paint(t, tint, seed) {
            Some(s) => Part::surfaced(m, s),
            None => Part::new(m, flat(t)),
        })
        .collect();
    parts.extend(stones(&road, v.f("stones").clamp(0.0, 3.0)));
    Output::Parts(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tris(o: &Output) -> usize {
        match o {
            Output::Parts(p) => p.iter().map(|p| p.mesh.indices.len() / 3).sum(),
            Output::Mesh(m) => m.indices.len() / 3,
            _ => 0,
        }
    }

    #[test]
    fn the_road_stays_inside_the_triangle_budget_and_is_sound() {
        let v = Values::defaults(&PARAMS);
        let o = generate(&v, 7);
        let n = tris(&o);
        if let Output::Parts(p) = &o {
            eprintln!(
                "parts: {:?}",
                p.iter()
                    .map(|p| p.mesh.indices.len() / 3)
                    .collect::<Vec<_>>()
            );
        }
        assert!(n > 20_000 && n < 100_000, "{n} triangles");
        let Output::Parts(parts) = &o else {
            panic!("parts")
        };
        for p in parts {
            assert!(
                p.mesh
                    .vertices
                    .iter()
                    .all(|v| v.iter().all(|c| c.is_finite()))
            );
            let nv = p.mesh.vertices.len() as u32;
            assert!(p.mesh.indices.iter().all(|i| *i < nv));
        }
    }

    #[test]
    fn the_ruts_are_cut_below_the_hump_and_puddles_lie_in_hollows() {
        let v = Values::defaults(&PARAMS);
        let road = Road::new(&v, 7);
        let z = 20.0;
        let b = road.bend(z);
        let (rx, _) = road.rut(z, 1.0);
        assert!(road.h(b + rx, z) < road.h(b, z) - 0.1);
        assert!(!road.puddles.is_empty());
        for p in &road.puddles {
            assert!(road.water(p) > road.h(p.at[0], p.at[1]));
        }
    }

    /// Every ground triangle faces up (a flipped one is culled: a hole that
    /// shows the floor and draws an ink tick).
    #[test]
    fn the_ground_has_no_flipped_or_degenerate_triangles() {
        let v = Values::defaults(&PARAMS);
        let road = Road::new(&v, 7);
        let mut bins = Bins::new();
        ground(&road, &mut bins, 1.0);
        let (mut bad, mut thin) = (0, 0);
        for m in &bins.meshes {
            for t in m.indices.chunks(3) {
                let p = |i: u32| m.vertices[i as usize];
                let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
                let u = [b[0] - a[0], b[2] - a[2]];
                let w = [c[0] - a[0], c[2] - a[2]];
                // Plan area's sign: up-facing is negative z x ... (u x w).y = u.z*w.x - u.x*w.z
                let up = u[1] * w[0] - u[0] * w[1];
                if up <= 0.0 {
                    bad += 1;
                }
                if up.abs() < 1e-7 {
                    thin += 1;
                }
            }
        }
        assert_eq!((bad, thin), (0, 0));
    }

    #[test]
    fn photoreal_gives_the_plain_road() {
        let mut v = Values::defaults(&PARAMS);
        v.set("photoreal", evani_procedural::Value::F32(1.0));
        assert!(matches!(generate(&v, 1), Output::Mesh(_)));
    }
}
