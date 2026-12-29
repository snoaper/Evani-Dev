//! Turf (`planned:turf`, the block tree's mix of short grass grown over dark
//! loam, with worn bare patches): a mix has no generator of its own, so it is
//! laid as an assembly of its two finished parts (docs/ASSET_STUDIO_GUIDE.md
//! "Mixes: built as an assembly"), in two styles. Each part is used exactly
//! as its best round left it.
//!
//! The Voxel style (`WK08`, Evani.commons column 87, [`voxel`]):
//!
//! * the soil is the library's voxel dark loam, [`crate::soil::voxel::block`]
//!   (column 83), the same block of cubes, with its cubes on the short grass's
//!   own voxel grid (4 cm, the grass's Voxel recipe's `material.grass.voxel`),
//!   so a soil cube and a grass column are one size, as a voxel world has it;
//!   it stands in the floor so a few cubes of its cut sides show, a square
//!   patch of ground cut out of the field (whatever lies under the floor is
//!   never seen, and left out);
//! * the grass is the library's short grass in its Voxel recipe
//!   ([`crate::wrapped::short_grass_recipe`], column 82), drawn by evani-grass:
//!   its columns stand on the soil's own top, cell by cell, set into it so
//!   only their tips show (a low, dense carpet), and the composer's scattered
//!   copies (`compose::assemble` over the patch, the link's density and
//!   scale) say where the sward grows: round each copy, with the soil worn
//!   open where few copies landed, in bare patches of every size.
//!
//! [`voxel::soil`] is the mesh (what `commons stats` counts for `mix-turf` in
//! `WK08`), [`voxel::tops`] the soil's top over each cell and
//! [`voxel::grass_ground`] where the grass stands: a game hands it to
//! evani-grass as a patch's height grid (the proc-field kit's `turf` scene
//! does).
//!
//! The photoreal style (Cinematic Realism `WK24`, Evani.commons column 88,
//! [`photoreal`]):
//!
//! * the soil is the folded dark loam's paint for a ground it covers
//!   ([`crate::linked::surface`], the link's own route: column 69's loose
//!   earth, [`crate::soil::ground`]) on a square slab of ground cut out of a
//!   field: its top rises and falls in low swells and grassy hummocks, sinks a
//!   little where it is worn bare, and its cut sides show a few centimetres
//!   of soil over the floor;
//! * the grass is the library's short grass in its photoreal recipe, the
//!   grazed pasture ([`crate::wrapped::short_grass_recipe`], column 68/100),
//!   drawn by evani-grass on the slab's own top: the composer's scattered
//!   copies of it (`compose::assemble` over a field round the patch, the
//!   link's density and scale) say where the sward grows: round each copy, a
//!   hummock round each larger one, and the soil worn open where few copies
//!   landed, in bare patches of a hand to a stride across.
//!
//! [`photoreal::soil`] is the mesh (what `commons stats` counts for
//! `mix-turf` with no style named, as for every photoreal item),
//! [`photoreal::grass_ground`] where the grass stands: a game hands it to
//! evani-grass as a patch's height grid (the proc-field kit's
//! `turf-photoreal` scene does).

use evani_procedural::Part;

/// The mix's Evani.commons item key.
pub const KEY: &str = "mix-turf";
/// Its block id in the tree (catalog/procedural/blocks.json).
pub const MIX: &str = "planned:turf";
/// The scattered part: its copies say where the sward grows.
pub const GRASS: &str = "vegetation-short-grass";
/// The base part: the ground.
pub const SOIL: &str = "material:ground.soil.loam";
/// One art style this build lays the mix in (Voxel, `WK08`).
pub const VOXEL: &str = "WK08";
/// The other art style this build lays the mix in (photoreal: Cinematic
/// Realism).
pub const PHOTOREAL: &str = evani_procedural::style::REALISM;

/// The mix's parts as laid in art style `style` (`None`: photoreal, the
/// style an item is counted in when none is named): the mesh `commons stats`
/// counts. An error names a style the build has no laying for.
pub fn parts(style: Option<&str>) -> Result<Vec<Part>, String> {
    match style {
        Some(VOXEL) => Ok(voxel::soil(voxel::DEPTH)),
        None => Ok(photoreal::soil(photoreal::Lay::default())),
        Some(s) if s == PHOTOREAL => Ok(photoreal::soil(photoreal::Lay::default())),
        Some(s) => Err(format!("{KEY}: this build lays turf only in the Voxel ({VOXEL}) and photoreal ({PHOTOREAL}) styles, not {s}")),
    }
}

/// Turf in the Voxel style.
pub mod voxel {
    use crate::soil;
    use evani_procedural::compose::{Instance, Options, assemble};
    use evani_procedural::{Output, Part, geo, noise};

    /// The voxel grid both parts stand on (m): the short grass's Voxel recipe
    /// draws its columns on a 4 cm grid, and the soil's cubes are laid on it.
    pub const CUBE: f32 = 0.04;
    /// Cubes along each side of the patch: the soil block's own count.
    pub const CELLS: usize = soil::voxel::CELLS;
    /// The patch's side (m): 1.76 m.
    pub const SIDE: f32 = CELLS as f32 * CUBE;
    /// Cubes of the soil's cut side that stand above the floor by default.
    pub const DEPTH: usize = 7;
    /// The soil block's seed: column 83's own.
    pub const SEED: u32 = 83;
    /// The composer's seed for the grass's copies.
    pub const SCATTER_SEED: u32 = 87;
    /// Where a column outside the sward is set (m below the floor): under
    /// the floor, never seen, and the grass module's flat carpet (drawn at a
    /// patch's lowest point) with it.
    pub const BURY: f32 = -1.0;

    /// The soil laid: the voxel loam block with its cubes on the grass's
    /// grid, standing so its top's level is `depth` cubes over the floor
    /// (y = 0), its centre over the origin; every triangle wholly under the
    /// floor is left out.
    pub fn soil(depth: usize) -> Vec<Part> {
        let mut parts = soil::voxel::block(CELLS, CUBE, SEED);
        let drop = (CELLS as f32 - depth.clamp(1, CELLS) as f32) * CUBE;
        for p in &mut parts {
            for v in &mut p.mesh.vertices {
                v[1] -= drop;
            }
            let v = &p.mesh.vertices;
            let kept: Vec<u32> = p
                .mesh
                .indices
                .as_chunks::<3>()
                .0
                .iter()
                .filter(|t| t.iter().any(|i| v.get(*i as usize).is_some_and(|a| a[1] > 1e-4)))
                .flatten()
                .copied()
                .collect();
            // Only the corners the kept faces use (and their uvs, if any).
            let mut map = vec![u32::MAX; p.mesh.vertices.len()];
            let (mut verts, mut uvs) = (Vec::new(), Vec::new());
            let has_uvs = p.uvs.len() == p.mesh.vertices.len();
            let mut indices = Vec::with_capacity(kept.len());
            for i in kept {
                let Some(slot) = map.get_mut(i as usize) else { continue };
                if *slot == u32::MAX {
                    *slot = verts.len() as u32;
                    verts.push(p.mesh.vertices[i as usize]);
                    if has_uvs {
                        uvs.push(p.uvs[i as usize]);
                    }
                }
                indices.push(*slot);
            }
            p.mesh.vertices = verts;
            p.mesh.indices = indices;
            if has_uvs {
                p.uvs = uvs;
            }
        }
        parts.retain(|p| !p.mesh.indices.is_empty());
        parts
    }

    /// The soil's top over each cell of the patch (`CELLS` x `CELLS`, row by
    /// row from the -x, -z corner, x fastest): the height (m) of the highest
    /// upward face whose middle lies over the cell (the floor where none
    /// does).
    pub fn tops(parts: &[Part]) -> Vec<f32> {
        let mut top = vec![0.0_f32; CELLS * CELLS];
        let half = SIDE * 0.5;
        for p in parts {
            let v = &p.mesh.vertices;
            for t in p.mesh.indices.as_chunks::<3>().0 {
                let (Some(a), Some(b), Some(c)) = (v.get(t[0] as usize), v.get(t[1] as usize), v.get(t[2] as usize)) else { continue };
                // An upward face: level, its normal up.
                if a[4] < 0.9 || (a[1] - b[1]).abs() > 1e-4 || (a[1] - c[1]).abs() > 1e-4 {
                    continue;
                }
                // Every cell whose middle the face covers (a face may span
                // several cells).
                let cell = |v: f32| ((v + half) / CUBE).floor().clamp(0.0, CELLS as f32 - 1.0) as usize;
                let (i0, i1) = (cell(a[0].min(b[0]).min(c[0])), cell(a[0].max(b[0]).max(c[0])));
                let (j0, j1) = (cell(a[2].min(b[2]).min(c[2])), cell(a[2].max(b[2]).max(c[2])));
                for j in j0..=j1 {
                    for i in i0..=i1 {
                        let p = [-half + (i as f32 + 0.5) * CUBE, -half + (j as f32 + 0.5) * CUBE];
                        if covers([a[0], a[2]], [b[0], b[2]], [c[0], c[2]], p)
                            && let Some(s) = top.get_mut(j * CELLS + i)
                        {
                            *s = s.max(a[1]);
                        }
                    }
                }
            }
        }
        top
    }

    /// Whether the triangle `a`, `b`, `c` (plan x, z) covers point `p` (its
    /// edges included).
    fn covers(a: [f32; 2], b: [f32; 2], c: [f32; 2], p: [f32; 2]) -> bool {
        let side = |u: [f32; 2], v: [f32; 2]| (v[0] - u[0]) * (p[1] - u[1]) - (v[1] - u[1]) * (p[0] - u[0]);
        let (d1, d2, d3) = (side(a, b), side(b, c), side(c, a));
        let neg = d1 < -1e-7 || d2 < -1e-7 || d3 < -1e-7;
        let pos = d1 > 1e-7 || d2 > 1e-7 || d3 > 1e-7;
        !(neg && pos)
    }

    /// How much wider than the patch the composer's field is: the turf goes
    /// on past the cut, so copies just outside it reach in, and a dozen
    /// copies on the patch alone would lie wherever their few draws fell.
    pub const FIELD: f32 = 4.0;

    /// The short grass's copies the composer lays (its link's density and
    /// scale) over the field round the patch, relative to the patch's centre:
    /// those whose sward reaches the patch (`reach` m past its edge).
    pub fn tufts(reach: f32) -> Vec<Instance> {
        let side = SIDE * FIELD;
        let ground = geo::height_grid([side, side], (CELLS as f32 * FIELD) as u32, |_, _| 0.0);
        let opts = Options { seed: SCATTER_SEED, water_level: None, max_instances: 4096 };
        let a = assemble(&crate::blocks_table::GRAPH, super::MIX, Output::Mesh(ground), &mut |_| None, &opts);
        let edge = SIDE * 0.5 + reach.max(0.0);
        a.instances.into_iter().filter(|i| i.block == super::GRASS && i.position[0].abs() < edge && i.position[2].abs() < edge).collect()
    }

    /// How the grass is laid over the soil.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Lay {
        /// The sward's reach round one copy (m): neighbouring copies'
        /// reaches add up into one connected sward.
        pub radius: f32,
        /// How much of the ground is worn bare: higher opens more and larger
        /// patches (0..1).
        pub wear: f32,
        /// How deep the columns are set into the soil (m): only their tips
        /// show.
        pub sink: f32,
        /// How high the sward swells into low mounds round the larger
        /// copies (m; never more than `sink`, so no column leaves the soil).
        pub mound: f32,
        /// The worn patches' size (m).
        pub patch: f32,
    }

    impl Default for Lay {
        fn default() -> Self {
            Self { radius: 0.6, wear: 0.75, sink: 0.14, mound: 0.07, patch: 0.3 }
        }
    }

    /// Whether the sward grows over cell (`i`, `j`) and how far its columns
    /// rise there over the set depth (m, whole half-cubes, as the grass's
    /// columns grow): `None` for worn bare soil.
    pub fn sward(i: usize, j: usize, tufts: &[Instance], lay: Lay) -> Option<f32> {
        let half = SIDE * 0.5;
        let (x, z) = (-half + (i as f32 + 0.5) * CUBE, -half + (j as f32 + 0.5) * CUBE);
        let r = lay.radius.max(0.05);
        let (mut field, mut lift) = (0.0_f32, 0.0_f32);
        let lo = tufts.iter().map(|t| t.scale).fold(1.0_f32, f32::min);
        for t in tufts {
            let d = ((x - t.position[0]).powi(2) + (z - t.position[2]).powi(2)).sqrt() / r;
            if d < 1.0 {
                let w = 1.0 - d * d;
                field += w * w;
                // The larger copies swell into a low mound.
                let big = ((t.scale - lo) / (1.0 - lo).max(1e-3)).clamp(0.0, 1.0);
                lift = lift.max(big * (1.0 - d / 0.55).clamp(0.0, 1.0));
            }
        }
        // Worn openings of every size: the field swelled and shrunk over a
        // metre, broken into patches a hand to a stride across.
        // Worn patches about `patch` across, many over the patch, opening
        // where the copies' sward is thin and closing where it is thick.
        let swell = 0.75 + 0.5 * noise::value2(x * 0.9 + 3.1, z * 0.9 - 1.7, 0x7475_7267);
        let thick = (field * swell / 1.5).clamp(0.0, 1.0);
        let fr = 1.0 / lay.patch.max(0.05);
        let worn = noise::value2(x * fr - 5.3, z * fr + 2.9, 0x7475_7269) * 0.75 + noise::value2(x * fr * 2.7 + 1.3, z * fr * 2.7 - 7.1, 0x7475_726a) * 0.25;
        let open = 1.0 - lay.wear.clamp(0.0, 1.0) * (0.75 - 0.45 * thick);
        if field <= 0.0 || worn > open {
            return None;
        }
        let step = CUBE * 0.5;
        // A ragged edge: a step lower at the sward's margin.
        let edge = if worn > open - 0.05 { -step } else { 0.0 };
        // Low swells over a stride, and the mounds.
        let swells = ((noise::value2(x * 2.2 - 7.3, z * 2.2 + 2.9, 0x7475_7268) - 0.5) * 2.4).round() * step;
        let mound = (lift * lay.mound.clamp(0.0, lay.sink.max(0.0)) / step).round() * step;
        Some(edge + swells + mound)
    }

    /// The grass's ground over the patch as a height grid for evani-grass
    /// (`n` x `n` samples over the patch's square, row by row from the -x,
    /// -z corner, x fastest; world y, m): every sample the height its cell's
    /// columns stand at, so a column (which stands in the middle of its cell)
    /// rises from its own cell's soil, set `sink` into it and lifted by the
    /// sward's swells; under the floor ([`BURY`]) where the soil is bare.
    /// `tops` from [`tops`].
    pub fn grass_ground(tops: &[f32], n: usize, lay: Lay) -> Vec<f32> {
        let tufts = tufts(lay.radius);
        let cells: Vec<f32> = (0..CELLS * CELLS)
            .map(|k| {
                let (i, j) = (k % CELLS, k / CELLS);
                match sward(i, j, &tufts, lay) {
                    // Never over the soil's top: a column stands in it.
                    Some(up) => {
                        let top = tops.get(k).copied().unwrap_or(0.0);
                        (top - lay.sink + up).min(top)
                    }
                    None => BURY,
                }
            })
            .collect();
        let n = n.clamp(2, 129);
        let mut out = Vec::with_capacity(n * n);
        for r in 0..n {
            for c in 0..n {
                let u = c as f32 / (n - 1) as f32 * CELLS as f32;
                let v = r as f32 / (n - 1) as f32 * CELLS as f32;
                let (i, j) = ((u.floor() as usize).min(CELLS - 1), (v.floor() as usize).min(CELLS - 1));
                out.push(cells.get(j * CELLS + i).copied().unwrap_or(BURY));
            }
        }
        out
    }

    /// The worn bare openings in the sward: each one's size in cells (four
    /// cells or more; the tiny gaps left out), largest first.
    pub fn openings(lay: Lay) -> Vec<usize> {
        let tufts = tufts(lay.radius);
        let bare: Vec<bool> = (0..CELLS * CELLS).map(|k| sward(k % CELLS, k / CELLS, &tufts, lay).is_none()).collect();
        let mut seen = vec![false; bare.len()];
        let mut sizes = Vec::new();
        for start in 0..bare.len() {
            if !bare[start] || seen[start] {
                continue;
            }
            let (mut stack, mut n) = (vec![start], 0);
            seen[start] = true;
            while let Some(k) = stack.pop() {
                n += 1;
                let (i, j) = (k % CELLS, k / CELLS);
                let next = [(i > 0).then(|| k - 1), (i + 1 < CELLS).then(|| k + 1), (j > 0).then(|| k - CELLS), (j + 1 < CELLS).then(|| k + CELLS)];
                for m in next.into_iter().flatten() {
                    if bare[m] && !seen[m] {
                        seen[m] = true;
                        stack.push(m);
                    }
                }
            }
            if n >= 4 {
                sizes.push(n);
            }
        }
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        sizes
    }

    /// The share of the patch's cells the sward covers.
    pub fn cover(lay: Lay) -> f32 {
        let tufts = tufts(lay.radius);
        let n = (0..CELLS * CELLS).filter(|k| sward(k % CELLS, k / CELLS, &tufts, lay).is_some()).count();
        n as f32 / (CELLS * CELLS) as f32
    }
}

/// Turf in the photoreal style.
pub mod photoreal {
    use evani_procedural::compose::{Instance, Options, assemble};
    use evani_procedural::geo::{self, MeshBuilder, smooth_normals};
    use evani_procedural::{Output, Part, noise};

    /// The patch's side (m) by default.
    pub const SIDE: f32 = 2.7;
    /// Grid cells along each side of the slab's top: 1.7 cm each at the
    /// default side.
    pub const CELLS: usize = 160;
    /// Rows down each cut side.
    pub const ROWS: usize = 4;
    /// How high the slab's top stands over the floor at the sward's base
    /// (m) by default.
    pub const DEPTH: f32 = 0.045;
    /// The composer's seed for the grass's copies.
    pub const SCATTER_SEED: u32 = 88;
    /// The slab's own noise seed.
    pub const SEED: u32 = 0x7475_7266;
    /// Where the grass is set outside the sward (m below the floor): under
    /// the slab and the floor, never seen, and the grass module's flat
    /// carpet (drawn at a patch's lowest point) with it.
    pub const BURY: f32 = -1.0;
    /// How far under the soil's top the blades' feet stand (m): rooted in
    /// it, never floating.
    pub const ROOT: f32 = 0.004;
    /// How much wider than the patch the composer's field is: the turf goes
    /// on past the cut, so copies just outside it reach in.
    pub const FIELD: f32 = 3.0;

    /// How the grass is laid over the soil.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Lay {
        /// The patch's side (m).
        pub side: f32,
        /// How high the slab's top stands over the floor at the sward's
        /// base (m): its cut sides.
        pub depth: f32,
        /// The sward's reach round one copy (m): neighbouring copies'
        /// reaches add up into one connected sward.
        pub radius: f32,
        /// How much of the ground is worn bare: higher opens more and larger
        /// patches (0..1).
        pub wear: f32,
        /// The worn patches' size (m).
        pub patch: f32,
        /// How far a worn patch lies under the sward's base (m).
        pub hollow: f32,
        /// How high the sward swells into a hummock round a larger copy (m).
        pub mound: f32,
        /// The low swells of the whole patch (m, up and down).
        pub swell: f32,
    }

    impl Default for Lay {
        fn default() -> Self {
            Self { side: SIDE, depth: DEPTH, radius: 0.5, wear: 0.5, patch: 0.25, hollow: 0.011, mound: 0.063, swell: 0.016 }
        }
    }

    /// The short grass's copies the composer lays (its link's density and
    /// scale) over the field round the patch, relative to the patch's centre:
    /// those whose sward reaches a patch `side` across (`reach` m past its
    /// edge).
    pub fn tufts(side: f32, reach: f32) -> Vec<Instance> {
        let patch = side.max(0.1);
        let side = patch * FIELD;
        let ground = geo::height_grid([side, side], 32, |_, _| 0.0);
        let opts = Options { seed: SCATTER_SEED, water_level: None, max_instances: 4096 };
        let a = assemble(&crate::blocks_table::GRAPH, super::MIX, Output::Mesh(ground), &mut |_| None, &opts);
        let edge = patch * 0.5 + reach.max(0.0);
        a.instances.into_iter().filter(|i| i.block == super::GRASS && i.position[0].abs() < edge && i.position[2].abs() < edge).collect()
    }

    /// The turf at plan point (x, z): how worn bare it is (0 sward, 1 bare
    /// soil; the sward grows where it is under a half) and the soil's top
    /// there (m over the floor).
    pub fn at(x: f32, z: f32, tufts: &[Instance], lay: Lay) -> (f32, f32) {
        let r = lay.radius.max(0.05);
        let (mut field, mut hump) = (0.0_f32, 0.0_f32);
        for t in tufts {
            let d2 = ((x - t.position[0]).powi(2) + (z - t.position[2]).powi(2)) / (r * r);
            if d2 < 1.0 {
                let w = 1.0 - d2;
                field += w * w;
            }
            // A hummock round the larger copies, half the sward's reach.
            let big = ((t.scale - 0.8) / 0.2).clamp(0.0, 1.0);
            let h2 = d2 * 4.0;
            if h2 < 1.0 {
                let w = 1.0 - h2;
                hump += big * w * w;
            }
        }
        // Worn openings: where the copies' sward is thin, in patches about
        // `patch` across, their edges ragged at a few centimetres.
        let swell = 0.75 + 0.5 * noise::value2(x * 0.9 + 3.1, z * 0.9 - 1.7, SEED);
        let thick = (field * swell / 1.5).clamp(0.0, 1.0);
        let fr = 1.0 / lay.patch.max(0.05);
        let worn = noise::value2(x * fr - 5.3, z * fr + 2.9, SEED ^ 1) * 0.72
            + noise::value2(x * fr * 2.7 + 1.3, z * fr * 2.7 - 7.1, SEED ^ 2) * 0.2
            + noise::value2(x * 28.0, z * 28.0, SEED ^ 3) * 0.08;
        // Where no copy reaches the sward is thinnest and wears most easily,
        // but it still only opens in the worn patches (never a straight bare
        // strip along the cut where the copies happened to fall short).
        let open = 1.0 - lay.wear.clamp(0.0, 1.0) * (0.75 - 0.45 * thick);
        let bare = noise::smoothstep(open - 0.035, open + 0.035, worn);
        // The ground: low swells over the patch, the sward's hummocks, and a
        // worn patch a little lower with a crumbled floor.
        let swells = lay.swell * noise::fbm(x * 1.3 + 0.7, z * 1.3 - 2.2, SEED ^ 4, 3, 2.0, 0.5);
        let mound = lay.mound * hump.min(1.2) / 1.2;
        let crumbs = 0.0025 * noise::fbm(x * 22.0, z * 22.0, SEED ^ 5, 2, 2.1, 0.5);
        let top = lay.depth + swells + (1.0 - bare) * mound - bare * (lay.hollow - crumbs);
        (bare, top.max(0.008))
    }

    /// The soil laid: a square slab of the folded loam, `SIDE` across, its
    /// centre over the origin, standing on the floor (y = 0) with its top
    /// shaped by [`at`] and its four cut sides crumbled a little.
    pub fn soil(lay: Lay) -> Vec<Part> {
        let tufts = tufts(lay.side, lay.radius);
        let side = lay.side.max(0.1);
        let n = CELLS;
        let row = n + 1;
        let half = side * 0.5;
        let pos = |k: usize| -half + side * k as f32 / n as f32;
        let mut tops = vec![0.0_f32; row * row];
        for j in 0..row {
            for i in 0..row {
                tops[j * row + i] = at(pos(i), pos(j), &tufts, lay).1;
            }
        }
        // The top.
        let mut b = MeshBuilder::new();
        for j in 0..row {
            for i in 0..row {
                b.vertex([pos(i), tops[j * row + i], pos(j)], [0.0, 1.0, 0.0]);
            }
        }
        for j in 0..n {
            for i in 0..n {
                let a = (j * row + i) as u32;
                let r = row as u32;
                b.quad(a, a + r, a + r + 1, a + 1);
            }
        }
        let mut top = b.finish();
        smooth_normals(&mut top);
        // The cut sides: from the top's edge down to the floor, each row
        // pushed in or out a few millimetres (crumbs and roots in the cut).
        let mut s = MeshBuilder::new();
        let outs: [[f32; 3]; 4] = [[0.0, 0.0, -1.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
        for (side, out) in outs.iter().enumerate() {
            let first = s.mesh.vertices.len() as u32;
            for k in 0..row {
                let (i, j) = match side {
                    0 => (k, 0),
                    1 => (k, n),
                    2 => (0, k),
                    _ => (n, k),
                };
                let (x, z) = (pos(i), pos(j));
                let y0 = tops[j * row + i];
                for r in 0..=ROWS {
                    let t = r as f32 / ROWS as f32;
                    let y = y0 * (1.0 - t);
                    // The top row stays on the top's edge; the rest crumble.
                    let push = if r == 0 { 0.0 } else { 0.003 * noise::fbm(x * 31.0 + z * 31.0, y * 90.0, SEED ^ 6, 2, 2.0, 0.5) };
                    s.vertex([x + out[0] * push, y, z + out[2] * push], *out);
                }
            }
            let col = (ROWS + 1) as u32;
            for k in 0..n as u32 {
                for r in 0..ROWS as u32 {
                    let a = first + k * col + r;
                    let c = first + (k + 1) * col + r;
                    // Counter-clockwise seen from outside: a quad whose
                    // turn faces in is laid the other way round.
                    let v = |i: u32| s.mesh.vertices.get(i as usize).map_or([0.0; 3], |p| [p[0], p[1], p[2]]);
                    let (pa, pb, pc) = (v(a), v(a + 1), v(c + 1));
                    let (e1, e2) = ([pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]], [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]]);
                    let turn = [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]];
                    if turn[0] * out[0] + turn[2] * out[2] >= 0.0 {
                        s.quad(a, a + 1, c + 1, c);
                    } else {
                        s.quad(a, c, c + 1, a + 1);
                    }
                }
            }
        }
        let mut sides = s.finish();
        smooth_normals(&mut sides);
        let paint = crate::linked::surface(super::SOIL, super::PHOTOREAL).unwrap_or_else(crate::soil::ground);
        let mut mesh = top;
        let base = mesh.vertices.len() as u32;
        mesh.vertices.extend(sides.vertices);
        mesh.indices.extend(sides.indices.iter().map(|i| i + base));
        vec![Part::surfaced(mesh, paint)]
    }

    /// The grass's ground over the patch as a height grid for evani-grass
    /// (`n` x `n` samples over the patch's square, row by row from the -x,
    /// -z corner, x fastest; world y, m): the soil's top, the blades' feet
    /// [`ROOT`] into it, where the sward grows; under the floor ([`BURY`])
    /// where the soil is worn bare.
    pub fn grass_ground(n: usize, lay: Lay) -> Vec<f32> {
        let tufts = tufts(lay.side, lay.radius);
        let side = lay.side.max(0.1);
        let n = n.clamp(2, 129);
        let half = side * 0.5;
        let mut out = Vec::with_capacity(n * n);
        for r in 0..n {
            for c in 0..n {
                let x = -half + side * c as f32 / (n - 1) as f32;
                let z = -half + side * r as f32 / (n - 1) as f32;
                let (bare, top) = at(x, z, &tufts, lay);
                out.push(if bare < 0.5 { top - ROOT } else { BURY });
            }
        }
        out
    }

    /// The share of the patch the sward covers, on an `n` x `n` grid.
    pub fn cover(lay: Lay, n: usize) -> f32 {
        let g = grass_ground(n, lay);
        g.iter().filter(|y| **y > BURY).count() as f32 / g.len().max(1) as f32
    }

    /// The worn bare openings in the sward on an `n` x `n` grid: each one's
    /// size in samples (four or more; the tiny gaps left out), largest
    /// first.
    pub fn openings(lay: Lay, n: usize) -> Vec<usize> {
        let g = grass_ground(n, lay);
        let n = (g.len() as f32).sqrt() as usize;
        let bare: Vec<bool> = g.iter().map(|y| *y <= BURY).collect();
        let mut seen = vec![false; bare.len()];
        let mut sizes = Vec::new();
        for start in 0..bare.len() {
            if !bare[start] || seen[start] {
                continue;
            }
            let (mut stack, mut count) = (vec![start], 0);
            seen[start] = true;
            while let Some(k) = stack.pop() {
                count += 1;
                let (i, j) = (k % n, k / n);
                let next = [(i > 0).then(|| k - 1), (i + 1 < n).then(|| k + 1), (j > 0).then(|| k - n), (j + 1 < n).then(|| k + n)];
                for m in next.into_iter().flatten() {
                    if bare[m] && !seen[m] {
                        seen[m] = true;
                        stack.push(m);
                    }
                }
            }
            if count >= 4 {
                sizes.push(count);
            }
        }
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        sizes
    }
}

#[cfg(test)]
mod voxel_tests {
    use super::voxel::*;

    /// The soil is the loam's own block on the grass's grid, standing so the
    /// set depth of its cut shows over the floor, under the object budget.
    #[test]
    fn turf_soil_is_the_loam_block_on_the_grass_grid() {
        let parts = soil(DEPTH);
        let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        let whole: u32 = crate::soil::voxel::block(CELLS, CUBE, SEED).iter().map(|p| p.mesh.triangles()).sum();
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in &parts {
            for i in &p.mesh.indices {
                let v = p.mesh.vertices[*i as usize];
                lo = [lo[0].min(v[0]), lo[1].min(v[1]), lo[2].min(v[2])];
                hi = [hi[0].max(v[0]), hi[1].max(v[1]), hi[2].max(v[2])];
            }
        }
        println!("turf-soil triangles={tris} of {whole} bbox {lo:?} {hi:?}");
        assert!(tris > 5_000 && tris < whole && tris <= 100_000, "{tris}");
        assert!(lo[1] >= -1e-3, "nothing drawn under the floor: {lo:?}");
        assert!((hi[0] - lo[0] - SIDE).abs() < 0.1 && (hi[2] - lo[2] - SIDE).abs() < 0.1, "{lo:?} {hi:?}");
        assert!(hi[1] > DEPTH as f32 * CUBE && hi[1] < (DEPTH + 5) as f32 * CUBE, "{hi:?}");
        assert_eq!(super::parts(Some(super::VOXEL)).map(|p| p.len()).ok(), Some(parts.len()));
        assert!(super::parts(Some("WK01")).is_err());
    }

    /// The top is found over every cell, at a whole cube, near the set depth.
    #[test]
    fn turf_tops_are_the_soil_cubes_tops() {
        let t = tops(&soil(DEPTH));
        assert_eq!(t.len(), CELLS * CELLS);
        let level = DEPTH as f32 * CUBE;
        for (k, y) in t.iter().enumerate() {
            // The outer ring is the cut's rim: crumbled, and notched where
            // the side's joins run up to it.
            let rim = k % CELLS == 0 || k / CELLS == 0 || k % CELLS == CELLS - 1 || k / CELLS == CELLS - 1;
            let low = if rim { 0.0 } else { level - 4.0 * CUBE };
            assert!(*y > low && *y < level + 4.0 * CUBE, "cell {k}: {y}");
        }
        let mean = t.iter().sum::<f32>() / t.len() as f32;
        assert!((mean - level).abs() < 1.5 * CUBE, "{mean}");
    }

    /// The composer lays the grass's copies from the mix's own link, and the
    /// sward covers most of the soil with worn bare patches.
    #[test]
    fn turf_sward_covers_most_and_leaves_bare_patches() {
        let tufts = tufts(0.0);
        let want = 4.0 * SIDE * SIDE;
        assert!((tufts.len() as f32 - want).abs() < want * 0.3 + 2.0, "{} copies for {want}", tufts.len());
        let c = cover(Lay::default());
        println!("turf-cover {c:.3} copies {}", tufts.len());
        println!("turf-openings {:?}", openings(Lay::default()));
        assert!((0.45..0.97).contains(&c), "cover {c}");
        let g = grass_ground(&tops(&soil(DEPTH)), 129, Lay::default());
        assert_eq!(g.len(), 129 * 129);
        assert!(g.iter().any(|y| *y == BURY) && g.iter().any(|y| *y > 0.0));
    }
}

#[cfg(test)]
mod photoreal_tests {
    use super::photoreal::*;

    /// The soil is one slab in the folded loam's paint, the patch's size,
    /// standing on the floor, under the object budget.
    #[test]
    fn turf_soil_is_a_loam_slab_under_the_budget() {
        let parts = soil(Lay::default());
        assert_eq!(parts.len(), 1);
        assert!(parts[0].surface.is_some(), "the loam's own paint");
        let tris: u32 = parts.iter().map(|p| p.mesh.triangles()).sum();
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in &parts {
            for v in &p.mesh.vertices {
                lo = [lo[0].min(v[0]), lo[1].min(v[1]), lo[2].min(v[2])];
                hi = [hi[0].max(v[0]), hi[1].max(v[1]), hi[2].max(v[2])];
            }
        }
        println!("turf-soil triangles={tris} bbox {lo:?} {hi:?}");
        assert!(tris > 40_000 && tris <= 100_000, "{tris}");
        assert!(lo[1] >= -1e-4, "nothing under the floor: {lo:?}");
        assert!((hi[0] - lo[0] - SIDE).abs() < 0.02 && (hi[2] - lo[2] - SIDE).abs() < 0.02, "{lo:?} {hi:?}");
        assert!(hi[1] > DEPTH && hi[1] < DEPTH + 0.15, "{hi:?}");
        assert_eq!(super::parts(None).map(|p| p.len()).ok(), Some(1));
        assert_eq!(super::parts(Some(super::PHOTOREAL)).map(|p| p.len()).ok(), Some(1));
        assert!(super::parts(Some("WK01")).is_err());
    }

    /// The composer lays the grass's copies from the mix's own link, and the
    /// sward covers most of the soil with several worn bare patches.
    #[test]
    fn turf_sward_covers_most_and_leaves_bare_patches() {
        let tufts = tufts(SIDE, 0.0);
        let want = 4.0 * SIDE * SIDE;
        assert!((tufts.len() as f32 - want).abs() < want * 0.4 + 2.0, "{} copies for {want}", tufts.len());
        let c = cover(Lay::default(), 129);
        let o = openings(Lay::default(), 129);
        println!("turf-cover {c:.3} copies {} openings {:?}", tufts.len(), o);
        assert!((0.7..0.95).contains(&c), "cover {c}");
        assert!(o.len() >= 3, "{o:?}");
    }

    /// The grass stands in the soil's top where the sward grows (never
    /// floating) and is buried where the soil is bare.
    #[test]
    fn turf_grass_stands_on_the_soil() {
        let lay = Lay::default();
        let g = grass_ground(129, lay);
        assert_eq!(g.len(), 129 * 129);
        let t = tufts(lay.side, lay.radius);
        for (k, y) in g.iter().enumerate().step_by(37) {
            if *y > BURY {
                let x = -SIDE * 0.5 + SIDE * (k % 129) as f32 / 128.0;
                let z = -SIDE * 0.5 + SIDE * (k / 129) as f32 / 128.0;
                let (_, top) = at(x, z, &t, lay);
                assert!((top - ROOT - y).abs() < 1e-5, "{k}: {y} vs {top}");
            }
        }
        assert!(g.iter().any(|y| *y == BURY) && g.iter().any(|y| *y > 0.0));
    }
}
