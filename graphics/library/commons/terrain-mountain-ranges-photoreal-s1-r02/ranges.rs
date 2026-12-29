//! Mountain ranges (`terrain-mountain-ranges`, Evani.commons column 120,
//! 2026-11-26): a line of peaks and passes running across the land, built
//! from its blocks (catalog/procedural/blocks.json): the Mountains block's
//! massif merged in, the dynamic sky dome and the distance fog its parts.
//!
//! Round 2: the range is one continuous chain, not a massif with a ridge
//! behind it. Twenty-odd sharp peaks stand along one curved spine 40 km
//! long, up to 2.5 km (3 km at the head) over the valley floor, passes (cols) between them at
//! about half their height, side spurs and gullies running down both flanks,
//! two dominant peaks at the middle where the main valley comes up to the
//! chain. Foothills rise either side of that valley; its floor climbs
//! gently towards the chain with a stream down its middle, out to the
//! lowland at the valley's mouth, where the merged massif stands as a
//! foothill. The land runs into the massif's square at its base level over
//! several kilometres, with no raised rim, so the square never shows as a
//! pad.
//!
//! The asset draws only the range's own land: rock and its darker strata,
//! stony debris soil above the tree line and at the feet of the faces, the
//! forest's dark floor, the meadows' grassy humus, the massif's own humus in
//! a ragged fringe at its foot and the stream's gravel, each cover in each
//! height band its own part. It leaves the massif's square open (`massif`:
//! the Mountains block's own `size`) and meets the massif's settled border
//! at its base (y = 0). Everything else on it is the massif's own blocks,
//! which the merge brings along (evani_procedural::compose, "a merged block
//! with links of its own"): its snow and moss laid on these parts band by
//! band by their masks, its forest, boulders, shrubs and short grass, its
//! scree. Nothing here draws a block's content.
//!
//! The grid is a tensor grid (no cracks): finest over the valley, the
//! chain's middle and the massif's square, growing cell by cell out along
//! the chain and then out to the plains; the massif's border lines are grid
//! lines. [`Range::ground_at`] is exactly the drawn ground, so a scene or
//! game stands its player and lays its blocks on it.

use evani_procedural::surface::presets as sp;
use evani_procedural::{Output, ParamSpec as P, Part, Surface, Values, geo, noise};

type Mesh = evani_render::mesh::Mesh;

/// The rock colour (linear): the Mountains block's own weathered granite
/// grey, so the range and its massif are one rock.
pub const ROCK: [f32; 3] = [0.28, 0.285, 0.295];

pub const PARAMS: [P; 12] = [
    P::num("size", 120_000.0, 8_000.0, 120_000.0).unit("m").describe("Width of the square of land the range runs across (m): the plains round it run out to its edge"),
    P::num("length", 40_000.0, 6_000.0, 70_000.0).unit("m").describe("How far the line of peaks runs (m)"),
    P::num("height", 2_500.0, 50.0, 4_000.0).unit("m").describe("Its highest peaks over the valley floor at their feet (m)"),
    P::num("peak_spacing", 1_800.0, 400.0, 8_000.0).unit("m").describe("Distance between peaks along the range (m)"),
    P::num("ruggedness", 0.75, 0.0, 1.0).describe("How sharp and broken the crests are and how deeply gullies cut the flanks"),
    P::color("color", ROCK).describe("Rock colour"),
    P::num("rock", 0.55, 0.0, 1.0).describe("Bare rock: from only the steepest faces (0) to most of the high ground (1)"),
    P::num("forest", 0.72, 0.0, 1.0).describe("How much of the land under the tree line is forest floor (the rest meadow)"),
    P::num("tree_line", 1_900.0, 100.0, 3_500.0).unit("m").describe("Where the forest floor gives way to stony alpine soil (m over the massif's base)"),
    P::num("upland", 750.0, 0.0, 2_000.0).unit("m").describe("The foothills either side of the main valley (m over its floor)"),
    P::num("massif", 4_400.0, 0.0, 12_000.0).unit("m").describe("Width of the square left open at the middle for the merged Mountains massif (its own size; 0: none)"),
    P::num("valley", 7_000.0, -20_000.0, 20_000.0).unit("m").describe("Where the main valley runs up into the range (m east of the massif's middle; the chain is centred on it)"),
];

/// How far behind the massif's middle (-z) the spine runs at the valley's
/// head (m): the massif stands in the lowland at the valley's mouth.
pub const CREST_BACK: f32 = 17_000.0;
/// Grid cells across half the massif's square at mesh density 1 (64.7 m).
const HALF_CELLS: f32 = 34.0;
/// How fast the cells grow out along the chain (each cell this much wider),
/// up to [`MID_CELL`]; past the chain's ends they grow by [`GROW_FAR`].
const GROW: f32 = 1.05;
const MID_CELL: f32 = 320.0;
const GROW_FAR: f32 = 1.16;
/// The valley floor's flat half width and how far its sides rise (m).
const FLOOR_HALF: f32 = 1_100.0;
const SIDE: f32 = 3_500.0;
/// The valley floor's height at the chain's foot over the lowland (m).
const FLOOR_RISE: f32 = 650.0;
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

/// The paints (linear). Stony soil, gravel and humus are the Mountains
/// block's own (its land drawn from its blocks), so the range and the
/// massif meet in one ground; the meadows' grassy humus and the forest's
/// dark floor are the range's, cool green as the reference's.
const STONY: [f32; 3] = [0.11, 0.106, 0.098];
const GRAVEL: [f32; 3] = [0.19, 0.188, 0.18];
const HUMUS: [f32; 3] = [0.04, 0.036, 0.022];
const MEADOW: [f32; 3] = [0.044, 0.066, 0.031];
const FOREST: [f32; 3] = [0.016, 0.036, 0.02];
const ROCK_BED: [f32; 3] = [0.22, 0.222, 0.232];
const BARE_ROCK: f32 = 0.5;

/// One peak along the spine: plan x, its offset off the spine (z), its
/// height (share of `height`) and its foot's radius (m).
#[derive(Debug, Clone, Copy)]
struct Peak {
    x: f32,
    dz: f32,
    amp: f32,
    r: f32,
}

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
    /// Where the main valley comes up to the chain (x, m).
    pub vx: f32,
    /// Half the massif's square (m; 0: none).
    pub half: f32,
    seed: u32,
    peaks: Vec<Peak>,
    /// The grid's lines and heights (row by row, z then x).
    pub xs: Vec<f32>,
    pub zs: Vec<f32>,
    pub h: Vec<f32>,
}

/// Grid lines from `lo` to `hi`: `step` apart (on its multiples) over
/// [`core_lo`, `core_hi`], growing by [`GROW`] a cell out to [`MID_CELL`]
/// over [`mid_lo`, `mid_hi`] and by [`GROW_FAR`] past it; `must` lines are
/// put in (and lines closer than a third of their cell to one dropped).
fn axis(lo: f32, hi: f32, core: [f32; 2], mid: [f32; 2], step: f32, must: &[f32]) -> Vec<f32> {
    let step = step.max(1.0);
    let (k0, k1) = ((core[0].max(lo) / step).ceil() as i64, (core[1].min(hi) / step).floor() as i64);
    let grow = |x: f32, s: f32, out: bool| -> f32 {
        let inside = if out { x < mid[1] } else { x > mid[0] };
        if inside { (s * GROW).min(MID_CELL.max(step)) } else { s * GROW_FAR }
    };
    let mut lines: Vec<f32> = (k0..=k1).map(|k| k as f32 * step).collect();
    let (mut x, mut s) = (k0 as f32 * step, step);
    loop {
        s = grow(x, s, false);
        if x - s <= lo + s * 0.5 {
            break;
        }
        x -= s;
        lines.push(x);
    }
    lines.push(lo);
    let (mut x, mut s) = (k1 as f32 * step, step);
    loop {
        s = grow(x, s, true);
        if x + s >= hi - s * 0.5 {
            break;
        }
        x += s;
        lines.push(x);
    }
    lines.push(hi);
    lines.sort_by(f32::total_cmp);
    lines.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    for &m in must {
        if m <= lo || m >= hi || lines.iter().any(|l| (l - m).abs() < 1e-2) {
            continue;
        }
        let i = lines.partition_point(|l| *l < m);
        let cell = lines[i] - lines[i - 1];
        lines.insert(i, m);
        // Drop a neighbour that ends up a sliver (never a must line).
        let near = |l: f32| (l - m).abs() < cell / 3.0 && !must.iter().any(|q| (q - l).abs() < 1e-2);
        if i + 1 < lines.len() - 1 && near(lines[i + 1]) {
            lines.remove(i + 1);
        }
        if i > 1 && near(lines[i - 1]) {
            lines.remove(i - 1);
        }
    }
    lines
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
        let size = v.f("size").max(1000.0);
        let len = v.f("length").clamp(1000.0, size * 0.9);
        let spacing = v.f("peak_spacing").max(100.0);
        let half = (v.f("massif") * 0.5).clamp(0.0, size * 0.3);
        let vx = v.f("valley").clamp(-size * 0.3, size * 0.3);
        // The peaks along the spine, jittered, each its own height and
        // foot; the two at the valley's head the highest, side by side.
        let n = (len * 0.5 / spacing).ceil() as i32;
        let peaks = (-n..=n)
            .map(|k| {
                let r = |c: u32| noise::hash2(k, c as i32, seed ^ 0x7261_6e67);
                let head = k == 0 || k == 1;
                let x = vx + (k as f32 - 0.5 + if head { 0.0 } else { 0.5 * (r(1) - 0.5) }) * spacing;
                let amp = match k {
                    0 => 1.0,
                    1 => 0.95,
                    _ => 0.5 + 0.34 * r(2),
                };
                let dz = if head { -250.0 * k as f32 } else { 900.0 * (r(4) - 0.5) };
                Peak { x, dz, amp, r: spacing * (1.55 + 0.45 * r(3)) * if head { 1.25 } else { 1.0 } }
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
            vx,
            half,
            seed,
            peaks,
            xs: Vec::new(),
            zs: Vec::new(),
            h: Vec::new(),
        };
        let d = v.density().clamp(0.25, 1.0);
        let step = if half > 1.0 { half / (HALF_CELLS * d).round().max(4.0) } else { 64.7 / d };
        let s2 = size * 0.5;
        let must = if half > 1.0 { vec![-half, half] } else { Vec::new() };
        let (wing_lo, wing_hi) = (vx - len * 0.5 - 4000.0, vx + len * 0.5 + 4000.0);
        r.xs = axis(-s2, s2, [vx - 8000.0, vx + 8000.0], [wing_lo, wing_hi], step, &must);
        r.zs = axis(-s2, s2, [-CREST_BACK - 3500.0, -4500.0], [-CREST_BACK - 9000.0, 14_000.0], step, &must);
        let mut h = Vec::with_capacity(r.xs.len() * r.zs.len());
        for &z in &r.zs {
            for &x in &r.xs {
                h.push(r.height(x, z));
            }
        }
        r.h = h;
        r
    }

    /// The spine's line: its z (m) at `x`, behind the massif (-z), the wings
    /// swinging forward.
    pub fn crest_z(&self, x: f32) -> f32 {
        let u = (x - self.vx) / (self.len * 0.5);
        -CREST_BACK + 0.1 * self.len * u * u + 600.0 * (noise::value2(x / 7000.0, 0.5, self.seed ^ 0x11) - 0.5) * 2.0
    }

    /// The main valley's line: its x (m) at `z`, winding a little.
    pub fn valley_x(&self, z: f32) -> f32 {
        self.vx + 700.0 * (z / 5200.0 + 1.3).sin() + 260.0 * (z / 1700.0).sin()
    }

    /// How far (plan m) a point lies outside the massif's square (0 inside).
    pub fn outside(&self, x: f32, z: f32) -> f32 {
        if self.half <= 0.0 {
            return f32::MAX;
        }
        let (dx, dz) = ((x.abs() - self.half).max(0.0), (z.abs() - self.half).max(0.0));
        dx.hypot(dz)
    }

    /// Whether a point is inside the massif's square (the merged block's).
    pub fn in_massif(&self, x: f32, z: f32) -> bool {
        self.half > 0.0 && x.abs() < self.half && z.abs() < self.half
    }

    /// How far (plan m) a point lies outside the fine grid (where its cells
    /// start to grow).
    fn past_core(&self, x: f32, z: f32) -> f32 {
        let (x0, x1) = (self.vx - 8000.0, self.vx + 8000.0);
        let (z0, z1) = (-CREST_BACK - 3500.0, -4500.0);
        let dx = (x0 - x).max(x - x1).max(0.0);
        let dz = (z0 - z).max(z - z1).max(0.0);
        dx.hypot(dz)
    }

    /// How far the main valley reaches at `z` (0..1): from the chain's foot
    /// out past the massif to the lowland.
    fn valley_reach(&self, z: f32) -> f32 {
        noise::smoothstep(-CREST_BACK + 2500.0, -CREST_BACK + 5000.0, z) * (1.0 - noise::smoothstep(8000.0, 14_000.0, z))
    }

    /// How far (plan m) a point lies from the main valley's floor line (its
    /// stream), where the valley reaches.
    pub fn stream_dist(&self, x: f32, z: f32) -> f32 {
        if self.valley_reach(z) < 0.5 {
            return f32::MAX;
        }
        (x - self.valley_x(z)).abs()
    }

    /// The chain (m over the valley floor) at a point: the spine at its
    /// passes' height, the peaks' sharp cones on it, spurs and gullies down
    /// its flanks.
    fn chain(&self, x: f32, z: f32) -> f32 {
        let s = self.seed;
        let u = ((x - self.vx) / (self.len * 0.5)).abs();
        let taper = 1.0 - noise::smoothstep(0.78, 1.12, u);
        if taper <= 0.0 {
            return 0.0;
        }
        let wob = 450.0 * noise::fbm2(x / 3800.0, z / 3800.0, s ^ 0x21, 3, 2.0, 0.5);
        let d = z - self.crest_z(x) + wob;
        // The spine at the passes' height: both flanks, the near (+z) one
        // a little steeper.
        let w = if d < 0.0 { 6200.0 } else { 5600.0 };
        let t = (d.abs() / w).min(1.0);
        let spine = 0.5 * (1.0 - t).powf(1.9);
        // The peaks: broad feet and steep middles under snowy shoulders (the
        // crags below give each its pointed tip).
        let mut peak = 0.0f32;
        for p in &self.peaks {
            let dx = x - p.x;
            if dx.abs() > p.r {
                continue;
            }
            let dz = z - (self.crest_z(p.x) + p.dz) + 0.6 * wob;
            let q = (dx * dx + 0.7 * dz * dz).sqrt() / p.r;
            if q < 1.0 {
                let cone = (1.0 - q).powf(1.3);
                let dome = 1.0 - q * q * (3.0 - 2.0 * q);
                peak = peak.max(p.amp * (0.35 * cone + 0.65 * dome));
            }
        }
        let f = spine.max(peak) + 0.18 * spine.min(peak);
        // Spurs: ridged noise stretched down the flanks, so its crests run
        // from the spine down to the valleys, gullies between them; less on
        // the summits so the horns keep their points.
        let along = x / 1250.0 + 0.25 * d / 1250.0;
        let spur = noise::ridged2(along, d / 2600.0, s ^ 0x31, 4);
        let keep = noise::smoothstep(0.45, 0.8, f);
        let f = f * (0.62 + 0.5 * spur * spur + keep * 0.25 * (1.0 - spur * spur)).min(1.1);
        // Aretes and crags, and gullies cut down the faces.
        let crags = noise::ridged2(x / 300.0, z / 300.0, s ^ 0x33, 4) - 0.5;
        let gullies = noise::eroded(x / 1400.0, z / 1400.0, s ^ 0x35, 6);
        let f = f + self.rug * (0.1 * crags * f.powf(0.6) + 0.09 * gullies * f);
        let hc = (f.max(0.0).powf(1.15) * self.height * taper).max(0.0);
        // The strata's benches on the upper faces: ledges where snow lies
        // between steeper rock steps (each bed its own thickness).
        let up = noise::smoothstep(0.3 * self.height, 0.55 * self.height, hc) * self.rug;
        if up <= 0.0 {
            return hc;
        }
        let bed = 150.0 + 50.0 * noise::fbm2(x / 2500.0, z / 2500.0, s ^ 0x37, 2, 2.0, 0.5);
        let t = hc / bed;
        let benched = (t.floor() + noise::smoothstep(0.35, 0.85, t - t.floor())) * bed;
        hc + (benched - hc) * 0.7 * up
    }

    /// The valley floor (m over the massif's base): the lowland round the
    /// massif, rising towards the chain.
    fn floor(&self, x: f32, z: f32) -> f32 {
        let rise = FLOOR_RISE * noise::smoothstep(-1500.0, -9000.0, z);
        let roll = 35.0 * noise::fbm2(x / 1800.0, z / 1800.0, self.seed ^ 0x41, 3, 2.0, 0.5) + 70.0 * evani_procedural::land::rolling(x / 6000.0, z / 6000.0, self.seed ^ 0x2f, 4, 0.5);
        rise + roll.max(-30.0)
    }

    /// The foothills (m over the floor): broken ridges either side of the
    /// main valley, higher towards the chain, low round the massif, rolling
    /// plains far out.
    fn foothills(&self, x: f32, z: f32) -> f32 {
        let s = self.seed;
        let reach = self.valley_reach(z);
        let off = (x - self.valley_x(z)).abs();
        let side = 1.0 - reach * (1.0 - noise::smoothstep(FLOOR_HALF, FLOOR_HALF + SIDE, off));
        let ridges = 0.5 + 0.5 * noise::ridged2(x / 3300.0, z / 3300.0, s ^ 0x45, 4);
        let lumps = 0.75 + 0.35 * noise::fbm2(x / 8000.0, z / 8000.0, s ^ 0x47, 3, 2.0, 0.5);
        // Higher towards the spine (on its near side), low round the massif.
        let d = z - self.crest_z(x);
        let near = 0.55 + 0.75 * (1.0 - noise::smoothstep(4000.0, 18_000.0, d.abs()));
        let massif = noise::smoothstep(600.0, 5000.0, self.outside(x, z));
        let r_mid = (x - self.vx).hypot(z + CREST_BACK * 0.5);
        let far = 1.0 - 0.7 * noise::smoothstep(22_000.0, 40_000.0, r_mid);
        self.upland * ridges * lumps * near * side * massif * far
    }

    /// The land's height (m) at a point, as the continuous shape (the grid
    /// samples it; [`Self::ground_at`] is the drawn ground).
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let out = self.outside(x, z);
        let mut h = self.floor(x, z) + self.foothills(x, z) + self.chain(x, z);
        // The stream cut a few metres into the valley floor.
        let sd = self.stream_dist(x, z);
        h -= 7.0 * (1.0 - noise::smoothstep(20.0, 90.0, sd));
        // Run into the massif's base along its square over kilometres (its
        // own border settles flat there): no rim, no pad.
        h *= noise::smoothstep(0.0, 2600.0, out);
        h.max(0.0)
    }

    /// The ground (m) at a point exactly as the asset draws it: the grid's
    /// triangle under it (outside the land, the nearest edge).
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

    /// How much the land wants forest at a point (0..1): in broad stands
    /// under the tree line, on the slopes more than on the valley floor,
    /// meadows between.
    pub fn forest_at(&self, x: f32, z: f32) -> f32 {
        let n = noise::fbm2(x / 950.0, z / 950.0, self.seed ^ 0x51, 4, 2.0, 0.55) * 0.5 + 0.5;
        let fine = noise::fbm2(x / 380.0, z / 380.0, self.seed ^ 0x53, 2, 2.0, 0.5) * 0.08;
        let h = self.ground_at(x, z);
        let lift = noise::smoothstep(25.0, 220.0, h - self.floor(x, z));
        let under = 1.0 - noise::smoothstep(self.line - 160.0, self.line, h);
        noise::smoothstep(0.5, 0.58, n + fine + 0.6 * (self.forest - 0.5) + 0.22 * lift - 0.08) * under
    }

    /// The cover at a triangle's middle `c` with face normal `n`.
    fn class(&self, c: [f32; 3], n: [f32; 3]) -> usize {
        let (x, y, z) = (c[0], c[1], c[2]);
        let slope = n[1].clamp(-1.0, 1.0).acos().to_degrees();
        let wob = noise::fbm2(x / 300.0, z / 300.0, self.seed ^ 0x61, 3, 2.0, 0.5);
        let line = self.line + 160.0 * wob;
        if self.stream_dist(x, z) < 34.0 + 10.0 * wob && slope < 14.0 {
            return L_GRAVEL;
        }
        let steep = 43.0 - 12.0 * self.rock + 5.0 * wob;
        if slope > steep || (y > line + 250.0 && slope > 27.0 - 8.0 * self.rock) {
            // The strata's darker beds, tilted a little along the range.
            let bed = ((y + 0.03 * x + 40.0 * wob) / 70.0).rem_euclid(1.0);
            return if bed < 0.3 { L_ROCK_DARK } else { L_ROCK };
        }
        if y > line {
            return L_STONY;
        }
        // Debris at the feet of the faces over the forest: stony aprons.
        if y > line - 350.0 && slope > steep - 9.0 {
            return L_STONY;
        }
        // At the massif's foot its own humus, out past its square in a
        // ragged fringe a few hundred metres wide, so its ground runs on
        // into the range's (a narrow fringe: the massif's own foot is humus).
        let near = self.outside(x, z);
        let blot = noise::fbm2(x / 520.0, z / 520.0, self.seed ^ 0x63, 3, 2.0, 0.5);
        if near < 140.0 + 240.0 * blot {
            return L_HUMUS;
        }
        // Past the fine grid, where cells grow to hundreds of metres, the
        // stands thin to the plains' meadow and broad far forests.
        let far = noise::smoothstep(0.0, 6000.0, self.past_core(x, z));
        let f = self.forest_at(x, z);
        let broad = noise::fbm2(x / 9000.0, z / 9000.0, self.seed ^ 0x65, 2, 2.0, 0.5) * 0.5 + 0.5;
        let want = if far > 0.5 { if broad > 0.3 { 1.0 } else { 0.0 } } else { f };
        if want > 0.5 { L_FOREST } else { L_MEADOW }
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
    let r = Range::new(v, seed);
    let ground = r.mesh();
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for vx in &ground.vertices {
        lo = lo.min(vx[1]);
        hi = hi.max(vx[1]);
    }
    let span = (hi - lo).max(1e-3);
    let band = |y: f32| (((y - lo) / span * BANDS as f32) as usize).min(BANDS - 1);
    let split = evani_procedural::detail::split_by(&ground, LAND * BANDS, |c, n| r.class(c, n) * BANDS + band(c[1]));
    let paint = |k: usize, s: u32| -> Surface {
        match k {
            L_ROCK => sp::ROCK_LIMESTONE.tint(v.color("color").map(|c| c * BARE_ROCK)).seed(seed).scale(14.0),
            L_ROCK_DARK => sp::ROCK_LIMESTONE.tint(ROCK_BED.map(|c| c * BARE_ROCK)).seed(seed ^ 0x56).scale(14.0),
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
    /// at its base, so the merged massif fills it edge to edge; the land
    /// round it rises gently (no rim).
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
                // No rim: 1.5 km out from the square the land has risen
                // only gently (under 12 degrees on average).
                let (ox, oz) = (x.signum() * if x.abs() >= 2200.0 { 1500.0 } else { 0.0 }, z.signum() * if z.abs() >= 2200.0 { 1500.0 } else { 0.0 });
                let near = r.ground_at(x + ox, z + oz);
                assert!(near < 0.21 * ox.hypot(oz), "a rim at {} {}: {near}", x + ox, z + oz);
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

    /// A range: a continuous chain of 15 to 25 sharp peaks along the spine,
    /// passes between them well under them, 2.5 km and more of relief over
    /// the valley floor; the valley floor in front; inside a landscape's
    /// budget with the massif merged.
    #[test]
    fn a_chain_of_peaks_and_passes() {
        let (v, r) = range();
        let crest: Vec<f32> = (-110..=110)
            .map(|k| {
                let x = r.vx + k as f32 * 200.0;
                (-2500..=2500).step_by(100).map(|d| r.ground_at(x, r.crest_z(x) + d as f32)).fold(0.0, f32::max)
            })
            .collect();
        let top = r.top();
        let peaks = (2..crest.len() - 2).filter(|&k| crest[k] > crest[k - 1] && crest[k] >= crest[k + 1] && crest[k] > crest[k - 2] && crest[k] >= crest[k + 2] && crest[k] > 1300.0).count();
        println!("top {top}, peaks over 1300 m {peaks}, crest {:?}", crest.iter().step_by(5).map(|h| *h as i32).collect::<Vec<_>>());
        assert!((15..=30).contains(&peaks), "{peaks} peaks");
        let floor = r.ground_at(r.valley_x(-6000.0), -6000.0);
        assert!(top - floor > 2400.0 && top < 4200.0, "top {top} over floor {floor}");
        let lowest_pass = crest[60..160].iter().copied().fold(f32::MAX, f32::min);
        assert!(lowest_pass < top * 0.7, "passes {lowest_pass}");
        let o = generate(&v, 1);
        assert!(o.is_valid());
        let (lo, _) = o.bounds().unwrap_or(([0.0; 3], [0.0; 3]));
        assert!(lo[1] > -1e-3, "{}", lo[1]);
        println!("{} triangles, grid {} x {}", o.triangles(), r.xs.len(), r.zs.len());
        assert!(o.triangles() < 360_000, "{} triangles", o.triangles());
    }

    /// The valley: a floor between foothills, its stream the lowest line
    /// across it, the foothills either side hundreds of metres higher.
    #[test]
    fn a_valley_runs_up_to_the_chain() {
        let (_, r) = range();
        for z in [-10_000.0f32, -8000.0, -6000.0] {
            let c = r.valley_x(z);
            let floor = r.ground_at(c, z);
            let sides = [r.ground_at(c - 4500.0, z), r.ground_at(c + 4500.0, z)];
            println!("z {z}: floor {floor}, sides {sides:?}");
            assert!(sides.iter().all(|s| *s > floor + 150.0), "z {z}: floor {floor}, sides {sides:?}");
            assert!(r.ground_at(c + 400.0, z) - floor < 80.0, "z {z}: the floor is not flat");
        }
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
