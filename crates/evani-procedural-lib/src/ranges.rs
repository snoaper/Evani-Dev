//! Mountain ranges (`terrain-mountain-ranges`, Evani.commons column 120,
//! round 1, 2026-11-26): a line of peaks and passes running across the
//! land, built from its blocks (catalog/procedural/blocks.json): the
//! Mountains block's massif merged in as its central peak, the dynamic sky
//! dome and the distance fog its parts.
//!
//! The asset draws only the range's own land: a crest of lower peaks and
//! passes arcing behind the massif's square, its wings swinging forward,
//! its flanks broken into spurs and cut by gullies; the upland and its
//! valleys round it; the gorge the massif's drainage runs out by; the plains
//! out to the square's edge. It is drawn in rock, the strata's darker beds,
//! stony alpine soil, the forest's dark floor, the meadows' grassy humus,
//! the massif's own humus near its foot and the gorge's gravel, each cover
//! in each height band its own part. It leaves the massif's square open
//! (`massif`: the Mountains block's own `size`) and meets the massif's
//! settled border at its base (y = 0), so the merged massif fills it edge to
//! edge. Everything else on it is the massif's own blocks, which the merge
//! brings along (evani_procedural::compose, "a merged block with links of
//! its own"): its snow and moss laid on these parts band by band by their
//! masks, its forest, boulders, shrubs and short grass, its scree. Nothing
//! here draws a block's content.
//!
//! The grid is a tensor grid (no cracks): finest over the range and the
//! massif's square, its lines on the square's border, growing cell by cell
//! out to the plains. [`Range::ground_at`] is exactly the drawn ground, so a
//! scene or game stands its player and lays its blocks on it.

use evani_procedural::surface::presets as sp;
use evani_procedural::{Output, ParamSpec as P, Part, Surface, Values, geo, noise};

type Mesh = evani_render::mesh::Mesh;

/// The rock colour (linear): the Mountains block's own weathered granite
/// grey, so the range and its massif are one rock.
pub const ROCK: [f32; 3] = [0.28, 0.285, 0.295];
/// The Gothic Hand-Drawn style (Evani.commons column 212): the range in
/// blue-grey ink, on its own coarser grid inside an object's 100 000
/// triangles.
pub const GOTHIC: &str = "WK16";

pub const PARAMS: [P; 11] = [
    P::num("size", 90_000.0, 8_000.0, 120_000.0).unit("m").describe("Width of the square of land the range runs across (m): the plains round it run out to its edge"),
    P::num("length", 26_000.0, 6_000.0, 60_000.0).unit("m").describe("How far the line of peaks runs (m)"),
    P::num("height", 1_050.0, 50.0, 3_000.0).unit("m").describe("Its peaks over the upland (m)"),
    P::num("peak_spacing", 2_400.0, 400.0, 8_000.0).unit("m").describe("Distance between peaks along the range (m)"),
    P::num("ruggedness", 0.65, 0.0, 1.0).describe("How sharp and broken the crests are and how deeply gullies cut the flanks"),
    P::color("color", ROCK).describe("Rock colour"),
    P::num("rock", 0.5, 0.0, 1.0).describe("Bare rock: from only the steepest faces (0) to most of the high ground (1)"),
    P::num("forest", 0.6, 0.0, 1.0).describe("How much of the land under the tree line is forest floor (the rest meadow)"),
    P::num("tree_line", 640.0, 100.0, 3_000.0).unit("m").describe("Where the forest floor gives way to stony alpine soil (m)"),
    P::num("upland", 240.0, 0.0, 1_500.0).unit("m").describe("The upland and its valleys round the range (m over the massif's base)"),
    P::num("massif", 4_400.0, 0.0, 12_000.0).unit("m").describe("Width of the square left open at the middle for the merged Mountains massif (its own size; 0: none)"),
];

/// Grid cells across half the massif's square at mesh density 1 (64.7 m
/// cells): about 330 000 triangles in all, so with the merged massif (about
/// 95 000) the range stays inside a landscape's 500 000.
const HALF_CELLS: f32 = 34.0;
/// How fast the cells grow out past the range (each cell this much wider).
const GROW: f32 = 1.1;
/// The Gothic drawing's grid (column 212): about 150 m cells over the range,
/// growing faster out to the plains, so the range's own land stays under
/// 100 000 triangles (its ink lines read the large forms, not the small).
const HALF_CELLS_GOTHIC: f32 = 14.0;
const GROW_GOTHIC: f32 = 1.17;
/// Height bands the land is cut into, as the massif's (its layers' masks
/// read the height, so they are laid band by band).
pub const BANDS: usize = 16;

/// The land's covers, in part order.
const L_ROCK: usize = 0;
const L_ROCK_DARK: usize = 1;
const L_STONY: usize = 2;
const L_FOREST: usize = 3;
const L_MEADOW: usize = 4;
const L_HUMUS: usize = 5;
const L_GRAVEL: usize = 6;
const LAND: usize = 7;

/// The paints (linear). Stony soil, gravel, humus and the bare rock's share
/// of `color` are the Mountains block's own (its land drawn from its
/// blocks), so the range and the massif meet in one ground; the meadows'
/// grassy humus and the forest's dark floor are the range's.
const STONY: [f32; 3] = [0.085, 0.082, 0.074];
const GRAVEL: [f32; 3] = [0.17, 0.168, 0.158];
const HUMUS: [f32; 3] = [0.032, 0.026, 0.018];
const MEADOW: [f32; 3] = [0.06, 0.066, 0.026];
const FOREST: [f32; 3] = [0.02, 0.032, 0.014];
const ROCK_BED: [f32; 3] = [0.24, 0.245, 0.258];
const BARE_ROCK: f32 = 0.45;

/// The range's land: its shape, and its height grid as drawn.
pub struct Range {
    pub size: f32,
    len: f32,
    height: f32,
    rug: f32,
    rock: f32,
    forest: f32,
    line: f32,
    upland: f32,
    /// Half the massif's square (m; 0: none).
    pub half: f32,
    seed: u32,
    /// The peaks along the crest: (x, amplitude, width).
    peaks: Vec<[f32; 3]>,
    /// The gorge's line from the massif's foot out to the plains (x, z).
    gorge: Vec<[f32; 2]>,
    /// The grid's lines and heights (row by row, z then x).
    pub xs: Vec<f32>,
    pub zs: Vec<f32>,
    pub h: Vec<f32>,
    /// Drawn in the Gothic style (taller, sharper peaks; a coarser grid).
    pub gothic: bool,
}


/// Grid lines from `lo` to `hi`: `step` apart (on its multiples, so the
/// massif's border lines are lines) over [`core_lo`, `core_hi`], growing by
/// `grow` ([`GROW`]) a cell outside it.
fn axis(lo: f32, hi: f32, core_lo: f32, core_hi: f32, step: f32, grow: f32) -> Vec<f32> {
    let step = step.max(1.0);
    let (k0, k1) = ((core_lo.max(lo) / step).ceil() as i64, (core_hi.min(hi) / step).floor() as i64);
    let mut out: Vec<f32> = Vec::new();
    let first = k0 as f32 * step;
    let (mut x, mut s) = (first, step);
    let mut below = Vec::new();
    while x - s * grow > lo + s * 0.5 {
        s *= grow;
        x -= s;
        below.push(x);
    }
    if first > lo {
        below.push(lo);
    }
    below.reverse();
    out.extend(below);
    out.extend((k0..=k1).map(|k| k as f32 * step));
    let last = k1 as f32 * step;
    let (mut x, mut s) = (last, step);
    while x + s * grow < hi - s * 0.5 {
        s *= grow;
        x += s;
        out.push(x);
    }
    if last < hi {
        out.push(hi);
    }
    out
}

/// Where `v` falls in the sorted lines `a`: the cell and the fraction in it.
fn locate(a: &[f32], v: f32) -> (usize, f32) {
    if a.len() < 2 {
        return (0, 0.0);
    }
    let i = a.partition_point(|x| *x <= v).clamp(1, a.len() - 1) - 1;
    let (x0, x1) = (a[i], a[i + 1]);
    (i, ((v - x0) / (x1 - x0).max(1e-6)).clamp(0.0, 1.0))
}

impl Range {
    pub fn new(v: &Values, seed: u32) -> Self {
        Self::new_styled(v, seed, "")
    }

    /// The range for a style: [`GOTHIC`] draws taller, sharper peaks on a
    /// coarser grid; any other style is the photoreal range, unchanged.
    pub fn new_styled(v: &Values, seed: u32, style: &str) -> Self {
        let gothic = style == GOTHIC;
        let size = v.f("size").max(1000.0);
        let len = v.f("length").clamp(1000.0, size * 0.9);
        let spacing = v.f("peak_spacing").max(100.0);
        let half = (v.f("massif") * 0.5).clamp(0.0, size * 0.3);
        // The peaks: jittered along the crest, each its own height and width.
        let n = (len * 0.5 / spacing).ceil() as i32 + 1;
        let peaks = (-n..=n)
            .map(|k| {
                let r = |c: u32| noise::hash2(k, c as i32, seed ^ 0x7261_6e67);
                [(k as f32 + 0.6 * (r(1) - 0.5)) * spacing, 0.62 + 0.38 * r(2), spacing * (0.34 + 0.16 * r(3))]
            })
            .collect();
        // The gorge: from the middle of the massif's front border (+z, where
        // its drainage valley runs out) winding out to the plains.
        let phase = noise::hash2(5, 9, seed) * std::f32::consts::TAU;
        let gorge = (0..48)
            .map(|k| {
                let z = half + k as f32 * 450.0;
                let f = (z - half) / 4000.0;
                [f.min(1.0) * (650.0 * (z / 2600.0 + phase).sin() + 280.0 * (z / 950.0 + 2.0 * phase).sin()), z]
            })
            .collect();
        let mut r = Range {
            size,
            len,
            height: v.f("height"),

            rug: v.f("ruggedness").clamp(0.0, 1.0),
            rock: v.f("rock").clamp(0.0, 1.0),
            forest: v.f("forest").clamp(0.0, 1.0),
            line: v.f("tree_line"),
            upland: v.f("upland").max(0.0),
            half,
            seed,
            peaks,
            gorge,
            xs: Vec::new(),
            zs: Vec::new(),
            h: Vec::new(),
            gothic,
        };
        let d = v.density().clamp(0.25, 1.0);
        let (cells, grow) = if gothic { (HALF_CELLS_GOTHIC, GROW_GOTHIC) } else { (HALF_CELLS, GROW) };
        let step = if half > 1.0 { half / (cells * d).round().max(4.0) } else { 64.7 / d };
        let s2 = size * 0.5;
        let back = r.back();
        r.xs = axis(-s2, s2, -len * 0.5 - 1500.0, len * 0.5 + 1500.0, step, grow);
        r.zs = axis(-s2, s2, -back - 4600.0, half.max(2000.0) + 7000.0, step, grow);
        let mut h = Vec::with_capacity(r.xs.len() * r.zs.len());
        for &z in &r.zs {
            for &x in &r.xs {
                h.push(r.height(x, z));
            }
        }
        r.h = h;
        r
    }

    /// How far behind the massif's middle the crest runs (m).
    fn back(&self) -> f32 {
        (self.half + 1300.0).max(1500.0)
    }

    /// The crest's line: its z (m) at `x`, behind the massif (-z), the wings
    /// swinging forward.
    pub fn crest_z(&self, x: f32) -> f32 {
        let u = x / (self.len * 0.5);
        -self.back() + 0.1 * self.len * u * u + 450.0 * (noise::value2(x / 6500.0, 0.5, self.seed ^ 0x11) - 0.5) * 2.0
    }

    /// How far (plan m) a point lies outside the massif's square (0 inside).
    pub fn outside(&self, x: f32, z: f32) -> f32 {
        if self.half <= 0.0 {
            return f32::MAX;
        }
        let (dx, dz) = ((x.abs() - self.half).max(0.0), (z.abs() - self.half).max(0.0));
        dx.hypot(dz)
    }

    /// How far (plan m) a point lies outside the grid's fine core (the range
    /// and the upland round it), where its cells start to grow.
    fn past_core(&self, x: f32, z: f32) -> f32 {
        let hx = self.len * 0.5 + 1500.0;
        let (z0, z1) = (-self.back() - 4600.0, self.half.max(2000.0) + 7000.0);
        let dx = (x.abs() - hx).max(0.0);
        let dz = (z0 - z).max(z - z1).max(0.0);
        dx.hypot(dz)
    }

    /// Whether a point is inside the massif's square (the merged block's).
    pub fn in_massif(&self, x: f32, z: f32) -> bool {
        self.half > 0.0 && x.abs() < self.half && z.abs() < self.half
    }

    /// The crest's height envelope along it (0..1): the peaks, the passes
    /// between them at about a third, tapering off at the range's ends.
    fn envelope(&self, x: f32) -> f32 {
        let mut none = 1.0f32;
        for p in &self.peaks {
            let g = (-((x - p[0]) / p[2]).powi(2)).exp();
            none *= 1.0 - p[1] * g;
        }
        let u = (x / (self.len * 0.5)).abs();
        // The passes at about two fifths of the peaks: one line of crests
        // with saddles, not a row of separate hills.
        (0.42 + 0.58 * (1.0 - none)) * (1.0 - noise::smoothstep(0.72, 1.15, u))
    }

    /// The range's ridge (m over the upland) at a point.
    fn ridge(&self, x: f32, z: f32) -> f32 {
        let s = self.seed;
        let wob = 650.0 * noise::fbm2(x / 4200.0, z / 4200.0, s ^ 0x21, 3, 2.0, 0.5);
        let d = z - self.crest_z(x) + wob;
        let w = if d < 0.0 { 3400.0 } else { 2800.0 };
        let t = (d.abs() / w).min(1.0);
        let prof = (1.0 - t).powf(1.5);
        if prof <= 0.0 {
            return 0.0;
        }
        let env = self.envelope(x) * self.height;
        if self.gothic {
            // The Gothic range (column 212): steep pyramidal horns over deep
            // passes, their flanks broken into buttresses and couloirs that
            // run straight down from each summit (the reference's line of
            // sharp peaks), the profile narrowing to a knife edge at the crest.
            // Each peak a pyramid: its height falls off in straight-sided
            // faces (a little concave) from its own summit on the crest, the
            // highest horn at each point kept, over a low saddle ridge.
            let mut horn = 0.0f32;
            for p in &self.peaks {
                let r = ((x - p[0]) / (p[2] * 1.05)).hypot(d / 1500.0);
                horn = horn.max(p[1] * (1.0 - r).max(0.0).powf(1.25));
            }
            let fade = 1.0 - noise::smoothstep(0.72, 1.15, (x / (self.len * 0.5)).abs());
            let horn = horn * fade * self.height * 1.6;
            let spurs = noise::ridged2(x / 820.0, d / 1700.0, s ^ 0x31, 4);
            let crags = noise::ridged2(x / 300.0, z / 300.0, s ^ 0x33, 3) - 0.5;
            let gullies = noise::eroded(x / 1100.0, z / 1100.0, s ^ 0x35, 5);
            // A connected line: the saddles stand at about half the horns,
            // the faces cut by buttresses (the ridged spurs) and crags.
            let main = horn * (0.66 + 0.55 * spurs) + env * 0.6 * prof * (0.45 + 0.55 * spurs);
            let detail = env * (self.rug * 0.26 * crags * prof + self.rug * 0.24 * gullies * prof.sqrt());
            return (main + detail).max(0.0);
        }
        // Spurs: ridged noise stretched down the flanks, so its crests run
        // from the crest down to the valleys, gullies between them.
        let spurs = noise::ridged2(x / 1150.0, d / 2300.0, s ^ 0x31, 4);
        let crags = noise::ridged2(x / 380.0, z / 380.0, s ^ 0x33, 4) - 0.5;
        let gullies = noise::eroded(x / 1500.0, z / 1500.0, s ^ 0x35, 6);
        let main = env * prof * (0.5 + 0.75 * spurs * spurs);
        let detail = env * (self.rug * 0.12 * crags * prof + self.rug * 0.22 * gullies * prof.sqrt());
        (main + detail).max(0.0)
    }

    /// Distance (plan m) to the gorge's line, south of the massif.
    pub fn gorge_dist(&self, x: f32, z: f32) -> f32 {
        let mut best = f32::MAX;
        for k in 1..self.gorge.len() {
            let (a, b) = (self.gorge[k - 1], self.gorge[k]);
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let f = (((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz).max(1e-6)).clamp(0.0, 1.0);
            best = best.min((x - a[0] - dx * f).hypot(z - a[1] - dz * f));
        }
        best
    }

    /// The land's height (m) at a point, as the continuous shape (the grid
    /// samples it; [`Self::ground_at`] is the drawn ground).
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let s = self.seed;
        let out = self.outside(x, z);
        let r_mid = x.hypot(z);
        let s2 = self.size * 0.5;
        // The upland: a basin round the massif's foot, the plains far out.
        let basin = noise::smoothstep(0.0, 3000.0, out);
        let far = 1.0 - noise::smoothstep(0.28 * s2, 0.8 * s2, r_mid);
        let base = self.upland * basin * (0.25 + 0.75 * far);
        let rolling = 120.0 * evani_procedural::land::rolling(x / 4200.0, z / 4200.0, s ^ 0x2f, 5, 0.5) + 25.0 * noise::fbm2(x / 700.0, z / 700.0, s ^ 0x41, 3, 2.0, 0.5);
        let mut h = base + rolling * (0.35 + 0.65 * basin) + self.ridge(x, z) * noise::smoothstep(0.0, 1600.0, out);
        // The gorge: cut to the massif's base where its valley runs out.
        if z > self.half - 300.0 {
            let g = 1.0 - noise::smoothstep(110.0, 950.0, self.gorge_dist(x, z));
            h *= 1.0 - 0.97 * g;
        }
        // Settled to the massif's base along its square, as the massif's own
        // border is.
        h *= noise::smoothstep(0.0, 1200.0, out);
        h.max(0.0)
    }

    /// The ground (m) at a point exactly as the asset draws it: the grid's
    /// triangle under it (`None`-free: outside the land, the nearest edge).
    pub fn ground_at(&self, x: f32, z: f32) -> f32 {
        let nx = self.xs.len();
        if nx < 2 || self.zs.len() < 2 {
            return self.height(x, z);
        }
        let (i, fx) = locate(&self.xs, x);
        let (j, fz) = locate(&self.zs, z);
        let at = |i: usize, j: usize| self.h.get(j * nx + i).copied().unwrap_or(0.0);
        let (ha, hb, hc, hd) = (at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j));
        // The quads are split a-c (from (x0, z0) to (x1, z1)), as drawn.
        if fz >= fx { ha + (hc - hb) * fx + (hb - ha) * fz } else { ha + (hd - ha) * fx + (hc - hd) * fz }
    }

    /// The drawn ground's normal at a point.
    pub fn normal(&self, x: f32, z: f32) -> [f32; 3] {
        let e = 12.0;
        let dx = self.ground_at(x + e, z) - self.ground_at(x - e, z);
        let dz = self.ground_at(x, z + e) - self.ground_at(x, z - e);
        geo::normalize([-dx, 2.0 * e, -dz])
    }

    /// The highest ground the range draws (m).
    pub fn top(&self) -> f32 {
        self.h.iter().copied().fold(0.0, f32::max)
    }

    /// How much the land wants forest at a point (0..1): in patches under
    /// the tree line, with meadows between, more of it on the flanks.
    pub fn forest_at(&self, x: f32, z: f32) -> f32 {
        let n = noise::fbm2(x / 650.0, z / 650.0, self.seed ^ 0x51, 4, 2.0, 0.55) * 0.5 + 0.5;
        let flank = noise::smoothstep(0.0, 160.0, self.ridge(x, z));
        let h = self.ground_at(x, z);
        let under = 1.0 - noise::smoothstep(self.line - 140.0, self.line, h);
        noise::smoothstep(0.5, 0.6, n + 0.6 * (self.forest - 0.5) + 0.3 * flank - 0.1) * under
    }

    /// The cover at a triangle's middle `c` with face normal `n`.
    fn class(&self, c: [f32; 3], n: [f32; 3]) -> usize {
        let (x, y, z) = (c[0], c[1], c[2]);
        let slope = n[1].clamp(-1.0, 1.0).acos().to_degrees();
        let wob = noise::fbm2(x / 260.0, z / 260.0, self.seed ^ 0x61, 3, 2.0, 0.5);
        let line = self.line + 110.0 * wob;
        if z > self.half - 300.0 && self.gorge_dist(x, z) < 70.0 + 40.0 * wob && y < 45.0 {
            return L_GRAVEL;
        }
        let steep = 40.0 - 16.0 * self.rock + 5.0 * wob;
        if slope > steep || (y > line + 90.0 && slope > 24.0 - 8.0 * self.rock) {
            // The strata's darker beds, tilted a little along the range.
            let bed = ((y + 0.02 * x + 30.0 * wob) / 46.0).rem_euclid(1.0);
            return if bed < 0.32 { L_ROCK_DARK } else { L_ROCK };
        }
        if y > line {
            return L_STONY;
        }
        // At the massif's foot its own humus, out past its square in a
        // rounded, ragged fringe (a kilometre or two), so the massif's ground
        // runs on into the range's and its square never shows as a plot.
        let near = self.outside(x, z);
        let blot = noise::fbm2(x / 700.0, z / 700.0, self.seed ^ 0x63, 3, 2.0, 0.5);
        if near / 2800.0 < 0.5 + 0.35 * blot + 0.08 * wob {
            return L_HUMUS;
        }
        // Forest in patches over the range and the upland; past them, where
        // the grid's cells grow to hundreds of metres, the patches thin out
        // to the plains' meadow, so far cells never show as square blots.
        let far = noise::smoothstep(0.0, 5000.0, self.past_core(x, z));
        if self.forest_at(x, z) > 0.5 + 0.6 * far { L_FOREST } else { L_MEADOW }
    }

    /// The land as one mesh: the grid's quads, the massif's square left open.
    fn mesh(&self) -> Mesh {
        let (nx, nz) = (self.xs.len(), self.zs.len());
        let mut b = geo::MeshBuilder::new();
        for (j, &z) in self.zs.iter().enumerate() {
            for (i, &x) in self.xs.iter().enumerate() {
                b.vertex([x, self.h[j * nx + i], z], [0.0, 1.0, 0.0]);
            }
        }
        for j in 0..nz.saturating_sub(1) {
            for i in 0..nx.saturating_sub(1) {
                let (cx, cz) = ((self.xs[i] + self.xs[i + 1]) * 0.5, (self.zs[j] + self.zs[j + 1]) * 0.5);
                if self.in_massif(cx, cz) {
                    continue;
                }
                let at = |i: usize, j: usize| (j * nx + i) as u32;
                b.quad(at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j));
            }
        }
        let mut m = b.finish();
        geo::smooth_normals(&mut m);
        m
    }
}

/// The range drawn from its blocks: the land alone, in its covers, each in
/// each height band its own part (the merged massif's layers read the
/// height, so they lay band by band on the range too).
pub fn generate(v: &Values, seed: u32) -> Output {
    generate_styled(v, seed, "")
}

/// The Gothic covers (column 212), after the photoreal [`LAND`] ones: the
/// snow on the highest summits, in the snow block's own Gothic surface.
const L_SNOW: usize = LAND;

/// The Gothic class at a triangle's middle `c` with face normal `n`: snow on
/// the summits' gentler shelves and down their couloirs, the rock faces in
/// blue-grey strata, the forest's dark litter below the tree line, stony
/// soil and pale scree between, the gorge's water-worn gravel.
fn gothic_class(r: &Range, c: [f32; 3], n: [f32; 3], top: f32) -> usize {
    let (x, y, z) = (c[0], c[1], c[2]);
    let slope = n[1].clamp(-1.0, 1.0).acos().to_degrees();
    let wob = noise::fbm2(x / 260.0, z / 260.0, r.seed ^ 0x61, 3, 2.0, 0.5);
    let hf = y / top.max(1.0);
    if cfg!(feature = "material-snow-fresh-powder") && hf > 0.47 - 0.08 * wob && slope < 46.0 + 16.0 * (hf - 0.47) / 0.53 {
        return L_SNOW;
    }
    if z > r.half - 300.0 && r.gorge_dist(x, z) < 90.0 + 40.0 * wob && y < 60.0 {
        return L_GRAVEL;
    }
    let line = r.line + 110.0 * wob;
    if slope > 33.0 - 10.0 * r.rock + 5.0 * wob || (y > line + 60.0 && slope > 20.0) {
        let bed = ((y + 0.03 * x + 40.0 * wob) / 70.0).rem_euclid(1.0);
        return if bed < 0.34 { L_ROCK_DARK } else { L_ROCK };
    }
    if y > line {
        return L_STONY;
    }
    if r.forest_at(x, z) > 0.42 { L_FOREST } else { L_MEADOW }
}

/// The range in a style: [`GOTHIC`] in blue-grey ink on its coarser grid,
/// any other the photoreal drawing.
pub fn generate_styled(v: &Values, seed: u32, style: &str) -> Output {
    let r = Range::new_styled(v, seed, style);
    let ground = r.mesh();
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for vx in &ground.vertices {
        lo = lo.min(vx[1]);
        hi = hi.max(vx[1]);
    }
    let span = (hi - lo).max(1e-3);
    let band = |y: f32| (((y - lo) / span * BANDS as f32) as usize).min(BANDS - 1);
    let bins = (LAND + usize::from(r.gothic)) * BANDS;
    let split = evani_procedural::detail::split_by(&ground, bins, |c, n| {
        let class = if r.gothic { gothic_class(&r, c, n, hi) } else { r.class(c, n) };
        class * BANDS + band(c[1])
    });
    let paint = |k: usize, s: u32| -> Surface {
        if r.gothic {
            // The Gothic palette (WK16's blue-grey ink wash), matched to the
            // merged Gothic Mountains massif's own paints so the range and
            // its central peak read as one rock.
            return match k {
                #[cfg(feature = "material-snow-fresh-powder")]
                L_SNOW => crate::snow::gothic::surface(s).scale(5.0),
                L_ROCK => sp::ROCK_LIMESTONE.tint([0.105, 0.133, 0.177]).seed(s).scale(21.0),
                L_ROCK_DARK => sp::ROCK_LIMESTONE.tint([0.076, 0.098, 0.135]).seed(s).scale(17.0),
                L_STONY => sp::GROUND_SOIL_PACKED.tint([0.095, 0.118, 0.15]).seed(s).scale(5.0),
                // Under the trees and on the meadows the massif's own ground:
                // the dense forest's Gothic litter where that block is built
                // in, else its blue-grey forest floor.
                #[cfg(feature = "trees-dense-forest-clusters")]
                L_FOREST | L_MEADOW | L_HUMUS => crate::forest_gothic::litter(s).scale(5.0),
                #[cfg(not(feature = "trees-dense-forest-clusters"))]
                L_FOREST | L_MEADOW | L_HUMUS => sp::GROUND_SOIL_FOREST_FLOOR.tint([0.043, 0.055, 0.067]).seed(s).scale(4.0),
                _ => sp::GROUND_SOIL_PACKED.tint([0.16, 0.19, 0.235]).seed(s).scale(4.0),
            };
        }
        match k {
            L_ROCK => sp::ROCK_LIMESTONE.tint(v.color("color").map(|c| c * BARE_ROCK)).seed(seed).scale(40.0),
            L_ROCK_DARK => sp::ROCK_LIMESTONE.tint(ROCK_BED.map(|c| c * BARE_ROCK)).seed(seed ^ 0x56).scale(40.0),
            L_STONY => sp::GROUND_SOIL_PACKED.tint(STONY).seed(s).scale(3.0),
            L_FOREST => sp::GROUND_SOIL_FOREST_FLOOR.tint(FOREST).seed(s).scale(2.0),
            L_MEADOW => sp::GROUND_SOIL_FOREST_FLOOR.tint(MEADOW).seed(s).scale(2.0),
            L_HUMUS => sp::GROUND_SOIL_FOREST_FLOOR.tint(HUMUS).seed(s).scale(2.0),
            _ => sp::GROUND_GRAVEL_CREEK.tint(GRAVEL).seed(s).scale(4.0),
        }
    };
    let parts = split
        .into_iter()
        .enumerate()
        .filter(|(_, p)| !p.indices.is_empty())
        .map(|(k, p)| Part::surfaced(p, paint(k / BANDS, seed ^ (0xa0 + (k / BANDS) as u32))))
        .collect();
    Output::Parts(parts)
}

/// The range registered with its styles: the photoreal drawing and the
/// Gothic one (column 212), each from the same params.
pub struct Styled(pub evani_procedural::FnAsset);

impl evani_procedural::ProcAsset for Styled {
    fn info(&self) -> &evani_procedural::AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[evani_procedural::ParamSpec] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        &[evani_procedural::REALISM, GOTHIC]
    }

    fn generate(&self, v: &Values, seed: u64, style: &str) -> Output {
        if style == GOTHIC {
            evani_procedural::FnAsset { info: self.0.info, params: self.0.params, make: |v, s| generate_styled(v, s, GOTHIC) }.generate(v, seed, style)
        } else {
            self.0.generate(v, seed, style)
        }
    }
}

/// The short grass block's blades over the range between `min` and `max`
/// (plan m, the asset's own frame): a lawn patch (evani-grass's kind for the
/// short grass; its recipe is the block's, set by the scene or game) on the
/// ground as the asset draws it, the blades sunk out of sight wherever
/// `grows(point, normal)` says no (outside the cover's mask). A game hands it
/// to `Grass::add_patch_on(patch, n, &heights)` round its player.
#[cfg(feature = "host-grass")]
pub fn lawn_patch(r: &Range, min: [f32; 2], max: [f32; 2], at: [f32; 3], n: usize, grows: &dyn Fn([f32; 3], [f32; 3]) -> bool) -> (evani_grass::Patch, usize, Vec<f32>) {
    let n = n.clamp(2, 129);
    let mut h = Vec::with_capacity(n * n);
    for j in 0..n {
        for i in 0..n {
            let x = min[0] + (max[0] - min[0]) * i as f32 / (n - 1) as f32;
            let z = min[1] + (max[1] - min[1]) * j as f32 / (n - 1) as f32;
            let y = r.ground_at(x, z);
            let ok = grows([x, y, z], r.normal(x, z));
            h.push(if ok { y + at[1] + 0.005 } else { y + at[1] - 3.0 });
        }
    }
    let patch = evani_grass::Patch::new(evani_grass::Kind::Lawn, [at[0] + min[0], at[2] + min[1]], [at[0] + max[0], at[2] + max[1]]).feather(0.0);
    (patch, n, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range() -> (Values, Range) {
        let v = Values::defaults(&PARAMS);
        let r = Range::new(&v, 1);
        (v, r)
    }

    /// The massif's square is left open and its border lines are grid lines,
    /// at its base, so the merged massif fills it edge to edge.
    #[test]
    fn the_massifs_square_is_open_and_settled_at_its_base() {
        let (v, r) = range();
        assert!((r.half - 2200.0).abs() < 1e-3);
        for b in [-2200.0f32, 2200.0] {
            assert!(r.xs.iter().any(|x| (x - b).abs() < 1e-2), "x line at {b}");
            assert!(r.zs.iter().any(|z| (z - b).abs() < 1e-2), "z line at {b}");
        }
        for k in 0..40 {
            let t = k as f32 / 39.0 * 4400.0 - 2200.0;
            for (x, z) in [(t, 2200.0), (t, -2200.0), (2200.0, t), (-2200.0, t)] {
                assert!(r.ground_at(x, z) < 0.5, "the border at {x} {z}: {}", r.ground_at(x, z));
            }
        }
        let Output::Parts(ps) = generate(&v, 1) else { panic!("parts") };
        for p in &ps {
            for t in p.mesh.indices.as_chunks::<3>().0 {
                let c = |k: usize| p.mesh.vertices[t[k] as usize];
                let (cx, cz) = ((c(0)[0] + c(1)[0] + c(2)[0]) / 3.0, (c(0)[2] + c(1)[2] + c(2)[2]) / 3.0);
                assert!(!r.in_massif(cx, cz), "a triangle in the massif's square at {cx} {cz}");
            }
        }
    }

    /// A range: a line of peaks behind the massif, passes between them well
    /// under them, the peaks over the tree line and under the massif's
    /// summit; the upland in front; inside a landscape's budget with the
    /// massif merged.
    #[test]
    fn a_line_of_peaks_and_passes() {
        let (v, r) = range();
        let crest: Vec<f32> = (-60..=60).map(|k| {
            let x = k as f32 * 200.0;
            (-1500..=1500).step_by(100).map(|d| r.ground_at(x, r.crest_z(x) + d as f32)).fold(0.0, f32::max)
        }).collect();
        let peaks = (1..crest.len() - 1).filter(|&k| crest[k] > crest[k - 1] && crest[k] >= crest[k + 1] && crest[k] > 700.0).count();
        let top = r.top();
        println!("top {top}, peaks over 700 m {peaks}, crest {:?}", crest.iter().step_by(6).map(|h| *h as i32).collect::<Vec<_>>());
        assert!(peaks >= 5, "{peaks} peaks");
        assert!(top > 900.0 && top < 1500.0, "{top}");
        let lowest_pass = crest[20..100].iter().copied().fold(f32::MAX, f32::min);
        assert!(lowest_pass < top * 0.75, "passes {lowest_pass}");
        let o = generate(&v, 1);
        assert!(o.is_valid());
        let (lo, _) = o.bounds().unwrap_or(([0.0; 3], [0.0; 3]));
        assert!(lo[1] > -1e-3, "{}", lo[1]);
        assert!(o.triangles() < 400_000, "{} triangles", o.triangles());
        // The upland in front, where a player stands under the range.
        let front = r.ground_at(6000.0, 5000.0);
        assert!(front > 120.0 && front < 700.0, "{front}");
    }

    /// The Gothic range (column 212): sharper peaks than the photoreal one,
    /// still a line of peaks and passes with the massif's square open, inside
    /// an object's 100 000 triangles at the High tier.
    #[test]
    fn the_gothic_range_fits_its_budget() {
        let v = Values::defaults(&PARAMS);
        let r = Range::new_styled(&v, 1, GOTHIC);
        let o = generate_styled(&v, 1, GOTHIC);
        assert!(o.is_valid());
        let tris = o.triangles();
        let top = r.top();
        println!("gothic: {tris} triangles, top {top}");
        assert!(tris < 100_000, "{tris} triangles");
        assert!(top > 1000.0 && top < 2400.0, "{top}");
        let crest: Vec<f32> = (-60..=60).map(|k| {
            let x = k as f32 * 200.0;
            (-1500..=1500).step_by(100).map(|d| r.ground_at(x, r.crest_z(x) + d as f32)).fold(0.0, f32::max)
        }).collect();
        let lowest_pass = crest[20..100].iter().copied().fold(f32::MAX, f32::min);
        assert!(lowest_pass < top * 0.6, "passes {lowest_pass}");
        let Output::Parts(ps) = o else { panic!("parts") };
        for p in &ps {
            for t in p.mesh.indices.as_chunks::<3>().0 {
                let c = |k: usize| p.mesh.vertices[t[k] as usize];
                let (cx, cz) = ((c(0)[0] + c(1)[0] + c(2)[0]) / 3.0, (c(0)[2] + c(1)[2] + c(2)[2]) / 3.0);
                assert!(!r.in_massif(cx, cz), "a triangle in the massif's square at {cx} {cz}");
            }
        }
        // The photoreal drawing is unchanged by the style.
        assert_eq!(generate(&v, 1).triangles(), generate_styled(&v, 1, "").triangles());
        assert!(!Range::new(&v, 1).gothic);
    }

    /// The drawn ground is what the grid's triangles draw.
    #[test]
    fn the_ground_is_the_drawn_grid() {
        let (_, r) = range();
        let nx = r.xs.len();
        for (i, j) in [(10usize, 10usize), (200, 100), (300, 250)] {
            let (x, z) = (r.xs[i], r.zs[j]);
            assert!((r.ground_at(x, z) - r.h[j * nx + i]).abs() < 1e-3);
        }
    }
}
