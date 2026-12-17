//! Voxel blocks (the library's `voxel` category; docs/VOXEL_STYLE.md "Voxel
//! blocks as Evani.commons items"): each block is one file
//! `src/voxel_block_<name>.rs` holding a `const` [`evani_voxel::Block`]
//! and two `// evani-block` lines,
//!
//! ```text
//! // evani-block mod: feature = "voxel-block-<name>"
//! // evani-block voxel: voxel_block_<name>::BLOCK
//! ```
//!
//! which build.rs turns into its module and an entry of
//! [`crate::VOXEL_BLOCKS`]; [`register`] adds each as an asset drawing the
//! block's painted shell ([`evani_voxel::mesh::shell`]). A block's file is
//! plain data, so a Commons round that adds one changes one `.rs` file, two
//! `Cargo.toml` feature lines and its `catalog/procedural/library.json`
//! entry, and nothing else.
//!
//! Built to a default seed, re-seedable: at the registry's default seed the
//! block is built to its own `seed` (for a Satoshi's Deep block, the game's
//! kind id: the game's texels exactly); any other seed is a new variation
//! ([`evani_procedural::seed`]).

use evani_procedural::{AssetInfo, DEFAULT_SEED, Output, ParamSpec as P, Part, ProcAsset, Registry, Values, geo::Mesh, seed};
use evani_voxel::{Block, Size, block::CATEGORY, block::STYLE, mesh};

/// The most blocks along a side of the shown box.
pub const MAX_BLOCKS: f32 = 32.0;

/// The params of a block of each size: how many blocks across (x and z)
/// and how many high. By default the box is about a metre: one Large block,
/// 4 Medium, 16 Fine or 32 Tiny along each side.
const PARAMS_L: [P; 2] = [
    P::num("across", 1.0, 1.0, 8.0).step(1.0).describe("Blocks along x and z"),
    P::num("high", 1.0, 1.0, 8.0).step(1.0).describe("Blocks high"),
];
const PARAMS_M: [P; 2] = [
    P::num("across", 4.0, 1.0, MAX_BLOCKS).step(1.0).describe("Blocks along x and z"),
    P::num("high", 4.0, 1.0, MAX_BLOCKS).step(1.0).describe("Blocks high"),
];
const PARAMS_F: [P; 2] = [
    P::num("across", 16.0, 1.0, MAX_BLOCKS).step(1.0).describe("Blocks along x and z"),
    P::num("high", 16.0, 1.0, MAX_BLOCKS).step(1.0).describe("Blocks high"),
];
const PARAMS_T: [P; 2] = [
    P::num("across", 32.0, 1.0, MAX_BLOCKS).step(1.0).describe("Blocks along x and z"),
    P::num("high", 32.0, 1.0, MAX_BLOCKS).step(1.0).describe("Blocks high"),
];

/// A voxel block as a library asset.
pub struct VoxelAsset {
    pub info: AssetInfo,
    pub block: &'static Block,
}

impl VoxelAsset {
    pub const fn new(block: &'static Block) -> Self {
        Self { info: AssetInfo::cpu(CATEGORY, block.id, block.name), block }
    }
}

/// The seed a block is built to for the registry's `seed`: its own at the
/// default, a mixed one otherwise.
pub fn block_seed(block: &Block, seed: u32) -> u32 {
    seed::scoped(seed, DEFAULT_SEED, || seed::shifted(block.seed))
}

/// The painted shell of `across` x `high` x `across` blocks, built to the
/// block's seed for `seed`: one part per tone of the ramp, glowing parts in
/// the look's `glow` material.
pub fn parts(block: &Block, across: u32, high: u32, seed: u32) -> Vec<Part> {
    mesh::shell(block, [across, high, across], block_seed(block, seed))
        .into_iter()
        .map(|p| {
            let part = Part::new(Mesh { vertices: p.quads.vertices, indices: p.quads.indices }, p.rgb);
            if p.glow { part.material("glow") } else { part }
        })
        .collect()
}

impl ProcAsset for VoxelAsset {
    fn info(&self) -> &AssetInfo {
        &self.info
    }

    fn params(&self) -> &[P] {
        match self.block.size {
            Size::Large => &PARAMS_L,
            Size::Medium => &PARAMS_M,
            Size::Fine => &PARAMS_F,
            Size::Tiny => &PARAMS_T,
        }
    }

    fn styles(&self) -> &[&'static str] {
        &[STYLE]
    }

    fn generate(&self, values: &Values, seed: u64, _style: &str) -> Output {
        let n = |k: &str| values.f(k).round().clamp(1.0, MAX_BLOCKS) as u32;
        Output::Parts(parts(self.block, n("across"), n("high"), seed as u32))
    }
}

/// Add every voxel block compiled into this build.
pub fn register(r: &mut Registry) {
    for b in crate::VOXEL_BLOCKS {
        r.add(Box::new(VoxelAsset::new(b)));
    }
}

/// What a voxel block's file may hold so its Commons package passes the
/// strict package rules: no `include*`, `env!`, `macro_rules`, `unsafe`,
/// `extern`, block comments or `stripped!()`. `None`: it passes; else the
/// line (from 1) and the word.
pub fn package_problem(text: &str) -> Option<(usize, &'static str)> {
    const BANNED: [&str; 7] = ["include", "env!", "macro_rules", "unsafe", "extern", "/*", "stripped!"];
    text.lines().enumerate().find_map(|(i, l)| BANNED.iter().find(|w| l.contains(*w)).map(|w| (i + 1, *w)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use evani_core::params::ParamRegistry;
    use evani_voxel::palette::{self, Bands};

    fn src() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
    }

    /// Every voxel block compiled in keeps the voxel standard (P1 to P5,
    /// its key and id, its light and glow) and is a registered asset of
    /// the `voxel` category, native in the Voxel style.
    #[test]
    fn every_voxel_block_keeps_the_voxel_standard() {
        assert!(!crate::VOXEL_BLOCKS.is_empty());
        let r = crate::registry();
        for b in crate::VOXEL_BLOCKS {
            let f = b.findings(&Bands::STANDARD);
            assert!(f.is_empty(), "{}: {f:#?}", b.key);
            let a = r.get(b.key).unwrap_or_else(|| panic!("{} is registered", b.key));
            assert_eq!((a.info().category, a.styles()), (CATEGORY, &[STYLE][..]));
            // Whole cubes of its size, unscaled, one block and a box of them.
            for cubes in [[1, 1, 1], [3, 2, 1]] {
                assert_eq!(mesh::grid_problem(&mesh::shell(b, cubes, b.seed), b.size), None, "{} {cubes:?}", b.key);
            }
        }
    }

    /// Built to a default seed, re-seedable: at the registry's default seed
    /// a block is its own seed's build; another seed is another variation,
    /// the same every time.
    #[test]
    fn a_voxel_block_is_built_to_its_seed_and_re_seeds() {
        for b in crate::VOXEL_BLOCKS {
            assert_eq!(block_seed(b, DEFAULT_SEED), b.seed, "{}", b.key);
            let own = mesh::shell(b, [1, 1, 1], b.seed);
            let at_default = parts(b, 1, 1, DEFAULT_SEED);
            assert_eq!(own.len(), at_default.len(), "{}", b.key);
            assert!(own.iter().zip(&at_default).all(|(p, q)| p.quads.vertices == q.mesh.vertices && p.rgb == [q.color[0], q.color[1], q.color[2]]));
            assert_eq!(parts(b, 1, 1, 7), parts(b, 1, 1, 7));
            assert_ne!(parts(b, 1, 1, 7), at_default, "{}: another seed, another variation", b.key);
        }
    }

    /// Through the registry: a box of about a metre standing on the ground,
    /// within the object budget, and its params change it.
    #[test]
    fn a_voxel_block_generates_through_the_registry() {
        let r = crate::registry();
        let mut reg = ParamRegistry::default();
        r.register_params(&mut reg).unwrap();
        for b in crate::VOXEL_BLOCKS {
            let g = r.generate(&reg, b.key, STYLE).unwrap();
            assert_eq!(g.style, STYLE);
            let (lo, hi) = g.output.bounds().unwrap();
            assert!(lo[1].abs() < 1e-5 && (hi[1] - 1.0).abs() < 1e-3 && (hi[0] - lo[0] - 1.0).abs() < 1e-3, "{}: {lo:?} {hi:?}", b.key);
            assert!(g.output.is_valid() && g.output.triangles() < 100_000, "{}: {} triangles", b.key, g.output.triangles());
            let wide = parts(b, 2, 1, DEFAULT_SEED);
            let tris: u32 = wide.iter().map(|p| p.mesh.triangles()).sum();
            assert!(tris > g.output.triangles(), "{}: two across is more", b.key);
        }
    }

    /// P8: a face's variation moves along the ramp, hue too: its darkest and
    /// lightest tones differ by at least 3 degrees of hue (a warning rule;
    /// held here for the blocks the library ships).
    #[test]
    fn a_voxel_blocks_face_varies_in_hue_along_its_ramp() {
        for b in crate::VOXEL_BLOCKS.iter().filter(|b| b.glow == 0.0) {
            let ps = mesh::shell(b, [1, 1, 1], b.seed);
            let hue = |t: f32| {
                let i = (t.floor() as usize).min(2);
                let (a, z) = (palette::hsv(palette::rgb(b.ramp[i])), palette::hsv(palette::rgb(b.ramp[i + 1])));
                a[0] + palette::warmer(a[0], z[0]).abs() * f64::from(t - i as f32)
            };
            let (lo, hi) = (ps.first().map_or(0.0, |p| p.t), ps.last().map_or(0.0, |p| p.t));
            assert!((hue(hi) - hue(lo)).abs() >= 3.0, "{}: tones {lo} to {hi}", b.key);
        }
    }

    /// Every voxel block's file is a Commons package's whole code: its two
    /// header lines name its own feature and const, and it holds nothing the
    /// strict package rules refuse.
    #[test]
    fn every_voxel_block_file_passes_the_package_rules() {
        let mut n = 0;
        for e in std::fs::read_dir(src()).unwrap() {
            let p = e.unwrap().path();
            let Some(name) = p.file_stem().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix("voxel_block_")) else { continue };
            let text = std::fs::read_to_string(&p).unwrap();
            let feature = format!("voxel-block-{}", name.replace('_', "-"));
            let mut lines = text.lines();
            assert_eq!(lines.next(), Some(format!("// evani-block mod: feature = \"{feature}\"").as_str()), "{}", p.display());
            assert_eq!(lines.next(), Some(format!("// evani-block voxel: voxel_block_{name}::BLOCK").as_str()), "{}", p.display());
            assert_eq!(package_problem(&text), None, "{}", p.display());
            // A plain block record of one of the four sizes, never scaled (the pack's `voxel-size`).
            assert_eq!(evani_voxel::record::file_problem(&text), None, "{}", p.display());
            assert!(text.contains(&format!("key: \"{feature}\"")), "{}: its key is its feature", p.display());
            n += 1;
        }
        assert!(n >= crate::VOXEL_BLOCKS.len());
        assert_eq!(package_problem("let a = 1;\n/* no */"), Some((2, "/*")));
        assert_eq!(package_problem("const X: &str = include_str!(\"x\");"), Some((1, "include")));
    }
}
