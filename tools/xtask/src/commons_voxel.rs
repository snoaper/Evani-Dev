//! Voxel blocks in Evani.commons: the two hard rules (the owner, 2026-12-10;
//! docs/VOXEL_STYLE.md "Only the four sizes, never scaled" and "The voxel
//! registry").
//!
//! - **`voxel-size`**: a voxel cube is 1 m, 25 cm, 6.25 cm or 3.125 cm, never
//!   scaled. A voxel block's file must be a plain block record of one of the
//!   four sizes ([`evani_voxel::record::file_problem`]), and a round may not
//!   change the engine's voxel drawing (`voxel_blocks.rs`, the one place a
//!   block's cubes are sized). `commons pack` refuses a round that breaks it.
//! - **`voxel-unregistered`**: every voxel block and Voxel palette material id
//!   is listed in `catalog/voxel-registry.json`. `commons pack` refuses a
//!   round of an unlisted block, and the tests below (run by `cargo xtask
//!   check`) refuse an unlisted one in the library, its block files or the
//!   palette (the reader is evani-guide's `voxel_registry`, which `cargo xtask
//!   check` also runs). New ids come only through Evani.App's `block.needed` call, which
//!   runs `cargo xtask commons block-needed` ([`run_needed`]); a round can't
//!   change the registry (it is outside the paths a version may carry).

use crate::commons_outcome::Outcome;
use evani_guide::voxel_registry::{BLOCK_DIR, REGISTRY, key_of_file, load};
#[cfg(test)]
use evani_guide::voxel_registry::{FORMAT, PALETTE, problems};
use serde_json::json;
use std::path::Path;

/// The engine's voxel drawing: no round may change it.
pub const DRAWING: &str = "crates/evani-procedural-lib/src/voxel_blocks.rs";

pub const NEEDED_USAGE: &str = "commons block-needed --kind block|material --id <voxel-block-<name> | <material id>> --by <project or column> --why <words> [--name <Name>] [--json]";

/// The pack's gate: a round of a voxel block (its key `voxel-...`, or any
/// round that changes a voxel block file or the voxel drawing) keeps both
/// rules. Rounds of anything else pass untouched.
pub fn check_voxel_block(root: &Path, base: &str, commit: &str, round: &str, block: &str, asset: &str) -> Result<(), Outcome> {
    let changed = crate::commons::git_s(root, &["diff", "--name-only", "--no-renames", base, commit])
        .map_err(|e| Outcome::no("error", format!("round {round} of {block}: the voxel check can't list the round's files ({e})")))?;
    let changed: Vec<String> = changed.lines().map(|l| l.trim().replace('\\', "/")).filter(|l| !l.is_empty()).collect();
    let files: Vec<&String> = changed.iter().filter(|p| key_of_file(p).is_some()).collect();
    let voxel = asset.starts_with("voxel-") || !files.is_empty() || changed.iter().any(|p| p == DRAWING);
    if !voxel {
        return Ok(());
    }
    if changed.iter().any(|p| p == DRAWING) {
        return Err(Outcome::no(
            "voxel-size",
            format!("round {round} of {block} changes {DRAWING}, the engine's voxel drawing: a voxel cube is 1 m, 25 cm, 6.25 cm or 3.125 cm and never scaled, so a round may not change how a block's cubes are sized or drawn; take that change out (a block is its own plain record file)"),
        ));
    }
    let (reg, _) = load(root).map_err(|e| Outcome::no("error", format!("round {round} of {block}: {e}")))?;
    let own = asset.strip_prefix("voxel-").map(|n| format!("{BLOCK_DIR}voxel_{}.rs", n.replace('-', "_")));
    if let Some(own) = &own {
        if !reg.blocks.contains(asset) {
            return Err(unregistered(round, block, asset));
        }
        let at = format!("{commit}:{own}");
        if crate::commons::git_s(root, &["cat-file", "-e", &at]).is_err() {
            return Err(Outcome::no("voxel-size", format!("round {round} of {block}: a voxel block item is one plain block record, {own}, and the round's engine has none")));
        }
    }
    for f in files {
        // A deleted file has nothing to check.
        let Ok(text) = crate::commons::git_s(root, &["show", &format!("{commit}:{f}")]) else { continue };
        if let Some((line, why)) = evani_voxel::record::file_problem(&text) {
            return Err(Outcome::no("voxel-size", format!("round {round} of {block}: {f} line {line}: {why}")));
        }
        let key = key_of_file(f).unwrap_or_default();
        if !reg.blocks.contains(&key) {
            return Err(unregistered(round, block, &key));
        }
    }
    Ok(())
}

fn unregistered(round: &str, block: &str, key: &str) -> Outcome {
    Outcome::no(
        "voxel-unregistered",
        format!("round {round} of {block}: the voxel block `{key}` is not in {REGISTRY}; every voxel block and material id is registered first, and a new one only through Evani.App's block.needed call"),
    )
}

/// Whether `id` is a plain id: lowercase letters, digits and single hyphens.
fn plain_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-') && !id.starts_with('-') && !id.ends_with('-') && !id.contains("--")
}

/// `cargo xtask commons block-needed ...`: Evani.App's `block.needed` call
/// adds one voxel block or material id to the registry (the only way in).
/// Running it twice is once.
pub fn run_needed(root: &Path, rest: &[String]) -> (Outcome, String) {
    let opt = |k: &str| rest.iter().position(|a| a == k).and_then(|i| rest.get(i + 1)).filter(|v| !v.starts_with("--")).map(|v| v.trim().to_string());
    let known = ["--kind", "--id", "--by", "--why", "--name", "--json", "--at"];
    if let Some(f) = rest.iter().find(|a| a.starts_with("--") && !known.contains(&a.as_str())) {
        return (Outcome::no("unknown-flag", format!("commons block-needed doesn't know {f}: usage: cargo xtask {NEEDED_USAGE}")), String::new());
    }
    let (Some(kind), Some(id), Some(by), Some(why)) = (opt("--kind"), opt("--id"), opt("--by"), opt("--why")) else {
        return (Outcome::no("bad-arguments", format!("usage: cargo xtask {NEEDED_USAGE}")), String::new());
    };
    let (list, field) = match kind.as_str() {
        "block" => ("blocks", "key"),
        "material" => ("materials", "id"),
        _ => return (Outcome::no("bad-arguments", format!("--kind `{kind}` is not block or material: usage: cargo xtask {NEEDED_USAGE}")), String::new()),
    };
    if !plain_id(&id) || (kind == "block" && !id.starts_with("voxel-block-")) || (kind == "material" && id.starts_with("voxel-")) {
        return (Outcome::no("bad-arguments", format!("--id `{id}` is not a plain {kind} id (a block: voxel-block-<name>; a material: <name>; lowercase letters, digits and hyphens): usage: cargo xtask {NEEDED_USAGE}")), String::new());
    }
    let (reg, mut v) = match load(root) {
        Ok(r) => r,
        Err(e) => return (Outcome::no("error", e), String::new()),
    };
    let set = if kind == "block" { &reg.blocks } else { &reg.materials };
    if set.contains(&id) {
        return (Outcome::Already(json!({ "kind": kind, "id": id, "registry": REGISTRY })), format!("commons block-needed: `{id}` is registered already"));
    }
    let at = opt("--at").unwrap_or_default();
    let mut e = json!({ field: id, "via": "block.needed", "by": by, "why": why });
    if let Some(n) = opt("--name") {
        e["name"] = json!(n);
    }
    if !at.is_empty() {
        e["at"] = json!(at);
    }
    if let Some(a) = v[list].as_array_mut() {
        a.push(e);
    }
    let text = match serde_json::to_string_pretty(&v) {
        Ok(t) => t.replace("\r\n", "\n") + "\n",
        Err(e) => return (Outcome::no("error", format!("{REGISTRY}: {e}")), String::new()),
    };
    if let Err(e) = std::fs::write(root.join(REGISTRY), text) {
        return (Outcome::no("error", format!("{REGISTRY} can't be written: {e}")), String::new());
    }
    (Outcome::Done(json!({ "kind": kind, "id": id, "registry": REGISTRY, "via": "block.needed" })), format!("commons block-needed: `{id}` added to {REGISTRY} ({kind}, by {by}); commit it on the main branch"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// The engine's own voxel blocks, their files and the Voxel palette are
    /// all registered, and every block file is a plain record of one of the
    /// four sizes (`cargo xtask check` runs this).
    #[test]
    fn every_voxel_block_and_material_of_the_engine_is_registered() {
        let p = problems(&repo());
        assert!(p.is_empty(), "{p:#?}");
        let (reg, _) = load(&repo()).unwrap();
        assert!(reg.blocks.contains("voxel-block-stone") && reg.materials.contains("stone"));
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("evani-voxel-reg-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("catalog/materials")).unwrap();
        std::fs::create_dir_all(d.join(BLOCK_DIR)).unwrap();
        std::fs::write(d.join(REGISTRY), json!({ "format": FORMAT, "materials": [{ "id": "stone", "via": "seed" }], "blocks": [{ "key": "voxel-block-stone", "via": "seed" }] }).to_string()).unwrap();
        d
    }

    #[test]
    fn an_unregistered_material_block_or_file_is_refused_and_block_needed_adds_one() {
        let d = scratch("needed");
        std::fs::write(d.join(PALETTE), json!({ "blocks": [{ "id": "stone" }, { "id": "chalk" }] }).to_string()).unwrap();
        std::fs::create_dir_all(d.join("catalog/procedural")).unwrap();
        let lib = json!({ "categories": [{ "id": "voxel", "assets": [{ "id": "block-stone", "feature": "voxel-block-stone" }, { "id": "block-chalk", "feature": "voxel-block-chalk" }] }] });
        std::fs::write(d.join("catalog/procedural/library.json"), lib.to_string()).unwrap();
        let stone = include_str!("../../../crates/evani-procedural-lib/src/voxel_block_stone.rs");
        std::fs::write(d.join(BLOCK_DIR).join("voxel_block_chalk.rs"), stone.replace("stone", "chalk")).unwrap();
        let p = problems(&d);
        assert!(p.iter().any(|l| l.contains("material `chalk`")), "{p:#?}");
        assert!(p.iter().any(|l| l.contains("voxel_block_chalk.rs: the voxel block `voxel-block-chalk`")), "{p:#?}");
        assert!(p.iter().any(|l| l.contains("library.json: the voxel block `voxel-block-chalk`")), "{p:#?}");
        // block.needed is the way in; twice is once; a bad id or kind is refused.
        let args = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let (o, _) = run_needed(&d, &args(&["--kind", "material", "--id", "chalk", "--by", "satoshis-deep", "--why", "white cliffs"]));
        assert!(matches!(o, Outcome::Done(_)), "{o:?}");
        let (o, _) = run_needed(&d, &args(&["--kind", "block", "--id", "voxel-block-chalk", "--by", "satoshis-deep", "--why", "white cliffs", "--name", "Chalk"]));
        assert!(matches!(o, Outcome::Done(_)), "{o:?}");
        assert!(problems(&d).is_empty(), "{:#?}", problems(&d));
        assert!(matches!(run_needed(&d, &args(&["--kind", "material", "--id", "chalk", "--by", "x", "--why", "y"])).0, Outcome::Already(_)));
        assert_eq!(run_needed(&d, &args(&["--kind", "block", "--id", "chalk", "--by", "x", "--why", "y"])).0.code(), Some("bad-arguments"));
        assert_eq!(run_needed(&d, &args(&["--kind", "colour", "--id", "chalk", "--by", "x", "--why", "y"])).0.code(), Some("bad-arguments"));
        assert_eq!(run_needed(&d, &args(&["--kind", "block"])).0.code(), Some("bad-arguments"));
        assert_eq!(run_needed(&d, &args(&["--kind", "block", "--force"])).0.code(), Some("unknown-flag"));
        let (_, v) = load(&d).unwrap();
        assert_eq!(v["blocks"][1]["via"], json!("block.needed"));
        // An id brought in any other way is refused.
        std::fs::write(d.join(REGISTRY), json!({ "format": FORMAT, "materials": [{ "id": "stone", "via": "hand" }], "blocks": [] }).to_string()).unwrap();
        assert!(load(&d).unwrap_err().contains("only as the seed list or through block.needed"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_block_files_key_comes_from_its_name() {
        assert_eq!(key_of_file("crates/evani-procedural-lib/src/voxel_block_deep_stone.rs").as_deref(), Some("voxel-block-deep-stone"));
        assert_eq!(key_of_file(DRAWING), None);
        assert_eq!(key_of_file("crates/evani-procedural-lib/src/rocks.rs"), None);
    }

    fn git(d: &Path, a: &[&str]) -> String {
        let o = std::process::Command::new("git").args(a).current_dir(d).output().unwrap();
        assert!(o.status.success(), "git {a:?}: {}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8_lossy(&o.stdout).trim().to_string()
    }

    /// The pack's gate on a real round: a plain registered block passes; a
    /// scaled one, an unregistered one and a change to the drawing are refused
    /// with their own codes; a round of anything else is never read.
    #[test]
    fn the_pack_gate_refuses_a_scaled_or_unregistered_voxel_block() {
        let d = scratch("gate");
        for a in [&["init", "-q"][..], &["config", "user.email", "t@t"], &["config", "user.name", "t"], &["config", "core.autocrlf", "false"]] {
            git(&d, a);
        }
        std::fs::write(d.join(DRAWING), "// drawing\n").unwrap();
        git(&d, &["add", "-A"]);
        git(&d, &["commit", "-qm", "base"]);
        let base = git(&d, &["rev-parse", "HEAD"]);
        let stone = include_str!("../../../crates/evani-procedural-lib/src/voxel_block_stone.rs");
        let commit = |text: &str, file: &str| {
            std::fs::write(d.join(BLOCK_DIR).join(file), text).unwrap();
            git(&d, &["add", "-A"]);
            git(&d, &["commit", "-qm", "round"]);
            git(&d, &["rev-parse", "HEAD"])
        };
        let ok = commit(stone, "voxel_block_stone.rs");
        assert!(check_voxel_block(&d, &base, &ok, "r1", "voxel-block-stone@WK08", "voxel-block-stone").is_ok());
        // Another item that doesn't touch voxel files is never read.
        assert!(check_voxel_block(&d, &ok, &ok, "r1", "rocks-pebbles@WK08", "rocks-pebbles").is_ok());
        let scaled = commit(&stone.replace("glow: 0.0", "glow: 0.0 * 1.2"), "voxel_block_stone.rs");
        assert_eq!(check_voxel_block(&d, &base, &scaled, "r2", "voxel-block-stone@WK08", "voxel-block-stone").unwrap_err().code(), Some("voxel-size"));
        let huge = commit(&stone.replace("Size::Large", "Size::Huge"), "voxel_block_stone.rs");
        assert_eq!(check_voxel_block(&d, &base, &huge, "r3", "voxel-block-stone@WK08", "voxel-block-stone").unwrap_err().code(), Some("voxel-size"));
        let chalk = commit(&stone.replace("stone", "chalk"), "voxel_block_chalk.rs");
        assert_eq!(check_voxel_block(&d, &ok, &chalk, "r4", "voxel-block-chalk@WK08", "voxel-block-chalk").unwrap_err().code(), Some("voxel-unregistered"));
        // A round of another item that slips in a voxel file is held to the same rules.
        assert_eq!(check_voxel_block(&d, &ok, &chalk, "r4", "rocks-pebbles@WK08", "rocks-pebbles").unwrap_err().code(), Some("voxel-unregistered"));
        std::fs::write(d.join(DRAWING), "// drawing, scaled\n").unwrap();
        git(&d, &["add", "-A"]);
        git(&d, &["commit", "-qm", "drawing"]);
        let drawn = git(&d, &["rev-parse", "HEAD"]);
        assert_eq!(check_voxel_block(&d, &chalk, &drawn, "r5", "rocks-pebbles@WK08", "rocks-pebbles").unwrap_err().code(), Some("voxel-size"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
