//! `cargo xtask commons own-copy <block> --reason <words>`: record that this
//! PC holds its own copy of a block (docs/EVANI_COMMONS.md "This PC's own copy").
//!
//! keep-local's twin without the "kept over live" claim. It asserts one thing
//! only: the block's own files, as they stand at the main branch's tip, are this
//! PC's copy. It names no round and no approved version, and says nothing about
//! approval. Evani.App's tab reads the row as "own local copy": the owner's next
//! run builds on it with Evani.app's live version as the bar, and his next
//! approved round replaces the record by an ordinary fold.
//!
//! - its files: the block's own files by the engine's rule for them (a `.rs`
//!   file directly in a block's own folder, not a crate root or manifest, no
//!   other user: `commons_fold::not_own_file`, the rule explain's `owned` uses)
//!   that a main-line fold, import or join of this block changed and that no
//!   other block ever changed (by subject or by a recorded round it brought in:
//!   [`attribution`]); `--files` must name that whole set (else `not-own-file`);
//!   an uncommitted one: `local-uncommitted`;
//! - never a recorded round relabelled: a file the record's round changed and
//!   still as it left it is refused `same-as-recorded` ([`still_recorded`]);
//! - only the branch of the checkout it runs in (`--main` naming another:
//!   `bad-arguments`);
//! - its version id: keep-local's content id (the block and each file's git
//!   blob at the tip; the same copy is the same id). It may never equal an id
//!   this block has had: any id its records named at any commit (rounds, imports,
//!   kept copies, merged records), a live download under
//!   `.evani/commons/registry`, a package under `.evani/commons/out` or
//!   `evani/commons/out`, or a round bundle's ids (`known-version`);
//! - the row: `local[<block>]` = `{ version, content_hash, source: "local",
//!   round: null, round_commit: null, score: null, commit, files, reason, at,
//!   local_before }`, never `kept_local`;
//! - written like a fold: the folds' one lock, their worktree at the main
//!   branch, the project's check, one commit `Record: <block> is this PC's own
//!   copy <id> (cargo xtask commons own-copy)`, the branch moved by
//!   compare-and-swap; only the record and the decisions log change;
//! - the same copy again: `already`, nothing written; `--dry-run` prints the
//!   row and writes nothing;
//! - `commons pack` and `commons submission` refuse it as a hand-in (`own-copy`).

use crate::commons_fold::{CATALOG, DECISIONS, Job, Lock, aimed_checkout, check_words, checkout_words, error, remove_worktree, short, uncommitted, undo_dead_fold};
use crate::commons_ids::Ids;
use crate::commons_outcome::Outcome;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const USAGE: &str = "commons own-copy <block> --reason <words> [--files <path,path...>] [--main <branch>] [--dry-run] [--json]";

/// The row's `source`.
pub const SOURCE: &str = "local";

/// A copy at a commit: each file with its blob, its version id, its content hash.
type CopyAt = (Vec<(String, Option<String>)>, String, String);

pub struct OwnOpts {
    pub root: PathBuf,
    /// `<asset>@<style>`, under either of a material's names.
    pub block: String,
    pub reason: String,
    /// The block's own files (default: every own file of it the main line's folds and imports changed).
    pub files: Vec<String>,
    pub main: Option<String>,
    /// Print the row, write nothing.
    pub dry_run: bool,
    /// The project's check before the commit (tests turn it off; the command always runs it).
    pub check: bool,
    /// The record's time (tests pin it; default: now).
    pub when: Option<String>,
}

pub fn own_copy(o: &OwnOpts, check: &dyn Fn(&Path) -> i32) -> (Outcome, String) {
    match own_inner(o, check) {
        Ok(done) => done,
        Err(no) => (no, String::new()),
    }
}

/// Is a record row an own-copy row?
pub fn is_own_row(e: &Value) -> bool {
    e["source"].as_str() == Some(SOURCE) && e["kept_local"] != json!(true)
}

/// The refusal for sending an own copy as a hand-in.
pub fn refusal(block: &str, version: &str) -> Outcome {
    Outcome::no(
        "own-copy",
        format!("{block} version {version} is this PC's own copy of the block's files, not a reviewed round: an own copy is never packed or sent. Send a reviewed round that beats the live version"),
    )
}

/// Is a version id one of this block's own-copy rows (its current record, or one it sits on) in the records at `root`?
pub fn is_own(root: &Path, block: &str, version: &str) -> Option<Outcome> {
    let store = crate::commons_registry_cli::load_store(root).ok()?;
    let ids = Ids::at(root);
    let mut found = false;
    for (_, e) in ids.entries(&store["local"], block) {
        let mut e = e;
        while e.is_object() {
            if is_own_row(e) && e["version"].as_str() == Some(version) {
                found = true;
            }
            e = &e["local_before"];
        }
    }
    found.then(|| refusal(&ids.block(block), version))
}

/// The records file at every commit that changed it, newest first.
fn record_history(root: &Path, tip: &str) -> Vec<(String, Value)> {
    let commits: Vec<String> = crate::commons::git_s(root, &["log", "--format=%H", tip, "--", CATALOG]).map(|t| t.lines().map(str::to_string).collect()).unwrap_or_default();
    let specs: Vec<String> = commits.iter().map(|c| format!("{c}:{CATALOG}")).collect();
    commits.into_iter().zip(crate::commons_breaks::cat_files(root, &specs)).filter_map(|(c, b)| Some((c, serde_json::from_slice::<Value>(&b?).ok()?))).collect()
}

/// Every row of a records store, with the block it is for: each `local` row and
/// the rows it sat on, the importer's `adopted` and `versions` history, merged
/// records and the rows they sat on.
fn rows_of(store: &Value, ids: &Ids) -> Vec<(String, Value)> {
    let mut out = vec![];
    let chain = |block: String, e: &Value, out: &mut Vec<(String, Value)>| {
        let mut e = e;
        while e.is_object() {
            out.push((block.clone(), e.clone()));
            e = &e["local_before"];
        }
    };
    for (k, e) in store["local"].as_object().into_iter().flatten() {
        chain(ids.block(k), e, &mut out);
    }
    for (k, e) in store["adopted"].as_object().into_iter().flatten() {
        out.push((ids.block(k), e.clone()));
    }
    for (k, v) in store["versions"].as_object().into_iter().flatten() {
        out.push((ids.block(k), json!({ "version": v["current"] })));
        for h in v["history"].as_array().into_iter().flatten() {
            let a = &h["adopted"];
            out.push((ids.block(k), json!({ "version": a["version_id"].as_str().or_else(|| h["version_id"].as_str()).or_else(|| h["version"].as_str()), "round_commit": a["round_commit"].as_str().or_else(|| h["round_commit"].as_str()) })));
        }
    }
    for m in store["merged"].as_array().into_iter().flatten() {
        for b in [&m["block"], &m["into"]].iter().filter_map(|b| b.as_str()) {
            chain(ids.block(b), &m["record"], &mut out);
        }
    }
    out
}

/// Every round commit the records ever named, with its block (from every row of every version of the records).
fn record_rounds(history: &[(String, Value)], ids: &Ids) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (_, store) in history {
        for (b, e) in rows_of(store, ids) {
            if let Some(rc) = e["round_commit"].as_str().filter(|c| c.len() == 40) {
                out.entry(rc.to_string()).or_insert(b);
            }
        }
    }
    out
}

/// Every version id this block has had, with where it was seen: its records at
/// every commit that changed them (each row and the rows it sat on, the
/// importer's `adopted` and `versions`, merged records and the rows they sat
/// on), round bundles under `.evani/commons/rounds` (their base, fold, pack and
/// send ids), live downloads under `.evani/commons/registry/<block>/<id>` and
/// packages `<block>-<id>` under `.evani/commons/out` and `evani/commons/out`,
/// in each of `dirs`. Own-copy rows are left out (the same copy again is the
/// same own copy).
pub fn known_ids(root: &Path, ids: &Ids, block: &str, tip: &str, dirs: &[PathBuf]) -> BTreeMap<String, String> {
    fn add(id: Option<&str>, at: String, out: &mut BTreeMap<String, String>) {
        if let Some(id) = id.map(|s| s.trim().trim_start_matches("sha256:")).filter(|s| s.len() >= 12) {
            out.entry(id.chars().take(12).collect()).or_insert(at);
        }
    }
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for (c, store) in record_history(root, tip) {
        for (b, e) in rows_of(&store, ids) {
            if ids.same(&b, block) && !is_own_row(&e) {
                let what = e["round"].as_str().map_or_else(|| "a recorded version".to_string(), |r| format!("round {r}"));
                add(e["version"].as_str().or_else(|| e["version_id"].as_str()), format!("{what} in the record at {}", short(&c)), &mut out);
            }
        }
    }
    // Every 12-hex id a round bundle carries under a version-like key.
    fn bundle_ids(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                for (k, x) in m {
                    match x.as_str() {
                        Some(s) if ["version", "version_id", "hash12", "content_hash", "id"].contains(&k.as_str()) => {
                            let s = s.trim_start_matches("sha256:");
                            if s.len() >= 12 && s.bytes().take(12).all(|b| b.is_ascii_hexdigit()) {
                                out.push(s.chars().take(12).collect());
                            }
                        }
                        _ => bundle_ids(x, out),
                    }
                }
            }
            Value::Array(a) => a.iter().for_each(|x| bundle_ids(x, out)),
            _ => {}
        }
    }
    let names = |dir: &Path| -> Vec<String> { std::fs::read_dir(dir).map(|r| r.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default() };
    for d in dirs {
        for out_dir in [d.join(".evani").join("commons").join("out"), d.join("evani").join("commons").join("out")] {
            for n in names(&out_dir) {
                let Some((key, rest)) = n.rsplit_once('-') else { continue };
                let id: String = rest.chars().take(12).collect();
                if id.len() == 12 && id.bytes().all(|b| b.is_ascii_hexdigit()) && key.contains('@') && ids.same(key, block) {
                    add(Some(&id), format!("the package {}", crate::commons_fold::slash(&out_dir.join(&n))), &mut out);
                }
            }
        }
        let reg = d.join(".evani").join("commons").join("registry");
        for key in names(&reg).into_iter().filter(|k| k.contains('@') && ids.same(k, block)) {
            for id in names(&reg.join(&key)) {
                add(Some(&id), format!("the live download {}", crate::commons_fold::slash(&reg.join(&key).join(&id))), &mut out);
            }
        }
        let rounds = d.join(".evani").join("commons").join("rounds");
        for r in names(&rounds) {
            let f = rounds.join(&r).join("bundle.json");
            let Some(b) = std::fs::read_to_string(&f).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { continue };
            if !b["block"].as_str().is_some_and(|k| ids.same(k, block)) {
                continue;
            }
            let mut found = vec![];
            bundle_ids(&b, &mut found);
            for id in found {
                add(Some(&id), format!("the round bundle {}", crate::commons_fold::slash(&f)), &mut out);
            }
        }
    }
    out
}

/// The subjects that may say a commit is a block's own fold, import or join (never a revert).
fn strict_subject(s: &str) -> bool {
    !s.starts_with("Revert") && (["Fold: ", "Import: ", "Import over the local copy: ", "Keep local: "].iter().any(|p| s.starts_with(p)) || s.starts_with("Join asset-studio/col"))
}

/// A main-line commit that touched some paths.
struct LineCommit {
    hash: String,
    first: Option<String>,
    merge: bool,
    subject: String,
    files: Vec<String>,
}

/// The commits of the main line that touch `paths` at `tip` (first parent only).
fn main_line(root: &Path, tip: &str, paths: &[&str], name_only: bool) -> Vec<LineCommit> {
    let mut args = vec!["log", "--first-parent", "-n", "3000", "--format=%x1e%H%x1f%P%x1f%s"];
    if name_only {
        args.push("--name-only");
    }
    args.push(tip);
    args.push("--");
    args.extend(paths);
    let log = crate::commons::git_s(root, &args).unwrap_or_default();
    log.split('\u{1e}')
        .filter_map(|rec| {
            let mut lines = rec.lines();
            let head = lines.next()?;
            let mut f = head.split('\u{1f}');
            let (h, parents, subject) = (f.next()?.to_string(), f.next().unwrap_or(""), f.next().unwrap_or("").to_string());
            let ps: Vec<&str> = parents.split_whitespace().collect();
            let files = lines.map(str::trim).filter(|l| !l.is_empty()).map(str::to_string).collect();
            Some(LineCommit { hash: h, first: ps.first().map(|p| p.to_string()), merge: ps.len() > 1, subject, files })
        })
        .filter(|r| !r.hash.is_empty())
        .collect()
}

/// Who changed `path` on the main line: whether this block did (by a fold, import or
/// join of its own, by subject or by a recorded round commit it brought in), and which
/// other blocks did (by any subject naming them, of the main-line commit or of a commit
/// it brought in that touched the file, or by another block's recorded round commit it
/// brought in).
fn attribution(root: &Path, ids: &Ids, block: &str, tip: &str, path: &str, read: &dyn Fn(&str) -> Option<String>, rounds: &BTreeMap<String, String>) -> (bool, BTreeSet<String>) {
    let mut mine = false;
    let mut others = BTreeSet::new();
    let name = |b: Option<String>, strict: bool, mine: &mut bool, others: &mut BTreeSet<String>| {
        if let Some(b) = b {
            if ids.same(&b, block) {
                *mine |= strict;
            } else {
                others.insert(ids.block(&b));
            }
        }
    };
    for LineCommit { hash: h, first, merge, subject, .. } in main_line(root, tip, &[path], false) {
        name(read(&subject), strict_subject(&subject), &mut mine, &mut others);
        let brought: Vec<String> = match (&first, merge) {
            (Some(p), true) => crate::commons::git_s(root, &["rev-list", &format!("{p}..{h}")]).map(|t| t.lines().map(str::to_string).collect()).unwrap_or_default(),
            _ => vec![h.clone()],
        };
        for c in &brought {
            name(rounds.get(c).cloned(), true, &mut mine, &mut others);
        }
        if let (Some(p), true) = (&first, merge) {
            let touched = crate::commons::git_s(root, &["log", "--format=%s", &format!("{p}..{h}"), "--", path]).unwrap_or_default();
            for s in touched.lines() {
                name(read(s), false, &mut mine, &mut others);
            }
        }
    }
    (mine, others)
}

/// The block's own files at `tip`: every `.rs` file directly in a block's own folder
/// that a main-line fold, import or join of this block changed and that is still there.
fn own_candidates(root: &Path, ids: &Ids, block: &str, tip: &str, read: &dyn Fn(&str) -> Option<String>, rounds: &BTreeMap<String, String>) -> Vec<String> {
    let folds: BTreeSet<String> = rounds.iter().filter(|(_, b)| ids.same(b, block)).filter_map(|(rc, _)| crate::commons_fold::holder(root, rc, tip)).collect();
    let mut files = BTreeSet::new();
    for LineCommit { hash: h, subject, files: changed, .. } in main_line(root, tip, &["crates/evani-procedural-lib/src/", "examples/proc-field/kits/evani-kit-proc-field/src/"], true) {
        let by_subject = strict_subject(&subject) && read(&subject).is_some_and(|b| ids.same(&b, block));
        if by_subject || folds.contains(&h) {
            files.extend(changed.into_iter().filter(|f| crate::commons_fold::in_own_folder(f)));
        }
    }
    let files: Vec<String> = files.into_iter().collect();
    let there = crate::commons_breaks::blobs_at(root, tip, &files);
    files.into_iter().zip(there).filter(|(_, b)| b.is_some()).map(|(f, _)| f).collect()
}

/// Why the copy is still the round the block's current record names (its fold
/// left the files as they are now), or None. A file the recorded round changed
/// that is still as the round left it, or every file unchanged when the round
/// changed none of them: an own copy would only relabel that round.
fn still_recorded(root: &Path, ids: &Ids, block: &str, tip: &str, files: &[String]) -> Option<String> {
    let store: Value = crate::commons::git_show_pub(root, tip, CATALOG).and_then(|b| serde_json::from_slice(&b).ok())?;
    let (_, e) = ids.entries(&store["local"], block).into_iter().next()?;
    if is_own_row(e) {
        return None;
    }
    let version = e["version"].as_str().or_else(|| e["version_id"].as_str()).unwrap_or("?");
    let held = e["round_commit"]
        .as_str()
        .filter(|rc| crate::commons::is_ancestor(root, rc, tip) == Some(true))
        .and_then(|rc| crate::commons_fold::holder(root, rc, tip))
        .or_else(|| crate::commons_fold::record_holder(root, ids, tip, block, e["content_hash"].as_str().unwrap_or(""), version))?;
    let at = crate::commons_breaks::blobs_at(root, &held, files);
    let before = crate::commons_breaks::blobs_at(root, &format!("{held}^1"), files);
    let now = crate::commons_breaks::blobs_at(root, tip, files);
    let changed: Vec<usize> = (0..files.len()).filter(|i| at[*i] != before[*i]).collect();
    let still: Vec<&str> = changed.iter().filter(|i| now[**i] == at[**i]).map(|i| files[*i].as_str()).collect();
    let all_same = (0..files.len()).all(|i| now[i] == at[i]);
    let what = e["round"].as_str().map_or_else(|| format!("its recorded version {version}"), |r| format!("round {r} ({version})"));
    if !still.is_empty() {
        Some(format!("{} still as {what} left it at {}", still.join(", "), short(&held)))
    } else if changed.is_empty() && all_same {
        Some(format!("its own files are all as {what} left them at {}", short(&held)))
    } else {
        None
    }
}

/// The record written into a records store: aliases retired, the row in place.
/// Answers the row.
fn write_row(cat: &mut Value, ids: &Ids, block: &str, row: Value, when: &str) -> Result<Value, Outcome> {
    if !cat.is_object() {
        return Err(error(format!("{CATALOG} is not a JSON object")));
    }
    if !cat["local"].is_object() {
        cat["local"] = json!({});
    }
    crate::commons_ids::retire_aliases(cat, ids, block, when, crate::commons_ids::WHY);
    let mut row = row;
    let before = cat["local"][block].clone();
    row["local_before"] = before;
    cat["local"][block] = row.clone();
    Ok(row)
}

fn new_store() -> Value {
    json!({ "format": crate::commons::ADOPTED_FORMAT, "about": "Evani.commons versions in this project: `adopted` and `versions` by the importer, `local` (each block's current local version) by `cargo xtask commons fold`, `commons import`, `commons keep-local` and `commons own-copy` (docs/EVANI_COMMONS.md).", "adopted": {} })
}

fn own_inner(o: &OwnOpts, check: &dyn Fn(&Path) -> i32) -> Result<(Outcome, String), Outcome> {
    let root = &o.root;
    let ids = Ids::at(root);
    if !o.block.contains('@') {
        return Err(Outcome::no("bad-arguments", format!("{} is not a block: name it as <asset>@<style>", o.block)));
    }
    let block = ids.block(&o.block);
    let reason = o.reason.trim();
    if reason.is_empty() {
        return Err(Outcome::no("bad-arguments", "--reason <words> is needed: the record says why this PC's own copy is recorded"));
    }
    // Only the branch of the checkout it runs in: never a branch another checkout (or nobody) has out.
    let here = crate::commons::git_s(root, &["symbolic-ref", "--quiet", "--short", "HEAD"]).ok();
    if let Some(m) = o.main.as_deref()
        && here.as_deref() != Some(m)
    {
        return Err(Outcome::no(
            "bad-arguments",
            format!("own-copy records only on the branch of the checkout it runs in ({}); --main {m} names another. Run it in the checkout that has {m} out. Nothing was changed", here.as_deref().unwrap_or("none: this checkout is on no branch")),
        ));
    }
    let (main_dir, main) = aimed_checkout(root, o.main.as_deref())?;
    let main_ref = format!("refs/heads/{main}");
    let tip = || crate::commons::git_s(root, &["rev-parse", "--verify", "--quiet", &main_ref]).map_err(|_| Outcome::no("bad-arguments", format!("this project has no branch `{main}`")));
    let first = tip()?;
    // The block's own files: every own-folder file a fold, import or join of this block changed,
    // that no other block ever changed (by subject or by recorded round) and nothing else uses.
    let ctx = crate::commons_breaks::Ctx { root, tip: &first, ids: &ids, block: &block };
    let read = crate::commons_breaks::subject_reader(&ctx);
    let rounds = record_rounds(&record_history(root, &first), &ids);
    let own = own_candidates(root, &ids, &block, &first, &read, &rounds);
    let files: Vec<String> = if o.files.is_empty() {
        own.clone()
    } else {
        let mut given: Vec<String> = o.files.iter().map(|f| f.trim().replace('\\', "/")).filter(|f| !f.is_empty()).collect();
        given.sort();
        given.dedup();
        given
    };
    if files.is_empty() {
        return Err(Outcome::no("bad-arguments", format!("no own files are known for {block}: no fold, import or join of it changed a file of its own on {main}. Nothing was changed")));
    }
    for f in &files {
        if let Some(why) = crate::commons_fold::not_own_file(root, &ids, &main_dir, &main, &first, &block, f) {
            return Err(Outcome::no("not-own-file", format!("{block}'s own copy can't be recorded: {why}. Nothing was changed")));
        }
        if !own.contains(f) {
            return Err(Outcome::no("not-own-file", format!("{block}'s own copy can't be recorded: {f} is not {block}'s file (no fold, import or join of {block} on {main} changed it). Nothing was changed")));
        }
        let (_, others) = attribution(root, &ids, &block, &first, f, &read, &rounds);
        if !others.is_empty() {
            return Err(Outcome::no(
                "not-own-file",
                format!("{block}'s own copy can't be recorded: {f} was also changed on {main} by {} (a fold, import or join of theirs, or their recorded round), so it is not {block}'s alone. Nothing was changed", others.into_iter().collect::<Vec<_>>().join(", ")),
            ));
        }
    }
    // `--files` may only name the whole own set: an own copy never leaves one of the block's own files out.
    let missing: Vec<&String> = own.iter().filter(|f| !files.contains(f)).collect();
    if !missing.is_empty() {
        return Err(Outcome::no(
            "not-own-file",
            format!("{block}'s own copy can't be recorded: --files leaves out {}, also {block}'s own; an own copy names every own file of the block (leave --files out to take them all). Nothing was changed", missing.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")),
        ));
    }
    // A turned-down round's files are never relabelled an own copy: they must differ from what the record's round left.
    if let Some(why) = still_recorded(root, &ids, &block, &first, &files) {
        return Err(Outcome::no(
            "same-as-recorded",
            format!("{block}'s own copy can't be recorded: {why}, and the record already names that. An own copy is never a recorded round relabelled: change or revert those files first. Nothing was changed"),
        ));
    }
    // Its copy must be the branch's own: nothing uncommitted in the checkout it is aimed at.
    let on_main = crate::commons::git_s(&main_dir, &["symbolic-ref", "--quiet", "--short", "HEAD"]).ok().as_deref() == Some(main.as_str());
    if on_main {
        let dirty = uncommitted(&main_dir)?;
        let unsaved: Vec<&String> = files.iter().filter(|f| dirty.iter().any(|d| d == *f || (d.ends_with('/') && f.starts_with(d.as_str())))).collect();
        if !unsaved.is_empty() {
            return Err(Outcome::no(
                "local-uncommitted",
                format!("{block}'s own copy can't be recorded: {} has uncommitted changes in {}. Commit them first, so the copy is one git holds. Nothing was changed", unsaved.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "), crate::commons_fold::slash(&main_dir)),
            ));
        }
    }
    let when = o.when.clone().unwrap_or_else(|| crate::model_import::iso_utc(SystemTime::now()));
    let common = crate::commons::git_s(root, &["rev-parse", "--path-format=absolute", "--git-common-dir"]).ok().map(PathBuf::from).and_then(|g| g.parent().map(Path::to_path_buf));
    let mut dirs: Vec<PathBuf> = vec![root.clone(), main_dir.clone()];
    dirs.extend(common);
    // What the copy is at a commit: its files' blobs, its id, its row (without `local_before`).
    let copy_at = |at: &str| -> Result<CopyAt, Outcome> {
        let blobs = crate::commons_breaks::blobs_at(root, at, &files);
        if let Some((f, _)) = files.iter().zip(&blobs).find(|(_, b)| b.is_none()) {
            return Err(Outcome::no("not-own-file", format!("{block}'s own copy can't be recorded: {f} is not in {main} at {}. Nothing was changed", short(at))));
        }
        let pairs: Vec<(String, Option<String>)> = files.iter().cloned().zip(blobs).collect();
        let (version, content_hash) = crate::commons_keep::kept_id(&block, &pairs);
        Ok((pairs, version, content_hash))
    };
    let row_of = |pairs: &[(String, Option<String>)], version: &str, content_hash: &str, at: &str| {
        json!({
            "version": version, "content_hash": content_hash, "source": SOURCE,
            "round": Value::Null, "round_commit": Value::Null, "score": Value::Null,
            "commit": at, "files": pairs.iter().map(|(f, b)| json!({ "path": f, "blob": b })).collect::<Vec<_>>(),
            "reason": reason, "at": when,
        })
    };
    // 1. The same copy is already recorded as this PC's own copy: nothing to do.
    let already = |at: &str| -> Result<Option<Value>, Outcome> {
        let (_, version, content_hash) = copy_at(at)?;
        let store: Value = crate::commons::git_show_pub(root, at, CATALOG).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
        let Some((_, e)) = ids.entries(&store["local"], &block).into_iter().next() else { return Ok(None) };
        if !(is_own_row(e) && e["version"].as_str() == Some(version.as_str()) && e["content_hash"].as_str() == Some(content_hash.as_str())) {
            return Ok(None);
        }
        let rec = crate::commons_fold::record_holder(root, &ids, at, &block, &content_hash, &version);
        Ok(Some(json!({
            "block": block, "block_id": ids.named(&o.block), "version_id": version, "version": version, "content_hash": content_hash,
            "source": SOURCE, "commit": e["commit"], "recorded": rec, "reason": e["reason"], "files": e["files"],
            "main": main, "checkout": crate::commons_fold::slash(&main_dir),
        })))
    };
    // 2. Never an id the block has had: live, a round, an import, a package.
    let fresh = |at: &str, version: &str| -> Result<(), Outcome> {
        match known_ids(root, &ids, &block, at, &dirs).get(version) {
            Some(seen) => Err(Outcome::no(
                "known-version",
                format!("{block}'s own copy would be version {version}, an id this block already has ({seen}): an own copy can never pose as a round, an import, a package or the live version. Nothing was changed"),
            )),
            None => Ok(()),
        }
    };
    if let Some(p) = already(&first)? {
        let text = format!("commons own-copy: {block} version {} is already recorded as this PC's own copy; nothing to do", p["version"].as_str().unwrap_or("?"));
        return Ok((Outcome::Already(p), text));
    }
    let (pairs, version, content_hash) = copy_at(&first)?;
    fresh(&first, &version)?;
    if o.dry_run {
        let mut cat: Value = crate::commons::git_show_pub(root, &first, CATALOG).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_else(new_store);
        let row = write_row(&mut cat, &ids, &block, row_of(&pairs, &version, &content_hash, &first), &when)?;
        let proof = json!({
            "block": block, "block_id": ids.named(&o.block), "version_id": version, "version": version, "content_hash": content_hash,
            "source": SOURCE, "commit": first, "recorded": Value::Null, "reason": reason, "files": row["files"], "row": row,
            "main": main, "checkout": crate::commons_fold::slash(&main_dir), "dry_run": true,
        });
        let text = format!("commons own-copy --dry-run: {block} would be recorded as this PC's own copy {version} on {main} (at {}); nothing written\n{}", short(&first), serde_json::to_string_pretty(&row).unwrap_or_default());
        return Ok((Outcome::Done(proof), text));
    }
    // 3. One lock: the folds'. The record is written like a fold's.
    let lock = Lock::take(&main_dir, &format!("own-copy {block}"))?;
    let wt = main_dir.join(crate::commons_fold::FOLD_WORKTREE);
    let res = undo_dead_fold(&main_dir).and_then(|()| {
        let old = tip()?;
        if let Some(p) = already(&old)? {
            return Ok((Outcome::Already(p), format!("commons own-copy: {block} is already recorded as this PC's own copy; nothing to do")));
        }
        // The files were judged at the first tip: a branch that moved since is judged again by a new run.
        if old != first {
            return Err(Outcome::wait("main-moved", format!("{main} moved while {block}'s own copy was being checked: run it again. Nothing was changed"), 5));
        }
        let (pairs, version, content_hash) = copy_at(&old)?;
        fresh(&old, &version)?;
        let job = Job { root, do_check: o.check, check, lock: &lock, wt: &wt, main_dir: &main_dir, main: &main, old: &old };
        job.open()?;
        let file = wt.join(CATALOG);
        let mut cat: Value = match std::fs::read_to_string(&file) {
            Ok(t) => serde_json::from_str(&t).map_err(|e| error(format!("{CATALOG}: {e}")))?,
            Err(_) => new_store(),
        };
        let row = write_row(&mut cat, &ids, &block, row_of(&pairs, &version, &content_hash, &old), &when)?;
        let text = serde_json::to_string_pretty(&cat).map_err(|e| error(e.to_string()))?;
        std::fs::write(&file, format!("{text}\n")).map_err(|e| error(format!("{}: {e}", file.display())))?;
        job.log(&format!(
            "\n## Own copy: {block} version {version} ({})\n\n- own-copy: this PC holds its own copy of {block} (its files at {}, {} file(s)), recorded as version {version}: {reason}. It says only that these files are this PC's copy: not a reviewed round, not an approved version, never packed or sent. Written by `cargo xtask commons own-copy`.\n",
            when.get(..10).unwrap_or(&when),
            short(&old),
            pairs.len(),
        ))?;
        crate::commons_fold::git_ok(&wt, &["add", "--", CATALOG, DECISIONS])?;
        let what = format!("{block}'s own copy");
        let new = job.commit(&what, "the record changes only catalog/procedural/commons.json and DECISIONS.md: fix the main branch's check first", &format!("Record: {block} is this PC's own copy {version} (cargo xtask commons own-copy)"))?;
        let (changed, on_main) = job.land(&new, &what)?;
        let proof = json!({
            "block": block, "block_id": ids.named(&o.block), "version_id": version, "version": version, "content_hash": content_hash,
            "source": SOURCE, "commit": old, "recorded": new, "reason": reason, "files": row["files"], "row": row,
            "main": main, "checkout": crate::commons_fold::slash(&main_dir), "changed": changed, "checked": o.check,
            "main_checkout": checkout_words(on_main), "dry_run": false,
        });
        let words = format!("commons own-copy: {block} recorded as this PC's own copy {version} on {main} at {}{}", short(&new), check_words(o.check));
        Ok((Outcome::Done(proof), words))
    });
    remove_worktree(root, &wt);
    drop(lock);
    res
}

/// `cargo xtask commons own-copy ...`: the answer and the words for a person.
pub fn run(root: &Path, rest: &[String]) -> (Outcome, String) {
    let has = |k: &str| rest.iter().any(|a| a == k);
    let opt = |k: &str| rest.iter().position(|a| a == k).and_then(|i| rest.get(i + 1)).filter(|v| !v.starts_with("--")).cloned();
    let valued = ["--reason", "--files", "--main"];
    if let Some(f) = crate::commons_fold::unknown_flag(rest, &valued, &["--dry-run", "--json"]) {
        return (Outcome::no("unknown-flag", format!("commons own-copy doesn't know the option {f}: usage: cargo xtask {USAGE}")), String::new());
    }
    let mut blocks = vec![];
    let mut skip = false;
    for a in rest {
        if skip {
            skip = false;
            continue;
        }
        if valued.contains(&a.as_str()) {
            skip = true;
        } else if !a.starts_with("--") {
            blocks.push(a.clone());
        }
    }
    let [block] = blocks.as_slice() else {
        return (Outcome::no("bad-arguments", format!("name exactly one block: usage: cargo xtask {USAGE}")), String::new());
    };
    let o = OwnOpts {
        root: root.to_path_buf(),
        block: block.clone(),
        reason: opt("--reason").unwrap_or_default(),
        files: opt("--files").map(|f| f.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect()).unwrap_or_default(),
        main: opt("--main"),
        dry_run: has("--dry-run"),
        check: true,
        when: None,
    };
    own_copy(&o, &crate::commons::run_check)
}

#[cfg(test)]
#[path = "commons_own_tests.rs"]
mod tests;
