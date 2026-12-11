//! `cargo xtask commons stats`: a round's triangle count with no render app.
//!
//! Why (2026-11-21, the owner: "why are we doing this we run a trust system
//! we do not need to check anything in the server ? only work submitted by
//! approved Anthropic and OpenAI models are accepted"): the packer refuses a
//! round with no triangle count (the server's budgets are still checked
//! before a send), and that count came only from the server's render app
//! (examples/proc-field/apps/commons-render built with trunk and shot in a
//! browser), so every round built it. Now the count is made natively: the
//! library's example `commons_stats` (crates/evani-procedural-lib/examples)
//! runs the same `Registry::generate` the render app's field calls, at the
//! asset's default values and mesh density 1 (the High tier), and prints the
//! render app's own `evani-field-stats {json}` line. This command runs it in a
//! checkout and writes that JSON, the file `commons export --stats` reads.
//!
//!   cargo xtask commons stats --asset <key> [--style WK24] [--for-style <style id>] [--root <checkout>] --out <round<N>-stats.json>
//!
//! A composite (an asset the tree gives blocks: `catalog/procedural/blocks.json`
//! `needs`) is counted with its blocks compiled in, and its stats name them:
//! `linked: [{ block, key, version }]` and `left_out: [{ block, why }]` (the
//! clean rebuild's DESIGN 7: a composite is built from its blocks' current
//! versions, and a missing block is reported, never faked).

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const LINE: &str = "evani-field-stats ";

/// The tier a native count is of. The library's counter runs `Registry::generate`,
/// which is mesh density 1, and density 1 is the High tier's
/// (`evani_procedural::detail::Density::for_tier`), the tier Evani.commons'
/// triangle budgets are set at.
pub const COUNT_TIER: &str = "high";

/// The stats say which tier they were counted at (`tier`), so a round's count
/// and its picture can be held against each other (a round's picture records
/// the tier the engine drew it at: tools/studio/shoot-tier.mjs). A counter that
/// names its own tier keeps it.
pub fn with_tier(v: &mut Value) {
    if v.get("tier").and_then(Value::as_str).is_none_or(str::is_empty) {
        v["tier"] = Value::String(COUNT_TIER.to_string());
    }
}

/// A library asset key: lowercase letters, digits and single dashes.
pub fn key_ok(k: &str) -> bool {
    !k.is_empty() && k.len() <= 80 && k.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') && !k.starts_with('-') && !k.ends_with('-') && !k.contains("--")
}

/// The stats JSON from the counter's output: its `evani-field-stats` line,
/// with a whole `triangles` count.
pub fn parse(stdout: &str) -> Result<Value, String> {
    let line = stdout
        .lines()
        .rev()
        .find_map(|l| l.trim().strip_prefix(LINE))
        .ok_or("the counter printed no evani-field-stats line")?;
    let v: Value = serde_json::from_str(line).map_err(|e| format!("its stats line isn't JSON: {e}"))?;
    if v.get("triangles").and_then(Value::as_u64).is_none() {
        return Err("its stats line has no triangle count".into());
    }
    Ok(v)
}

/// The cargo arguments that count a leaf `asset` (in style `style`): the tests' short form.
#[cfg(test)]
pub fn cargo_args(asset: &str, style: Option<&str>) -> Vec<String> {
    cargo_args_with(asset, style, &[])
}

/// [`cargo_args`] with more of the library compiled in: a composite's blocks ([`compose_features`]).
pub fn cargo_args_with(asset: &str, style: Option<&str>, extra: &[String]) -> Vec<String> {
    let mut a: Vec<String> = ["run", "-q", "-p", "evani-procedural-lib", "--example", "commons_stats", "--features"].iter().map(|s| s.to_string()).collect();
    let mut features = vec![asset.to_string()];
    features.extend(extra.iter().cloned());
    a.push(features.join(","));
    a.push("--".into());
    a.push(asset.to_string());
    if let Some(s) = style {
        a.push(s.to_string());
    }
    a
}

// ---------- a composite's count names its blocks (DESIGN 7; docs/EVANI_COMMONS.md) ----------

const PLANNED: &str = "planned:";
const MATERIAL: &str = "material:";

/// The blocks `asset` is built from, read from the tree
/// (`catalog/procedural/blocks.json`, `needs`): a planned mix (`planned:<id>`)
/// is a grouping, so its own blocks stand in its place, and a block merged
/// into the asset (`kind` base, `join` merge) with links of its own brings
/// them along (evani_procedural::compose: the Mountains massif merged into
/// Mountain ranges lays its scree, rocks, forest and meadow there too), so
/// they follow it. In the tree's order, each once; empty for an asset that
/// links nothing.
pub fn linked_blocks(blocks: &Value, asset: &str) -> Vec<String> {
    fn walk(blocks: &Value, id: &str, depth: usize, out: &mut Vec<String>) {
        if depth > 8 {
            return;
        }
        for n in blocks["needs"][id].as_array().into_iter().flatten() {
            let Some(b) = n["block"].as_str() else { continue };
            if b.starts_with(PLANNED) {
                walk(blocks, b, depth + 1, out);
            } else if !out.iter().any(|x| x == b) {
                out.push(b.to_string());
                if n["kind"].as_str() == Some("base") && n["params"]["join"].as_str() == Some("merge") {
                    walk(blocks, b, depth + 1, out);
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(blocks, asset, 0, &mut out);
    out
}

/// A linked block's asset key: a library asset is its own; a catalogue
/// material (`material:<id>`) is its item's short key (`material-<name>`).
/// None: the material catalogue is not there or has no such row.
pub fn block_key(block: &str, materials: Option<&[u8]>) -> Option<String> {
    let Some(id) = block.strip_prefix(MATERIAL) else { return Some(block.to_string()) };
    let mats: Value = serde_json::from_slice(materials?).ok()?;
    let row = mats["rows"].as_array()?.iter().find(|r| r["id"].as_str() == Some(id))?;
    Some(format!("material-{}", crate::commons_load::name_slug(row["name"].as_str()?)))
}

/// The library features a composite's count is built with, besides its own:
/// `compose` and each linked block's feature, so the counter can assemble the
/// asset from its blocks. A block the library has no feature for is not asked
/// for (cargo would refuse the whole count); the engine then reports it left
/// out. Empty for an asset that links nothing, and for an engine from before
/// composing (no `compose` feature, or a counter that reports no blocks).
pub fn compose_features(blocks: Option<&Value>, materials: Option<&[u8]>, lib_toml: &str, counter_src: &str, asset: &str) -> Vec<String> {
    let Some(blocks) = blocks else { return Vec::new() };
    let leaves = linked_blocks(blocks, asset);
    if leaves.is_empty() || !counter_src.contains("left_out") {
        return Vec::new();
    }
    let Some(features) = lib_toml.parse::<toml::Table>().ok().and_then(|t| t.get("features").and_then(toml::Value::as_table).cloned()) else {
        return Vec::new();
    };
    if !features.contains_key("compose") {
        return Vec::new();
    }
    let mut out = vec!["compose".to_string()];
    for b in &leaves {
        if let Some(k) = block_key(b, materials).filter(|k| features.contains_key(k) && !out.contains(k)) {
            out.push(k);
        }
    }
    out
}

/// [`compose_features`] for `asset` in checkout `at`, read from its own files.
fn compose_features_at(at: &Path, asset: &str) -> Vec<String> {
    let text = |rel: &str| std::fs::read_to_string(at.join(rel)).ok();
    let blocks: Option<Value> = text("catalog/procedural/blocks.json").and_then(|t| serde_json::from_str(&t).ok());
    let mats = std::fs::read(at.join("catalog/materials/materials.json")).ok();
    let (Some(toml), Some(counter)) = (text("crates/evani-procedural-lib/Cargo.toml"), text(COUNTER)) else { return Vec::new() };
    let mut out = compose_features(blocks.as_ref(), mats.as_deref(), &toml, &counter, asset);
    let palette: Option<Value> = text("catalog/materials/wk16.json").and_then(|t| serde_json::from_str(&t).ok());
    if let (Some(blocks), Some(palette)) = (blocks.as_ref(), palette.as_ref())
        && !out.is_empty()
        && links_palette_source(blocks, palette, asset)
        && toml.contains("\nwk16-palette = [")
    {
        out.push("wk16-palette".into());
    }
    out
}

/// Does `asset` link a catalogue material the 48-material palette is made
/// from (`catalog/materials/wk16.json` `source`, e.g. `rock.limestone`)? Then
/// its count compiles the palette in, so that material answers in every style
/// with no folded paint of its own (DECISIONS.md 2026-12-07; the Concrete
/// roads column found Cliffs' limestone left out in Cinematic Realism).
pub fn links_palette_source(blocks: &Value, palette: &Value, asset: &str) -> bool {
    let sources: Vec<&str> = palette["families"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|f| f["materials"].as_array().into_iter().flatten())
        .filter_map(|m| m["source"].as_str())
        .collect();
    linked_blocks(blocks, asset).iter().any(|b| b.strip_prefix(MATERIAL).is_some_and(|id| sources.contains(&id)))
}

/// The pack style a count's art style stands for (the other way round from [`art_style`]).
pub fn pack_style(art: Option<&str>) -> &'static str {
    if art == Some("WK08") { "voxel" } else { "photoreal" }
}

/// Gives a composite's stats their blocks' versions. The counter's line names
/// the blocks it linked (`linked: ["<block>", ...]`) and what it left out
/// (`left_out: [{ block, why }]`); here `linked` becomes `[{ block, key,
/// version }]`: `key` is the block's `<asset>@<style>` and `version` the one
/// the local index (`catalog/procedural/commons.json`: `local`, then the
/// importer's older `adopted`) records for it in that style, `null` when it
/// records none (never another style's). A block left out is never listed as
/// linked. Stats with no `linked` (a leaf, an older engine) are left as they are.
pub fn with_versions(v: &mut Value, store: &Value, materials: Option<&[u8]>, style: &str) {
    let Some(linked) = v.get("linked").and_then(Value::as_array).cloned() else { return };
    let left: Vec<String> = v["left_out"].as_array().into_iter().flatten().filter_map(|l| l["block"].as_str().map(str::to_string)).collect();
    // One name per block: the record read under each block's long id, so a block
    // recorded under both of its names gives its one current version, never the
    // other name's by key order.
    let ids = crate::commons_ids::Ids::from_materials(materials);
    let (store, _) = crate::commons_ids::canonical_store(store, &ids, "", crate::commons_ids::WHY);
    let version = |block: &str| -> Value {
        ["local", "adopted"]
            .iter()
            .find_map(|t| store[*t][block]["version"].as_str().or_else(|| store[*t][block]["version_id"].as_str()))
            .map_or(Value::Null, |ver| Value::String(ver.to_string()))
    };
    let rows: Vec<Value> = linked
        .iter()
        .filter_map(Value::as_str)
        .filter(|b| !left.iter().any(|l| l == b))
        .map(|b| {
            let key = ids.block(&format!("{}@{style}", block_key(b, materials).unwrap_or_else(|| b.to_string())));
            let mut row = serde_json::json!({ "block": b, "key": key, "version": version(&key) });
            // A part recorded as this PC's own copy (`commons own-copy`) is marked: no reviewed or approved version.
            if crate::commons_own::is_own_row(&store["local"][key.as_str()]) {
                row["own_copy"] = Value::Bool(true);
            }
            row
        })
        .collect();
    v["linked"] = Value::Array(rows);
    if !v["left_out"].is_array() {
        v["left_out"] = Value::Array(Vec::new());
    }
}

/// What a person reads about a composite's blocks, after the triangle count ("" for a leaf).
pub fn linked_words(v: &Value) -> String {
    let Some(linked) = v.get("linked").and_then(Value::as_array) else { return String::new() };
    let mut s = format!("; built from {} block(s)", linked.len());
    let left: Vec<String> = v["left_out"].as_array().into_iter().flatten().map(|l| format!("{} ({})", l["block"].as_str().unwrap_or("?"), l["why"].as_str().unwrap_or(""))).collect();
    if !left.is_empty() {
        s.push_str(&format!("; LEFT OUT {}: {}", left.len(), left.join(", ")));
    }
    s
}

/// Where the library's counter lives in a checkout.
const COUNTER: &str = "crates/evani-procedural-lib/examples/commons_stats.rs";

/// The counter for an engine from before 2026-11-21 (no `commons_stats` in its library): built
/// into the tool, it calls only what that library already has (`overlay/commons_stats_legacy.rs`).
const LEGACY_COUNTER: &str = include_str!("../overlay/commons_stats_legacy.rs");

/// Removes the overlaid counter again, whatever the count did, so a checkout is left as it was found.
#[derive(Debug)]
struct Overlay(Option<PathBuf>);
impl Drop for Overlay {
    fn drop(&mut self) {
        if let Some(p) = self.0.take() {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// Lays the legacy counter into `at` when its library has none: the returned guard removes it again.
fn lay_legacy_counter(at: &Path) -> Result<Overlay, String> {
    let counter = at.join(COUNTER);
    if counter.is_file() {
        return Ok(Overlay(None));
    }
    if !at.join("crates/evani-procedural-lib/src/lib.rs").is_file() {
        return Err(format!("{} has no crates/evani-procedural-lib (no procedural library to count in)", at.display()));
    }
    if let Some(d) = counter.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    std::fs::write(&counter, LEGACY_COUNTER).map_err(|e| format!("{}: {e}", counter.display()))?;
    eprintln!("commons: {} has no library counter (an engine from before 2026-11-21): counting with the tool's own copy of it, laid in for this run only", at.display());
    Ok(Overlay(Some(counter)))
}

/// Runs the counter in checkout `at` and reads its line. `target`: a cargo
/// target folder of its own (else cargo's usual one, or `CARGO_TARGET_DIR`).
/// An engine from before the counter existed (the library has no example
/// `commons_stats`) is counted with the tool's own copy of it, laid into the
/// checkout for the run only (2026-11-22: the owner's rule, "there is no
/// lower limit", so no old round is refused for its engine): the round's own
/// asset code is counted exactly, and never changed.
pub fn run(at: &Path, asset: &str, style: Option<&str>, target: Option<&Path>) -> Result<Value, String> {
    let _overlay = lay_legacy_counter(at)?;
    let mut c = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    // A composite is counted with its blocks compiled in, so the counter can say which it linked.
    c.args(cargo_args_with(asset, style, &compose_features_at(at, asset))).current_dir(at);
    if let Some(t) = target.filter(|_| std::env::var_os("CARGO_TARGET_DIR").is_none()) {
        c.env("CARGO_TARGET_DIR", t);
    }
    let o = c.output().map_err(|e| format!("cargo: {e}"))?;
    if !o.status.success() {
        let err = String::from_utf8_lossy(&o.stderr);
        let tail: Vec<&str> = err.lines().rev().take(12).collect::<Vec<_>>().into_iter().rev().collect();
        return Err(format!("the counter failed for {asset}:\n{}", tail.join("\n")));
    }
    parse(&String::from_utf8_lossy(&o.stdout))
}

/// What `commons export` counts when it is given no `--stats` (2026-11-22: the
/// tab's local packs gave no file and were refused every time).
pub struct Count<'a> {
    /// The project's checkout the export reads git from.
    pub root: &'a Path,
    /// The commit whose code is counted (an unfolded round's own, a folded round's main-branch commit).
    pub commit: &'a str,
    /// The counter's key for the pack's asset ([`counter_key`]).
    pub key: String,
    /// The counter's art style for the pack's style ([`art_style`]).
    pub style: Option<&'static str>,
}

/// How an export counts: [`count_native`] unless a test gives its own.
pub type Counter = std::sync::Arc<dyn Fn(&Count) -> Result<u64, String> + Send + Sync>;

/// The art style the counter takes for a pack's style id: only the ones with a
/// geometry of their own (Voxel, WK08); every other style counts as the render app's field did.
pub fn art_style(style: &str) -> Option<&'static str> {
    (style == "voxel").then_some("WK08")
}

/// The counter's key for a pack's asset: a library asset is its own; a catalogue
/// material's heap is `material-<name>` (`material-soil-dark-loam`, the catalogue's
/// `ground.soil.loam`), which the tab also keys `material-<category>-<subcategory>-<name>`
/// (`material-land-soil-soil-dark-loam`): both count the same heap.
pub fn counter_key(materials: Option<&[u8]>, asset: &str) -> String {
    materials.and_then(|m| crate::commons_load::material_key_form(m, asset)).map_or_else(|| asset.to_string(), |(_, short)| short)
}

/// A checkout of the project already at `commit` and clean: the root or one of its worktrees.
fn checkout_at(root: &Path, commit: &str) -> Option<PathBuf> {
    let git = |dir: &Path, a: &[&str]| -> Option<String> {
        let o = Command::new("git").args(a).current_dir(dir).output().ok().filter(|o| o.status.success())?;
        Some(String::from_utf8_lossy(&o.stdout).into_owned())
    };
    let list = git(root, &["worktree", "list", "--porcelain"])?;
    let mut path: Option<PathBuf> = None;
    for l in list.lines() {
        if let Some(p) = l.strip_prefix("worktree ") {
            path = Some(PathBuf::from(p));
        } else if let Some(h) = l.strip_prefix("HEAD ")
            && h == commit
            && let Some(p) = path.as_ref().filter(|p| p.is_dir())
            && git(p, &["status", "--porcelain", "--untracked-files=no"]).is_some_and(|s| s.trim().is_empty())
        {
            return Some(p.clone());
        }
    }
    None
}

/// Counts for real: in a checkout already at the commit, else in a temporary
/// detached worktree of it under `.evani/tmp/export-count` (removed afterwards;
/// its build folder stays beside it, so the next count builds only what changed).
pub fn count_native(c: &Count) -> Result<u64, String> {
    let git = |dir: &Path, a: &[&str]| -> Result<String, String> {
        let o = Command::new("git").args(a).current_dir(dir).output().map_err(|e| format!("git: {e}"))?;
        if o.status.success() { Ok(String::from_utf8_lossy(&o.stdout).into_owned()) } else { Err(format!("git {}: {}", a.join(" "), String::from_utf8_lossy(&o.stderr).trim())) }
    };
    let (key, style) = (c.key.as_str(), c.style);
    let commit = git(c.root, &["rev-parse", "--verify", &format!("{}^{{commit}}", c.commit)])?.trim().to_string();
    eprintln!("commons export: no --stats, so counting {key} natively at {} (no render app, no browser; cargo builds the library on a first run)", &commit[..12.min(commit.len())]);
    let v = if let Some(at) = checkout_at(c.root, &commit) {
        run(&at, key, style, None)?
    } else {
        let base = c.root.join(".evani/tmp/export-count");
        let tree = base.join("tree");
        std::fs::create_dir_all(&base).map_err(|e| format!("{}: {e}", base.display()))?;
        let _ = git(c.root, &["worktree", "remove", "--force", &tree.to_string_lossy()]);
        let _ = std::fs::remove_dir_all(&tree);
        let _ = git(c.root, &["worktree", "prune"]);
        git(c.root, &["worktree", "add", "--detach", &tree.to_string_lossy(), &commit])?;
        let r = run(&tree, key, style, Some(&base.join("target")));
        let _ = git(c.root, &["worktree", "remove", "--force", &tree.to_string_lossy()]);
        r?
    };
    v.get("triangles").and_then(Value::as_u64).ok_or_else(|| "its stats line has no triangle count".to_string())
}

/// The key `commons stats` counts an asset under in the checkout `at`: the tab's
/// long material key (`material-land-soil-soil-dark-loam`) becomes the library
/// feature's short one (`material-soil-dark-loam`) through the checkout's material
/// catalogue, as `commons export` counts it ([`counter_key`]; E-12, fault C). Any
/// other key is itself.
pub fn stats_key(at: &Path, asset: &str) -> String {
    counter_key(std::fs::read(at.join("catalog/materials/materials.json")).ok().as_deref(), asset)
}

pub fn cmd(root: &Path, args: &[String]) -> Result<(), String> {
    let opt = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).filter(|v| !v.starts_with("--")).cloned();
    let usage = "commons stats --asset <key> [--style WK01..WK24] [--for-style <style id>] [--root <checkout>] --out <round<N>-stats.json>";
    let asset = opt("--asset").ok_or(usage)?;
    if !key_ok(&asset) {
        return Err(format!("commons stats: `{asset}` is not a library asset key"));
    }
    let out = PathBuf::from(opt("--out").ok_or(usage)?);
    let style = opt("--style");
    if let Some(s) = &style
        && !(s.len() == 4 && s.starts_with("WK") && s[2..].bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(format!("commons stats: --style {s}: a library style WK01..WK24 (the art style the round was made in; left out, Cinematic Realism)"));
    }
    let at = opt("--root").map_or_else(|| root.to_path_buf(), PathBuf::from);
    let mats = std::fs::read(at.join("catalog/materials/materials.json")).ok();
    let key = stats_key(&at, &asset);
    let under = if key == asset { String::new() } else { format!(" (library feature {key})") };
    eprintln!("commons stats: counting {asset}{under} natively in {} (cargo builds the library once; no render app, no browser)", at.display());
    let mut v = run(&at, &key, style.as_deref(), None).map_err(|e| format!("commons stats: {e}"))?;
    with_tier(&mut v);
    // One name per block: the id as given, its long one and the library feature counted.
    let ids = crate::commons_ids::Ids::from_materials(mats.as_deref());
    v["asset_id"] = serde_json::json!({ "given": asset, "canonical": ids.asset(&asset), "feature": key });
    // A composite: each block it linked, with the version this checkout's local index holds.
    if v.get("linked").is_some() {
        let store = crate::commons_registry_cli::load_store(&at).unwrap_or(Value::Null);
        let for_style = opt("--for-style").unwrap_or_else(|| pack_style(style.as_deref()).to_string());
        with_versions(&mut v, &store, mats.as_deref(), &for_style);
    }
    if let Some(d) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let text = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?;
    std::fs::write(&out, format!("{text}\n")).map_err(|e| format!("{}: {e}", out.display()))?;
    println!("commons stats: {asset}: {} triangles at the {} tier{}, written to {}", v["triangles"], v["tier"].as_str().unwrap_or(COUNT_TIER), linked_words(&v), out.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_counters_line_is_read_as_the_render_apps() {
        let v = parse("Compiling...\nevani-field-stats {\"triangles\":12,\"vertices\":8,\"assets\":1,\"bbox_min\":[0,0,0],\"bbox_max\":[1,1,1],\"counted\":\"native\"}\n").unwrap();
        assert_eq!(v["triangles"], 12);
        assert_eq!(v["counted"], "native");
        // A module-drawn asset counts its CPU part and names its module.
        let g = parse("evani-field-stats {\"triangles\":0,\"vertices\":0,\"assets\":1,\"bbox_min\":[0,0,0],\"bbox_max\":[0,0,0],\"hosts\":[\"grass\"]}").unwrap();
        assert_eq!(g["hosts"][0], "grass");
        assert!(parse("nothing here").is_err());
        assert!(parse("evani-field-stats {\"vertices\":3}").is_err());
        assert!(parse("evani-field-stats not json").is_err());
    }

    /// BUGS F-49: a round's stats say the tier they are of.
    #[test]
    fn the_count_says_its_tier() {
        let mut v = parse("evani-field-stats {\"triangles\":12,\"vertices\":8}").unwrap();
        with_tier(&mut v);
        assert_eq!(v["tier"], "high");
        assert_eq!(v["triangles"], 12);
        // A counter that names its own tier is believed.
        let mut m = parse("evani-field-stats {\"triangles\":12,\"tier\":\"medium\"}").unwrap();
        with_tier(&mut m);
        assert_eq!(m["tier"], "medium");
        // Density 1 is the High tier's: the engine's own table says so.
        let detail = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/evani-procedural/src/detail.rs")).unwrap();
        let table = detail.split("pub fn for_tier").nth(1).unwrap();
        let table = &table[..table.find("
    }").unwrap()];
        let high_is_the_rest = !table.contains("\"high\" =>") && table.contains("_ => 1.0");
        assert!(table.contains("\"medium\" => 0.7") && (high_is_the_rest || table.contains("\"high\" => 1.0")), "{table}");
    }

    #[test]
    fn the_count_runs_the_librarys_counter_for_one_asset() {
        assert_eq!(
            cargo_args("rocks-pebbles", None).join(" "),
            "run -q -p evani-procedural-lib --example commons_stats --features rocks-pebbles -- rocks-pebbles"
        );
        assert!(cargo_args("vegetation-short-grass", Some("WK07")).ends_with(&["vegetation-short-grass".to_string(), "WK07".to_string()]));
        assert!(key_ok("vegetation-short-grass") && key_ok("geometry-cube-cuboid"));
        for bad in ["", "Rocks", "rocks--x", "-x", "x-", "a b", "a;b", "../x"] {
            assert!(!key_ok(bad), "{bad}");
        }
    }

    // ---------- a composite's count names its blocks (the clean rebuild's E-7; DESIGN 7) ----------

    const BLOCKS: &str = include_str!("../../../catalog/procedural/blocks.json");
    const MATS: &str = include_str!("../../../catalog/materials/materials.json");
    const LIB_TOML: &str = include_str!("../../../crates/evani-procedural-lib/Cargo.toml");
    const COUNTER_SRC: &str = include_str!("../../../crates/evani-procedural-lib/examples/commons_stats.rs");
    const FLAT: [&str; 4] = ["vegetation-short-grass", "material:ground.soil.loam", "sky-dynamic-sky-dome", "sky-distance-fog"];

    /// BUGS `composite-round-lists-every-block-version` (F-53): a composite's
    /// stats file names every block it was built from, each with the version
    /// the library holds, so the build proof can compare it with `built_from`.
    #[test]
    fn composite_round_lists_every_block_version() {
        let blocks: Value = serde_json::from_str(BLOCKS).unwrap();
        // Flat terrain's blocks, read from the tree: its Turf mix is a grouping, so its two parts are the blocks.
        assert_eq!(linked_blocks(&blocks, "terrain-flat-terrain"), FLAT);
        assert!(linked_blocks(&blocks, "rocks-pebbles").is_empty(), "a leaf links nothing");
        // A merged block with links of its own brings them: Mountain ranges merges the Mountains massif, so the
        // massif's scree, rocks, forest and meadow are compiled into the range's count too (each once).
        let range = linked_blocks(&blocks, "terrain-mountain-ranges");
        for b in ["terrain-mountains", "rocks-scree-slopes", "rocks-medium-rocks", "trees-dense-forest-clusters", "vegetation-short-grass", "vegetation-shrubs", "sky-dynamic-sky-dome", "sky-distance-fog"] {
            assert_eq!(range.iter().filter(|x| *x == b).count(), 1, "{b} in {range:?}");
        }
        // The count is built with every block compiled in (each block's own library feature, and `compose`).
        let extra = compose_features(Some(&blocks), Some(MATS.as_bytes()), LIB_TOML, COUNTER_SRC, "terrain-flat-terrain");
        assert_eq!(extra, ["compose", "vegetation-short-grass", "material-soil-dark-loam", "sky-dynamic-sky-dome", "sky-distance-fog"]);
        assert_eq!(
            cargo_args_with("terrain-flat-terrain", None, &extra).join(" "),
            "run -q -p evani-procedural-lib --example commons_stats --features terrain-flat-terrain,compose,vegetation-short-grass,material-soil-dark-loam,sky-dynamic-sky-dome,sky-distance-fog -- terrain-flat-terrain"
        );
        // A leaf's count is the command it always was.
        assert!(compose_features(Some(&blocks), Some(MATS.as_bytes()), LIB_TOML, COUNTER_SRC, "rocks-pebbles").is_empty());
        assert_eq!(cargo_args_with("rocks-pebbles", None, &[]), cargo_args("rocks-pebbles", None));
        // An engine from before composing (no `compose` feature, or a counter that reports no blocks) counts as before.
        assert!(compose_features(Some(&blocks), Some(MATS.as_bytes()), "[features]\nterrain-flat-terrain = []\n", COUNTER_SRC, "terrain-flat-terrain").is_empty());
        assert!(compose_features(Some(&blocks), Some(MATS.as_bytes()), LIB_TOML, LEGACY_COUNTER, "terrain-flat-terrain").is_empty());
        assert!(compose_features(None, None, LIB_TOML, COUNTER_SRC, "terrain-flat-terrain").is_empty());

        // The counter's line names the blocks it linked; the stats file gives each its version from the local index.
        let mut v = parse("evani-field-stats {\"triangles\":20800,\"vertices\":9,\"assets\":1,\"bbox_min\":[0,0,0],\"bbox_max\":[1,1,1],\"counted\":\"native\",\"linked\":[\"vegetation-short-grass\",\"material:ground.soil.loam\",\"sky-dynamic-sky-dome\",\"sky-distance-fog\"],\"left_out\":[]}").unwrap();
        let store = serde_json::json!({
            "local": {
                "vegetation-short-grass@photoreal": { "version": "aaaaaaaaaaaa", "content_hash": "sha256:aa" },
                // The tab's long key for a material item names the same block.
                "material-land-soil-soil-dark-loam@photoreal": { "version": "bbbbbbbbbbbb" },
                "sky-distance-fog@voxel": { "version": "eeeeeeeeeeee" },
            },
            // The importer's older record.
            "adopted": { "sky-dynamic-sky-dome@photoreal": { "version_id": "cccccccccccc" } },
        });
        with_versions(&mut v, &store, Some(MATS.as_bytes()), "photoreal");
        assert_eq!(
            v["linked"],
            serde_json::json!([
                { "block": "vegetation-short-grass", "key": "vegetation-short-grass@photoreal", "version": "aaaaaaaaaaaa" },
                // Keyed by the block's one name, its long catalogue id (2026-11-25).
                { "block": "material:ground.soil.loam", "key": "material-land-soil-soil-dark-loam@photoreal", "version": "bbbbbbbbbbbb" },
                { "block": "sky-dynamic-sky-dome", "key": "sky-dynamic-sky-dome@photoreal", "version": "cccccccccccc" },
                // No version recorded in this style: said, never guessed from another style's.
                { "block": "sky-distance-fog", "key": "sky-distance-fog@photoreal", "version": null },
            ])
        );
        assert_eq!(v["left_out"], serde_json::json!([]));
        assert_eq!(v["triangles"], 20800);
        // A leaf's stats are untouched: no `linked`, no `left_out`.
        let mut leaf = parse("evani-field-stats {\"triangles\":12,\"vertices\":8,\"assets\":1,\"bbox_min\":[0,0,0],\"bbox_max\":[1,1,1]}").unwrap();
        let before = leaf.clone();
        with_versions(&mut leaf, &store, Some(MATS.as_bytes()), "photoreal");
        assert_eq!(leaf, before);
        assert_eq!((pack_style(Some("WK08")), pack_style(Some("WK24")), pack_style(None)), ("voxel", "photoreal", "photoreal"));
    }

    /// BUGS `missing-block-is-reported-not-faked` (F-55), the count's half: a
    /// block the library can't compile in is not passed to the build, the
    /// engine then reports it left out, and the stats file carries that as it
    /// was said (the engine's half: `a_missing_block_is_reported_never_faked`
    /// in the library's compose tests).
    #[test]
    fn a_missing_block_is_reported_not_faked() {
        let blocks: Value = serde_json::from_str(BLOCKS).unwrap();
        // A library with no distance fog: its feature is not asked for (cargo would refuse the whole count).
        let toml = "[features]\ncompose = []\nterrain-flat-terrain = []\nvegetation-short-grass = []\nmaterial-soil-dark-loam = []\nsky-dynamic-sky-dome = []\n";
        let extra = compose_features(Some(&blocks), Some(MATS.as_bytes()), toml, COUNTER_SRC, "terrain-flat-terrain");
        assert_eq!(extra, ["compose", "vegetation-short-grass", "material-soil-dark-loam", "sky-dynamic-sky-dome"]);
        // No material catalogue: the loam's feature can't be named, so it is left to the engine to report too.
        assert!(!compose_features(Some(&blocks), None, LIB_TOML, COUNTER_SRC, "terrain-flat-terrain").iter().any(|f| f.starts_with("material-")));
        // What the engine then says is carried into the file, and a block left out is never listed as linked.
        let mut v = parse("evani-field-stats {\"triangles\":5,\"vertices\":3,\"assets\":1,\"bbox_min\":[0,0,0],\"bbox_max\":[1,1,1],\"linked\":[\"vegetation-short-grass\",\"sky-distance-fog\"],\"left_out\":[{\"block\":\"sky-distance-fog\",\"why\":\"not compiled into this build, so it isn't drawn\"}]}").unwrap();
        with_versions(&mut v, &serde_json::json!({ "local": { "sky-distance-fog@photoreal": { "version": "dddddddddddd" } } }), Some(MATS.as_bytes()), "photoreal");
        assert_eq!(v["linked"], serde_json::json!([{ "block": "vegetation-short-grass", "key": "vegetation-short-grass@photoreal", "version": null }]));
        assert_eq!(v["left_out"][0]["block"], "sky-distance-fog");
        assert!(v["left_out"][0]["why"].as_str().unwrap().contains("not compiled into this build"));
        assert_eq!(linked_words(&v), "; built from 1 block(s); LEFT OUT 1: sky-distance-fog (not compiled into this build, so it isn't drawn)");
        // The library's counter is the one that reports it: it assembles the asset against the build.
        assert!(COUNTER_SRC.contains("linked::assemble(") && COUNTER_SRC.contains("\\\"left_out\\\""), "the counter must assemble a composite from its blocks and report what it left out");
    }

    /// 2026-11-21: nothing in a round's steps sends a helper to the server's render app. The
    /// launch summaries (the tab pastes them into every author's and reviewer's prompt) and the
    /// round's steps (guide 1.3) may name commons-render, server-views or scene-setup.mjs shoot
    /// only to say never; the count is `commons stats`, the picture the author's own.
    #[test]
    fn no_round_step_requires_the_render_app() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let guide = std::fs::read_to_string(root.join("docs/ASSET_STUDIO_GUIDE.md")).unwrap().replace("\r\n", "\n");
        let part = |a: &str, b: &str| -> String {
            let i = guide.find(a).unwrap_or_else(|| panic!("the guide has no {a}"));
            let j = guide[i..].find(b).map(|j| i + j).unwrap_or_else(|| panic!("the guide has no {b} after {a}"));
            guide[i..j].to_string()
        };
        let parts = [
            ("author summary", part("<!-- launch-summary:author -->", "<!-- /launch-summary:author -->")),
            ("reviewer summary", part("<!-- launch-summary:reviewer -->", "<!-- /launch-summary:reviewer -->")),
            ("round steps (1.3)", part("### 1.3 One round", "### 1.4 ")),
            ("own studio section", part("## The round's picture is your own studio shot", "## Part 1: Author helper")),
        ];
        let render = ["commons-render", "server-views.mjs build", "server-views.mjs shoot", "scene-setup.mjs shoot", "server's render app"];
        for (name, text) in &parts {
            for line in text.lines() {
                // A sentence that names the render app must say not to use it (or be its history, or quote the owner).
                for s in line.split(". ") {
                    if render.iter().any(|r| s.contains(r)) {
                        let l = s.to_ascii_lowercase();
                        assert!(
                            l.contains("the owner (") || l.contains("never") || l.contains("no helper") || l.contains("needs none") || l.contains("no round needs") || l.contains("history") || l.contains("until 2026-11-21") || l.contains("from 2026-11-11 to 2026-11-21"),
                            "{name}: a round step still sends helpers to the render app: {s}"
                        );
                    }
                }
            }
        }
        let author = &parts[0].1;
        assert!(author.contains("cargo xtask commons stats --asset <key>"), "the author summary names the native count");
        assert!(author.contains("**Shoot every round in your own studio**"));
        assert!(parts[1].1.contains("**author's own studio shot**"));
        assert!(parts[2].1.contains("cargo xtask commons stats --asset <library key>"));
    }

    /// The procedural library's sources, every `src/*.rs` file in one text.
    fn library_sources(root: &Path) -> String {
        let mut files: Vec<_> = std::fs::read_dir(root.join("crates/evani-procedural-lib/src")).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "rs")).collect();
        files.sort();
        files.iter().map(|p| std::fs::read_to_string(p).unwrap()).collect::<Vec<_>>().join("\n")
    }

    /// 2026-11-22: a material item (`material-soil-dark-loam`) is no registered
    /// asset, so the counter refused it and a helper counted the heap with a
    /// scratch program. The counter counts the heap natively; its key is a valid
    /// asset key, and the library names the items it can count.
    #[test]
    fn a_material_item_is_counted_natively_as_its_heap() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let ex = std::fs::read_to_string(root.join("crates/evani-procedural-lib/examples/commons_stats.rs")).unwrap();
        assert!(ex.contains("evani_procedural_lib::material_heap(feature)") && ex.contains("native-heap"), "the counter must count a material item's heap");
        // Each material item registers itself in its own file (`// evani-block material:`
        // and `heap:`); the library's build.rs writes MATERIAL_ITEMS and material_heap from them.
        let lib = library_sources(&root);
        let build = std::fs::read_to_string(root.join("crates/evani-procedural-lib/build.rs")).unwrap();
        assert!(build.contains("pub const MATERIAL_ITEMS") && build.contains("pub fn material_heap(key: &str)"), "the library's build.rs writes MATERIAL_ITEMS and material_heap");
        for k in ["material-soil-dark-loam", "material-snow-fresh-powder"] {
            assert!(key_ok(k));
            assert_eq!(cargo_args(k, None).join(" "), format!("run -q -p evani-procedural-lib --example commons_stats --features {k} -- {k}"));
            assert!(lib.contains(&format!("// evani-block material: {k} ")), "{k} is counted by material_heap and listed in MATERIAL_ITEMS");
        }
        let v = parse("evani-field-stats {\"triangles\":94634,\"vertices\":9,\"assets\":1,\"bbox_min\":[0,0,0],\"bbox_max\":[1,1,1],\"counted\":\"native-heap\"}").unwrap();
        assert_eq!(v["counted"], "native-heap");
    }

    /// 2026-11-22: export with no --stats counts the pack's asset under the counter's key.
    #[test]
    fn a_packs_asset_is_counted_under_the_counters_key() {
        let mats = br#"{"rows":[{"id":"ground.soil.loam","name":"Soil, dark loam","category":"land","subcategory":"soil"},{"id":"ground.snow.fresh","name":"Snow, fresh powder","category":"land","subcategory":"snow_ice_ground"}]}"#;
        for (asset, key) in [
            ("rocks-pebbles", "rocks-pebbles"),
            ("material-soil-dark-loam", "material-soil-dark-loam"),
            ("material-land-soil-soil-dark-loam", "material-soil-dark-loam"),
            ("material-land-snow-ice-ground-snow-fresh-powder", "material-snow-fresh-powder"),
            ("material-no-such-heap", "material-no-such-heap"),
        ] {
            assert_eq!(counter_key(Some(mats), asset), key, "{asset}");
            assert_eq!(counter_key(None, asset), asset);
        }
        assert_eq!((art_style("voxel"), art_style("photoreal")), (Some("WK08"), None));
        // E-12 fault C: `commons stats --asset <the tab's long key>` counts under the same key, read
        // from the checkout's own material catalogue (none there: the key as given).
        let at = std::env::temp_dir().join(format!("evani-stats-key-{}", std::process::id()));
        std::fs::create_dir_all(at.join("catalog/materials")).unwrap();
        assert_eq!(stats_key(&at, "material-land-soil-soil-dark-loam"), "material-land-soil-soil-dark-loam");
        std::fs::write(at.join("catalog/materials/materials.json"), mats).unwrap();
        for (asset, key) in [("material-land-soil-soil-dark-loam", "material-soil-dark-loam"), ("material-soil-dark-loam", "material-soil-dark-loam"), ("rocks-pebbles", "rocks-pebbles")] {
            assert_eq!(stats_key(&at, asset), key, "{asset}");
        }
        let _ = std::fs::remove_dir_all(&at);
        // The real catalogue maps column 69's key to a feature the library has.
        let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        if here.join("catalog/materials/materials.json").is_file() {
            let k = stats_key(&here, "material-land-soil-soil-dark-loam");
            let toml = std::fs::read_to_string(here.join("crates/evani-procedural-lib/Cargo.toml")).unwrap();
            assert!(toml.lines().any(|l| l.trim_start().starts_with(&format!("{k} = "))), "{k} is not a feature of evani-procedural-lib");
        }
        // The run it makes: one asset's feature, the style after it.
        assert_eq!(cargo_args("material-soil-dark-loam", art_style("voxel")).join(" "), "run -q -p evani-procedural-lib --example commons_stats --features material-soil-dark-loam -- material-soil-dark-loam WK08");
    }

    /// The counter itself is in this engine (a round's checkout has it once the main branch is merged in).
    #[test]
    fn the_counter_ships_with_the_library() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let src = std::fs::read_to_string(root.join("crates/evani-procedural-lib/examples/commons_stats.rs")).unwrap();
        assert!(src.contains("lib.generate(&reg, feature, style)") && src.contains("evani-field-stats"), "the counter must count with the render app's own call and print its line");
    }

    /// 2026-11-22: a round whose engine is from before the counter (Snow, fresh powder #76 round 1,
    /// base f75c8ed0) is counted with the tool's own copy of it, laid in for the run and removed after.
    #[test]
    fn an_engine_without_the_counter_gets_the_legacy_one_for_the_run() {
        let dir = std::env::temp_dir().join(format!("evani-old-base-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // No procedural library: nothing to count in.
        std::fs::create_dir_all(&dir).unwrap();
        assert!(lay_legacy_counter(&dir).unwrap_err().contains("no procedural library"));
        // An old engine: a library with no example.
        std::fs::create_dir_all(dir.join("crates/evani-procedural-lib/src")).unwrap();
        std::fs::write(dir.join("crates/evani-procedural-lib/src/lib.rs"), "// old\n").unwrap();
        let counter = dir.join(COUNTER);
        {
            let _guard = lay_legacy_counter(&dir).unwrap();
            assert_eq!(std::fs::read_to_string(&counter).unwrap(), LEGACY_COUNTER, "the legacy counter is laid as the library's example");
        }
        assert!(!counter.exists(), "it is removed again, the checkout is as it was");
        // A new engine: its own counter stays, and is never removed.
        std::fs::create_dir_all(counter.parent().unwrap()).unwrap();
        std::fs::write(&counter, "// its own\n").unwrap();
        drop(lay_legacy_counter(&dir).unwrap());
        assert_eq!(std::fs::read_to_string(&counter).unwrap(), "// its own\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The legacy counter counts the same things as the library's own: the same seeds for the
    /// material heaps, the same registry call, the same stats line.
    #[test]
    fn the_legacy_counter_counts_as_the_librarys_own() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let lib = library_sources(&root);
        for (key, module, seed) in [("material-soil-dark-loam", "soil", 69), ("material-snow-fresh-powder", "snow", 76)] {
            // The library builds the heap from the caller's seed, its default the same number (DECISIONS.md "Blocks are built to a seed and can be re-seeded").
            assert!(lib.contains(&format!("// evani-block seed: {module}::SEED")) && lib.contains(&format!("pub const SEED: u32 = {seed};")), "{key}: the library's default seed");
            assert!(lib.contains(&format!("// evani-block heap: {module}::heap({module}::RADIUS, {module}::HEIGHT, seed, 1.0)")), "{key}: the library's heap call");
            assert!(LEGACY_COUNTER.contains(&format!("{module}::heap(evani_procedural_lib::{module}::RADIUS, evani_procedural_lib::{module}::HEIGHT, {seed}, 1.0)")), "{key}: the legacy counter's heap call");
        }
        assert!(LEGACY_COUNTER.contains("lib.generate(&reg, feature, style)") && LEGACY_COUNTER.contains("evani-field-stats"));
        let v = parse("evani-field-stats {\"triangles\":5,\"vertices\":3,\"assets\":1,\"bbox_min\":[0,0,0],\"bbox_max\":[1,1,1],\"counted\":\"native-legacy-heap\"}").unwrap();
        assert_eq!(v["triangles"], 5);
    }

    /// Cliffs link the limestone the palette is made from, so their count
    /// compiles the palette in (limestone then answers in every style).
    #[test]
    fn a_composite_linking_a_palette_material_compiles_the_palette() {
        let blocks: Value = serde_json::from_str(BLOCKS).unwrap();
        let palette: Value = serde_json::from_str(include_str!("../../../catalog/materials/wk16.json")).unwrap();
        assert!(links_palette_source(&blocks, &palette, "terrain-cliffs"));
        assert!(!links_palette_source(&blocks, &palette, "sky-dynamic-sky-dome"));
        assert!(LIB_TOML.contains("
wk16-palette = ["));
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let f = compose_features_at(&root, "terrain-cliffs");
        assert!(f.iter().any(|x| x == "wk16-palette") && f.iter().any(|x| x == "material-limestone"), "{f:?}");
    }
}
