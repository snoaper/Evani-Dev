//! Flat terrain (`terrain-flat-terrain`; Asset Studio column 80, 2026-11-22):
//! level ground a player stands on. By default it is the plot it always was
//! in shape: a 30 m square of gently uneven ground cut out of the land with
//! soil sides.
//!
//! It draws no turf of its own (2026-11-23, the owner: Flat terrain is made
//! from its blocks). Its parts are bare land; its Turf mix (`planned:turf`,
//! catalog/procedural/blocks.json) is its ground: the mix's dark loam
//! dresses the bare parts (a surface link, the loam's folded paint) and its
//! short grass grows over them (a cover for evani-grass, [`Flat::cover`]).
//! Its sky and haze are its other blocks, the dynamic sky dome and the
//! distance fog ([`crate::linked`]). A build that doesn't compose it draws
//! the bare parts flat in their colours (`color` on top, `soil` on the sides
//! and in the hollows).
//!
//! Three params, all 0 by default, make it the open plain of its reference
//! picture (a wide, level expanse running flat to a straight horizon):
//! - `horizon`: the land runs on round the square out to this far, one
//!   seamless grid whose cells grow outwards, so from a standing eye the
//!   ground meets the sky in a straight line (no soil sides then: it is set
//!   into the world).
//! - `lumps`: tussocky lumps a stride or two across, real relief on top of
//!   the gentle `bumps`.
//! - `worn`: worn hollows where the turf has gone and the bare soil lies a
//!   little lower, real geometry with a ragged outline (the grass leaves
//!   them bare). Where they lie depends only on the ground's place, so the
//!   mesh, the grass and a game agree ([`Flat::worn_at`]). On the plain
//!   (`horizon` set) a worn patch's bare soil stands just over the level
//!   ground its grass grows from instead, over the grass cover's carpet
//!   (which evani-grass lays flat at a patch's lowest point), with a few
//!   blade tips through it; and the fine turf lumps are a share of `bumps`,
//!   so a plain with no bumps or lumps is level under its grass and the
//!   carpet covers it whole (round 3, 2026-11-25).
//!
//! [`Flat`] is the land itself (the drawn square, the height function behind
//! it, the hollows), so a game can stand its player on it and hand evani-grass
//! the short grass that grows on it ([`Flat::grass`], [`Flat::cover`],
//! feature `flat-grass`): blades on the land's own ground, the hollows left
//! bare.
//!
//! Inspired by three.js PlaneGeometry (MIT): a segmented ground grid; written
//! fresh here.

use evani_procedural::land::{patchy, soil_sides, turf};
use evani_procedural::surface::presets as sp;
use evani_procedural::{Output, ParamSpec as P, Part, Values, detail, geo, noise};

type Mesh = evani_render::mesh::Mesh;

/// The colour param's default: the lawn's own green (linear), the top's
/// plain colour where nothing dresses it.
pub const GRASS: [f32; 3] = [0.07, 0.13, 0.03];
/// The soil param's default: dark loam (linear).
pub const SOIL: [f32; 3] = [0.13, 0.09, 0.06];
/// Fewest grid cells a side.
const RES: u32 = 96;
/// How far a grass cover's carpet stands over the land it covers (m): clear
/// of its triangles at a distance (at 5 mm the far land won the depth test
/// and showed through the carpet).
#[cfg(feature = "flat-grass")]
const SWARD: f32 = 0.03;
/// How far a worn hollow lies under the turf round it (m).
const HOLLOW: f32 = 0.045;
/// On the plain (`horizon` > 0), how far a worn patch's bare soil stands
/// over the level ground the sward grows from (m): over the grass cover's
/// carpet (`SWARD` up), just under the short grass's tips, so the patch
/// reads as bare soil in the sward with a few blade tips through it.
const RISE: f32 = 0.085;
/// On the plain, how far in from the square's edge the worn patches stop
/// (m): clear of the coarse cover patches round the fine ones.
const WORN_IN: f32 = 4.0;
/// The Gothic plain's worn paths ([`Flat::styled`]): how far a path's floor
/// lies under the ground round it (m), how high the clods on that floor
/// stand (m), how far under the land the blades on a path stand (m: out of
/// sight, so a path is bare), how far in from the square's edge the paths
/// stop (m), and how far from the middle the paths' floors are cut fine
/// enough for their clods (m) and how fine (the longest edge, m).
const PATH_DEEP: f32 = 0.035;
const CLOD: f32 = 0.03;
#[cfg(feature = "flat-grass")]
const PATH_SINK: f32 = 0.6;
const PATH_IN: f32 = 1.5;
const PATH_FINE: f32 = 5.5;
const CLOD_EDGE: f32 = 0.06;

pub const PARAMS: [P; 10] = [
    P::num("size", 30.0, 4.0, 400.0).unit("m").describe("Width of the square (m)"),
    P::num("bumps", 0.05, 0.0, 2.0).unit("m").describe("Height of the gentle bumps (m)"),
    P::color("color", GRASS).describe("Grass colour of its own turf (when it isn't drawn from its blocks)"),
    P::num("bare", 0.25, 0.0, 1.0).describe("Bare, worn soil patches of its own turf (0: all grass; when it isn't drawn from its blocks)"),
    P::num("edge", 0.3, 0.0, 3.0).unit("m").describe("Depth of the soil sides (m; 0: none, for a terrain set into a world)"),
    // Asset Studio column 80: the open plain. All off by default, so the
    // plot is as it was.
    P::num("horizon", 0.0, 0.0, 20000.0).unit("m").describe("The land past the square: the level ground runs on round it out to this far (m from the middle; 0: none, the plot alone)"),
    P::num("lumps", 0.0, 0.0, 0.5).unit("m").describe("Height of the tussocky lumps a stride or two across (m; 0: none)"),
    P::num("worn", 0.0, 0.0, 1.0).describe("Worn hollows of bare soil, a little lower than the turf (real geometry; 0: none)"),
    P::color("soil", SOIL).describe("Soil colour of its own sides and worn hollows (when it isn't drawn from its blocks)"),
    // 2026-11-23: drawn from its blocks. Composed (evani_procedural_lib::
    // linked turns it on), the land is bare and its Turf mix dresses it; a
    // build that doesn't compose it (the served Material library) keeps the
    // turf it always had.
    P::num("blocks", 0.0, 0.0, 1.0).describe("1: drawn from its blocks (bare land its Turf mix dresses; set when it is composed); 0: its own turf"),
];

/// The flat terrain's land: one place for the drawn mesh, the grass's ground
/// and a game's player.
pub struct Flat {
    pub size: f32,
    /// The soil depth the square stands on (m).
    pub depth: f32,
    /// The land past the square (m from the middle; 0: none).
    pub horizon: f32,
    /// The worn hollows' share (0: none).
    pub worn: f32,
    /// The square's top surface as drawn (before the hollows' outline is cut
    /// finer).
    pub mesh: Mesh,
    /// Grid cells and points a side.
    pub cells: u32,
    pub n: usize,
    half: f32,
    bumps: f32,
    lumps: f32,
    seed: u32,
    /// The square's lowest ground before it is set on y = 0.
    lo: f32,
    /// The worn ground as narrow winding paths ([`Flat::styled`]).
    paths: bool,
}

impl Flat {
    pub fn new(v: &Values, seed: u32) -> Self {
        Self::build(v, seed, false)
    }

    /// The land as art style `style` draws it: in Gothic Hand-Drawn (`WK16`)
    /// the open plain's worn ground is narrow winding paths and small gaps
    /// between the clumps of grass, not broad patches (Evani.commons column
    /// 234 round 2, 2026-12-07: its reference's bare soil winds between the
    /// tufts). A path is a shallow hollow with clods on its floor, real
    /// geometry cut fine round the middle; the grass leaves it bare and its
    /// Turf mix's loam is the ground between the clumps (see
    /// [`Flat::cover`]). Every other style, and the plot, is [`Flat::new`].
    pub fn styled(v: &Values, seed: u32, style: &str) -> Self {
        Self::build(v, seed, style == "WK16" && v.f("horizon") > v.f("size") * 0.5 + 1.0 && v.f("worn") > 0.0)
    }

    /// Whether the worn ground is winding paths ([`Flat::styled`]).
    pub fn pathed(&self) -> bool {
        self.paths
    }

    fn build(v: &Values, seed: u32, paths: bool) -> Self {
        let size = v.f("size");
        let cells = ((size / 0.3).round() as u32).clamp(RES, 200);
        let horizon = v.f("horizon").max(0.0);
        let mut l = Self {
            size,
            depth: v.f("edge").max(0.0),
            horizon: if horizon > size * 0.5 + 1.0 { horizon } else { 0.0 },
            worn: v.f("worn").clamp(0.0, 1.0),
            mesh: Mesh::default(),
            cells,
            n: cells as usize + 1,
            half: size * 0.5,
            bumps: v.f("bumps"),
            lumps: v.f("lumps").max(0.0),
            seed,
            lo: 0.0,
            paths,
        };
        let mut m = geo::height_grid([size; 2], cells, |x, z| l.raw(x, z));
        let (lo, _) = geo::bounds(&m);
        l.lo = lo[1];
        for p in &mut m.vertices {
            p[1] -= lo[1];
        }
        if l.depth > 0.0 {
            for p in &mut m.vertices {
                p[1] += l.depth;
            }
        }
        l.mesh = m;
        l
    }

    /// The height function before the square is set on the ground: gentle
    /// bumps and a fine lumpy turf; with `lumps`, tussocky lumps on top; with
    /// `worn`, the hollows pressed in.
    fn raw(&self, x: f32, z: f32) -> f32 {
        let h = self.base(x, z);
        if self.worn <= 0.0 {
            return h;
        }
        // A path: a shallow hollow, clods on its floor.
        if self.paths {
            let w = self.wear(x, z);
            return h - PATH_DEEP * w + CLOD * self.clods(x, z) * noise::smoothstep(0.35, 0.85, w);
        }
        // On the plain a worn patch stands over the sward's carpet (see
        // `RISE`); on the plot it is a hollow.
        if self.plain() { h + RISE * self.wear(x, z) } else { h - HOLLOW * self.wear(x, z) }
    }

    /// Whether the land is the open plain (`horizon` set).
    fn plain(&self) -> bool {
        self.horizon > 0.0
    }

    /// The fine turf lumps' height (m): the plot's own 35 mm; on the plain a
    /// share of the bumps, so with no bumps the plain is level under its
    /// grass (a grass cover lays its carpet flat over each patch, so relief
    /// under it showed as bare land through the carpet, 2026-11-25).
    fn fine(&self) -> f32 {
        if self.plain() { 0.7 * self.bumps.max(0.0) } else { 0.035 }
    }

    /// The height function without the worn patches: gentle bumps and a
    /// fine lumpy turf; with `lumps`, tussocky lumps on top.
    fn base(&self, x: f32, z: f32) -> f32 {
        let s = self.seed;
        let mut h = self.bumps * (noise::fbm(x * 0.12, z * 0.12, s, 4, 2.0, 0.5) * 0.5 + 0.5) + self.fine() * noise::fbm(x * 1.9, z * 1.9, s ^ 0x77, 3, 2.0, 0.5);
        if self.lumps > 0.0 {
            // Rounded hummocks about two metres apart with flatter ground
            // between them.
            h += self.lumps * noise::smoothstep(-0.25, 0.55, noise::fbm(x * 0.45, z * 0.45, s ^ 0x1b3, 2, 2.0, 0.5));
        }
        h
    }

    /// How worn the ground is at (x, z): 0 turf, 1 the floor of a hollow,
    /// rising over a ragged rim. Only on the square itself (the land past it
    /// is seen from afar, its cells too coarse for a hollow), fading out
    /// towards its edge.
    fn wear(&self, x: f32, z: f32) -> f32 {
        if self.worn <= 0.0 {
            return 0.0;
        }
        let inner = self.half - self.size / self.cells as f32 - x.abs().max(z.abs());
        if inner <= 0.0 {
            return 0.0;
        }
        if self.paths {
            return self.path(x, z) * noise::smoothstep(PATH_IN, PATH_IN + 2.0, inner);
        }
        let s = self.seed;
        let (wx, wz) = noise::warp(x * 0.3, z * 0.3, s ^ 0x3a7, 0.8, 0.5);
        let f = noise::fbm(wx, wz, s ^ 0x9e1, 4, 2.0, 0.55) + 0.12 * noise::fbm(x * 2.3, z * 2.3, s ^ 0x9e2, 2, 2.0, 0.5);
        // More of the field passes the threshold as `worn` rises: about a
        // twentieth of the ground at a half, a seventh at 1.
        let th = 0.62 - 0.34 * self.worn;
        let (a, b) = if self.plain() { (WORN_IN, WORN_IN + 2.0) } else { (0.0, 2.0) };
        noise::smoothstep(th, th + 0.1, f) * noise::smoothstep(a, b, inner)
    }

    /// The Gothic plain's worn ground at (x, z), 0 turf .. 1 a path's floor:
    /// narrow paths that wind along the zero lines of a warped field, a
    /// stride or two apart, wider here and thinner there, breaking off in
    /// places, with a ragged edge; and small gaps between the clumps. More
    /// and wider with `worn`.
    fn path(&self, x: f32, z: f32) -> f32 {
        let s = self.seed;
        let (wx, wz) = noise::warp(x * 0.3, z * 0.3, s ^ 0x51d, 0.8, 0.6);
        let f = noise::fbm(wx, wz, s ^ 0x7a3, 2, 2.0, 0.45);
        let run = noise::smoothstep(-0.25, 0.15, noise::fbm(x * 0.19 + 40.0, z * 0.19, s ^ 0x2d1, 2, 2.0, 0.5));
        let rag = 0.025 * noise::fbm(x * 4.3, z * 4.3, s ^ 0x9e2, 2, 2.0, 0.5);
        let w = (0.02 + 0.1 * self.worn) * (0.45 + 0.9 * run);
        let line = (1.0 - noise::smoothstep(w * 0.55, w, (f + rag).abs())) * noise::smoothstep(0.08, 0.3, run);
        let g = noise::fbm(x * 1.6, z * 1.6, s ^ 0x6a9, 2, 2.0, 0.5) + rag * 2.0;
        let th = 0.5 - 0.22 * self.worn;
        line.max(noise::smoothstep(th, th + 0.07, g))
    }

    /// The clods on a path's floor at (x, z), 0..1: lumps a hand across with
    /// cracks between them, and crumbs on them.
    fn clods(&self, x: f32, z: f32) -> f32 {
        let s = self.seed;
        let (f1, f2) = noise::cells2(x * 9.0, z * 9.0, s ^ 0xc10d);
        let lump = (1.0 - noise::smoothstep(0.1, 0.62, f1)) * noise::smoothstep(0.0, 0.16, f2 - f1);
        let crumb = 0.5 + 0.5 * noise::fbm(x * 29.0, z * 29.0, s ^ 0x77c, 2, 2.0, 0.5);
        0.72 * lump * (0.55 + 0.45 * noise::value2(x * 3.1, z * 3.1, s ^ 0x1f)) + 0.28 * crumb
    }

    /// The Gothic plain's ground as drawn: the land ([`Flat::far_mesh`]) with
    /// its paths' floors cut fine round the middle (to [`CLOD_EDGE`] within
    /// [`PATH_FINE`]; closed, no T-junctions), every point on the land's own
    /// height, so the clods and the paths' ragged rims are real geometry.
    pub fn pathed_mesh(&self) -> Mesh {
        if !self.paths {
            return if self.horizon > 0.0 { self.far_mesh() } else { self.mesh.clone() };
        }
        // (Level land past the square needs fewer cells: they grow faster
        // there, and the triangles go to the paths.)
        let mut m = self.far_grid(if self.relief() > 0.0 { 1.22 } else { 1.6 });
        detail::refine_near(&mut m, CLOD_EDGE, 12, |c, len| {
            if c[0].hypot(c[2]) > PATH_FINE {
                return false;
            }
            let r = len * 0.55;
            [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)].iter().any(|(dx, dz)| self.wear(c[0] + dx, c[2] + dz) > 0.03)
        });
        for p in &mut m.vertices {
            if self.on_square(p[0], p[2], 0.0) {
                p[1] = self.height(p[0], p[2]);
            }
        }
        // Every face of the ground faces up (a cut face must not turn over).
        let verts = &m.vertices;
        for t in m.indices.as_chunks_mut::<3>().0 {
            let (Some(a), Some(b), Some(c)) = (verts.get(t[0] as usize), verts.get(t[1] as usize), verts.get(t[2] as usize)) else { continue };
            if (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]) < 0.0 {
                t.swap(1, 2);
            }
        }
        geo::smooth_normals(&mut m);
        m
    }

    /// Whether a worn hollow of bare soil lies at (x, z).
    pub fn worn_at(&self, x: f32, z: f32) -> bool {
        self.wear(x, z) > 0.5
    }

    /// The land's height at (x, z) (m; the asset's own frame), on the square
    /// or past it.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let h = self.raw(x, z) - self.lo;
        if self.depth > 0.0 { h + self.depth } else { h }
    }

    /// The ground the sward grows from at (x, z) (m; the asset's own frame):
    /// [`Flat::ground`] on the plot; on the plain the land under a worn
    /// patch's raised soil (the level the grass round it stands on).
    pub fn sward(&self, x: f32, z: f32) -> f32 {
        if !self.plain() || self.worn <= 0.0 {
            return self.ground(x, z);
        }
        let h = self.base(x, z) - self.lo;
        if self.depth > 0.0 { h + self.depth } else { h }
    }

    /// The ground as drawn at (x, z): the square's grid, bilinear between
    /// its points (what the grass stands on), the height function past it.
    pub fn ground(&self, x: f32, z: f32) -> f32 {
        let res = (self.n - 1) as f32;
        let (u, w) = ((x / self.size + 0.5) * res, (z / self.size + 0.5) * res);
        if !(0.0..=res).contains(&u) || !(0.0..=res).contains(&w) || self.n < 2 {
            return self.height(x, z);
        }
        let (i, j) = ((u.floor() as usize).min(self.n - 2), (w.floor() as usize).min(self.n - 2));
        let (fu, fw) = (u - i as f32, w - j as f32);
        let at = |i: usize, j: usize| self.mesh.vertices.get(j * self.n + i).map_or(0.0, |p| p[1]);
        let a = at(i, j) + (at(i + 1, j) - at(i, j)) * fu;
        let b = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * fu;
        a + (b - a) * fw
    }

    /// Whether (x, z) lies on the square, `margin` m in from its edge.
    pub fn on_square(&self, x: f32, z: f32, margin: f32) -> bool {
        x.abs() < self.half - margin && z.abs() < self.half - margin
    }

    /// The land round the square out to `horizon` together with the square
    /// (one grid, so no seam): the square's own grid lines in the middle, the
    /// cells growing outwards (one and a half of the square's, a fifth more
    /// each step).
    pub fn far_mesh(&self) -> Mesh {
        self.far_grid(1.22)
    }

    /// [`Flat::far_mesh`] with the cells past the square growing by `grow`
    /// each step (1.22: a fifth more).
    fn far_grid(&self, grow: f32) -> Mesh {
        let res = self.n - 1;
        let cell = self.size / res as f32;
        let mut out = Vec::new();
        let (mut x, mut step) = (self.half, cell * 1.5);
        while x < self.horizon - 1.0 {
            x = (x + step).min(self.horizon);
            out.push(x);
            step *= grow.max(1.05);
        }
        let mut lines: Vec<f32> = out.iter().rev().map(|x| -x).collect();
        lines.extend((0..=res).map(|i| (i as f32 / res as f32 - 0.5) * self.size));
        lines.extend(out.iter().copied());
        let mut b = geo::MeshBuilder::new();
        for z in &lines {
            for x in &lines {
                b.vertex([*x, self.height(*x, *z), *z], [0.0, 1.0, 0.0]);
            }
        }
        let row = lines.len() as u32;
        for j in 0..row - 1 {
            for i in 0..row - 1 {
                let a = j * row + i;
                b.quad(a, a + row, a + row + 1, a + 1);
            }
        }
        let mut m = b.finish();
        geo::smooth_normals(&mut m);
        m
    }

    /// The land as drawn: the worn hollows' bare soil (empty with `worn` 0)
    /// and the turf. With hollows, the faces along each outline are cut finer
    /// (to about a third of a cell; the new points stay on the faces they
    /// cut, so the ground stays closed), so a hollow has a ragged rim, not
    /// the grid's saw teeth.
    pub fn drawn(&self) -> (Mesh, Mesh) {
        let mut m = if self.horizon > 0.0 { self.far_mesh() } else { self.mesh.clone() };
        if self.worn <= 0.0 {
            return (Mesh::default(), m);
        }
        let cell = self.size / self.cells as f32;
        detail::refine_near(&mut m, cell * 0.35, 3, |c, len| {
            let r = len * 0.6;
            if !self.on_square(c[0], c[2], r) {
                return false;
            }
            let here = self.worn_at(c[0], c[2]);
            [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)].iter().any(|(dx, dz)| self.worn_at(c[0] + dx, c[2] + dz) != here)
        });
        // Every face of the ground faces up: a cut face must not turn over
        // (a face turned over is culled, a hole in the ground).
        let verts = &m.vertices;
        for t in m.indices.as_chunks_mut::<3>().0 {
            let (Some(a), Some(b), Some(c)) = (verts.get(t[0] as usize), verts.get(t[1] as usize), verts.get(t[2] as usize)) else { continue };
            if (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]) < 0.0 {
                t.swap(1, 2);
            }
        }
        let mut split = detail::split_by(&m, 2, |c, _n| usize::from(!self.worn_at(c[0], c[2]))).into_iter();
        (split.next().unwrap_or_default(), split.next().unwrap_or_default())
    }

    /// The short grass that grows on the land between `min` and `max` (plan
    /// m, the asset's own frame) for evani-grass (feature `flat-grass`): a
    /// patch of the lawn kind (the short grass's own) on the land's ground,
    /// `n` x `n` heights, the worn hollows left bare (their blades sunk out
    /// of sight). A game hands it over round its player:
    /// `Grass::add_patch_on(patch, n, &heights)`, the placement's offset in
    /// `at`; several patches side by side follow the ground more finely.
    #[cfg(feature = "flat-grass")]
    pub fn grass(&self, min: [f32; 2], max: [f32; 2], at: [f32; 3], n: usize) -> (evani_grass::Patch, usize, Vec<f32>) {
        let n = n.clamp(2, 129);
        let mut h = Vec::with_capacity(n * n);
        for j in 0..n {
            for i in 0..n {
                let x = min[0] + (max[0] - min[0]) * i as f32 / (n - 1) as f32;
                let z = min[1] + (max[1] - min[1]) * j as f32 / (n - 1) as f32;
                // On the plain the blades stand on the sward's level ground
                // everywhere: a worn patch's soil stands over their feet
                // (sinking them would sink the patch's whole carpet, which
                // lies at its lowest point, under the land).
                if self.plain() {
                    // (Gothic paths: the blades on a path stand out of
                    // sight under the land, shorter at its rim.)
                    let sink = if self.paths { PATH_SINK * noise::smoothstep(0.25, 0.7, self.wear(x, z)) } else { 0.0 };
                    h.push(self.sward(x, z) + at[1] + 0.005 - sink);
                    continue;
                }
                let g = self.ground(x, z) + at[1];
                h.push(if self.worn_at(x, z) { g - 3.0 } else { g + 0.005 });
            }
        }
        let patch = evani_grass::Patch::new(evani_grass::Kind::Lawn, [at[0] + min[0], at[2] + min[1]], [at[0] + max[0], at[2] + max[1]]).feather(0.0);
        (patch, n, h)
    }

    /// How far the drawn ground can stand above or below a coarse grid laid
    /// over it (m): its bumps, lumps and fine turf lumps together.
    pub fn relief(&self) -> f32 {
        self.bumps.abs() + self.lumps + self.fine()
    }

    /// A short grass cover over the whole land (the Turf mix's short grass,
    /// a [`evani_procedural::compose::Cover`] for evani-grass; feature
    /// `flat-grass`), the placement's offset in `at`: `tiles` x `tiles`
    /// fine patches `near` metres each way round the middle (heights every
    /// `near * 2 / tiles / 128` m, so the blades stand on the land), and,
    /// when the land runs on past them, four patches round them out to its
    /// edge, where only the grass's carpet carries the sward (its blades end
    /// well inside the fine ones). A coarse patch can't follow the land's
    /// bumps, so it is lifted over them ([`Flat::relief`]) and the fine
    /// patches rise to meet it over their outer `near / 6`: no seam, no land
    /// showing through. At most `tiles * tiles + 4` patches (evani-grass
    /// takes 16).
    #[cfg(feature = "flat-grass")]
    pub fn cover(&self, near: f32, tiles: usize, at: [f32; 3]) -> Vec<(evani_grass::Patch, usize, Vec<f32>)> {
        let tiles = tiles.clamp(1, 3);
        let near = near.max(1.0);
        let edge = if self.horizon > 0.0 { self.horizon } else { self.half };
        let ring = edge > near + 1.0;
        let lift = if ring { self.relief() } else { 0.0 };
        let ramp = near / 6.0;
        let tile = near * 2.0 / tiles as f32;
        let mut out = Vec::new();
        for j in 0..tiles {
            for i in 0..tiles {
                let min = [i as f32 * tile - near, j as f32 * tile - near];
                let (patch, n, mut h) = self.grass(min, [min[0] + tile, min[1] + tile], at, 129);
                for (k, y) in h.iter_mut().enumerate() {
                    let x = min[0] + tile * (k % n) as f32 / (n - 1) as f32;
                    let z = min[1] + tile * (k / n) as f32 / (n - 1) as f32;
                    let into = near - x.abs().max(z.abs());
                    let sward = if self.paths { 0.0 } else { SWARD };
                    *y += sward + lift * noise::smoothstep(ramp, 0.0, into);
                }
                // Gothic paths: round the player the Turf mix's loam is the
                // ground between the clumps, so each fine patch's carpet
                // (laid flat at its lowest point) lies under the land, as
                // under a path.
                if self.paths
                    && let Some(y) = h.first_mut()
                {
                    *y = y.min(at[1] - PATH_SINK);
                }
                out.push((patch, n, h));
            }
        }
        if ring {
            // North and south strips the land's whole width, east and west
            // ones between them.
            for (min, max) in [([-edge, -edge], [edge, -near]), ([-edge, near], [edge, edge]), ([-edge, -near], [-near, near]), ([near, -near], [edge, near])] {
                let n = 129usize;
                let mut h = Vec::with_capacity(n * n);
                for j in 0..n {
                    for i in 0..n {
                        let x = min[0] + (max[0] - min[0]) * i as f32 / (n - 1) as f32;
                        let z = min[1] + (max[1] - min[1]) * j as f32 / (n - 1) as f32;
                        h.push(self.height(x, z) + at[1] + SWARD + lift);
                    }
                }
                let patch = evani_grass::Patch::new(evani_grass::Kind::Lawn, [at[0] + min[0], at[2] + min[1]], [at[0] + max[0], at[2] + max[1]]).feather(0.0);
                out.push((patch, n, h));
            }
        }
        out
    }
}

/// Gothic terrain exposes the land for its linked grass and loam to dress.
pub struct Styled(pub evani_procedural::FnAsset);

impl evani_procedural::ProcAsset for Styled {
    fn info(&self) -> &evani_procedural::AssetInfo {
        self.0.info()
    }

    fn params(&self) -> &[P] {
        self.0.params()
    }

    fn styles(&self) -> &[&'static str] {
        &[evani_procedural::REALISM, "WK16"]
    }

    fn generate(&self, v: &Values, seed: u64, style: &str) -> Output {
        if style != "WK16" {
            return self.0.generate(v, seed, style);
        }
        evani_procedural::FnAsset { make: gothic_ground, ..self.0 }.generate(v, seed, style)
    }
}

fn gothic_ground(v: &Values, seed: u32) -> Output {
    let land = Flat::styled(v, seed, "WK16");
    let mut parts = Vec::new();
    if land.depth > 0.0 && land.horizon <= 0.0 {
        parts.push(Part::new(soil_sides(&land.mesh, land.cells, 0.0), [0.075, 0.065, 0.064]));
    }
    // The grass cover exposes the same linked loam in every gap: one
    // continuous top, its paths' floors cut fine for their clods.
    parts.push(Part::new(land.pathed_mesh(), [0.125, 0.135, 0.13]));
    Output::Parts(parts)
}

/// The flat terrain's parts: the soil sides of a cut plot (none with a
/// `horizon`), the worn hollows and the top. Drawn from its blocks
/// (`blocks` 1) they are bare, each in its plain colour, for its Turf mix
/// to dress; else in its own patchy turf and loam, as it always was.
pub fn generate(v: &Values, seed: u32) -> Output {
    let land = Flat::new(v, seed);
    let soil = v.color("soil");
    let own = v.f("blocks") < 0.5;
    let paint = |m: Mesh, plain: [f32; 3], s: evani_procedural::surface::Surface| if own { Part::surfaced(m, s) } else { Part::new(m, plain) };
    let loam = |s: u32| sp::GROUND_SOIL_LOAM.tint(soil).seed(s).scale(0.8);
    let mut parts = Vec::new();
    if land.depth > 0.0 && land.horizon <= 0.0 {
        parts.push(paint(soil_sides(&land.mesh, land.cells, 0.0), soil, loam(seed)));
    }
    let (hollows, ground) = land.drawn();
    if !hollows.indices.is_empty() {
        parts.push(paint(hollows, soil, loam(seed ^ 0x50)));
    }
    // Its own turf (round 6): one patchy turf, its dry-grass and worn-soil
    // patches drawn by the turf shader, the bare share from the slider.
    let grass = patchy(turf(sp::GROUND_GRASS_LAWN.tint(v.color("color")).seed(seed)), v.f("bare").clamp(0.0, 1.0));
    parts.push(paint(ground, v.color("color"), grass));
    Output::Parts(parts)
}

/// The flat terrain's ground for a scene or a game (standing the player on
/// it): the square's width, grid points a side and heights row by row from
/// the -x, -z corner.
pub fn ground(v: &Values, seed: u32) -> (f32, usize, Vec<f32>) {
    let l = Flat::new(v, seed);
    (l.size, l.n, l.mesh.vertices.iter().take(l.n * l.n).map(|p| p[1]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_procedural::Value;

    /// The plain as its dev scene sets it (round 3: level under its grass).
    fn plain() -> Values {
        let mut v = Values::defaults(&PARAMS);
        for (name, x) in [("size", 80.0), ("bumps", 0.0), ("edge", 0.0), ("horizon", 9000.0), ("lumps", 0.0), ("worn", 0.5)] {
            v.set(name, Value::F32(x));
        }
        v
    }

    /// The plain as it was set before round 3: bumps, lumps and more worn
    /// ground.
    fn rough_plain() -> Values {
        let mut v = plain();
        for (name, x) in [("bumps", 0.2), ("lumps", 0.1), ("worn", 0.6)] {
            v.set(name, Value::F32(x));
        }
        v
    }

    /// A plot (no horizon) with worn hollows.
    fn worn_plot() -> Values {
        let mut v = plain();
        v.set("horizon", Value::F32(0.0));
        v.set("worn", Value::F32(0.6));
        v
    }

    /// The plot as it was before the plain's params (the library's flat
    /// terrain up to column 80), written out again: with every new param at
    /// its default the asset is that plot's ground, vertex for vertex, bare
    /// (2026-11-23: no turf of its own; its Turf mix dresses it), each part
    /// in its plain colour.
    #[test]
    fn drawn_from_its_blocks_the_default_plot_keeps_its_ground_and_draws_no_turf_of_its_own() {
        let mut v = Values::defaults(&PARAMS);
        v.set("blocks", Value::F32(1.0));
        let s = 7u32;
        let (b, size) = (v.f("bumps"), v.f("size"));
        let cells = ((size / 0.3).round() as u32).clamp(RES, 200);
        let mut m = geo::height_grid([size; 2], cells, |x, z| b * (noise::fbm(x * 0.12, z * 0.12, s, 4, 2.0, 0.5) * 0.5 + 0.5) + 0.035 * noise::fbm(x * 1.9, z * 1.9, s ^ 0x77, 3, 2.0, 0.5));
        evani_procedural::shapes::to_ground(&mut m);
        let depth = v.f("edge").max(0.0);
        for p in &mut m.vertices {
            p[1] += depth;
        }
        let was = Output::Parts(vec![Part::new(soil_sides(&m, cells, 0.0), SOIL), Part::new(m, GRASS)]);
        let out = generate(&v, s);
        assert_eq!(out, was);
        let Output::Parts(ps) = &out else { panic!("parts") };
        assert!(ps.iter().all(|p| p.surface.is_none()), "no turf or soil paint of its own");
    }

    /// Not composed (the served Material library), the plot is as it was
    /// before the plain's params, vertex for vertex and paint for paint: its
    /// own patchy turf and loam sides.
    #[test]
    fn the_default_plot_is_unchanged() {
        let v = Values::defaults(&PARAMS);
        let s = 7u32;
        let (b, size) = (v.f("bumps"), v.f("size"));
        let cells = ((size / 0.3).round() as u32).clamp(RES, 200);
        let mut m = geo::height_grid([size; 2], cells, |x, z| b * (noise::fbm(x * 0.12, z * 0.12, s, 4, 2.0, 0.5) * 0.5 + 0.5) + 0.035 * noise::fbm(x * 1.9, z * 1.9, s ^ 0x77, 3, 2.0, 0.5));
        evani_procedural::shapes::to_ground(&mut m);
        let grass = patchy(turf(sp::GROUND_GRASS_LAWN.tint(v.color("color")).seed(s)), v.f("bare").clamp(0.0, 1.0));
        let depth = v.f("edge").max(0.0);
        for p in &mut m.vertices {
            p[1] += depth;
        }
        let was = Output::Parts(vec![Part::surfaced(soil_sides(&m, cells, 0.0), sp::GROUND_SOIL_LOAM.tint([0.13, 0.09, 0.06]).seed(s).scale(0.8)), Part::surfaced(m, grass)]);
        assert_eq!(generate(&v, s), was);
    }

    /// One number for a whole generated asset (FNV-1a): every part's
    /// vertices and indices bit for bit, its colour, its look material, its
    /// surface (the paint it draws with, as `{:?}` writes it) and its uvs.
    fn fingerprint(out: &Output) -> u64 {
        fn eat(h: &mut u64, bytes: &[u8]) {
            for b in bytes {
                *h ^= u64::from(*b);
                *h = h.wrapping_mul(0x0100_0000_01b3);
            }
        }
        let Output::Parts(parts) = out else { panic!("parts") };
        let mut h = 0xcbf2_9ce4_8422_2325_u64;
        eat(&mut h, &(parts.len() as u32).to_le_bytes());
        for p in parts {
            eat(&mut h, &(p.mesh.vertices.len() as u32).to_le_bytes());
            for x in p.mesh.vertices.iter().flatten() {
                eat(&mut h, &x.to_bits().to_le_bytes());
            }
            eat(&mut h, &(p.mesh.indices.len() as u32).to_le_bytes());
            for i in &p.mesh.indices {
                eat(&mut h, &i.to_le_bytes());
            }
            for x in p.color {
                eat(&mut h, &x.to_bits().to_le_bytes());
            }
            eat(&mut h, p.material.as_bytes());
            eat(&mut h, format!("{:?}", p.surface).as_bytes());
            for x in p.uvs.iter().flatten() {
                eat(&mut h, &x.to_bits().to_le_bytes());
            }
        }
        h
    }

    /// The library tile as the served Material library shows it (not
    /// composed: no compose table, every param at its default) is the tile
    /// it was before Flat terrain was made from its blocks (commons rebuild
    /// E-8, BUGS F-54: a rework once left it in plain colours): the same
    /// parts, vertex for vertex and paint for paint, from the generator and
    /// from the library's own registry. Written and pinned on the code as it
    /// was before the rework. The numbers move only when the tile really
    /// changes (or the platform's maths does: then compare the pictures, see
    /// `.evani/shots/flat-from-blocks/`, before writing new ones in).
    #[test]
    fn uncomposed_tile_is_unchanged() {
        let out = generate(&Values::defaults(&PARAMS), 7);
        let Output::Parts(parts) = &out else { panic!("parts") };
        assert_eq!(parts.len(), 2, "the soil sides and the top");
        assert!(parts.iter().all(|p| p.surface.is_some()), "its own turf and loam paint, never a plain colour");
        // The gradient noise uses native f32 sin/cos. Apple Silicon's
        // low bits differ. Both pins there come from the original tile
        // in 26fbc46, verified vertex for vertex against this generator.
        let (direct, registered) = if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
            (0x49ed_7a86_a044_2053, 0x2783_b346_72d9_7594)
        } else {
            (0xeb1a_74c7_ce23_d3db, 0xc83a_3675_79e1_f9a8)
        };
        assert_eq!(fingerprint(&out), direct, "the generator at its defaults, seed 7");
        let r = crate::registry();
        let mut reg = evani_core::params::ParamRegistry::default();
        assert!(r.register_params(&mut reg).is_ok());
        let Some(made) = r.generate(&reg, "terrain-flat-terrain", evani_procedural::style::REALISM) else { panic!("compiled in") };
        let Output::Parts(parts) = &made.output else { panic!("parts") };
        assert!(parts.iter().all(|p| p.surface.is_some()), "the library's tile draws in its turf and loam");
        assert_eq!(fingerprint(&made.output), registered, "the library's own tile (its registry, every param at its default)");
    }

    /// With a horizon the level ground runs on to it in one closed grid: no
    /// soil sides, flat to within its bumps and lumps, inside the landscape
    /// budget.
    #[test]
    fn the_plain_runs_flat_to_its_horizon() {
        for (v, relief) in [(rough_plain(), 0.6), (plain(), RISE + 1e-4)] {
            let out = generate(&v, 3);
            assert!(out.is_valid());
            let (lo, hi) = out.bounds().expect("the plain has a mesh");
            assert!(lo[0] <= -8999.0 && hi[0] >= 8999.0 && lo[2] <= -8999.0 && hi[2] >= 8999.0, "{lo:?} {hi:?}");
            assert!(hi[1] - lo[1] < relief, "level ground: {} m of relief", hi[1] - lo[1]);
            assert!(out.triangles() < 400_000, "{} triangles", out.triangles());
            let Output::Parts(parts) = &out else { panic!("parts") };
            assert_eq!(parts.len(), 2, "worn patches and turf, no soil sides");
        }
        // With no bumps the plain is level under its grass: only the worn
        // patches stand off it.
        let land = Flat::new(&plain(), 3);
        for (x, z) in [(0.0, 0.0), (13.0, -7.0), (-25.0, 31.0), (60.0, 0.0), (-3000.0, 800.0)] {
            assert!(land.sward(x, z).abs() < 1e-5, "the sward's ground at ({x}, {z}): {}", land.sward(x, z));
        }
    }

    /// On a plot the worn hollows are real geometry: their soil lies lower
    /// than the turf, on the square only, where `worn_at` says.
    #[test]
    fn worn_hollows_lie_lower_than_the_turf() {
        let v = worn_plot();
        let land = Flat::new(&v, 3);
        let (hollows, turf) = land.drawn();
        assert!(hollows.triangles() > 50, "{} triangles of bare soil", hollows.triangles());
        let share = hollows.triangles() as f32 / (hollows.triangles() + turf.triangles()) as f32;
        assert!(share < 0.3, "the soil is in patches: {share}");
        let mut v0 = v.clone();
        v0.set("worn", Value::F32(0.0));
        let whole = Flat::new(&v0, 3);
        let mut deepest = 0.0f32;
        for p in &hollows.vertices {
            assert!(land.on_square(p[0], p[2], 0.0), "a hollow past the square at {p:?}");
            deepest = deepest.max(whole.raw(p[0], p[2]) - land.raw(p[0], p[2]));
        }
        assert!(deepest > HOLLOW * 0.9 && deepest <= HOLLOW + 1e-4, "the hollows are {deepest} m deep");
    }

    /// On the plain a worn patch is bare soil standing over the level
    /// ground the sward grows from (so over the grass cover's carpet), on
    /// the square only and clear of its edge; the ground stays whole.
    #[test]
    fn on_the_plain_worn_patches_stand_over_the_sward() {
        for v in [plain(), rough_plain()] {
            worn_patches_on_the_plain(&v);
        }
    }

    fn worn_patches_on_the_plain(v: &Values) {
        let land = Flat::new(v, 3);
        let (hollows, turf) = land.drawn();
        assert!(hollows.triangles() > 50, "{} triangles of bare soil", hollows.triangles());
        let share = hollows.triangles() as f32 / (hollows.triangles() + turf.triangles()) as f32;
        assert!(share < 0.3, "the soil is in patches: {share}");
        let mut highest = 0.0f32;
        for p in &hollows.vertices {
            assert!(land.on_square(p[0], p[2], WORN_IN), "a worn patch near or past the square's edge at {p:?}");
            highest = highest.max(land.raw(p[0], p[2]) - land.base(p[0], p[2]));
        }
        assert!(highest > RISE * 0.9 && highest <= RISE + 1e-4, "the worn patches stand {highest} m over the sward");
        // Past the square the land is all turf.
        assert!(!land.worn_at(60.0, 0.0) && !land.worn_at(0.0, -400.0));
        // The ground is whole: its faces cover the land's whole plan, 18 km
        // by 18 km (a face lost along a patch's rim would be a hole).
        let mut area = 0.0f64;
        for m in [&hollows, &turf] {
            for t in m.indices.as_chunks::<3>().0 {
                let (a, b, c) = (m.vertices[t[0] as usize], m.vertices[t[1] as usize], m.vertices[t[2] as usize]);
                area += 0.5 * f64::from(((b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2])).abs());
            }
        }
        let on_square: f64 = hollows.indices.as_chunks::<3>().0.iter().map(|t| {
            let (a, b, c) = (hollows.vertices[t[0] as usize], hollows.vertices[t[1] as usize], hollows.vertices[t[2] as usize]);
            0.5 * f64::from(((b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2])).abs())
        }).sum();
        assert!((area / (18_000.0f64 * 18_000.0) - 1.0).abs() < 1e-4, "the ground covers {area} m2");
        let near: f64 = turf.indices.as_chunks::<3>().0.iter().filter_map(|t| {
            let (a, b, c) = (turf.vertices[t[0] as usize], turf.vertices[t[1] as usize], turf.vertices[t[2] as usize]);
            [a, b, c].iter().all(|p| p[0].abs() <= 40.001 && p[2].abs() <= 40.001).then(|| 0.5 * f64::from(((b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2])).abs()))
        }).sum();
        assert!((near + on_square - 6400.0).abs() < 0.05, "the square's ground covers {} m2 of 6400", near + on_square);
        // No face of the ground is turned over (it would be a hole).
        for m in [&hollows, &turf] {
            for t in m.indices.as_chunks::<3>().0 {
                let (a, b, c) = (m.vertices[t[0] as usize], m.vertices[t[1] as usize], m.vertices[t[2] as usize]);
                assert!((b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]) >= 0.0, "a face turned over at {a:?}");
            }
        }
    }

    /// The land's height and its drawn ground agree at the grid's points, on
    /// the square and past it.
    #[test]
    fn the_ground_is_the_drawn_land() {
        let land = Flat::new(&plain(), 9);
        let far = land.far_mesh();
        for p in far.vertices.iter().step_by(97) {
            assert!((land.ground(p[0], p[2]) - p[1]).abs() < 1e-3, "{p:?} against {}", land.ground(p[0], p[2]));
        }
    }

    /// On a plot the short grass stands on the land's ground and leaves the
    /// hollows bare.
    #[cfg(feature = "flat-grass")]
    #[test]
    fn the_grass_leaves_the_hollows_bare() {
        let land = Flat::new(&worn_plot(), 3);
        let (patch, n, h) = land.grass([-13.0, -13.0], [13.0, 13.0], [0.0; 3], 129);
        assert_eq!((n, h.len()), (129, 129 * 129));
        let sunk = h.iter().filter(|y| **y < -1.0).count();
        assert!(sunk > 0 && sunk < h.len() / 3, "{sunk} of {} samples in a hollow", h.len());
        let g = evani_grass::Grass::default();
        assert_eq!(g.add_patch_on(patch, n, &h), Some(0));
    }

    /// How far over a patch's lowest height evani-grass lays its ground
    /// carpet, one flat quad a patch (`grass_draw.wgsl`, `vs_ground`).
    #[cfg(feature = "flat-grass")]
    const CARPET: f32 = 0.003;

    /// The fix of round 3 (2026-11-25): on the plain each fine patch's
    /// carpet, which evani-grass lays flat at the patch's lowest point,
    /// lies over the land everywhere but on the worn patches, whose bare
    /// soil stands over it, and the blades stand at the carpet. Before, the
    /// plain's bumps and lumps and the blades sunk 3 m in the hollows put
    /// every fine patch's carpet under the land: bare land all round the
    /// player, the sward starting in a hard line where the coarse patches
    /// lifted it back over the land.
    #[cfg(feature = "flat-grass")]
    #[test]
    fn on_the_plain_the_carpet_lies_over_the_land_but_its_worn_patches() {
        let land = Flat::new(&plain(), 3);
        let cover = land.cover(39.0, 3, [0.0; 3]);
        let (mut under, mut over) = (0usize, 0usize);
        for (patch, n, h) in cover.iter().take(9) {
            let lo = h.iter().copied().fold(f32::MAX, f32::min);
            let hi = h.iter().copied().fold(f32::MIN, f32::max);
            assert!(hi - lo < 0.01, "the blades stand at the carpet: {} m between them", hi - lo);
            let carpet = lo + CARPET;
            for j in (0..*n).step_by(3) {
                for i in (0..*n).step_by(3) {
                    let x = patch.min[0] + (patch.max[0] - patch.min[0]) * i as f32 / (*n - 1) as f32;
                    let z = patch.min[1] + (patch.max[1] - patch.min[1]) * j as f32 / (*n - 1) as f32;
                    let g = land.ground(x, z);
                    // (Clear of every worn patch by half a metre: a patch's
                    // rim rises through the carpet by design.)
                    let clear = [(0.0, 0.0), (0.5, 0.0), (-0.5, 0.0), (0.0, 0.5), (0.0, -0.5), (0.5, 0.5), (-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5)].iter().all(|(dx, dz)| land.wear(x + dx, z + dz) <= 0.0);
                    if clear {
                        assert!(g < carpet - 0.01, "the land shows through the carpet at ({x}, {z}): {g} against {carpet}");
                        under += 1;
                    } else if land.wear(x, z) > 0.75 {
                        let soil = land.height(x, z);
                        assert!(soil > carpet + 0.015, "a worn patch lies under the carpet at ({x}, {z}): {soil} against {carpet}");
                        over += 1;
                    }
                }
            }
        }
        // (Samples 0.6 m apart: most of the plain, and the cores of a few
        // worn patches.)
        assert!(under > 10_000 && over >= 8, "{under} samples under the carpet, {over} in worn patches' cores");
        // The coarse patches' carpet past them lies in the same plane.
        for (_, _, h) in cover.iter().skip(9) {
            let lo = h.iter().copied().fold(f32::MAX, f32::min);
            assert!((lo + CARPET - (SWARD + 0.005 + CARPET)).abs() < 0.01, "a coarse carpet at {lo}");
        }
        // The plain as it was set before (0.2 m bumps, 0.1 m lumps) has its
        // fine carpets under the land.
        let rough = Flat::new(&rough_plain(), 3);
        let c = rough.cover(39.0, 3, [0.0; 3]);
        let (patch, n, h) = &c[4];
        let lo = h.iter().copied().fold(f32::MAX, f32::min);
        let mid = rough.ground((patch.min[0] + patch.max[0]) * 0.5, (patch.min[1] + patch.max[1]) * 0.5);
        assert!(lo + CARPET < mid && *n == 129, "the rough plain's carpet {lo} lay under its land {mid}");
    }

    /// The Turf mix's short grass covers the whole plain: nine fine tiles
    /// round the middle on the land's ground, four coarse ones out to the
    /// horizon over its bumps, all accepted by evani-grass; the fine tiles
    /// meet the coarse ones at the same height.
    #[cfg(feature = "flat-grass")]
    #[test]
    fn the_cover_runs_the_sward_to_the_horizon_without_a_seam() {
        let land = Flat::new(&plain(), 3);
        let cover = land.cover(39.0, 3, [0.0; 3]);
        assert_eq!(cover.len(), 13);
        let g = evani_grass::Grass::default();
        for (patch, n, h) in &cover {
            assert!(g.add_patch_on(*patch, *n, h).is_some());
        }
        // A coarse patch's heights stand over the land everywhere it lies.
        let (_, n, h) = &cover[9];
        let lift = land.relief();
        for (k, y) in h.iter().enumerate().step_by(37) {
            let x = -9000.0 + 18000.0 * (k % n) as f32 / (*n - 1) as f32;
            let z = -9000.0 + (9000.0 - 39.0) * (k / n) as f32 / (*n - 1) as f32;
            assert!((y - land.height(x, z) - lift - SWARD).abs() < 1e-3);
        }
        // At the fine tiles' outer edge the sward is lifted as far.
        let (_, n, h) = &cover[0];
        let corner = h[0] - land.ground(-39.0, -39.0);
        assert!((corner - lift - SWARD).abs() < 0.01 || land.worn_at(-39.0, -39.0), "{corner} against {lift}");
        let middle = &cover[4].2;
        let at = middle[(n / 2) * n + n / 2] - land.ground(0.0, 0.0);
        assert!((at - SWARD).abs() < 0.01 || land.worn_at(0.0, 0.0), "only the carpet's own lift in the middle: {at}");
        // The plot alone (no horizon) gets only the fine tiles, unlifted.
        let mut v = plain();
        v.set("horizon", Value::F32(0.0));
        assert_eq!(Flat::new(&v, 3).cover(39.0, 3, [0.0; 3]).len(), 9);
    }
    /// The Gothic plain as its dev scene sets it (column 234 round 2).
    fn gothic_plain() -> Values {
        let mut v = Values::defaults(&PARAMS);
        for (name, x) in [("size", 30.0), ("bumps", 0.0), ("edge", 0.0), ("horizon", 1800.0), ("lumps", 0.0), ("worn", 0.65), ("blocks", 1.0)] {
            v.set(name, Value::F32(x));
        }
        v
    }

    /// Only the Gothic open plain wears paths: narrow ones, a small share of
    /// the ground, each a shallow hollow under the level turf; every other
    /// style, and the plot, keeps its land as it was.
    #[test]
    fn the_gothic_plain_wears_narrow_winding_paths() {
        let v = gothic_plain();
        let l = Flat::styled(&v, 7, "WK16");
        assert!(l.pathed());
        assert!(!Flat::styled(&v, 7, "WK24").pathed() && !Flat::styled(&worn_plot(), 7, "WK16").pathed() && !Flat::new(&v, 7).pathed());
        let (mut worn, mut all, mut low, mut turf) = (0usize, 0usize, 0.0f32, 0.0f32);
        for j in 0..220 {
            for i in 0..220 {
                let (x, z) = (-11.0 + 0.1 * i as f32, -11.0 + 0.1 * j as f32);
                all += 1;
                if l.worn_at(x, z) {
                    worn += 1;
                    low += l.sward(x, z) - l.height(x, z);
                } else if l.wear(x, z) <= 0.0 {
                    turf = turf.max((l.height(x, z) - l.sward(x, z)).abs());
                }
            }
        }
        let share = worn as f32 / all as f32;
        assert!((0.04..0.3).contains(&share), "paths are a small share of the ground: {share}");
        assert!(low / worn as f32 > 0.005, "a path lies under the turf round it: {}", low / worn as f32);
        assert!(turf < 1e-4, "the turf is level: {turf}");
        // A path is narrow: from a point on one, turf lies within a stride
        // some way (most paths are well under a metre across).
        let mut narrow = 0usize;
        let mut on = 0usize;
        for j in 0..110 {
            for i in 0..110 {
                let (x, z) = (-11.0 + 0.2 * i as f32, -11.0 + 0.2 * j as f32);
                if l.worn_at(x, z) {
                    on += 1;
                    if [(0.6, 0.0), (-0.6, 0.0), (0.0, 0.6), (0.0, -0.6)].iter().any(|(dx, dz)| !l.worn_at(x + dx, z + dz)) {
                        narrow += 1;
                    }
                }
            }
        }
        assert!(narrow as f32 > 0.7 * on as f32, "narrow paths, not broad patches: {narrow} of {on}");
    }

    /// The Gothic plain's drawn ground: one closed top with every face up,
    /// its paths' floors cut fine round the middle, within the block's
    /// triangle budget as the scene sets it.
    #[test]
    fn the_gothic_plain_draws_its_paths_within_the_triangle_budget() {
        let v = gothic_plain();
        let Output::Parts(ps) = gothic_ground(&v, 7) else { panic!("parts") };
        assert_eq!(ps.len(), 1, "one continuous top");
        let m = &ps[0].mesh;
        let tris = m.indices.len() / 3;
        let land = Flat::styled(&v, 7, "WK16");
        let coarse = land.far_grid(1.6).indices.len() / 3;
        assert!(coarse < Flat::new(&v, 7).far_mesh().indices.len() / 3, "level far land takes fewer cells");
        assert!(tris > coarse + 20_000, "the paths are cut fine: {tris} against {coarse}");
        assert!(tris < 100_000, "within the triangle budget: {tris}");
        for t in m.indices.as_chunks::<3>().0 {
            let (a, b, c) = (m.vertices[t[0] as usize], m.vertices[t[1] as usize], m.vertices[t[2] as usize]);
            assert!((b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]) >= 0.0, "every face up");
        }
        // The default Gothic plot (no horizon) has no paths: its tile's count
        // is the plot's own.
        let Output::Parts(plot) = gothic_ground(&Values::defaults(&PARAMS), 7) else { panic!("parts") };
        assert_eq!(plot.iter().map(|p| p.mesh.indices.len() / 3).sum::<usize>(), 20_800);
    }

    /// On the Gothic plain the grass leaves a path bare (its blades stand
    /// out of sight under the land) and stands on the land beside it; each
    /// fine patch's carpet lies under the land, so the loam is the ground
    /// between the clumps.
    #[cfg(feature = "flat-grass")]
    #[test]
    fn on_the_gothic_plain_the_grass_leaves_the_paths_bare() {
        let v = gothic_plain();
        let l = Flat::styled(&v, 7, "WK16");
        let cover = l.cover(14.5, 3, [0.0; 3]);
        assert_eq!(cover.len(), 13);
        let (mut sunk, mut stood) = (0usize, 0usize);
        for (k, (patch, n, h)) in cover.iter().take(9).enumerate() {
            let lo = h.iter().copied().fold(f32::MAX, f32::min);
            assert!(lo < -0.5, "fine patch {k}: its carpet lies under the land ({lo})");
            for j in 1..*n {
                for i in 1..*n {
                    let x = patch.min[0] + (patch.max[0] - patch.min[0]) * i as f32 / (*n - 1) as f32;
                    let z = patch.min[1] + (patch.max[1] - patch.min[1]) * j as f32 / (*n - 1) as f32;
                    let y = h[j * *n + i];
                    if l.wear(x, z) > 0.9 {
                        assert!(y < l.sward(x, z) - 0.5, "a blade on a path at {x}, {z}");
                        sunk += 1;
                    } else if l.wear(x, z) <= 0.0 && x.abs().max(z.abs()) < 11.0 {
                        assert!((y - l.sward(x, z) - 0.005).abs() < 1e-4, "a blade on the turf at {x}, {z}: {y}");
                        stood += 1;
                    }
                }
            }
        }
        assert!(sunk > 500 && stood > 50_000, "{sunk} on paths, {stood} on turf");
    }
}
