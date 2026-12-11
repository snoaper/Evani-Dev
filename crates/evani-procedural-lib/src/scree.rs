//! Scree slopes (rocks-scree-slopes; the Asset Studio scree slopes session,
//! column 27, 2026-11-08): a photoreal talus slope at the foot of a rock
//! wall, as a player stands on it.
//!
//! A wall of foliated schist stands at the slope's head: one continuous
//! broken face of beds stepped back one by one, cut by joints into blocks
//! with deep fissures between them, each block's face a planar break of its
//! own, the beds' partings dark lines, the rock grey with rust in patches.
//! Rock ribs run down from it between the chutes. The scree lies at its
//! angle of repose (34 degrees at the default), steepest under the wall and
//! easing towards its toe, heaped into cones under the chutes, and runs out
//! past the toe into a hummocky apron where the biggest blocks come to rest.
//! The slope's foot may turn round (`curve`) so the talus lines a cirque's
//! bowl. On the gravel bed lie stones of every size as real geometry:
//! angular slabs and blocks lying flat along the slope, sunk among each
//! other, small sharp chips between them, the big blocks further down (fall
//! sorting); each a broken stone of the jagged rock formation's kind
//! (`crate::jagged_rocks::blade`: fracture faces, stepped foliation and
//! fresh chips on the big ones). Mats of dwarf shrub hold on where the scree
//! is still.
//!
//! The stones are four rocks in the stone recipe's variant 11 (as the jagged
//! rock formation's): a grey schist, a dark schist with white quartz veins,
//! a grey stone with rusty lichen and iron patches and a pale quartzite; the
//! bed is the ground recipe's scree gravel. A game that lists `stone` and
//! `ground` draws what the library shows.
//!
//! Detail follows the player (`focus_x`, `focus_z`, `focus_radius`, as the
//! mountains' forest): round that point the ground's mesh is finer and the
//! stones lie clast on clast down to chips; further out the bed's paint
//! carries the fines and only cobbles and blocks stand on it. The asset is
//! built in the slope's own frame (the slope falls towards +x, its foot runs
//! along z, the toe at y = 0) and then bent round by `curve`; the focus is
//! in that frame ([`Slope::warp`] gives where a point of it lands).
//!
//! Evani.commons column 95, round 1 (2026-11-25; the locked reference is the
//! scree alone, from a standing player, no sky, wall or plants): by default
//! the slope stands alone (`cliff` 0, `moss` 0, `rust` 0) in grey limestone
//! (a mid grey, a darker grey crossed by white calcite veins, a pale grey),
//! on a steeper, more even profile (36 degrees under the head easing to 31
//! at the toe). Every stone is an exact broken block ([`broken`]: the
//! intersection of its fracture planes, so each face is one flat fracture
//! face and each edge is crisp, for a few dozen triangles), lying clast on
//! clast round the player, sorted into bands of bigger and smaller stones
//! across the fall line ([`Slope::band`]), the whole asset inside 100,000
//! triangles at High (Evani.commons' budget for this item). The blocks of the
//! tree (Medium rocks, `catalog/procedural/blocks.json`) are scattered over it
//! by the engine's composition, never drawn here.

//!
//! Evani.commons column 186, round 1 (2026-12-01; column 95's round left
//! bare bed between the stones, no sorting to be seen and slabs too big): the
//! stones lie on lattices of their own sizes ([`SIZES`]), one stone to a
//! lattice point, so stones of a size lie clast against clast and cover the
//! bed; [`Slope::stone_size`] sorts them: bands of blocks and of small
//! stones down the fall line and a run-out of the biggest blocks at the toe
//! ([`Slope::runout`]); rubble fills some of the gaps between the blocks,
//! the rest stay dark. Round the player every stone has all its breaks and
//! some slabs carry what is left of the bed above them ([`stepped`]);
//! further out they are plainer blocks, then chips of three or four faces
//! ([`tent`]), thinning over the bed's painted stones ([`Rings`]). The
//! covered radius is `focus_radius`, or as much of it as the budget of
//! 100,000 triangles allows ([`fit`]). No stone draws its bed side.

use evani_procedural::geo::{self, Mesh};
use evani_procedural::shapes as sh;
use evani_procedural::surface::{Surface, presets};
use evani_procedural::{Output, ParamSpec as P, Part, Values, detail, noise};

/// The library colour param's default: at it every stone keeps its own.
pub const COLOR: [f32; 3] = [0.3, 0.29, 0.27];

pub const PARAMS: [P; 16] = [
    P::num("size", 120.0, 6.0, 400.0).unit("m").describe("Width of the slope along its foot (m)"),
    P::num("length", 48.0, 4.0, 200.0).unit("m").describe("How far the scree runs out from the wall's foot to its toe (m, level)"),
    P::num("slope", 0.68, 0.2, 1.0).describe("Steepness as rise per metre (0.68: scree's angle of repose, 34 degrees)"),
    P::num("cliff", 0.0, 0.0, 60.0).unit("m").describe("Height of the rock wall the scree has fallen from (m; 0: none, the slope alone)"),
    P::num("stones", 1.0, 0.0, 2.0).describe("How thickly stones and blocks lie on the gravel (0: bare gravel)"),
    P::num("block", 1.6, 0.3, 4.0).unit("m").describe("Largest fallen block (m)"),
    P::color("color", COLOR).describe("Rock colour (at its default each stone keeps its own)"),
    P::num("rust", 0.0, 0.0, 1.0).describe("Share of rusty, lichen-stained stones (0: clean grey limestone)"),
    P::num("moss", 0.0, 0.0, 1.0).describe("Mats of dwarf shrub on the stiller scree (0: none)"),
    P::num("focus_x", 0.0, -200.0, 200.0).unit("m").describe("Where a player stands (x across the slope, m from the middle, in the slope's own frame): round it every stone is drawn"),
    P::num("focus_z", 0.0, -200.0, 200.0).unit("m").describe("Where a player stands (z along the slope's foot, m from the middle)"),
    P::num("focus_radius", 24.0, 4.0, 80.0).unit("m").describe("How far round the player's point the ground is fine and the stones lie close"),
    P::num("curve", 0.0, 0.0, 180.0).unit("deg").describe("How far the slope's foot turns round over its width (degrees): 0 straight, more lines a cirque's bowl"),
    P::num("apron", 20.0, 0.0, 150.0).unit("m").describe("A hummocky debris apron past the toe, where the biggest blocks come to rest (m)"),
    P::num("focus_heading", 0.0, -180.0, 180.0).unit("deg").describe("Which way the player looks from the focus (degrees from straight up the slope, positive towards +z), for `focus_cone`"),
    P::num("focus_cone", 360.0, 60.0, 360.0).unit("deg").describe("How wide round `focus_heading` the stones round the player are drawn (degrees; 360 all round): a game that knows where the player looks spends the triangles there"),
];

/// Evani.commons' triangle budget for this item at High (100,000), less a
/// margin. Every part (the bed, the stones, a wall and mats when asked for)
/// shares it, so no set of params can go over.
pub const BUDGET: usize = 96_000;

/// The most cells in the ground's lattice (its triangles are twice this).
const CELLS: f32 = 3_000.0;

/// The slope's layout, from its params.
#[derive(Clone)]
pub struct Slope {
    /// Width along the foot, run from head to toe (m), rise per metre.
    pub size: f32,
    pub length: f32,
    pub k: f32,
    /// The wall's height (m) and how far it stands back from the head (m).
    pub cliff: f32,
    depth: f32,
    /// The apron past the toe (m).
    pub apron: f32,
    /// Chutes between the ribs: how many, and the seed.
    chutes: u32,
    seed: u32,
    /// The bend: radians per metre along the foot (0: straight) and the
    /// radius of the bowl's middle from x = 0 (m).
    kappa: f32,
    r0: f32,
    /// The ground's lattice lines across (x) and along (z) the slope, finer
    /// round the player.
    xs: Vec<f32>,
    zs: Vec<f32>,
}

/// The scree's profile down its run, `k * length * (a (1 - t) - b (1 - t^2))`
/// at share t of the run: its gradient is `k (a - 2 b t)`, 1.07 k under the
/// head (36 degrees at the default) easing to 0.87 k at the toe (31 degrees);
/// a steep, even talus (column 95; it was 1.15 and 0.275, 38 easing to 22).
const PROFILE: [f32; 2] = [1.07, 0.1];

/// Lattice lines from `lo` to `hi`: `fine` m apart within `half` of `at`,
/// `coarse` m elsewhere.
fn lines(lo: f32, hi: f32, at: f32, half: f32, fine: f32, coarse: f32) -> Vec<f32> {
    let mut v = vec![lo];
    let mut x = lo;
    while x < hi - 1e-3 {
        let step = if (x - at).abs() < half { fine } else { coarse };
        x = (x + step).min(hi);
        v.push(x);
    }
    v
}

impl Slope {
    pub fn new(v: &Values, seed: u32) -> Self {
        let (size, length, k, cliff) = (
            v.f("size"),
            v.f("length"),
            v.f("slope").clamp(0.2, 1.0),
            v.f("cliff").max(0.0),
        );
        let apron = v.f("apron").max(0.0);
        let chutes = ((size / 34.0).round() as u32).clamp(1, 12);
        let depth = if cliff > 0.0 { cliff * 0.3 + 2.5 } else { 0.0 };
        // The bend: the bowl's middle lies downhill, past the apron.
        let curve = v.f("curve").clamp(0.0, 180.0).to_radians();
        let (kappa, r0) = if curve > 1e-3 {
            let r0 = (size / curve).max(length * 0.5 + apron + 10.0);
            (1.0 / r0, r0)
        } else {
            (0.0, 0.0)
        };
        // The ground's lattice: finer round the player (0.7 m across the
        // slope, 0.9 m along it at High), coarse elsewhere, at most `CELLS`
        // cells (column 95: the stones lie on it and the bed's paint carries
        // the grit, so it needs no finer mesh).
        let (x0, x1) = (-length * 0.5 - depth - 4.0, length * 0.5 + apron);
        let (z0, z1) = (-size * 0.5, size * 0.5);
        let (fx, fz, fr) = (v.f("focus_x"), v.f("focus_z"), v.f("focus_radius").max(1.0));
        let low = if v.density() >= 0.6 { 1.0 } else { 1.8 };
        let mut f = low;
        let (xs, zs) = loop {
            let xs = lines(x0, x1, fx, fr, 0.7 * f, 2.6 * f);
            let zs = lines(z0, z1, fz, fr * 1.2, 0.9 * f, 3.0 * f);
            if (xs.len() * zs.len()) as f32 <= CELLS || f > 20.0 {
                break (xs, zs);
            }
            f *= 1.15;
        };
        Self {
            size,
            length,
            k,
            cliff,
            depth,
            apron,
            chutes,
            seed,
            kappa,
            r0,
            xs,
            zs,
        }
    }

    /// The wall's height over the head at z: an uneven crest (three
    /// quarters to one and a quarter of `cliff`), tapering away over the
    /// last eighth of the foot at each end.
    pub fn wall_h(&self, z: f32) -> f32 {
        let end = self.size * 0.5 - z.abs();
        let t = (end / (self.size * 0.12).max(1.0)).clamp(0.0, 1.0);
        let taper = t * t * (3.0 - 2.0 * t);
        self.cliff
            * taper
            * (0.75
                + 0.5
                    * (noise::fbm2(z / 30.0, 0.37, self.seed ^ 0x0c4e, 3, 2.0, 0.5) + 0.5)
                        .clamp(0.0, 1.0))
    }

    /// The scree's head (x) and its height there.
    pub fn head(&self) -> (f32, f32) {
        (
            -self.length * 0.5,
            (PROFILE[0] - PROFILE[1]) * self.length * self.k,
        )
    }

    /// The scree's sorting at (x, z) in the slope's frame (column 95, the
    /// reference's middle distance): bands across the fall line, one every
    /// 5 to 6 m down it, wavy along the foot, alternately of bigger stones
    /// (1) and of smaller ones (0).
    pub fn band(&self, x: f32, z: f32) -> f32 {
        let s = self.seed;
        // Column 186: a band every 4.6 m (5.6 before), their edges closer
        // drawn, the bands of small stones a little the wider.
        let ph = x / 4.6
            + 1.4 * noise::fbm2(x / 19.0, z / 15.0, s ^ 0xb4d5, 2, 2.0, 0.5)
            + 0.5 * noise::fbm2(z / 8.0, x / 30.0, s ^ 0xb4d6, 2, 2.0, 0.5);
        let w = (ph * sh::TAU).sin() * 0.5 + 0.5;
        let t = ((w - 0.42) / 0.3).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// The run-out at the toe (column 186): the last metres of the run and
    /// the apron, where the biggest blocks come to rest (1), none of it
    /// higher up (0); its upper edge wanders along the foot.
    pub fn runout(&self, x: f32, z: f32) -> f32 {
        let up = self.length * 0.5 - x;
        let w = 1.3 * noise::fbm2(z / 6.0, x / 9.0, self.seed ^ 0x70e5, 2, 2.0, 0.5);
        let t = ((8.4 + w - up) / 1.6).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// The length (m) of the stones lying at (x, z) (column 186): small
    /// stones of a hand or two in the fine bands, blocks to the knee in the
    /// coarse ones (bigger the further down: fall sorting), the biggest
    /// blocks (towards `big`, the largest) in the run-out at the toe; patches
    /// a few stones across lie a little coarser or finer than their band.
    pub fn stone_size(&self, x: f32, z: f32, big: f32) -> f32 {
        let s = self.seed;
        let fine = 0.2f32.min(big * 0.4);
        let coarse = (big * (0.26 + 0.08 * self.t(x))).max(fine);
        let run = (big * 0.35).max(coarse);
        let mut len = fine * (coarse / fine).powf(self.band(x, z));
        len *= (run / len).powf(self.runout(x, z));
        let n = 0.6 * noise::fbm2(x / 1.9, z / 1.9, s ^ 0x51ce, 2, 2.0, 0.5)
            + 0.4 * noise::fbm2(x / 0.45, z / 0.45, s ^ 0x51cf, 1, 2.0, 0.5);
        len * 2.0f32.powf(0.4 * n)
    }

    /// The x a rock rib between chutes `i - 1` and `i` comes down at its
    /// head (z), and how far down the slope (share of the run) it reaches.
    fn rib(&self, i: u32) -> (f32, f32) {
        let w = self.size / self.chutes as f32;
        let z = -self.size * 0.5 + w * i as f32 + w * 0.18 * (sh::rnd(self.seed, i, 401) - 0.5);
        (z, 0.12 + 0.22 * sh::rnd(self.seed, i, 402))
    }

    /// The scree bed's height at (x, z) in the slope's frame: a concave
    /// profile (steep under the wall, easing to the toe), cones under the
    /// chutes, hummocks; past the toe the apron's hummocks and low moraine
    /// ridges, settling to the ground at its edge; behind the head, the
    /// ground under the wall and over it.
    pub fn bed(&self, x: f32, z: f32) -> f32 {
        let (hx, top) = self.head();
        let s = self.seed;
        let toe = self.length * 0.5;
        let t = ((x - hx) / self.length).clamp(0.0, 1.0);
        // Cones: each chute heaps its scree into a cone, narrow and high under
        // the wall, spreading and merging towards the toe.
        let w = self.size / self.chutes as f32;
        let amp = (0.012 * self.length).min(w * 0.03);
        let mut cones = 0.0;
        for i in 0..self.chutes {
            let zc = -self.size * 0.5 + w * (i as f32 + 0.5) + w * 0.2 * (sh::rnd(s, i, 403) - 0.5);
            let half = w * (0.35 + 0.45 * t) * (0.8 + 0.4 * sh::rnd(s, i, 404));
            let wander = w * 0.12 * noise::fbm2(x / 25.0, i as f32 * 3.1, s ^ 0x41, 2, 2.0, 0.5);
            let u = ((z - zc - wander) / half).abs();
            if u < 1.0 {
                cones += amp
                    * (0.6 + 0.8 * sh::rnd(s, i, 405))
                    * (1.0 - u * u)
                    * (1.0 - u * u)
                    * (1.0 - t * 0.7);
            }
        }
        // Hummocks and the bed's own unevenness (lobes a few metres across,
        // a finer ripple of settled stones), lifted so they stay above the
        // ground at the toe.
        let common = 0.4
            + cones
            + 0.35 * noise::fbm2(x / 7.0, z / 7.0, s ^ 0x5c1e, 3, 2.0, 0.5)
            + 0.06 * noise::fbm2(x / 2.2, z / 2.2, s ^ 0x77a1, 2, 2.0, 0.5);
        let h = if x < hx - 1.5 && self.cliff > 0.0 {
            // Under the wall's face, then the ground over it.
            let b = ((hx - 1.5 - x) / self.depth).clamp(0.0, 1.0);
            top + common
                + self.wall_h(z) * b * b * (3.0 - 2.0 * b)
                + 0.6 * noise::fbm2(x / 5.0, z / 5.0, s ^ 0x3e9, 2, 2.0, 0.5) * b
        } else if x <= toe {
            self.length * self.k * (PROFILE[0] * (1.0 - t) - PROFILE[1] * (1.0 - t * t)) + common
        } else {
            // The apron: the hummocks run on, low moraine ridges along the
            // toe, all settling to the ground at its edge.
            let a = ((x - toe) / self.apron.max(1e-3)).clamp(0.0, 1.0);
            let ridge = 0.7 * noise::ridged2(x / 14.0, z / 30.0, s ^ 0x6d1, 3) * (a * 4.0).min(1.0);
            (common + ridge) * (1.0 - a * a * (3.0 - 2.0 * a))
        };
        h.max(0.0)
    }

    /// The ground's height at (x, z) as drawn: the bed at the lattice's
    /// corners, laid in the same triangles as [`Slope::grid`], so a stone set
    /// on it sits exactly on the drawn ground.
    pub fn ground(&self, x: f32, z: f32) -> f32 {
        let cell = |v: &[f32], p: f32| -> (usize, f32) {
            let i = v
                .partition_point(|q| *q <= p)
                .saturating_sub(1)
                .min(v.len().saturating_sub(2));
            let (a, b) = (v[i], v[i + 1]);
            (i, ((p - a) / (b - a).max(1e-6)).clamp(0.0, 1.0))
        };
        if self.xs.len() < 2 || self.zs.len() < 2 {
            return self.bed(x, z);
        }
        let ((i, u), (j, v)) = (cell(&self.xs, x), cell(&self.zs, z));
        let (xa, xb, za, zb) = (self.xs[i], self.xs[i + 1], self.zs[j], self.zs[j + 1]);
        let (ha, hb, hc, hd) = (
            self.bed(xa, za),
            self.bed(xb, za),
            self.bed(xb, zb),
            self.bed(xa, zb),
        );
        if v >= u {
            ha + (hc - hd) * u + (hd - ha) * v
        } else {
            ha + (hb - ha) * u + (hc - hb) * v
        }
    }

    /// The ground as a mesh: the lattice's cells, each split along its
    /// (i, j)-(i + 1, j + 1) diagonal; smooth normals.
    pub fn grid(&self) -> Mesh {
        let (nx, nz) = (self.xs.len() as u32, self.zs.len() as u32);
        let mut m = Mesh::default();
        m.vertices.reserve((nx * nz) as usize);
        for z in &self.zs {
            for x in &self.xs {
                m.vertices.push([*x, self.bed(*x, *z), *z, 0.0, 1.0, 0.0]);
            }
        }
        for j in 0..nz.saturating_sub(1) {
            for i in 0..nx.saturating_sub(1) {
                let a = j * nx + i;
                let (b, c, d) = (a + 1, a + nx + 1, a + nx);
                m.indices.extend_from_slice(&[a, d, c, a, c, b]);
            }
        }
        geo::smooth_normals(&mut m);
        m
    }

    /// The bed's normal at (x, z).
    pub fn normal(&self, x: f32, z: f32) -> [f32; 3] {
        let e = 0.25;
        let dx = (self.bed(x + e, z) - self.bed(x - e, z)) / (2.0 * e);
        let dz = (self.bed(x, z + e) - self.bed(x, z - e)) / (2.0 * e);
        geo::normalize([-dx, 1.0, -dz])
    }

    /// Whether (x, z) is on the scree or its apron (not on the wall).
    fn on_scree(&self, x: f32, z: f32) -> bool {
        x > -self.length * 0.5 + 0.4
            && x < self.length * 0.5 + self.apron * 0.85
            && z.abs() < self.size * 0.5
    }

    /// Share of the run at x (0 the head, 1 the toe and the apron).
    fn t(&self, x: f32) -> f32 {
        ((x + self.length * 0.5) / self.length).clamp(0.0, 1.0)
    }

    /// How far the slope has turned at z (radians; 0 without a curve).
    pub fn turn(&self, z: f32) -> f32 {
        z * self.kappa
    }

    /// Where a point of the slope's frame lands once bent round by `curve`
    /// (the bowl's middle downhill, at +x).
    pub fn warp(&self, p: [f32; 3]) -> [f32; 3] {
        if self.kappa <= 0.0 {
            return p;
        }
        let th = p[2] * self.kappa;
        let r = self.r0 - p[0];
        [self.r0 - r * th.cos(), p[1], r * th.sin()]
    }

    /// Bend a whole mesh (positions and normals) round by `curve`.
    pub(crate) fn bend(&self, m: &mut Mesh) {
        if self.kappa <= 0.0 {
            return;
        }
        for v in &mut m.vertices {
            let th = v[2] * self.kappa;
            let p = self.warp([v[0], v[1], v[2]]);
            let (s, c) = th.sin_cos();
            *v = [
                p[0],
                p[1],
                p[2],
                v[3] * c + v[5] * s,
                v[4],
                -v[3] * s + v[5] * c,
            ];
        }
    }
}

/// sRGB bytes into colour `k` of a block.
fn srgb(mut s: Surface, k: usize, c: [u8; 3]) -> Surface {
    s.block[4 + 3 * k..7 + 3 * k].copy_from_slice(&c);
    s
}

/// A stone in the recipe's variant 11 (the jagged rock formation's helper):
/// base `a`, dark grains of `b`, pale grains, cloud and veins of `c`.
#[allow(clippy::too_many_arguments)]
fn stone(
    a: [u8; 3],
    b: [u8; 3],
    c: [u8; 3],
    [dark, pale]: [f32; 2],
    cloud: f32,
    [veins, per_m]: [f32; 2],
    rough: f32,
    stains: f32,
) -> Surface {
    let s = presets::ROCK_GRANITE_GREY.variant(11).extras(0);
    srgb(srgb(srgb(s, 0, a), 1, b), 2, c)
        .number(0, rough)
        .number(1, veins)
        .number(2, (per_m - 1.0) / 49.0)
        .number(3, 0.0)
        .number(4, dark)
        .number(5, pale)
        .number(6, cloud)
        .number(7, 0.9)
        .number(8, stains)
        .number(9, 0.35)
}

/// The four rocks (column 95: the reference's grey limestone): a mid grey
/// limestone, a darker grey one crossed by white calcite veins, a grey stone
/// mottled with rusty lichen and iron patches (only with `rust`), a pale
/// grey one. Neutral greys, a breath cool, as the reference's (its scree
/// measures R, G and B within 2 of each other).
fn stones() -> [Surface; ROCKS] {
    // Column 186: two more of the limestone, both with its bedding drawn
    // (the foliation) and calcite veins: a mid grey and a pale one, so the
    // stones of one tone don't all show the same streaks the same way.
    let bedded = |s: Surface, foliation: f32| s.number(9, foliation);
    [
        stone(
            [128, 128, 127],
            [84, 84, 85],
            [176, 176, 174],
            [0.05, 0.03],
            0.35,
            [0.25, 7.0],
            0.8,
            0.3,
        ),
        stone(
            [104, 105, 108],
            [64, 65, 68],
            [226, 225, 220],
            [0.04, 0.02],
            0.3,
            [0.85, 3.5],
            0.75,
            0.2,
        ),
        stone(
            [116, 108, 98],
            [68, 62, 55],
            [166, 116, 70],
            [0.07, 0.04],
            0.62,
            [0.3, 10.0],
            0.85,
            0.8,
        ),
        stone(
            [160, 160, 157],
            [116, 116, 114],
            [206, 206, 202],
            [0.04, 0.03],
            0.35,
            [0.45, 12.0],
            0.75,
            0.3,
        ),
        bedded(
            stone(
                [122, 122, 123],
                [76, 76, 78],
                [214, 213, 209],
                [0.05, 0.03],
                0.45,
                [0.6, 9.0],
                0.8,
                0.35,
            ),
            0.8,
        ),
        bedded(
            stone(
                [146, 146, 145],
                [96, 96, 97],
                [222, 221, 217],
                [0.04, 0.04],
                0.5,
                [0.7, 6.0],
                0.78,
                0.25,
            ),
            0.7,
        ),
    ]
}

/// The rotation taking +y to unit `n` (axis, angle), for [`sh::rotate`].
fn up_to(n: [f32; 3]) -> ([f32; 3], f32) {
    let ax = [n[2], 0.0, -n[0]];
    let l = (ax[0] * ax[0] + ax[2] * ax[2]).sqrt();
    if l < 1e-5 {
        ([1.0, 0.0, 0.0], 0.0)
    } else {
        ([ax[0] / l, 0.0, ax[2] / l], n[1].clamp(-1.0, 1.0).acos())
    }
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The convex solid inside every plane `(n, d)` (the points p with
/// n . p <= d; n of unit length, the planes round the origin), as a flat
/// shaded mesh: each plane that bounds it is one flat face, fanned from one
/// corner, its winding facing out. Its corners are where three planes meet
/// inside all the others. Empty when the planes bound nothing.
fn hull(planes: &[([f32; 3], f32)]) -> Mesh {
    // In double precision, so a corner where several breaks nearly meet is
    // found once and lies on each of their faces (the block stays closed).
    let pl: Vec<([f64; 3], f64)> = planes
        .iter()
        .map(|(n, d)| (n.map(f64::from), f64::from(*d)))
        .collect();
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let reach = pl.iter().fold(0.0f64, |m, p| m.max(p.1.abs()));
    let eps = 1e-7 * reach.max(1e-3);
    let mut corners: Vec<[f64; 3]> = Vec::new();
    let n = pl.len();
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                let ((a, da), (b, db), (c, dc)) = (pl[i], pl[j], pl[k]);
                let bc = cross(b, c);
                let det = dot(a, bc);
                if det.abs() < 1e-9 {
                    continue;
                }
                let (ca, ab) = (cross(c, a), cross(a, b));
                let p: [f64; 3] =
                    std::array::from_fn(|q| (da * bc[q] + db * ca[q] + dc * ab[q]) / det);
                if pl.iter().all(|(m, d)| dot(*m, p) <= d + eps)
                    && !corners
                        .iter()
                        .any(|q| (0..3).all(|t| (q[t] - p[t]).abs() < eps * 4.0))
                {
                    corners.push(p);
                }
            }
        }
    }
    let mut m = Mesh::default();
    for (nf, d) in &pl {
        let mut on: Vec<[f64; 3]> = corners
            .iter()
            .copied()
            .filter(|p| (dot(*nf, *p) - d).abs() < eps * 8.0)
            .collect();
        if on.len() < 3 {
            continue;
        }
        let c: [f64; 3] =
            std::array::from_fn(|q| on.iter().map(|p| p[q]).sum::<f64>() / on.len() as f64);
        let e0 = [on[0][0] - c[0], on[0][1] - c[1], on[0][2] - c[2]];
        let l0 = dot(e0, e0).sqrt().max(1e-12);
        let u = e0.map(|x| x / l0);
        let w = cross(*nf, u);
        let ang = |p: &[f64; 3]| {
            let e = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
            dot(e, w).atan2(dot(e, u))
        };
        on.sort_by(|a, b| ang(a).total_cmp(&ang(b)));
        let base = m.vertices.len() as u32;
        for p in &on {
            m.vertices.push([
                p[0] as f32,
                p[1] as f32,
                p[2] as f32,
                nf[0] as f32,
                nf[1] as f32,
                nf[2] as f32,
            ]);
        }
        for t in 1..on.len() as u32 - 1 {
            m.indices.extend_from_slice(&[base, base + t, base + t + 1]);
        }
    }
    m
}

/// A broken stone (column 95): an exact convex block, the intersection of
/// its fracture planes, two bedding faces a little off parallel, `sides`
/// steep breaks round it and `cuts` cuts across its corners, so every face
/// is one flat fracture face and every edge is crisp, for about
/// `4 (sides + cuts + 2) - 12` triangles. Length along x, thickness up y,
/// width along z, round its middle.
fn broken(len: f32, wide: f32, thick: f32, s: u32, sides: u32, cuts: u32) -> Mesh {
    let r = |k: u32| sh::rnd(s, 11, k);
    let half = [len * 0.5, thick * 0.5, wide * 0.5];
    let support = |n: [f32; 3]| n[0].abs() * half[0] + n[1].abs() * half[1] + n[2].abs() * half[2];
    let mut planes: Vec<([f32; 3], f32)> = Vec::with_capacity((2 + sides + cuts) as usize);
    // Column 186: the bedding faces half the stone's thickness from its
    // middle (set against its whole outline before, a thin plate came out
    // twice as thick as asked), tilted less the thinner it is.
    let dip = 0.35 * (3.0 * thick / len.max(1e-3)).min(1.0);
    for (k, up) in [(1u32, 1.0f32), (4, -1.0)] {
        let n = geo::normalize([(r(k) - 0.5) * dip, up, (r(k + 1) - 0.5) * dip]);
        planes.push((n, half[1] * (0.82 + 0.18 * r(k + 2))));
    }
    let sides = sides.max(3);
    let a0 = r(8) * sh::TAU;
    let step = sh::TAU / sides as f32;
    for i in 0..sides {
        // Spread round it so no two neighbours are half a turn apart (the
        // block stays closed).
        let a = a0 + i as f32 * step + (r(10 + i) - 0.5) * step * 0.4;
        let n = geo::normalize([a.cos(), (r(30 + i) - 0.5) * 0.6, a.sin()]);
        planes.push((n, support(n) * (0.78 + 0.2 * r(50 + i))));
    }
    for i in 0..cuts {
        let a = r(70 + i) * sh::TAU;
        let up = if r(90 + i) < 0.75 {
            0.55 + 0.6 * r(110 + i)
        } else {
            -0.7
        };
        let n = geo::normalize([a.cos(), up, a.sin()]);
        planes.push((n, support(n) * (0.66 + 0.2 * r(130 + i))));
    }
    // A box at twice its size, so a long sharp corner of a few breaks is
    // cut back (it seldom reaches it).
    for (k, h) in half.iter().enumerate() {
        for sgn in [1.0f32, -1.0] {
            let mut n = [0.0; 3];
            n[k] = sgn;
            planes.push((n, h * 2.0));
        }
    }
    hull(&planes)
}

/// [`broken`]'s triangles at most, for the budget.
fn broken_cost(sides: u32, cuts: u32) -> usize {
    (4 * (sides.max(3) + cuts + 2) - 12) as usize
}

/// A broken block of schist (round 3, for the blocks and the ribs): a
/// polyhedron of fracture planes, two bedding faces a little off parallel,
/// five to seven steep breaks round it and two to four cuts across its
/// corners, so its faces are flat, its edges crisp and its outline uneven.
/// With `full` its edges are refined, its thin sheets step back one by one
/// along the breaks (layers on its sides) and fresh chips come off its upper
/// corners. Thickness up y, length along x, width along z, round its middle;
/// flat faces. `sub`: the base sphere's subdivisions.
fn slab(len: f32, wide: f32, thick: f32, s: u32, sub: u32, full: bool, wear: f32) -> Mesh {
    let r = |k: u32| sh::rnd(s, 7, k);
    let half = [len * 0.5, thick * 0.5, wide * 0.5];
    let support = |n: [f32; 3]| n[0].abs() * half[0] + n[1].abs() * half[1] + n[2].abs() * half[2];
    // (normal, offset, a side break)
    let mut planes: Vec<([f32; 3], f32, bool)> = Vec::new();
    for (k, up) in [(1u32, 1.0f32), (4, -1.0)] {
        let n = geo::normalize([(r(k) - 0.5) * 0.3, up, (r(k + 1) - 0.5) * 0.3]);
        planes.push((n, support(n) * (0.9 + 0.12 * r(k + 2)), false));
    }
    let sides = 5 + (r(7) * 3.0) as u32;
    let a0 = r(8) * sh::TAU;
    for i in 0..sides {
        let a = a0 + i as f32 / sides as f32 * sh::TAU + (r(10 + i) - 0.5) * 0.7;
        let n = geo::normalize([a.cos(), (r(20 + i) - 0.5) * 0.8, a.sin()]);
        planes.push((n, support(n) * (0.8 + 0.18 * r(30 + i)), true));
    }
    for i in 0..(2 + (r(9) * 3.0) as u32) {
        let a = r(40 + i) * sh::TAU;
        let n = geo::normalize([
            a.cos(),
            if r(50 + i) < 0.7 {
                0.7 + 0.6 * r(45 + i)
            } else {
                -0.8
            },
            a.sin(),
        ]);
        planes.push((n, support(n) * (0.68 + 0.16 * r(55 + i)), true));
    }
    // The nearest and the second nearest plane along unit d, and which.
    let hit = |d: [f32; 3]| -> (f32, f32, usize) {
        let (mut a, mut b, mut ia) = (f32::MAX, f32::MAX, 0usize);
        for (i, (n, off, _)) in planes.iter().enumerate() {
            let c = dot3(*n, d);
            if c > 1e-3 {
                let t = off / c;
                if t < a {
                    b = a;
                    a = t;
                    ia = i;
                } else if t < b {
                    b = t;
                }
            }
        }
        (a.min(half[0] + half[1] + half[2]), b, ia)
    };
    let lt = thick / (3.0 + 3.0 * r(60));
    let mut m = sh::icosphere(sub);
    if full {
        // Finer along the creases and where a sheet's edge crosses a break.
        detail::refine_near(&mut m, 0.05, 4, |c, e| {
            if e <= 0.05 {
                return false;
            }
            let d = geo::normalize(c);
            let (a, b, ia) = hit(d);
            if b - a < 0.6 * e * a {
                return true;
            }
            if planes[ia].2 {
                let f = (d[1] * a + half[1]) / lt;
                let f = f - f.floor();
                return f.min(1.0 - f) * lt < 0.7 * e * a;
            }
            false
        });
    }
    let step = 0.06 * thick + 0.008;
    let mut crease = Vec::with_capacity(m.vertices.len());
    for v in &mut m.vertices {
        let d = geo::normalize([v[0], v[1], v[2]]);
        let (a, b, ia) = hit(d);
        let mut p = [d[0] * a, d[1] * a, d[2] * a];
        if full && planes[ia].2 {
            // The sheet this point is in, set back by its own amount.
            let li = ((p[1] + half[1]) / lt).floor();
            let rec = step * sh::rnd(s, (li as i32 + 64) as u32, 61);
            let n = planes[ia].0;
            p = [p[0] - n[0] * rec, p[1] - n[1] * rec, p[2] - n[2] * rec];
        }
        crease.push((b - a) / a.max(1e-4));
        *v = [p[0], p[1], p[2], d[0], d[1], d[2]];
    }
    if full && wear > 0.0 {
        // Fresh chips off two of its upper corners.
        let n = m.vertices.len();
        let mut chips = Vec::new();
        for i in 0..2u32 {
            for t in 0..64u32 {
                let j = ((sh::rnd(s, i * 71 + t, 91) * n as f32) as usize).min(n - 1);
                let v = m.vertices[j];
                if v[1] > half[1] * 0.2 && crease.get(j).is_some_and(|c| *c < 0.04) {
                    let rr = (len.min(wide) * (0.08 + 0.08 * sh::rnd(s, i, 92))) * wear.min(1.5);
                    chips.push(detail::Chip {
                        at: [v[0], v[1], v[2]],
                        radius: rr,
                        depth: rr * 0.4,
                        fine: (rr * 0.4).max(0.004),
                        seed: s ^ i.wrapping_mul(0x2545_f491),
                    });
                    break;
                }
            }
        }
        if !chips.is_empty() {
            let _ = detail::spalls(&mut m, &chips);
        }
    }
    sh::flat_shade(&mut m);
    m
}

/// [`broken`] without the faces that look down: a stone lying sunk among
/// the others never shows its bed side.
fn broken_top(len: f32, wide: f32, thick: f32, s: u32, sides: u32, cuts: u32) -> Mesh {
    let m = broken(len, wide, thick, s, sides, cuts);
    let mut o = Mesh::default();
    let mut map = vec![u32::MAX; m.vertices.len()];
    for t in m.indices.as_chunks::<3>().0 {
        if m.vertices[t[0] as usize][4] < -0.8 {
            continue;
        }
        for i in t {
            let i = *i as usize;
            if map[i] == u32::MAX {
                map[i] = o.vertices.len() as u32;
                o.vertices.push(m.vertices[i]);
            }
            o.indices.push(map[i]);
        }
    }
    o
}

/// A near slab with what is left of the bed that lay on it (column 186): a
/// second, thinner sheet broken back from its edges, on its top face; the
/// step between them is the limestone's bedding.
fn stepped(len: f32, wide: f32, thick: f32, s: u32, sides: u32, cuts: u32) -> Mesh {
    let r = |k: u32| sh::rnd(s, 17, k);
    let low = thick * (0.6 + 0.15 * r(0));
    let mut m = broken_top(len, wide, low, s, sides, cuts);
    let up = thick - low * 0.75;
    let mut t = broken_top(
        len * (0.45 + 0.3 * r(1)),
        wide * (0.5 + 0.3 * r(2)),
        up,
        s ^ 0x5bd1_e995,
        5,
        2,
    );
    sh::rotate(&mut t, [0.0, 1.0, 0.0], (r(3) - 0.5) * 0.6);
    geo::transform(
        &mut t,
        [1.0; 3],
        [
            (r(4) - 0.5) * 0.3 * len,
            low * 0.42 + up * 0.22,
            (r(5) - 0.5) * 0.25 * wide,
        ],
    );
    geo::merge(&mut m, &t);
    m
}

/// A far stone (column 186): `n` flat faces from its corners on the bed up
/// to one point off its middle. A few pixels from the player an angular chip
/// needs no more: each face takes the light its own way.
fn tent(len: f32, wide: f32, thick: f32, s: u32, n: u32) -> Mesh {
    let r = |k: u32| sh::rnd(s, 13, k);
    let n = n.clamp(3, 5);
    let a0 = r(0) * sh::TAU;
    let top = [
        (r(1) - 0.5) * 0.45 * len,
        thick * 0.5,
        (r(2) - 0.5) * 0.45 * wide,
    ];
    let corner = |i: u32| {
        let i = i % n;
        let a = a0 + (i as f32 + (r(10 + i) - 0.5) * 0.5) * sh::TAU / n as f32;
        let k = 0.8 + 0.3 * r(20 + i);
        [
            a.cos() * len * 0.5 * k,
            -thick * 0.5,
            a.sin() * wide * 0.5 * k,
        ]
    };
    let mut m = Mesh::default();
    for i in 0..n {
        let (mut p, mut q) = (corner(i), corner(i + 1));
        let side = |a: [f32; 3]| [a[0] - top[0], a[1] - top[1], a[2] - top[2]];
        let mut nn = cross3(side(p), side(q));
        if nn[1] < 0.0 {
            std::mem::swap(&mut p, &mut q);
            nn = [-nn[0], -nn[1], -nn[2]];
        }
        let nn = geo::normalize(nn);
        let base = m.vertices.len() as u32;
        for v in [top, p, q] {
            m.vertices.push([v[0], v[1], v[2], nn[0], nn[1], nn[2]]);
        }
        m.indices.extend_from_slice(&[base, base + 1, base + 2]);
    }
    m
}

/// A stone lying on the bed at (x, z): `m` (its thickness up its own y, round
/// its middle) turned `yaw` off the fall line, tilted a little, then set on
/// the bed's slope with `rise` of it over the drawn ground.
fn lay(sl: &Slope, mut m: Mesh, x: f32, z: f32, yaw: f32, tilt: [f32; 2], rise: f32) -> Mesh {
    sh::rotate(&mut m, [0.0, 1.0, 0.0], yaw);
    sh::rotate(&mut m, [1.0, 0.0, 0.0], tilt[0]);
    sh::rotate(&mut m, [0.0, 0.0, 1.0], tilt[1]);
    let n = sl.normal(x, z);
    let (ax, a) = up_to(n);
    if a > 1e-4 {
        sh::rotate(&mut m, ax, a);
    }
    let y = sl.ground(x, z);
    geo::transform(
        &mut m,
        [1.0; 3],
        [x + n[0] * rise, y + n[1] * rise, z + n[2] * rise],
    );
    m
}

/// How many rocks the stones are painted in ([`stones`]).
const ROCKS: usize = 6;

/// The stones' sizes (column 186): the length (m) of each lattice's stones,
/// coarse to fine, each 1.4 times the next. A stone lies on the lattice of
/// its size (`PITCH` of its length apart), so stones of a size lie clast
/// against clast and cover the bed; the last lattice also fills the gaps the
/// bigger stones leave with rubble.
const SIZES: [f32; 7] = [1.5, 1.07, 0.77, 0.55, 0.39, 0.28, 0.2];
const PITCH: f32 = 0.72;
/// The first lattice of small stones (plain chips from a few metres off).
const SMALL: usize = 5;

/// The lattice whose stones are `len` long.
fn lattice(len: f32) -> usize {
    let k = (SIZES[0] / len.max(0.01)).ln() / 1.4f32.ln();
    (k.round().max(0.0) as usize).min(SIZES.len() - 1)
}

/// Where the player looks from the focus (column 95): the stones round the
/// player lie in this wedge only (all round by default). The wedge opens
/// from 3 m behind the player, so the stones at the player's feet are in it.
#[derive(Clone, Copy)]
struct Look {
    /// The wedge's middle as an angle in the slope's (x, z) plane, its half
    /// width (radians; pi all round) and its point.
    dir: f32,
    half: f32,
    apex: [f32; 2],
}

impl Look {
    fn new(v: &Values, focus: [f32; 2]) -> Self {
        let heading = v.f("focus_heading").to_radians();
        let half = (v.f("focus_cone").clamp(60.0, 360.0) * 0.5).to_radians();
        // Heading 0 looks straight up the slope (towards -x), positive
        // towards +z.
        let dir = std::f32::consts::PI - heading;
        let back = if half < std::f32::consts::PI - 1e-3 {
            3.0
        } else {
            0.0
        };
        Self {
            dir,
            half,
            apex: [focus[0] - back * dir.cos(), focus[1] - back * dir.sin()],
        }
    }

    /// The share of a disc the wedge covers.
    fn share(&self) -> f32 {
        self.half / std::f32::consts::PI
    }

    /// Whether (x, z) lies in the wedge.
    fn sees(&self, x: f32, z: f32) -> bool {
        if self.half >= std::f32::consts::PI - 1e-3 {
            return true;
        }
        let a = (z - self.apex[1]).atan2(x - self.apex[0]) - self.dir;
        let a = (a + std::f32::consts::PI).rem_euclid(sh::TAU) - std::f32::consts::PI;
        a.abs() <= self.half
    }
}

/// How the stones lie round the player (column 186), by distance from the
/// focus: to `near` every stone with all its breaks; to `full` the stones
/// lie clast on clast and cover the bed; to `mid` the bands' blocks still
/// cover it while the small stones thin out over the bed's painted ones; to
/// `far` only the bands' blocks, plainer and thinner; past it the bed alone.
#[derive(Clone, Copy)]
struct Rings {
    focus: [f32; 2],
    look: Look,
    near: f32,
    full: f32,
    mid: f32,
    far: f32,
    /// The largest block (m) and how thickly the stones lie (0..1).
    big: f32,
    amount: f32,
}

impl Rings {
    /// The rings for a covered radius `r` (m).
    fn new(v: &Values, r: f32) -> Self {
        let focus = [v.f("focus_x"), v.f("focus_z")];
        Self {
            focus,
            look: Look::new(v, focus),
            near: 0.4 * r,
            full: r,
            mid: 2.1 * r,
            far: 4.6 * r,
            big: v.f("block").max(0.35),
            amount: v.f("stones").clamp(0.0, 1.0),
        }
    }

    /// A stone's level of detail at `d` m from the player: 0 (all its
    /// breaks) to 3 (a far chip).
    fn level(&self, d: f32) -> u32 {
        if d < self.near {
            0
        } else if d < self.full {
            1
        } else if d < self.mid {
            2
        } else {
            3
        }
    }
}

/// One stone to lie on the scree.
#[derive(Clone, Copy)]
struct Stone {
    /// Where (the slope's frame), and how far from the player (m, a little
    /// off stone by stone, so no ring shows as a line).
    x: f32,
    z: f32,
    d: f32,
    /// Its lattice ([`SIZES`]), length and width (m) and its turn off the
    /// fall line.
    k: usize,
    len: f32,
    wide: f32,
    yaw: f32,
    /// Rubble in a gap between bigger stones (it lies low).
    fill: bool,
    seed: u32,
}

/// What a stone is built as.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Shape {
    /// [`stepped`]: side breaks and corner cuts.
    Stepped(u32, u32),
    /// [`broken_top`]: side breaks and corner cuts.
    Block(u32, u32),
    /// [`tent`]: faces.
    Tent(u32),
}

impl Stone {
    fn shape(&self, level: u32) -> Option<Shape> {
        let r = |k: u32| sh::rnd(self.seed, 23, k);
        let big = self.k < SMALL;
        Some(match (big, level) {
            (true, 0) => {
                let (sides, cuts) = (6 + (r(0) * 2.0) as u32, 3 + (r(1) * 3.0) as u32);
                if self.len > 0.5 && r(2) < 0.45 {
                    Shape::Stepped(sides, cuts)
                } else {
                    Shape::Block(sides, cuts)
                }
            }
            (true, 1) => Shape::Block(5, 2),
            (true, 2) => Shape::Block(3 + (r(0) * 2.0) as u32, 0),
            (true, _) => Shape::Tent(3 + (r(0) * 2.0) as u32),
            (false, 0) if self.fill => Shape::Block(4, 0),
            (false, 0) => Shape::Block(4 + (r(0) * 2.0) as u32, 1),
            (false, 1) if self.fill => Shape::Tent(4),
            (false, 1) => Shape::Block(3 + (r(0) * 1.5) as u32, 0),
            (false, 2) => Shape::Tent(3 + (r(0) * 2.0) as u32),
            (false, _) => return None,
        })
    }

    /// Its triangles at most, for the budget.
    fn cost(&self, level: u32) -> usize {
        match self.shape(level) {
            Some(Shape::Stepped(s, c)) => broken_cost(s, c) + broken_cost(5, 2),
            Some(Shape::Block(s, c)) => broken_cost(s, c),
            Some(Shape::Tent(n)) => n as usize,
            None => 0,
        }
    }

    /// The stone, lying on the slope.
    fn mesh(&self, sl: &Slope, level: u32) -> Option<Mesh> {
        let r = |k: u32| sh::rnd(self.seed, 29, k);
        let shape = self.shape(level)?;
        let big = self.k < SMALL;
        // Plates (thin, bedded flat) and blocks.
        let plate = r(0) < if big { 0.3 } else { 0.35 };
        let thick = self.len
            * if plate {
                0.24 + 0.14 * r(1)
            } else {
                0.4 + 0.3 * r(1)
            };
        // Far stones lie lower and flatter (their shadows would darken the
        // far scree more than the gaps of real stones do).
        let (thick, flat) = if level >= 2 {
            (thick * 0.7, 0.5)
        } else {
            (thick, 1.0)
        };
        let s = self.seed;
        let m = match shape {
            Shape::Stepped(a, b) => stepped(self.len, self.wide, thick * 1.25, s, a, b),
            Shape::Block(a, b) => broken_top(self.len, self.wide, thick, s, a, b),
            Shape::Tent(n) => tent(self.len, self.wide, thick * 0.6, s, n),
        };
        // Plates bedded on the slope, blocks tilted off it as they lean on
        // each other, a few propped up on a neighbour; the rubble low in the
        // gaps; all a little sunk among their neighbours.
        let propped = big && !self.fill && r(2) < 0.14;
        let lean = if propped {
            1.0
        } else if plate {
            0.3
        } else {
            0.6
        };
        let lean = lean * flat;
        let tilt = [(r(3) - 0.5) * lean, (r(4) - 0.5) * lean * 0.8];
        let rise = thick
            * 0.5
            * if self.fill {
                -0.3 + 0.6 * r(5)
            } else if propped {
                0.7 + 0.5 * r(5)
            } else {
                0.3 + 0.6 * r(5)
            };
        Some(lay(sl, m, self.x, self.z, self.yaw, tilt, rise))
    }
}

/// What the stones laid so far cover, for the rubble in their gaps: a grid
/// over the square round the player out to the covered radius.
struct Cover {
    lo: [f32; 2],
    cell: f32,
    n: usize,
    on: Vec<bool>,
}

impl Cover {
    fn new(focus: [f32; 2], half: f32) -> Self {
        let n = ((2.0 * half / 0.07).ceil() as usize).clamp(8, 900);
        Self {
            lo: [focus[0] - half, focus[1] - half],
            cell: 2.0 * half / n as f32,
            n,
            on: vec![false; n * n],
        }
    }

    fn at(&self, x: f32, z: f32) -> Option<usize> {
        let (i, j) = (
            ((x - self.lo[0]) / self.cell).floor(),
            ((z - self.lo[1]) / self.cell).floor(),
        );
        (i >= 0.0 && j >= 0.0 && (i as usize) < self.n && (j as usize) < self.n)
            .then(|| j as usize * self.n + i as usize)
    }

    fn covered(&self, x: f32, z: f32) -> bool {
        self.at(x, z).is_some_and(|i| self.on[i])
    }

    /// Mark a stone's footprint: an ellipse a little inside its outline.
    fn mark(&mut self, s: &Stone) {
        let (a, b) = (s.len * 0.43, s.wide * 0.43);
        let (sn, cs) = s.yaw.sin_cos();
        let reach = a.max(b);
        let steps = (reach / self.cell).ceil() as i32;
        for j in -steps..=steps {
            for i in -steps..=steps {
                let (dx, dz) = (i as f32 * self.cell, j as f32 * self.cell);
                // Into the stone's own frame (its length along its yaw).
                let (u, w) = (dx * cs - dz * sn, dx * sn + dz * cs);
                if (u / a).powi(2) + (w / b).powi(2) <= 1.0
                    && let Some(q) = self.at(s.x + dx, s.z + dz)
                {
                    self.on[q] = true;
                }
            }
        }
    }
}

/// Every stone of the scree round the player, for the rings `g`: each
/// lattice in turn, coarse to fine; a lattice's point takes a stone where the
/// scree's sorting ([`Slope::stone_size`]) asks for its size, and the small
/// lattices also fill what the bigger stones left open.
fn stones_of(sl: &Slope, g: &Rings) -> Vec<Stone> {
    let mut out = Vec::new();
    if g.amount <= 0.0 {
        return out;
    }
    let mut cover = Cover::new(g.focus, g.full * 1.02);
    let fall = |a: f32, b: f32, x: f32| 1.0 - ((x - a) / (b - a).max(1e-4)).clamp(0.0, 1.0);
    for (k, len0) in SIZES.iter().enumerate() {
        let big = k < SMALL;
        let reach = if big { g.far } else { g.mid };
        // The blocks a little apart (dark gaps between them, rubble in
        // some), the small stones close.
        let pitch = len0 * if big { 1.05 } else { PITCH };
        let cells = |c: f32| {
            (
                ((c - reach) / pitch).floor() as i32,
                ((c + reach) / pitch).ceil() as i32,
            )
        };
        let ((i0, i1), (j0, j1)) = (cells(g.focus[0]), cells(g.focus[1]));
        for j in j0..=j1 {
            for i in i0..=i1 {
                let cs = noise::hash(
                    sl.seed
                        ^ (k as u32).wrapping_mul(0x9e37_79b9)
                        ^ noise::hash((i as u32).wrapping_mul(0x85eb_ca6b) ^ noise::hash(j as u32)),
                );
                let r = |q: u32| sh::rnd(cs, 3, q);
                // The lattice's rows are set half a step off each other, each
                // point a little off its own place.
                let x = (i as f32 + 0.5 * (j & 1) as f32 + 0.62 * (r(0) - 0.5)) * pitch;
                let z = (j as f32 + 0.62 * (r(1) - 0.5)) * pitch;
                let d0 = ((x - g.focus[0]).powi(2) + (z - g.focus[1]).powi(2)).sqrt();
                if d0 > reach || !g.look.sees(x, z) || !sl.on_scree(x, z) {
                    continue;
                }
                let d = d0 * (0.9 + 0.2 * r(2));
                let want = lattice(sl.stone_size(x, z, g.big));
                let fill = want != k;
                let mut keep = g.amount;
                if fill {
                    // Rubble: only where the scree is coarser than this
                    // lattice, round the player, in a gap.
                    let coarser = if big { want + 2 <= k } else { want < k };
                    if !coarser || d > g.full || cover.covered(x, z) {
                        continue;
                    }
                    let share = if k + 1 == SIZES.len() { 0.6 } else { 0.35 };
                    keep *= share * fall(0.85 * g.full, g.full, d);
                } else if big {
                    keep *= 0.45 + 0.55 * fall(g.mid, g.far, d);
                } else {
                    // The small stones thin out over the bed's painted ones.
                    keep *= if d < 1.25 * g.full {
                        0.3 + 0.7 * fall(0.85 * g.full, 1.25 * g.full, d)
                    } else {
                        0.08 + 0.22 * fall(1.25 * g.full, g.mid, d)
                    };
                }
                if r(3) >= keep {
                    continue;
                }
                // Long axes mostly down the fall line.
                let len = len0 * (0.92 + 0.42 * r(4));
                let s = Stone {
                    x,
                    z,
                    d,
                    k,
                    len,
                    wide: len * (0.6 + 0.32 * r(5)),
                    yaw: (r(6) - 0.5) * if r(7) < 0.55 { 1.2 } else { sh::TAU },
                    fill,
                    seed: cs ^ 0x2545_f491,
                };
                if k + 1 < SIZES.len() && d0 < g.full * 1.02 {
                    cover.mark(&s);
                }
                out.push(s);
            }
        }
    }
    out
}

/// The rings and their stones fitted to `budget` triangles: the covered
/// radius the params ask for (`focus_radius`), or as much of it as the
/// budget pays for.
fn fit(sl: &Slope, v: &Values, budget: usize) -> (Rings, Vec<Stone>) {
    let want = v.f("focus_radius").max(1.0);
    // The first guess: the radius a 76 degree wedge of 14 m asks for pays
    // for about the budget.
    let look = Look::new(v, [0.0; 2]);
    let mut r =
        want.min(1.1 * 14.0 * (0.211 / look.share()).sqrt() * (budget as f32 / 86_000.0).sqrt());
    let mut tries = 0;
    loop {
        let g = Rings::new(v, r);
        let list = stones_of(sl, &g);
        let cost: usize = list.iter().map(|s| s.cost(g.level(s.d))).sum();
        tries += 1;
        if cost <= budget - budget / 25 || r < 1.5 || tries >= 8 {
            break (g, list);
        }
        r *= (budget as f32 / cost as f32).sqrt().max(0.5) * 0.97;
    }
}

/// The scree's stones into the rocks' meshes: the rings fitted to `budget`
/// triangles (the covered radius the params ask for, or as much of it as the
/// budget pays for), every stone built at its distance's level, the nearest
/// first. Returns the covered radius (m).
fn scatter(sl: &Slope, v: &Values, out: &mut [Mesh; ROCKS], budget: &mut usize) -> f32 {
    let rust_p = 0.42 * v.f("rust").clamp(0.0, 1.0);
    let (g, mut list) = fit(sl, v, *budget);
    list.sort_by(|a, b| a.d.total_cmp(&b.d));
    for s in &list {
        let level = g.level(s.d);
        if *budget < s.cost(level) + 24 {
            break;
        }
        let Some(m) = s.mesh(sl, level) else { continue };
        *budget = budget.saturating_sub(m.indices.len() / 3);
        // Its rock: rust in patches (only with `rust`), the veined and pale
        // limestones scattered through the grey.
        let patch = noise::fbm2(s.x / 9.0, s.z / 9.0, sl.seed ^ 0x2a57, 2, 2.0, 0.5);
        let q = sh::rnd(s.seed, 31, 0);
        let k = if q < rust_p * (0.8 + 1.2 * patch.max(0.0)) {
            2
        } else {
            match (sh::rnd(s.seed, 31, 1) * 100.0) as u32 {
                0..=27 => 0,
                28..=45 => 1,
                46..=63 => 3,
                64..=84 => 4,
                _ => 5,
            }
        };
        geo::merge(&mut out[k], &m);
    }
    g.full
}

/// The wall's face: one continuous surface of foliated schist over the
/// slope's head. Its beds (about 0.9 m, dipping along the foot) step back
/// one by one; joints every few metres cut them into blocks, each set back
/// by its own amount with a planar break of its own and a deep fissure at
/// the joint; a dark parting under each bed; the top turns back into the
/// ground over the wall. Built in rows up the face and columns along the
/// foot (finer round the player); flat faces, so the breaks stay crisp.
fn wall_face(sl: &Slope, focus: [f32; 2], radius: f32) -> Mesh {
    let s = sl.seed ^ 0xface_0001;
    let (hx, top) = sl.head();
    let k = (sl.cliff / 14.0).max(0.3);
    let ybot = top - 2.0;
    let bed_h = 0.9 * k;
    let dip = 0.27;
    let zs = lines(
        -sl.size * 0.5,
        sl.size * 0.5,
        focus[1],
        radius * 1.3,
        0.3,
        1.3,
    );
    // Rows up the face (about 0.35 m at its tallest), up to each column's
    // own crest (round 3: an uneven crest, the ends tapering away), then
    // three back over its top.
    let rows = (((sl.cliff * 1.25 + 2.5) / (0.35 * k.min(1.5))).ceil() as usize).max(2);
    // The joints along the foot: 2-5 m apart, wandering a little with height.
    let joint = |z: f32, y: f32| -> (f32, f32) {
        let q = z / (3.2 * k)
            + 0.45 * noise::fbm2(y / 6.0, z / 9.0, s ^ 0x10, 2, 2.0, 0.5)
            + 0.3 * (z / (7.3 * k)).sin();
        let ji = q.floor();
        let f = q - ji;
        (ji, f.min(1.0 - f) * 3.2 * k)
    };
    let face_x = |y: f32, z: f32, ytop: f32| -> f32 {
        let v = ((y - ybot) / (ytop - ybot).max(0.1)).clamp(0.0, 1.0);
        // Buttresses and bays a few metres out and in along the foot.
        let lean =
            -v * sl.depth * 0.5 + 2.0 * k * noise::fbm2(z / 16.0, v * 0.6, s ^ 0x0b75, 2, 2.0, 0.5);
        let b0 =
            (y + dip * z) / bed_h + 0.6 * noise::fbm2(z / 22.0, y / 30.0, s ^ 0x22, 2, 2.0, 0.5);
        // Uneven beds: thick and thin ones in turn.
        let b = b0 + 0.28 * (b0 * 1.9).sin() + 0.15 * (b0 * 0.7 + 1.3).sin();
        let bi = b.floor();
        let bf = b - bi;
        let (ji, dj) = joint(z, y);
        let id = ((bi as i32 + 4096) as u32).wrapping_mul(7919)
            ^ ((ji as i32 + 4096) as u32).wrapping_mul(104_729);
        // Each block set back by its own amount, its face a tilted break.
        let rec = 2.0 * k * sh::rnd(s, id, 1).powf(1.5) * sh::rnd(s, id, 2).sqrt();
        let tilt = (sh::rnd(s, id, 3) - 0.5) * 0.5 * (bf - 0.5) * bed_h
            + (sh::rnd(s, id, 4) - 0.5) * 0.25 * (dj - 1.0);
        // A dark parting at the bed's foot, a deep fissure at the joint.
        let parting = 0.22 * k * (1.0 - (bf / 0.1).min(1.0));
        let fissure = 0.9 * k * (1.0 - (dj / (0.35 * k)).min(1.0)).powf(1.5);
        let rough = 0.05 * noise::fbm2(y * 2.5, z * 2.5, s ^ id, 2, 2.0, 0.5);
        hx + 0.6 + lean - rec + tilt - parting - fissure + rough
    };
    let mut m = Mesh::default();
    let back = sl.depth * 0.5 + 2.0;
    for z in &zs {
        let ytop = top + sl.wall_h(*z) + 0.5;
        for j in 0..rows {
            let y = ybot + (ytop - ybot) * j as f32 / (rows - 1) as f32;
            let x = face_x(y, *z, ytop);
            m.vertices.push([x, y, *z, 1.0, 0.0, 0.0]);
            if j + 1 == rows {
                // Over the top: three rows back into the ground over the wall.
                for q in 1..=3 {
                    let f = q as f32 / 3.0;
                    let yy =
                        ytop + 0.4 * noise::fbm2(z / 4.0, f * 3.0, s ^ 0x77, 2, 2.0, 0.5) - 0.3 * f;
                    m.vertices.push([x - back * f, yy, *z, 0.0, 1.0, 0.0]);
                }
            }
        }
    }
    let per = (rows + 3) as u32;
    for i in 0..zs.len().saturating_sub(1) as u32 {
        for j in 0..per - 1 {
            let a = i * per + j;
            let (b, c, d) = (a + per, a + per + 1, a + 1);
            // Seen from +x (the slope): (a, d, b) and (b, d, c).
            m.indices.extend_from_slice(&[a, d, b, b, d, c]);
        }
    }
    sh::flat_shade(&mut m);
    m
}

/// The rock ribs: a few broken blades down from the wall between the
/// chutes, standing out of the scree (full near the focus, plainer further).
fn ribs(
    sl: &Slope,
    focus: [f32; 2],
    radius: f32,
    wear: f32,
    out: &mut [Mesh; ROCKS],
    budget: &mut usize,
) {
    if sl.cliff <= 0.0 {
        return;
    }
    let s = sl.seed ^ 0x0c11_ff00;
    let hx = sl.head().0;
    let floor = budget.saturating_sub(*budget / 10);
    for j in 1..sl.chutes.max(2) {
        let (zr, reach) = sl.rib(j);
        if zr.abs() > sl.size * 0.5 - 2.0 {
            continue;
        }
        let n = 4 + (reach * 8.0) as u32;
        for q in 0..n {
            let id = 1000 + j * 50 + q;
            let r = |k: u32| sh::rnd(s, id, k);
            let f = q as f32 / n as f32;
            let x = hx + 0.5 + f * reach * sl.length;
            let zz = zr + 2.2 * (r(1) - 0.5);
            let h = (sl.cliff * 0.16 * (1.0 - f * 0.8) + 0.7) * (0.7 + 0.5 * r(2));
            let near = ((x - focus[0]).powi(2) + (zz - focus[1]).powi(2)).sqrt() < radius * 0.9;
            let full = near && *budget > floor + 8_000;
            let (len, wide, thick) = (
                h * (1.6 + 0.8 * r(3)),
                h * (1.1 + 0.6 * r(4)),
                h * (0.6 + 0.4 * r(5)),
            );
            let m = slab(
                len,
                wide,
                thick,
                s ^ id.wrapping_mul(0x2c1b_3c6d),
                if full { 3 } else { 2 },
                full,
                wear,
            );
            // Bedded along the slope, half sunk in the scree.
            let m = lay(
                sl,
                m,
                x,
                zz,
                (r(8) - 0.5) * 1.2,
                [(r(7) - 0.5) * 0.4, (r(9) - 0.5) * 0.3],
                thick * (0.1 + 0.2 * r(10)),
            );
            *budget = budget.saturating_sub(m.indices.len() / 3);
            geo::merge(
                &mut out[if r(6) < 0.3 {
                    2
                } else if r(6) > 0.88 {
                    3
                } else {
                    0
                }],
                &m,
            );
        }
    }
}

/// Mats of dwarf shrub where the scree is still: low, lumpy, longer down
/// the slope than across.
fn mats(sl: &Slope, moss: f32, focus: [f32; 2], radius: f32) -> Mesh {
    let mut all = Mesh::default();
    let s = sl.seed ^ 0x3a7_5eed;
    let n = (moss * sl.size * sl.length / 260.0).round().min(60.0) as u32;
    let base = sh::icosphere(2);
    for i in 0..n {
        let r = |k: u32| sh::rnd(s, i, k);
        // Half of them round the player, where they show.
        let (x, z) = if r(0) < 0.5 {
            let (rr, a) = (radius * 1.5 * r(1).sqrt(), r(2) * sh::TAU);
            (focus[0] + rr * a.cos(), focus[1] + rr * a.sin())
        } else {
            ((r(1) - 0.5) * sl.length, (r(2) - 0.5) * sl.size)
        };
        if !sl.on_scree(x, z) || sl.t(x) < 0.12 {
            continue;
        }
        let len = 0.7 + 2.2 * r(3);
        let mut m = base.clone();
        for v in &mut m.vertices {
            let bump = 1.0 + 0.35 * noise::fbm3([v[0] * 3.0, v[1] * 3.0, v[2] * 3.0], s ^ i, 2);
            *v = [
                v[0] * len * 0.5 * bump,
                v[1] * 0.16 * bump.max(0.6),
                v[2] * len * 0.22 * (0.8 + 0.6 * r(4)) * bump,
                v[3],
                v[4],
                v[5],
            ];
        }
        geo::smooth_normals(&mut m);
        sh::rotate(&mut m, [0.0, 1.0, 0.0], (r(5) - 0.5) * 0.7);
        let nn = sl.normal(x, z);
        let (ax, a) = up_to(nn);
        if a > 1e-4 {
            sh::rotate(&mut m, ax, a);
        }
        geo::transform(&mut m, [1.0; 3], [x, sl.ground(x, z) + 0.04, z]);
        geo::merge(&mut all, &m);
    }
    all
}

/// The scree slope (the library asset's generator).
pub fn generate(v: &Values, seed: u32) -> Output {
    let sl = Slope::new(v, seed);
    let density = v.density();
    let stones_k = v.f("stones").max(0.0);
    let focus = [v.f("focus_x"), v.f("focus_z")];
    let radius = v.f("focus_radius").max(1.0);
    let mut budget = (BUDGET as f32 * density.clamp(0.3, 1.0)) as usize;
    // The bed: the ground's lattice over the scree, the apron, under the
    // wall and over it.
    let grid = sl.grid();
    budget = budget.saturating_sub(grid.indices.len() / 3);
    let mut rocks: [Mesh; ROCKS] = Default::default();
    let wear = 1.0;
    let mut face = if sl.cliff > 0.0 {
        wall_face(&sl, focus, radius)
    } else {
        Mesh::default()
    };
    budget = budget.saturating_sub(face.indices.len() / 3);
    ribs(&sl, focus, radius, wear, &mut rocks, &mut budget);
    let mut mats = mats(&sl, v.f("moss").clamp(0.0, 1.0), focus, radius);
    budget = budget.saturating_sub(mats.indices.len() / 3);
    // Column 186: the stones lie on the lattices of their sizes, clast on
    // clast round the player, sorted into bands of blocks and of small
    // stones, the biggest blocks in the run-out at the toe; further out the
    // small stones thin over the bed's painted ones and the bands' blocks go
    // on as plain chips.
    let covered = if stones_k > 0.0 {
        scatter(&sl, v, &mut rocks, &mut budget)
    } else {
        0.0
    };
    // Bent round the bowl, nothing under the ground.
    for m in rocks.iter_mut().chain([&mut face, &mut mats]) {
        sl.bend(m);
        for p in &mut m.vertices {
            p[1] = p[1].max(0.0);
        }
    }
    let colour = v.color("color");
    let tint = (0..3).any(|c| (colour[c] - COLOR[c]).abs() > 1e-3);
    let tinted = |sf: Surface| -> Surface {
        if tint {
            let a = sf.colour(0);
            sf.tint([
                a[0] * colour[0] / COLOR[0],
                a[1] * colour[1] / COLOR[1],
                a[2] * colour[2] / COLOR[2],
            ])
        } else {
            sf
        }
    };
    let rock = stones();
    // The wall's face in the four rocks: rust in broad patches (with
    // `rust`), the dark veined limestone in a few beds, the pale stone in
    // streaks, grey elsewhere.
    let rust = v.f("rust").clamp(0.0, 1.0);
    let rust_at = if rust > 0.0 {
        0.42 - 0.3 * rust
    } else {
        f32::MAX
    };
    let face_parts = detail::split_by(&face, ROCKS, |c, _| {
        let r = 0.7 * noise::fbm3([c[0] / 7.0, c[1] / 5.0, c[2] / 7.0], seed ^ 0xa511, 3)
            + 0.35 * noise::fbm3([c[0] / 1.6, c[1] / 1.6, c[2] / 1.6], seed ^ 0x5a17, 2);
        if r > rust_at {
            return 2;
        }
        let d = noise::fbm3([c[0] / 12.0, c[1] / 2.2, c[2] / 12.0], seed ^ 0x3c3c, 2);
        if d > 0.4 {
            1
        } else if d < -0.45 {
            3
        } else {
            0
        }
    });
    let mut out = Vec::new();
    // The bed (round 2; column 95 in the limestone's greys): round the
    // player, where the stones lie close, a grit of dark and pale grains, the
    // dark gaps between the stones; further out the ground recipe's crushed
    // stone (angular fragments with flat tops chamfered to dark gaps) at the
    // size of the far scree's stones, so the far slope reads as one rough
    // grey texture of stones. Their border is ragged. Split in the slope's
    // frame, before the bend.
    let grit = stone(
        [84, 84, 84],
        [40, 40, 41],
        [140, 140, 138],
        [0.34, 0.3],
        0.7,
        [0.0, 10.0],
        0.92,
        0.3,
    );
    let crushed = presets::GROUND_GRAVEL_SCREE
        .set_colour(0, [0.12, 0.12, 0.121])
        .set_colour(1, [0.25, 0.25, 0.252])
        .set_colour(2, [0.4, 0.4, 0.396])
        .number(1, 0.17)
        .seed(seed)
        .scale(0.22);
    // Column 186: the grit lies only under the stones that cover it (inside
    // the covered radius); where the small stones thin out, the bed is
    // already the painted stones.
    let bed_parts = detail::split_by(&grid, 2, |c, _| {
        let d = ((c[0] - focus[0]).powi(2) + (c[2] - focus[1]).powi(2)).sqrt();
        let edge = covered
            * (0.72 + 0.12 * noise::fbm2(c[0] / 4.0, c[2] / 4.0, seed ^ 0x6e, 2, 2.0, 0.5));
        usize::from(d > edge)
    });
    let mut bed_parts = bed_parts.into_iter();
    for (m, sf) in [
        (bed_parts.next(), grit.seed(seed ^ 0x9f)),
        (bed_parts.next(), crushed),
    ] {
        if let Some(mut m) = m.filter(|m| !m.indices.is_empty()) {
            sl.bend(&mut m);
            for p in &mut m.vertices {
                p[1] = p[1].max(0.0);
            }
            out.push(Part::surfaced(m, tinted(sf)));
        }
    }
    for (i, ((m, f), sf)) in rocks.into_iter().zip(face_parts).zip(rock).enumerate() {
        let mut m = m;
        geo::merge(&mut m, &f);
        if !m.indices.is_empty() {
            out.push(Part::surfaced(
                m,
                tinted(sf.seed(seed.wrapping_add(i as u32 * 0x2f6b))),
            ));
        }
    }
    if !mats.indices.is_empty() {
        out.push(Part::surfaced(
            mats,
            presets::GROUND_GRASS_ALPINE
                .tint([0.035, 0.06, 0.02])
                .seed(seed ^ 0x3a),
        ));
    }
    Output::Parts(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_procedural::Value;

    fn values() -> Values {
        Values::defaults(&PARAMS)
    }

    fn tris(o: &Output) -> usize {
        match o {
            Output::Parts(p) => p.iter().map(|x| x.mesh.indices.len() / 3).sum(),
            _ => 0,
        }
    }

    fn check(o: &Output) {
        let (lo, _) = o.bounds().unwrap_or(([0.0; 3], [0.0; 3]));
        assert!(lo[1] > -1e-3, "on the ground: {lo:?}");
        let Output::Parts(p) = o else { panic!("parts") };
        assert!(p.iter().all(|x| {
            x.mesh
                .vertices
                .iter()
                .all(|q| q.iter().all(|c| c.is_finite()))
        }));
        // Evani.commons' budget for this item at High (column 95).
        assert!(tris(o) <= 100_000, "{}", tris(o));
    }

    #[test]
    fn the_scree_lies_on_the_ground_inside_its_budget() {
        let v = values();
        let t0 = std::time::Instant::now();
        let o = generate(&v, 7);
        let ms = t0.elapsed().as_millis();
        let Output::Parts(p) = &o else {
            panic!("parts")
        };
        assert!(p.len() >= 4, "bed and grey rocks: {}", p.len());
        check(&o);
        println!("scree slope: {} triangles at High ({ms} ms)", tris(&o));
        // The slope alone by default: no wall over its head, no shrubs.
        let sl = Slope::new(&v, 7);
        assert_eq!(sl.cliff, 0.0);
        let (_, hi) = o.bounds().unwrap_or(([0.0; 3], [0.0; 3]));
        assert!(
            hi[1] < sl.head().1 + 4.0,
            "nothing stands over the head: {hi:?}"
        );
        // The proof game's slope (the dev scene's), a wall with shrubs and
        // rust, a big cirque and a wide focus all keep the budget.
        let mut scene = v.clone();
        for (n, x) in [
            ("size", 120.0),
            ("length", 80.0),
            ("apron", 10.0),
            ("focus_x", 35.0),
            ("focus_z", 0.0),
            ("focus_radius", 14.0),
            ("focus_cone", 76.0),
            ("focus_heading", -10.0),
        ] {
            scene.set(n, Value::F32(x));
        }
        let o = generate(&scene, 1);
        check(&o);
        println!("scree, the dev scene's: {} triangles at High", tris(&o));
        // What the dev scene's stones are: by lattice and level.
        let sl = Slope::new(&scene, 1);
        let (g, list) = fit(&sl, &scene, 87_000);
        let mut n = [[0usize; 4]; SIZES.len()];
        let mut cost = [0usize; 4];
        for s in &list {
            let l = g.level(s.d) as usize;
            n[s.k][l] += 1;
            cost[l] += s.cost(l as u32);
        }
        println!(
            "dev scene: covered {:.1} m, {} stones, cost by level {cost:?}",
            g.full,
            list.len()
        );
        for (k, row) in n.iter().enumerate() {
            println!("  {:.2} m: {row:?}", SIZES[k]);
        }
        let mut wall = v.clone();
        for (n, x) in [("cliff", 14.0), ("moss", 0.4), ("rust", 0.35)] {
            wall.set(n, Value::F32(x));
        }
        let o = generate(&wall, 7);
        check(&o);
        let (_, hi) = o.bounds().unwrap_or(([0.0; 3], [0.0; 3]));
        let sl = Slope::new(&wall, 7);
        assert!(
            hi[1] > sl.head().1 + sl.cliff * 0.8,
            "the wall stands over the head: {hi:?}"
        );
        let mut big = v.clone();
        for (n, x) in [
            ("size", 300.0),
            ("length", 90.0),
            ("curve", 120.0),
            ("apron", 40.0),
            ("focus_x", -41.5),
            ("focus_z", 104.0),
            ("focus_radius", 26.0),
        ] {
            big.set(n, Value::F32(x));
        }
        let o = generate(&big, 3);
        check(&o);
        println!("scree cirque: {} triangles at High", tris(&o));
        let mut wide = v.clone();
        wide.set("focus_radius", Value::F32(80.0));
        check(&generate(&wide, 3));
    }

    /// Every stone is a closed convex block: flat faces whose normals face
    /// out, every corner inside its bounds, its triangles within the cost
    /// the budget counts.
    #[test]
    fn a_broken_stone_is_a_closed_block_of_flat_faces() {
        for s in 0..40u32 {
            for (sides, cuts) in [(3, 0), (4, 1), (5, 2), (7, 4), (7, 5)] {
                let (len, wide, thick) = (1.0 + 0.02 * s as f32, 0.7, 0.35);
                let m = broken(len, wide, thick, s * 7919 + 3, sides, cuts);
                let t = m.indices.len() / 3;
                // Within its cost, but for a face of the box at twice its size
                // where a long corner reaches it (seldom).
                assert!(
                    t >= 4 && t <= broken_cost(sides, cuts) + 24,
                    "seed {s}, {sides}+{cuts}: {t} triangles"
                );
                for tri in m.indices.chunks(3) {
                    let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| m.vertices[i as usize]);
                    let n = cross3(
                        [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
                        [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
                    );
                    // The winding agrees with the face's normal, which faces out.
                    assert!(
                        dot3(n, [a[3], a[4], a[5]]) >= -1e-6,
                        "seed {s}: a face wound inwards"
                    );
                    let mid = [
                        (a[0] + b[0] + c[0]) / 3.0,
                        (a[1] + b[1] + c[1]) / 3.0,
                        (a[2] + b[2] + c[2]) / 3.0,
                    ];
                    assert!(
                        dot3(mid, [a[3], a[4], a[5]]) > 0.0,
                        "seed {s}: a face's normal points in"
                    );
                }
                // About its size (a few breaks round it can reach past the
                // box they were set against, never far).
                for q in &m.vertices {
                    assert!(
                        q[0].abs() <= len + 1e-3
                            && q[1].abs() <= thick + 1e-3
                            && q[2].abs() <= wide + 1e-3,
                        "seed {s}: {q:?}"
                    );
                }
                // Closed: every edge is shared by exactly two triangles (by position).
                let key = |v: [f32; 6]| {
                    [
                        (v[0] * 1e6).round() as i64,
                        (v[1] * 1e6).round() as i64,
                        (v[2] * 1e6).round() as i64,
                    ]
                };
                let mut edges: std::collections::HashMap<([i64; 3], [i64; 3]), i32> =
                    std::collections::HashMap::new();
                for tri in m.indices.chunks(3) {
                    for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                        let (p, q) = (
                            key(m.vertices[tri[i] as usize]),
                            key(m.vertices[tri[j] as usize]),
                        );
                        *edges
                            .entry(if p < q { (p, q) } else { (q, p) })
                            .or_insert(0) += 1;
                    }
                }
                // Fan diagonals inside a face are shared by two triangles too.
                assert!(
                    edges.values().all(|n| *n == 2),
                    "seed {s}, {sides}+{cuts}: an open edge"
                );
            }
        }
    }

    /// The sorting bands alternate down the fall line, coarse and fine.
    #[test]
    fn the_scree_is_sorted_into_bands() {
        let sl = Slope::new(&values(), 5);
        let b: Vec<f32> = (0..200)
            .map(|i| sl.band(-20.0 + i as f32 * 0.2, 3.0))
            .collect();
        assert!(b.iter().all(|x| (0.0..=1.0).contains(x)));
        let coarse = b.iter().filter(|x| **x > 0.8).count();
        let fine = b.iter().filter(|x| **x < 0.2).count();
        assert!(coarse > 20 && fine > 20, "coarse {coarse}, fine {fine}");
        // At least three changes from coarse to fine over 40 m.
        let mut flips = 0;
        let mut last = b[0] > 0.5;
        for x in &b {
            if (*x > 0.5) != last {
                flips += 1;
                last = *x > 0.5;
            }
        }
        assert!(flips >= 6, "{flips}");
    }

    #[test]
    fn the_slope_lies_at_its_angle_of_repose() {
        let sl = Slope::new(&values(), 1);
        // Steeper under the wall than at the toe, about 34 degrees on the
        // upper half.
        let (hx, _) = sl.head();
        let up = (sl.bed(hx + 4.0, 3.0) - sl.bed(hx + 14.0, 3.0)) / 10.0;
        let low = (sl.bed(sl.length * 0.5 - 12.0, 3.0) - sl.bed(sl.length * 0.5 - 2.0, 3.0)) / 10.0;
        assert!(up > 0.62 && up < 0.85, "{up}");
        assert!(low < up && low > 0.25, "{low}");
    }

    #[test]
    fn the_ground_is_the_drawn_lattice_and_the_bend_keeps_it() {
        let mut v = values();
        v.set("curve", Value::F32(90.0));
        let sl = Slope::new(&v, 2);
        let g = sl.grid();
        // Every lattice corner is on the ground's surface.
        for q in g.vertices.iter().step_by(97) {
            assert!((sl.ground(q[0], q[2]) - q[1]).abs() < 1e-3, "{q:?}");
        }
        // The bend keeps the middle line in place and the distances along it.
        let a = sl.warp([0.0, 1.0, 0.0]);
        assert!(a[0].abs() < 1e-4 && a[2].abs() < 1e-4);
        let (p, q) = (sl.warp([0.0, 0.0, 10.0]), sl.warp([0.0, 0.0, 11.0]));
        let d = ((p[0] - q[0]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
        assert!((d - 1.0).abs() < 0.01, "{d}");
    }
}
