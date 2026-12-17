//! `cargo xtask commons`: Evani.commons asset versions (docs/EVANI_COMMONS.md).
//!
//! An asset version is one procedural library asset in one art style, as an
//! Asset Studio round left it: its code change against the engine commit it
//! was built on, the live params of its scored picture, its independent score
//! and the pictures. This module packs one into a small `evani-commons/1`
//! folder (`export`), checks one (`verify`), adopts one into a project
//! (`import`: a 3-way merge per file, all or nothing) and answers the share
//! hint (`gate`).
//!
//! Trusted models replace the server's scoring (2026-11-17, docs/EVANI_COMMONS.md
//! section 4): `export` packs only a CERTIFIED round, made and scored by models
//! on the one allowlist (`tools/evani-commons-tab/trusted-models.js`, read by
//! `commons_trust.rs`) against the item's reference picture. Evani.app takes it
//! as a user upload that waits for the owner's approval on the website.
//!
//! Nothing here uploads anything: Evani.App does, and only through the tab. Package pictures stay in the package folder: the importer
//! writes only source files, so they never reach a game's download.

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const FORMAT: &str = "evani-commons/1";
pub(crate) const ADOPTED_FORMAT: &str = "evani-commons-adopted/1";
const MAX_FILES: usize = 64;
const MAX_FILE: u64 = 2 * 1024 * 1024;
const MAX_ORIGINAL: u64 = 8 * 1024 * 1024;
const MAX_TOTAL: u64 = 12 * 1024 * 1024;
const REF_MAX_SIDE: u32 = 1600;
const ROUND_MAX_SIDE: u32 = 1024;
const MAX_PICTURES: usize = 6;
const JPEG_QUALITY: u8 = 85;

/// Where a package's code may go: the procedural library, its base, the
/// material crates the library's assets paint with, the grass module and the
/// proof game's dev scenes. Anything else stays out of a package.
pub const ALLOWED_DIRS: &[&str] = &[
    "crates/evani-procedural-lib/",
    "crates/evani-procedural/",
    "crates/evani-material-recipes/",
    "crates/evani-material-nature/",
    "crates/evani-material-proc/",
    "crates/evani-material-layers/",
    "crates/evani-grass/",
    "examples/proc-field/",
];
pub const ALLOWED_FILES: &[&str] = &["catalog/procedural/library.json"];
const TEXT_EXT: &[&str] = &["rs", "wgsl", "toml", "json", "md"];

/// Added Rust lines may not use these: shared code is built on the adopter's
/// PC and on the server, and the procedural library needs none of them.
const DENY: &[(&str, &str)] = &[
    ("std::process", "runs other programs"),
    ("Command::new", "runs other programs"),
    ("std::net", "opens network connections"),
    ("TcpStream", "opens network connections"),
    ("UdpSocket", "opens network connections"),
    ("std::fs", "reads or writes files"),
    ("std::env", "reads the environment"),
    ("std::os", "makes operating-system calls"),
    ("std::ffi", "calls foreign code"),
    ("extern\"", "calls foreign code"),
    ("#[link", "links native code"),
    ("#[no_mangle]", "exports native symbols"),
    ("#[unsafe(", "exports native symbols"),
    ("include!(", "pulls in other files"),
    ("asm!(", "runs raw machine code"),
    ("libc::", "makes operating-system calls"),
    ("winapi::", "makes operating-system calls"),
    ("windows_sys::", "makes operating-system calls"),
];
const DENY_STD_GROUP: &[&str] = &["process", "net", "fs", "env", "os", "ffi"];

pub fn usage() -> &'static str {
    "  cargo xtask commons export --asset <key> [--style photoreal] [--commit <ref>|--branch <ref>] [--onto <ref>] [--base <ref>]\n                 --score <0-5> --independent --reviewer-model <m> [--reviewer-account <a>] [--reviewed-at <iso>] --author-model <m|unknown> [--summary <s>]\n                 [--column N] [--round N] [--reference <png|jpg>] [--reference-original <png>] [--reference-generator <g>] [--reference-prompt <p>] [--reference-made <iso>]\n                 --locked-sha256 <hex> --prompt-id <id> --prompt-version <n> --prompt-sha256 <hex> [--reviewer-thread <t>] [--author-thread <t>]   (tab 1.5.89: certified = a trusted reviewer, the certified prompt, the locked image)\n                 [--picture [r<R>v<V>=]<png|jpg>]... [--params <json file>] [--scene <feature> --view-param <p> --views 0,1 --size WxH]\n                 [--area official|community] [--based-on <hash12>] [--author <name>] [--out <folder>]\n                 [--stats <stats.json from `commons stats`> (left out: export counts natively, same count)] [--triangle-budget <n> --budget-kind <object|landscape|sky-water> (the item card's)] [--leave-out <examples/proc-field/... file>]... [--categories <round categories.json>] [--setup <round<N>-setup.json from tools/studio/scene-setup.mjs> [--judged-as object|scene|behaviour] [--item <the item card json>]] [--dry-run] [--local-only: for Load in Evani.dev, not certified, never sent]   (Evani.commons: pack one asset version, with the server's preflight; a round already folded into the main branch packs as the main-branch commit that holds it; never uploads)\n  cargo xtask commons load-plan <package folder> | --material <id> [--style photoreal] [--out <folder>]   (the item's load plan beside its package: how to open it in Evani.dev with every block under it; export writes it with each package)\n  cargo xtask commons load <plan.load.json | package folder>... [--no-repair]   (load each plan in the engine: the render app built natively with its features, the item placed with its blocks, no error logged; a missing, stale or unusable plan is written anew first)\n  cargo xtask commons load-scan [--repair] [<pack output folder>...]   (every package's and material's load plan checked by the rules Evani.App's load uses, app.features included; --repair writes each bad one anew)\n  cargo xtask commons submission <package folder> [--write] [--json]   (the check Evani.App's submit tool runs: the package verified, proved importable at its own engine commit, and its pending-approval record with the trust block, or the refusal; never uploads)\n  cargo xtask commons importable <folder> [--at <commit>] [--json]   (what packs, imports: the importer's own plan against that commit's files read from git, default the package's own engine commit; no checkout, no build)\n  cargo xtask commons verify <folder>   (content hash, allowed paths, code safety, patch consistency)\n  cargo xtask commons import <folder> [--worktree <checkout>|--root <project>] [--dry-run] [--server-score <x>] [--version-id <hash12>] [--check|--no-check] [--json]   (adopt: 3-way merge per file, all or nothing; importing the same version again answers `already` and writes nothing)\n  cargo xtask commons pack --round <bundle.json> [--out <folder>] [--dry-run] [--json]   (one round packed from its own record, Evani.App's round bundle: the code from its recorded commit and merge base, so the same before and after its fold; the pictures and the reference by the hashes it recorded; its recorded triangle count, never counted here. --dry-run on a bundle with no review yet is the build's preflight. No local mode; never uploads)\n  cargo xtask commons fold --round <bundle.json> | --package <folder> [--server-score <x>] [--version-id <hash12>]  [--main <branch>] [--no-check] [--json]   (one round, or with --package one version downloaded from Evani.app, folded into the main branch by one command: one lock a dead fold can't leave behind, the merge in a worktree of its own, the project's check, the branch moved by compare-and-swap, the main checkout's files updated only where nothing is uncommitted, the block's entry in catalog/procedural/commons.json and the DECISIONS line. Run twice it answers `already`; it decides nothing about quality)\n  cargo xtask commons status [--json]   (the local index: every block the library holds, with its recorded version, the main-branch commit that holds it and its score; read only. With --json every commons answer is one JSON line, the last of standard output: docs/EVANI_COMMONS.md \"One answer\")
  cargo xtask commons locked-ref --asset <key> [--style photoreal] --sha256 <hex> [--site <api>]   (Evani.app's locked reference into .evani/commons/locked/<asset>/<style>/: from the project's history, else read from the public API; checked by hash, never uploads)\n  cargo xtask commons stats --asset <key> [--style WK01..WK24] [--root <checkout>] --out <round<N>-stats.json>   (the triangle count for --stats, counted natively: no render app, no browser)
  cargo xtask commons stats --asset <key> [--style WK01..WK24] [--root <checkout>] --out <round<N>-stats.json>   (the triangle count for --stats, counted natively: no render app, no browser)"
}

pub fn cmd_commons(root: &Path, args: &[String]) -> Result<(), String> {
    let rest = args.get(1..).unwrap_or(&[]);
    match args.first().map(String::as_str) {
        Some("export") => {
            let o = ExportOpts::from_args(root, rest)?;
            let r = export(&o)?;
            println!("{}", r.report);
            if o.dry_run {
                let name = r.dir.file_name().map(|n| n.to_string_lossy().into_owned());
                println!(
                    "commons export --dry-run: {} ({}), not kept",
                    name.unwrap_or_default(),
                    r.content_hash
                );
            } else {
                println!("commons export: {} ({})", r.dir.display(), r.content_hash);
            }
            Ok(())
        }
        Some("verify") => {
            let dir = positional(rest).ok_or("commons verify <folder>")?;
            let p = verify(Path::new(&dir))?;
            println!("{}", p.summary());
            println!("commons verify: ok ({})", p.content_hash);
            Ok(())
        }
        Some("import") => {
            // One answer (docs/EVANI_COMMONS.md "One answer"): what Evani.App's sync reads.
            if has(rest, "--json") {
                let (o, text) = match import_args(root, rest) {
                    Ok((dir, o)) => import_outcome(&dir, &o, &run_check),
                    Err(e) => (crate::commons_outcome::Outcome::from_words(crate::commons_outcome::Cmd::Import, &e), String::new()),
                };
                std::process::exit(crate::commons_outcome::finish(&o, true, &text))
            }
            let (dir, o) = import_args(root, rest)?;
            let r = import(&dir, &o, &run_check)?;
            println!("{}", r.report);
            println!(
                "commons import: {} written, {} already as the version, {} merged",
                r.written.len(),
                r.already.len(),
                r.merged.len()
            );
            Ok(())
        }
        Some("submission") => crate::commons_trust::cmd_submission(root, rest),
        Some("importable") => {
            let dir = positional(rest).ok_or("commons importable <folder> [--at <commit>] [--json]")?;
            let at = opt(rest, "--at");
            let r = importable(root, Path::new(&dir), at.as_deref());
            if has(rest, "--json") {
                let v = match &r {
                    Ok(i) => json!({ "importable": true, "at": i.at, "at_base": i.at_base, "written": i.written, "already": i.already, "merged": i.merged }),
                    Err(e) => json!({ "importable": false, "why": e }),
                };
                println!("{v}");
                return r.map(|_| ());
            }
            let i = r?;
            println!(
                "commons importable: yes at engine {}{}: {} file(s) written, {} already as the version, {} merged",
                &i.at[..12],
                if i.at_base { " (its own engine commit)" } else { "" },
                i.written.len(),
                i.already.len(),
                i.merged.len()
            );
            Ok(())
        }
        Some("stats") => crate::commons_stats::cmd(root, rest),
        // One round, packed from its own record (docs/EVANI_COMMONS.md "Pack a round").
        Some("pack") => {
            let (o, text) = crate::commons_pack::run(root, rest);
            std::process::exit(crate::commons_outcome::finish(&o, has(rest, "--json"), &text))
        }
        // One round, folded into the main branch (docs/EVANI_COMMONS.md "Fold a round").
        Some("fold") => {
            let (o, text) = crate::commons_fold::run(root, rest);
            std::process::exit(crate::commons_outcome::finish(&o, has(rest, "--json"), &text))
        }
        // This PC's copy of a block kept as its local version when live can't be taken over it.
        Some("keep-local") => {
            let (o, text) = crate::commons_keep::run(root, rest);
            std::process::exit(crate::commons_outcome::finish(&o, has(rest, "--json"), &text))
        }
        // This PC's own copy of a block's files, recorded with no round and no approved version.
        Some("own-copy") => {
            let (o, text) = crate::commons_own::run(root, rest);
            std::process::exit(crate::commons_outcome::finish(&o, has(rest, "--json"), &text))
        }
        // One name per block: resolve an id, or bring the project's record to one name.
        Some("ids") => {
            let (o, text) = crate::commons_fold::run_ids(root, rest);
            std::process::exit(crate::commons_outcome::finish(&o, has(rest, "--json"), &text))
        }
        // A re-recorded block's old and new ids, proved one code (docs/EVANI_COMMONS.md "Recorded from: the code proof"): read only.
        Some("recorded-from") => {
            let (o, text) = crate::commons_recorded::run(root, rest);
            std::process::exit(crate::commons_outcome::finish(&o, has(rest, "--json"), &text))
        }
        // Evani.App's block.needed call: one new voxel block or material id into catalog/voxel-registry.json (the only way in).
        Some("block-needed") => {
            let (o, text) = crate::commons_voxel::run_needed(root, rest);
            std::process::exit(crate::commons_outcome::finish(&o, has(rest, "--json"), &text))
        }
        // The local index (docs/EVANI_COMMONS.md "One answer"): read only.
        Some("status") => {
            let o = crate::commons_outcome::status(root);
            std::process::exit(crate::commons_outcome::finish(&o, has(rest, "--json"), &crate::commons_outcome::status_words(&o)))
        }
        // The owner's pinned blocks as a game's hard list (docs/EVANI_COMMONS.md "Pinned recipes").
        Some("recipe") => {
            let (o, text) = crate::commons_recipe::run(root, rest);
            std::process::exit(crate::commons_outcome::finish(&o, has(rest, "--json"), &text))
        }
        // The generator registry (docs/COMMONS_REGISTRY.md): manifests, configure, run, versions, records.
        Some("registry") => crate::commons_registry_cli::cmd(root, rest),
        Some("load-plan") => crate::commons_load::cmd(root, rest),
        Some("load") => crate::commons_load::cmd_load(root, rest),
        Some("load-scan") => crate::commons_load::cmd_scan(root, rest),
        // A scene's fly-around web build from its load plan (docs/SCENES.md "Free-fly").
        Some("fly") => {
            // `--all-live`: every live scene's site and index.json (docs/SCENES.md "Every live scene's fly site").
            let (o, text) = if has(rest, "--all-live") { crate::commons_fly_live::run(root, rest) } else { crate::commons_fly::run(root, rest) };
            std::process::exit(crate::commons_outcome::finish(&o, has(rest, "--json"), &text))
        }
        // Community scenes (docs/SCENES.md "Community scenes"): the owner's own scene, composed into a free-fly build.
        Some("scene") => crate::commons_scene::cmd(root, rest),
        Some("locked-ref") => {
            let asset = opt(rest, "--asset").ok_or("commons locked-ref --asset <key> [--style photoreal] --sha256 <hex> [--site <api>]")?;
            let style = opt(rest, "--style").unwrap_or_else(|| "photoreal".into());
            let sha = opt(rest, "--sha256").ok_or("commons locked-ref: --sha256 <Evani.app's locked reference hash>")?;
            let site = opt(rest, "--site").unwrap_or_else(|| PUBLIC_API.into());
            let r = fetch_locked(root, &asset, &style, &sha, &site)?;
            println!("{}", json!({ "path": r.path, "sha256": sha.to_ascii_lowercase(), "from": r.from }));
            println!("commons locked-ref: {} ({})", r.path, r.from);
            Ok(())
        }
        _ => Err(format!(
            "usage:\n{}\n  cargo xtask {}\n  cargo xtask {}   (one name per block: a material's short library id is an alias of its long catalogue id)\n  cargo xtask {}   (this PC's copy kept as the block's local version when live can't be taken over it; never packed or sent)\n  cargo xtask {}   (this PC's own copy of a block's own files, recorded with no round and no approved version; never packed or sent)\n{}\n{}\n{}",
            usage(),
            crate::commons_recipe::USAGE,
            crate::commons_fold::MIGRATE_USAGE,
            crate::commons_keep::USAGE,
            crate::commons_own::USAGE,
            crate::commons_registry_cli::usage(),
            crate::commons_scene::usage(),
            crate::commons_recorded::USAGE
        )),
    }
}

// ---------- arguments ----------

fn opt(args: &[String], k: &str) -> Option<String> {
    let i = args.iter().position(|a| a == k)?;
    args.get(i + 1).filter(|v| !v.starts_with("--")).cloned()
}
fn opts(args: &[String], k: &str) -> Vec<String> {
    args.iter()
        .enumerate()
        .filter(|(_, a)| *a == k)
        .filter_map(|(i, _)| args.get(i + 1).cloned())
        .collect()
}
fn has(args: &[String], k: &str) -> bool {
    args.iter().any(|a| a == k)
}
fn positional(args: &[String]) -> Option<String> {
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
            continue;
        }
        if a.starts_with("--") {
            skip = !matches!(a.as_str(), "--dry-run" | "--check" | "--no-check" | "--json" | "--independent");
            continue;
        }
        return Some(a.clone());
    }
    None
}
/// `commons import`'s arguments: the package folder and how to adopt it.
/// `--worktree <dir>` (or the older `--root`) is the checkout it imports into.
pub fn import_args(root: &Path, rest: &[String]) -> Result<(PathBuf, ImportOpts), String> {
    let dir = positional(rest).ok_or("usage: commons import <folder> [--worktree <checkout>|--root <project>] [--dry-run] [--server-score <x>] [--version-id <hash12>] [--check|--no-check] [--json]")?;
    let target = opt(rest, "--worktree")
        .or_else(|| opt(rest, "--root"))
        .map(PathBuf::from)
        .unwrap_or_else(|| root.to_path_buf());
    // `--no-check` states the default out loud (Evani.App's library
    // builder passes it; `library build` checks the result after).
    if has(rest, "--check") && has(rest, "--no-check") {
        return Err("commons import: --check and --no-check together".into());
    }
    // E-12: taking a version over a differing copy, and saying why it differs, are the
    // main branch's (one commit, the owner's uncommitted files guarded): fold --package.
    if has(rest, "--over-local") || has(rest, "--explain") {
        return Err("commons import: --over-local and --explain are options of `commons fold --package <folder>`, which adopts into the main branch".into());
    }
    let o = ImportOpts {
        root: target,
        dry_run: has(rest, "--dry-run"),
        server_score: opt(rest, "--server-score")
            .map(|s| parse_score(&s))
            .transpose()?,
        version_id: opt(rest, "--version-id"),
        check: has(rest, "--check"),
        when: opt(rest, "--when"),
        over_local: false,
    };
    Ok((PathBuf::from(dir), o))
}

pub(crate) fn parse_score(s: &str) -> Result<f64, String> {
    let v: f64 = s
        .trim()
        .parse()
        .map_err(|_| format!("score `{s}`: a number from 0 to 5"))?;
    if !(0.0..=5.0).contains(&v) || (v * 2.0).fract() != 0.0 {
        return Err(format!("score `{s}`: 0 to 5 in half stars"));
    }
    Ok(v)
}

// ---------- paths and code safety ----------

/// Why a path may not travel in a package, or None when it may.
pub fn path_problem(p: &str) -> Option<String> {
    if p.is_empty() || p.len() > 200 {
        return Some(format!("`{p}`: not a usable path"));
    }
    if !p
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"._-/".contains(&b))
    {
        return Some(format!(
            "`{p}`: only plain letters, digits, `.`, `_`, `-` and `/` in paths"
        ));
    }
    if p.starts_with('/') || p.split('/').any(|s| s.is_empty() || s == "." || s == "..") {
        return Some(format!("`{p}`: not a plain relative path"));
    }
    let name = p.rsplit('/').next().unwrap_or(p);
    if name == "Cargo.lock" {
        return Some(format!("`{p}`: a Cargo.lock never travels in a package"));
    }
    if name == "build.rs" {
        return Some(format!(
            "`{p}`: build scripts never travel in a package (they run on the adopter's PC)"
        ));
    }
    let ext = name.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
    if !TEXT_EXT.contains(&ext) {
        return Some(format!(
            "`{p}`: only text source files travel (.rs, .wgsl, .toml, .json, .md)"
        ));
    }
    if !(ALLOWED_FILES.contains(&p) || ALLOWED_DIRS.iter().any(|d| p.starts_with(d))) {
        return Some(format!(
            "`{p}`: outside the procedural library and material crates"
        ));
    }
    None
}

fn is_word_at(line: &str, i: usize, w: &str) -> bool {
    let b = line.as_bytes();
    let before = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
    let j = i + w.len();
    let after = j >= b.len() || !(b[j].is_ascii_alphanumeric() || b[j] == b'_');
    before && after
}
fn has_word(line: &str, w: &str) -> bool {
    line.match_indices(w).any(|(i, _)| is_word_at(line, i, w))
}

/// What an added Rust line may not do, if anything.
pub fn line_problem(line: &str) -> Option<&'static str> {
    let t = line.trim_start();
    if t.starts_with("//") {
        return None;
    }
    let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    for (tok, why) in DENY {
        if compact.contains(tok) {
            return Some(why);
        }
    }
    if has_word(line, "unsafe") {
        return Some("uses unsafe code");
    }
    if (compact.contains("include_str!(") || compact.contains("include_bytes!("))
        && compact.contains("..")
    {
        return Some("pulls in files from outside its crate");
    }
    // `use std::{fs, process}` and the like.
    if let Some(i) = compact.find("std::{") {
        let inner = &compact[i + 6..];
        let inner = inner.split('}').next().unwrap_or(inner);
        if inner
            .split(',')
            .any(|n| DENY_STD_GROUP.contains(&n.split("::").next().unwrap_or(n)))
        {
            return Some("uses the standard library's files, processes, network or environment");
        }
    }
    None
}

/// A Cargo.toml may change only its `[features]` table: no new dependencies,
/// no build or proc-macro crates, no new or removed crates.
pub fn cargo_toml_problem(path: &str, base: Option<&[u8]>, after: Option<&[u8]>) -> Option<String> {
    let (Some(b), Some(a)) = (base, after) else {
        return Some(format!("`{path}`: a package may not add or remove a crate"));
    };
    let parse = |x: &[u8]| -> Option<toml::Table> {
        let mut t: toml::Table = std::str::from_utf8(x).ok()?.parse().ok()?;
        t.remove("features");
        Some(t)
    };
    match (parse(b), parse(a)) {
        (Some(x), Some(y)) if x == y => None,
        (Some(_), Some(_)) => Some(format!(
            "`{path}`: a package may change only the [features] table of a Cargo.toml"
        )),
        // Which side: a base the main branch broke (a union merge that lost a
        // line) is mended by merging the fixed main branch in, not in the round.
        (None, _) => Some(format!(
            "`{path}`: the base copy (the main-branch copy the change was built on) is not a readable Cargo.toml: merge the main branch in again once it parses there"
        )),
        _ => Some(format!("`{path}`: the changed copy is not a readable Cargo.toml")),
    }
}

// ---------- the server's own preflight, mirrored ----------
//
// Evani.App and the Evani.commons server both run `patchProblems`, the
// triangle budget and the engine pack check (Evani.App's
// platform/protocol/commons.ts). The packer runs the same rules before a
// package is made, so a refusal is caught here with a plain reason instead
// of costing one of the day's server checks.

/// The first engine commit with the server's render app as the server builds
/// it (examples/proc-field/apps/commons-render): a package on an older base
/// can't be built by the server ("the build failed", Cube r6 on 5f1dd26e).
pub const RENDER_APP_COMMIT: &str = "ea0dd44064fab2bde6084ad3c877e08a68349e92";
/// The dev scene: kept for adopters, never in the server's build
/// (`DEV_SCENE_PREFIX`); the only files `--leave-out` may drop.
pub const DEV_SCENE_PREFIX: &str = "examples/proc-field/";
/// The tier the server renders and counts triangles at (`COMMONS_RENDER_TIER`).
pub const RENDER_TIER: &str = "high";
/// The upload rules' flat model limit (`MAX_TRIANGLES`).
pub const MAX_TRIANGLES: u64 = 100_000;
/// Budgets by asset kind (`TRIANGLE_BUDGETS`, the owner 2026-11-08), Low,
/// Medium, High, Ultra. Live on evani.app since 2026-11-08 13:57 UTC (Evani.App
/// 72e54307); `KIND_BUDGETS_LIVE` off would hold every kind to the flat
/// `MAX_TRIANGLES` again.
pub const TRIANGLE_BUDGETS: &[(&str, [u64; 4])] = &[
    ("object", [100_000, 100_000, 100_000, 100_000]),
    ("landscape", [50_000, 200_000, 500_000, 1_000_000]),
    ("sky-water", [25_000, 100_000, 250_000, 500_000]),
];
pub const KIND_BUDGETS_LIVE: bool = true;

/// Which budget an asset gets (`budgetKindOf`): from its catalogue class
/// only. A scene is a landscape, except a sky or a still-water surface; a
/// river, shoreline or waterfall carves the land, so it is a landscape.
pub fn budget_kind(ref_class: Option<&str>, category: &str, asset: &str) -> &'static str {
    if ref_class != Some("scene") {
        return "object";
    }
    let cat = category.to_ascii_lowercase();
    let sky = [
        "sky",
        "skies",
        "atmosphere",
        "weather",
        "cloud",
        "clouds",
        "fog",
        "mist",
    ];
    if sky.contains(&cat.as_str()) {
        return "sky-water";
    }
    if ["water", "ocean", "sea", "lake", "lakes"].contains(&cat.as_str()) {
        const LAND: &[&str] = &[
            "river",
            "rivers",
            "shore",
            "shores",
            "shoreline",
            "shorelines",
            "coast",
            "coasts",
            "coastline",
            "coastlines",
            "waterfall",
            "waterfalls",
            "delta",
            "deltas",
            "estuary",
            "estuaries",
            "stream",
            "streams",
            "creek",
            "creeks",
        ];
        let a = asset.to_ascii_lowercase();
        return if a.split('-').any(|w| LAND.contains(&w)) {
            "landscape"
        } else {
            "sky-water"
        };
    }
    "landscape"
}

/// The triangle limit for a kind at the render tier (`triangleBudget`), or
/// the flat limit while the kind budgets aren't live on the server.
pub fn triangle_budget(kind: &str, live: bool) -> u64 {
    if !live {
        return MAX_TRIANGLES;
    }
    let tier = ["low", "medium", "high", "ultra"]
        .iter()
        .position(|t| *t == RENDER_TIER)
        .unwrap_or(2);
    TRIANGLE_BUDGETS
        .iter()
        .find(|(k, _)| *k == kind)
        .or_else(|| TRIANGLE_BUDGETS.first())
        .map_or(MAX_TRIANGLES, |(_, b)| b[tier])
}

/// The server's triangle refusal, in its words (`triangleProblem`).
#[cfg(test)]
pub fn triangle_problem(triangles: u64, kind: &str, live: bool) -> Option<String> {
    let limit = triangle_budget(kind, live);
    if triangles <= limit {
        return None;
    }
    let n = group3;
    let what = kind_words(kind);
    Some(if live {
        format!(
            "The asset has {} triangles; the limit for {what} at the High tier is {}.",
            n(triangles),
            n(limit)
        )
    } else {
        format!(
            "The asset has {} triangles; the server's limit is {} (the budgets by kind aren't live on the server yet).",
            n(triangles),
            n(limit)
        )
    })
}

/// The kind's name in plain words (`BUDGET_KIND_LABELS`).
pub fn kind_words(kind: &str) -> &'static str {
    match kind {
        "landscape" => "a landscape",
        "sky-water" => "a sky, atmosphere or water surface",
        _ => "an object",
    }
}

/// The packer's whole triangle gate: no count, or a count over the limit, is a
/// refusal (the server refuses it for good and a package costs one of the
/// day's three checks). `limit` is the item card's own number when the tab
/// read it, else the built-in table's. Ok(note) for the report.
pub fn triangle_gate(
    triangles: Option<u64>,
    kind: &str,
    limit: Option<u64>,
    live: bool,
) -> Result<String, String> {
    let limit = limit.unwrap_or_else(|| triangle_budget(kind, live));
    let what = kind_words(kind);
    let Some(n) = triangles else {
        return Err(format!(
            "commons export refused (server preflight): no triangle count. The server refuses {what} over {} triangles at the {RENDER_TIER} tier for good, so the count is made first: export counts it natively when no --stats is given (the same count as `cargo xtask commons stats --asset <key> --out <file>`: no render app, no browser), or pass --stats <stats.json> from that command.",
            group3(limit)
        ));
    };
    if n > limit {
        return Err(format!(
            "commons export refused (server preflight): {} triangles; the limit for {what} is {}. The server refuses it for good, so it is not packed. The column must bring the asset within the budget; never cut it down by hand to pass.",
            group3(n),
            group3(limit)
        ));
    }
    Ok(format!(
        "triangles: {n} at the {RENDER_TIER} tier, within the server's {limit} for {kind}"
    ))
}

/// 1234567 -> "1,234,567".
fn group3(x: u64) -> String {
    let s = x.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Why an engine base can't go to the server: it is older than the render
/// app the server builds (`has_render_app`: the base contains
/// `RENDER_APP_COMMIT`; None when git couldn't tell).
pub fn engine_base_problem(base: &str, has_render_app: Option<bool>) -> Option<String> {
    match has_render_app {
        Some(false) => Some(format!(
            "the engine base {} is older than the server's render app ({}): the server can't build it (\"the build failed\"). Merge the main branch into the round's branch and pack that commit (a round already folded into the main branch packs by itself as the main-branch commit that holds it: give it with --commit and no --base)",
            &base[..12.min(base.len())],
            &RENDER_APP_COMMIT[..8]
        )),
        _ => None,
    }
}

/// One file's section of a git diff, as the server splits it (`splitPatch`).
#[derive(Debug, Clone, Default)]
pub struct ServerFile {
    pub path: String,
    pub old_path: String,
    pub text: String,
    pub added: Vec<String>,
    pub removed: Vec<String>,
}

fn strip_ab(p: &str) -> String {
    let p = p
        .strip_prefix('"')
        .and_then(|x| x.strip_suffix('"'))
        .unwrap_or(p);
    p.strip_prefix("a/")
        .or_else(|| p.strip_prefix("b/"))
        .unwrap_or(p)
        .to_string()
}

/// `diff --git A B` with each side a plain word or a quoted path.
fn git_header(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix("diff --git ")?;
    let word = |s: &str| -> Option<(String, usize)> {
        if let Some(q) = s.strip_prefix('"') {
            let end = q.find('"')?;
            (end > 0).then(|| (s[..end + 2].to_string(), end + 2))
        } else {
            let end = s.find(char::is_whitespace).unwrap_or(s.len());
            (end > 0).then(|| (s[..end].to_string(), end))
        }
    };
    let (a, n) = word(rest)?;
    let rest = rest[n..].strip_prefix(' ')?;
    let (b, m) = word(rest)?;
    (m == rest.len()).then_some((a, b))
}

/// Splits a git diff into its files the way the server does.
pub fn server_split(diff: &str) -> Result<Vec<ServerFile>, String> {
    if diff.trim().is_empty() {
        return Ok(vec![]);
    }
    let text = diff.replace("\r\n", "\n");
    let mut files: Vec<ServerFile> = vec![];
    let mut cur: Option<ServerFile> = None;
    let mut buf: Vec<&str> = vec![];
    let flush = |cur: &mut Option<ServerFile>, buf: &mut Vec<&str>, files: &mut Vec<ServerFile>| {
        if let Some(mut f) = cur.take() {
            f.text = format!("{}\n", buf.join("\n"));
            files.push(f);
        }
        buf.clear();
    };
    for line in text.split('\n') {
        if let Some((a, b)) = git_header(line) {
            flush(&mut cur, &mut buf, &mut files);
            cur = Some(ServerFile {
                path: strip_ab(&b),
                old_path: strip_ab(&a),
                ..Default::default()
            });
            buf.push(line);
            continue;
        }
        let Some(f) = cur.as_mut() else {
            if !line.trim().is_empty() {
                return Err(
                    "patch.diff must be a git diff: every file starts with \"diff --git\"."
                        .into(),
                );
            }
            continue;
        };
        buf.push(line);
        if let Some(p) = line
            .strip_prefix("+++ ")
            .or_else(|| line.strip_prefix("--- "))
        {
            let p = p.trim();
            if p != "/dev/null" {
                if line.starts_with("+++ ") {
                    f.path = strip_ab(p);
                } else {
                    f.old_path = strip_ab(p);
                }
            }
            continue;
        }
        if let Some(l) = line.strip_prefix('+') {
            f.added.push(l.to_string());
        } else if let Some(l) = line.strip_prefix('-') {
            f.removed.push(l.to_string());
        }
    }
    flush(&mut cur, &mut buf, &mut files);
    Ok(files)
}

/// `\s*,?\s*(?:#.*)?$`: what may follow a feature list's value.
fn feature_tail(s: &str) -> bool {
    let s = s.trim_start();
    let s = s.strip_prefix(',').unwrap_or(s).trim_start();
    s.is_empty() || s.starts_with('#')
}

/// A Cargo.toml line the server takes as a feature-list line (`FEATURE_LINE`):
/// a comment, `[features]`, `name = [ ...`, ONE quoted entry, a closing `]`
/// or a blank line. Several quoted entries on one line are refused.
pub fn feature_line(l: &str) -> bool {
    let l = l.strip_suffix('\r').unwrap_or(l);
    let t = l.trim_start();
    if t.is_empty() || t.starts_with('#') || t == "[features]" {
        return true;
    }
    if let Some(after) = t.strip_prefix(']') {
        let a = after.trim_start();
        return a.is_empty() || a == ",";
    }
    if let Some(q) = t.strip_prefix('"') {
        return q.find('"').is_some_and(|e| feature_tail(&q[e + 1..]));
    }
    let name_end = t
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .unwrap_or(t.len());
    if name_end == 0 {
        return false;
    }
    let Some(rest) = t[name_end..].trim_start().strip_prefix('=') else {
        return false;
    };
    let Some(rest) = rest.trim_start().strip_prefix('[') else {
        return false;
    };
    match rest.find([']', '{', '}', '=']) {
        None => true,
        Some(i) if rest[i..].starts_with(']') => feature_tail(&rest[i + 1..]),
        Some(_) => false,
    }
}

/// `\bname\s*!` in a line.
fn macro_at(line: &str, name: &str) -> bool {
    let b = line.as_bytes();
    line.match_indices(name).any(|(i, _)| {
        let before = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
        let after = &line[i + name.len()..];
        let next_word = after
            .bytes()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_');
        before && !next_word && after.trim_start().starts_with('!')
    })
}

/// `#\s*!?\s*\[\s*name\b` in a line.
fn attr_at(line: &str, name: &str) -> bool {
    let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    ["#[", "#!["].iter().any(|open| {
        let pat = format!("{open}{name}");
        compact.match_indices(&pat).any(|(i, _)| {
            !compact[i + pat.len()..]
                .bytes()
                .next()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_')
        })
    })
}

/// What an added Rust line uses that the server refuses (`FORBIDDEN_CODE`),
/// comments included (the server reads every added line).
pub fn server_code_hit(line: &str) -> Option<&'static str> {
    let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    for (tok, name) in [
        ("std::process", "std::process"),
        ("Command::new", "Command::new"),
        ("std::net", "std::net"),
        ("std::fs", "std::fs"),
        ("std::env", "std::env"),
    ] {
        if compact.contains(tok) {
            return Some(name);
        }
    }
    if has_word(line, "unsafe") {
        return Some("unsafe");
    }
    let extern_c = line.match_indices("extern").any(|(i, _)| {
        let after = &line[i + 6..];
        is_word_at(line, i, "extern")
            && after.starts_with(char::is_whitespace)
            && after.trim_start().starts_with('"')
    });
    if extern_c {
        return Some("extern \"…\"");
    }
    if attr_at(line, "link") {
        return Some("#[link]");
    }
    if attr_at(line, "path") {
        return Some("#[path]");
    }
    if ["include", "include_str", "include_bytes"]
        .iter()
        .any(|m| macro_at(line, m))
    {
        return Some("include!");
    }
    if macro_at(line, "env") || macro_at(line, "option_env") {
        return Some("env!");
    }
    if has_word(line, "proc_macro") {
        return Some("proc_macro");
    }
    if macro_at(line, "asm") || macro_at(line, "global_asm") {
        return Some("asm!");
    }
    None
}

fn server_allowed_path(p: &str) -> bool {
    let inside = ALLOWED_DIRS
        .iter()
        .chain([DEV_SCENE_PREFIX].iter())
        .any(|d| p.starts_with(d))
        || ALLOWED_FILES.contains(&p);
    inside && !p.split('/').any(|s| s.is_empty() || s == "." || s == "..")
}

/// Every reason the server (and Evani.App before sending) would refuse this
/// patch, in its own words (`patchProblems`); empty when it takes it.
pub fn server_patch_problems(diff: &str) -> Vec<String> {
    let files = match server_split(diff) {
        Ok(f) => f,
        Err(e) => return vec![e],
    };
    let mut out: Vec<String> = vec![];
    let mut push = |s: String| {
        if !out.contains(&s) {
            out.push(s);
        }
    };
    let starts = |text: &str, heads: &[&str]| {
        text.split('\n')
            .any(|l| heads.iter().any(|h| l.starts_with(h)))
    };
    for f in &files {
        let mut seen = vec![&f.path];
        if f.old_path != f.path {
            seen.push(&f.old_path);
        }
        for p in seen {
            if !server_allowed_path(p) {
                push(format!("The patch changes {p}, which is outside the engine folders an Evani.commons version may change."));
            }
        }
        let name = f.path.rsplit('/').next().unwrap_or(&f.path);
        if name == "build.rs" {
            push(format!(
                "The patch adds or changes {}: build scripts aren’t allowed.",
                f.path
            ));
        }
        if name == "Cargo.lock" {
            push("The patch changes Cargo.lock, which isn’t allowed.".into());
        }
        if starts(&f.text, &["GIT binary patch", "Binary files "]) {
            push(format!(
                "The patch has a binary change in {}, which isn’t allowed.",
                f.path
            ));
        }
        if starts(
            &f.text,
            &[
                "new file mode 12",
                "old mode 12",
                "new mode 12",
                "deleted file mode 12",
            ],
        ) {
            push(format!(
                "The patch makes {} a link, which isn’t allowed.",
                f.path
            ));
        }
        if name == "Cargo.toml" && f.added.iter().chain(&f.removed).any(|l| !feature_line(l)) {
            push(format!(
                "The patch changes more than the features in {}.",
                f.path
            ));
        }
        if f.path.ends_with(".rs")
            && let Some(hit) = f.added.iter().find_map(|l| server_code_hit(l))
        {
            push(format!(
                "The patch adds {hit} in {}, which an Evani.commons version may not use.",
                f.path
            ));
        }
    }
    out
}

/// The catalogue class of `key` in a library.json text: the asset's own
/// `ref_class`, else its category's.
fn library_ref_class(text: &[u8], key: &str) -> Option<String> {
    let v: Value = serde_json::from_slice(text).ok()?;
    for c in v.get("categories")?.as_array()? {
        for a in c.get("assets")?.as_array()? {
            if a.get("feature").and_then(Value::as_str) == Some(key) {
                return a
                    .get("ref_class")
                    .or_else(|| c.get("ref_class"))
                    .and_then(Value::as_str)
                    .map(String::from);
            }
        }
    }
    None
}

// ---------- unified diffs ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Added,
    Deleted,
    Modified,
}
impl Status {
    fn name(self) -> &'static str {
        match self {
            Status::Added => "added",
            Status::Deleted => "deleted",
            Status::Modified => "modified",
        }
    }
}

#[derive(Debug, Clone)]
struct Hunk {
    old_start: usize,
    old_len: usize,
    /// (' ' | '-' | '+', the line with its line end, unless it had none).
    lines: Vec<(char, String)>,
}

#[derive(Debug, Clone)]
pub struct FilePatch {
    pub path: String,
    pub status: Status,
    hunks: Vec<Hunk>,
}
impl FilePatch {
    /// The added lines with their line number in the new file.
    pub fn added(&self) -> Vec<(usize, String)> {
        let mut out = vec![];
        for h in &self.hunks {
            let mut n = if h.old_len == 0 {
                h.old_start + 1
            } else {
                h.old_start
            };
            // The new side starts where the old one does, shifted by earlier hunks;
            // only relative numbers matter for messages, so count from the hunk.
            for (c, l) in &h.lines {
                match c {
                    '+' => {
                        out.push((n, l.trim_end_matches(['\n', '\r']).to_string()));
                        n += 1;
                    }
                    ' ' => n += 1,
                    _ => {}
                }
            }
        }
        out
    }
}

fn parse_range(s: &str) -> Result<(usize, usize), String> {
    let (a, b) = s.split_once(',').unwrap_or((s, "1"));
    let a = a.parse().map_err(|_| format!("bad hunk range `{s}`"))?;
    let b = b.parse().map_err(|_| format!("bad hunk range `{s}`"))?;
    Ok((a, b))
}

/// Read a `git diff` (text, no renames, no binaries).
pub fn parse_patch(text: &str) -> Result<Vec<FilePatch>, String> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut out: Vec<FilePatch> = vec![];
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        let bare = l.trim_end_matches(['\n', '\r']);
        if let Some(rest) = bare.strip_prefix("diff --git ") {
            let (a, b) = rest
                .split_once(" b/")
                .ok_or_else(|| format!("patch: unreadable header `{bare}`"))?;
            let a = a
                .strip_prefix("a/")
                .ok_or_else(|| format!("patch: unreadable header `{bare}`"))?;
            if a != b {
                return Err(format!(
                    "patch: `{a}` is renamed to `{b}`; renames never travel"
                ));
            }
            out.push(FilePatch {
                path: a.to_string(),
                status: Status::Modified,
                hunks: vec![],
            });
            i += 1;
            continue;
        }
        let Some(cur) = out.last_mut() else {
            if bare.is_empty() {
                i += 1;
                continue;
            }
            return Err(format!("patch: text before the first file: `{bare}`"));
        };
        if bare.starts_with("new file mode") {
            cur.status = Status::Added;
        } else if bare.starts_with("deleted file mode") {
            cur.status = Status::Deleted;
        } else if bare.starts_with("rename ")
            || bare.starts_with("copy ")
            || bare.starts_with("similarity")
        {
            return Err(format!(
                "patch: `{}` is renamed or copied; that never travels",
                cur.path
            ));
        } else if bare.starts_with("Binary files") || bare.starts_with("GIT binary patch") {
            return Err(format!(
                "patch: `{}` is a binary file; only text travels",
                cur.path
            ));
        } else if bare.starts_with("new mode") || bare.starts_with("old mode") {
            if bare.ends_with("120000") || bare.ends_with("160000") {
                return Err(format!("patch: `{}` is a link or a submodule", cur.path));
            }
        } else if let Some(p) = bare.strip_prefix("--- ") {
            if p != "/dev/null" && p.strip_prefix("a/") != Some(cur.path.as_str()) {
                return Err(format!("patch: `{p}` doesn't match `{}`", cur.path));
            }
        } else if let Some(p) = bare.strip_prefix("+++ ") {
            if p != "/dev/null" && p.strip_prefix("b/") != Some(cur.path.as_str()) {
                return Err(format!("patch: `{p}` doesn't match `{}`", cur.path));
            }
        } else if let Some(h) = bare.strip_prefix("@@ -") {
            let (ranges, _) = h
                .split_once(" @@")
                .ok_or_else(|| format!("patch: bad hunk `{bare}`"))?;
            let (old, new) = ranges
                .split_once(" +")
                .ok_or_else(|| format!("patch: bad hunk `{bare}`"))?;
            let (old_start, old_len) = parse_range(old)?;
            let (_, new_len) = parse_range(new)?;
            let (mut o, mut n) = (old_len, new_len);
            let mut hunk = Hunk {
                old_start,
                old_len,
                lines: vec![],
            };
            i += 1;
            while (o > 0 || n > 0) && i < lines.len() {
                let hl = lines[i];
                let c = hl.chars().next().unwrap_or(' ');
                let body = hl.get(1..).unwrap_or("").to_string();
                match c {
                    ' ' if o > 0 && n > 0 => {
                        o -= 1;
                        n -= 1;
                    }
                    '-' if o > 0 => o -= 1,
                    '+' if n > 0 => n -= 1,
                    '\\' => {
                        strip_newline(&mut hunk);
                        i += 1;
                        continue;
                    }
                    _ => return Err(format!("patch: `{}`: a hunk ends early", cur.path)),
                }
                hunk.lines.push((c, body));
                i += 1;
            }
            if o > 0 || n > 0 {
                return Err(format!("patch: `{}`: a hunk is cut short", cur.path));
            }
            if i < lines.len() && lines[i].starts_with('\\') {
                strip_newline(&mut hunk);
                i += 1;
            }
            cur.hunks.push(hunk);
            continue;
        }
        // `index ...` and anything else in a header: nothing to keep.
        i += 1;
    }
    Ok(out)
}

fn strip_newline(h: &mut Hunk) {
    if let Some((_, l)) = h.lines.last_mut()
        && l.ends_with('\n')
    {
        l.pop();
    }
}

/// Apply one file's patch to its exact base text. None: the file is deleted.
pub fn apply(base: Option<&[u8]>, fp: &FilePatch) -> Result<Option<Vec<u8>>, String> {
    let base = std::str::from_utf8(base.unwrap_or(b""))
        .map_err(|_| format!("`{}`: not UTF-8 text", fp.path))?;
    let src: Vec<&str> = base.split_inclusive('\n').collect();
    let mut out = String::with_capacity(base.len() + 1024);
    let mut pos = 0;
    for h in &fp.hunks {
        let start = if h.old_len == 0 {
            h.old_start
        } else {
            h.old_start.saturating_sub(1)
        };
        if start < pos || start > src.len() {
            return Err(format!(
                "`{}`: hunk at line {} is out of order",
                fp.path, h.old_start
            ));
        }
        for l in &src[pos..start] {
            out.push_str(l);
        }
        pos = start;
        for (c, l) in &h.lines {
            match c {
                ' ' | '-' => {
                    if src.get(pos) != Some(&l.as_str()) {
                        return Err(format!(
                            "`{}`: line {} doesn't match the version's base",
                            fp.path,
                            pos + 1
                        ));
                    }
                    if *c == ' ' {
                        out.push_str(l);
                    }
                    pos += 1;
                }
                _ => out.push_str(l),
            }
        }
    }
    for l in &src[pos..] {
        out.push_str(l);
    }
    if fp.status == Status::Deleted {
        if !out.is_empty() {
            return Err(format!(
                "`{}`: a deleted file's patch leaves text behind",
                fp.path
            ));
        }
        return Ok(None);
    }
    Ok(Some(out.into_bytes()))
}

// ---------- small helpers ----------

pub fn sha_hex(b: &[u8]) -> String {
    let d = Sha256::digest(b);
    d.iter().map(|x| format!("{x:02x}")).collect()
}

#[cfg(test)]
thread_local! {
    /// The git processes this thread started (tests count them: `commons status`
    /// must not start one per recorded block, see [`MainLine`]).
    pub(crate) static GIT_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn counted() {
    #[cfg(test)]
    GIT_CALLS.with(|c| c.set(c.get() + 1));
}

fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    counted();
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| format!("git: {e} (Evani.commons needs git on the PATH)"))?;
    if !out.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(out.stdout)
}
pub(crate) fn git_s(root: &Path, args: &[&str]) -> Result<String, String> {
    Ok(String::from_utf8_lossy(&git(root, args)?)
        .trim()
        .to_string())
}
/// A file at a commit, for the load plans (`commons_load.rs`): `None` when
/// the commit or the file is not there.
pub(crate) fn git_show_pub(root: &Path, commit: &str, path: &str) -> Option<Vec<u8>> {
    git_show(root, commit, path).ok().flatten()
}

fn git_show(root: &Path, commit: &str, path: &str) -> Result<Option<Vec<u8>>, String> {
    let spec = format!("{commit}:{path}");
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["cat-file", "-e", &spec])
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Ok(None);
    }
    git(root, &["show", &spec]).map(Some)
}

fn lf(b: &[u8]) -> (Vec<u8>, bool) {
    let crlf = b.windows(2).any(|w| w == b"\r\n");
    if !crlf {
        return (b.to_vec(), false);
    }
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\r' && b.get(i + 1) == Some(&b'\n') {
            i += 1;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    (out, true)
}
fn to_crlf(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len() + b.len() / 30);
    for &c in b {
        if c == b'\n' {
            out.push(b'\r');
        }
        out.push(c);
    }
    out
}

fn write_file(p: &Path, b: &[u8]) -> Result<(), String> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    std::fs::write(p, b).map_err(|e| format!("{}: {e}", p.display()))
}

/// Every file under `dir`, relative with `/`, sorted; refuses links.
fn list_files(dir: &Path) -> Result<Vec<String>, String> {
    fn walk(base: &Path, d: &Path, out: &mut Vec<String>) -> Result<(), String> {
        for e in std::fs::read_dir(d).map_err(|e| format!("{}: {e}", d.display()))? {
            let e = e.map_err(|e| e.to_string())?;
            let ft = e.file_type().map_err(|e| e.to_string())?;
            let p = e.path();
            if ft.is_symlink() {
                return Err(format!("{}: links never travel in a package", p.display()));
            }
            if ft.is_dir() {
                walk(base, &p, out)?;
            } else {
                let rel = p
                    .strip_prefix(base)
                    .map_err(|e| e.to_string())?
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push(rel);
            }
        }
        Ok(())
    }
    let mut out = vec![];
    walk(dir, dir, &mut out)?;
    out.sort();
    Ok(out)
}

const HASH_PLACEHOLDER: &str = "\"content_hash\": \"\"";

/// The content hash: SHA-256 of the sorted lines `<sha256>  <path>\n` for
/// every file but commons.json, then one line for commons.json as written
/// with `"content_hash": ""` (the exporter writes it so, hashes it, then fills
/// the value in; a reader puts the placeholder back before hashing).
pub fn content_hash(dir: &Path) -> Result<String, String> {
    let files = list_files(dir)?;
    let mut acc = String::new();
    for f in files.iter().filter(|f| *f != "commons.json") {
        let b = std::fs::read(dir.join(f)).map_err(|e| format!("{f}: {e}"))?;
        acc.push_str(&format!("{}  {f}\n", sha_hex(&b)));
    }
    let m = std::fs::read_to_string(dir.join("commons.json"))
        .map_err(|e| format!("commons.json: {e}"))?;
    let blank = blank_hash(&m)?;
    acc.push_str(&format!("{}  commons.json\n", sha_hex(blank.as_bytes())));
    Ok(format!("sha256:{}", sha_hex(acc.as_bytes())))
}
fn blank_hash(m: &str) -> Result<String, String> {
    if m.matches(HASH_PLACEHOLDER).count() == 1 {
        return Ok(m.to_string());
    }
    let key = "\"content_hash\": \"sha256:";
    let hits: Vec<usize> = m.match_indices(key).map(|(i, _)| i).collect();
    let [i] = hits.as_slice() else {
        return Err("commons.json: needs exactly one \"content_hash\" line".into());
    };
    let start = i + key.len();
    let hex = m
        .get(start..start + 64)
        .ok_or("commons.json: content_hash is cut short")?;
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) || m.as_bytes().get(start + 64) != Some(&b'"') {
        return Err("commons.json: content_hash is not sha256:<64 hex>".into());
    }
    Ok(format!(
        "{}{}{}",
        &m[..*i],
        HASH_PLACEHOLDER,
        &m[start + 65..]
    ))
}

// ---------- pictures ----------

/// The largest round JPEG kept exactly as the author sent it: the server's
/// shot sizes go up to 2048 px a side, and its file limit is `MAX_FILE`.
const ROUND_KEEP_MAX_SIDE: u32 = 2048;

/// A round's picture as its package carries it (2026-11-21, the owner: "we
/// run a trust system we do not need to check anything in the server"): the
/// author's own studio shot, never a re-shoot. A JPEG the server can take as
/// it is (up to `ROUND_KEEP_MAX_SIDE` px a side and `MAX_FILE` bytes) is kept
/// byte for byte; a PNG (the server shows only JPEG pictures) becomes one
/// JPEG of the author's own pixels, as before. Returns the bytes, the size and
/// whether they are the author's exact bytes.
pub fn round_picture(bytes: &[u8]) -> Result<(Vec<u8>, u32, u32, bool), String> {
    if bytes.starts_with(&[0xFF, 0xD8]) && bytes.len() as u64 <= MAX_FILE {
        let (w, h) = jpeg_size(bytes).ok_or("a JPEG without a readable size")?;
        if w.max(h) <= ROUND_KEEP_MAX_SIDE {
            return Ok((bytes.to_vec(), w, h, true));
        }
    }
    let (j, w, h) = picture_jpeg(bytes, ROUND_MAX_SIDE)?;
    let same = j == bytes;
    Ok((j, w, h, same))
}

/// A small JPEG of a PNG or JPEG picture, longest side at most `max_side`.
/// A JPEG already small enough is kept byte for byte.
pub fn picture_jpeg(bytes: &[u8], max_side: u32) -> Result<(Vec<u8>, u32, u32), String> {
    if bytes.starts_with(&[0xFF, 0xD8]) {
        let (w, h) = jpeg_size(bytes).ok_or("a JPEG without a readable size")?;
        if w.max(h) <= max_side {
            return Ok((bytes.to_vec(), w, h));
        }
        return Err(format!(
            "a {w}x{h} JPEG is over {max_side} px: give the PNG or a smaller copy"
        ));
    }
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("only PNG or JPEG pictures".into());
    }
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().map_err(|e| format!("png: {e}"))?;
    let mut buf = vec![0u8; reader.output_buffer_size().ok_or("png: too big")?];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("png: {e}"))?;
    let (w, h) = (info.width, info.height);
    let ch = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Indexed => return Err("png: palette not expanded".into()),
    };
    let data = &buf[..info.buffer_size()];
    let line = info.line_size;
    let px = |x: u32, y: u32| -> [u32; 3] {
        let o = y as usize * line + x as usize * ch;
        match ch {
            1 | 2 => [data[o] as u32; 3],
            _ => [data[o] as u32, data[o + 1] as u32, data[o + 2] as u32],
        }
    };
    let scale = (w.max(h) as f64 / max_side as f64).max(1.0);
    let tw = ((w as f64 / scale).round() as u32).clamp(1, max_side);
    let th = ((h as f64 / scale).round() as u32).clamp(1, max_side);
    let mut rgb = Vec::with_capacity(tw as usize * th as usize * 3);
    for ty in 0..th {
        let y0 = (ty as u64 * h as u64 / th as u64) as u32;
        let y1 = (((ty + 1) as u64 * h as u64 / th as u64) as u32)
            .max(y0 + 1)
            .min(h);
        for tx in 0..tw {
            let x0 = (tx as u64 * w as u64 / tw as u64) as u32;
            let x1 = (((tx + 1) as u64 * w as u64 / tw as u64) as u32)
                .max(x0 + 1)
                .min(w);
            let mut s = [0u32; 3];
            for y in y0..y1 {
                for x in x0..x1 {
                    let p = px(x, y);
                    s[0] += p[0];
                    s[1] += p[1];
                    s[2] += p[2];
                }
            }
            let n = (y1 - y0) * (x1 - x0);
            rgb.extend(s.iter().map(|v| ((v + n / 2) / n) as u8));
        }
    }
    let mut out = Vec::new();
    let enc = jpeg_encoder::Encoder::new(&mut out, JPEG_QUALITY);
    enc.encode(&rgb, tw as u16, th as u16, jpeg_encoder::ColorType::Rgb)
        .map_err(|e| format!("jpeg: {e}"))?;
    Ok((out, tw, th))
}

fn jpeg_size(b: &[u8]) -> Option<(u32, u32)> {
    let mut i = 2;
    while i + 9 < b.len() {
        if b[i] != 0xFF {
            return None;
        }
        let m = b[i + 1];
        let len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
        if matches!(m, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) {
            let h = u16::from_be_bytes([b[i + 5], b[i + 6]]) as u32;
            let w = u16::from_be_bytes([b[i + 7], b[i + 8]]) as u32;
            return Some((w, h));
        }
        i += 2 + len;
    }
    None
}

/// True when a PNG carries a C2PA manifest (a `caBX` chunk): the content
/// credentials the server checks for a new Community item's reference.
pub fn png_has_c2pa(b: &[u8]) -> bool {
    if !b.starts_with(b"\x89PNG\r\n\x1a\n") {
        return false;
    }
    let mut i = 8;
    while i + 8 <= b.len() {
        let len = u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize;
        if &b[i + 4..i + 8] == b"caBX" {
            return true;
        }
        i += 12 + len;
    }
    false
}

/// A PNG or JPEG decoded to 8-bit RGB: (width, height, pixels).
fn decode_rgb(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    if bytes.starts_with(&[0xFF, 0xD8]) {
        let mut d = jpeg_decoder::Decoder::new(std::io::Cursor::new(bytes));
        let px = d.decode().map_err(|e| format!("jpeg: {e}"))?;
        let info = d.info().ok_or("jpeg: no size")?;
        let (w, h) = (info.width as u32, info.height as u32);
        let rgb = match info.pixel_format {
            jpeg_decoder::PixelFormat::RGB24 => px,
            jpeg_decoder::PixelFormat::L8 => px.iter().flat_map(|&v| [v, v, v]).collect(),
            jpeg_decoder::PixelFormat::L16 => px
                .as_chunks::<2>()
                .0
                .iter()
                .flat_map(|c| [c[0], c[0], c[0]])
                .collect(),
            jpeg_decoder::PixelFormat::CMYK32 => px
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|c| {
                    let k = 255 - c[3] as u32;
                    [c[0], c[1], c[2]].map(|v| ((255 - v as u32) * k / 255) as u8)
                })
                .collect(),
        };
        return Ok((w, h, rgb));
    }
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("only PNG or JPEG pictures".into());
    }
    let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = dec.read_info().map_err(|e| format!("png: {e}"))?;
    let mut buf = vec![0u8; reader.output_buffer_size().ok_or("png: too big")?];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("png: {e}"))?;
    let ch = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Indexed => return Err("png: palette not expanded".into()),
    };
    let (w, h) = (info.width, info.height);
    let mut rgb = Vec::with_capacity(w as usize * h as usize * 3);
    for y in 0..h as usize {
        let row = &buf[y * info.line_size..];
        for x in 0..w as usize {
            let p = &row[x * ch..];
            if ch < 3 {
                rgb.extend([p[0]; 3]);
            } else {
                rgb.extend(&p[..3]);
            }
        }
    }
    Ok((w, h, rgb))
}

/// Side of the grid two pictures are compared on (`picture_difference`).
const SAME_GRID: u32 = 64;
/// Most mean difference (0-255 per channel) of two encodings of one picture.
/// The catalogue's smaller JPEG copies of the Official references measure
/// under 1 against their PNGs (Office 0.41, Pebbles 0.26, Oak 0.93, 2026-11-08).
pub const SAME_PICTURE_MAX: f64 = 4.0;

/// How far apart two pictures are: the mean absolute difference (0-255) of
/// their colours box-sampled on a 64 x 64 grid over the whole frame, so a
/// re-encoded or resized copy compares as the same picture. `None` when their
/// shapes differ (aspect ratio more than 2% apart).
pub fn picture_difference(a: &[u8], b: &[u8]) -> Result<Option<f64>, String> {
    let grid = |bytes: &[u8]| -> Result<(f64, Vec<f64>), String> {
        let (w, h, rgb) = decode_rgb(bytes)?;
        if w == 0 || h == 0 {
            return Err("an empty picture".into());
        }
        let n = SAME_GRID as u64;
        let mut out = Vec::with_capacity((n * n * 3) as usize);
        for gy in 0..n {
            let y0 = (gy * h as u64 / n) as usize;
            let y1 = (((gy + 1) * h as u64 / n) as usize).max(y0 + 1);
            for gx in 0..n {
                let x0 = (gx * w as u64 / n) as usize;
                let x1 = (((gx + 1) * w as u64 / n) as usize).max(x0 + 1);
                let mut s = [0u64; 3];
                for y in y0..y1.min(h as usize) {
                    for x in x0..x1.min(w as usize) {
                        let o = (y * w as usize + x) * 3;
                        for (c, v) in s.iter_mut().enumerate() {
                            *v += rgb[o + c] as u64;
                        }
                    }
                }
                let cnt = ((y1.min(h as usize) - y0) * (x1.min(w as usize) - x0)).max(1) as f64;
                out.extend(s.iter().map(|v| *v as f64 / cnt));
            }
        }
        Ok((w as f64 / h as f64, out))
    };
    let (ra, ga) = grid(a)?;
    let (rb, gb) = grid(b)?;
    if (ra / rb - 1.0).abs() > 0.02 {
        return Ok(None);
    }
    let d = ga.iter().zip(&gb).map(|(x, y)| (x - y).abs()).sum::<f64>() / ga.len() as f64;
    Ok(Some(d))
}

/// The item's locked reference (SHA-256 `locked`) for a round scored against
/// the picture `scored`: found in the history of the catalogue's reference
/// file for `asset` (`apps/material-view/assets/proc-refs/<asset>.jpg`, the
/// picture Evani.app's Official catalogue was seeded from), and taken only
/// when it is the same picture as `scored`. (where it was found, difference).
pub fn locked_reference(
    root: &Path,
    asset: &str,
    locked: &str,
    scored: &[u8],
) -> Result<(String, f64), String> {
    let path = catalogue_ref_path(asset);
    // Under the block's one name, else an alias it was kept under before.
    let mut found = None;
    for a in crate::commons_ids::Ids::at(root).spellings(asset) {
        found = find_locked(root, &a, locked)?;
        if found.is_some() {
            break;
        }
    }
    let Some((from, b)) = found else {
        return Err(format!(
            "made against a different reference: Evani.app's locked reference for {asset} is {}, the round was scored against {}, and the locked picture isn't in this project's history ({path}); the server would refuse it. Not packed: the owner gives the item the new reference, or the round is scored against the locked one",
            &locked[..12],
            &sha_hex(scored)[..12]
        ));
    };
    match picture_difference(scored, &b)? {
        Some(d) if d <= SAME_PICTURE_MAX => Ok((from, d)),
        other => Err(format!(
            "made against a different reference: the round was scored against {} but Evani.app's locked reference for {asset} is {} ({from}), a different picture ({}); the server would refuse it, and naming the locked one would claim a score it wasn't given. Not packed: the owner gives the item the new reference, or the round is scored against the locked one",
            &sha_hex(scored)[..12],
            &locked[..12],
            match other {
                Some(d) => format!("mean difference {d:.1} of 255"),
                None => "another shape".to_string(),
            }
        )),
    }
}

/// The catalogue's reference file for `asset` (the picture Evani.app's
/// Official catalogue was seeded from).
fn catalogue_ref_path(asset: &str) -> String {
    format!("apps/material-view/assets/proc-refs/{asset}.jpg")
}

/// The picture with SHA-256 `locked` among the project's own copies of the
/// asset's catalogue reference: the working-tree file, then every version of
/// it in the git history. (where it was found, bytes), or None.
pub fn find_locked(root: &Path, asset: &str, locked: &str) -> Result<Option<(String, Vec<u8>)>, String> {
    let path = catalogue_ref_path(asset);
    // The checkout's own top folder, not `root` as given (2026-11-12, Townhouses r5 and nine
    // more): a share tool built in a leftover, empty folder inside the project ran git there,
    // and git read the history path relative to that empty folder, found nothing, and the
    // export refused rounds whose locked picture is in the history ("isn't in this project's
    // history").
    let top = git_s(root, &["rev-parse", "--show-toplevel"])
        .ok()
        .filter(|t| !t.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| root.to_path_buf());
    let root = top.as_path();
    if let Ok(b) = std::fs::read(root.join(&path))
        && sha_hex(&b) == locked
    {
        return Ok(Some((path, b)));
    }
    let log = git_s(root, &["log", "--all", "--format=%H", "--", &path])?;
    let mut seen = BTreeSet::new();
    for c in log.lines().map(str::trim).filter(|c| !c.is_empty()) {
        let Ok(blob) = git_s(root, &["rev-parse", &format!("{c}:{path}")]) else {
            continue;
        };
        if !seen.insert(blob.clone()) {
            continue;
        }
        let b = git(root, &["cat-file", "blob", &blob])?;
        if sha_hex(&b) == locked {
            return Ok(Some((format!("{path} at {}", &c[..12.min(c.len())]), b)));
        }
    }
    Ok(None)
}

// ---------- the item's locked reference, in the project (`commons locked-ref`) ----------

/// Evani.app's public API (read-only, no sign-in): `GET <site>/public/commons/<asset>/<style>/reference`
/// answers the item's locked reference picture.
pub const PUBLIC_API: &str = "https://ytuxp3jeac.execute-api.eu-west-2.amazonaws.com/v1";

/// Where Asset Studio scores a column of a locked item: `.evani/commons/locked/<asset>/<style>/locked-<sha12>.<ext>`
/// (under `.evani`, so never committed and never in a download).
pub fn locked_dir(asset: &str, style: &str) -> String {
    format!(".evani/commons/locked/{asset}/{style}")
}

fn pic_ext(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("jpg")
    } else if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if b.len() > 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

/// The locked picture written into the project: its project-relative path and where it came from.
#[derive(Debug)]
pub struct LockedRef {
    pub path: String,
    pub from: String,
}

/// Puts the item's locked reference (SHA-256 `locked`) at `locked_dir(asset, style)/locked-<sha12>.<ext>`:
/// already there, else from the project (`find_locked`), else read from Evani.app's public API
/// (`site`; read-only). Written only when its bytes have exactly that SHA-256; it never replaces,
/// uploads or changes anything on the website.
pub fn fetch_locked(root: &Path, asset: &str, style: &str, locked: &str, site: &str) -> Result<LockedRef, String> {
    let ok_part = |s: &str| !s.is_empty() && s.len() <= 120 && s.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-');
    if !ok_part(asset) || !ok_part(style) {
        return Err(format!("commons locked-ref: asset {asset:?} and style {style:?} are library keys (a-z, 0-9, -)"));
    }
    let locked = locked.to_ascii_lowercase();
    if locked.len() != 64 || !locked.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("commons locked-ref: --sha256 {locked}: 64 hex digits"));
    }
    let dir_rel = locked_dir(asset, style);
    let dir = root.join(&dir_rel);
    let name = format!("locked-{}", &locked[..12]);
    for ext in ["jpg", "png", "webp"] {
        let p = dir.join(format!("{name}.{ext}"));
        if let Ok(b) = std::fs::read(&p)
            && sha_hex(&b) == locked
        {
            return Ok(LockedRef { path: format!("{dir_rel}/{name}.{ext}"), from: "already in the project".into() });
        }
    }
    let (from, bytes) = match find_locked(root, asset, &locked)? {
        Some(f) => f,
        None => {
            std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            let part = dir.join(format!("{name}.part"));
            let url = format!("{}/public/commons/{asset}/{style}/reference", site.trim_end_matches('/'));
            let st = Command::new(curl_exe())
                .args(["-sSfL", "--retry", "2", "--max-time", "120", "-o"])
                .arg(&part)
                .arg(&url)
                .status()
                .map_err(|e| format!("curl {url}: {e}"))?;
            let b = if st.success() { std::fs::read(&part).unwrap_or_default() } else { Vec::new() };
            let _ = std::fs::remove_file(&part);
            if !st.success() {
                return Err(format!("commons locked-ref: the locked picture isn't in this project's history and Evani.app's public API didn't answer it ({url}: {st})"));
            }
            let got = sha_hex(&b);
            if got != locked {
                return Err(format!(
                    "commons locked-ref: Evani.app answered a picture with SHA-256 {} for {asset}@{style}, not the locked {}: nothing written",
                    &got[..12],
                    &locked[..12]
                ));
            }
            (url, b)
        }
    };
    let ext = pic_ext(&bytes).ok_or_else(|| format!("commons locked-ref: the locked picture ({from}) is not a JPEG, PNG or WebP"))?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let file = dir.join(format!("{name}.{ext}"));
    let tmp = dir.join(format!("{name}.{ext}.tmp"));
    std::fs::write(&tmp, &bytes).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &file).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(LockedRef { path: format!("{dir_rel}/{name}.{ext}"), from })
}

/// `curl` (Windows ships one in System32).
pub fn curl_exe() -> PathBuf {
    if cfg!(windows) {
        let sys = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from("C:\\Windows"), PathBuf::from);
        let c = sys.join("System32").join("curl.exe");
        if c.is_file() {
            return c;
        }
    }
    PathBuf::from("curl")
}

// ---------- category scores (the radar chart's data) ----------

/// Asset Studio's five scoring categories in the radar chart's fixed order,
/// each with its weight in percent of the total (tools/evani-commons-tab/radar.js).
pub const CATEGORY_WEIGHTS: [(&str, u32); 5] = [
    ("silhouette", 25),
    ("structure", 25),
    ("material", 20),
    ("colour", 15),
    ("lighting", 15),
];

/// A categories round's data (`{scores, reasons, total}`, as the tab stores it)
/// checked and written the way `commons.json` carries it in `score.categories`:
/// every category a whole number 0-20, reasons optional (240 characters at
/// most), the weighted total out of 100 worked out here (a `total` that differs
/// is refused) and, with `score`, that total must be that half-star score
/// (total / 20 to the nearest half star), so the two never disagree.
pub fn categories_value(text: &str, score: Option<f64>) -> Result<Value, String> {
    let v: Value =
        serde_json::from_str(text).map_err(|e| format!("--categories: not JSON ({e})"))?;
    let known = |k: &str| CATEGORY_WEIGHTS.iter().any(|(id, _)| *id == k);
    let scores = v.get("scores").and_then(Value::as_object).ok_or(
        "--categories: needs \"scores\" { silhouette, structure, material, colour, lighting }",
    )?;
    if let Some(k) = scores.keys().find(|k| !known(k)) {
        return Err(format!("--categories: unknown category `{k}`"));
    }
    let mut out = Map::new();
    let mut sum = 0u32;
    for (id, w) in CATEGORY_WEIGHTS {
        let n = scores
            .get(id)
            .and_then(Value::as_u64)
            .filter(|n| *n <= 20)
            .ok_or_else(|| format!("--categories: `{id}` needs a whole number 0-20"))?;
        let n = u32::try_from(n).map_err(|_| format!("--categories: `{id}` out of range"))?;
        sum += n * w;
        out.insert(id.into(), json!(n));
    }
    let total = (f64::from(sum) / 20.0 * 10.0).round() / 10.0;
    if let Some(t) = v.get("total").filter(|t| !t.is_null()) {
        let t = t
            .as_f64()
            .ok_or("--categories: `total` must be a number")?;
        if (t - total).abs() > 0.05 {
            return Err(format!(
                "--categories: `total` is {t}, but the scores give {total} (silhouette 25, structure 25, material 20, colour 15, lighting 15)"
            ));
        }
    }
    let mut reasons = Map::new();
    if let Some(r) = v.get("reasons").filter(|r| !r.is_null()) {
        let r = r
            .as_object()
            .ok_or("--categories: `reasons` must be { <category>: text }")?;
        for (k, t) in r {
            if !known(k) {
                return Err(format!("--categories: a reason for unknown category `{k}`"));
            }
            let t = t
                .as_str()
                .ok_or_else(|| format!("--categories: the reason for `{k}` must be text"))?
                .trim();
            if t.chars().count() > 240 {
                return Err(format!(
                    "--categories: the reason for `{k}` is over 240 characters"
                ));
            }
            if !t.is_empty() {
                reasons.insert(k.clone(), json!(t));
            }
        }
    }
    if let Some(s) = score {
        let stars = (total / 20.0 * 2.0).round() / 2.0;
        if (stars - s).abs() > 1e-9 {
            return Err(format!(
                "--categories: the total {total}/100 is {stars} stars, but --score is {s}"
            ));
        }
    }
    Ok(json!({
        "scale": "0-20 per category; total out of 100",
        "weights": Value::Object(CATEGORY_WEIGHTS.iter().map(|(id, w)| ((*id).to_string(), json!(w))).collect()),
        "scores": Value::Object(out),
        "reasons": Value::Object(reasons),
        "total": total,
    }))
}

// ---------- export ----------

/// The round's author model as the export takes it (Evani.commons 1.5.72): the tab's record of the
/// author helper's model, or `unknown` when the tab can't know it. It must be given and readable; since
/// tab 1.5.89 it is only recorded (any model, `unknown` included): `commons_trust::certify_problem`
/// checks the reviewer's model, the certified prompt and the locked reference image, never the author.
pub fn author_model_problem(author_model: &str) -> Option<String> {
    let m = author_model.trim();
    if m.is_empty() {
        return Some("commons export: --author-model is missing or empty. A version is packed only when the model that made it and the model that scored it are both trusted (tools/evani-commons-tab/trusted-models.js). Pass the author model exactly as the tab's packer brief gives it (for example \"Opus 5.5 xhigh\"), or \"unknown\" when the brief says the tab can't know it (then the round is an own version and is not packed).".into());
    }
    if m.len() > 120 || m.chars().any(|c| c.is_control()) {
        return Some(format!(
            "commons export: --author-model `{}` can't be read (at most 120 plain characters); pass it exactly as the tab's packer brief gives it",
            m.chars().take(60).collect::<String>()
        ));
    }
    None
}

pub struct ExportOpts {
    pub root: PathBuf,
    pub asset: String,
    pub style: String,
    pub commit: String,
    pub onto: Option<String>,
    pub base: Option<String>,
    pub score: Option<f64>,
    pub independent: bool,
    pub reviewer_model: String,
    pub reviewer_account: String,
    pub reviewed_at: String,
    pub author_model: String,
    pub summary: String,
    pub column: Option<u32>,
    pub round: Option<u32>,
    pub reference: Option<PathBuf>,
    pub reference_original: Option<PathBuf>,
    pub reference_generator: String,
    pub reference_prompt: String,
    pub reference_made: String,
    /// The SHA-256 of the item's reference locked on Evani.app (the item
    /// card's `reference_sha256`). When it isn't `--reference`'s own hash, the
    /// export finds that file in the catalogue's history and packs it only if
    /// it is the same picture the round was scored against.
    pub locked_sha256: Option<String>,
    /// The item's certified reference prompt (tab 1.5.89: `--prompt-id`, `--prompt-version`,
    /// `--prompt-sha256`, Evani.app's item card): written to `reference`, needed to certify.
    pub prompt: Option<crate::commons_trust::PromptRef>,
    /// The helper threads the tab started (`--reviewer-thread`, `--author-thread`): written to
    /// `score` so Evani.App confirms the reviewer's model from its own session.
    pub reviewer_thread: String,
    pub author_thread: String,
    /// (round, view, file)
    pub pictures: Vec<(Option<u32>, Option<u32>, PathBuf)>,
    pub params: Option<PathBuf>,
    pub scene: Option<String>,
    pub view_param: Option<String>,
    pub views: Vec<u32>,
    pub size: Option<String>,
    pub area: Option<String>,
    pub based_on: Option<String>,
    pub author: Option<String>,
    pub out: PathBuf,
    /// Dev-scene files (examples/proc-field/) left out of the package: the
    /// server's build never uses them (`--leave-out <path>`, repeatable).
    pub leave_out: Vec<String>,
    /// The asset's mesh stats from the render app (asset-shoot.mjs --stats):
    /// its triangle count is checked against the server's budget.
    pub stats: Option<PathBuf>,
    /// The limit and kind from Evani.app's item card (`--triangle-budget N`,
    /// `--budget-kind object|landscape|sky-water`): when the tab read them,
    /// they stand in for the built-in table (the server's own numbers).
    pub triangle_budget: Option<u64>,
    pub budget_kind: Option<String>,
    /// A categories round's five scores and reasons (Asset Studio v1.5.36,
    /// the radar chart's data: `{scores, reasons, total}`): checked, its total
    /// worked out again, and written to `commons.json` as `score.categories`.
    pub categories: Option<PathBuf>,
    /// The round's scene set-up record (`round<N>-setup.json`, written by
    /// tools/studio/scene-setup.mjs shoot beside its view-0 picture): checked
    /// with the server's rules and written as `staging.setup` (commons_setup.rs).
    /// None: the round was shot the old way and is packed without a set-up.
    pub setup: Option<PathBuf>,
    /// How Evani.app judges the item (its card's `judged_as`): object, scene or behaviour.
    pub judged_as: Option<String>,
    /// The tab's copy of Evani.app's item card (`{judged_as, ref_class, reference_views, shot}`):
    /// its `shot` (the server's own reference camera, studio, size, scene framing) wins over the catalogue.
    pub item: Option<PathBuf>,
    /// The commit that brought in the server's render app (RENDER_APP_COMMIT;
    /// tests name one of their own).
    pub render_app: String,
    /// `--dry-run`: every check and the package's hash, nothing kept.
    pub dry_run: bool,
    /// `--local-only` (2026-11-21): a pack for this project only (Load in
    /// Evani.dev), never sent: the certification check is skipped, every other
    /// check runs, commons.json says `"local_only": true`, it goes to
    /// `.evani/commons/local` unless `--out` says otherwise, and
    /// `commons submission` (the check before any upload) refuses it.
    pub local_only: bool,
    /// How the triangles are counted when `--stats` is not given (2026-11-22):
    /// None is the native counter (`commons stats`, no render app, no browser);
    /// a test gives its own so it never builds the library.
    pub counter: Option<crate::commons_stats::Counter>,
}

impl ExportOpts {
    pub fn from_args(root: &Path, a: &[String]) -> Result<Self, String> {
        let num = |k: &str| -> Result<Option<u32>, String> {
            opt(a, k)
                .map(|v| v.parse().map_err(|_| format!("{k} {v}: a whole number")))
                .transpose()
        };
        let mut pictures = vec![];
        for p in opts(a, "--picture") {
            pictures.push(match p.split_once('=') {
                Some((tag, f)) if tag.starts_with('r') && tag.contains('v') => {
                    let (r, v) = tag[1..]
                        .split_once('v')
                        .ok_or_else(|| format!("--picture {p}: r<round>v<view>=<file>"))?;
                    (
                        Some(
                            r.parse()
                                .map_err(|_| format!("--picture {p}: r<round>v<view>=<file>"))?,
                        ),
                        Some(
                            v.parse()
                                .map_err(|_| format!("--picture {p}: r<round>v<view>=<file>"))?,
                        ),
                        PathBuf::from(f),
                    )
                }
                _ => (None, None, PathBuf::from(p)),
            });
        }
        let commit = opt(a, "--commit")
            .or_else(|| opt(a, "--branch"))
            .unwrap_or_else(|| "HEAD".into());
        Ok(ExportOpts {
            root: opt(a, "--root")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.to_path_buf()),
            // One name per block: a material's short library key is an alias of its long catalogue key.
            asset: crate::commons_ids::Ids::at(&opt(a, "--root").map_or_else(|| root.to_path_buf(), PathBuf::from)).asset(&opt(a, "--asset").ok_or("commons export: --asset <library key> is needed")?),
            style: opt(a, "--style").unwrap_or_else(|| "photoreal".into()),
            commit,
            onto: opt(a, "--onto"),
            base: opt(a, "--base"),
            score: opt(a, "--score").map(|s| parse_score(&s)).transpose()?,
            independent: has(a, "--independent"),
            reviewer_model: opt(a, "--reviewer-model").unwrap_or_default(),
            reviewer_account: opt(a, "--reviewer-account").unwrap_or_default(),
            reviewed_at: opt(a, "--reviewed-at").unwrap_or_default(),
            author_model: opt(a, "--author-model").unwrap_or_default(),
            summary: opt(a, "--summary").unwrap_or_default(),
            column: num("--column")?,
            round: num("--round")?,
            reference: opt(a, "--reference").map(PathBuf::from),
            reference_original: opt(a, "--reference-original").map(PathBuf::from),
            reference_generator: opt(a, "--reference-generator").unwrap_or_default(),
            reference_prompt: opt(a, "--reference-prompt").unwrap_or_default(),
            reference_made: opt(a, "--reference-made").unwrap_or_default(),
            locked_sha256: opt(a, "--locked-sha256")
                .map(|s| {
                    let s = s.trim().to_ascii_lowercase();
                    if s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()) {
                        Ok(s)
                    } else {
                        Err(format!("--locked-sha256 {s}: 64 hex digits"))
                    }
                })
                .transpose()?,
            prompt: crate::commons_trust::PromptRef::from_parts(opt(a, "--prompt-id"), opt(a, "--prompt-version"), opt(a, "--prompt-sha256"))?,
            reviewer_thread: thread_arg(a, "--reviewer-thread")?,
            author_thread: thread_arg(a, "--author-thread")?,
            pictures,
            params: opt(a, "--params").map(PathBuf::from),
            scene: opt(a, "--scene"),
            view_param: opt(a, "--view-param"),
            views: opt(a, "--views")
                .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect())
                .unwrap_or_default(),
            size: opt(a, "--size"),
            area: opt(a, "--area"),
            based_on: opt(a, "--based-on"),
            author: opt(a, "--author"),
            leave_out: opts(a, "--leave-out")
                .into_iter()
                .map(|p| p.replace('\\', "/"))
                .collect(),
            stats: opt(a, "--stats").map(PathBuf::from),
            triangle_budget: opt(a, "--triangle-budget")
                .map(|v| {
                    v.parse::<u64>()
                        .ok()
                        .filter(|n| *n > 0)
                        .ok_or_else(|| format!("--triangle-budget {v}: a whole number above 0"))
                })
                .transpose()?,
            budget_kind: opt(a, "--budget-kind")
                .map(|v| {
                    if TRIANGLE_BUDGETS.iter().any(|(k, _)| *k == v) {
                        Ok(v)
                    } else {
                        Err(format!("--budget-kind {v}: object, landscape or sky-water"))
                    }
                })
                .transpose()?,
            categories: opt(a, "--categories").map(PathBuf::from),
            setup: opt(a, "--setup").map(PathBuf::from),
            judged_as: opt(a, "--judged-as")
                .map(|v| {
                    if ["object", "scene", "behaviour"].contains(&v.as_str()) {
                        Ok(v)
                    } else {
                        Err(format!("--judged-as {v}: object, scene or behaviour (the item card's judged_as)"))
                    }
                })
                .transpose()?,
            item: opt(a, "--item").map(PathBuf::from),
            render_app: RENDER_APP_COMMIT.to_string(),
            dry_run: has(a, "--dry-run"),
            local_only: has(a, "--local-only"),
            counter: None,
            out: opt(a, "--out")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join(".evani").join("commons").join(if has(a, "--local-only") { "local" } else { "out" })),
        })
    }
}

/// A helper thread id as the tab records it (letters, digits, `.`, `_`, `:`, `-`; at most 80), or "".
fn thread_arg(a: &[String], k: &str) -> Result<String, String> {
    match opt(a, k) {
        None => Ok(String::new()),
        Some(t) => {
            let t = t.trim().to_string();
            if !t.is_empty() && t.len() <= 80 && t.bytes().all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(&b)) {
                Ok(t)
            } else {
                Err(format!("{k} `{t}`: the helper thread id exactly as the tab's packer brief gives it"))
            }
        }
    }
}

pub struct ExportResult {
    pub dir: PathBuf,
    pub content_hash: String,
    pub report: String,
    /// The package's size in bytes, every file.
    pub bytes: u64,
    /// The SHA-256 of the package's `patch.diff`: the round's code change (the same
    /// whatever the review says, so a build's preflight and its pack can be compared).
    pub code_sha256: String,
    /// How many files the round's change holds.
    pub files: usize,
    /// The main-branch commit that folded the round in, when it was packed as a
    /// folded round (`commons pack --legacy-folded`).
    pub fold: Option<String>,
}

fn valid_key(s: &str, max: usize) -> bool {
    s.len() >= 2
        && s.len() <= max
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The library entry for `key` in a library.json text: (category id, name).
fn library_entry(text: &[u8], key: &str) -> Option<(String, String)> {
    let v: Value = serde_json::from_slice(text).ok()?;
    for c in v.get("categories")?.as_array()? {
        for a in c.get("assets")?.as_array()? {
            if a.get("feature").and_then(Value::as_str) == Some(key) {
                return Some((
                    c.get("id")?.as_str()?.to_string(),
                    a.get("name")
                        .and_then(Value::as_str)
                        .unwrap_or(key)
                        .to_string(),
                ));
            }
        }
    }
    None
}

/// Whether `base` contains the server's render app: None when git can't
/// tell (a project without that commit, say a test repository).
fn has_render_app(root: &Path, render_app: &str, base: &str) -> Option<bool> {
    is_ancestor(root, render_app, base)
}

/// Whether `a` is an ancestor of (or is) `b`: None when git can't tell.
pub(crate) fn is_ancestor(root: &Path, a: &str, b: &str) -> Option<bool> {
    counted();
    let st = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["merge-base", "--is-ancestor", a, b])
        .output()
        .ok()?;
    match st.status.code() {
        Some(0) => Some(true),
        Some(1) => Some(false),
        _ => None,
    }
}

pub(crate) fn default_onto(root: &Path) -> Result<String, String> {
    // The branch the project's main checkout is on (the first worktree).
    let wl = git_s(root, &["worktree", "list", "--porcelain"])?;
    for l in wl.lines() {
        if let Some(b) = l.strip_prefix("branch refs/heads/") {
            return Ok(b.to_string());
        }
        if l.is_empty() {
            break;
        }
    }
    git_s(root, &["rev-parse", "--abbrev-ref", "HEAD"])
}

// ---------- a round already folded into the main branch ----------
//
// A package is the round's change on top of an engine commit the server can
// build. Once a round is folded, its change is in the main branch itself: the
// merge-base with the main branch is the round's own commit, so there is no
// change on top, and the round's own parent may be older than the server's
// render app. Such a round travels as the main-branch commit that holds it:
// the first one after the fold that also has the render app and whose copy of
// every file the round changed is still the round's own (checked file by
// file; a file other items share may also hold the main branch's own changes
// the fold merged in beside the round's, when it is exactly that clean merge).
// The patch is empty, the files are in code/base, and the manifest
// names the round's commit, the fold and the engine commit. A round whose
// files were changed again on the main branch since (a later round folded over
// it, say) has no such commit and is refused: it is no longer what the main
// branch holds.

/// The library entry's fields that are the review's record (score, status,
/// notes), written by folds after the round was scored, never what is built;
/// and its registry block (`generator`: docs/COMMONS_REGISTRY.md), metadata
/// about the code that a later registration may add or update.
pub(crate) const LIBRARY_RECORD_FIELDS: &[&str] = &["realism", "notes", "status", "generator"];

/// Where a folded round joined the main branch.
pub struct FoldPoint {
    /// The main branch's first-parent history, oldest first.
    pub line: Vec<String>,
    /// The index in `line` of the first commit that holds the round.
    pub at: usize,
    /// That commit (the fold: a merge, or the round itself).
    pub fold: String,
    /// The engine the round was made on: its merge-base with the main branch
    /// just before the fold (the base an unfolded package would have had).
    pub round_base: String,
}

/// The first index in `line[lo..]` where `test` holds (it holds from there on).
pub(crate) fn first_true(
    line: &[String],
    lo: usize,
    test: &dyn Fn(&str) -> Result<bool, String>,
) -> Result<Option<usize>, String> {
    let (mut lo, mut hi) = (lo, line.len());
    while lo < hi {
        let mid = (lo + hi) / 2;
        if test(&line[mid])? {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    Ok((lo < line.len()).then_some(lo))
}

/// A main branch's first-parent line and, for every commit it reaches, the
/// first line commit that holds it: "which main commit holds this round" from
/// one `git rev-list --parents` read, with no git process per round.
///
/// Why (2026-12-03): `commons status` found each recorded round's holder by a
/// binary search of `git merge-base --is-ancestor` calls, about 11 per block on
/// a 1,074-commit line: ~600 git processes, ~12 minutes on a busy Windows PC
/// (each start costs 1-5 s there) for ~10 s of CPU. The answers are the same:
/// a commit is held by `line[i]` exactly when it is reachable from it, and the
/// first such `i` is what the binary search found.
pub(crate) struct MainLine {
    /// The first-parent line, oldest first (`git rev-list --first-parent --reverse <tip>`).
    pub line: Vec<String>,
    /// Commit -> index in `line` of the first line commit it is reachable from.
    /// `None` when the history couldn't be read whole: [`MainLine::holder`]
    /// then asks git per commit, as before.
    first: Option<std::collections::HashMap<String, usize>>,
}

impl MainLine {
    /// The line ending at `tip` (a full commit id, `git rev-parse` output).
    pub(crate) fn read(root: &Path, tip: &str) -> MainLine {
        match git_s(root, &["rev-list", "--parents", tip]) {
            Ok(t) => Self::from_parents(&t, tip),
            Err(_) => Self::by_git(root, tip),
        }
    }

    /// The old way: the line from git, every holder asked of git.
    fn by_git(root: &Path, tip: &str) -> MainLine {
        let line = git_s(root, &["rev-list", "--first-parent", "--reverse", tip])
            .map(|t| t.lines().map(str::to_string).collect())
            .unwrap_or_default();
        MainLine { line, first: None }
    }

    /// From `git rev-list --parents <tip>` output: one line per commit, the
    /// commit then its parents (the first parent first).
    pub(crate) fn from_parents(text: &str, tip: &str) -> MainLine {
        let mut parents: std::collections::HashMap<&str, Vec<&str>> =
            std::collections::HashMap::new();
        for l in text.lines() {
            let mut it = l.split_whitespace();
            if let Some(c) = it.next() {
                parents.insert(c, it.collect());
            }
        }
        if !parents.contains_key(tip) {
            return MainLine {
                line: Vec::new(),
                first: Some(Default::default()),
            };
        }
        let mut line = Vec::new();
        let mut at = Some(tip);
        while let Some(c) = at {
            line.push(c.to_string());
            at = parents.get(c).and_then(|p| p.first().copied());
        }
        line.reverse();
        // Walk from each line commit, oldest first; a commit already met is
        // reachable from an older line commit, and so are all its parents.
        let mut first = std::collections::HashMap::with_capacity(parents.len());
        for (i, c) in line.iter().enumerate() {
            let mut stack = vec![c.as_str()];
            while let Some(x) = stack.pop() {
                if first.contains_key(x) {
                    continue;
                }
                first.insert(x.to_string(), i);
                if let Some(ps) = parents.get(x) {
                    stack.extend(ps.iter().copied());
                }
            }
        }
        MainLine {
            line,
            first: Some(first),
        }
    }

    /// The first line commit that holds `commit` (`commit` is an ancestor of
    /// it, or it), or `None` when no line commit does. A full commit id is
    /// looked up; anything else (a short id, a ref name) is asked of git.
    pub(crate) fn holder(&self, root: &Path, commit: &str) -> Option<String> {
        let full = matches!(commit.len(), 40 | 64) && commit.bytes().all(|b| b.is_ascii_hexdigit());
        match &self.first {
            Some(first) if full => first
                .get(&commit.to_ascii_lowercase())
                .map(|&i| self.line[i].clone()),
            _ => {
                let test = |c: &str| is_ancestor(root, commit, c).ok_or_else(|| "git".to_string());
                first_true(&self.line, 0, &test)
                    .ok()
                    .flatten()
                    .map(|i| self.line[i].clone())
            }
        }
    }
}

pub fn fold_point(root: &Path, commit: &str, onto: &str) -> Result<FoldPoint, String> {
    let line: Vec<String> = git_s(root, &["rev-list", "--first-parent", "--reverse", onto])?
        .lines()
        .map(str::to_string)
        .collect();
    let has = |c: &str| -> Result<bool, String> {
        is_ancestor(root, commit, c).ok_or_else(|| format!("git merge-base --is-ancestor {commit} {c} failed"))
    };
    let at = first_true(&line, 0, &has)?.ok_or_else(|| {
        format!(
            "commons export: {} isn't in {onto}'s history",
            &commit[..12.min(commit.len())]
        )
    })?;
    let fold = line[at].clone();
    let before = git_s(root, &["rev-parse", "--verify", &format!("{fold}^1")]).map_err(|_| {
        "commons export: the round is the first commit of the main branch: there is no engine under it".to_string()
    })?;
    let round_base = git_s(root, &["merge-base", commit, &before])?;
    Ok(FoldPoint {
        line,
        at,
        fold,
        round_base,
    })
}

/// How one file of a folded round was found in the engine commit.
pub struct FoldedFile {
    pub path: String,
    pub status: &'static str,
    /// "file" (the same bytes), "library entry" (the asset's own entry in
    /// library.json, less its review record), "features" (the Cargo features
    /// the round changed), "merged" (a shared file: the clean merge of the
    /// round's copy with the main branch's own changes made alongside it before
    /// the fold), "dev scene" (never in the server's build; noted).
    pub compared: &'static str,
    /// The file at the engine commit, when it is carried in code/base.
    pub copy: Option<Vec<u8>>,
    pub engine_blob: Option<String>,
    pub round_blob: Option<String>,
}

fn blob_at(root: &Path, commit: &str, path: &str) -> Option<String> {
    git_s(root, &["rev-parse", "--verify", "-q", &format!("{commit}:{path}")]).ok()
}

fn library_asset(text: Option<&[u8]>, key: &str) -> Option<Value> {
    let v: Value = serde_json::from_slice(text?).ok()?;
    for c in v.get("categories")?.as_array()? {
        for a in c.get("assets")?.as_array()? {
            if a.get("feature").and_then(Value::as_str) == Some(key) {
                let mut a = a.clone();
                if let Some(o) = a.as_object_mut() {
                    for f in LIBRARY_RECORD_FIELDS {
                        o.remove(*f);
                    }
                }
                return Some(a);
            }
        }
    }
    None
}

fn cargo_features(text: Option<&[u8]>) -> BTreeMap<String, toml::Value> {
    text.and_then(|t| std::str::from_utf8(t).ok())
        .and_then(|t| t.parse::<toml::Table>().ok())
        .and_then(|t| t.get("features").and_then(|f| f.as_table()).cloned())
        .map(|f| f.into_iter().collect())
        .unwrap_or_default()
}

/// Why `engine`'s copy of one round file isn't the round's: None when it is.
fn folded_file_problem(
    root: &Path,
    asset: &str,
    path: &str,
    round_base: &str,
    main_before: &str,
    commit: &str,
    engine: &str,
) -> Result<(Option<String>, &'static str), String> {
    let short = &engine[..12.min(engine.len())];
    if path.starts_with(DEV_SCENE_PREFIX) {
        return Ok((None, "dev scene"));
    }
    if path == "catalog/procedural/library.json" {
        let r = git_show(root, commit, path)?;
        let e = git_show(root, engine, path)?;
        let (r, e) = (library_asset(r.as_deref(), asset), library_asset(e.as_deref(), asset));
        return Ok((
            (r != e).then(|| {
                format!("{path}: `{asset}`'s entry at {short} isn't the round's (beyond its review record)")
            }),
            "library entry",
        ));
    }
    if path.rsplit('/').next() == Some("Cargo.toml") {
        let b = cargo_features(git_show(root, round_base, path)?.as_deref());
        let r = cargo_features(git_show(root, commit, path)?.as_deref());
        let e = cargo_features(git_show(root, engine, path)?.as_deref());
        let touched: BTreeSet<&String> = b
            .keys()
            .chain(r.keys())
            .filter(|k| b.get(*k) != r.get(*k))
            .collect();
        let off: Vec<&str> = touched
            .into_iter()
            .filter(|k| r.get(*k) != e.get(*k))
            .map(String::as_str)
            .collect();
        return Ok((
            (!off.is_empty()).then(|| {
                format!("{path}: the feature(s) {} the round changed are different at {short}", off.join(", "))
            }),
            "features",
        ));
    }
    let (r, e) = (blob_at(root, commit, path), blob_at(root, engine, path));
    if r == e {
        return Ok((None, "file"));
    }
    // A file several items share (sky.rs holds every sky asset, say): the main
    // branch may have changed other parts of it alongside the round, before the
    // fold, so the fold's copy is both changes merged and never the round's
    // blob. That copy still holds exactly what was scored when it is the clean
    // three-way merge of the round's file with the main branch's own just
    // before the fold, and nothing changed it since (column 84 round 1,
    // 2026-11-23: the voxel clouds' params beside the voxel distance fog's).
    if let Some(m) = merged_with_main(root, path, round_base, commit, main_before)
        && git_show(root, engine, path)?.as_deref() == Some(m.as_slice())
    {
        return Ok((None, "merged"));
    }
    Ok((
        Some(format!("{path} at {short} isn't the round's file (changed again on the main branch since)")),
        "file",
    ))
}

/// The round's copy of `path` merged with the main branch's copy just before
/// the fold (`main_before`), on the engine the round was made on: the bytes,
/// or None when the file is missing from one of the three or the merge has a
/// conflict (git merge-file exits with the number of conflicts).
fn merged_with_main(root: &Path, path: &str, round_base: &str, commit: &str, main_before: &str) -> Option<Vec<u8>> {
    let ours = blob_at(root, main_before, path)?;
    let base = blob_at(root, round_base, path)?;
    let theirs = blob_at(root, commit, path)?;
    git(root, &["merge-file", "--object-id", "-p", &ours, &base, &theirs]).ok()
}

/// The engine commit for a folded round: the first main-branch commit from
/// the fold on that has the render app and the round's own copy of every file
/// in `paths`. Err with every mismatch when there is none.
pub fn folded_engine(
    root: &Path,
    fp: &FoldPoint,
    render_app: &str,
    asset: &str,
    commit: &str,
    paths: &[(String, &'static str)],
) -> Result<(String, Vec<FoldedFile>), String> {
    // The render app's commit may be unknown to git (a test repository): then
    // every commit counts as having it, as the engine-base check does.
    let known = git_s(root, &["cat-file", "-e", &format!("{render_app}^{{commit}}")]).is_ok();
    let start = if known {
        first_true(&fp.line, fp.at, &|c| {
            is_ancestor(root, render_app, c).ok_or_else(|| "git merge-base failed".to_string())
        })?
        .ok_or_else(|| {
            "commons export refused (server preflight): the main branch doesn't have the server's render app yet: fold the main branch forward first".to_string()
        })?
    } else {
        fp.at
    };
    let first = fp.line[start].clone();
    let head = fp.line.last().cloned().unwrap_or_else(|| first.clone());
    // Only commits that changed one of the round's files can bring them back.
    let mut candidates = vec![first.clone()];
    if first != head {
        let mut a: Vec<String> = vec![
            "rev-list".into(),
            "--first-parent".into(),
            "--reverse".into(),
            format!("{first}..{head}"),
            "--".into(),
        ];
        a.extend(paths.iter().map(|(p, _)| p.clone()));
        let refs: Vec<&str> = a.iter().map(String::as_str).collect();
        candidates.extend(git_s(root, &refs)?.lines().map(str::to_string));
    }
    // The main branch just before the fold (what the fold merged the round with).
    let main_before = git_s(root, &["rev-parse", "--verify", &format!("{}^1", fp.fold)])?;
    let mut first_problems = vec![];
    for c in &candidates {
        let mut problems = vec![];
        let mut files = vec![];
        for (p, status) in paths {
            let (why, compared) =
                folded_file_problem(root, asset, p, &fp.round_base, &main_before, commit, c)?;
            if let Some(w) = why {
                problems.push(w);
                continue;
            }
            let engine_blob = blob_at(root, c, p);
            let copy = if matches!(compared, "file" | "merged") && engine_blob.is_some() {
                git_show(root, c, p)?
            } else {
                None
            };
            files.push(FoldedFile {
                path: p.clone(),
                status,
                compared,
                copy,
                engine_blob,
                round_blob: blob_at(root, commit, p),
            });
        }
        if problems.is_empty() {
            return Ok((c.clone(), files));
        }
        if first_problems.is_empty() {
            first_problems = problems;
        }
    }
    Err(format!(
        "commons export refused: round {} was folded into the main branch ({}), but no main-branch commit with the server's render app still holds what was scored, so packing it would send something else:\n  {}\n  fix: pack the round the main branch holds now (its latest folded round), never an older one",
        &commit[..12.min(commit.len())],
        &fp.fold[..12.min(fp.fold.len())],
        first_problems.join("\n  ")
    ))
}

pub fn export(o: &ExportOpts) -> Result<ExportResult, String> {
    if !valid_key(&o.asset, 80) {
        return Err(format!(
            "--asset `{}`: a library key (lower-case letters, digits and -)",
            o.asset
        ));
    }
    if !valid_key(&o.style, 40) {
        return Err(format!(
            "--style `{}`: an art style id (lower-case letters, digits and -)",
            o.style
        ));
    }
    if o.score.is_none() || o.reviewer_model.trim().is_empty() {
        return Err(
            "commons export: a version needs its independent review: --score and --reviewer-model"
                .into(),
        );
    }
    if !o.independent {
        return Err("commons export: the score must come from an independent reviewer (--independent), never the author's own".into());
    }
    if let Some(why) = author_model_problem(&o.author_model) {
        return Err(why);
    }
    // Trusted models replace the server's scoring: only a certified round is packed (commons_trust.rs).
    // Tab 1.5.89: only the reviewer must be trusted; the certified prompt and the locked image are needed.
    // A local-only pack (Load in Evani.dev) skips it: it is marked and can never be sent.
    if !o.local_only
        && let Some(why) = crate::commons_trust::certify_problem(&o.reviewer_model, o.prompt.as_ref(), &o.reference_prompt, o.locked_sha256.as_deref(), o.reference.is_some(), &crate::commons_trust::list()?)
    {
        return Err(why);
    }
    let categories = match &o.categories {
        Some(p) => {
            let t = std::fs::read_to_string(p)
                .map_err(|e| format!("--categories {}: {e}", p.display()))?;
            Some(categories_value(&t, o.score)?)
        }
        None => None,
    };
    if !o.author_model.is_empty()
        && o.author_model == o.reviewer_model
        && o.reviewer_account.is_empty()
    {
        return Err("commons export: the reviewer is named as the author's own model with no account of its own: not an independent review".into());
    }
    let root = &o.root;
    let commit = git_s(
        root,
        &["rev-parse", "--verify", &format!("{}^{{commit}}", o.commit)],
    )?;
    // `base`: the engine the round's change is made on. A round already folded
    // into the main branch (its merge-base with it is itself) is found where it
    // joined, and its change is the one it brought on the engine under it.
    let (base, fold_pt) = match &o.base {
        Some(b) => (
            git_s(root, &["rev-parse", "--verify", &format!("{b}^{{commit}}")])?,
            None,
        ),
        None => {
            let onto = match &o.onto {
                Some(x) => x.clone(),
                None => default_onto(root)?,
            };
            let mb = git_s(root, &["merge-base", &commit, &onto])?;
            if mb == commit {
                let fp = fold_point(root, &commit, &onto)?;
                (fp.round_base.clone(), Some(fp))
            } else {
                (mb, None)
            }
        }
    };
    if base == commit {
        return Err(format!(
            "commons export: {} has no change of its own on top of its base (give the column's branch with --branch, or --base)",
            &commit[..12.min(commit.len())]
        ));
    }
    if fold_pt.is_none()
        && let Some(why) = engine_base_problem(&base, has_render_app(root, &o.render_app, &base))
    {
        return Err(format!("commons export refused (server preflight): {why}"));
    }
    for p in &o.leave_out {
        if !p.starts_with(DEV_SCENE_PREFIX) {
            return Err(format!(
                "--leave-out {p}: only dev-scene files under {DEV_SCENE_PREFIX} may be left out (the server's build never uses them)"
            ));
        }
    }
    // What changed, and what of it may travel.
    let names = git_s(
        root,
        &["diff", "--name-status", "--no-renames", &base, &commit],
    )?;
    let mut paths = vec![];
    let mut left_out = vec![];
    for l in names.lines() {
        let Some((_, p)) = l.split_once('\t') else {
            continue;
        };
        let p = p.trim().to_string();
        if o.leave_out.contains(&p) {
            left_out.push(format!("{p} (--leave-out: dev scene only)"));
            continue;
        }
        match path_problem(&p) {
            None => paths.push(p),
            Some(why) => {
                // A change inside the library that must not travel is refused, and so is
                // a changed lock file or crate manifest elsewhere (new dependencies the
                // version would need); docs, DECISIONS and the like are just left out.
                let name = p.rsplit('/').next().unwrap_or(&p);
                if ALLOWED_DIRS.iter().any(|d| p.starts_with(d)) {
                    return Err(format!("commons export refused: {why}"));
                }
                if name == "Cargo.lock" || name == "Cargo.toml" {
                    return Err(format!(
                        "commons export refused: `{p}` changed: a version may not bring new dependencies or crates"
                    ));
                }
                left_out.push(p);
            }
        }
    }
    if let Some(p) = o
        .leave_out
        .iter()
        .find(|p| !left_out.iter().any(|l| l.starts_with(p.as_str())))
    {
        return Err(format!("--leave-out {p}: the round doesn't change that file"));
    }
    if paths.is_empty() {
        return Err(
            "commons export: nothing in the procedural library or material crates changed".into(),
        );
    }
    let mut args: Vec<&str> = vec![
        "diff",
        "--no-color",
        "--no-ext-diff",
        "--no-renames",
        "--text",
        "--full-index",
        "-U3",
        &base,
        &commit,
        "--",
    ];
    args.extend(paths.iter().map(String::as_str));
    let patch = git(root, &args)?;
    let patch_text = String::from_utf8(patch.clone())
        .map_err(|_| "commons export: the diff is not UTF-8 text")?;
    let fps = parse_patch(&patch_text)?;
    let mut files = vec![];
    let mut base_blobs = Map::new();
    let mut problems = vec![];
    let mut bases: Vec<(String, Vec<u8>)> = vec![];
    for fp in &fps {
        let b = git_show(root, &base, &fp.path)?;
        let a = git_show(root, &commit, &fp.path)?;
        let rebuilt = apply(b.as_deref(), fp)?;
        if rebuilt != a {
            return Err(format!(
                "commons export: `{}`: the diff doesn't rebuild the version's file (a bug in the exporter: please report it)",
                fp.path
            ));
        }
        problems.extend(code_problems(fp, b.as_deref(), a.as_deref()));
        if let Some(bb) = &b {
            base_blobs.insert(
                fp.path.clone(),
                Value::String(git_s(root, &["rev-parse", &format!("{base}:{}", fp.path)])?),
            );
            bases.push((fp.path.clone(), bb.clone()));
        }
        files.push(json!({
            "path": fp.path, "status": fp.status.name(),
            "base_sha256": b.as_deref().map(sha_hex), "after_sha256": a.as_deref().map(sha_hex),
        }));
    }
    if !problems.is_empty() {
        return Err(format!(
            "commons export refused:\n  {}",
            problems.join("\n  ")
        ));
    }
    // The same patch rules Evani.App and the server run before they take it.
    let server = server_patch_problems(&patch_text);
    if !server.is_empty() {
        let dev: Vec<&str> = fps
            .iter()
            .map(|f| f.path.as_str())
            .filter(|p| p.starts_with(DEV_SCENE_PREFIX) && server.iter().any(|s| s.contains(*p)))
            .collect();
        let hint = if dev.is_empty() {
            String::new()
        } else {
            format!(
                "\n  {} is the dev scene (never in the server's build): pack again with {}",
                dev.join(", "),
                dev.iter()
                    .map(|p| format!("--leave-out {p}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            )
        };
        return Err(format!(
            "commons export refused (server preflight: Evani.App and the server would refuse it):\n  {}{hint}",
            server.join("\n  ")
        ));
    }
    // A folded round: the same checks ran on the change it brought; it travels
    // as the main-branch commit that holds it, with an empty patch.
    let folded = match &fold_pt {
        Some(fp) => {
            let with_status: Vec<(String, &'static str)> = fps
                .iter()
                .map(|f| (f.path.clone(), f.status.name()))
                .collect();
            let (engine, ffiles) =
                folded_engine(root, fp, &o.render_app, &o.asset, &commit, &with_status)?;
            if let Some(why) =
                engine_base_problem(&engine, has_render_app(root, &o.render_app, &engine))
            {
                return Err(format!("commons export refused (server preflight): {why}"));
            }
            Some((engine, ffiles))
        }
        None => None,
    };
    let engine = folded
        .as_ref()
        .map_or_else(|| base.clone(), |(e, _)| e.clone());
    let (patch, files, base_blobs, bases) = if folded.is_some() {
        (vec![], vec![], Map::new(), vec![])
    } else {
        (patch, files, base_blobs, bases)
    };
    // The asset, from the version's own library list.
    let lib_after = git_show(root, &commit, "catalog/procedural/library.json")?;
    let lib_base = git_show(root, &base, "catalog/procedural/library.json")?;
    let entry = lib_after
        .as_deref()
        .and_then(|t| library_entry(t, &o.asset));
    let (category, name) = entry.clone().unwrap_or_else(|| {
        (
            o.asset.split('-').next().unwrap_or("").to_string(),
            o.asset.clone(),
        )
    });
    let in_base = lib_base
        .as_deref()
        .and_then(|t| library_entry(t, &o.asset))
        .is_some();
    let ref_class = lib_after
        .as_deref()
        .and_then(|t| library_ref_class(t, &o.asset));
    let kind: &str = match o.budget_kind.as_deref() {
        Some(k) => TRIANGLE_BUDGETS
            .iter()
            .map(|(n, _)| *n)
            .find(|n| *n == k)
            .unwrap_or("object"),
        None => budget_kind(ref_class.as_deref(), &category, &o.asset),
    };
    // The staging the round was scored with (commons.json `staging`). What the server's old
    // render app could draw is only a note now (2026-11-21): the round is certified (checked
    // above), the server renders nothing and shows the maker's own pictures (commons_staging.rs).
    let staging = crate::commons_staging::staging_at(root, &engine, &o.asset, ref_class.as_deref(), &o.reference_prompt);
    let staging_note = staging.render_note(&o.asset, &engine);
    // The scene set-up the round's view 0 was shot with (commons_setup.rs): checked with the
    // server's own rules, or none for a round shot the old way (never invented).
    let mut staging_json = staging.json();
    let setup_note = match &o.setup {
        Some(p) => {
            let read_json = |f: &Path, what: &str| -> Result<Value, String> {
                let t = std::fs::read_to_string(f).map_err(|e| format!("{what} {}: {e}", f.display()))?;
                serde_json::from_str(&t).map_err(|e| format!("{what} {}: {e}", f.display()))
            };
            let rec = read_json(p, "--setup")?;
            let card = o.item.as_deref().map(|f| read_json(f, "--item")).transpose()?;
            let judged = o
                .judged_as
                .clone()
                .or_else(|| card.as_ref().and_then(|c| c["judged_as"].as_str()).filter(|j| ["object", "scene", "behaviour"].contains(j)).map(String::from))
                .unwrap_or_else(|| staging.framing.clone());
            let item = crate::commons_setup::item_shot(root, &o.asset, &category, &judged, card.as_ref());
            let view0 = o
                .pictures
                .iter()
                .enumerate()
                .find(|(k, (_, v, _))| v.unwrap_or(*k as u32) == 0)
                .map(|(_, (_, _, f))| std::fs::read(f).map(|b| sha_hex(&b)).map_err(|e| format!("--picture {}: {e}", f.display())))
                .transpose()?;
            let src = crate::commons_setup::kit_source_at(root, &engine);
            let caps = crate::commons_setup::capabilities(&src);
            let check = crate::commons_setup::Check { asset: &o.asset, picture_sha256: view0.as_deref(), judged_as: &judged, item: &item, caps: &caps, engine: &engine };
            let (setup, framing) = crate::commons_setup::checked(&rec, &check)?;
            let note = crate::commons_setup::summary(&setup);
            staging_json["framing"] = json!(framing);
            staging_json["setup"] = setup;
            note
        }
        None => "scene set-up: none (the round's own studio shot; a certified round needs none): its own pictures travel as they are and the server renders nothing".to_string(),
    };
    let mut counted_natively = false;
    let stats_triangles = match &o.stats {
        Some(f) => {
            let t = std::fs::read_to_string(f)
                .map_err(|e| format!("--stats {}: {e}", f.display()))?;
            Some(
                serde_json::from_str::<Value>(&t)
                    .ok()
                    .and_then(|v| v.get("triangles").and_then(Value::as_u64))
                    .ok_or_else(|| {
                        format!(
                            "--stats {}: the render app's stats ({{\"triangles\": n, ...}}, asset-shoot.mjs --stats)",
                            f.display()
                        )
                    })?,
            )
        }
        // No file: the library's own native counter, on the round's code (the
        // same count `commons stats` writes). The limit below is as strict as ever.
        None => {
            let at = folded.as_ref().map_or(commit.as_str(), |(e, _)| e.as_str());
            let mats = git_show(root, at, "catalog/materials/materials.json")?;
            let c = crate::commons_stats::Count {
                root,
                commit: at,
                key: crate::commons_stats::counter_key(mats.as_deref(), &o.asset),
                style: crate::commons_stats::art_style(&o.style),
            };
            let counted = match &o.counter {
                Some(f) => f(&c),
                None => crate::commons_stats::count_native(&c),
            };
            match counted {
                Ok(n) => {
                    counted_natively = true;
                    Some(n)
                }
                Err(why) => {
                    let none = triangle_gate(None, kind, o.triangle_budget, KIND_BUDGETS_LIVE).err().unwrap_or_default();
                    return Err(format!("{none}\n  The native count failed: {why}"));
                }
            }
        }
    };
    let mut triangles_note = triangle_gate(
        stats_triangles,
        kind,
        o.triangle_budget,
        KIND_BUDGETS_LIVE,
    )?;
    if counted_natively {
        triangles_note.push_str(" (counted natively: no --stats was given)");
    }
    let area = o.area.clone().unwrap_or_else(|| {
        if in_base {
            "official".into()
        } else {
            "community".into()
        }
    });
    if area != "official" && area != "community" {
        return Err(format!("--area {area}: official or community"));
    }
    let engine_version = git_show(root, &engine, "Cargo.toml")?
        .and_then(|t| String::from_utf8(t).ok())
        .and_then(|t| t.parse::<toml::Table>().ok())
        .and_then(|t| {
            t.get("workspace")?
                .get("package")?
                .get("version")?
                .as_str()
                .map(String::from)
        })
        .unwrap_or_default();
    let made = git_s(root, &["log", "-1", "--format=%cI", &commit])?;
    let author = match &o.author {
        Some(a) => a.clone(),
        None => git_s(root, &["log", "-1", "--format=%an", &commit])?,
    };
    let branch = o.commit.clone();

    // Build in a fresh staging folder, then rename to <asset>@<style>-<hash12>.
    // --dry-run: the same package, made in the temp folder and removed after.
    let out_dir = if o.dry_run {
        std::env::temp_dir().join(format!("evani-commons-dry-run-{}-{}", std::process::id(), DRY_N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)))
    } else {
        o.out.clone()
    };
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let stage = out_dir.join(format!(".staging-{}", std::process::id()));
    if stage.exists() {
        std::fs::remove_dir_all(&stage).map_err(|e| format!("{}: {e}", stage.display()))?;
    }
    let res = (|| -> Result<ExportResult, String> {
        write_file(&stage.join("patch.diff"), &patch)?;
        for (p, b) in &bases {
            write_file(&stage.join("code").join("base").join(p), b)?;
        }
        // A folded round's files as they are at the engine commit (the round's own).
        let mut folded_json = Value::Null;
        if let Some((_, ffiles)) = &folded {
            let mut recs = vec![];
            for f in ffiles {
                if let Some(b) = &f.copy {
                    write_file(&stage.join("code").join("base").join(&f.path), b)?;
                }
                recs.push(json!({
                    "path": f.path, "status": f.status, "compared": f.compared,
                    "copy": f.copy.is_some(), "sha256": f.copy.as_deref().map(sha_hex),
                    "engine_blob": f.engine_blob, "round_blob": f.round_blob,
                }));
            }
            let fp = fold_pt.as_ref().ok_or("commons export: a folded round lost its fold")?;
            folded_json = json!({
                "round_commit": commit, "round_base": fp.round_base, "fold": fp.fold,
                "engine": engine, "files": recs,
            });
        }
        // Params: an object of finite numbers.
        let params: Map<String, Value> = match &o.params {
            Some(p) => {
                let t = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
                let v: Value =
                    serde_json::from_str(&t).map_err(|e| format!("{}: {e}", p.display()))?;
                v.as_object()
                    .cloned()
                    .ok_or("--params: a JSON object of param names to numbers")?
            }
            None => Map::new(),
        };
        if let Some(p) = params_problem(&params) {
            return Err(p);
        }
        write_file(
            &stage.join("params.json"),
            format!(
                "{}\n",
                serde_json::to_string_pretty(&Value::Object(params)).map_err(|e| e.to_string())?
            )
            .as_bytes(),
        )?;
        // The reference and its untouched original.
        let mut reference = json!({ "file": Value::Null, "sha256": Value::Null, "generator": o.reference_generator, "prompt": o.reference_prompt, "made": o.reference_made, "original": Value::Null });
        // `sha256` names the item's reference file itself (the server compares it with its
        // locked one; Evani.App's docs/evani-commons.md 2.3): never the hash of the small
        // reference.jpg preview, which is re-encoded. `source_sha256` is the picture the
        // round was scored against.
        let mut ref_note = None;
        if let Some(r) = &o.reference {
            let b = std::fs::read(r).map_err(|e| format!("{}: {e}", r.display()))?;
            let (j, _, _) = picture_jpeg(&b, REF_MAX_SIDE)
                .map_err(|e| format!("--reference {}: {e}", r.display()))?;
            write_file(&stage.join("reference.jpg"), &j)?;
            let scored = sha_hex(&b);
            let mut item_sha = scored.clone();
            if let Some(locked) = o.locked_sha256.as_deref().filter(|l| *l != scored) {
                let (from, diff) = locked_reference(&o.root, &o.asset, locked, &b)?;
                ref_note = Some(format!(
                    "reference: the round was scored against {} and Evani.app locked {} ({from}): the same picture (mean difference {diff:.1} of 255), so the package names the locked one",
                    &scored[..12],
                    &locked[..12]
                ));
                item_sha = locked.to_string();
            }
            reference["file"] = json!("reference.jpg");
            reference["sha256"] = json!(item_sha);
            reference["source_sha256"] = json!(scored);
            if o.locked_sha256.is_some() {
                // checked above: the package names Evani.app's locked reference image (tab 1.5.89 needs it)
                reference["locked"] = json!(true);
            }
        } else if o.locked_sha256.is_some() {
            return Err(
                "--locked-sha256 needs --reference (the picture the round was scored against)"
                    .into(),
            );
        }
        let mut warnings = vec![];
        if let Some(r) = &o.reference_original {
            let b = std::fs::read(r).map_err(|e| format!("{}: {e}", r.display()))?;
            if !b.starts_with(b"\x89PNG\r\n\x1a\n") {
                return Err(format!(
                    "--reference-original {}: the generator's untouched PNG",
                    r.display()
                ));
            }
            if b.len() as u64 > MAX_ORIGINAL {
                return Err(format!("--reference-original {}: over 8 MB", r.display()));
            }
            if !png_has_c2pa(&b) {
                warnings.push("the original reference has no C2PA content credentials: the server refuses it for a new Community item".to_string());
            }
            write_file(&stage.join("reference-original.png"), &b)?;
            reference["original"] = json!("reference-original.png");
            reference["original_sha256"] = json!(sha_hex(&b));
        } else if area == "community" {
            warnings.push(
                "a new Community item needs --reference-original (the generator's untouched PNG)"
                    .to_string(),
            );
        }
        // Round pictures.
        if o.pictures.len() > MAX_PICTURES {
            return Err(format!("at most {MAX_PICTURES} pictures"));
        }
        let mut pics = vec![];
        let mut seen = BTreeSet::new();
        for (k, (r, v, f)) in o.pictures.iter().enumerate() {
            let round = r.or(o.round).unwrap_or(0);
            let view = v.unwrap_or(k as u32);
            if !seen.insert((round, view)) {
                return Err(format!("two pictures for round {round} view {view}"));
            }
            let b = std::fs::read(f).map_err(|e| format!("{}: {e}", f.display()))?;
            let (j, w, h, as_sent) = round_picture(&b)
                .map_err(|e| format!("--picture {}: {e}", f.display()))?;
            let file = if view == 0 {
                format!("rounds/round{round}.jpg")
            } else {
                format!("rounds/round{round}-v{view}.jpg")
            };
            write_file(&stage.join(&file), &j)?;
            // The author's own picture (2026-11-21): `as_sent` true is its exact bytes;
            // `source_sha256` is the file the author sent, either way. Never a re-shoot.
            pics.push(json!({ "file": file, "round": round, "view": view, "sha256": sha_hex(&j), "width": w, "height": h, "source_sha256": sha_hex(&b), "as_sent": as_sent }));
        }
        let year = made.get(..4).unwrap_or("2026").to_string();
        write_file(&stage.join("LICENSE"), mit(&year, &author).as_bytes())?;
        let score = o.score.unwrap_or(0.0);
        let readme = format!(
            "# {name} ({style})\n\nAn Evani.commons asset version: the procedural code of the library asset `{key}` in the `{style}` style, as Asset Studio round {round} left it.\n\n- Independent review: {score} of 5 ({rm}), made by {am}: both trusted models, scored against the item's reference picture. Evani.app shows it only after its owner approves it.\n- Built on Evani.Dev {ev} ({c12}).\n- Code: {code}\n\nAdopt it: `cargo xtask commons import <this folder>`, then `cargo xtask check`.\n\nLicence: MIT (see LICENSE).\n",
            name = name,
            style = o.style,
            key = o.asset,
            round = o.round.map_or("?".into(), |r| r.to_string()),
            score = score,
            rm = o.reviewer_model,
            am = o.author_model,
            ev = engine_version,
            c12 = &engine[..12.min(engine.len())],
            code = match (&folded, &fold_pt) {
                (Some((_, ff)), Some(fp)) => format!(
                    "already in that engine commit: the round ({r12}) was folded into Evani.Dev's main branch at {f12}, so `patch.diff` is empty and `code/base` holds the {n} file(s) it changed, as they are at that commit (the round's own; no meshes, no textures).",
                    r12 = &commit[..12.min(commit.len())],
                    f12 = &fp.fold[..12.min(fp.fold.len())],
                    n = ff.len()
                ),
                _ => format!(
                    "{} file(s) in `patch.diff` (no meshes, no textures).",
                    fps.len()
                ),
            }
        );
        write_file(&stage.join("README.md"), readme.as_bytes())?;
        // The library's Cargo feature for the asset: a material's short key (its long
        // catalogue key, the package's `asset.key`, names no feature).
        let feature = crate::commons_ids::Ids::at_commit(&o.root, &commit).feature(&o.asset);
        let render = json!({
            "app": "examples/proc-field/apps/proc-field",
            "scene_feature": o.scene,
            "asset_feature": format!("evani-procedural-lib/{feature}"),
            "view_param": o.view_param,
            "views": o.views,
            "size": o.size,
        });
        let mut manifest = json!({
            "format": FORMAT,
            "asset": { "key": o.asset, "category": category, "name": name, "style": o.style, "feature": format!("evani-procedural-lib/{feature}") },
            "area": area,
            "based_on": o.based_on,
            "version": { "column": o.column, "round": o.round, "branch": branch, "commit": commit, "made": made,
                         "fold": fold_pt.as_ref().map(|f| f.fold.clone()) },
            "score": { "value": score, "scale": "0-5, half stars", "independent": true, "reviewer_model": o.reviewer_model,
                       "reviewer_account": o.reviewer_account, "reviewed_at": o.reviewed_at, "author_model": o.author_model, "summary": o.summary },
            "reference": reference,
            "engine": { "version": engine_version, "commit": engine, "base_blobs": Value::Object(base_blobs.clone()) },
            "code": { "patch": "patch.diff",
                      "paths": if folded.is_some() { vec![] } else { fps.iter().map(|f| f.path.clone()).collect::<Vec<_>>() },
                      "sha256": sha_hex(&patch), "bytes": patch.len(), "base_dir": "code/base", "files": files },
            "params": { "file": "params.json" },
            "render": render,
            "licence": { "spdx": "MIT", "author": author, "year": year.parse::<u32>().unwrap_or(2026) },
            "pictures": pics,
            "content_hash": "",
        });
        if o.local_only {
            manifest["local_only"] = json!(true);
        }
        // Tab 1.5.89: the certified reference prompt and the helper threads (additive fields).
        if let Some(p) = &o.prompt {
            manifest["reference"]["prompt_id"] = json!(p.id);
            manifest["reference"]["prompt_version"] = json!(p.version);
            manifest["reference"]["prompt_sha256"] = json!(p.sha256);
        }
        if !o.reviewer_thread.is_empty() {
            manifest["score"]["reviewer_thread"] = json!(o.reviewer_thread);
        }
        if !o.author_thread.is_empty() {
            manifest["score"]["author_thread"] = json!(o.author_thread);
        }
        if !folded_json.is_null() {
            manifest["code"]["folded"] = folded_json.clone();
        }
        manifest["staging"] = staging_json.clone();
        if let Some(c) = &categories {
            // v1.5.36: a categories round carries its five scores and reasons (the radar chart's data)
            manifest["score"]["categories"] = c.clone();
        }
        let text = format!(
            "{}\n",
            serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?
        );
        write_file(&stage.join("commons.json"), text.as_bytes())?;
        let hash = content_hash(&stage)?;
        let filled = text.replacen(
            HASH_PLACEHOLDER,
            &format!("\"content_hash\": \"{hash}\""),
            1,
        );
        write_file(&stage.join("commons.json"), filled.as_bytes())?;
        // What packs, imports: the package just made is imported (planned) at its own
        // engine commit by the importer's own planner before it is kept, so a package the
        // library build can't take in is never left in the out folder.
        importable(root, &stage, None).map_err(|e| {
            format!("commons export refused (it would not import): {}", e.replace(&stage.display().to_string(), "the package"))
        })?;
        let hex = hash.trim_start_matches("sha256:");
        let dir = out_dir.join(format!("{}@{}-{}", o.asset, o.style, &hex[..12]));
        // The same content hash: the folder is this package already. A copy that no longer
        // verifies (build output added after it was made, say a target/ from a cargo run in
        // that folder) is replaced by the clean one just made.
        if dir.exists() && verify(&dir).is_ok() {
            std::fs::remove_dir_all(&stage).map_err(|e| e.to_string())?;
        } else {
            if dir.exists() {
                std::fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            std::fs::rename(&stage, &dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let pkg = verify(&dir)?;
        let mut report = pkg.summary();
        // The load plan beside the package (commons_load.rs): never inside it (the
        // server checks the package's file list) and never a reason to refuse it.
        if !o.dry_run {
            let at = Some(commit.as_str());
            let lib = crate::commons_load::source_at(&o.root, at, "catalog/procedural/library.json").unwrap_or_default();
            let blk = crate::commons_load::source_at(&o.root, at, "catalog/procedural/blocks.json").unwrap_or_default();
            let refs = crate::commons_load::source_at(&o.root, at, "catalog/procedural/ref_classes.json");
            let mats = crate::commons_load::source_at(&o.root, at, "catalog/materials/materials.json");
            let src = crate::commons_load::Sources { library: &lib, blocks: &blk, ref_classes: refs.as_deref(), materials: mats.as_deref() };
            let folder = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let code = folded.is_none() && !fps.is_empty();
            let plan = crate::commons_load::library_plan(&src, &o.asset, &o.style, Some((&folder, &hash)), Some((&engine, code)));
            let path = crate::commons_load::plan_path(&dir);
            match crate::commons_load::write(&path, &plan) {
                Ok(()) => report.push_str(&format!("\n{}", crate::commons_load::summary(&path, &plan))),
                Err(e) => report.push_str(&format!("\nload plan NOT written ({e}); the package and its sending are not affected")),
            }
        }
        if !left_out.is_empty() {
            report.push_str(&format!(
                "\nleft out (not library code): {}",
                left_out.join(", ")
            ));
        }
        if let Some(n) = &ref_note {
            report.push_str(&format!("\n{n}"));
        }
        report.push_str(&format!("\n{triangles_note}"));
        report.push_str(&format!("\n{setup_note}"));
        if let Some(n) = &staging_note {
            report.push_str(&format!("\n{n}"));
        }
        for w in &warnings {
            report.push_str(&format!("\nWARN: {w}"));
        }
        if let (Some((e, ff)), Some(fp)) = (&folded, &fold_pt) {
            report.push_str(&format!(
                "\nfolded round: {} joined the main branch at {}; packed as engine commit {} (it has the server's render app and the round's own copy of: {}), with an empty patch",
                &commit[..12.min(commit.len())],
                &fp.fold[..12.min(fp.fold.len())],
                &e[..12.min(e.len())],
                ff.iter()
                    .map(|f| format!("{} ({})", f.path, f.compared))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if o.dry_run {
            report.push_str("\ncommons export --dry-run: every check passed; nothing kept");
        }
        Ok(ExportResult {
            dir,
            content_hash: hash,
            report,
            bytes: pkg.bytes,
            code_sha256: sha_hex(&patch),
            files: fps.len(),
            fold: fold_pt.as_ref().filter(|_| folded.is_some()).map(|fp| fp.fold.clone()),
        })
    })();
    if res.is_err() && stage.exists() {
        let _ = std::fs::remove_dir_all(&stage);
    }
    if o.dry_run {
        let _ = std::fs::remove_dir_all(&out_dir);
    }
    res
}

static DRY_N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn mit(year: &str, author: &str) -> String {
    format!(
        "MIT License\n\nCopyright (c) {year} {author}\n\nPermission is hereby granted, free of charge, to any person obtaining a copy\nof this software and associated documentation files (the \"Software\"), to deal\nin the Software without restriction, including without limitation the rights\nto use, copy, modify, merge, publish, distribute, sublicense, and/or sell\ncopies of the Software, and to permit persons to whom the Software is\nfurnished to do so, subject to the following conditions:\n\nThe above copyright notice and this permission notice shall be included in all\ncopies or substantial portions of the Software.\n\nTHE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR\nIMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,\nFITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE\nAUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER\nLIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,\nOUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE\nSOFTWARE.\n"
    )
}

/// The most params a version may carry (the website's `paramsProblem`).
pub const MAX_PARAMS: usize = 200;

/// The website's `paramsProblem` (Evani.App platform/protocol/commons.ts), verdict
/// for verdict: at most [`MAX_PARAMS`] entries, each named `kit.<id>.<name>`, a
/// number, and none of the render app's params the server sets itself. The
/// website refuses a package for good on any of these, so the build's preflight
/// and the packer say so first (BUGS F-46). `tools/studio/commons-static-rules.json`
/// holds this copy and the website's code to the same cases
/// (`preflight_equals_server_static_rules`).
fn params_problem(p: &Map<String, Value>) -> Option<String> {
    if p.len() > MAX_PARAMS {
        return Some(format!("params.json: {} params; a version may carry at most {MAX_PARAMS}", p.len()));
    }
    for (k, v) in p {
        if !kit_param_name(k) {
            return Some(format!(
                "params.json: `{k}` is not a param name the website takes (kit.<id>.<name>: three parts of lower-case letters, digits and _; a library param `procedural.<...>` is not one)"
            ));
        }
        if server_owned(k) {
            return Some(format!(
                "params.json: `{k}` is the server's to set (its cameras, sun, staging, studio, test scene and probes); leave it out"
            ));
        }
        if !v.as_f64().is_some_and(f64::is_finite) {
            return Some(format!("params.json: `{k}` is not a finite number"));
        }
    }
    None
}

/// `kit.<id>.<name>`: exactly three parts, the last two of lower-case letters,
/// digits and `_` (the website's `^kit\.[a-z0-9_]+\.[a-z0-9_]+$`).
fn kit_param_name(k: &str) -> bool {
    let word = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    let mut parts = k.split('.');
    parts.next() == Some("kit") && parts.next().is_some_and(word) && parts.next().is_some_and(word) && parts.next().is_none()
}

/// How the names of the render app's params the server sets itself begin, after
/// `kit.proc_field.` (the website's list, each a beginning: `staging` also
/// covers any longer name that starts with it).
pub(crate) const SERVER_PARAMS: [&str; 12] = ["cam_", "sun_", "subject_off", "stats", "test_scene", "time_", "pose", "measure", "staging", "sweep_", "view_preset", "studio_"];

/// The render app's params the server sets itself on every view (its
/// cameras, sun, clock, staging, grey studio sweep, per-object studio, test
/// scene and probes): a version may not set them (Evani.App's server refuses
/// one that does, 2026-11-11), so the exporter never writes them.
pub(crate) fn server_owned(k: &str) -> bool {
    k.strip_prefix("kit.proc_field.").is_some_and(|rest| SERVER_PARAMS.iter().any(|p| rest.starts_with(p)))
}

/// Every safety problem of one file's change.
pub fn code_problems(fp: &FilePatch, base: Option<&[u8]>, after: Option<&[u8]>) -> Vec<String> {
    let mut out = vec![];
    if let Some(p) = path_problem(&fp.path) {
        out.push(p);
        return out;
    }
    if fp.path.ends_with("/Cargo.toml") || fp.path == "Cargo.toml" {
        out.extend(cargo_toml_problem(&fp.path, base, after));
    }
    if fp.path.ends_with(".rs") {
        for (n, l) in fp.added() {
            if let Some(why) = line_problem(&l) {
                out.push(format!(
                    "`{}` near line {n}: {why} (`{}`), which shared library code may not do",
                    fp.path,
                    l.trim().chars().take(80).collect::<String>()
                ));
            }
        }
    }
    out
}

// ---------- verify ----------

/// Why a package with an empty patch and no `code.folded` is not a version (verify's words;
/// the tab and Evani.App's checks match on "it changes no code").
pub const NO_CHANGE: &str = "it changes no code: patch.diff is empty and it is not a round already folded into the main branch (no code.folded), so importing it would change nothing (a version is its round's code change; settings alone never make one)";

pub struct Package {
    pub manifest: Value,
    pub patches: Vec<FilePatch>,
    pub bases: BTreeMap<String, Vec<u8>>,
    /// A folded round's files (code.folded): its copy at the engine commit,
    /// None for a file the round deleted.
    pub folded: BTreeMap<String, Option<Vec<u8>>>,
    pub content_hash: String,
    pub bytes: u64,
    pub sizes: BTreeMap<&'static str, u64>,
}
impl Package {
    pub fn key(&self) -> String {
        format!(
            "{}@{}",
            self.manifest["asset"]["key"].as_str().unwrap_or("?"),
            self.manifest["asset"]["style"].as_str().unwrap_or("?")
        )
    }
    pub fn hash12(&self) -> String {
        self.content_hash
            .trim_start_matches("sha256:")
            .chars()
            .take(12)
            .collect()
    }
    pub fn score(&self) -> Option<f64> {
        self.manifest["score"]["value"].as_f64()
    }
    pub fn summary(&self) -> String {
        let m = &self.manifest;
        let parts: Vec<String> = self
            .sizes
            .iter()
            .map(|(k, v)| format!("{k} {}", kb(*v)))
            .collect();
        format!(
            "{} ({} area), round {}, independent score {} by {}\n  built on engine {} {}\n  code: {} file(s): {}\n  size: {} in total ({})",
            self.key(),
            m["area"].as_str().unwrap_or("?"),
            m["version"]["round"],
            m["score"]["value"],
            m["score"]["reviewer_model"].as_str().unwrap_or("?"),
            m["engine"]["version"].as_str().unwrap_or("?"),
            m["engine"]["commit"]
                .as_str()
                .map(|c| &c[..12.min(c.len())])
                .unwrap_or("?"),
            if m["code"]["folded"].is_object() {
                m["code"]["folded"]["files"].as_array().map_or(0, Vec::len)
            } else {
                self.patches.len()
            },
            if m["code"]["folded"].is_object() {
                format!(
                    "already in the engine commit (round {} folded at {}; empty patch): {}",
                    m["code"]["folded"]["round_commit"].as_str().map_or("?", |c| &c[..12.min(c.len())]),
                    m["code"]["folded"]["fold"].as_str().map_or("?", |c| &c[..12.min(c.len())]),
                    m["code"]["folded"]["files"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|f| format!(
                            "{} ({}, {})",
                            f["path"].as_str().unwrap_or("?"),
                            f["status"].as_str().unwrap_or("?"),
                            f["compared"].as_str().unwrap_or("?")
                        ))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            } else {
                self.patches
                    .iter()
                    .map(|p| format!("{} ({})", p.path, p.status.name()))
                    .collect::<Vec<_>>()
                    .join(", ")
            },
            kb(self.bytes),
            parts.join(", ")
        )
    }
}
fn kb(b: u64) -> String {
    if b >= 1024 * 1024 {
        format!("{:.2} MB", b as f64 / 1048576.0)
    } else {
        format!("{:.1} KB", b as f64 / 1024.0)
    }
}

/// Build output that can land in a package folder after it is made (a cargo
/// run there writes target/; tools leave lock files, .d and .rlib files).
pub fn is_build_output(f: &str) -> bool {
    const DIRS: &[&str] = &[
        "target",
        "node_modules",
        ".evani",
        ".vibedeck",
        ".git",
        ".cargo",
        ".fingerprint",
    ];
    const EXT: &[&str] = &[
        "lock", "d", "rlib", "rmeta", "o", "obj", "pdb", "exe", "dll", "tmp", "log",
    ];
    let parts: Vec<&str> = f.split('/').collect();
    if parts[..parts.len().saturating_sub(1)]
        .iter()
        .any(|p| DIRS.contains(p))
    {
        return true;
    }
    let name = parts.last().copied().unwrap_or("");
    matches!(name, "CACHEDIR.TAG" | ".rustc_info.json")
        || name.rsplit_once('.').is_some_and(|(_, e)| EXT.contains(&e))
}

fn allowed_package_file(f: &str) -> bool {
    if matches!(
        f,
        "commons.json"
            | "patch.diff"
            | "params.json"
            | "reference.jpg"
            | "reference-original.png"
            | "LICENSE"
            | "README.md"
    ) {
        return true;
    }
    if let Some(r) = f
        .strip_prefix("rounds/round")
        .and_then(|r| r.strip_suffix(".jpg"))
    {
        let (a, b) = r.split_once("-v").unwrap_or((r, "0"));
        return !a.is_empty()
            && a.bytes().all(|c| c.is_ascii_digit())
            && !b.is_empty()
            && b.bytes().all(|c| c.is_ascii_digit());
    }
    if let Some(p) = f.strip_prefix("code/base/") {
        return path_problem(p).is_none();
    }
    false
}

/// The first package file holding private-key material (a PEM or OpenSSH
/// private key block), if any.
fn key_material(dir: &Path, files: &[String]) -> Option<String> {
    const MARKS: &[&[u8]] = &[b"PRIVATE KEY-----", b"OPENSSH PRIVATE KEY"];
    files.iter().find_map(|f| {
        let b = std::fs::read(dir.join(f)).ok()?;
        MARKS
            .iter()
            .any(|m| b.windows(m.len()).any(|w| w == *m))
            .then(|| f.clone())
    })
}

/// Check a package folder: names and sizes, the content hash, the licence, the
/// params, the patch (allowed paths, code safety, every file rebuilt exactly).
pub fn verify(dir: &Path) -> Result<Package, String> {
    let bad = |m: String| format!("commons: {} is not a usable package: {m}", dir.display());
    let files = list_files(dir).map_err(bad)?;
    if files.len() > MAX_FILES {
        return Err(bad(format!("{} files (at most {MAX_FILES})", files.len())));
    }
    let mut total = 0u64;
    let mut sizes: BTreeMap<&'static str, u64> = BTreeMap::new();
    for f in &files {
        if !allowed_package_file(f) {
            if is_build_output(f) {
                return Err(bad(format!(
                    "`{f}` is build output, not a package file (a build ran inside the package folder): run `cargo xtask commons export` again from the project folder, which replaces the folder with a clean one"
                )));
            }
            return Err(bad(format!("`{f}` doesn't belong in a package")));
        }
        let n = std::fs::metadata(dir.join(f))
            .map_err(|e| bad(format!("{f}: {e}")))?
            .len();
        let cap = if f == "reference-original.png" {
            MAX_ORIGINAL
        } else {
            MAX_FILE
        };
        if n > cap {
            return Err(bad(format!("`{f}` is {} (at most {})", kb(n), kb(cap))));
        }
        total += n;
        let part = if f.starts_with("rounds/") {
            "pictures"
        } else if f.starts_with("reference") {
            "reference"
        } else if f.starts_with("code/") || f == "patch.diff" {
            "code"
        } else {
            "manifest and licence"
        };
        *sizes.entry(part).or_default() += n;
    }
    if total > MAX_TOTAL {
        return Err(bad(format!(
            "{} in total (at most {})",
            kb(total),
            kb(MAX_TOTAL)
        )));
    }
    let text = std::fs::read_to_string(dir.join("commons.json"))
        .map_err(|e| bad(format!("commons.json: {e}")))?;
    let m: Value = serde_json::from_str(&text).map_err(|e| bad(format!("commons.json: {e}")))?;
    // Trusted models replace the server's scoring (docs/EVANI_COMMONS.md section 4): nothing in a package is
    // signed, and no package ever holds a key.
    if m.get("review_attestation").is_some() {
        return Err(bad("commons.json holds a review_attestation: nothing in a package is signed (Evani.commons trusts the allowlisted models that made and scored the round, recorded in score.author_model and score.reviewer_model); pack it again".into()));
    }
    if let Some(f) = key_material(dir, &files) {
        return Err(bad(format!("`{f}` holds a private key: keys never go in a package")));
    }
    if m["format"].as_str() != Some(FORMAT) {
        return Err(bad(format!(
            "format is {} (this engine reads {FORMAT})",
            m["format"]
        )));
    }
    let hash = content_hash(dir).map_err(bad)?;
    if m["content_hash"].as_str() != Some(hash.as_str()) {
        return Err(bad(
            "its content hash doesn't match its files: it was changed after it was made".into(),
        ));
    }
    let key = m["asset"]["key"].as_str().unwrap_or("");
    let style = m["asset"]["style"].as_str().unwrap_or("");
    if !valid_key(key, 80) || !valid_key(style, 40) {
        return Err(bad("asset key or style is not a plain id".into()));
    }
    if m["licence"]["spdx"].as_str() != Some("MIT") || !files.iter().any(|f| f == "LICENSE") {
        return Err(bad(
            "Evani.commons takes MIT only, with its LICENSE file".into()
        ));
    }
    let params: Value = serde_json::from_slice(
        &std::fs::read(dir.join("params.json")).map_err(|e| bad(format!("params.json: {e}")))?,
    )
    .map_err(|e| bad(format!("params.json: {e}")))?;
    let params = params
        .as_object()
        .ok_or_else(|| bad("params.json is not an object".into()))?;
    if let Some(p) = params_problem(params) {
        return Err(bad(p));
    }
    let patch =
        std::fs::read(dir.join("patch.diff")).map_err(|e| bad(format!("patch.diff: {e}")))?;
    if m["code"]["sha256"].as_str() != Some(sha_hex(&patch).as_str()) {
        return Err(bad("patch.diff doesn't match its record".into()));
    }
    let patches = parse_patch(
        &String::from_utf8(patch).map_err(|_| bad("patch.diff is not UTF-8 text".into()))?,
    )
    .map_err(bad)?;
    let listed: BTreeSet<&str> = m["code"]["paths"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let in_patch: BTreeSet<&str> = patches.iter().map(|p| p.path.as_str()).collect();
    let folded_meta = m["code"]["folded"].as_object().cloned();
    if listed != in_patch {
        return Err(bad("the files in patch.diff don't match code.paths".into()));
    }
    // What packs, imports (docs/EVANI_COMMONS.md "What packs, imports"): a version is
    // its round's code change, or a round already folded into the main branch. Settings
    // alone (params.json) never reach the library: the importer and the library build
    // don't apply them, so a version with neither changes nothing anywhere.
    if patches.is_empty() && folded_meta.is_none() {
        return Err(bad(NO_CHANGE.into()));
    }
    // A folded round: no patch; code/base holds the files it changed, as they
    // are at the engine commit (the round's own, checked when it was packed).
    let mut folded = BTreeMap::new();
    if let Some(f) = &folded_meta {
        if !patches.is_empty() {
            return Err(bad("a folded version carries no patch: its code is in its engine commit".into()));
        }
        if f.get("engine").and_then(Value::as_str) != m["engine"]["commit"].as_str()
            || f.get("round_commit").and_then(Value::as_str) != m["version"]["commit"].as_str()
        {
            return Err(bad("code.folded doesn't name the version's engine and round commits".into()));
        }
        for r in f.get("files").and_then(Value::as_array).into_iter().flatten() {
            let path = r["path"]
                .as_str()
                .filter(|p| path_problem(p).is_none())
                .ok_or_else(|| bad("code.folded lists a path a version may not hold".into()))?;
            if r["copy"].as_bool() == Some(true) {
                let b = std::fs::read(dir.join("code").join("base").join(path)).map_err(|_| {
                    bad(format!("`{path}` has no copy in code/base"))
                })?;
                if r["sha256"].as_str() != Some(sha_hex(&b).as_str()) {
                    return Err(bad(format!("`{path}`: its copy doesn't match its record")));
                }
                folded.insert(path.to_string(), Some(b));
            } else if r["compared"].as_str() == Some("file") && r["status"].as_str() == Some("deleted") {
                folded.insert(path.to_string(), None);
            }
        }
        if let Some(extra) = files
            .iter()
            .filter_map(|x| x.strip_prefix("code/base/"))
            .find(|p| !matches!(folded.get(*p), Some(Some(_))))
        {
            return Err(bad(format!("`code/base/{extra}` isn't one of the folded round's files")));
        }
    }
    let records: BTreeMap<&str, &Value> = m["code"]["files"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|f| Some((f["path"].as_str()?, f)))
                .collect()
        })
        .unwrap_or_default();
    let mut bases = BTreeMap::new();
    let mut problems = vec![];
    for fp in &patches {
        let rec = records
            .get(fp.path.as_str())
            .ok_or_else(|| bad(format!("`{}` has no record in code.files", fp.path)))?;
        let base_file = dir.join("code").join("base").join(&fp.path);
        let base = if fp.status == Status::Added {
            None
        } else {
            let b = std::fs::read(&base_file)
                .map_err(|_| bad(format!("`{}` has no base copy in code/base", fp.path)))?;
            if rec["base_sha256"].as_str() != Some(sha_hex(&b).as_str()) {
                return Err(bad(format!(
                    "`{}`: its base copy doesn't match its record",
                    fp.path
                )));
            }
            Some(b)
        };
        let after = apply(base.as_deref(), fp).map_err(bad)?;
        if rec["after_sha256"].as_str() != after.as_deref().map(sha_hex).as_deref() {
            return Err(bad(format!(
                "`{}`: the patch doesn't rebuild the recorded file",
                fp.path
            )));
        }
        problems.extend(code_problems(fp, base.as_deref(), after.as_deref()));
        if let Some(b) = base {
            bases.insert(fp.path.clone(), b);
        }
    }
    if !problems.is_empty() {
        return Err(bad(format!(
            "unsafe or out-of-bounds code:\n  {}",
            problems.join("\n  ")
        )));
    }
    if let Some(pics) = m["pictures"].as_array() {
        for p in pics {
            let f = p["file"].as_str().unwrap_or("");
            let b =
                std::fs::read(dir.join(f)).map_err(|_| bad(format!("picture `{f}` is missing")))?;
            if p["sha256"].as_str() != Some(sha_hex(&b).as_str()) {
                return Err(bad(format!("picture `{f}` doesn't match its record")));
            }
        }
    }
    Ok(Package {
        manifest: m,
        patches,
        bases,
        folded,
        content_hash: hash,
        bytes: total,
        sizes,
    })
}

// ---------- import (adopt) ----------

pub struct ImportOpts {
    pub root: PathBuf,
    pub dry_run: bool,
    pub server_score: Option<f64>,
    pub version_id: Option<String>,
    pub check: bool,
    /// The adoption time to record (tests pin it; default: the package's own date).
    pub when: Option<String>,
    /// `--over-local` (E-12): every file of the package becomes the version's own
    /// file, over this project's differing copy (never merged, never refused for
    /// it). Only `commons fold --package --over-local` sets it, after its own
    /// guards (uncommitted copies, shared files, the check).
    pub over_local: bool,
}

pub struct ImportResult {
    pub written: Vec<String>,
    pub already: Vec<String>,
    pub merged: Vec<String>,
    pub report: String,
    /// The package's own `<asset>@<style>` (a material's short id in an older package).
    pub given: String,
    /// `<asset>@<style>` under the block's one name, the version's id and its content hash.
    pub key: String,
    pub version: String,
    pub content_hash: String,
    /// The project had this version already, files and record: nothing was written.
    pub adopted_before: bool,
    /// With `over_local`: the files whose own differing copy was replaced.
    pub taken: Vec<String>,
}

/// `commons import` as one answer (docs/EVANI_COMMONS.md "One answer"): done
/// with what was written, `already` when the project had the version (not one
/// byte changes), or the refusal with its code.
pub fn import_outcome(dir: &Path, o: &ImportOpts, check: &dyn Fn(&Path) -> i32) -> (crate::commons_outcome::Outcome, String) {
    use crate::commons_outcome::{Cmd, Outcome};
    match import(dir, o, check) {
        Err(words) => (Outcome::from_words(Cmd::Import, &words), String::new()),
        Ok(r) => {
            let proof = json!({
                "block": r.key, "block_id": crate::commons_ids::Ids::at(&o.root).named(&r.given),
                "version": r.version, "content_hash": r.content_hash, "source": "import",
                "written": r.written, "already": r.already.len(), "merged": r.merged,
                "recorded": !o.dry_run && !r.adopted_before, "dry_run": o.dry_run,
                "root": o.root.to_string_lossy().replace('\\', "/"),
            });
            let text = format!("{}\ncommons import: {} written, {} already as the version, {} merged", r.report, r.written.len(), r.already.len(), r.merged.len());
            (if r.adopted_before { Outcome::Already(proof) } else { Outcome::Done(proof) }, text)
        }
    }
}

/// Whether the project's record already names exactly this adoption (the
/// importer's own record and the block's current local version).
fn adopted_before(catalog: &Path, pkg: &Package, o: &ImportOpts, version: &str) -> bool {
    let Some(v) = std::fs::read_to_string(catalog).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else {
        return false;
    };
    // The record under the block's one name or an alias it was kept under before.
    let ids = crate::commons_ids::Ids::at(&o.root);
    let key = pkg.key();
    let hash = Some(pkg.content_hash.as_str());
    let adopted = ids.entries(&v["adopted"], &key).into_iter().any(|(_, a)| {
        a["content_hash"].as_str() == hash && a["version_id"].as_str() == Some(version) && o.server_score.is_none_or(|s| a["server_score"].as_f64() == Some(s))
    });
    let local = ids.entries(&v["local"], &key).into_iter().any(|(_, l)| l["content_hash"].as_str() == hash && l["version"].as_str() == Some(version));
    adopted && local
}

enum Plan {
    Write(Vec<u8>),
    Delete,
}

/// 3-way merge of one text file; Ok(None) on a conflict.
pub fn merge3(ours: &[u8], base: &[u8], theirs: &[u8]) -> Result<Option<Vec<u8>>, String> {
    let dir = std::env::temp_dir().join(format!(
        "evani-commons-merge-{}-{}",
        std::process::id(),
        MERGE_N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let r = (|| {
        let (o, b, t) = (dir.join("ours"), dir.join("base"), dir.join("theirs"));
        std::fs::write(&o, ours).map_err(|e| e.to_string())?;
        std::fs::write(&b, base).map_err(|e| e.to_string())?;
        std::fs::write(&t, theirs).map_err(|e| e.to_string())?;
        let out = Command::new("git")
            .args([
                "merge-file",
                "-p",
                "-L",
                "this project",
                "-L",
                "the version's base",
                "-L",
                "the version",
            ])
            .arg(&o)
            .arg(&b)
            .arg(&t)
            .output()
            .map_err(|e| {
                format!("git merge-file: {e} (adopting into a changed file needs git on the PATH)")
            })?;
        match out.status.code() {
            Some(0) => Ok(Some(out.stdout)),
            Some(c) if c > 0 => Ok(None),
            _ => Err(format!(
                "git merge-file: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            )),
        }
    })();
    let _ = std::fs::remove_dir_all(&dir);
    r
}
static MERGE_N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The project gate, run in-process: 0 when clean.
pub fn run_check(root: &Path) -> i32 {
    evani_guide::cli::run_in(Some(root), &["check".to_string()])
}

/// Adopt a package into the project at `o.root`: every file is planned first
/// (a 3-way merge when the project's copy changed since the version's base),
/// and nothing is written unless every file merges cleanly. With `check`,
/// the project gate runs after, and a check that was clean before and isn't
/// after undoes the whole import.
/// What adopting a package would do, file by file: the one planner `import` and
/// `importable` share, so what the check passes is exactly what the import does.
struct ImportPlan {
    plans: Vec<(String, Plan, bool)>,
    already: Vec<String>,
    merged: Vec<String>,
    conflicts: Vec<String>,
    folded_off: Vec<String>,
    /// Each file's state, in the package's order (`commons fold --package --explain`).
    states: Vec<FileState>,
    /// With `take`: the files whose own differing copy the version's file replaces.
    taken: Vec<String>,
}

/// One file of a package against a project's copy (E-12): `as-version` (already
/// the version's), `as-base` (the version's base: it takes the version's file),
/// `merges` (changed here elsewhere: a clean 3-way merge), `conflict` (changed
/// here where the version changes it, or missing, or a different file already
/// there: the plain reason is `why`).
#[derive(Debug, Clone, PartialEq)]
pub struct FileState {
    pub path: String,
    pub state: &'static str,
    pub why: Option<String>,
}

/// A project's file at a path (None: no file there).
type ReadFile<'a> = dyn Fn(&str) -> Result<Option<Vec<u8>>, String> + 'a;

/// Plan adopting `pkg` into a project whose file at a path reads as `read(path)`
/// (None: no file there).
/// With `take` (`--over-local`), a file this project changed is not merged or
/// refused: the version's own file replaces it, and it is listed in `taken`.
fn plan_import(
    pkg: &Package,
    read: &ReadFile<'_>,
    take: bool,
) -> Result<ImportPlan, String> {
    let mut plans: Vec<(String, Plan, bool)> = vec![];
    let (mut already, mut merged, mut conflicts) = (vec![], vec![], vec![]);
    let (mut states, mut taken) = (vec![], vec![]);
    let state = |path: &str, state: &'static str, why: Option<&str>| FileState { path: path.to_string(), state, why: why.map(str::to_string) };
    for fp in &pkg.patches {
        let base = pkg.bases.get(&fp.path).map(Vec::as_slice);
        let theirs = apply(base, fp)?;
        let ours_raw = read(&fp.path)?;
        let (ours, crlf) = match &ours_raw {
            Some(b) => {
                let (x, c) = lf(b);
                (Some(x), c)
            }
            None => (None, false),
        };
        // The version's own file, as it is: what `take` writes over a differing copy.
        let own = || match theirs.as_deref() {
            Some(t) => Plan::Write(t.to_vec()),
            None => Plan::Delete,
        };
        let plan = match (fp.status, ours.as_deref(), theirs.as_deref()) {
            (_, o2, t) if o2 == t => {
                already.push(fp.path.clone());
                states.push(state(&fp.path, "as-version", None));
                continue;
            }
            (Status::Added, None, Some(t)) => {
                states.push(state(&fp.path, "as-base", None));
                Plan::Write(t.to_vec())
            }
            (Status::Deleted, Some(x), None) if Some(x) == base => {
                states.push(state(&fp.path, "as-base", None));
                Plan::Delete
            }
            (Status::Modified, Some(x), Some(t)) if Some(x) == base => {
                states.push(state(&fp.path, "as-base", None));
                Plan::Write(t.to_vec())
            }
            (Status::Modified, Some(x), Some(t)) => match merge3(x, base.unwrap_or(b""), t)? {
                Some(_) if take => {
                    states.push(state(&fp.path, "merges", Some("changed here elsewhere in the file")));
                    taken.push(fp.path.clone());
                    own()
                }
                Some(m) => {
                    merged.push(fp.path.clone());
                    states.push(state(&fp.path, "merges", Some("changed here elsewhere in the file")));
                    Plan::Write(m)
                }
                None => {
                    let why = "changed here in the same places";
                    states.push(state(&fp.path, "conflict", Some(why)));
                    if !take {
                        conflicts.push(format!("{} ({why})", fp.path));
                        continue;
                    }
                    taken.push(fp.path.clone());
                    own()
                }
            },
            (s, o2, _) => {
                let why = match (s, o2) {
                    (Status::Modified, None) => "missing in this project",
                    (Status::Added, Some(_)) => "this project already has a different file there",
                    _ => "changed here since the version's base",
                };
                states.push(state(&fp.path, "conflict", Some(why)));
                if !take {
                    conflicts.push(format!("{} ({why})", fp.path));
                    continue;
                }
                taken.push(fp.path.clone());
                own()
            }
        };
        plans.push((fp.path.clone(), plan, crlf));
    }
    // A folded round is part of its engine commit: adopted when this project's
    // files are that commit's; never written over a different copy (there is
    // no older base to merge with).
    let mut folded_off = vec![];
    for (path, copy) in &pkg.folded {
        let raw = read(path).ok().flatten();
        let crlf = raw.as_deref().is_some_and(|b| lf(b).1);
        let ours = raw.map(|b| lf(&b).0);
        let theirs = copy.as_deref().map(|b| lf(b).0);
        if ours == theirs {
            already.push(path.clone());
            states.push(state(path, "as-version", None));
        } else {
            states.push(state(path, "conflict", Some("this project's copy is not the one of the engine commit the version was folded into")));
            if take {
                taken.push(path.clone());
                plans.push((path.clone(), theirs.map_or(Plan::Delete, Plan::Write), crlf));
            } else {
                folded_off.push(path.clone());
            }
        }
    }
    Ok(ImportPlan { plans, already, merged, conflicts, folded_off, states, taken })
}

/// Each file of `pkg` against a project's files as they are at `commit` (read
/// from git; nothing is checked out or written): the importer's own planner, so
/// what `--explain` says is what the import does (E-12).
pub fn file_states_at(root: &Path, commit: &str, pkg: &Package) -> Result<Vec<FileState>, String> {
    let read = |p: &str| git_show(root, commit, p);
    Ok(plan_import(pkg, &read, false)?.states)
}

/// One file `--over-local` would write (or delete), as [`over_local_files_at`]
/// sees it: this project's copy at a commit, the version's own file, the
/// version's base copy (all with LF line ends), and the file's state.
#[derive(Debug, Clone)]
pub struct OverFile {
    pub path: String,
    pub state: &'static str,
    pub ours: Option<Vec<u8>>,
    pub theirs: Option<Vec<u8>>,
    pub base: Option<Vec<u8>>,
    /// The base copy's git blob id as the package records it (`engine.base_blobs`).
    pub base_blob: Option<String>,
}

/// Every file taking `pkg` over this project's copy at `commit` would write,
/// by the importer's own planner with `--over-local` (read from git; nothing
/// is checked out or written): what `commons fold --package --explain` weighs
/// for `over_local.breaks`.
pub fn over_local_files_at(root: &Path, commit: &str, pkg: &Package) -> Result<Vec<OverFile>, String> {
    let read = |p: &str| git_show(root, commit, p);
    let ImportPlan { plans, states, .. } = plan_import(pkg, &read, true)?;
    let mut out = vec![];
    for (path, plan, _) in &plans {
        let state = states.iter().find(|s| s.path == *path).map_or("as-base", |s| s.state);
        let theirs = match plan {
            Plan::Write(b) => Some(lf(b).0),
            Plan::Delete => None,
        };
        let ours = read(path)?.map(|b| lf(&b).0);
        let base = pkg.bases.get(path).map(|b| lf(b).0);
        let base_blob = pkg.manifest["engine"]["base_blobs"][path.as_str()].as_str().map(str::to_string);
        out.push(OverFile { path: path.clone(), state, ours, theirs, base, base_blob });
    }
    Ok(out)
}

fn engine12(pkg: &Package) -> String {
    pkg.manifest["engine"]["commit"]
        .as_str()
        .map(|c| c[..12.min(c.len())].to_string())
        .unwrap_or_default()
}

/// The import's refusal for a plan that can't be adopted, or None.
fn plan_refusal(pkg: &Package, p: &ImportPlan) -> Option<String> {
    let c12 = engine12(pkg);
    if !p.folded_off.is_empty() {
        return Some(format!(
            "This version is part of engine commit {c12} (its round was folded into Evani.Dev's main branch), and this project's copy differs. Nothing was changed.\n  {}\n  fix: update this project's engine to {c12} or later",
            p.folded_off.join("\n  ")
        ));
    }
    if !p.conflicts.is_empty() {
        return Some(format!(
            "This version can't be adopted into this project: its code was made on engine {c12} and this project's copy differs where it changes things. Nothing was changed.\n  {}\n  fix: update this project's engine to {c12} or later, or pick a version made on your engine",
            p.conflicts.join("\n  ")
        ));
    }
    None
}

/// What [`importable`] proved.
#[derive(Debug)]
pub struct Importable {
    /// The engine commit it was checked at (full SHA).
    pub at: String,
    /// True when `at` is the package's own engine commit (its declared base).
    pub at_base: bool,
    pub written: Vec<String>,
    pub already: Vec<String>,
    pub merged: Vec<String>,
}

/// Can this package be imported (`commons import`, what the library build runs) into a
/// clean checkout of `at` (default: its own engine commit)? Cheaply, with no checkout and
/// no build: the package is verified, then the importer's own planner runs against the
/// files of that commit read from git. At its declared base it must adopt cleanly with
/// nothing merged (its base copies are that commit's files) and change at least one file
/// (or, folded, find every file already as the version). Proves: the import at that commit
/// writes exactly the round's files and refuses nothing. Doesn't prove: that the result
/// builds (the round's own build and `library build` do that) or how it sits on a later
/// base with other versions (the library builder's clash hold-back).
pub fn importable(root: &Path, dir: &Path, at: Option<&str>) -> Result<Importable, String> {
    let pkg = verify(dir)?;
    let own = pkg.manifest["engine"]["commit"].as_str().unwrap_or("").to_string();
    let want = at.map(str::to_string).unwrap_or_else(|| own.clone());
    let commit = git_s(root, &["rev-parse", "--verify", "--quiet", &format!("{want}^{{commit}}")])
        .map_err(|_| format!("commons: {} can't be checked for import: its engine commit {} isn't in this project's history, so nothing can prove it imports (fetch Evani.Dev's main branch, then check again)", dir.display(), &want[..12.min(want.len())]))?;
    let at_base = commit == own;
    let read = |p: &str| git_show(root, &commit, p);
    let plan = plan_import(&pkg, &read, false)?;
    let no = |why: String| format!("commons: {} can't be imported at engine {}: {why}", dir.display(), &commit[..12]);
    if let Some(r) = plan_refusal(&pkg, &plan) {
        return Err(no(r));
    }
    if at_base && !plan.merged.is_empty() {
        return Err(no(format!(
            "its base copies aren't the files of its own engine commit ({}), so code/base and engine.commit disagree; pack it again",
            plan.merged.join(", ")
        )));
    }
    let written: Vec<String> = plan.plans.iter().map(|(p, _, _)| p.clone()).collect();
    // (a folded round is part of its engine commit: there it is "already", whatever it lists)
    if at_base && written.is_empty() && !pkg.manifest["code"]["folded"].is_object() {
        return Err(no("at its own engine commit it would change no file: the round's change is already there".into()));
    }
    Ok(Importable { at: commit, at_base, written, already: plan.already, merged: plan.merged })
}

pub fn import(
    dir: &Path,
    o: &ImportOpts,
    check: &dyn Fn(&Path) -> i32,
) -> Result<ImportResult, String> {
    let pkg = verify(dir)?;
    let root = &o.root;
    let read = |p: &str| -> Result<Option<Vec<u8>>, String> {
        let target = root.join(p);
        if target.exists() {
            Ok(Some(std::fs::read(&target).map_err(|e| format!("{}: {e}", target.display()))?))
        } else {
            Ok(None)
        }
    };
    let ImportPlan { plans, already, merged, conflicts, folded_off, taken, .. } = plan_import(&pkg, &read, o.over_local)?;
    if let Some(r) = plan_refusal(&pkg, &ImportPlan { plans: vec![], already: vec![], merged: vec![], conflicts, folded_off, states: vec![], taken: vec![] }) {
        return Err(r);
    }
    let written: Vec<String> = plans.iter().map(|(p, _, _)| p.clone()).collect();
    let mut report = format!(
        "{}: {} file(s) to change, {} already as the version",
        pkg.key(),
        written.len(),
        already.len()
    );
    if !merged.is_empty() {
        report.push_str(&format!(
            ", {} merged with this project's own changes ({})",
            merged.len(),
            merged.join(", ")
        ));
    }
    let catalog = root.join("catalog").join("procedural").join("commons.json");
    let version = o.version_id.clone().unwrap_or_else(|| pkg.hash12());
    // One name per block: a package keyed by a material's short id is recorded under its long one.
    let ids = crate::commons_ids::Ids::at(root);
    let key = ids.block(&pkg.key());
    // Running it twice is once: every file is the version's already and the
    // project's record names this very adoption, so nothing is written at all.
    let was_adopted = written.is_empty() && adopted_before(&catalog, &pkg, o, &version);
    let result = |report: String, written: Vec<String>, already: Vec<String>, merged: Vec<String>| ImportResult {
        written,
        already,
        merged,
        report,
        given: pkg.key(),
        key: key.clone(),
        version: version.clone(),
        content_hash: pkg.content_hash.clone(),
        adopted_before: was_adopted,
        taken: taken.clone(),
    };
    if o.dry_run {
        report.push_str("\ncommons import --dry-run: nothing written");
        return Ok(result(report, written, already, merged));
    }
    if was_adopted {
        report.push_str(&format!("\ncommons import: {key} ({version}) is adopted already; nothing written"));
        return Ok(result(report, written, already, merged));
    }
    let before_clean = if o.check {
        Some(check(root) == 0)
    } else {
        None
    };
    // Write: keep every original in memory so a failure puts them all back.
    let refs = root
        .join("catalog")
        .join("procedural")
        .join("references.json");
    let mut undo: Vec<(PathBuf, Option<Vec<u8>>)> = vec![];
    for p in [&catalog, &refs] {
        undo.push((p.to_path_buf(), std::fs::read(p).ok()));
    }
    let restore = |undo: &[(PathBuf, Option<Vec<u8>>)]| {
        for (p, b) in undo.iter().rev() {
            let _ = match b {
                Some(b) => std::fs::write(p, b),
                None => std::fs::remove_file(p).or(Ok(())),
            };
        }
    };
    // Each file as it was and as it is written: the version's history keeps
    // both hashes and the earlier copy, so a rollback can put it back.
    let mut changed: Vec<crate::commons_registry_cli::Changed> = vec![];
    let res = (|| -> Result<(), String> {
        for (path, plan, crlf) in &plans {
            let target = root.join(path);
            let before = std::fs::read(&target).ok();
            undo.push((target.clone(), before.clone()));
            match plan {
                Plan::Write(b) => {
                    let bytes = if *crlf { to_crlf(b) } else { b.clone() };
                    let tmp = target.with_extension("commons-tmp");
                    write_file(&tmp, &bytes)?;
                    std::fs::rename(&tmp, &target)
                        .map_err(|e| format!("{}: {e}", target.display()))?;
                    changed.push((path.clone(), before, Some(bytes)));
                }
                Plan::Delete => {
                    std::fs::remove_file(&target)
                        .map_err(|e| format!("{}: {e}", target.display()))?;
                    changed.push((path.clone(), before, None));
                }
            }
        }
        record_adoption(&pkg, &key, &ids, o, &catalog, &written, &changed)?;
        if let Ok(t) = std::fs::read_to_string(&refs) {
            let score = o.server_score.or(pkg.score());
            // The library's reference scores are keyed by the asset under any of its names.
            let named = pkg.manifest["asset"]["key"].as_str().map(|a| ids.spellings(a)).unwrap_or_default();
            if let Some(s) = score
                && let Some(nt) = named.iter().find_map(|a| set_reference_score(&t, a, s))
            {
                std::fs::write(&refs, nt).map_err(|e| format!("{}: {e}", refs.display()))?;
            }
        }
        Ok(())
    })();
    if let Err(e) = res {
        restore(&undo);
        return Err(format!(
            "commons import failed and was undone (nothing changed): {e}"
        ));
    }
    if let Some(was_clean) = before_clean {
        let now_clean = check(root) == 0;
        if was_clean && !now_clean {
            restore(&undo);
            return Err("This version was undone: the project's check was clean before it and isn't with it. Nothing was changed.".into());
        }
        report.push_str(if now_clean {
            "\ncheck: clean"
        } else {
            "\ncheck: not clean (it wasn't clean before the import either)"
        });
    }
    // Final: keep each changed file's earlier copy for `commons registry version rollback --restore`.
    crate::commons_registry_cli::keep_before_copies(root, &key, &version, &changed);
    report.push_str(&format!(
        "\ncommons import: adopted {key} ({}), recorded in catalog/procedural/commons.json",
        pkg.hash12()
    ));
    Ok(result(report, written, already, merged))
}

fn record_adoption(
    pkg: &Package,
    key: &str,
    ids: &crate::commons_ids::Ids,
    o: &ImportOpts,
    catalog: &Path,
    written: &[String],
    changed: &[crate::commons_registry_cli::Changed],
) -> Result<(), String> {
    let mut v: Value = match std::fs::read_to_string(catalog) {
        Ok(t) => serde_json::from_str(&t).map_err(|e| format!("{}: {e}", catalog.display()))?,
        Err(_) => {
            json!({ "format": ADOPTED_FORMAT, "about": "Evani.commons versions adopted into this project (cargo xtask commons import; docs/EVANI_COMMONS.md). Written by the importer.", "adopted": {} })
        }
    };
    let m = &pkg.manifest;
    let rec = json!({
        "version_id": o.version_id.clone().unwrap_or_else(|| pkg.hash12()),
        "content_hash": pkg.content_hash,
        "score": m["score"]["value"],
        "reviewer_model": m["score"]["reviewer_model"],
        "server_score": o.server_score,
        "engine_commit": m["engine"]["commit"],
        "author": m["licence"]["author"],
        "area": m["area"],
        "round": m["version"]["round"],
        "files": written,
        "adopted_at": o.when.clone().unwrap_or_else(|| m["version"]["made"].as_str().unwrap_or("").to_string()),
    });
    let adopted = v
        .get_mut("adopted")
        .and_then(Value::as_object_mut)
        .ok_or_else(|| format!("{}: no \"adopted\" object", catalog.display()))?;
    adopted.insert(key.to_string(), rec.clone());
    // The block's current local version, as `commons fold` records its own
    // (what `commons status` reads; docs/EVANI_COMMONS.md "One answer").
    let categories = &m["score"]["categories"];
    let local = json!({
        "version": rec["version_id"], "content_hash": pkg.content_hash, "source": "import",
        "round": Value::Null, "round_commit": m["version"]["commit"],
        "score": { "stars": o.server_score.or(pkg.score()), "total": categories["total"], "cats": categories["scores"] },
        "at": rec["adopted_at"],
    });
    if !v["local"].is_object() {
        v["local"] = json!({});
    }
    v["local"][key] = local;
    // A record still under an alias of this block goes to `merged`, whole (one name per block).
    let at = rec["adopted_at"].as_str().unwrap_or("").to_string();
    crate::commons_ids::retire_aliases(&mut v, ids, key, &at, crate::commons_ids::WHY);
    // The version lifecycle (docs/COMMONS_REGISTRY.md): the adopted version is the
    // item's published, current version, its parent the one it improves; the one
    // before stays in the history for a rollback. `adopted` above is unchanged.
    crate::commons_registry_cli::record_adoption_version(&o.root, &mut v, pkg, key, &rec, changed)?;
    write_file(
        catalog,
        format!(
            "{}\n",
            serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?
        )
        .as_bytes(),
    )
}

/// references.json with `assets.<key>.score` set, changing only that value
/// (the file keeps its order and layout); None when the asset isn't there.
pub fn set_reference_score(text: &str, key: &str, score: f64) -> Option<String> {
    let open = format!("\"{key}\": {{");
    let start = text.find(&open)? + open.len();
    // The object's end: count braces outside strings.
    let b = text.as_bytes();
    let (mut depth, mut i, mut in_str, mut esc) = (1i32, start, false, false);
    while i < b.len() && depth > 0 {
        let c = b[i];
        if in_str {
            if esc {
                esc = false;
            } else if c == b'\\' {
                esc = true;
            } else if c == b'"' {
                in_str = false;
            }
        } else if c == b'"' {
            in_str = true;
        } else if c == b'{' {
            depth += 1;
        } else if c == b'}' {
            depth -= 1;
        }
        i += 1;
    }
    let obj = &text[start..i];
    let k = obj.find("\"score\": ")? + "\"score\": ".len();
    let vstart = start + k;
    let vend = vstart + text[vstart..].find([',', '\n', '}'])?;
    let val = if score.fract() == 0.0 {
        format!("{score:.1}")
    } else {
        format!("{score}")
    };
    Some(format!("{}{}{}", &text[..vstart], val, &text[vend..]))
}

#[cfg(test)]
#[path = "commons_tests.rs"]
mod tests;
