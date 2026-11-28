//! `cargo xtask commons keep-local <block>`: record this PC's current copy of a
//! block as its local version when Evani.app's live version can't be taken
//! over it (docs/EVANI_COMMONS.md "Keep local when live can't be taken").
//!
//! When a block's round did not beat the live version, and taking live over
//! this PC's copy would break the build or change other blocks
//! (`commons fold --package <dir> --explain`: `over_local.breaks`), the flow
//! keeps this PC's copy and builds on it. This command records that copy as a
//! version of its own, so mixes, composites and scenes can name it as the
//! block's local version:
//!
//! - its version id is made from the block and its files' git blobs at the
//!   main branch's tip (12 hex, like every version id); the same copy again
//!   is the same id, and nothing is written (`already`);
//! - the record is `local[<block>]` in `catalog/procedural/commons.json` with
//!   `source: "kept-local"`, `kept_local: true`, `commit` (where the copy is),
//!   `over_live` (the live version it was kept over), `reason`, `files`, and
//!   the record it sat on whole under `local_before` (round history untouched);
//! - it is written like a fold: the folds' one lock, their worktree at the
//!   main branch, one commit, the branch moved by compare-and-swap;
//! - nothing is packed: `commons pack` and `commons submission` refuse a
//!   kept-local version (`kept-local`): live stays the bar for sending.

use crate::commons_fold::{CATALOG, DECISIONS, Job, Lock, aimed_checkout, check_words, checkout_words, error, remove_worktree, short, uncommitted, undo_dead_fold};
use crate::commons_ids::Ids;
use crate::commons_outcome::Outcome;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const USAGE: &str = "commons keep-local <block> (--package <live package folder> | --over <live version>) --reason <words> [--files <path,path...>] [--main <branch>] [--no-check] [--json]";

pub struct KeepOpts {
    pub root: PathBuf,
    /// `<asset>@<style>`, under either of a material's names.
    pub block: String,
    /// The live package it is kept over (its version and files).
    pub package: Option<PathBuf>,
    /// The live version it is kept over, when no package is given (or to name it otherwise).
    pub over: Option<String>,
    pub reason: String,
    /// The block's files (default: the package's, else every file the main line's folds and imports of it changed).
    pub files: Vec<String>,
    pub main: Option<String>,
    pub check: bool,
    /// The record's time (tests pin it; default: now).
    pub when: Option<String>,
}

pub fn keep_local(o: &KeepOpts, check: &dyn Fn(&Path) -> i32) -> (Outcome, String) {
    match keep_inner(o, check) {
        Ok(done) => done,
        Err(no) => (no, String::new()),
    }
}

/// The version id and content hash of a kept copy: the block and each file's blob.
pub fn kept_id(block: &str, files: &[(String, Option<String>)]) -> (String, String) {
    let mut text = format!("evani-kept-local/1\n{block}\n");
    for (f, b) in files {
        text.push_str(&format!("{f}\0{}\n", b.as_deref().unwrap_or("none")));
    }
    let hex = crate::commons::sha_hex(text.as_bytes());
    (hex[..12].to_string(), format!("sha256:{hex}"))
}

/// The kept-local record of a block in a records store, if its current local record is one.
pub fn kept_record<'a>(store: &'a Value, ids: &Ids, block: &str) -> Option<&'a Value> {
    ids.entries(&store["local"], block).into_iter().map(|(_, e)| e).find(|e| e["kept_local"] == json!(true))
}

/// The refusal for sending a kept-local version: one plain reason.
pub fn refusal(block: &str, e: &Value) -> Outcome {
    Outcome::no(
        "kept-local",
        format!(
            "{block} version {} is this PC's copy kept over live {} ({}), not a reviewed round: a kept copy is never packed or sent. Live stays the bar for sending: send a reviewed round that beats it",
            e["version"].as_str().unwrap_or("?"),
            e["over_live"]["version"].as_str().unwrap_or("?"),
            e["reason"].as_str().unwrap_or("kept local"),
        ),
    )
}

/// Is a version id a kept-local version of this block, in the records at `root`?
pub fn is_kept(root: &Path, block: &str, version: &str) -> Option<Outcome> {
    let store = crate::commons_registry_cli::load_store(root).ok()?;
    let ids = Ids::at(root);
    let e = kept_record(&store, &ids, block)?;
    (e["version"].as_str() == Some(version)).then(|| refusal(&ids.block(block), e))
}

fn keep_inner(o: &KeepOpts, check: &dyn Fn(&Path) -> i32) -> Result<(Outcome, String), Outcome> {
    let root = &o.root;
    let ids = Ids::at(root);
    if !o.block.contains('@') {
        return Err(Outcome::no("bad-arguments", format!("{} is not a block: name it as <asset>@<style>", o.block)));
    }
    let block = ids.block(&o.block);
    let reason = o.reason.trim();
    if reason.is_empty() {
        return Err(Outcome::no("bad-arguments", "--reason <words> is needed: the record says why this PC's copy was kept over live"));
    }
    // The live version it is kept over.
    let pkg = match &o.package {
        Some(p) => Some(crate::commons::verify(p).map_err(|w| Outcome::from_words(crate::commons_outcome::Cmd::Import, &w))?),
        None => None,
    };
    if let Some(p) = &pkg
        && !ids.same(&p.key(), &block)
    {
        return Err(Outcome::no("bad-arguments", format!("the package is {}, not {block}", ids.block(&p.key()))));
    }
    let over_version = o.over.clone().or_else(|| pkg.as_ref().map(crate::commons::Package::hash12));
    let Some(over_version) = over_version.filter(|v| !v.trim().is_empty()) else {
        return Err(Outcome::no("bad-arguments", "name the live version it is kept over: --package <live package folder> or --over <version>"));
    };
    let over = json!({ "version": over_version, "content_hash": pkg.as_ref().map(|p| p.content_hash.clone()) });
    let (main_dir, main) = aimed_checkout(root, o.main.as_deref())?;
    let main_ref = format!("refs/heads/{main}");
    let tip = || crate::commons::git_s(root, &["rev-parse", "--verify", "--quiet", &main_ref]).map_err(|_| Outcome::no("bad-arguments", format!("this project has no branch `{main}`")));
    let first = tip()?;
    // The block's files: named, else the live package's, else its own from the main line.
    let ctx = crate::commons_breaks::Ctx { root, tip: &first, ids: &ids, block: &block };
    let mut files: Vec<String> = if !o.files.is_empty() {
        o.files.clone()
    } else if let Some(p) = &pkg {
        let mut f: Vec<String> = p.patches.iter().map(|x| x.path.clone()).chain(p.folded.keys().cloned()).filter(|f| !f.starts_with("catalog/")).collect();
        if f.is_empty() {
            f = p.patches.iter().map(|x| x.path.clone()).collect();
        }
        f
    } else {
        crate::commons_breaks::block_files(&ctx, &block)
    };
    files.sort();
    files.dedup();
    if files.is_empty() {
        return Err(Outcome::no("bad-arguments", format!("no files are known for {block}: name them with --files or give the live package with --package")));
    }
    // Its copy must be the branch's own: nothing uncommitted in the checkout it is aimed at.
    let on_main = crate::commons::git_s(&main_dir, &["symbolic-ref", "--quiet", "--short", "HEAD"]).ok().as_deref() == Some(main.as_str());
    if on_main {
        let dirty = uncommitted(&main_dir)?;
        let unsaved: Vec<&String> = files.iter().filter(|f| dirty.iter().any(|d| d == *f || (d.ends_with('/') && f.starts_with(d.as_str())))).collect();
        if !unsaved.is_empty() {
            return Err(Outcome::no(
                "local-uncommitted",
                format!("{block}'s copy can't be kept as a version: {} has uncommitted changes in {}. Commit them first, so the kept copy is one git holds. Nothing was changed", unsaved.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "), crate::commons_fold::slash(&main_dir)),
            ));
        }
    }
    let when = o.when.clone().unwrap_or_else(|| crate::model_import::iso_utc(SystemTime::now()));
    // 1. The proof first: the same copy kept over the same live version is already recorded.
    let already = |at: &str| -> Option<Value> {
        let blobs = crate::commons_breaks::blobs_at(root, at, &files);
        let (version, content_hash) = kept_id(&block, &files.iter().cloned().zip(blobs).collect::<Vec<_>>());
        let store: Value = crate::commons::git_show_pub(root, at, CATALOG).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
        let e = kept_record(&store, &ids, &block)?;
        (e["version"].as_str() == Some(version.as_str()) && e["over_live"]["version"] == over["version"]).then(|| {
            let rec = crate::commons_fold::record_holder(root, &ids, at, &block, &content_hash, &version);
            json!({
                "block": block, "block_id": ids.named(&o.block), "version_id": version, "version": version, "content_hash": content_hash,
                "commit": e["commit"], "recorded": rec, "kept_local": true, "over_live": e["over_live"]["version"], "reason": e["reason"],
                "files": e["files"], "main": main, "checkout": crate::commons_fold::slash(&main_dir),
            })
        })
    };
    if let Some(p) = already(&first) {
        let text = format!("commons keep-local: {block} version {} is already kept over live {}; nothing to do", p["version"].as_str().unwrap_or("?"), over_version);
        return Ok((Outcome::Already(p), text));
    }
    // 2. One lock: the folds'. The record is written like a fold's.
    let lock = Lock::take(&main_dir, &format!("keep-local {block}"))?;
    let wt = main_dir.join(crate::commons_fold::FOLD_WORKTREE);
    let res = undo_dead_fold(&main_dir).and_then(|()| {
        let old = tip()?;
        if let Some(p) = already(&old) {
            return Ok((Outcome::Already(p), format!("commons keep-local: {block} is already kept; nothing to do")));
        }
        let job = Job { root, do_check: o.check, check, lock: &lock, wt: &wt, main_dir: &main_dir, main: &main, old: &old };
        let blobs = crate::commons_breaks::blobs_at(root, &old, &files);
        let pairs: Vec<(String, Option<String>)> = files.iter().cloned().zip(blobs).collect();
        let (version, content_hash) = kept_id(&block, &pairs);
        job.open()?;
        let file = wt.join(CATALOG);
        let mut cat: Value = match std::fs::read_to_string(&file) {
            Ok(t) => serde_json::from_str(&t).map_err(|e| error(format!("{CATALOG}: {e}")))?,
            Err(_) => json!({ "format": crate::commons::ADOPTED_FORMAT, "about": "Evani.commons versions in this project: `adopted` and `versions` by the importer, `local` (each block's current local version) by `cargo xtask commons fold`, `commons import` and `commons keep-local` (docs/EVANI_COMMONS.md).", "adopted": {} }),
        };
        if !cat.is_object() {
            return Err(error(format!("{CATALOG} is not a JSON object")));
        }
        if !cat["local"].is_object() {
            cat["local"] = json!({});
        }
        crate::commons_ids::retire_aliases(&mut cat, &ids, &block, &when, crate::commons_ids::WHY);
        // The record it sits on, whole (a kept copy over a kept copy keeps the first one's).
        let before = cat["local"][block.as_str()].clone();
        let local_before = if before["kept_local"] == json!(true) { before["local_before"].clone() } else { before };
        cat["local"][block.as_str()] = json!({
            "version": version, "content_hash": content_hash, "source": "kept-local", "kept_local": true,
            "round": Value::Null, "round_commit": Value::Null, "score": Value::Null,
            "commit": old, "files": pairs.iter().map(|(f, b)| json!({ "path": f, "blob": b })).collect::<Vec<_>>(),
            "over_live": over, "reason": reason, "at": when,
            "local_before": if local_before.is_null() { Value::Null } else { local_before },
        });
        let text = serde_json::to_string_pretty(&cat).map_err(|e| error(e.to_string()))?;
        std::fs::write(&file, format!("{text}\n")).map_err(|e| error(format!("{}: {e}", file.display())))?;
        job.log(&format!(
            "\n## Keep local: {block} version {version} over live {over_version} ({})\n\n- keep-local: {block} kept as this PC's version {version} (its copy at {}, {} file(s)) over Evani.app's live {over_version}: {reason}. Not a reviewed round: it is never packed or sent. Written by `cargo xtask commons keep-local`.\n",
            when.get(..10).unwrap_or(&when),
            short(&old),
            pairs.len(),
        ))?;
        crate::commons_fold::git_ok(&wt, &["add", "--", CATALOG, DECISIONS])?;
        let what = format!("{block}'s kept copy");
        let new = job.commit(&what, "the record changes only catalog/procedural/commons.json and DECISIONS.md: fix the main branch's check first", &format!("Keep local: {block} version {version} over live {over_version} (cargo xtask commons keep-local)"))?;
        let (changed, on_main) = job.land(&new, &what)?;
        let proof = json!({
            "block": block, "block_id": ids.named(&o.block), "version_id": version, "version": version, "content_hash": content_hash,
            "commit": old, "recorded": new, "kept_local": true, "over_live": over_version, "over_live_content_hash": over["content_hash"],
            "reason": reason, "files": pairs.iter().map(|(f, b)| json!({ "path": f, "blob": b })).collect::<Vec<_>>(),
            "main": main, "checkout": crate::commons_fold::slash(&main_dir), "changed": changed, "checked": o.check,
            "main_checkout": checkout_words(on_main),
        });
        let words = format!("commons keep-local: {block} kept as version {version} over live {over_version}, recorded on {main} at {}{}", short(&new), check_words(o.check));
        Ok((Outcome::Done(proof), words))
    });
    remove_worktree(root, &wt);
    drop(lock);
    res
}

/// `cargo xtask commons keep-local ...`: the answer and the words for a person.
pub fn run(root: &Path, rest: &[String]) -> (Outcome, String) {
    let has = |k: &str| rest.iter().any(|a| a == k);
    let opt = |k: &str| rest.iter().position(|a| a == k).and_then(|i| rest.get(i + 1)).filter(|v| !v.starts_with("--")).cloned();
    if let Some(f) = crate::commons_fold::unknown_flag(rest, &["--package", "--over", "--reason", "--files", "--main"], &["--no-check", "--json"]) {
        return (Outcome::no("unknown-flag", format!("commons keep-local doesn't know the option {f}: usage: cargo xtask {USAGE}")), String::new());
    }
    let valued = ["--package", "--over", "--reason", "--files", "--main"];
    let mut block = None;
    let mut skip = false;
    for a in rest {
        if skip {
            skip = false;
            continue;
        }
        if valued.contains(&a.as_str()) {
            skip = true;
        } else if !a.starts_with("--") && block.is_none() {
            block = Some(a.clone());
        }
    }
    let Some(block) = block else {
        return (Outcome::no("bad-arguments", format!("usage: cargo xtask {USAGE}")), String::new());
    };
    let o = KeepOpts {
        root: root.to_path_buf(),
        block,
        package: opt("--package").map(PathBuf::from),
        over: opt("--over"),
        reason: opt("--reason").unwrap_or_default(),
        files: opt("--files").map(|f| f.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect()).unwrap_or_default(),
        main: opt("--main"),
        check: !has("--no-check"),
        when: None,
    };
    keep_local(&o, &crate::commons::run_check)
}

#[cfg(test)]
#[path = "commons_keep_tests.rs"]
mod tests;
