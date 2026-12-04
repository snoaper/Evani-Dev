//! `commons own-copy` (commons_own.rs), on small engine repositories shaped
//! like Stony scar's history: round 1 of a block folded (its own files and a
//! gate line in a shared crate root), another block's fold rewriting that
//! shared line, a turned-down round 2 folded and its code reverted. The live
//! version is round 1's package, which no longer adopts here (`conflict`).

use super::*;
use crate::commons::{FORMAT, content_hash, sha_hex, verify};
use crate::commons_fold::{PackageOpts, fold_package};
use std::process::Command;

fn git_ok() -> bool {
    Command::new("git").arg("--version").output().is_ok_and(|o| o.status.success())
}

fn git(dir: &Path, args: &[&str]) -> String {
    let o = Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
    assert!(o.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

fn commit(r: &Path, files: &[(&str, &str)], msg: &str) -> String {
    for (p, t) in files {
        put(r, p, t);
    }
    git(r, &["add", "-A"]);
    git(r, &["commit", "-q", "-m", msg]);
    git(r, &["rev-parse", "HEAD"])
}

const BLOCK: &str = "mix-stony-scar@photoreal";
const HEDGE_BLOCK: &str = "trees-hedgerows@photoreal";
const LIB_RS: &str = "crates/evani-procedural-lib/src/lib.rs";
const SCAR: &str = "crates/evani-procedural-lib/src/stony_scar.rs";
const HEDGE: &str = "crates/evani-procedural-lib/src/hedgerow.rs";
const CLOCK: &str = "crates/evani-procedural-lib/src/clock.rs";
const KIT_LIB: &str = "examples/proc-field/kits/evani-kit-proc-field/src/lib.rs";
const KIT_SCAR: &str = "examples/proc-field/kits/evani-kit-proc-field/src/scar.rs";
const CATALOG_FILE: &str = "catalog/procedural/commons.json";
const SCAR_R1: &str = "pub fn scar() -> u32 {\n    1\n}\n";
const KIT_SCAR_R1: &str = "pub fn draw() -> u32 {\n    crate::scar_depth()\n}\n";
const SCAR_R2: &str = "pub fn scar() -> u32 {\n    2\n}\n";
const KIT_SCAR_R2: &str = "pub fn draw() -> u32 {\n    crate::scar_depth() + 1\n}\n";

fn kit_lib(features: &str, mods: &str) -> String {
    format!("{mods}pub fn scar_depth() -> u32 {{\n    1\n}}\npub fn build() {{\n    #[cfg(not(any({features})))]\n    pebbles();\n}}\nfn pebbles() {{}}\n")
}

fn library() -> String {
    let v = json!({ "categories": [
        { "id": "mixes", "assets": [{ "id": "stony-scar", "feature": "mix-stony-scar", "name": "Stony soil scar" }] },
        { "id": "trees", "assets": [{ "id": "hedgerows", "feature": "trees-hedgerows", "name": "Hedgerows" }] },
    ] });
    format!("{}\n", serde_json::to_string_pretty(&v).unwrap())
}

fn record(r: &Path, f: &dyn Fn(&mut Value)) -> String {
    let mut v: Value = serde_json::from_str(&read(r, CATALOG_FILE)).unwrap();
    f(&mut v);
    format!("{}\n", serde_json::to_string_pretty(&v).unwrap())
}

/// A version packed by hand as Evani.app serves it: `base..tip` of a branch.
fn package(r: &Path, base: &str, tip: &str, name: &str, block: &str) -> PathBuf {
    let dir = r.join(".evani").join("live").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let paths: Vec<String> = git(r, &["diff", "--name-only", "--no-renames", base, tip]).lines().map(str::to_string).collect();
    let mut args = vec!["diff", "--no-color", "--no-ext-diff", "--no-renames", "--text", "--full-index", "-U3", base, tip, "--"];
    args.extend(paths.iter().map(String::as_str));
    let patch = format!("{}\n", git(r, &args));
    std::fs::write(dir.join("patch.diff"), &patch).unwrap();
    let mut recs = vec![];
    let mut blobs = serde_json::Map::new();
    for p in &paths {
        let b = Command::new("git").arg("-C").arg(r).args(["show", &format!("{base}:{p}")]).output().unwrap();
        let a = Command::new("git").arg("-C").arg(r).args(["show", &format!("{tip}:{p}")]).output().unwrap().stdout;
        if b.status.success() {
            put(&dir, &format!("code/base/{p}"), &String::from_utf8(b.stdout.clone()).unwrap());
            blobs.insert(p.clone(), json!(git(r, &["rev-parse", &format!("{base}:{p}")])));
            recs.push(json!({ "path": p, "status": "modified", "base_sha256": sha_hex(&b.stdout), "after_sha256": sha_hex(&a) }));
        } else {
            recs.push(json!({ "path": p, "status": "added", "after_sha256": sha_hex(&a) }));
        }
    }
    let (asset, style) = block.split_once('@').unwrap();
    let mut m = json!({
        "format": FORMAT, "area": "official", "content_hash": "",
        "asset": { "key": asset, "style": style, "category": "mixes", "name": asset, "feature": format!("evani-procedural-lib/{asset}") },
        "code": { "base_dir": "code/base", "patch": "patch.diff", "sha256": sha_hex(patch.as_bytes()), "paths": paths, "files": recs },
        "engine": { "commit": base, "base_blobs": blobs, "version": "0.1.0" },
        "licence": { "spdx": "MIT", "author": "Test Maker", "year": 2026 },
        "params": { "file": "params.json" }, "score": { "value": 2.5 }, "version": { "round": 1, "made": "2026-11-28T00:00:00Z", "commit": tip },
    });
    put(&dir, "LICENSE", "MIT\n");
    put(&dir, "params.json", "{}");
    std::fs::write(dir.join("commons.json"), serde_json::to_string_pretty(&m).unwrap()).unwrap();
    m["content_hash"] = json!(content_hash(&dir).unwrap());
    std::fs::write(dir.join("commons.json"), serde_json::to_string_pretty(&m).unwrap()).unwrap();
    verify(&dir).unwrap();
    dir
}

struct Engine {
    r: PathBuf,
    /// The live version: round 1's package.
    live: PathBuf,
    live_id: String,
    /// Another block's version that doesn't adopt here either.
    hedge_live: PathBuf,
    /// The scar's round 1 and round 2 commits.
    r1: String,
    r2: String,
}

/// B; live round 1 of the scar and a hedgerow version as branches from B; on
/// main: the scar's round 1 folded, the hedgerows' fold (rewriting the shared
/// gate line), the scar's round 2 folded (`d1d1d1d1d1d1`), its code reverted.
fn engine(name: &str) -> Engine {
    engine_with(name, true)
}

/// [`engine`], with round 2's code reverted or (`revert: false`) still as round 2 left it.
fn engine_with(name: &str, revert: bool) -> Engine {
    let r = std::env::temp_dir().join(format!("evani-own-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&r);
    std::fs::create_dir_all(&r).unwrap();
    git(&r, &["init", "-q", "-b", "main"]);
    git(&r, &["config", "user.email", "t@example.com"]);
    git(&r, &["config", "user.name", "Test Maker"]);
    git(&r, &["config", "core.autocrlf", "false"]);
    put(&r, ".git/info/exclude", ".evani/\n");
    let base = commit(
        &r,
        &[
            ("Cargo.toml", "[workspace]\nmembers = []\n"),
            ("crates/evani-procedural-lib/Cargo.toml", "[package]\nname = \"evani-procedural-lib\"\nversion = \"0.1.0\"\n\n[features]\nmix-stony-scar = []\ntrees-hedgerows = []\n"),
            (LIB_RS, "pub mod clock;\n"),
            (CLOCK, "pub fn held() -> u32 {\n    1\n}\n"),
            (KIT_LIB, &kit_lib("feature = \"foam\"", "")),
            ("catalog/procedural/library.json", &library()),
            (CATALOG_FILE, "{\n  \"format\": \"evani-commons-adopted/1\",\n  \"adopted\": {},\n  \"local\": {}\n}\n"),
            ("DECISIONS.md", "# Decisions\n"),
        ],
        "base",
    );
    // Round 1 of the scar (the live version) and a hedgerow version, as branches from B.
    git(&r, &["checkout", "-q", "-b", "scar-r1", &base]);
    let r1 = commit(
        &r,
        &[(SCAR, SCAR_R1), (KIT_SCAR, KIT_SCAR_R1), (LIB_RS, "pub mod clock;\npub mod stony_scar;\n"), (KIT_LIB, &kit_lib("feature = \"foam\", feature = \"scar\"", "pub mod scar;\n"))],
        "Stony soil scar round 1",
    );
    git(&r, &["checkout", "-q", "-b", "hedge-live", &base]);
    let h = commit(&r, &[(HEDGE, "pub fn hedge() {}\n"), (KIT_LIB, &kit_lib("feature = \"foam\", feature = \"hedges\"", "pub mod hedgerow;\n"))], "Hedgerows live");
    git(&r, &["checkout", "-q", "main"]);
    let live = package(&r, &base, &r1, "scar-live", BLOCK);
    let live_pkg = verify(&live).unwrap();
    let live_id = live_pkg.hash12();
    let hedge_live = package(&r, &base, &h, "hedge-live", HEDGE_BLOCK);
    // The scar's round 1 folded, with its record.
    git(&r, &["merge", "-q", "--no-ff", "scar-r1", "-m", "Fold: mix-stony-scar@photoreal round 1, 2.5 stars (round r_S1; cargo xtask commons fold)"]);
    let rec = record(&r, &|v| v["local"][BLOCK] = json!({ "version": live_id, "content_hash": live_pkg.content_hash, "round": "r_S1", "round_commit": r1, "source": "fold", "score": { "stars": 2.5 }, "at": "2026-11-28T10:24:00Z" }));
    put(&r, CATALOG_FILE, &rec);
    git(&r, &["add", "-A"]);
    git(&r, &["commit", "-q", "--amend", "--no-edit"]);
    // The hedgerows' fold rewrites the shared gate line beside the scar's.
    let rec = record(&r, &|v| v["local"][HEDGE_BLOCK] = json!({ "version": "4e4e4e4e4e4e", "content_hash": "sha256:4e4e", "round": "r_H1", "round_commit": h, "source": "fold", "score": { "stars": 3 }, "at": "2026-11-28T11:00:00Z" }));
    commit(
        &r,
        &[(HEDGE, "pub fn hedge() {}\n"), (KIT_LIB, &kit_lib("feature = \"foam\", feature = \"hedgerow\", feature = \"scar\"", "pub mod hedgerow;\npub mod scar;\n")), (CATALOG_FILE, &rec)],
        "Fold: trees-hedgerows@photoreal round 1, 3 stars (round r_H1; cargo xtask commons fold)",
    );
    // Round 2, turned down later: its branch folded with its record, then (when asked) its code reverted (its record stays).
    git(&r, &["checkout", "-q", "-b", "scar-r2", "main"]);
    let r2 = commit(&r, &[(SCAR, SCAR_R2), (KIT_SCAR, KIT_SCAR_R2)], "Stony soil scar round 2 (Evani.commons column 147, mix-stony-scar@photoreal)");
    git(&r, &["checkout", "-q", "main"]);
    git(&r, &["merge", "-q", "--no-ff", "scar-r2", "-m", "Fold: mix-stony-scar@photoreal round 2, 3 stars (round r_S2; cargo xtask commons fold)"]);
    let rec = record(&r, &|v| v["local"][BLOCK] = json!({ "version": "d1d1d1d1d1d1", "content_hash": "sha256:d1d1", "round": "r_S2", "round_commit": r2, "source": "fold", "score": { "stars": 3 }, "at": "2026-11-28T12:52:00Z" }));
    put(&r, CATALOG_FILE, &rec);
    git(&r, &["add", "-A"]);
    git(&r, &["commit", "-q", "--amend", "--no-edit"]);
    if revert {
        commit(&r, &[(SCAR, SCAR_R1), (KIT_SCAR, KIT_SCAR_R1)], "Revert \"Stony soil scar round 2\"");
    }
    Engine { r, live, live_id, hedge_live, r1, r2 }
}

/// A round bundle as Evani.App keeps it, enough for `fold --round` to name its round and commit.
fn bundle(r: &Path, round: &str, commit: &str) -> PathBuf {
    let f = r.join(".evani").join("rounds").join(round).join("bundle.json");
    std::fs::create_dir_all(f.parent().unwrap()).unwrap();
    std::fs::write(&f, json!({ "v": 1, "round": round, "block": BLOCK, "build": { "commit": commit, "merge_base": commit } }).to_string()).unwrap();
    f
}

fn fold_round(r: &Path, bundle: &Path) -> Outcome {
    let o = crate::commons_fold::FoldOpts { root: r.to_path_buf(), bundle: bundle.to_path_buf(), main: None, check: true, when: Some("2026-12-01T13:00:00Z".into()), render_app: None };
    crate::commons_fold::fold(&o, &|_: &Path| 0).0
}

fn opts(r: &Path, files: &[&str], dry_run: bool) -> OwnOpts {
    OwnOpts {
        root: r.to_path_buf(),
        block: BLOCK.to_string(),
        reason: "rounds 2 to 5 were turned down; own files equal approved round 1".into(),
        files: files.iter().map(|f| f.to_string()).collect(),
        main: None,
        dry_run,
        check: true,
        when: Some("2026-12-01T12:00:00Z".into()),
    }
}

fn own(r: &Path, files: &[&str], dry_run: bool) -> Outcome {
    own_copy(&opts(r, files, dry_run), &|_: &Path| 0).0
}

/// `fold --package --explain`, without the two fields that name the tip.
fn explain(r: &Path, pkg: &Path) -> Value {
    let o = PackageOpts { explain: true, ..PackageOpts::new(r.to_path_buf(), pkg.to_path_buf()) };
    let (out, _) = fold_package(&o, &|_: &Path| panic!("--explain runs no check"));
    let mut p = out.proof().unwrap_or_else(|| panic!("{out:?}")).clone();
    p["at"] = Value::Null;
    p["over_local"]["replaced_commit"] = Value::Null;
    p
}

/// The plain fold of a package (never `--over-local`).
fn fold(r: &Path, pkg: &Path) -> Outcome {
    fold_package(&PackageOpts::new(r.to_path_buf(), pkg.to_path_buf()), &|_: &Path| 0).0
}

/// The id own-copy gives the scar's two own files at main.
fn expected_id(r: &Path) -> (String, String, Vec<(String, Option<String>)>) {
    let files = vec![SCAR.to_string(), KIT_SCAR.to_string()];
    let blobs = crate::commons_breaks::blobs_at(r, "main", &files);
    let pairs: Vec<(String, Option<String>)> = files.into_iter().zip(blobs).collect();
    let (v, h) = crate::commons_keep::kept_id(BLOCK, &pairs);
    (v, h, pairs)
}

#[test]
fn own_copy_records_this_pcs_copy_and_nothing_else() {
    if !git_ok() {
        return;
    }
    let e = engine("happy");
    let r = &e.r;
    let before = git(r, &["rev-parse", "main"]);
    let (v, h, pairs) = expected_id(r);
    // Before: the live version does not adopt here, with exactly `conflict`.
    let explain_before = explain(r, &e.live);
    assert_eq!((explain_before["adoptable"].as_bool(), explain_before["conflicts"].clone()), (Some(false), json!([KIT_LIB])), "{explain_before}");
    let hedge_before = explain(r, &e.hedge_live);
    let refused = fold(r, &e.live);
    assert!(matches!(&refused, Outcome::Refused { code: "conflict", is_final: true, .. }), "{refused:?}");
    assert_eq!(git(r, &["rev-parse", "main"]), before);
    // The ids the scar has had: the live one (its record and its package) and round 2's.
    let dirs = [r.clone()];
    let known = known_ids(r, &Ids::at(r), BLOCK, "main", &dirs);
    assert!(known.contains_key(&e.live_id) && known.contains_key("d1d1d1d1d1d1") && !known.contains_key("4e4e4e4e4e4e"), "{known:?}");
    assert!(!known.contains_key(&v));
    // A dry run: the row, nothing written.
    let dry = own(r, &[], true);
    assert!(matches!(dry, Outcome::Done(_)), "{dry:?}");
    let dp = dry.proof().unwrap().clone();
    assert_eq!((dp["dry_run"].as_bool(), dp["recorded"].clone(), git(r, &["rev-parse", "main"])), (Some(true), Value::Null, before.clone()));
    let round2 = serde_json::from_str::<Value>(&read(r, CATALOG_FILE)).unwrap()["local"][BLOCK].clone();
    let want = json!({
        "version": v, "content_hash": h, "source": "local", "round": null, "round_commit": null, "score": null,
        "commit": before, "files": pairs.iter().map(|(f, b)| json!({ "path": f, "blob": b })).collect::<Vec<_>>(),
        "reason": "rounds 2 to 5 were turned down; own files equal approved round 1", "at": "2026-12-01T12:00:00Z",
        "local_before": round2,
    });
    assert_eq!(dp["row"], want);
    // The record: exactly that row, one commit, only the record and the log.
    let done = own(r, &[], false);
    assert!(matches!(done, Outcome::Done(_)), "{done:?}");
    let p = done.proof().unwrap().clone();
    assert_eq!((p["version"].as_str(), p["source"].as_str(), p["commit"].as_str()), (Some(v.as_str()), Some("local"), Some(before.as_str())), "{p}");
    let after = git(r, &["rev-parse", "main"]);
    assert_eq!((git(r, &["rev-parse", "main^"]), git(r, &["diff", "--name-only", &before, &after])), (before.clone(), "DECISIONS.md\ncatalog/procedural/commons.json".to_string()));
    assert_eq!(git(r, &["log", "-1", "--format=%s"]), format!("Record: {BLOCK} is this PC's own copy {v} (cargo xtask commons own-copy)"));
    let store: Value = serde_json::from_str(&read(r, CATALOG_FILE)).unwrap();
    assert_eq!(store["local"][BLOCK], want);
    assert!(store["local"][BLOCK].get("kept_local").is_none() && store["local"][HEDGE_BLOCK]["version"] == "4e4e4e4e4e4e");
    assert!(read(r, "DECISIONS.md").contains(&format!("## Own copy: {BLOCK} version {v}")));
    // Twice is once.
    let again = own(r, &[], false);
    assert!(matches!(again, Outcome::Already(_)), "{again:?}");
    assert_eq!((again.proof().unwrap()["version"].as_str(), git(r, &["rev-parse", "main"])), (Some(v.as_str()), after.clone()));
    assert!(matches!(own(r, &[SCAR, KIT_SCAR], true), Outcome::Already(_)), "the same files named: the same copy");
    // commons status: the row, source "local", no other shape.
    let st = crate::commons_outcome::status(r);
    let row = st.proof().unwrap()["blocks"].as_array().unwrap().iter().find(|b| b["block"] == BLOCK).unwrap().clone();
    assert_eq!(
        (row["version"].as_str(), row["source"].as_str(), row["commit"].as_str(), row["round"].clone(), row["round_commit"].clone(), row["kept_local"].as_bool(), row["kept"].clone()),
        (Some(v.as_str()), Some("local"), Some(before.as_str()), Value::Null, Value::Null, Some(false), Value::Null),
        "{row}"
    );
    let hedge_row = st.proof().unwrap()["blocks"].as_array().unwrap().iter().find(|b| b["block"] == HEDGE_BLOCK).unwrap().clone();
    let mut keys: Vec<&String> = row.as_object().unwrap().keys().collect();
    let mut hedge_keys: Vec<&String> = hedge_row.as_object().unwrap().keys().collect();
    keys.sort();
    hedge_keys.sort();
    assert_eq!(keys, hedge_keys, "the own copy's status row has every other row's shape");
    // After: the plain fold of the live version still refuses with exactly `conflict`,
    // and explain answers as before, for this block and another.
    let refused = fold(r, &e.live);
    assert!(matches!(&refused, Outcome::Refused { code: "conflict", is_final: true, .. }), "{refused:?}");
    assert_eq!(git(r, &["rev-parse", "main"]), after);
    assert_eq!(explain(r, &e.live), explain_before);
    assert_eq!(explain(r, &e.hedge_live), hedge_before);
    // Never a hand-in: pack refuses a bundle naming it; submission reads the same check.
    let f = r.join(".evani").join("bundle.json");
    std::fs::create_dir_all(f.parent().unwrap()).unwrap();
    std::fs::write(&f, json!({ "v": 1, "round": "r_X", "block": BLOCK, "version": v }).to_string()).unwrap();
    let (o, _) = crate::commons_pack::pack(&crate::commons_pack::PackOpts { root: r.clone(), bundle: f, out: None, dry_run: false, render_app: None, require_closeup: false });
    assert!(matches!(&o, Outcome::Refused { code: "own-copy", is_final: true, .. }), "{o:?}");
    assert!(o.words().unwrap().contains("never packed or sent"), "{o:?}");
    assert!(is_own(r, BLOCK, &v).is_some() && is_own(r, BLOCK, &e.live_id).is_none() && is_own(r, BLOCK, "d1d1d1d1d1d1").is_none());
    // A bundle that says it is an own copy, by its fields, whatever id it names.
    for b in [json!({ "v": 1, "round": "r_Y", "block": BLOCK, "own_copy": true }), json!({ "v": 1, "round": "r_Z", "block": BLOCK, "source": "local" })] {
        let f = r.join(".evani").join("bundle2.json");
        std::fs::write(&f, b.to_string()).unwrap();
        let (o, _) = crate::commons_pack::pack(&crate::commons_pack::PackOpts { root: r.clone(), bundle: f, out: None, dry_run: false, render_app: None, require_closeup: false });
        assert!(matches!(&o, Outcome::Refused { code: "own-copy", .. }), "{o:?}");
    }
    // A round that only starts from the own copy (its base) is an ordinary round: not refused as one.
    let f = r.join(".evani").join("bundle3.json");
    std::fs::write(&f, json!({ "v": 1, "round": "r_N", "block": BLOCK, "base": { "version": v } }).to_string()).unwrap();
    let (o, _) = crate::commons_pack::pack(&crate::commons_pack::PackOpts { root: r.clone(), bundle: f, out: None, dry_run: true, render_app: None, require_closeup: false });
    assert_ne!(o.code(), Some("own-copy"), "{o:?}");
    // commons submission refuses a package that says it is an own copy (and still takes the same package unmarked as far as this check goes).
    let sent = r.join(".evani").join("own-pkg");
    let _ = std::fs::remove_dir_all(&sent);
    for f in ["commons.json", "LICENSE", "params.json", "patch.diff", &format!("code/base/{KIT_LIB}"), &format!("code/base/{LIB_RS}")] {
        put(&sent, f, &read(&e.live, f));
    }
    let mut m: Value = serde_json::from_str(&read(&sent, "commons.json")).unwrap();
    m["own_copy"] = json!(true);
    m["content_hash"] = json!("");
    std::fs::write(sent.join("commons.json"), serde_json::to_string_pretty(&m).unwrap()).unwrap();
    m["content_hash"] = json!(content_hash(&sent).unwrap());
    std::fs::write(sent.join("commons.json"), serde_json::to_string_pretty(&m).unwrap()).unwrap();
    let no = crate::commons_trust::submission_checked(r, &sent, &[]).unwrap_err();
    assert!(no.starts_with("commons submission refused") && no.contains("own copy"), "{no}");
    let plain = crate::commons_trust::submission_checked(r, &e.live, &[]).err().unwrap_or_default();
    assert!(!plain.contains("own copy"), "{plain}");
    // A composite linking the own-copied block marks it; another linked block's row is as before.
    let store: Value = serde_json::from_str(&read(r, CATALOG_FILE)).unwrap();
    let mut stats = json!({ "linked": ["mix-stony-scar", "trees-hedgerows"], "left_out": [] });
    crate::commons_stats::with_versions(&mut stats, &store, None, "photoreal");
    assert_eq!(stats["linked"][0], json!({ "block": "mix-stony-scar", "key": BLOCK, "version": v, "own_copy": true }));
    assert_eq!(stats["linked"][1], json!({ "block": "trees-hedgerows", "key": HEDGE_BLOCK, "version": "4e4e4e4e4e4e" }));
    // A changed copy is a new own copy; the one it replaces sits under local_before.
    commit(r, &[(SCAR, "pub fn scar() -> u32 {\n    3\n}\n")], "local scar work");
    let third = own(r, &[], false);
    assert!(matches!(third, Outcome::Done(_)), "{third:?}");
    let store: Value = serde_json::from_str(&read(r, CATALOG_FILE)).unwrap();
    assert_eq!((store["local"][BLOCK]["local_before"]["version"].as_str(), store["local"][BLOCK]["local_before"]["local_before"]["version"].as_str()), (Some(v.as_str()), Some("d1d1d1d1d1d1")));
    // The earlier own copy's id may come back (the same files are the same copy), a round's never.
    commit(r, &[(SCAR, SCAR_R1)], "back to round 1");
    assert!(matches!(own(r, &[], true), Outcome::Done(_)));
    let _ = std::fs::remove_dir_all(r);
}

#[test]
fn own_copy_refuses_known_ids_shared_files_and_unsaved_work() {
    if !git_ok() {
        return;
    }
    let e = engine("refusals");
    let r = &e.r;
    let tip = git(r, &["rev-parse", "main"]);
    let (v, _, _) = expected_id(r);
    let code = |o: &Outcome| o.code().map(str::to_string);
    let unchanged = |r: &Path| assert_eq!(git(r, &["rev-parse", "main"]), tip, "nothing written");
    // (1) The id equals a package of the block under .evani/commons/out (or the tab's evani/commons/out).
    for out in [".evani/commons/out", "evani/commons/out"] {
        let dir = r.join(out).join(format!("{BLOCK}-{v}"));
        std::fs::create_dir_all(&dir).unwrap();
        let o = own(r, &[], false);
        assert_eq!(code(&o).as_deref(), Some("known-version"), "{out}: {o:?}");
        assert!(o.words().unwrap().contains("the package"), "{o:?}");
        std::fs::remove_dir_all(&dir).unwrap();
        unchanged(r);
    }
    // A package of another block with that id is no clash.
    std::fs::create_dir_all(r.join(".evani/commons/out").join(format!("{HEDGE_BLOCK}-{v}"))).unwrap();
    assert!(matches!(own(r, &[], true), Outcome::Done(_)));
    std::fs::remove_dir_all(r.join(".evani/commons/out").join(format!("{HEDGE_BLOCK}-{v}"))).unwrap();
    // (2) The id equals the live version as downloaded here.
    let live = r.join(".evani/commons/registry").join(BLOCK).join(&v);
    std::fs::create_dir_all(&live).unwrap();
    let o = own(r, &[], true);
    assert_eq!(code(&o).as_deref(), Some("known-version"), "{o:?}");
    assert!(o.words().unwrap().contains("live download"), "{o:?}");
    std::fs::remove_dir_all(r.join(".evani/commons/registry")).unwrap();
    // (3) The id equals a round the block was once recorded at (and is no longer).
    let now = read(r, CATALOG_FILE);
    let fake = record(r, &|x| x["local"][BLOCK] = json!({ "version": v, "content_hash": "sha256:x", "round": "r_FAKE", "round_commit": null, "source": "fold" }));
    commit(r, &[(CATALOG_FILE, &fake)], "Fold: mix-stony-scar@photoreal round 9, 1 stars (round r_FAKE; cargo xtask commons fold)");
    commit(r, &[(CATALOG_FILE, &now)], "Revert the round 9 record");
    let tip2 = git(r, &["rev-parse", "main"]);
    let o = own(r, &[], false);
    assert_eq!(code(&o).as_deref(), Some("known-version"), "{o:?}");
    assert!(o.words().unwrap().contains("round r_FAKE"), "{o:?}");
    assert_eq!(git(r, &["rev-parse", "main"]), tip2);
    // A shared file, a crate root, another block's file, a file no fold of the block changed.
    for f in [KIT_LIB, LIB_RS, "crates/evani-procedural-lib/Cargo.toml", HEDGE, CLOCK] {
        let o = own(r, &[SCAR, f], false);
        assert_eq!(code(&o).as_deref(), Some("not-own-file"), "{f}: {o:?}");
        assert!(o.words().unwrap().contains(f), "{o:?}");
    }
    assert_eq!(git(r, &["rev-parse", "main"]), tip2);
    // An uncommitted own file.
    put(r, SCAR, "// unsaved\n");
    let o = own(r, &[], false);
    assert_eq!(code(&o).as_deref(), Some("local-uncommitted"), "{o:?}");
    git(r, &["checkout", "-q", "--", SCAR]);
    assert_eq!(git(r, &["rev-parse", "main"]), tip2);
    // Its arguments: one block, a reason, no unknown (or force) flag.
    let args = |a: &[&str]| -> Vec<String> { a.iter().map(|s| s.to_string()).collect() };
    assert_eq!(run(r, &args(&[BLOCK, "--reason", "y", "--force"])).0.code(), Some("unknown-flag"));
    assert_eq!(run(r, &args(&[BLOCK, "--reason", "y", "--over-local"])).0.code(), Some("unknown-flag"));
    assert_eq!(run(r, &args(&[BLOCK])).0.code(), Some("bad-arguments"), "a reason is needed");
    assert_eq!(run(r, &args(&[BLOCK, HEDGE_BLOCK, "--reason", "y"])).0.code(), Some("bad-arguments"), "one block per run");
    assert_eq!(run(r, &args(&["mix-stony-scar", "--reason", "y"])).0.code(), Some("bad-arguments"), "a block has a style");
    assert_eq!(git(r, &["rev-parse", "main"]), tip2);
    // Every code it answers is a known code (never the tool's `error` by a slip).
    for c in ["own-copy", "not-own-file", "known-version", "local-uncommitted", "bad-arguments", "unknown-flag"] {
        assert!(crate::commons_outcome::code(c).is_some_and(|k| !k.wait), "{c}");
    }
    let _ = std::fs::remove_dir_all(r);
}

/// F1: an unreverted (or half-reverted) turned-down round is never relabelled an own copy,
/// and `--files` may not leave one of the block's own files out.
#[test]
fn own_copy_never_relabels_a_recorded_round() {
    if !git_ok() {
        return;
    }
    let e = engine_with("relabel", false);
    let r = &e.r;
    let tip = git(r, &["rev-parse", "main"]);
    // Round 2 as it was folded, turned down but not reverted: refused, nothing written.
    let o = own(r, &[], false);
    assert_eq!(o.code(), Some("same-as-recorded"), "{o:?}");
    assert!(o.words().unwrap().contains("round r_S2"), "{o:?}");
    assert_eq!(git(r, &["rev-parse", "main"]), tip);
    // Half reverted: the kit's file is still round 2's.
    commit(r, &[(SCAR, SCAR_R1)], "Revert round 2's stony_scar.rs");
    let o = own(r, &[], true);
    assert_eq!(o.code(), Some("same-as-recorded"), "{o:?}");
    assert!(o.words().unwrap().contains(KIT_SCAR) && !o.words().unwrap().contains(&format!("{SCAR},")), "{o:?}");
    // Naming only the reverted file is no way round it: --files must name every own file.
    let o = own(r, &[SCAR], true);
    assert_eq!(o.code(), Some("not-own-file"), "{o:?}");
    assert!(o.words().unwrap().contains("leaves out") && o.words().unwrap().contains(KIT_SCAR), "{o:?}");
    // Fully reverted: the copy differs from what round 2 left, so it is this PC's own.
    commit(r, &[(KIT_SCAR, KIT_SCAR_R1)], "Revert round 2's scar.rs");
    assert!(matches!(own(r, &[], true), Outcome::Done(_)));
    assert!(matches!(own(r, &[KIT_SCAR, SCAR], true), Outcome::Done(_)), "the full set named: the same copy");
    let _ = std::fs::remove_dir_all(r);
}

/// F2: over an own copy, `fold --round` never records a round already in the history,
/// after one own copy and after two (the chain nested); a new round is not affected here.
#[test]
fn fold_round_never_records_over_an_own_copy() {
    if !git_ok() {
        return;
    }
    let e = engine("refold");
    let r = &e.r;
    let b2 = bundle(r, "r_S2", &e.r2);
    let b1 = bundle(r, "r_S1", &e.r1);
    // Before: round 2 is the record's round, so its fold is already done.
    assert!(matches!(fold_round(r, &b2), Outcome::Already(_)));
    assert!(matches!(own(r, &[], false), Outcome::Done(_)));
    let once = git(r, &["rev-parse", "main"]);
    let record_once = read(r, CATALOG_FILE);
    for b in [&b2, &b1] {
        let o = fold_round(r, b);
        assert!(matches!(&o, Outcome::Refused { code: "own-copy-recorded", is_final: true, .. }), "{o:?}");
        assert_eq!((git(r, &["rev-parse", "main"]), read(r, CATALOG_FILE)), (once.clone(), record_once.clone()), "nothing written");
    }
    // A second own copy over the first (the chain nests): still refused, round 2 is never written back.
    commit(r, &[(SCAR, "pub fn scar() -> u32 {\n    4\n}\n")], "local scar work");
    assert!(matches!(own(r, &[], false), Outcome::Done(_)));
    let twice = git(r, &["rev-parse", "main"]);
    let store: Value = serde_json::from_str(&read(r, CATALOG_FILE)).unwrap();
    assert_eq!(store["local"][BLOCK]["local_before"]["local_before"]["round"], "r_S2");
    for b in [&b2, &b1] {
        let o = fold_round(r, b);
        assert_eq!(o.code(), Some("own-copy-recorded"), "{o:?}");
        assert_eq!(git(r, &["rev-parse", "main"]), twice);
    }
    let store: Value = serde_json::from_str(&read(r, CATALOG_FILE)).unwrap();
    assert!(is_own_row(&store["local"][BLOCK]) && store["local"][BLOCK]["version"] != e.live_id.as_str());
    // Another block's round is not touched by this refusal.
    let mut hb: Value = serde_json::from_str(&std::fs::read_to_string(&b2).unwrap()).unwrap();
    hb["round"] = json!("r_H1");
    hb["block"] = json!(HEDGE_BLOCK);
    hb["build"]["commit"] = json!(store["local"][HEDGE_BLOCK]["round_commit"]);
    let hf = r.join(".evani").join("rounds").join("hedge.json");
    std::fs::write(&hf, hb.to_string()).unwrap();
    assert_ne!(fold_round(r, &hf).code(), Some("own-copy-recorded"));
    let _ = std::fs::remove_dir_all(r);
}

/// Review 2, N1: keep-local run over an own copy nests it under a kept row; `fold --round`
/// of a round already in the history still sees the own copy underneath and refuses.
#[test]
fn fold_round_never_records_over_an_own_copy_kept_local() {
    if !git_ok() {
        return;
    }
    let e = engine("refold-kept");
    let r = &e.r;
    let b2 = bundle(r, "r_S2", &e.r2);
    assert!(matches!(own(r, &[], false), Outcome::Done(_)));
    let k = crate::commons_keep::KeepOpts {
        root: r.clone(),
        block: BLOCK.to_string(),
        package: Some(e.live.clone()),
        over: None,
        reason: "taking live over this copy would break the hedgerows".into(),
        files: vec![SCAR.to_string(), KIT_SCAR.to_string()],
        main: None,
        check: true,
        when: Some("2026-12-01T12:30:00Z".into()),
    };
    let (ko, _) = crate::commons_keep::keep_local(&k, &|_: &Path| 0);
    assert!(matches!(ko, Outcome::Done(_)), "{ko:?}");
    let store: Value = serde_json::from_str(&read(r, CATALOG_FILE)).unwrap();
    assert_eq!(store["local"][BLOCK]["kept_local"], json!(true));
    assert!(is_own_row(&store["local"][BLOCK]["local_before"]), "the own copy sits under the kept row");
    let kept = git(r, &["rev-parse", "main"]);
    let record_kept = read(r, CATALOG_FILE);
    let o = fold_round(r, &b2);
    assert!(matches!(&o, Outcome::Refused { code: "own-copy-recorded", is_final: true, .. }), "{o:?}");
    assert_eq!((git(r, &["rev-parse", "main"]), read(r, CATALOG_FILE)), (kept, record_kept), "nothing written");
    let _ = std::fs::remove_dir_all(r);
}

/// F3: a file is the block's own only if no other block ever changed it, by a join of its
/// column, by a commit it brought in, or by its recorded round; a hand commit that only
/// mentions the block's column never makes a file its own.
#[test]
fn own_files_are_judged_by_records_and_joins_both_ways() {
    if !git_ok() {
        return;
    }
    const ROCKS: &str = "crates/evani-procedural-lib/src/scar_rocks.rs";
    const SOIL: &str = "crates/evani-procedural-lib/src/scar_soil.rs";
    const NOTE: &str = "crates/evani-procedural-lib/src/scar_note.rs";
    // (a) Another block's column joined over a file of this block's.
    let e = engine("joins");
    let r = &e.r;
    commit(r, &[(ROCKS, "pub fn rocks() {}\n")], "Fold: mix-stony-scar@photoreal round 3, 3 stars (round r_S3; cargo xtask commons fold)");
    git(r, &["checkout", "-q", "-b", "col150", "main"]);
    commit(r, &[(ROCKS, "pub fn rocks() {}\npub fn hedge_stones() {}\n")], "hedgerow stones");
    git(r, &["checkout", "-q", "main"]);
    git(r, &["merge", "-q", "--no-ff", "col150", "-m", "Join asset-studio/col150-hedgerows-k3j2 (abcd1234) into main: fold: hedgerows round 2"]);
    let o = own(r, &[], true);
    assert_eq!(o.code(), Some("not-own-file"), "{o:?}");
    assert!(o.words().unwrap().contains(ROCKS) && o.words().unwrap().contains(HEDGE_BLOCK), "{o:?}");
    let _ = std::fs::remove_dir_all(r);
    // (b) A neutral merge that brought in another block's recorded round.
    let e = engine("records");
    let r = &e.r;
    commit(r, &[(SOIL, "pub fn soil() {}\n")], "Fold: mix-stony-scar@photoreal round 3, 3 stars (round r_S3; cargo xtask commons fold)");
    git(r, &["checkout", "-q", "-b", "loam", "main"]);
    let rc = commit(r, &[(SOIL, "pub fn soil() {}\npub fn loam() {}\n")], "loam work");
    git(r, &["checkout", "-q", "main"]);
    git(r, &["merge", "-q", "--no-ff", "loam", "-m", "Merge branch 'loam'"]);
    let rec = record(r, &|v| v["local"]["material-soil-dark-loam@photoreal"] = json!({ "version": "5a5a5a5a5a5a", "round": "r_L1", "round_commit": rc, "source": "fold" }));
    commit(r, &[(CATALOG_FILE, &rec)], "record the loam");
    let o = own(r, &[], true);
    assert_eq!(o.code(), Some("not-own-file"), "{o:?}");
    assert!(o.words().unwrap().contains(SOIL) && o.words().unwrap().contains("material-soil-dark-loam@photoreal"), "{o:?}");
    let _ = std::fs::remove_dir_all(r);
    // (c) A hand commit that mentions the block's column is not one of its folds.
    let e = engine("mentions");
    let r = &e.r;
    commit(r, &[(NOTE, "pub fn note() {}\n")], "tidy after asset-studio/col147-mix-stony-scar-photoreal-x1");
    commit(r, &[(NOTE, "pub fn note() {}\n// again\n")], "Revert \"Join asset-studio/col147-stony-scar-a1b2 (0000) into main: fold: stony soil scar round 9\"");
    let d = own(r, &[], true);
    assert!(matches!(d, Outcome::Done(_)), "{d:?}");
    assert_eq!(d.proof().unwrap()["files"].as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap()).collect::<Vec<_>>(), vec![SCAR, KIT_SCAR]);
    let o = own(r, &[SCAR, KIT_SCAR, NOTE], true);
    assert_eq!(o.code(), Some("not-own-file"), "{o:?}");
    let _ = std::fs::remove_dir_all(r);
}

/// F4: own-copy writes only on the branch of the checkout it runs in.
#[test]
fn own_copy_writes_only_on_this_checkouts_branch() {
    if !git_ok() {
        return;
    }
    let e = engine("branches");
    let r = &e.r;
    git(r, &["branch", "asset-studio/col147-mix-stony-scar-photoreal"]);
    let side = r.with_file_name(format!("{}-side", r.file_name().unwrap().to_string_lossy()));
    let _ = std::fs::remove_dir_all(&side);
    git(r, &["worktree", "add", "-q", "-b", "elsewhere", &side.to_string_lossy(), "main"]);
    let tips = || (git(r, &["rev-parse", "main"]), git(r, &["rev-parse", "elsewhere"]), git(r, &["rev-parse", "asset-studio/col147-mix-stony-scar-photoreal"]));
    let before = tips();
    for m in ["elsewhere", "asset-studio/col147-mix-stony-scar-photoreal", "no-such-branch"] {
        let mut o = opts(r, &[], false);
        o.main = Some(m.to_string());
        let out = own_copy(&o, &|_: &Path| 0).0;
        assert_eq!(out.code(), Some("bad-arguments"), "{m}: {out:?}");
        assert!(out.words().unwrap().contains("the branch of the checkout it runs in"), "{out:?}");
    }
    assert_eq!(tips(), before, "nothing written on any branch");
    // Its own branch, named or not, is fine.
    let mut o = opts(r, &[], true);
    o.main = Some("main".into());
    assert!(matches!(own_copy(&o, &|_: &Path| 0).0, Outcome::Done(_)));
    git(r, &["worktree", "remove", "--force", &side.to_string_lossy()]);
    let _ = std::fs::remove_dir_all(r);
}
