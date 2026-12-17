//! The voxel registry (docs/VOXEL_STYLE.md "The voxel registry"; the owner,
//! 2026-12-10): `catalog/voxel-registry.json` lists every voxel block id
//! (`voxel-block-<name>`) and every Voxel palette material id. `cargo xtask
//! check` refuses an unlisted one in the library, its block files or the
//! palette ([`problems`]), and `cargo xtask commons pack` refuses a round of
//! one (`voxel-unregistered`, tools/xtask/src/commons_voxel.rs). New ids come
//! only through Evani.App's `block.needed` call (`cargo xtask commons
//! block-needed`); a round can't change the registry.

use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::Path;

/// The registry, from the engine root.
pub const REGISTRY: &str = "catalog/voxel-registry.json";
pub const FORMAT: &str = "evani-voxel-registry/1";
/// Where the library's voxel block files live.
pub const BLOCK_DIR: &str = "crates/evani-procedural-lib/src/";
/// The Voxel palette.
pub const PALETTE: &str = "catalog/materials/voxel_palette.json";
/// The procedural library's catalogue.
pub const LIBRARY: &str = "catalog/procedural/library.json";
/// How an id may have come into the registry.
pub const VIA: [&str; 2] = ["seed", "block.needed"];

/// The registered ids.
#[derive(Debug, Default)]
pub struct Registry {
    pub blocks: BTreeSet<String>,
    pub materials: BTreeSet<String>,
}

/// Read the registry: the ids and the file as it is. `Err`: why it can't be used.
pub fn load(root: &Path) -> Result<(Registry, Value), String> {
    let p = root.join(REGISTRY);
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{REGISTRY} can't be read: {e}"))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("{REGISTRY} is not JSON: {e}"))?;
    if v["format"] != json!(FORMAT) {
        return Err(format!("{REGISTRY} is not an {FORMAT} file"));
    }
    let mut r = Registry::default();
    for (list, field, set) in [("blocks", "key", &mut r.blocks), ("materials", "id", &mut r.materials)] {
        for e in v[list].as_array().ok_or(format!("{REGISTRY} has no `{list}` list"))? {
            let id = e[field].as_str().ok_or(format!("{REGISTRY}: an entry of `{list}` has no `{field}`"))?;
            let via = e["via"].as_str().unwrap_or("");
            if !VIA.contains(&via) {
                return Err(format!("{REGISTRY}: `{id}` came in by `{via}`; an id comes in only as the seed list or through block.needed"));
            }
            if !set.insert(id.to_string()) {
                return Err(format!("{REGISTRY}: `{id}` is listed twice in `{list}`"));
            }
        }
    }
    Ok((r, v))
}

/// A voxel block's key from its file path (`.../voxel_block_deep_stone.rs`
/// to `voxel-block-deep-stone`); `None` for any other file.
pub fn key_of_file(path: &str) -> Option<String> {
    let name = path.strip_prefix(BLOCK_DIR)?.strip_suffix(".rs")?;
    name.starts_with("voxel_block_").then(|| name.replace('_', "-"))
}

/// Every voxel block and palette material the engine holds, against the
/// registry: one line per id that isn't listed, or per block file that is not
/// a plain record of one of the four sizes. Empty: all kept. A folder with no
/// registry (a game outside the engine) has nothing to check.
pub fn problems(root: &Path) -> Vec<String> {
    if !root.join(REGISTRY).is_file() {
        return Vec::new();
    }
    let (reg, _) = match load(root) {
        Ok(r) => r,
        Err(e) => return vec![e],
    };
    let mut out = Vec::new();
    let read = |p: &str| std::fs::read_to_string(root.join(p)).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).unwrap_or(Value::Null);
    let new_one = "(a new one comes only through Evani.App's block.needed)";
    for m in read(PALETTE)["blocks"].as_array().into_iter().flatten() {
        let id = m["id"].as_str().unwrap_or("");
        if !reg.materials.contains(id) {
            out.push(format!("{PALETTE}: the material `{id}` is not in {REGISTRY} {new_one}"));
        }
    }
    let lib = read(LIBRARY);
    let voxel = lib["categories"].as_array().into_iter().flatten().filter(|c| c["id"] == json!(evani_voxel::block::CATEGORY));
    for e in voxel.flat_map(|c| c["assets"].as_array().into_iter().flatten()) {
        let key = e["feature"].as_str().unwrap_or("");
        if !reg.blocks.contains(key) {
            out.push(format!("{LIBRARY}: the voxel block `{key}` is not in {REGISTRY} {new_one}"));
        }
    }
    let mut files: Vec<String> = std::fs::read_dir(root.join(BLOCK_DIR)).into_iter().flatten().flatten().map(|e| format!("{BLOCK_DIR}{}", e.file_name().to_string_lossy())).filter(|p| key_of_file(p).is_some()).collect();
    files.sort();
    for f in files {
        let text = std::fs::read_to_string(root.join(&f)).unwrap_or_default();
        if let Some((line, why)) = evani_voxel::record::file_problem(&text) {
            out.push(format!("{f} line {line}: {why}"));
        }
        let key = key_of_file(&f).unwrap_or_default();
        if !reg.blocks.contains(&key) {
            out.push(format!("{f}: the voxel block `{key}` is not in {REGISTRY} {new_one}"));
        }
    }
    out
}
