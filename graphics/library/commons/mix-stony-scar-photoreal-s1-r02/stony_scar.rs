//! Stony soil scar (`planned:stony-scar`, the block tree's mix: worn bare
//! soil on a steep bank with broken rock in it, the rolling hills' scars): a
//! mix has no generator of its own, so it is laid as an assembly of its two
//! finished parts (docs/ASSET_STUDIO_GUIDE.md "Mixes: built as an
//! assembly"), here in the photoreal style (Cinematic Realism `WK24`,
//! Evani.commons column 147). Each part keeps its own recipe; this file says
//! only how they are laid.
//!
//! * The soil is the folded dark loam's paint for a ground it covers
//!   ([`crate::linked::surface`], the link's own route, as Turf's) on a
//!   block of a steep bank cut out of a hillside: its top climbs evenly from
//!   a toe of about a hand's height at the front to the back edge, highest at
//!   the back right where a low mound of bedrock lifts it. Down its middle
//!   runs a bare worn track (the scar), cut by two or three shallow gullies
//!   and finer rills straight down the fall line, strongest on the steep part
//!   and fading out at the toe; where it is most worn the soil is a little
//!   paler and dustier (the same paint, lightened). Its four cut sides go
//!   straight down to the floor in the loam's own compact clod paint, their
//!   top edges crumbled, with stones set in them.
//! * The rocks are the library's medium rocks ([`crate::medium_rocks::group`],
//!   unchanged): its fine dark block (crisp fracture faces, a flat top),
//!   more broken by the generator's own `wear` and `rough` params, each
//!   tinted (its `color` param) to a weathered grey-brown that varies from
//!   rock to rock, each at the link's scale range on the
//!   generator's typical size and only where the bank is no steeper than the
//!   link's slope band. They stand in a fractured outcrop on the crest at the
//!   back right (stood up on end so they rise above the bank's top edge),
//!   along the left and right margins and only a few on the open slope;
//!   the worn track down the middle stays bare. Each is sunk a third to a
//!   half into the bank, and the soil is banked up against its uphill side.
//! * Fragments broken off them (the same stone's paint, its tones a little
//!   apart) lie as real geometry at two sizes: stones of a few centimetres in
//!   aprons below the rocks and along the margins, and a layer of grit over
//!   the whole bank, thickest round the rocks and in the gullies' floors.
//!
//! Round 2 (review of round 1, 47.5/100: rocks spread evenly, no rills, a
//! flat outline, speckled granite-like rocks sitting on the soil, bark-like
//! cut sides): the layout, the bank's form, the gullies, the rock kinds and
//! their burial, the cut sides and the scene's camera all redone.
//!
//! [`photoreal::lay`] is the mesh (what `commons stats` counts for
//! `mix-stony-scar` with no style named, as for every photoreal item); the
//! proc-field kit's `scar` scene draws it on the grey studio set.

use evani_procedural::Part;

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
        Some(s) => Err(format!("{KEY}: this build lays the stony soil scar only in the photoreal style ({PHOTOREAL}), not {s}")),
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
    /// reference's block, fitted from its visible corners and edges, is
    /// about five sixths as wide as it is long.
    pub const WIDTH: f32 = 2.47;
    /// The top's grid cell (m): 3 cm, five to eight cells across a gully.
    pub const CELL: f32 = 0.03;
    /// The rocks' mesh density (the generator's tier density): the outcrop's
    /// and the others' (under 0.6 the generator leaves out its finest facet
    /// relief, which a rock this size in the picture doesn't show).
    pub const ROCK_DENSITY: [f32; 2] = [0.42, 0.3];
    /// How far a cut side's foot stands out from its top edge, per metre of
    /// its height: a cut bank leans back a little.
    pub const BATTER: f32 = 0.07;
    /// The most rows down a cut side, and the height of one row (m).
    pub const WALL_ROWS: usize = 12;
    pub const WALL_ROW: f32 = 0.08;
    /// The medium rocks' typical length (m): the generator's own default
    /// `size`, the length the link's scale range is a share of.
    pub const ROCK_SIZE: f32 = 0.4;
    /// The generator's rock kind this laying takes (its group's order): 2,
    /// the fine dark block (crisp fracture faces, a flat top, chipped
    /// ridges), tinted darker than round 1's pale grey so its flecks stay
    /// quiet. Its granite reads as a speckled terrazzo at this distance, its
    /// schist slab as a smooth pebble, and its sandstone's pale bedding
    /// ribbons turn a bluish white under a grey tint (round 2's tries).
    pub const KIND: usize = 2;
    /// The generator's own `rough` (faces' unevenness; its default 0.6) and
    /// `wear` (how many breaks and flakes; its default 1, up to 1.5): broken
    /// rock out of a bank, more fractured than its studio group.
    pub const ROUGH: f32 = 0.8;
    pub const WEAR: f32 = 1.45;
    /// The kinds' lengths in the generator's group at its typical size (its
    /// `GROUP` table), so a rock comes out at the length asked for.
    const GROUP_LEN: [f32; 5] = [0.8, 0.62, 0.68, 0.65, 0.71];
    /// The rocks' weathered grey-brown (sRGB, the paint's colour A): each
    /// kind's, before the per-rock variation. The reference's lit rock faces
    /// are about 150-165 with red over blue about 25 under the studio key,
    /// which draws a lit face at about 1.7 times its paint.
    pub const STONE: [u8; 3] = [78, 71, 62];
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
        /// cut side.
        pub base: f32,
        /// How much higher the back right corner stands than the toe (m).
        pub rise: f32,
        /// The share of the rise the back left corner keeps.
        pub twist: f32,
        /// How deep the deepest gully is (m); the rills are a third of it.
        pub rills: f32,
        /// How far apart the gullies run (m).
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
            Self { side: SIDE, width: WIDTH, base: 0.3, rise: 0.85, twist: 0.6, rills: 0.075, gap: 0.22, rocks: 18.0, sink: 0.5, stones: 1.0 }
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
    pub fn uv(x: f32, z: f32, lay: &Lay) -> (f32, f32) {
        let [hx, hz] = half(lay);
        (((hz - z) / (2.0 * hz)).clamp(0.0, 1.0), ((x + hx) / (2.0 * hx)).clamp(0.0, 1.0))
    }

    /// Plan point (m) of bank coordinates (u, v).
    fn at_uv(u: f32, v: f32, lay: &Lay) -> [f32; 2] {
        let [hx, hz] = half(lay);
        [-hx + 2.0 * hx * v, hz - 2.0 * hz * u]
    }

    /// The bank's form before wear: climbing evenly from the toe, a little
    /// steeper near the top, the back right higher than the back left.
    fn bank(u: f32, v: f32, lay: &Lay) -> f32 {
        let p = u * (0.85 + 0.15 * u);
        let w = lay.twist + (1.0 - lay.twist) * v;
        lay.base + lay.rise * p * w
    }

    /// The crest's bedrock mound (u, v of its middle, height m, spread in u
    /// and v): the outcrop stands on it, at the back right.
    const CREST: [f32; 5] = [0.93, 0.62, 0.07, 0.14, 0.2];

    fn mound(u: f32, v: f32) -> f32 {
        let du = (u - CREST[0]) / CREST[3];
        let dv = (v - CREST[1]) / CREST[4];
        CREST[2] * (-(du * du + dv * dv)).exp()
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

    /// The worn track's middle at height share `u` up the bank (`v`: across
    /// the patch, its plan x as a share), meandering a little; it drifts
    /// left towards the top, as the reference's scar does.
    fn track_mid(u: f32) -> f32 {
        0.45 - 0.16 * u + 0.035 * noise::fbm(u * 2.3, 0.7, SEED ^ 0x21, 2, 2.0, 0.5)
    }

    /// The worn track's half width (m).
    const TRACK_HALF: f32 = 0.42;

    /// How far plan point (x, z) is across from the worn track's middle (m,
    /// positive to the right).
    fn track_off(x: f32, z: f32, lay: &Lay) -> f32 {
        let [hx, _] = half(lay);
        let (u, _) = uv(x, z, lay);
        x - (-hx + 2.0 * hx * track_mid(u))
    }

    /// The worn track's share at plan point (x, z): 1 over its floor, fading
    /// out at its sides, and only on the bank below its top edge.
    pub fn track(x: f32, z: f32, lay: &Lay) -> f32 {
        let (u, _) = uv(x, z, lay);
        let (wx, wz) = noise::warp(x, z, SEED ^ 0x31, 1.1, 0.07);
        let t = track_off(wx, wz, lay) / TRACK_HALF;
        (-(t * t * t * t)).exp() * smoothstep(0.02, 0.12, u) * (1.0 - smoothstep(0.86, 0.97, u))
    }

    /// The gullies cut into the track: depth (m, positive downwards) at
    /// plan point (x, z) and their floors' share (1 on a floor).
    fn gullies(x: f32, z: f32, lay: &Lay) -> (f32, f32) {
        let (u, _) = uv(x, z, lay);
        // Strongest on the steep part, fading out at the toe and under the
        // crest.
        let steep = smoothstep(0.06, 0.4, u) * (1.0 - smoothstep(0.84, 0.97, u));
        if steep <= 0.0 {
            return (0.0, 0.0);
        }
        let off = track_off(x, z, lay);
        let g = lay.gap.clamp(0.08, 1.0);
        let mut depth = 0.0_f32;
        let mut floor = 0.0_f32;
        // (offset in gaps, share of the depth, half width m, how far up it
        // starts)
        for (k, (o, d, w, start)) in [(-1.1_f32, 0.7_f32, 0.08_f32, 0.15_f32), (0.0, 1.0, 0.11, 0.05), (0.9, 0.55, 0.075, 0.25)].into_iter().enumerate() {
            let meander = 0.07 * noise::fbm(u * 2.2 + k as f32 * 4.7, 0.3, SEED ^ 0x61, 3, 2.0, 0.5);
            let dt = (off - o * g - meander) / w;
            // Deeper and shallower along its length, as runoff cut it.
            let pulse = 0.65 + 0.35 * noise::fbm(u * 5.0 - k as f32 * 2.3, 1.9, SEED ^ 0x62, 2, 2.0, 0.5);
            let begin = smoothstep(start, start + 0.12, u) * pulse;
            let a = (1.0 - dt * dt).max(0.0);
            // A rounded floor, steep walls, a low lip either side.
            let lip = 0.18 * (-((dt.abs() - 1.25) / 0.3).powi(2)).exp();
            depth = depth.max(lay.rills * d * steep * begin * (a.powf(1.4) - lip));
            floor = floor.max(a * steep * begin);
        }
        (depth, floor)
    }

    /// The rills: fine runnels between the gullies, down the fall line,
    /// strongest in the worn track (m, positive upwards).
    fn rills(x: f32, z: f32, lay: &Lay) -> f32 {
        let (down, across) = fall(lay);
        let (wx, wz) = noise::warp(x, z, SEED ^ 0x41, 1.4, 0.05);
        let t = wx * across[0] + wz * across[1];
        let s = wx * down[0] + wz * down[1];
        let r = noise::fbm(t * 7.5, s * 0.9, SEED ^ 0x42, 3, 2.0, 0.5);
        let fine = noise::fbm(t * 18.0 + 3.7, s * 2.0, SEED ^ 0x43, 2, 2.0, 0.5);
        let ch = (1.0 - smoothstep(0.0, 0.12, r.abs())) + 0.5 * (1.0 - smoothstep(0.0, 0.1, fine.abs()));
        -lay.rills * 0.32 * ch
    }

    /// How much the cut edges have crumbled away at plan point (x, z) (m).
    fn crumble(x: f32, z: f32, lay: &Lay) -> f32 {
        let [hx, hz] = half(lay);
        let dx = hx - x.abs();
        let dz = hz - z.abs();
        let d = dx.min(dz);
        if d > 0.08 {
            return 0.0;
        }
        let along = if dx < dz { z } else { x };
        let n = 0.5 + 0.5 * noise::fbm(along * 6.0 + 1.7, d * 3.0, SEED ^ 0x71, 3, 2.0, 0.55);
        // Now and then a deeper bite out of the edge.
        let bite = smoothstep(0.62, 0.8, 0.5 + 0.5 * noise::fbm(along * 2.2 - 3.1, 0.4, SEED ^ 0x72, 2, 2.0, 0.5));
        let k = 1.0 - d / 0.08;
        (0.012 + 0.03 * n + 0.05 * bite) * k * k
    }

    /// The soil's top at plan point (x, z) (m over the floor), before it is
    /// banked against the rocks.
    pub fn top(x: f32, z: f32, lay: &Lay) -> f32 {
        let (u, v) = uv(x, z, lay);
        let mut y = bank(u, v, lay) + mound(u, v);
        let worn = track(x, z, lay);
        // Low slumps and lumps over the bank (calmer on the worn track),
        // fading out at the toe so the front cut side stays even.
        let toe = smoothstep(0.0, 0.2, u);
        y += 0.05 * noise::fbm(x * 0.8 + 1.3, z * 0.8 - 0.7, SEED, 3, 2.0, 0.5) * toe;
        y += 0.016 * noise::fbm(x * 3.1 - 0.4, z * 3.1 + 2.2, SEED ^ 0x13, 2, 2.0, 0.5) * toe * (1.0 - 0.5 * worn);
        // The track worn a little down into the bank.
        y -= 0.03 * worn * smoothstep(0.05, 0.3, u);
        // The gullies in it and the rills over it, fading at the cut edges.
        let [hx, hz] = half(lay);
        let edge = smoothstep(0.0, 0.12, hx - x.abs()) * smoothstep(0.0, 0.12, hz - z.abs());
        y -= gullies(x, z, lay).0 * edge;
        y += rills(x, z, lay) * (0.35 + 0.65 * worn) * smoothstep(0.04, 0.3, u) * edge;
        // Crumbs and clods of a few centimetres, fewer on the track.
        y += 0.006 * (1.0 - 0.5 * worn) * noise::fbm(x * 9.0 + 0.3, z * 9.0 - 4.1, SEED ^ 7, 2, 2.0, 0.5);
        y -= crumble(x, z, lay);
        y.max(0.03)
    }

    /// The soil's normal at plan point (x, z).
    pub fn normal(x: f32, z: f32, lay: &Lay) -> [f32; 3] {
        let e = 0.03;
        let gx = (top(x + e, z, lay) - top(x - e, z, lay)) / (2.0 * e);
        let gz = (top(x, z + e, lay) - top(x, z - e, lay)) / (2.0 * e);
        geo::normalize([-gx, 1.0, -gz])
    }

    /// One rock laid: its plan centre (m), length (m), heading (radians),
    /// the generator's seed and kind.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Rock {
        pub at: [f32; 2],
        pub len: f32,
        pub yaw: f32,
        pub seed: u32,
        /// The generator's rock kind ([`KIND`]).
        pub kind: usize,
        /// Whether it is one of the crest's outcrop (stood up on end).
        pub crag: bool,
    }

    /// Where the rocks gather: clusters (u, v of the middle, how far round
    /// it in m, how many of the default 18, the size share range in the
    /// link's scale range, outcrop?).
    type Zone = ([f32; 2], f32, f32, [f32; 2], bool);
    const ZONES: [Zone; 8] = [
        // The crest's outcrop at the back right.
        ([0.85, 0.6], 0.44, 8.0, [0.45, 0.88], true),
        // Under the crest, at the right margin.
        ([0.64, 0.89], 0.26, 2.0, [0.35, 0.95], false),
        // Lower down the right margin.
        ([0.36, 0.86], 0.3, 2.0, [0.25, 1.0], false),
        // Up the left margin.
        ([0.74, 0.13], 0.32, 3.0, [0.2, 0.75], false),
        // Half way down the left margin.
        ([0.44, 0.1], 0.22, 1.0, [0.1, 0.6], false),
        // At the front left corner.
        ([0.14, 0.15], 0.26, 1.0, [0.05, 0.5], false),
        // One on the open slope beside the track.
        ([0.45, 0.62], 0.45, 1.0, [0.1, 0.65], false),
        // At the front right.
        ([0.14, 0.82], 0.2, 1.0, [0.1, 0.5], false),
    ];

    /// The rocks the bank holds, zone by zone (seeded throws), each at the
    /// link's scale range and never where the bank is steeper than the
    /// link's slope band, apart from one another, and none on the worn
    /// track.
    pub fn rocks(lay: &Lay) -> Vec<Rock> {
        let ([lo, hi], max_slope) = link();
        let share = lay.rocks.clamp(0.0, 40.0) / 18.0;
        let cos_max = max_slope.to_radians().cos();
        let [hx, hz] = half(lay);
        let mut out: Vec<Rock> = Vec::new();
        for (zi, (mid, reach, n, kr, crag)) in ZONES.iter().enumerate() {
            let want = (n * share).round() as usize;
            let mut got = 0;
            let c = at_uv(mid[0], mid[1], lay);
            for j in 0..400u32 {
                if got >= want {
                    break;
                }
                let i = zi as u32 * 1000 + j;
                // Round the cluster's middle, most near it.
                let a = sh::rnd(SEED, i, 1) * sh::TAU;
                let d = reach * sh::rnd(SEED, i, 2).sqrt();
                let (x, z) = (c[0] + a.cos() * d, c[1] + a.sin() * d * 1.2);
                let t = sh::rnd(SEED, i, 4);
                let k = kr[0] + (kr[1] - kr[0]) * if *crag { t } else { t * t };
                let len = ROCK_SIZE * (lo + (hi - lo) * k);
                // Clear of the cut edges (the outcrop may reach the back one).
                let back = if *crag { 0.05 } else { len * 0.45 + 0.04 };
                if x.abs() > hx - len * 0.45 - 0.04 || z > hz - len * 0.45 - 0.04 || z < -hz + back {
                    continue;
                }
                if !*crag && track(x, z, lay) > 0.35 {
                    continue;
                }
                if normal(x, z, lay)[1] < cos_max {
                    continue;
                }
                let gap = if *crag { 0.58 } else { 0.85 };
                let clear = out.iter().all(|r| {
                    let d = ((r.at[0] - x).powi(2) + (r.at[1] - z).powi(2)).sqrt();
                    d > (r.len + len) * 0.5 * gap
                });
                if !clear {
                    continue;
                }
                out.push(Rock { at: [x, z], len, yaw: sh::rnd(SEED, i, 5) * sh::TAU, seed: 0x0147_0000 ^ i.wrapping_mul(0x9e37_79b9), kind: KIND, crag: *crag });
                got += 1;
            }
        }
        out
    }

    /// The soil banked against the rocks at plan point (x, z) (m): a low
    /// ring round each, highest against its uphill side.
    fn berm(x: f32, z: f32, rocks: &[Rock], down: [f32; 2]) -> f32 {
        let mut h = 0.0_f32;
        for r in rocks {
            let rad = r.len * 0.5;
            let (dx, dz) = (x - r.at[0], z - r.at[1]);
            let d = (dx * dx + dz * dz).sqrt();
            if d > rad * 2.6 {
                continue;
            }
            let up = -(dx * down[0] + dz * down[1]) / d.max(1e-4);
            // Highest at the rock's foot, falling away smoothly (no ridge
            // with a hollow behind it).
            let fall_off = (-((d - rad * 0.55).max(0.0) / (rad * 0.75)).powi(2)).exp();
            let side = 0.25 + 0.75 * smoothstep(-0.3, 0.8, up);
            h = h.max(rad * 0.16 * fall_off * side);
        }
        h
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
    fn set_in(mut m: Mesh, at: [f32; 2], yaw: f32, lean: f32, bed: f32, depth: f32, lay: &Lay) -> Mesh {
        let low: Vec<bool> = m.vertices.iter().map(|v| v[1] < bed).collect();
        turn(&mut m, [0.0, 1.0, 0.0], yaw);
        let n = normal(at[0], at[1], lay);
        let up = geo::normalize([n[0] * lean, 1.0 - lean + n[1] * lean, n[2] * lean]);
        let axis = cross([0.0, 1.0, 0.0], up);
        let s = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        if s > 1e-5 {
            turn(&mut m, [axis[0] / s, axis[1] / s, axis[2] / s], s.min(1.0).asin());
        }
        let ground = top(at[0], at[1], lay);
        let high = m
            .vertices
            .iter()
            .zip(&low)
            .filter(|(_, l)| **l)
            .map(|(v, _)| v[1] + ground - top(v[0] + at[0], v[2] + at[1], lay))
            .reduce(f32::max)
            .unwrap_or(0.0);
        geo::transform(&mut m, [1.0; 3], [at[0], ground - high - depth, at[1]]);
        m
    }

    /// Stand an outcrop rock up on end at plan point `at`: its long axis
    /// pitched `pitch` radians up from level and pointing up the bank
    /// (`uphill`, turned `yaw` off it), so its broad face looks down the
    /// slope, then sunk until `sink` of its height is under the soil at its
    /// middle.
    fn stand_up(mut m: Mesh, at: [f32; 2], uphill: [f32; 2], yaw: f32, pitch: f32, sink: f32, lay: &Lay) -> Mesh {
        turn(&mut m, [0.0, 0.0, 1.0], pitch);
        let head = uphill[1].atan2(uphill[0]);
        turn(&mut m, [0.0, 1.0, 0.0], -head + yaw);
        let (lo, hi) = geo::bounds(&m);
        let mid = [(lo[0] + hi[0]) * 0.5, (lo[2] + hi[2]) * 0.5];
        let ground = top(at[0], at[1], lay);
        let h = hi[1] - lo[1];
        geo::transform(&mut m, [1.0; 3], [at[0] - mid[0], ground - lo[1] - sink * h, at[1] - mid[1]]);
        m
    }

    /// Cut away what of a laid rock lies under the soil (`surf`, the soil's
    /// height with its banking): every triangle whose three corners are
    /// more than a centimetre under it, which no view can see, and the
    /// corners only they used.
    fn bury(m: &Mesh, surf: &impl Fn(f32, f32) -> f32) -> Mesh {
        let under: Vec<bool> = m.vertices.iter().map(|v| v[1] < surf(v[0], v[2]) - 0.01).collect();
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

    /// The generator's colour param that turns rock `r`'s kind into its
    /// weathered grey-brown, each rock a little apart (lighter or darker,
    /// warmer or cooler).
    fn tone(r: &Rock) -> [f32; 3] {
        let base = STONE;
        let lum = 0.88 + 0.22 * sh::rnd(r.seed, 1, 61);
        let warm = (sh::rnd(r.seed, 2, 62) - 0.5) * 0.1;
        let lin = base.map(srgb_to_linear);
        [lin[0] * lum * (1.0 + warm), lin[1] * lum, lin[2] * lum * (1.0 - warm)]
    }

    /// One rock of the medium rocks, as the generator makes it (its group's
    /// rock of kind `r.kind`, every rock its own kind, at the length asked
    /// for), tinted by [`tone`] as its `color` param tints it, its foot
    /// centred on the origin.
    fn rock_part(r: &Rock, density: f32) -> Option<(Mesh, Surface)> {
        let k = r.kind.min(4);
        let size = r.len * ROCK_SIZE / GROUP_LEN[k];
        let p = crate::medium_rocks::group(k as u32 + 1, size, crate::medium_rocks::COLOR, ROUGH, 1.0, WEAR, r.seed, density).into_iter().nth(k)?;
        // The generator's own tint (its `color` param moves colour A to the
        // param over its default, B and C kept in step): the same call.
        let s = p.surface?.tint(tone(r));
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
        [k(0.74, 11), k(0.95, 12), k(1.12, 13)]
    }

    /// The soil's paints: the loam as folded for a ground it covers, and on
    /// the worn track the same paint a step and two steps paler and dustier
    /// (its red pulled back a little, as dry dust on worn soil); the cut
    /// sides as the folded heap paints its clods (its clod tone and pale
    /// grain, clump 0.85: a compact face with the grain and few pores), an
    /// even dark loam. (Round 2 tried the heap's body tone on the top: a
    /// grey mauve beside the reference's warm tan.)
    fn soil_paints(paint: &Surface) -> ([Surface; 3], Surface) {
        let lin = |c: [u8; 3]| c.map(srgb_to_linear);
        let a = paint.colour(0);
        let dust = |f: [f32; 3]| paint.tint([a[0] * f[0], a[1] * f[1], a[2] * f[2]]);
        let cut = paint.set_colour(0, lin(CUT[0])).set_colour(1, lin(CUT[1])).number(6, 0.85);
        ([*paint, dust([1.1, 1.15, 1.18]), dust([1.2, 1.3, 1.36])], cut)
    }

    /// The folded dark loam heap's own clod tone and its pale grain (sRGB;
    /// the soil module's CLOD and SPECK[1]): the cut sides' paint.
    const CUT: [[u8; 3]; 2] = [[110, 91, 79], [142, 119, 102]];

    /// The soil: its top (three tones, by how worn it is) and its four cut
    /// sides, the top banked against `rocks`.
    fn soil(lay: &Lay, rocks: &[Rock]) -> ([Mesh; 3], Mesh) {
        let [hx, hz] = half(lay);
        let (down, _) = fall(lay);
        let surf = |x: f32, z: f32| top(x, z, lay) + berm(x, z, rocks, down);
        let nx = ((2.0 * hx / CELL).round() as usize).clamp(8, 400);
        let nz = ((2.0 * hz / CELL).round() as usize).clamp(8, 400);
        let px = |k: usize| -hx + 2.0 * hx * k as f32 / nx as f32;
        let pz = |k: usize| -hz + 2.0 * hz * k as f32 / nz as f32;
        let row = nx + 1;
        let mut b = MeshBuilder::new();
        for j in 0..=nz {
            for i in 0..=nx {
                let (x, z) = (px(i), pz(j));
                b.vertex([x, surf(x, z), z], [0.0, 1.0, 0.0]);
            }
        }
        let mut quads: Vec<([u32; 4], usize)> = Vec::with_capacity(nx * nz);
        for j in 0..nz {
            for i in 0..nx {
                let a = (j * row + i) as u32;
                let r = row as u32;
                b.quad(a, a + r, a + r + 1, a + 1);
                // How worn: the track's share, broken up a little.
                let (x, z) = ((px(i) + px(i + 1)) * 0.5, (pz(j) + pz(j + 1)) * 0.5);
                let w = track(x, z, lay) + 0.22 * noise::fbm(x * 4.3 - 2.0, z * 4.3 + 1.1, SEED ^ 0x81, 3, 2.0, 0.55);
                let t = if w > 0.74 {
                    2
                } else if w > 0.44 {
                    1
                } else {
                    0
                };
                quads.push(([a, a + r, a + r + 1, a + 1], t));
            }
        }
        // Normals from the whole top, so the tones share them at their seams.
        let mut whole = b.finish();
        smooth_normals(&mut whole);
        let mut tops: [MeshBuilder; 3] = Default::default();
        let mut map = vec![[u32::MAX; 3]; whole.vertices.len()];
        for (q, t) in &quads {
            let t = (*t).min(2);
            let mut ids = [0u32; 4];
            let (Some(slots), Some(b)) = (map.get_mut(..), tops.get_mut(t)) else { continue };
            for (k, &vi) in q.iter().enumerate() {
                let (Some(slot), Some(v)) = (slots.get_mut(vi as usize).and_then(|m| m.get_mut(t)), whole.vertices.get(vi as usize)) else { continue };
                if *slot == u32::MAX {
                    *slot = b.vertex([v[0], v[1], v[2]], [v[3], v[4], v[5]]);
                }
                if let Some(id) = ids.get_mut(k) {
                    *id = *slot;
                }
            }
            b.quad(ids[0], ids[1], ids[2], ids[3]);
        }
        let tops = tops.map(MeshBuilder::finish);
        // The cut sides: from the top's edge down to the floor, each row
        // pushed in or out (crumbs, clods and stones in the cut), most near
        // the crumbled top.
        let mut s = MeshBuilder::new();
        let outs: [[f32; 3]; 4] = [[0.0, 0.0, -1.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
        for (k, out) in outs.iter().enumerate() {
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
            let tall = edge.iter().map(|(x, z)| surf(*x, *z)).fold(0.0_f32, f32::max);
            let rows = ((tall / WALL_ROW).ceil() as usize).clamp(2, WALL_ROWS);
            let first = s.mesh.vertices.len() as u32;
            for (x, z) in &edge {
                let a = if k < 2 { *x } else { *z };
                let y0 = surf(*x, *z);
                for r in 0..=rows {
                    let t = r as f32 / rows as f32;
                    let y = y0 * (1.0 - t);
                    // A cut bank leans back: its foot stands out from the
                    // top's edge by a share of the height above it.
                    let batter = BATTER * (y0 - y);
                    let push = if r == 0 || r == rows {
                        0.0
                    } else {
                        let near_top = 1.0 + 0.8 * (1.0 - t);
                        near_top * (0.012 * noise::fbm(a * 7.0 + k as f32 * 7.1, y * 9.0, SEED ^ 6, 3, 2.0, 0.5) + 0.006 * noise::fbm(a * 23.0, y * 25.0 + k as f32, SEED ^ 0x16, 2, 2.0, 0.5))
                    };
                    s.vertex([x + out[0] * (push + batter), y, z + out[2] * (push + batter)], *out);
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
        }
        let mut sides = s.finish();
        smooth_normals(&mut sides);
        (tops, sides)
    }

    /// The stony soil scar laid: the soil (its top in three tones and its
    /// cut sides), each rock its own part, the fragments in three tones.
    /// Standing on the floor (y = 0), its centre over the origin.
    pub fn lay(lay: Lay) -> Vec<Part> {
        let paint = crate::linked::surface(super::SOIL, super::PHOTOREAL).unwrap_or_else(crate::soil::ground);
        let (tones, wall) = soil_paints(&paint);
        let rocks = rocks(&lay);
        let (tops, sides) = soil(&lay, &rocks);
        let mut parts: Vec<Part> = tops.into_iter().zip(tones).filter(|(m, _)| !m.indices.is_empty()).map(|(m, s)| Part::surfaced(m, s)).collect();
        parts.push(Part::surfaced(sides, wall));
        let (down, across) = fall(&lay);
        let uphill = [-down[0], -down[1]];
        let surf = |x: f32, z: f32| top(x, z, &lay) + berm(x, z, &rocks, down);
        let mut stone: Option<Surface> = None;
        for r in &rocks {
            let density = if r.crag { ROCK_DENSITY[0] } else { ROCK_DENSITY[1] };
            let Some((m, s)) = rock_part(r, density) else { continue };
            let (_, hi) = geo::bounds(&m);
            let height = hi[1].max(0.01);
            let placed = if r.crag {
                // Stood up on end, broad face down the slope, tipped a
                // little each its own way: a fractured outcrop.
                let pitch = (16.0 + 22.0 * sh::rnd(r.seed, 3, 71)).to_radians();
                let yaw = (sh::rnd(r.seed, 4, 72) - 0.5) * 0.9;
                stand_up(m, r.at, uphill, yaw, pitch, lay.sink * 0.85, &lay)
            } else {
                // Lying with the bank, a third to a half under the soil.
                let sink = lay.sink * (0.8 + 0.3 * sh::rnd(r.seed, 5, 73));
                set_in(m, r.at, r.yaw, 0.75, height * 0.1, height * sink * 0.85, &lay)
            };
            parts.push(Part::surfaced(bury(&placed, &surf), s));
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
        let on_rock = |x: f32, z: f32, k: f32| rocks.iter().any(|r| (r.at[0] - x).powi(2) + (r.at[1] - z).powi(2) < (r.len * k).powi(2));
        // Stones of a few centimetres: most in aprons below the rocks (and
        // banked on their uphill side), the rest along the margins and the
        // crest; hardly any on the worn track.
        let n_stones = (210.0 * amount) as u32;
        let mut laid = 0u32;
        for i in 0..n_stones * 8 {
            if laid >= n_stones {
                break;
            }
            let (x, z) = if i % 3 != 2 && !rocks.is_empty() {
                let r = &rocks[(sh::rnd(SEED, i, 30) * rocks.len() as f32) as usize % rocks.len()];
                let below = sh::rnd(SEED, i, 39) < 0.75;
                let along = r.len * (0.4 + 1.1 * sh::rnd(SEED, i, 31).powf(1.6)) * if below { 1.0 } else { -0.5 };
                let off = (sh::rnd(SEED, i, 32) - 0.5) * r.len * (0.9 + along.abs() / r.len);
                (r.at[0] + down[0] * along + across[0] * off, r.at[1] + down[1] * along + across[1] * off)
            } else {
                let x = sh::range(SEED, i, 33, -ix, ix);
                let z = sh::range(SEED, i, 34, -iz, iz);
                let (u, v) = uv(x, z, &lay);
                let margin = smoothstep(0.25, 0.08, v) + smoothstep(0.78, 0.94, v) + smoothstep(0.82, 0.95, u);
                let keep = 0.08 + 0.6 * margin - 0.5 * track(x, z, &lay);
                if sh::rnd(SEED, i, 35) > keep {
                    continue;
                }
                (x, z)
            };
            if !inside(x, z) || on_rock(x, z, 0.4) || (track(x, z, &lay) > 0.8 && sh::rnd(SEED, i, 40) < 0.7) {
                continue;
            }
            let size = 0.025 + 0.065 * sh::rnd(SEED, i, 36).powi(2);
            let m = chip(SEED, i, size, true);
            let height = geo::bounds(&m).1[1];
            let placed = set_in(m, [x, z], sh::rnd(SEED, i, 37) * sh::TAU, 0.8, height * 0.3, height * 0.3, &lay);
            geo::merge(&mut bins[(sh::rnd(SEED, i, 38) * 3.0) as usize % 3], &placed);
            laid += 1;
        }
        // Grit: a fine gravel layer over the whole bank, thick round the
        // rocks and in the gullies' floors, thinner on the worn track.
        let n_grit = (1200.0 * amount) as u32;
        laid = 0;
        for i in 0..n_grit * 5 {
            if laid >= n_grit {
                break;
            }
            let x = sh::range(SEED ^ 0x77, i, 40, -ix, ix);
            let z = sh::range(SEED ^ 0x77, i, 41, -iz, iz);
            let near = rocks.iter().any(|r| {
                let d = [x - r.at[0], z - r.at[1]];
                let along = d[0] * down[0] + d[1] * down[1];
                let off = (d[0] * across[0] + d[1] * across[1]).abs();
                along > -r.len * 0.7 && along < r.len * 1.7 && off < r.len * 0.8
            });
            let keep = 0.3 + 0.45 * gullies(x, z, &lay).1 + if near { 0.6 } else { 0.0 } - 0.18 * track(x, z, &lay);
            if sh::rnd(SEED ^ 0x77, i, 42) > keep || on_rock(x, z, 0.38) {
                continue;
            }
            let size = 0.01 + 0.024 * sh::rnd(SEED ^ 0x77, i, 43).powi(2);
            let m = chip(SEED ^ 0x77, i, size, false);
            let height = geo::bounds(&m).1[1];
            let placed = set_in(m, [x, z], sh::rnd(SEED ^ 0x77, i, 44) * sh::TAU, 0.9, height * 0.4, height * 0.35, &lay);
            geo::merge(&mut bins[(sh::rnd(SEED ^ 0x77, i, 45) * 3.0) as usize % 3], &placed);
            laid += 1;
        }
        // Stones and pebbles set in the cut sides, most of each in the soil.
        let n_wall = (120.0 * amount) as u32;
        for i in 0..n_wall {
            let k = (sh::rnd(SEED ^ 0x99, i, 50) * 4.0) as usize % 4;
            let a = sh::rnd(SEED ^ 0x99, i, 51) * 2.0 - 1.0;
            let (x, z, out) = match k {
                0 => (a * ix, -hz, [0.0, 0.0, -1.0]),
                1 => (a * ix, hz, [0.0, 0.0, 1.0]),
                2 => (-hx, a * iz, [-1.0, 0.0, 0.0]),
                _ => (hx, a * iz, [1.0, 0.0, 0.0]),
            };
            let wall = top(x, z, &lay);
            let size = 0.02 + 0.06 * sh::rnd(SEED ^ 0x99, i, 52).powi(2);
            if wall < size * 1.6 {
                continue;
            }
            let y = sh::range(SEED ^ 0x99, i, 53, size * 0.3, wall - size * 0.9);
            let mut m = chip(SEED ^ 0x99, i, size, true);
            turn(&mut m, [0.0, 1.0, 0.0], sh::rnd(SEED ^ 0x99, i, 54) * sh::TAU);
            // Set in the leaning face at its height, a third of it proud.
            let lift = size * 0.3 - BATTER * (wall - y);
            geo::transform(&mut m, [1.0; 3], [x - out[0] * lift, y, z - out[2] * lift]);
            geo::merge(&mut bins[(sh::rnd(SEED ^ 0x99, i, 55) * 3.0) as usize % 3], &m);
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
        assert!(rocks.len() >= 15, "{} rocks", rocks.len());
        for r in &rocks {
            assert!(r.len >= ROCK_SIZE * lo - 1e-4 && r.len <= ROCK_SIZE * hi + 1e-4, "{r:?}");
            let n = normal(r.at[0], r.at[1], &lay);
            assert!(n[1] >= max_slope.to_radians().cos() - 1e-4, "{r:?}");
            assert_eq!(r.kind, KIND, "{r:?}");
        }
        // The crest's outcrop holds several of them, at the back right.
        let crest: Vec<_> = rocks.iter().filter(|r| r.crag).collect();
        assert!(crest.len() >= 5, "{}", crest.len());
        for r in &crest {
            let (u, v) = uv(r.at[0], r.at[1], &lay);
            assert!(u > 0.66 && v > 0.35, "{r:?}");
        }
    }

    /// The worn track down the middle stays bare: no rock on it, and the
    /// open slope holds only a few.
    #[test]
    fn stony_scar_keeps_its_worn_track_bare() {
        let lay = Lay::default();
        let rocks = rocks(&lay);
        for r in rocks.iter().filter(|r| !r.crag) {
            assert!(track(r.at[0], r.at[1], &lay) <= 0.35, "{r:?}");
        }
        let open = rocks
            .iter()
            .filter(|r| {
                let (u, v) = uv(r.at[0], r.at[1], &lay);
                !r.crag && u > 0.25 && (0.25..0.75).contains(&v)
            })
            .count();
        assert!(open <= 5, "{open} rocks on the open slope");
        // The gullies cut into the track on the steep part, not at the toe.
        let [hx, hz] = half(&lay);
        let mid = |u: f32| {
            let z = hz - 2.0 * hz * u;
            let row: Vec<f32> = (0..200).map(|i| top(-hx + 2.0 * hx * i as f32 / 199.0, z, &lay)).collect();
            let lo = row.iter().cloned().fold(f32::MAX, f32::min);
            let mean = row.iter().sum::<f32>() / row.len() as f32;
            mean - lo
        };
        assert!(mid(0.55) > 0.05, "{}", mid(0.55));
    }

    /// The bank: a toe about a hand high at the front, the back higher than
    /// the front, the back right highest; on the floor, inside its plan.
    #[test]
    fn stony_scar_is_a_steep_bank_on_the_floor() {
        let lay = Lay::default();
        let [hx, hz] = half(&lay);
        let front_l = top(-hx + 0.1, hz - 0.1, &lay);
        let front_r = top(hx - 0.1, hz - 0.1, &lay);
        let back_l = top(-hx + 0.1, -hz + 0.1, &lay);
        let back_r = top(hx - 0.1, -hz + 0.1, &lay);
        assert!(front_l > 0.12 && front_l < 0.35 && front_r > 0.12 && front_r < 0.35, "{front_l} {front_r}");
        assert!(back_r > 0.6, "{back_r}");
        assert!(back_l > front_l + 0.2 && back_l < back_r, "{back_l}");
        let parts = super::parts(None).unwrap_or_default();
        for p in &parts {
            assert!(p.surface.is_some());
            assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.mesh.vertices.len()));
            for v in &p.mesh.vertices {
                assert!(v.iter().all(|x| x.is_finite()));
                assert!(v[1] > -0.3 && v[1] < 2.0, "{v:?}");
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
