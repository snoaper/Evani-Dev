//! Turf (`planned:turf`, the block tree's mix of short grass grown over dark
//! loam, with worn bare patches): a mix has no generator of its own, so it is
//! laid as an assembly of its two finished parts (docs/ASSET_STUDIO_GUIDE.md
//! "Mixes: built as an assembly"; Evani.commons column 87, the Voxel style).
//! Each part is used exactly as its best round left it:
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
//! [`voxel::soil`] is the mesh (what `commons stats` counts for `mix-turf`),
//! [`voxel::tops`] the soil's top over each cell and [`voxel::grass_ground`]
//! where the grass stands: a game hands it to evani-grass as a patch's height
//! grid (the proc-field kit's `turf` scene does).

use evani_procedural::Part;

/// The mix's Evani.commons item key.
pub const KEY: &str = "mix-turf";
/// Its block id in the tree (catalog/procedural/blocks.json).
pub const MIX: &str = "planned:turf";
/// The scattered part: its copies say where the sward grows.
pub const GRASS: &str = "vegetation-short-grass";
/// The base part: the ground.
pub const SOIL: &str = "material:ground.soil.loam";
/// The art style this build lays the mix in (Voxel, `WK08`).
pub const VOXEL: &str = "WK08";

/// The mix's parts as laid in art style `style` (`None`: the style the mix is
/// built in, Voxel): the mesh `commons stats` counts. An error names a style
/// the build has no laying for.
pub fn parts(style: Option<&str>) -> Result<Vec<Part>, String> {
    match style {
        None | Some(VOXEL) => Ok(voxel::soil(voxel::DEPTH)),
        Some(s) => Err(format!("{KEY}: this build lays turf only in the Voxel style ({VOXEL}), not {s}")),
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

#[cfg(test)]
mod tests {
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
        assert_eq!(super::parts(None).map(|p| p.len()).ok(), Some(parts.len()));
        assert!(super::parts(Some("WK24")).is_err());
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
