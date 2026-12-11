//! `cargo xtask commons recorded-from [--json] [--block <id>] [--in <folder>]...`:
//! the proof that a re-recorded block's ids are one code (2026-12-07).
//!
//! `commons fold --package` records a block's live id over the fold's id when the
//! package is the same round packed again (`commons_fold::same_round`), keeping
//! the earlier id as `repacked.from`. Evani.App may treat the two ids as one block
//! only when the engine proves the code is the same. Both sides are hashed with
//! the fold's own normalisation ([`crate::commons_fold::same_code_lines`]:
//! comments, spacing, moved lines and scene-precedence feature lists set aside),
//! and this command re-computes both from the packages, never from a stored value
//! alone:
//!
//! - the new id: its package (`<block>-<id>` under `.evani/commons/out`), each
//!   file's change from the package's base to its version;
//! - the old id: its own package when it is still there (sealed with the content
//!   hash the record names), else the round's change at the recorded round commit
//!   (the code the fold recorded the old id for), measured from the same engine
//!   base the fold's `merged_again` measured it from.
//!
//! `fold --package` stores the same hashes in the record it writes
//! (`repacked.code_hash`, `repacked.from.code_hash`, `repacked.last.code_hash`);
//! records written before then have none, and the command derives them.
//! docs/EVANI_COMMONS.md "Recorded from: the code proof".

use crate::commons::Package;
use crate::commons_outcome::Outcome;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// The answer's format.
pub const FORMAT: &str = "evani-commons-recorded-from/1";
/// The normalisation the code hashes use (the fold's `same_code_lines`).
pub const CODE_NORM: &str = "same-code-lines/1";

pub const USAGE: &str = "  cargo xtask commons recorded-from [--block <id>] [--in <package folder's parent>]... [--json]   (each block recorded again as the same round packed again: its old id, new id and both code hashes, re-computed from the packages (and, for an old id whose package is gone, the recorded round commit) and whether they match; read only)";

/// One file's change, owned: (path, before, after).
type Owned = (String, Option<Vec<u8>>, Option<Vec<u8>>);

/// `sha256:<hex>` of a set of changes as the fold weighs them: one line per
/// normalised code line, `<count>\t<line>\n`, in the map's order.
pub fn code_hash(changes: &[Owned]) -> String {
    let borrowed: Vec<crate::commons_fold::Change<'_>> = changes.iter().map(|(p, b, a)| (p.as_str(), b.clone(), a.clone())).collect();
    let mut h = Sha256::new();
    for (line, n) in crate::commons_fold::same_code_lines(&borrowed) {
        h.update(format!("{n}\t{line}\n").as_bytes());
    }
    format!("sha256:{}", hex(&h.finalize()))
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// A package's code: each file from its base to its version.
pub fn package_changes(pkg: &Package) -> Option<Vec<Owned>> {
    if pkg.patches.is_empty() {
        return None;
    }
    let mut out = vec![];
    for fp in &pkg.patches {
        let before = pkg.bases.get(&fp.path).cloned();
        let after = crate::commons::apply(before.as_deref(), fp).ok()?;
        out.push((fp.path.clone(), before, after));
    }
    Some(out)
}

pub fn package_code_hash(pkg: &Package) -> Option<String> {
    package_changes(pkg).map(|c| code_hash(&c))
}

/// The round's code at its recorded commit: every file a package may carry that
/// changed from the engine base (as `merged_again` measures it: the newest
/// main-branch commit the round holds, from the package's engine commit) to the
/// recorded commit.
pub fn round_changes(root: &Path, engine: &str, recorded: &str) -> Option<Vec<Owned>> {
    let base = crate::commons_pack::engine_base(root, engine, recorded);
    let names = crate::commons::git_s(root, &["diff", "--name-only", "--no-renames", &base, recorded]).ok()?;
    let out: Vec<Owned> = names
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && crate::commons::path_problem(l).is_none())
        .map(|p| (p.to_string(), crate::commons::git_show_pub(root, &base, p), crate::commons::git_show_pub(root, recorded, p)))
        .collect();
    (!out.is_empty()).then_some(out)
}

/// Where packages are looked for: the project's `.evani/commons/out` and `evani/commons/out`.
pub fn default_dirs(root: &Path) -> Vec<PathBuf> {
    vec![root.join(".evani").join("commons").join("out"), root.join("evani").join("commons").join("out")]
}

/// The package `<block>-<version>` in one of `dirs`, sealed with `content_hash` (when given).
pub fn find_package(dirs: &[PathBuf], block: &str, version: &str, content_hash: Option<&str>) -> Option<(PathBuf, Package)> {
    dirs.iter().map(|d| d.join(format!("{block}-{version}"))).filter(|d| d.is_dir()).find_map(|d| {
        let pkg = crate::commons::verify(&d).ok()?;
        (content_hash.is_none_or(|h| h == pkg.content_hash) && pkg.hash12() == version).then_some((d, pkg))
    })
}

/// One earlier id's code: `{ version, content_hash, code_hash, from, package }`.
/// `from` is `package` (its own package, re-hashed) or `round_commit` (the round's
/// code at the recorded commit, measured from `engine`); `code_hash` is null when
/// neither can be read.
pub fn old_code(root: &Path, dirs: &[PathBuf], block: &str, was: &Value, engine: Option<&str>, recorded: Option<&str>) -> Value {
    let version = was["version"].as_str().unwrap_or("");
    let mut v = json!({ "version": was["version"], "content_hash": was["content_hash"], "code_hash": null, "from": null, "package": null });
    if let Some((d, pkg)) = find_package(dirs, block, version, was["content_hash"].as_str())
        && let Some(h) = package_code_hash(&pkg)
    {
        v["code_hash"] = json!(h);
        v["from"] = json!("package");
        v["package"] = json!(slash(&d));
        return v;
    }
    if let (Some(e), Some(r)) = (engine, recorded)
        && let Some(c) = round_changes(root, e, r)
    {
        v["code_hash"] = json!(code_hash(&c));
        v["from"] = json!("round_commit");
    }
    v
}

fn slash(p: &Path) -> String {
    p.display().to_string().replace('\\', "/")
}

/// The proof for every re-recorded block (or the one `only` names).
pub fn recorded_from(root: &Path, dirs: &[PathBuf], only: Option<&str>) -> Outcome {
    let ids = crate::commons_ids::Ids::at(root);
    let raw = match crate::commons_registry_cli::load_store(root) {
        Ok(v) => v,
        Err(e) => return Outcome::no("error", e),
    };
    let (store, _) = crate::commons_ids::canonical_store(&raw, &ids, "", crate::commons_ids::WHY);
    let want = only.map(|b| ids.block(b));
    let mut rows = vec![];
    for (block, e) in store["local"].as_object().into_iter().flatten() {
        if !e["repacked"].is_object() || want.as_deref().is_some_and(|w| w != block) {
            continue;
        }
        rows.push(row(root, dirs, block, e));
    }
    if let Some(w) = &want
        && rows.is_empty()
    {
        return Outcome::no("bad-arguments", format!("{w} has no record of being recorded again (no `repacked` in its local record): --block names a block `commons fold --package` recorded as the same round packed again"));
    }
    let all = !rows.is_empty() && rows.iter().all(|r| r["match"].as_bool() == Some(true));
    Outcome::Done(json!({ "format": FORMAT, "code_norm": CODE_NORM, "blocks": rows, "all_match": all }))
}

fn row(root: &Path, dirs: &[PathBuf], block: &str, e: &Value) -> Value {
    let rp = &e["repacked"];
    let version = e["version"].as_str().unwrap_or("");
    let recorded = e["round_commit"].as_str();
    let mut problems: Vec<String> = vec![];
    let new_pkg = find_package(dirs, block, version, e["content_hash"].as_str());
    let new_hash = new_pkg.as_ref().and_then(|(_, p)| package_code_hash(p));
    if new_pkg.is_none() {
        problems.push(format!("the package of {version} ({block}-{version}) is not in {}", dirs.iter().map(|d| slash(d)).collect::<Vec<_>>().join(" or ")));
    }
    let engine = new_pkg.as_ref().and_then(|(_, p)| p.manifest["engine"]["commit"].as_str().map(str::to_string));
    let old = old_code(root, dirs, block, &rp["from"], engine.as_deref(), recorded);
    let last_differs = rp["last"]["version"].is_string() && rp["last"]["version"] != rp["from"]["version"];
    let last = last_differs.then(|| old_code(root, dirs, block, &rp["last"], engine.as_deref(), recorded));
    for o in std::iter::once(&old).chain(last.as_ref()) {
        if o["code_hash"].is_null() {
            problems.push(format!("the code of {} can't be read (no package of it, and no round commit to read)", o["version"].as_str().unwrap_or("?")));
        }
    }
    let same = |o: &Value| new_hash.is_some() && o["code_hash"].as_str() == new_hash.as_deref();
    let matched = same(&old) && last.as_ref().is_none_or(same);
    // What the record stored (records written before 2026-12-07 have none).
    let stored = json!({ "old": rp["from"]["code_hash"], "last": rp["last"]["code_hash"], "new": rp["code_hash"] });
    let any_stored = ["old", "last", "new"].iter().any(|k| stored[k].is_string());
    let agrees = any_stored.then(|| {
        (stored["new"].is_null() || stored["new"].as_str() == new_hash.as_deref())
            && (stored["old"].is_null() || stored["old"] == old["code_hash"])
            && (stored["last"].is_null() || last.as_ref().map_or(&old["code_hash"], |l| &l["code_hash"]) == &stored["last"])
    });
    let new = json!({ "version": e["version"], "content_hash": e["content_hash"], "code_hash": new_hash, "package": new_pkg.as_ref().map(|(d, _)| slash(d)) });
    json!({
        "block": block, "round": e["round"], "round_commit": e["round_commit"], "at": rp["at"],
        "old": old, "last": last, "new": new,
        "match": matched, "stored": stored, "stored_agrees": agrees,
        "problems": problems,
    })
}

/// The command.
pub fn run(root: &Path, args: &[String]) -> (Outcome, String) {
    let opt = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).filter(|v| !v.starts_with("--")).cloned();
    let extra: Vec<PathBuf> = args.iter().enumerate().filter(|(_, a)| *a == "--in").filter_map(|(i, _)| args.get(i + 1)).map(PathBuf::from).collect();
    if let Some(bad) = args.iter().find(|a| a.starts_with("--") && !["--json", "--block", "--in"].contains(&a.as_str())) {
        return (Outcome::no("bad-arguments", format!("commons recorded-from: unknown option {bad}. usage:\n{USAGE}")), String::new());
    }
    let mut dirs = extra;
    dirs.extend(default_dirs(root));
    let o = recorded_from(root, &dirs, opt("--block").as_deref());
    let text = o.proof().map_or_else(String::new, words);
    (o, text)
}

fn words(p: &Value) -> String {
    let rows = p["blocks"].as_array().cloned().unwrap_or_default();
    if rows.is_empty() {
        return "commons recorded-from: no block is recorded as the same round packed again".into();
    }
    let mut out = vec![];
    for r in &rows {
        let h = |v: &Value| v["code_hash"].as_str().map_or("-".to_string(), |s| s.trim_start_matches("sha256:").chars().take(12).collect());
        out.push(format!(
            "{}: {} -> {}: code {} ({}) vs {}{}",
            r["block"].as_str().unwrap_or("?"),
            r["old"]["version"].as_str().unwrap_or("?"),
            r["new"]["version"].as_str().unwrap_or("?"),
            h(&r["old"]),
            r["old"]["from"].as_str().unwrap_or("unreadable"),
            h(&r["new"]),
            if r["match"].as_bool() == Some(true) { " match".to_string() } else { format!(" NO MATCH {}", r["problems"]) },
        ));
    }
    out.join("\n")
}
