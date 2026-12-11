//! Stony soil scar (`planned:stony-scar`, the block tree's mix: worn bare
//! soil on a steep bank with broken rock in it, the rolling hills' scars): a
//! mix has no generator of its own, so it is laid as an assembly of its two
//! finished parts (docs/ASSET_STUDIO_GUIDE.md "Mixes: built as an
//! assembly"), here in the photoreal style (Cinematic Realism `WK24`,
//! Evani.commons column 147). Each part keeps its own recipe; this file says
//! only how they are laid.
//!
//! * The soil is the folded dark loam's ground recipe for a ground it covers
//!   ([`crate::linked::surface`], the link's own route, as Turf's), laid as
//!   dried mud cracked into plates (its cracks, no crumb: round 8, see
//!   `photoreal::soil_paints`), on a
//!   square block of a steep bank cut out of a hillside: its top climbs from
//!   a thin toe at the front and left to a tall shoulder at the right corner
//!   (a bank's concave foot and steeper upper slope), worn into rills that
//!   run straight down the fall line and one broad shallow channel down its
//!   middle; its four cut sides go straight down to the floor, crumbled a
//!   little, with stones set in them.
//! * The rocks are the library's medium rocks ([`crate::medium_rocks::group`],
//!   unchanged), one rock per copy, in the generator's own one-stone setting
//!   (`mix` 0), repainted a weathered grey with darker stains (round 7,
//!   `photoreal::stone_paint`), the crest's as flat slabs (round 8), the
//!   soil banked against each and its buried part not drawn, each at the
//!   link's scale range on the generator's typical size and only where the
//!   bank is no steeper than the link's slope band. They stand thickest in an
//!   outcrop at the bank's shoulder (the bedrock the scar is cut into) and
//!   thin out down the slope, each tilted part way to the bank and sunk into
//!   it, so they stick out of the soil rather than sit on it.
//! * Fragments broken off them (the same stone's paint, its tones a little
//!   apart) lie as real geometry at two sizes, a few centimetres and grit:
//!   in aprons below the rocks, along the rills' floors and thinly over the
//!   rest, each sunk part way into the soil.
//!
//! [`photoreal::lay`] is the mesh (what `commons stats` counts for
//! `mix-stony-scar` with no style named, as for every photoreal item); the
//! proc-field kit's `scar` scene draws it on the grey studio set.

use evani_procedural::Part;

pub mod gothic;

/// The mix's Evani.commons item key.
pub const KEY: &str = "mix-stony-scar";
/// Its block id in the tree (catalog/procedural/blocks.json).
pub const MIX: &str = "planned:stony-scar";
/// The base part: the ground.
pub const SOIL: &str = "material:ground.soil.loam";
/// The scattered part: the broken rock.
pub const ROCKS: &str = "rocks-medium-rocks";
/// The art style this build lays the mix in (photoreal: Cinematic Realism).
pub const PHOTOREAL: &str = evani_procedural::style::REALISM;

/// The mix's parts as laid in art style `style` (`None`: photoreal, the
/// style an item is counted in when none is named): the mesh `commons stats`
/// counts. An error names a style the build has no laying for.
pub fn parts(style: Option<&str>) -> Result<Vec<Part>, String> {
    match style {
        None => Ok(photoreal::lay(photoreal::Lay::default())),
        Some(s) if s == PHOTOREAL => Ok(photoreal::lay(photoreal::Lay::default())),
        Some(gothic::STYLE) => Ok(gothic::lay()),
        Some(s) => Err(format!("{KEY}: this build has no stony soil scar in style {s}")),
    }
}

/// The stony soil scar in the photoreal style.
pub mod photoreal {
    use evani_procedural::compose::Kind;
    use evani_procedural::geo::{self, MeshBuilder, smooth_normals};
    use evani_procedural::noise::{self, smoothstep};
    use evani_procedural::shapes as sh;
    use evani_procedural::surface::{Surface, srgb_to_linear};
    use evani_procedural::Part;
    use evani_render::mesh::Mesh;

    /// The patch's length up the bank (m, along z) by default.
    pub const SIDE: f32 = 3.0;
    /// The patch's width across the bank (m, along x) by default: the
    /// reference's block, solved from its four corners, is about two thirds
    /// as wide as it is long.
    pub const WIDTH: f32 = 1.95;
    /// The top's grid cell (m): 2 cm (round 8, for the runnels' hard edges
    /// and the ragged rim; the buried rock it no longer draws pays for it).
    pub const CELL: f32 = 0.02;
    /// The rocks' mesh density (the generator's tier density): the outcrop's
    /// and the loose rocks' (under 0.6 the generator leaves out its finest
    /// facet relief, which a rock this size in the picture doesn't show).
    pub const ROCK_DENSITY: [f32; 2] = [0.5, 0.34];
    /// The most rows down a cut side, and the height of one row (m): a tall
    /// side gets more rows, the low toe only a couple.
    pub const WALL_ROWS: usize = 18;
    pub const WALL_ROW: f32 = 0.06;
    /// The medium rocks' typical length (m): the generator's own default
    /// `size`, the length the link's scale range is a share of.
    pub const ROCK_SIZE: f32 = 0.4;
    /// The rocks' colour (the generator's `color` param, linear): with `mix`
    /// 0 every rock is its one stone, tinted from its default (0.3, 0.29,
    /// 0.27) to this weathered warm grey (about 82, 80, 75 as painted, its
    /// pale flecks about 150), the reference's lit faces about 150 to 165
    /// under the studio's key. (Round 7 repaints each rock after the
    /// generator, [`stone_paint`]; the tint stays the generator's input.)
    pub const TINT: [f32; 3] = [0.36, 0.345, 0.3];
    /// The rocks' breaks and flakes (the generator's `wear`): round 7 from 1,
    /// whose deepest break drew a stitched groove across the big rocks;
    /// round 8 0.35, its torn frilly edges gone too.
    pub const WEAR: f32 = 0.35;
    /// The bank's own noise seed.
    pub const SEED: u32 = 0x5c47_0147;

    /// How the soil and the rocks are laid.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Lay {
        /// The patch's length up the bank (m, along z).
        pub side: f32,
        /// The patch's width across it (m, along x).
        pub width: f32,
        /// How high the top stands over the floor at the toe (m): the front
        /// and left cut sides.
        pub base: f32,
        /// How much higher the bank's shoulder at the right corner stands
        /// than the toe (m).
        pub rise: f32,
        /// The share of the rise the back corner keeps (the bank leans to
        /// its right shoulder).
        pub twist: f32,
        /// How deep the rills are (m).
        pub rills: f32,
        /// How far apart the rills run (m).
        pub gap: f32,
        /// How many rocks stick out of the scar.
        pub rocks: f32,
        /// How deep the rocks are sunk: a share of each rock's height.
        pub sink: f32,
        /// How many broken fragments lie on it (1: the default count).
        pub stones: f32,
    }

    impl Default for Lay {
        fn default() -> Self {
            Self { side: SIDE, width: WIDTH, base: 0.09, rise: 0.8, twist: 0.68, rills: 0.035, gap: 0.34, rocks: 16.0, sink: 0.5, stones: 1.0 }
        }
    }

    /// The link's scale range for the rocks (`blocks.json`
    /// `needs["planned:stony-scar"]`), and the steepest slope (degrees) it
    /// lays them on.
    pub fn link() -> ([f32; 2], f32) {
        crate::blocks_table::GRAPH
            .edges(super::MIX)
            .iter()
            .find_map(|e| match &e.kind {
                Kind::Scatter(s) if e.block == super::ROCKS => Some((s.scale, s.slope[1])),
                _ => None,
            })
            .unwrap_or(([0.7, 1.4], 45.0))
    }

    /// The patch's half width (x) and half length (z), m.
    pub fn half(lay: &Lay) -> [f32; 2] {
        [lay.width.max(0.5) * 0.5, lay.side.max(0.5) * 0.5]
    }

    /// The bank's plan coordinates: `u` from the front edge (0, z = +side/2)
    /// to the back (1), `v` from the left edge (0, x = -width/2) to the right
    /// (1).
    fn uv(x: f32, z: f32, lay: &Lay) -> (f32, f32) {
        let [hx, hz] = half(lay);
        (((hz - z) / (2.0 * hz)).clamp(0.0, 1.0), ((x + hx) / (2.0 * hx)).clamp(0.0, 1.0))
    }

    /// The bank's form before wear: a concave foot, a steeper upper slope,
    /// leaning to its right shoulder.
    fn bank(u: f32, v: f32, lay: &Lay) -> f32 {
        let p = u * (0.6 + 0.4 * u);
        let w = lay.twist + (1.0 - lay.twist) * v.powf(1.15);
        lay.base + lay.rise * p * w
    }

    /// The fall line (plan x, z: straight down the bank at its middle) and
    /// the direction across it.
    pub fn fall(lay: &Lay) -> ([f32; 2], [f32; 2]) {
        let e = 0.05;
        let f = |x: f32, z: f32| {
            let (u, v) = uv(x, z, lay);
            bank(u, v, lay)
        };
        let gx = (f(e, 0.0) - f(-e, 0.0)) / (2.0 * e);
        let gz = (f(0.0, e) - f(0.0, -e)) / (2.0 * e);
        let l = (gx * gx + gz * gz).sqrt().max(1e-6);
        let down = [-gx / l, -gz / l];
        (down, [down[1], -down[0]])
    }

    /// Where the broad worn channel runs (across the fall line, m from the
    /// middle) and how wide it is (m).
    const CHANNEL: [f32; 2] = [-0.25, 0.42];

    /// The broad worn channel's share at plan point (x, z) (1 in its middle).
    fn channel(x: f32, z: f32, lay: &Lay) -> f32 {
        let (_, across) = fall(lay);
        let (wx, wz) = noise::warp(x, z, evani_procedural::seed::shifted(SEED) ^ 0x31, 0.6, 0.22);
        let t = wx * across[0] + wz * across[1] - CHANNEL[0];
        (-(t / CHANNEL[1]).powi(2)).exp()
    }

    /// The rills at plan point (x, z): a channel's share (1 on its floor)
    /// and the ridges' share between them.
    fn rill(x: f32, z: f32, lay: &Lay) -> (f32, f32) {
        let (down, across) = fall(lay);
        let (wx, wz) = noise::warp(x, z, evani_procedural::seed::shifted(SEED) ^ 0x41, 1.1, 0.12);
        let t = wx * across[0] + wz * across[1];
        let s = wx * down[0] + wz * down[1];
        let fr = 1.0 / lay.gap.max(0.05);
        // Long along the fall line, narrow across it.
        let r = noise::fbm(t * fr, s * fr * 0.16, evani_procedural::seed::shifted(SEED) ^ 0x42, 3, 2.0, 0.5);
        let fine = noise::fbm(t * fr * 2.6 + 3.7, s * fr * 0.5, evani_procedural::seed::shifted(SEED) ^ 0x43, 2, 2.0, 0.5);
        // Round 8 (review: "soft dune-like ripples"): hard-edged runnels, a
        // flat floor between steep walls, the lesser ones shallower.
        let ch = (1.0 - smoothstep(0.035, 0.055, r.abs())).max(0.55 * (1.0 - smoothstep(0.022, 0.038, fine.abs())));
        (ch, smoothstep(0.12, 0.45, r.abs()))
    }

    /// The soil's top at plan point (x, z) (m over the floor).
    pub fn top(x: f32, z: f32, lay: &Lay) -> f32 {
        let (u, v) = uv(x, z, lay);
        let mut y = bank(u, v, lay);
        // Low slumps and lumps over the bank, fading out at the toe so the
        // front and left cut sides stay low.
        let toe = smoothstep(0.0, 0.25, u) * smoothstep(0.0, 0.2, v.max(u));
        y += 0.06 * noise::fbm(x * 0.7 + 1.3, z * 0.7 - 0.7, evani_procedural::seed::shifted(SEED), 3, 2.0, 0.5) * toe;
        y += 0.018 * noise::fbm(x * 3.1 - 0.4, z * 3.1 + 2.2, evani_procedural::seed::shifted(SEED) ^ 0x13, 2, 2.0, 0.5) * toe;
        // The broad worn channel down the middle, deepest mid-slope.
        y -= 0.05 * channel(x, z, lay) * smoothstep(0.05, 0.4, u) * (1.0 - smoothstep(0.75, 1.0, u));
        // The rills: cut where the bank is steep, faint on the foot, fading
        // out at the cut edges (so the edge's line stays a broken soil edge,
        // never a row of teeth).
        let [hx, hz] = half(lay);
        let edge = smoothstep(0.0, 0.14, hx - x.abs()) * smoothstep(0.0, 0.14, hz - z.abs());
        let steep = smoothstep(0.05, 0.6, u * (0.4 + 0.6 * v)) * edge;
        let (ch, ridge) = rill(x, z, lay);
        y += lay.rills * steep * (0.05 * ridge - ch);
        // Crumbs and clods of a few centimetres.
        y += 0.007 * noise::fbm(x * 9.0 + 0.3, z * 9.0 - 4.1, evani_procedural::seed::shifted(SEED) ^ 7, 2, 2.0, 0.5);
        // Round 8 (review: "a ruled smooth crest and side"): within 8 cm of
        // a cut edge the soil breaks away in lumps of a few centimetres.
        let rim = 1.0 - smoothstep(0.0, 0.08, (hx - x.abs()).min(hz - z.abs()));
        y += rim * 0.02 * noise::fbm(x * 22.0 + 4.1, z * 22.0 - 2.7, evani_procedural::seed::shifted(SEED) ^ 0x17, 2, 2.0, 0.5);
        y.max(0.02)
    }

    /// The soil's normal at plan point (x, z).
    pub fn normal(x: f32, z: f32, lay: &Lay) -> [f32; 3] {
        let e = 0.03;
        let gx = (top(x + e, z, lay) - top(x - e, z, lay)) / (2.0 * e);
        let gz = (top(x, z + e, lay) - top(x, z - e, lay)) / (2.0 * e);
        geo::normalize([-gx, 1.0, -gz])
    }

    /// One rock laid: its plan centre (m), length (m), heading (radians) and
    /// the generator's seed.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Rock {
        pub at: [f32; 2],
        pub len: f32,
        pub yaw: f32,
        pub seed: u32,
        /// Whether it is one of the shoulder's outcrop.
        pub crag: bool,
        /// Whether it is one of the crest's slabs (laid flatter and proud).
        pub slab: bool,
    }

    /// Where the outcrop stands (plan x, z as shares of the half width and
    /// half length: the bank's shoulder, short of the right corner) and how
    /// far round it the rocks gather (m).
    const CRAG: [f32; 3] = [0.45, -0.72, 0.6];

    /// How thickly rocks stand at plan point (x, z) (0..about 1.6).
    fn crowd(x: f32, z: f32, lay: &Lay) -> f32 {
        let [hx, hz] = half(lay);
        let (u, v) = uv(x, z, lay);
        let d2 = ((x - CRAG[0] * hx).powi(2) + (z - CRAG[1] * hz).powi(2)) / CRAG[2].powi(2);
        let crag = (-d2).exp();
        let upper = smoothstep(0.45, 0.85, u) * (0.4 + 0.6 * v);
        let patchy = 0.5 + 0.5 * noise::fbm(x * 0.9 - 2.1, z * 0.9 + 0.4, evani_procedural::seed::shifted(SEED) ^ 0x51, 2, 2.0, 0.5);
        let foot = smoothstep(0.05, 0.3, u);
        // Round 7 (review: "carry the crest outcrop on down the right side
        // as a broken band"): a band of rock along the right shoulder from
        // the crest down to mid-slope, the open slope thinner.
        let band = smoothstep(0.72, 0.92, v) * smoothstep(0.3, 0.65, u);
        (0.15 + 0.9 * crag + 0.35 * upper + 0.9 * band) * patchy * foot * (1.0 - 0.75 * channel(x, z, lay))
    }

    /// The rocks the bank holds: dart throws weighted by [`crowd`], each at
    /// the link's scale range (larger in the outcrop) and never where the
    /// bank is steeper than the link's slope band, apart from one another.
    pub fn rocks(lay: &Lay) -> Vec<Rock> {
        let ([lo, hi], max_slope) = link();
        let want = lay.rocks.round().clamp(0.0, 40.0) as usize;
        let [hx, hz] = half(lay);
        let inset = 0.16;
        let mut out: Vec<Rock> = Vec::new();
        let cos_max = max_slope.to_radians().cos();
        // Round 8 (review: "stacked angular slabs that break the skyline at
        // the top right ... stepped rock blocks down the right side"): the
        // crest's slabs at set places (plan x, z as shares of the half width
        // and length, their length, heading), the last two stepping down
        // the right shoulder over the right cut side.
        const SLABS: [[f32; 4]; 5] = [[0.5, -0.86, 0.56, 0.3], [0.8, -0.74, 0.5, 1.4], [0.22, -0.9, 0.46, 2.2], [0.86, -0.42, 0.5, 0.9], [0.88, -0.08, 0.42, 2.8]];
        for (i, q) in SLABS.iter().enumerate() {
            let (x, z) = (q[0] * hx, q[1] * hz);
            if out.len() >= want || normal(x, z, lay)[1] < cos_max {
                continue;
            }
            let len = q[2].clamp(ROCK_SIZE * lo, ROCK_SIZE * hi);
            out.push(Rock { at: [x, z], len, yaw: q[3], seed: 0x0147_5000 ^ (i as u32).wrapping_mul(0x9e37_79b9), crag: true, slab: true });
        }
        for i in 0..2000u32 {
            if out.len() >= want {
                break;
            }
            let x = sh::range(evani_procedural::seed::shifted(SEED), i, 1, -hx + inset, hx - inset);
            let z = sh::range(evani_procedural::seed::shifted(SEED), i, 2, -hz + inset, hz - inset);
            let c = crowd(x, z, lay);
            if sh::rnd(evani_procedural::seed::shifted(SEED), i, 3) * 1.6 > c {
                continue;
            }
            if normal(x, z, lay)[1] < cos_max {
                continue;
            }
            let d2 = ((x - CRAG[0] * hx).powi(2) + (z - CRAG[1] * hz).powi(2)) / CRAG[2].powi(2);
            let crag = d2 < 1.0;
            // Larger in the outcrop, the full range elsewhere, small ones
            // commoner.
            let t = sh::rnd(evani_procedural::seed::shifted(SEED), i, 4);
            let k = if crag { 0.55 + 0.45 * t } else { t * t };
            let len = ROCK_SIZE * (lo + (hi - lo) * k);
            let clear = out.iter().all(|r| {
                let d = ((r.at[0] - x).powi(2) + (r.at[1] - z).powi(2)).sqrt();
                d > (r.len + len) * 0.5 * 0.82
            });
            if !clear {
                continue;
            }
            out.push(Rock { at: [x, z], len, yaw: sh::rnd(evani_procedural::seed::shifted(SEED), i, 5) * sh::TAU, seed: 0x0147_0000 ^ i.wrapping_mul(0x9e37_79b9), crag, slab: false });
        }
        out
    }

    /// Turn a mesh about the unit axis `k` by `angle` (radians), positions
    /// and normals.
    fn turn(m: &mut Mesh, k: [f32; 3], angle: f32) {
        if angle.abs() < 1e-5 {
            return;
        }
        sh::rotate(m, k, angle);
    }

    fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }

    /// Stand mesh `m` (its foot at y = 0 round the origin) on the bank at
    /// plan point `at`: turned by `yaw`, tilted `lean` of the way from upright
    /// to the bank's normal, then let down until the bed's highest point (its
    /// vertices under `bed` m in its own frame) lies `depth` m under the soil.
    #[allow(clippy::too_many_arguments)]
    fn set_in(mut m: Mesh, at: [f32; 2], yaw: f32, lean: f32, bed: f32, depth: f32, lay: &Lay, soil: &dyn Fn(f32, f32) -> f32) -> Mesh {
        let low: Vec<bool> = m.vertices.iter().map(|v| v[1] < bed).collect();
        turn(&mut m, [0.0, 1.0, 0.0], yaw);
        let n = normal(at[0], at[1], lay);
        let up = geo::normalize([n[0] * lean, 1.0 - lean + n[1] * lean, n[2] * lean]);
        let axis = cross([0.0, 1.0, 0.0], up);
        let s = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        if s > 1e-5 {
            turn(&mut m, [axis[0] / s, axis[1] / s, axis[2] / s], s.min(1.0).asin());
        }
        let ground = soil(at[0], at[1]);
        let high = m
            .vertices
            .iter()
            .zip(&low)
            .filter(|(_, l)| **l)
            .map(|(v, _)| v[1] + ground - soil(v[0] + at[0], v[2] + at[1]))
            .reduce(f32::max)
            .unwrap_or(0.0);
        geo::transform(&mut m, [1.0; 3], [at[0], ground - high - depth, at[1]]);
        m
    }

    /// The soil banked against the rocks at plan point (x, z) (m over the
    /// bank's own top). Round 8 (review: "bank soil and rubble against
    /// their uphill and side faces, so they read as bedrock coming out of
    /// the bank"): round each rock the ground rises by a sixth of its
    /// length, most on its uphill side, falling away within its length.
    pub fn banked(x: f32, z: f32, rocks: &[Rock], lay: &Lay) -> f32 {
        let (down, _) = fall(lay);
        rocks
            .iter()
            .map(|r| {
                let d = [x - r.at[0], z - r.at[1]];
                let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
                let up = -(d[0] * down[0] + d[1] * down[1]) / l.max(1e-4);
                let rad = r.len * 0.5;
                r.len * 0.16 * (0.55 + 0.45 * up) * (1.0 - smoothstep(rad * 0.7, rad * 1.7, l))
            })
            .fold(0.0, f32::max)
    }

    /// `m` without the triangles wholly under the soil (`soil`, a few
    /// millimetres down): a sunk rock's buried part never shows, and its
    /// triangles go to the cobbles and clods instead.
    fn cull_under(m: Mesh, soil: &dyn Fn(f32, f32) -> f32) -> Mesh {
        let under: Vec<bool> = m.vertices.iter().map(|v| v[1] < soil(v[0], v[2]) - 0.004).collect();
        let mut b = MeshBuilder::new();
        let mut map = vec![u32::MAX; m.vertices.len()];
        for t in m.indices.as_chunks::<3>().0 {
            if t.iter().all(|&i| under.get(i as usize).copied().unwrap_or(true)) {
                continue;
            }
            let mut ids = [0u32; 3];
            for (k, &i) in t.iter().enumerate() {
                let (Some(slot), Some(v)) = (map.get_mut(i as usize), m.vertices.get(i as usize)) else { continue };
                if *slot == u32::MAX {
                    *slot = b.vertex([v[0], v[1], v[2]], [v[3], v[4], v[5]]);
                }
                if let Some(id) = ids.get_mut(k) {
                    *id = *slot;
                }
            }
            b.tri(ids[0], ids[1], ids[2]);
        }
        b.finish()
    }

    /// One rock of the medium rocks, as the generator makes it (one copy, its
    /// one-stone setting at [`TINT`]), its foot centred on the origin.
    fn rock_part(r: &Rock, density: f32) -> Option<(Mesh, Surface)> {
        let p = crate::medium_rocks::group(1, r.len * 0.5, TINT, 0.6, 0.0, WEAR, r.seed, density).into_iter().next()?;
        let s = p.surface?;
        let mut m = p.mesh;
        let (lo, hi) = geo::bounds(&m);
        geo::transform(&mut m, [1.0; 3], [-(lo[0] + hi[0]) * 0.5, -lo[1], -(lo[2] + hi[2]) * 0.5]);
        Some((m, s))
    }

    /// A broken fragment: an irregular chip of `n`-sided form (8 an
    /// octahedron's faces for grit, 20 an icosahedron's for a stone), `size`
    /// across, flatter than wide, each face its own flat facet; its foot at
    /// y = 0 round the origin.
    fn chip(seed: u32, i: u32, size: f32, stone: bool) -> Mesh {
        let src = if stone { sh::icosphere(0) } else { octahedron() };
        let flat = sh::range(seed, i, 21, 0.45, 0.8);
        let wide = sh::range(seed, i, 22, 0.7, 1.0);
        // Each corner pushed in or out on its own, so no two chips match.
        let pos: Vec<[f32; 3]> = src
            .vertices
            .iter()
            .enumerate()
            .map(|(k, v)| {
                let j = sh::range(seed, i * 64 + k as u32, 23, 0.72, 1.18);
                [v[0] * size * 0.5 * j, v[1] * size * 0.5 * flat * j, v[2] * size * 0.5 * wide * j]
            })
            .collect();
        let mut b = MeshBuilder::new();
        for t in src.indices.as_chunks::<3>().0 {
            let p = t.map(|k| pos.get(k as usize).copied().unwrap_or([0.0; 3]));
            let e1 = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
            let e2 = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
            let n = geo::normalize(cross(e1, e2));
            let a = b.vertex(p[0], n);
            let c = b.vertex(p[1], n);
            let d = b.vertex(p[2], n);
            b.tri(a, c, d);
        }
        let mut m = b.finish();
        sh::to_ground(&mut m);
        m
    }

    /// A unit octahedron (counter-clockwise from outside).
    fn octahedron() -> Mesh {
        let mut b = MeshBuilder::new();
        let p = [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]];
        for q in p {
            b.vertex(q, q);
        }
        for [a, c, d] in [[0, 2, 4], [4, 2, 1], [1, 2, 5], [5, 2, 0], [0, 4, 3], [4, 1, 3], [1, 5, 3], [5, 0, 3]] {
            b.tri(a, c, d);
        }
        b.finish()
    }

    /// The fragments' paints: the rocks' stone a step darker, as it is and
    /// a step paler.
    fn chip_paints(stone: &Surface) -> [Surface; 3] {
        let a = stone.colour(0);
        let k = |f: f32, s: u32| stone.seed(s).tint([a[0] * f, a[1] * f, a[2] * f]);
        [k(0.62, 11), k(0.8, 12), k(0.98, 13)]
    }

    /// The soil's top and its four cut sides, apart (each its own paint).
    fn soil(lay: &Lay, rocks: &[Rock]) -> (Mesh, Mesh, Mesh) {
        let [hx, hz] = half(lay);
        let nx = ((2.0 * hx / CELL).round() as usize).clamp(8, 400);
        let nz = ((2.0 * hz / CELL).round() as usize).clamp(8, 400);
        let px = |k: usize| -hx + 2.0 * hx * k as f32 / nx as f32;
        let pz = |k: usize| -hz + 2.0 * hz * k as f32 / nz as f32;
        let row = nx + 1;
        let mut b = MeshBuilder::new();
        for j in 0..=nz {
            for i in 0..=nx {
                let (x, z) = (px(i), pz(j));
                b.vertex([x, top(x, z, lay) + banked(x, z, rocks, lay), z], [0.0, 1.0, 0.0]);
            }
        }
        for j in 0..nz {
            for i in 0..nx {
                let a = (j * row + i) as u32;
                let r = row as u32;
                b.quad(a, a + r, a + r + 1, a + 1);
            }
        }
        let mut skin = b.finish();
        smooth_normals(&mut skin);
        // The cut sides: from the top's edge down to the floor, each row
        // pushed in or out a little (crumbs and stones in the cut), more on
        // the tall sides.
        let mut sides = Mesh::default();
        let mut front = Mesh::default();
        let outs: [[f32; 3]; 4] = [[0.0, 0.0, -1.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
        for (k, out) in outs.iter().enumerate() {
            let mut s = MeshBuilder::new();
            // The side's top edge on the top's own edge points (no slit
            // between them), its rows as many as its height needs.
            let n = if k < 2 { nx } else { nz };
            let edge: Vec<(f32, f32)> = (0..=n)
                .map(|c| match k {
                    0 => (px(c), -hz),
                    1 => (px(c), hz),
                    2 => (-hx, pz(c)),
                    _ => (hx, pz(c)),
                })
                .collect();
            let tall = edge.iter().map(|(x, z)| top(*x, *z, lay) + banked(*x, *z, rocks, lay)).fold(0.0_f32, f32::max);
            // The back and left sides face away from the studio's view: two
            // rows each (round 8).
            let rows = if k == 0 || k == 2 { 2 } else { ((tall / WALL_ROW).ceil() as usize).clamp(3, WALL_ROWS) };
            let first = s.mesh.vertices.len() as u32;
            for (x, z) in &edge {
                let a = if k < 2 { *x } else { *z };
                let y0 = top(*x, *z, lay) + banked(*x, *z, rocks, lay);
                for r in 0..=rows {
                    let t = r as f32 / rows as f32;
                    let y = y0 * (1.0 - t);
                    let push = if r == 0 || r == rows {
                        0.0
                    } else {
                        // Round 7: a finer crumble over the broad one (rows of 6 cm).
                        0.012 * noise::fbm(a * 9.0 + k as f32 * 7.1, y * 11.0, evani_procedural::seed::shifted(SEED) ^ 6, 3, 2.0, 0.5) + 0.008 * noise::fbm(a * 31.0 - k as f32 * 3.3, y * 34.0, evani_procedural::seed::shifted(SEED) ^ 0x16, 2, 2.0, 0.5)
                    };
                    s.vertex([x + out[0] * push, y, z + out[2] * push], *out);
                }
            }
            let col = (rows + 1) as u32;
            for c in 0..n as u32 {
                for r in 0..rows as u32 {
                    let a = first + c * col + r;
                    let d = first + (c + 1) * col + r;
                    let v = |i: u32| s.mesh.vertices.get(i as usize).map_or([0.0; 3], |p| [p[0], p[1], p[2]]);
                    let (pa, pb, pc) = (v(a), v(a + 1), v(d + 1));
                    let e1 = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
                    let e2 = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
                    let f = cross(e1, e2);
                    if f[0] * out[0] + f[2] * out[2] >= 0.0 {
                        s.quad(a, a + 1, d + 1, d);
                    } else {
                        s.quad(a, d, d + 1, a + 1);
                    }
                }
            }
            let mut m = s.finish();
            smooth_normals(&mut m);
            geo::merge(if k == 1 { &mut front } else { &mut sides }, &m);
        }
        (skin, sides, front)
    }

    /// The bank's dry earth (sRGB): the reference's bare soil (about 118,
    /// 101, 85 as drawn, red over blue near 34), a greyer, darker brown
    /// than round 7's tan.
    const EARTH: [u8; 3] = [70, 59, 50];
    /// The right cut side's earth (sRGB; it stands wholly in shade).
    const CUT: [u8; 3] = [100, 88, 76];
    /// The front cut side's earth (sRGB; lit at a grazing angle by the key,
    /// so darker to draw near the reference's 80).
    const FACE: [u8; 3] = [68, 59, 51];
    /// The mud plates' clump (the ground recipe's: under 0.8 its cracks
    /// stay plates; it lifts each plate's clods and mottles its tone).
    const CLUMP: f32 = 0.7;
    /// The cracks' scale (the recipe's number 7, 1 to 50 per metre): about
    /// 18 per metre, plates of 4 to 8 cm (25 per metre drew a tight
    /// mosaic of tiles).
    const CRACK: f32 = 0.36;
    /// The cut sides' mottle (plain soil).
    const CUT_MOTTLE: f32 = 0.6;

    /// The soil's paints. Round 8 (the owner on round 5: "still looks more
    /// like sand than dry mud"; review of round 7, 42.5: "a smooth, even tan
    /// sheet"): dried mud splits into a network of polygonal plates with
    /// V-shaped dark cracks between them, their edges curling up (mudcrack
    /// field guides), and that network, not a fine grain, is what reads as
    /// mud. So the top takes the loam's ground recipe with its cracks
    /// (F2 - F1 lines of a cellular noise: dark sunken gaps, each plate a
    /// tone of its own, clods lifted on it) at plates of 3 to 6 cm, no
    /// crumb (the grain that read as sand in rounds 1 to 6) and no painted
    /// stones; clods, cobbles and grit lie on it as geometry. The cut sides
    /// take the plain soil with a mottle, the front a darker earth.
    fn soil_paints(paint: &Surface) -> (Surface, Surface, Surface) {
        let lin = |c: [u8; 3]| c.map(srgb_to_linear);
        let a = lin(EARTH);
        let earth = paint.extras(0x04).number(1, 0.0).number(2, 0.0).number(5, 0.0).number(6, CLUMP).number(7, CRACK).set_colour(0, a).set_colour(1, a).set_colour(2, a);
        let plain = paint.extras(0).number(1, 0.0).number(2, 0.0).number(6, CUT_MOTTLE);
        let side = |c: [u8; 3]| plain.set_colour(0, lin(c)).set_colour(1, lin(c)).set_colour(2, lin(c));
        (earth, side(CUT), side(FACE))
    }

    /// The rocks' weathered stone (sRGB): a warm grey-brown (red over blue
    /// about 25, as the reference's), its dark grains a deeper grey-brown
    /// close to it, its stains and lichen crusts a pale tan.
    const STONE: [u8; 3] = [86, 83, 77];
    const STONE_DARK: [u8; 3] = [50, 47, 42];
    const STONE_STAIN: [u8; 3] = [108, 100, 86];

    /// Rock `r`'s paint: the medium rocks' broken stone (its own recipe and
    /// relief) repainted for weathered stone out of a bank. Round 1's pale
    /// grey with many dark grains read as salt-and-pepper granite; here the
    /// warm grey-brown, few dark grains and no pale ones (the specks), its
    /// broad cloud turned to tan stains (colour C), a tone variation across
    /// the face, fully matte; each rock a little lighter or darker.
    fn stone_paint(s: Surface, r: &Rock) -> Surface {
        let lum = 0.82 + 0.36 * sh::rnd(r.seed, 1, 61);
        let lin = |c: [u8; 3], f: f32| c.map(|v| srgb_to_linear(v) * f);
        s.set_colour(0, lin(STONE, lum))
            .set_colour(1, lin(STONE_DARK, lum))
            .set_colour(2, lin(STONE_STAIN, lum.sqrt()))
            .number(0, 0.95)
            // Round 8 (review: "speckled concrete ... salt-and-pepper
            // dots"): finer grains (about 2 mm, 460 per metre), near a
            // pixel in the studio's view, so they read as a faint texture.
            // (At 1 mm the faces drew as smooth plaster.)
            .number(3, 0.4)
            .number(4, 0.04)
            .number(5, 0.0)
            .number(6, 0.4)
            .number(8, 0.0)
    }

    /// The stony soil scar laid: the soil (its top and cut sides), each rock
    /// its own part, the fragments in three tones. Standing on the floor
    /// (y = 0), its centre over the origin.
    pub fn lay(lay: Lay) -> Vec<Part> {
        let paint = crate::linked::surface(super::SOIL, super::PHOTOREAL).unwrap_or_else(crate::soil::ground);
        let (earth, cut, face) = soil_paints(&paint);
        let rocks = rocks(&lay);
        let ground = |x: f32, z: f32| top(x, z, &lay) + banked(x, z, &rocks, &lay);
        let (skin, sides, front) = soil(&lay, &rocks);
        let mut parts = vec![Part::surfaced(skin, earth), Part::surfaced(sides, cut), Part::surfaced(front, face)];
        let (down, across) = fall(&lay);
        let mut stone: Option<Surface> = None;
        for r in &rocks {
            // The outcrop's rocks a little finer than the small ones lower
            // down (they fill more of the picture).
            let density = if r.crag { ROCK_DENSITY[0] } else { ROCK_DENSITY[1] };
            let Some((mut m, s)) = rock_part(r, density) else { continue };
            let s = stone_paint(s, r);
            if r.slab {
                // A slab: flatter and a little longer.
                geo::transform(&mut m, [1.15, 0.5, 0.95], [0.0; 3]);
            }
            let (_, hi) = geo::bounds(&m);
            let height = hi[1].max(0.01);
            // The outcrop stands proud and leans less; the loose rocks lie
            // with the bank and sit deeper.
            let (lean, depth) = if r.slab {
                (0.7, height * 0.22)
            } else if r.crag {
                (0.4, height * lay.sink * 0.6)
            } else {
                (0.75, height * lay.sink)
            };
            let placed = set_in(m, r.at, r.yaw, lean, height * 0.1, depth, &lay, &ground);
            parts.push(Part::surfaced(cull_under(placed, &ground), s));
            if stone.is_none() {
                stone = Some(s);
            }
        }
        let Some(stone) = stone else { return parts };
        let paints = chip_paints(&stone);
        let mut bins: [Mesh; 3] = Default::default();
        let [hx, hz] = half(&lay);
        let (ix, iz) = (hx - 0.03, hz - 0.03);
        let inside = |x: f32, z: f32| x.abs() < ix && z.abs() < iz;
        let amount = lay.stones.max(0.0);
        // Stones of a few centimetres: half in aprons under the rocks, the
        // rest thinly over the bank, thicker in the rills and up the slope.
        let n_stones = (380.0 * amount) as u32;
        let mut laid = 0u32;
        for i in 0..n_stones * 6 {
            if laid >= n_stones {
                break;
            }
            let (x, z) = if i % 2 == 0 && !rocks.is_empty() {
                let r = &rocks[(sh::rnd(evani_procedural::seed::shifted(SEED), i, 30) * rocks.len() as f32) as usize % rocks.len()];
                let along = r.len * (0.35 + 1.4 * sh::rnd(evani_procedural::seed::shifted(SEED), i, 31).powf(1.5));
                let off = (sh::rnd(evani_procedural::seed::shifted(SEED), i, 32) - 0.5) * r.len * (0.8 + along / r.len);
                (r.at[0] + down[0] * along + across[0] * off, r.at[1] + down[1] * along + across[1] * off)
            } else {
                let x = sh::range(evani_procedural::seed::shifted(SEED), i, 33, -ix, ix);
                let z = sh::range(evani_procedural::seed::shifted(SEED), i, 34, -iz, iz);
                let (u, _) = uv(x, z, &lay);
                let keep = 0.12 + 0.8 * rill(x, z, &lay).0 + 0.3 * u - 0.3 * channel(x, z, &lay);
                if sh::rnd(evani_procedural::seed::shifted(SEED), i, 35) > keep {
                    continue;
                }
                (x, z)
            };
            if !inside(x, z) || rocks.iter().any(|r| (r.at[0] - x).powi(2) + (r.at[1] - z).powi(2) < (r.len * 0.42).powi(2)) {
                continue;
            }
            let size = 0.03 + 0.09 * sh::rnd(evani_procedural::seed::shifted(SEED), i, 36).powf(1.6);
            let m = chip(evani_procedural::seed::shifted(SEED), i, size, true);
            let height = geo::bounds(&m).1[1];
            let placed = set_in(m, [x, z], sh::rnd(evani_procedural::seed::shifted(SEED), i, 37) * sh::TAU, 0.8, height * 0.3, height * 0.25, &lay, &ground);
            geo::merge(&mut bins[(sh::rnd(evani_procedural::seed::shifted(SEED), i, 38) * 3.0) as usize % 3], &placed);
            laid += 1;
        }
        // Grit and fine gravel: thick in the rills' floors, below the rocks
        // and (round 7: settling into the low ground as a height blend lets
        // a loose layer fill the gaps) in every hollow a few centimetres
        // deep; thin on the worn channel. More of it and smaller than round
        // 1's, so the open earth carries fine gravel pressed into it.
        let n_grit = (700.0 * amount) as u32;
        laid = 0;
        for i in 0..n_grit * 5 {
            if laid >= n_grit {
                break;
            }
            let x = sh::range(evani_procedural::seed::shifted(SEED) ^ 0x77, i, 40, -ix, ix);
            let z = sh::range(evani_procedural::seed::shifted(SEED) ^ 0x77, i, 41, -iz, iz);
            let (u, _) = uv(x, z, &lay);
            let near = rocks.iter().any(|r| {
                let d = [x - r.at[0], z - r.at[1]];
                let along = d[0] * down[0] + d[1] * down[1];
                let off = (d[0] * across[0] + d[1] * across[1]).abs();
                along > 0.0 && along < r.len * 1.6 && off < r.len * 0.7
            });
            let e = 0.06;
            let around = (top(x + e, z, &lay) + top(x - e, z, &lay) + top(x, z + e, &lay) + top(x, z - e, &lay)) * 0.25;
            let hollow = smoothstep(0.0, 0.008, around - top(x, z, &lay));
            let keep = 0.2 + 0.5 * rill(x, z, &lay).0 + if near { 0.6 } else { 0.0 } + 0.15 * u - 0.2 * channel(x, z, &lay) + 0.5 * hollow;
            if sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0x77, i, 42) > keep {
                continue;
            }
            if rocks.iter().any(|r| (r.at[0] - x).powi(2) + (r.at[1] - z).powi(2) < (r.len * 0.4).powi(2)) {
                continue;
            }
            let size = 0.008 + 0.02 * sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0x77, i, 43).powi(2);
            let m = chip(evani_procedural::seed::shifted(SEED) ^ 0x77, i, size, false);
            let height = geo::bounds(&m).1[1];
            let placed = set_in(m, [x, z], sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0x77, i, 44) * sh::TAU, 0.9, height * 0.4, height * 0.3, &lay, &ground);
            geo::merge(&mut bins[(sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0x77, i, 45) * 3.0) as usize % 3], &placed);
            laid += 1;
        }
        // Stones set in the cut sides, half out of the soil.
        let n_wall = (70.0 * amount) as u32;
        for i in 0..n_wall {
            let k = if sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0x99, i, 50) < 0.4 { 1 } else { 3 };
            let a = sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0x99, i, 51) * 2.0 - 1.0;
            let (x, z, out) = match k {
                0 => (a * ix, -hz, [0.0, 0.0, -1.0]),
                1 => (a * ix, hz, [0.0, 0.0, 1.0]),
                2 => (-hx, a * iz, [-1.0, 0.0, 0.0]),
                _ => (hx, a * iz, [1.0, 0.0, 0.0]),
            };
            let wall = top(x, z, &lay);
            let size = 0.03 + 0.07 * sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0x99, i, 52).powi(2);
            if wall < size * 1.6 {
                continue;
            }
            let y = sh::range(evani_procedural::seed::shifted(SEED) ^ 0x99, i, 53, size * 0.3, wall - size * 0.8);
            let mut m = chip(evani_procedural::seed::shifted(SEED) ^ 0x99, i, size, true);
            turn(&mut m, [0.0, 1.0, 0.0], sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0x99, i, 54) * sh::TAU);
            let lift = size * 0.25;
            geo::transform(&mut m, [1.0; 3], [x - out[0] * lift, y, z - out[2] * lift]);
            geo::merge(&mut bins[(sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0x99, i, 55) * 3.0) as usize % 3], &m);
        }
        // Round 7 (review: the cut faces "smooth and blurred between their
        // stones"): crumbs and grit of one to three centimetres set in the
        // cut sides between the stones, a third proud of the face, as many
        // to a square metre on every side (a point down a side is kept as
        // often as the side is tall there).
        let n_crumb = (450.0 * amount) as u32;
        let mut laid = 0u32;
        for i in 0..n_crumb * 4 {
            if laid >= n_crumb {
                break;
            }
            let k = if sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0xa9, i, 50) < 0.35 { 1 } else { 3 };
            let a = sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0xa9, i, 51) * 2.0 - 1.0;
            let (x, z, out) = match k {
                0 => (a * ix, -hz, [0.0, 0.0, -1.0]),
                1 => (a * ix, hz, [0.0, 0.0, 1.0]),
                2 => (-hx, a * iz, [-1.0, 0.0, 0.0]),
                _ => (hx, a * iz, [1.0, 0.0, 0.0]),
            };
            let wall = top(x, z, &lay);
            let size = 0.01 + 0.02 * sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0xa9, i, 52).powi(2);
            if wall < size * 2.0 || sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0xa9, i, 56) * 0.9 > wall {
                continue;
            }
            laid += 1;
            let y = sh::range(evani_procedural::seed::shifted(SEED) ^ 0xa9, i, 53, size * 0.3, wall - size);
            let mut m = chip(evani_procedural::seed::shifted(SEED) ^ 0xa9, i, size, false);
            turn(&mut m, [0.0, 1.0, 0.0], sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0xa9, i, 54) * sh::TAU);
            let lift = size * 0.3;
            geo::transform(&mut m, [1.0; 3], [x - out[0] * lift, y, z - out[2] * lift]);
            geo::merge(&mut bins[(sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0xa9, i, 55) * 3.0) as usize % 3], &m);
        }
        // Round 8 (review: "hard clods of 2-6 cm ... in mixed sizes"): clods
        // of the bank's own earth on it, half sunk, thick in patches on the
        // open ground, none in the runnels' floors; a darker and a paler
        // tone (damp and dusty).
        let mut clods: [Mesh; 2] = Default::default();
        let n_clod = (650.0 * amount) as u32;
        let mut laid = 0u32;
        for i in 0..n_clod * 5 {
            if laid >= n_clod {
                break;
            }
            let x = sh::range(evani_procedural::seed::shifted(SEED) ^ 0xc1, i, 60, -ix, ix);
            let z = sh::range(evani_procedural::seed::shifted(SEED) ^ 0xc1, i, 61, -iz, iz);
            let patch = 0.5 + 0.5 * noise::fbm(x * 2.3 - 1.1, z * 2.3 + 0.6, evani_procedural::seed::shifted(SEED) ^ 0xc2, 2, 2.0, 0.5);
            let keep = (0.25 + 0.75 * patch) * (1.0 - rill(x, z, &lay).0) * (1.0 - 0.5 * channel(x, z, &lay));
            if sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0xc1, i, 62) > keep || rocks.iter().any(|r| (r.at[0] - x).powi(2) + (r.at[1] - z).powi(2) < (r.len * 0.45).powi(2)) {
                continue;
            }
            let size = 0.02 + 0.04 * sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0xc1, i, 63).powi(2);
            let m = chip(evani_procedural::seed::shifted(SEED) ^ 0xc1, i, size, false);
            let height = geo::bounds(&m).1[1];
            let placed = set_in(m, [x, z], sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0xc1, i, 64) * sh::TAU, 0.9, height * 0.4, height * 0.45, &lay, &ground);
            geo::merge(&mut clods[(sh::rnd(evani_procedural::seed::shifted(SEED) ^ 0xc1, i, 65) * 2.0) as usize % 2], &placed);
            laid += 1;
        }
        let ea = earth.colour(0);
        for (m, f) in clods.into_iter().zip([0.8f32, 1.14]) {
            if !m.indices.is_empty() {
                parts.push(Part::surfaced(m, earth.tint([ea[0] * f, ea[1] * f, ea[2] * f])));
            }
        }
        for (m, s) in bins.into_iter().zip(paints) {
            if !m.indices.is_empty() {
                parts.push(Part::surfaced(m, s));
            }
        }
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::photoreal::*;

    fn tris(p: &[evani_procedural::Part]) -> u32 {
        p.iter().map(|x| x.mesh.triangles()).sum()
    }

    /// The scar is laid from its two parts as the tree links them: the loam
    /// as the base surface, the medium rocks scattered at the link's scale
    /// range, never on a slope over the link's band.
    #[test]
    fn stony_scar_lays_its_two_parts_as_the_tree_links_them() {
        let edges = crate::blocks_table::GRAPH.edges(super::MIX);
        assert!(edges.iter().any(|e| e.block == super::SOIL));
        assert!(edges.iter().any(|e| e.block == super::ROCKS));
        let lay = Lay::default();
        let ([lo, hi], max_slope) = link();
        let rocks = rocks(&lay);
        assert!(rocks.len() >= 10, "{} rocks", rocks.len());
        for r in &rocks {
            assert!(r.len >= ROCK_SIZE * lo - 1e-4 && r.len <= ROCK_SIZE * hi + 1e-4, "{r:?}");
            let n = normal(r.at[0], r.at[1], &lay);
            assert!(n[1] >= max_slope.to_radians().cos() - 1e-4, "{r:?}");
        }
        // The outcrop holds several of them.
        assert!(rocks.iter().filter(|r| r.crag).count() >= 3);
    }

    /// The bank: a thin toe at the front and left, a tall shoulder at the
    /// right corner, the back between; on the floor, inside its square.
    #[test]
    fn stony_scar_is_a_steep_bank_on_the_floor() {
        let lay = Lay::default();
        let [hx, hz] = half(&lay);
        let front = top(hx - 0.01, hz - 0.01, &lay);
        let left = top(-hx + 0.01, hz - 0.01, &lay);
        let right = top(hx - 0.01, -hz + 0.01, &lay);
        let back = top(-hx + 0.01, -hz + 0.01, &lay);
        assert!(front < 0.2 && left < 0.2, "{front} {left}");
        assert!(right > 0.6, "{right}");
        assert!(back > left && back < right, "{back}");
        let parts = super::parts(None).unwrap_or_default();
        for p in &parts {
            assert!(p.surface.is_some());
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            for v in &p.mesh.vertices {
                assert!(v.iter().all(|x| x.is_finite()));
                assert!(v[1] > -0.3 && v[1] < 1.6, "{v:?}");
                assert!(v[0].abs() < hx + 0.35 && v[2].abs() < hz + 0.35, "{v:?}");
            }
        }
    }

    /// Under the object budget (100,000 triangles at the High tier), the same
    /// each time, and no other style laid.
    #[test]
    fn stony_scar_is_under_the_budget_and_repeatable() {
        let a = super::parts(None).unwrap_or_default();
        let b = super::parts(Some(super::PHOTOREAL)).unwrap_or_default();
        let t = tris(&a);
        println!("stony scar: {t} triangles in {} parts: {:?}", a.len(), a.iter().map(|p| p.mesh.triangles()).collect::<Vec<_>>());
        assert!(t > 40_000 && t < 99_000, "{t}");
        assert_eq!(t, tris(&b));
        assert_eq!(a.len(), b.len());
        assert!(super::parts(Some("WK08")).is_err());
    }
}
