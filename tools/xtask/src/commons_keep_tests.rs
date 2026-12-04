//! Keep local when live can't be taken: `over_local.breaks` (commons_breaks.rs),
//! `--trial` (commons_trial.rs), a side copy acting on itself only
//! (commons_fold.rs `aimed_checkout`) and `commons keep-local` (here).
//!
//! Each test makes its own small engine repository: a base commit (B), then on
//! `main` a voxel-style fold of the clouds, a sky dome round and a pebbles
//! round; the live versions are branches from B, packed by hand.

use super::*;
use crate::commons::{FORMAT, content_hash, sha_hex, verify};
use crate::commons_fold::{PackageOpts, fold_package, fold_package_with};
use crate::commons_trial::Ran;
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

const CLOUDS: &str = "crates/evani-procedural-lib/src/clouds.rs";
const LIB_RS: &str = "crates/evani-procedural-lib/src/lib.rs";
const PEBBLES: &str = "crates/evani-procedural-lib/src/pebbles.rs";
const LIBRARY: &str = "catalog/procedural/library.json";

fn library(dome_staging: &str, with_dome: bool, clouds_note: &str) -> String {
    let mut sky = vec![json!({ "id": "clouds", "feature": "sky-clouds", "name": "Clouds", "staging": "alone", "inspired_by": clouds_note })];
    if with_dome {
        sky.push(json!({ "id": "dome", "feature": "sky-dome", "name": "Sky dome", "staging": dome_staging }));
    }
    let v = json!({ "categories": [
        { "id": "sky", "assets": sky },
        { "id": "rocks", "assets": [{ "id": "pebbles", "feature": "rocks-pebbles", "name": "Pebbles" }] },
    ] });
    format!("{}\n", serde_json::to_string_pretty(&v).unwrap())
}

const LIB_ROOT: &str = "pub mod clock;\n#[cfg(feature = \"sky-clouds\")]\npub mod clouds;\n#[cfg(feature = \"sky-dome\")]\npub mod dome;\n#[cfg(feature = \"rocks-pebbles\")]\npub mod pebbles;\n";

/// The engine: B, then on main the voxel clouds' fold, a sky dome round (its library staging) and a pebbles round.
fn engine(name: &str) -> (PathBuf, String) {
    let r = std::env::temp_dir().join(format!("evani-keep-test-{name}-{}", std::process::id()));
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
            ("crates/evani-procedural-lib/Cargo.toml", "[package]\nname = \"evani-procedural-lib\"\nversion = \"0.1.0\"\n\n[features]\nsky-clouds = []\nsky-dome = []\nrocks-pebbles = []\n"),
            (LIB_RS, LIB_ROOT),
            ("crates/evani-procedural-lib/src/clock.rs", "pub fn held() -> u32 {\n    1\n}\n"),
            (CLOUDS, "// clouds\npub fn cumulus() -> u32 {\n    1\n}\n"),
            ("crates/evani-procedural-lib/src/dome.rs", "pub fn dome() -> u32 {\n    crate::clock::held()\n}\n"),
            (PEBBLES, "pub fn pebbles() -> u32 {\n    7\n}\n"),
            (LIBRARY, &library("alone", true, "fair-weather cumulus")),
            ("catalog/procedural/commons.json", "{\n  \"format\": \"evani-commons-adopted/1\",\n  \"adopted\": {},\n  \"local\": {}\n}\n"),
            ("catalog/materials/materials.json", "{\"rows\": [{\"id\": \"ground.snow.fresh\", \"name\": \"Snow fresh powder\", \"category\": \"land\", \"subcategory\": \"snow ice ground\"}]}\n"),
            ("crates/evani-procedural-lib/src/snow.rs", "pub fn snow() {}\n"),
            ("DECISIONS.md", "# Decisions\n"),
        ],
        "base",
    );
    commit(&r, &[(CLOUDS, "// clouds\npub fn cumulus() -> u32 {\n    1 + voxel()\n}\npub fn voxel() -> u32 {\n    8\n}\n")], "Fold: sky-clouds@voxel round 1, 3 stars (round r_VOX; cargo xtask commons fold)");
    commit(&r, &[(LIBRARY, &library("with the clouds", true, "fair-weather cumulus"))], "Fold: sky-dome@photoreal round 2, 4 stars (round r_DOME; cargo xtask commons fold)");
    commit(&r, &[(PEBBLES, "pub fn pebbles() -> u32 {\n    9\n}\n")], "Fold: rocks-pebbles@photoreal round 2, 3 stars (round r_PEB; cargo xtask commons fold)");
    (r, base)
}

/// A live version: a branch from B with `files`, packed by hand as Evani.app serves it.
fn live(r: &Path, base: &str, name: &str, block: &str, files: &[(&str, &str)]) -> PathBuf {
    git(r, &["checkout", "-q", "-b", name, base]);
    let tip = commit(r, files, &format!("live {name}"));
    git(r, &["checkout", "-q", "main"]);
    let dir = r.join(".evani").join("live").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let paths: Vec<String> = git(r, &["diff", "--name-only", "--no-renames", base, &tip]).lines().map(str::to_string).collect();
    let mut args = vec!["diff", "--no-color", "--no-ext-diff", "--no-renames", "--text", "--full-index", "-U3", base, &tip, "--"];
    args.extend(paths.iter().map(String::as_str));
    let patch = format!("{}\n", git(r, &args));
    std::fs::write(dir.join("patch.diff"), &patch).unwrap();
    let mut recs = vec![];
    let mut blobs = serde_json::Map::new();
    for p in &paths {
        let b = Command::new("git").arg("-C").arg(r).args(["show", &format!("{base}:{p}")]).output().unwrap().stdout;
        let a = Command::new("git").arg("-C").arg(r).args(["show", &format!("{tip}:{p}")]).output().unwrap().stdout;
        put(&dir, &format!("code/base/{p}"), &String::from_utf8(b.clone()).unwrap());
        blobs.insert(p.clone(), json!(git(r, &["rev-parse", &format!("{base}:{p}")])));
        recs.push(json!({ "path": p, "status": "modified", "base_sha256": sha_hex(&b), "after_sha256": sha_hex(&a) }));
    }
    let (asset, style) = block.split_once('@').unwrap();
    let mut m = json!({
        "format": FORMAT, "area": "official", "content_hash": "",
        "asset": { "key": asset, "style": style, "category": "sky", "name": asset, "feature": format!("evani-procedural-lib/{asset}") },
        "code": { "base_dir": "code/base", "patch": "patch.diff", "sha256": sha_hex(patch.as_bytes()), "paths": paths, "files": recs },
        "engine": { "commit": base, "base_blobs": blobs, "version": "0.1.0" },
        "licence": { "spdx": "MIT", "author": "Test Maker", "year": 2026 },
        "params": { "file": "params.json" }, "score": { "value": 3.0 }, "version": { "round": 1, "made": "2026-11-20T00:00:00Z", "commit": tip },
    });
    put(&dir, "LICENSE", "MIT\n");
    put(&dir, "params.json", "{}");
    std::fs::write(dir.join("commons.json"), serde_json::to_string_pretty(&m).unwrap()).unwrap();
    m["content_hash"] = json!(content_hash(&dir).unwrap());
    std::fs::write(dir.join("commons.json"), serde_json::to_string_pretty(&m).unwrap()).unwrap();
    verify(&dir).unwrap();
    dir
}

fn explain(r: &Path, pkg: &Path) -> Value {
    let o = PackageOpts { explain: true, ..PackageOpts::new(r.to_path_buf(), pkg.to_path_buf()) };
    let (out, _) = fold_package(&o, &|_: &Path| panic!("--explain runs no check"));
    out.proof().unwrap_or_else(|| panic!("{out:?}")).clone()
}

fn breaks(p: &Value) -> Vec<Value> {
    p["over_local"]["breaks"].as_array().unwrap().clone()
}

fn has(bs: &[Value], kind: &str, block: &str) -> bool {
    bs.iter().any(|b| b["kind"] == kind && b["block"] == block)
}

#[test]
fn explain_names_what_taking_live_over_local_would_break() {
    if !git_ok() {
        return;
    }
    let (r, base) = engine("explain");
    let tip = git(&r, &["rev-parse", "main"]);
    let status = git(&r, &["status", "--porcelain"]);
    // (a) catalogue: the live library file drops the sky dome's entry (and with it this PC's newer staging).
    let cat = live(&r, &base, "live-cat", "sky-clouds@photoreal", &[(LIBRARY, &library("alone", false, "a towering heap"))]);
    let p = explain(&r, &cat);
    let bs = breaks(&p);
    let dome = bs.iter().find(|b| b["kind"] == "catalogue" && b["block"] == "sky-dome").unwrap_or_else(|| panic!("{bs:?}"));
    assert_eq!((dome["entries"].clone(), dome["source"].as_str(), dome["asset"].as_str()), (json!(["sky/dome"]), Some("static"), Some("sky-dome")), "{dome}");
    assert!(dome["words"].as_str().unwrap().contains("Sky dome") && dome["words"].as_str().unwrap().contains("drops"), "{dome}");
    assert!(!bs.iter().any(|b| b["block"] == "sky-clouds"), "the block's own entry is not another block's: {bs:?}");
    assert_eq!((p["over_local"]["clean"].as_bool(), p["over_local"]["checked"].as_str()), (Some(false), Some("static")));
    // (b) other-block: clouds.rs, where this PC holds the voxel clouds' work (a fold after the live version's base).
    let other = live(&r, &base, "live-other", "sky-clouds@photoreal", &[(CLOUDS, "// clouds\npub fn cumulus() -> u32 {\n    2\n}\n")]);
    let p = explain(&r, &other);
    let bs = breaks(&p);
    assert!(has(&bs, "other-block", "sky-clouds@voxel"), "{bs:?}");
    let w = bs.iter().find(|b| b["block"] == "sky-clouds@voxel").unwrap()["words"].as_str().unwrap().to_string();
    assert!(w.contains("Clouds (voxel)") && w.chars().count() <= 300, "{w}");
    let h = &p["over_local"]["history"][0];
    assert_eq!((h["path"].as_str(), h["base"].as_str(), h["base_commit"].as_str()), (Some(CLOUDS), Some("exact"), Some(base.as_str())), "{h}");
    assert_eq!(h["newer"][0]["block"], "sky-clouds@voxel");
    // (c) build, static: the live crate root leaves out `mod clock;`, which the sky dome's code still uses.
    let build = live(&r, &base, "live-build", "sky-clouds@photoreal", &[(LIB_RS, &LIB_ROOT.replace("pub mod clock;\n", ""))]);
    let p = explain(&r, &build);
    let bs = breaks(&p);
    let b = bs.iter().find(|b| b["kind"] == "build").unwrap_or_else(|| panic!("{bs:?}"));
    assert_eq!(b["block"], "sky-dome@photoreal", "{b}");
    assert!(b["words"].as_str().unwrap().contains("mod clock;") && b["words"].as_str().unwrap().contains("dome.rs"), "{b}");
    assert_eq!(bs[0]["kind"], "build", "the most serious first");
    assert!(p["over_local"]["words"].as_str().unwrap().contains("Nothing was built"), "{p}");
    // A clean take: pebbles.rs holds only the block's own newer round.
    let clean = live(&r, &base, "live-clean", "rocks-pebbles@photoreal", &[(PEBBLES, "pub fn pebbles() -> u32 {\n    8\n}\n")]);
    let p = explain(&r, &clean);
    assert_eq!((breaks(&p), p["over_local"]["clean"].as_bool(), p["over_local"]["possible"].as_bool()), (vec![], Some(true), Some(true)), "{p}");
    assert!(p["over_local"]["words"].as_str().unwrap().starts_with("Static detection found nothing"), "{p}");
    // Read only, every time.
    assert_eq!((git(&r, &["rev-parse", "main"]), git(&r, &["status", "--porcelain"])), (tip, status));
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn the_trial_builds_in_a_throwaway_copy_and_adds_what_failed() {
    if !git_ok() {
        return;
    }
    let (r, base) = engine("trial");
    let tip = git(&r, &["rev-parse", "main"]);
    let status = git(&r, &["status", "--porcelain"]);
    let build = live(&r, &base, "live-build", "sky-clouds@photoreal", &[(LIB_RS, &LIB_ROOT.replace("pub mod clock;\n", ""))]);
    let clean = live(&r, &base, "live-clean", "rocks-pebbles@photoreal", &[(PEBBLES, "pub fn pebbles() -> u32 {\n    8\n}\n")]);
    // The check: fails when the crate root lost its clock (what a real build would say).
    let seen = std::cell::RefCell::new(vec![]);
    let runner = |wt: &Path, target: &Path| -> Ran {
        seen.borrow_mut().push((wt.to_path_buf(), target.to_path_buf(), read(wt, PEBBLES)));
        assert_ne!(wt, r.as_path(), "never the checkout itself");
        if read(wt, LIB_RS).contains("pub mod clock;") {
            Ran { code: 0, failures: vec![], command: "test check".into() }
        } else {
            Ran { code: 101, failures: vec!["error[E0433]: failed to resolve: could not find `clock` in the crate root".into()], command: "test check".into() }
        }
    };
    let trial = |pkg: &Path| -> Value {
        let o = PackageOpts { explain: true, trial: true, trial_target: Some(r.join(".evani").join("target")), ..PackageOpts::new(r.clone(), pkg.to_path_buf()) };
        let (out, _) = fold_package_with(&o, &|_: &Path| 0, &runner);
        out.proof().unwrap_or_else(|| panic!("{out:?}")).clone()
    };
    let p = trial(&build);
    let t = &p["over_local"]["trial"];
    assert_eq!((t["ran"].as_bool(), t["passed"].as_bool(), t["removed"].as_bool(), t["exit_code"].as_i64()), (Some(true), Some(false), Some(true), Some(101)), "{t}");
    let tb: Vec<Value> = breaks(&p).into_iter().filter(|b| b["source"] == "trial").collect();
    assert!(tb.len() == 1 && tb[0]["kind"] == "build" && tb[0]["words"].as_str().unwrap().contains("could not find `clock`"), "{tb:?}");
    assert_eq!(p["over_local"]["checked"], "static+trial");
    // It ran on a copy at the tip with the live version written over it, and that copy is gone.
    let (wt, target, peb) = seen.borrow()[0].clone();
    assert!(wt.starts_with(r.join(".evani").join("tmp").join("commons-trial")) && !wt.exists(), "{}", wt.display());
    assert_eq!((target, peb.contains('9')), (r.join(".evani").join("target"), true), "the copy is the tip's");
    assert!(!git(&r, &["worktree", "list"]).contains("commons-trial"));
    // A passing trial adds nothing.
    let p = trial(&clean);
    assert_eq!((p["over_local"]["trial"]["passed"].as_bool(), breaks(&p)), (Some(true), vec![]), "{p}");
    assert!(p["over_local"]["words"].as_str().unwrap().contains("passed"));
    // --trial goes with --explain only.
    let (o, _) = fold_package(&PackageOpts { trial: true, ..PackageOpts::new(r.clone(), clean.clone()) }, &|_: &Path| 0);
    assert_eq!(o.code(), Some("bad-arguments"));
    // The owner's checkout is as it was.
    assert_eq!((git(&r, &["rev-parse", "main"]), git(&r, &["status", "--porcelain"])), (tip, status));
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn a_side_copy_is_its_own_target_and_the_main_checkout_is_untouched() {
    if !git_ok() {
        return;
    }
    let (r, base) = engine("side");
    let clean = live(&r, &base, "live-clean", "rocks-pebbles@photoreal", &[(PEBBLES, "pub fn pebbles() -> u32 {\n    8\n}\n")]);
    let side = r.join(".evani").join("side");
    git(&r, &["worktree", "add", "-q", "-b", "side", &side.to_string_lossy(), "main"]);
    let main_tip = git(&r, &["rev-parse", "main"]);
    let main_files: Vec<String> = [PEBBLES, LIBRARY, "catalog/procedural/commons.json", "DECISIONS.md"].iter().map(|f| read(&r, f)).collect();
    // The explain answer names the checkout it weighed.
    let p = explain(&side, &clean);
    assert!(p["checkout"].as_str().is_some_and(|s| s.ends_with(".evani/side")), "{p}");
    assert_eq!(p["main"], "side");
    // --over-local --shared aimed at the side copy: its branch and files move, the main checkout's never.
    let o = PackageOpts { over_local: true, shared: true, when: Some("2026-11-25T00:00:00Z".into()), ..PackageOpts::new(side.clone(), clean.clone()) };
    let (done, _) = fold_package(&o, &|_: &Path| 0);
    assert!(matches!(done, Outcome::Done(_)), "{done:?}");
    assert_eq!(done.proof().unwrap()["main"], "side");
    assert_eq!((git(&r, &["rev-parse", "main"]), read(&side, PEBBLES)), (main_tip.clone(), "pub fn pebbles() -> u32 {\n    8\n}\n".to_string()));
    assert_ne!(git(&r, &["rev-parse", "side"]), main_tip);
    let now: Vec<String> = [PEBBLES, LIBRARY, "catalog/procedural/commons.json", "DECISIONS.md"].iter().map(|f| read(&r, f)).collect();
    assert_eq!(now, main_files, "the main checkout's files are untouched");
    assert_eq!(git(&r, &["status", "--porcelain"]), "");
    for p in [crate::commons_fold::LOCK, crate::commons_fold::FOLD_WORKTREE] {
        assert!(!r.join(p).exists() && !side.join(p).exists(), "{p}");
    }
    // A branch another checkout has is never moved from a side copy.
    let (o, _) = fold_package(&PackageOpts { over_local: true, shared: true, main: Some("main".into()), ..PackageOpts::new(side.clone(), clean.clone()) }, &|_: &Path| 0);
    assert_eq!(o.code(), Some("bad-arguments"), "{o:?}");
    assert_eq!(git(&r, &["rev-parse", "main"]), main_tip);
    let _ = git(&r, &["worktree", "remove", "--force", &side.to_string_lossy()]);
    let _ = std::fs::remove_dir_all(&r);
}

fn keep(r: &Path, block: &str, pkg: Option<&Path>, files: &[&str]) -> Outcome {
    let o = KeepOpts {
        root: r.to_path_buf(),
        block: block.to_string(),
        package: pkg.map(Path::to_path_buf),
        over: pkg.is_none().then(|| "aaaaaaaaaaaa".to_string()),
        reason: "taking live over this copy would break the voxel clouds".into(),
        files: files.iter().map(|f| f.to_string()).collect(),
        main: None,
        check: true,
        when: Some("2026-11-25T12:00:00Z".into()),
    };
    keep_local(&o, &|_: &Path| 0).0
}

#[test]
fn a_kept_copy_is_a_local_version_composites_use_and_is_never_sent() {
    if !git_ok() {
        return;
    }
    let (r, base) = engine("keep");
    let other = live(&r, &base, "live-other", "sky-clouds@photoreal", &[(CLOUDS, "// clouds\npub fn cumulus() -> u32 {\n    2\n}\n")]);
    let before = git(&r, &["rev-parse", "main"]);
    let live_v = verify(&other).unwrap().hash12();
    // Keep this PC's clouds over live.
    let done = keep(&r, "sky-clouds@photoreal", Some(&other), &[]);
    assert!(matches!(done, Outcome::Done(_)), "{done:?}");
    let p = done.proof().unwrap().clone();
    let v = p["version_id"].as_str().unwrap().to_string();
    assert!(v.len() == 12 && v.bytes().all(|b| b.is_ascii_hexdigit()), "{v}");
    assert_eq!((p["commit"].as_str(), p["kept_local"].as_bool(), p["over_live"].as_str(), p["files"][0]["path"].as_str()), (Some(before.as_str()), Some(true), Some(live_v.as_str()), Some(CLOUDS)), "{p}");
    assert!(p["reason"].as_str().unwrap().contains("voxel"));
    let after = git(&r, &["rev-parse", "main"]);
    assert_eq!((git(&r, &["rev-parse", "main^"]), git(&r, &["diff", "--name-only", &before, &after])), (before.clone(), "DECISIONS.md\ncatalog/procedural/commons.json".to_string()), "only the record, never a block's files");
    assert!(git(&r, &["log", "-1", "--format=%s"]).starts_with(&format!("Keep local: sky-clouds@photoreal version {v} over live {live_v}")));
    // Twice is once: the same copy is the same version, nothing written.
    let again = keep(&r, "sky-clouds@photoreal", Some(&other), &[]);
    assert!(matches!(again, Outcome::Already(_)), "{again:?}");
    assert_eq!((again.proof().unwrap()["version_id"].as_str(), git(&r, &["rev-parse", "main"])), (Some(v.as_str()), after.clone()));
    // commons status: the block's row is the kept copy.
    let st = crate::commons_outcome::status(&r);
    let row = st.proof().unwrap()["blocks"].as_array().unwrap().iter().find(|b| b["block"] == "sky-clouds@photoreal").unwrap().clone();
    assert_eq!(
        (row["version"].as_str(), row["source"].as_str(), row["commit"].as_str(), row["round"].clone(), row["kept_local"].as_bool(), row["kept"]["over_live"].as_str()),
        (Some(v.as_str()), Some("kept-local"), Some(before.as_str()), Value::Null, Some(true), Some(live_v.as_str())),
        "{row}"
    );
    // A composite (the sky dome with the clouds as a part) links the kept version.
    let store: Value = serde_json::from_str(&read(&r, "catalog/procedural/commons.json")).unwrap();
    let mut stats = json!({ "linked": ["sky-clouds"], "left_out": [] });
    crate::commons_stats::with_versions(&mut stats, &store, None, "photoreal");
    assert_eq!(stats["linked"][0], json!({ "block": "sky-clouds", "key": "sky-clouds@photoreal", "version": v }));
    // Never packed or sent as a reviewed round.
    for bundle in [json!({ "v": 1, "round": "r_KEPT", "block": "sky-clouds@photoreal", "kept_local": true }), json!({ "v": 1, "round": "r_X", "block": "sky-clouds@photoreal", "version": v })] {
        let f = r.join(".evani").join("bundle.json");
        std::fs::write(&f, bundle.to_string()).unwrap();
        let (o, _) = crate::commons_pack::pack(&crate::commons_pack::PackOpts { root: r.clone(), bundle: f, out: None, dry_run: false, render_app: None, require_closeup: false });
        assert!(matches!(&o, Outcome::Refused { code: "kept-local", is_final: true, .. }), "{o:?}");
        assert!(o.words().unwrap().contains("never packed or sent"), "{o:?}");
    }
    let sent = r.join(".evani").join("kept-pkg");
    let _ = std::fs::remove_dir_all(&sent);
    for f in ["commons.json", "LICENSE", "params.json", "patch.diff", &format!("code/base/{CLOUDS}")] {
        put(&sent, f, &read(&other, f));
    }
    let mut m: Value = serde_json::from_str(&read(&sent, "commons.json")).unwrap();
    m["kept_local"] = json!(true);
    m["content_hash"] = json!("");
    std::fs::write(sent.join("commons.json"), serde_json::to_string_pretty(&m).unwrap()).unwrap();
    m["content_hash"] = json!(content_hash(&sent).unwrap());
    std::fs::write(sent.join("commons.json"), serde_json::to_string_pretty(&m).unwrap()).unwrap();
    let e = crate::commons_trust::submission_checked(&r, &sent, &[]).unwrap_err();
    assert!(e.starts_with("commons submission refused") && e.contains("kept"), "{e}");
    assert!(is_kept(&r, "sky-clouds@photoreal", &v).is_some() && is_kept(&r, "sky-clouds@photoreal", "bbbbbbbbbbbb").is_none());
    // A changed copy is a new version; the record it sat on stays whole.
    commit(&r, &[(CLOUDS, "// clouds, kept\npub fn cumulus() -> u32 {\n    1 + voxel()\n}\npub fn voxel() -> u32 {\n    8\n}\n")], "local clouds work");
    let third = keep(&r, "sky-clouds@photoreal", Some(&other), &[]);
    assert!(matches!(third, Outcome::Done(_)), "{third:?}");
    assert_ne!(third.proof().unwrap()["version_id"].as_str(), Some(v.as_str()));
    // Uncommitted changes in a kept file: refused, nothing written.
    put(&r, CLOUDS, "// unsaved\n");
    let tip = git(&r, &["rev-parse", "main"]);
    let o = keep(&r, "sky-clouds@photoreal", Some(&other), &[]);
    assert!(matches!(&o, Outcome::Refused { code: "local-uncommitted", .. }), "{o:?}");
    assert_eq!(git(&r, &["rev-parse", "main"]), tip);
    git(&r, &["checkout", "-q", "--", CLOUDS]);
    let _ = std::fs::remove_dir_all(&r);
}

#[test]
fn keep_local_takes_a_short_id_and_records_the_long_one() {
    if !git_ok() {
        return;
    }
    let (r, _) = engine("keep-ids");
    let done = keep(&r, "material-snow-fresh-powder@photoreal", None, &["crates/evani-procedural-lib/src/snow.rs"]);
    assert!(matches!(done, Outcome::Done(_)), "{done:?}");
    let p = done.proof().unwrap();
    assert_eq!((p["block"].as_str(), p["block_id"]["aliased"].as_bool(), p["over_live"].as_str()), (Some("material-land-snow-ice-ground-snow-fresh-powder@photoreal"), Some(true), Some("aaaaaaaaaaaa")), "{p}");
    let store: Value = serde_json::from_str(&read(&r, "catalog/procedural/commons.json")).unwrap();
    assert!(store["local"]["material-land-snow-ice-ground-snow-fresh-powder@photoreal"]["kept_local"] == json!(true) && store["local"].get("material-snow-fresh-powder@photoreal").is_none(), "{store}");
    // The long name again is the same block: already.
    assert!(matches!(keep(&r, "material-land-snow-ice-ground-snow-fresh-powder@photoreal", None, &["crates/evani-procedural-lib/src/snow.rs"]), Outcome::Already(_)));
    // Its arguments.
    let args = |a: &[&str]| -> Vec<String> { a.iter().map(|s| s.to_string()).collect() };
    assert_eq!(run(&r, &args(&["sky-clouds@photoreal", "--over", "x", "--reason", "y", "--bogus"])).0.code(), Some("unknown-flag"));
    assert_eq!(run(&r, &args(&["sky-clouds@photoreal", "--over", "x"])).0.code(), Some("bad-arguments"), "a reason is needed");
    assert_eq!(run(&r, &args(&["sky-clouds", "--over", "x", "--reason", "y"])).0.code(), Some("bad-arguments"), "a block has a style");
    assert_eq!(crate::commons_fold::run(&r, &args(&["--package", "p", "--over-locl"])).0.code(), Some("unknown-flag"), "a typo is never a plain adopt");
    let _ = std::fs::remove_dir_all(&r);
}
