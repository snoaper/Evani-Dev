//! The generator registry (docs/COMMONS_REGISTRY.md): `cargo test -p evani-xtask registry`.
//! No generator is built here; the oak's own run is crates/evani-procedural-lib's
//! registry_tests (with only its feature).

use super::*;
use serde_json::{Value, json};

const LIB: &str = include_str!("../../../catalog/procedural/library.json");
const BLOCKS: &str = include_str!("../../../catalog/procedural/blocks.json");

fn lib() -> Value {
    serde_json::from_str(LIB).unwrap()
}
fn blocks() -> Value {
    serde_json::from_str(BLOCKS).unwrap()
}
fn oak() -> Value {
    let (l, b) = (lib(), blocks());
    let (c, a) = entry(&l, "trees-oak-trees").unwrap();
    manifest_of("trees-oak-trees", c, a, &b)
}
fn act() -> Act<'static> {
    Act { at: "2026-11-22 12:00 UTC", by: "test", why: "" }
}
fn obj(v: Value) -> serde_json::Map<String, Value> {
    v.as_object().unwrap().clone()
}

#[test]
fn every_catalogue_entry_reads_as_a_valid_manifest_and_only_the_oak_is_registered() {
    let (l, b) = (lib(), blocks());
    let all = entries(&l);
    // The catalogue's own count (378, then a voxel block each round adds).
    assert_eq!(Some(all.len() as u64), l["count"].as_u64());
    let mut registered = Vec::new();
    for (k, c, a) in &all {
        let m = manifest_of(k, c, a, &b);
        let p = manifest_problems(&m);
        assert!(p.is_empty(), "{k}: {p:?}");
        if m["registered"] == true {
            registered.push(k.clone());
        } else {
            // Defaults, documented: the status's version, the schema in code, the tiers' quality profiles.
            assert_eq!(m["version_source"], "status");
            assert_eq!(m["version"], implied_version(a["status"].as_str().unwrap()));
            assert_eq!(m["schema"], "in-code");
            assert_eq!(m["quality"], default_quality());
            assert_eq!(m["compat"]["api"], API);
        }
    }
    assert_eq!(registered, ["trees-oak-trees"]);
    let m = oak();
    assert_eq!((m["version"].as_str(), m["schema"].as_str()), (Some("1.0.0"), Some("snapshot")));
    assert_eq!(m["schema_sha256"].as_str().map(str::len), Some(64));
    assert_eq!(m["dependencies"]["blocks"].as_array().unwrap().len(), 2, "its links come from blocks.json");
    assert_eq!(m["validation"]["triangle_budget"], 100_000);
}

#[test]
fn the_registry_block_is_metadata_so_existing_entries_and_folded_packs_are_unchanged() {
    // Every field an existing reader uses is as it was: only the oak gained `generator`.
    let l = lib();
    for (k, _, a) in entries(&l) {
        let keys: Vec<&str> = a.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys.contains(&"generator"), k == "trees-oak-trees", "{k}");
        for f in ["id", "name", "feature", "param_prefix", "source", "status", "path", "styles"] {
            assert!(keys.contains(&f), "{k}: {f}");
        }
    }
    // A folded round's library-entry comparison leaves the block out, as it does the review record.
    assert!(crate::commons::LIBRARY_RECORD_FIELDS.contains(&"generator"));
    let (_, a) = entry(&l, "trees-oak-trees").unwrap();
    let mut without = a.clone();
    without.as_object_mut().unwrap().remove("generator");
    let strip = |v: &Value| {
        let mut v = v.clone();
        for f in crate::commons::LIBRARY_RECORD_FIELDS {
            v.as_object_mut().unwrap().remove(*f);
        }
        v
    };
    assert_eq!(strip(a), strip(&without));
}

#[test]
fn bad_settings_are_refused_before_anything_runs() {
    let m = oak();
    let ok = configure(&m, &obj(json!({ "height": 40, "seed": 9999, "grove": 1 }))).unwrap();
    assert_eq!((ok["height"].as_f64(), ok["spread"].as_f64()), (Some(40.0), Some(1.25)), "a limit itself is in; the rest are defaults");
    assert!(configure(&m, &obj(json!({ "leaves": 0.2 }))).is_ok(), "a lower limit stored as f32 is in");
    for (given, why) in [
        (json!({ "height": 40.5 }), "outside its limits"),
        (json!({ "height": 1.9 }), "outside its limits"),
        (json!({ "seed": 10000 }), "outside"),
        (json!({ "grove": 1.5 }), "whole number"),
        (json!({ "height": "tall" }), "a number is needed"),
        (json!({ "color": [0.1, 1.5, 0.1] }), "0..1"),
        (json!({ "color": 0.5 }), "a colour"),
        (json!({ "trunk": 1 }), "no such setting"),
        // Inside every limit, but together over the triangle budget: the constraint refuses it.
        (json!({ "grove": 2, "leaves": 1.4 }), "breaks a constraint"),
        (json!({ "branches": 10, "leaves": 1.4 }), "breaks a constraint"),
    ] {
        let e = configure(&m, &obj(given.clone())).unwrap_err();
        assert!(e.iter().any(|x| x.contains(why)), "{given}: {e:?}");
    }
    // A generator whose schema is only in code says how to read it.
    let (l, b) = (lib(), blocks());
    let (c, a) = entry(&l, "trees-pine-trees").unwrap();
    assert!(configure(&manifest_of("trees-pine-trees", c, a, &b), &obj(json!({}))).unwrap_err()[0].contains("discover --asset trees-pine-trees --live"));
}

#[test]
fn a_bad_manifest_names_each_problem() {
    let mut m = oak();
    m["version"] = json!("1.0");
    m["params"][1]["default"] = json!(99.0);
    m["params"][2]["name"] = json!("Spread");
    m["params"][7]["default"] = json!([0.1, 2.0, 0.1]);
    m["quality"]["ultra"] = json!({ "density": 3 });
    m["compat"]["api"] = json!("evani-procedural/9");
    m["constraints"] = json!([{ "expr": "trunk * 2 <= 3", "why": "x" }, { "expr": "grove >= 2", "why": "defaults break it" }, { "expr": "grove 3" }]);
    m["dependencies"]["requires"] = json!({ "Bad Id": "*", "material:bark.oak": "two" });
    let p = manifest_problems(&m).join("\n");
    for want in ["not major.minor.patch", "default 99 is outside", "a name is [a-z]", "three linear values", "`ultra` is no profile", "compat.api", "`trunk` is no setting", "its defaults break a constraint", "no comparison", "no block id", "not a version range"] {
        assert!(p.contains(want), "{want}:\n{p}");
    }
    let mut m = oak();
    m["params"].as_array_mut().unwrap().remove(0);
    assert!(manifest_problems(&m).iter().any(|x| x.contains("first setting is the registry's seed")));
}

#[test]
fn semver_ranges() {
    let v = |s| semver(s).unwrap();
    assert!(semver("1.2").is_none() && semver("01.2.3").is_none() && semver("1.2.3-beta").is_none());
    for (ver, req, ok) in [("1.4.0", "^1.2.3", true), ("2.0.0", "^1.2.3", false), ("0.2.9", "^0.2.3", true), ("0.3.0", "^0.2.3", false), ("1.2.9", "~1.2.3", true), ("1.3.0", "~1.2.3", false), ("1.0.0", ">=1.0.0, <2.0.0", true), ("2.0.0", ">=1.0.0, <2.0.0", false), ("3.1.4", "*", true), ("1.2.3", "=1.2.3", true), ("1.4.0", "1.2.3", true)] {
        assert_eq!(satisfies(v(ver), req), Ok(ok), "{ver} {req}");
    }
    assert!(satisfies(v("1.0.0"), "about one").is_err());
}

fn node(version: Option<&str>, needs: &[(&str, &str)]) -> Node {
    Node { version: version.and_then(semver), compat_engine: Some(">=0.1.0".into()), api: Some(API.into()), needs: needs.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() }
}

#[test]
fn dependency_cycles_are_found_with_their_path_and_the_catalogue_has_none() {
    let mut g = BTreeMap::new();
    g.insert("a".to_string(), node(Some("1.0.0"), &[("b", "*")]));
    g.insert("b".to_string(), node(Some("1.0.0"), &[("c", "*")]));
    g.insert("c".to_string(), node(Some("1.0.0"), &[("a", "*")]));
    let c = cycle(&g).unwrap();
    assert_eq!(c.first(), c.last());
    assert!(["a", "b", "c"].iter().all(|x| c.iter().any(|y| y == x)), "{c:?}");
    assert!(closure(&g, "a").is_err());
    g.get_mut("c").unwrap().needs.clear();
    assert_eq!(cycle(&g), None);
    assert_eq!(closure(&g, "a").unwrap(), ["c", "b", "a"], "dependencies first");
    let real = graph(&lib(), &blocks());
    assert_eq!(cycle(&real), None);
    let order = closure(&real, "water-rivers").unwrap();
    assert_eq!(order.last().map(String::as_str), Some("water-rivers"));
    assert!(order.iter().position(|x| x == "trees-oak-trees") < order.iter().position(|x| x == "water-rivers"));
    let engine = semver(env!("CARGO_PKG_VERSION")).unwrap();
    assert!(conflicts(&real, None, engine).is_empty(), "{:?}", conflicts(&real, None, engine));
}

#[test]
fn version_incompatibilities_are_found() {
    let e = Semver(0, 1, 0);
    let mut g = BTreeMap::new();
    g.insert("trees-oak-trees".to_string(), node(Some("1.4.0"), &[]));
    g.insert("water-rivers".to_string(), node(Some("1.0.0"), &[("trees-oak-trees", "^2.0.0")]));
    assert!(conflicts(&g, None, e).iter().any(|c| c.contains("needs trees-oak-trees ^2.0.0, but trees-oak-trees is 1.4.0")));
    g.get_mut("water-rivers").unwrap().needs = vec![("trees-oak-trees".into(), "^1.2.0".into())];
    assert!(conflicts(&g, None, e).is_empty());
    // Two dependants that no one version can satisfy.
    g.insert("terrain-rolling-hills".to_string(), node(Some("1.0.0"), &[("trees-oak-trees", "<1.1.0")]));
    let c = conflicts(&g, None, e);
    assert!(c.iter().any(|x| x.contains("no version of trees-oak-trees meets both")), "{c:?}");
    // A range on a block with no version, an engine too old, another interface.
    let mut g = BTreeMap::new();
    g.insert("material:bark.oak".to_string(), node(None, &[]));
    let mut t = node(Some("1.0.0"), &[("material:bark.oak", "^1.0.0")]);
    t.compat_engine = Some(">=0.2.0".into());
    t.api = Some("evani-procedural/2".into());
    g.insert("trees-oak-trees".to_string(), t);
    let c = conflicts(&g, None, e).join("\n");
    assert!(c.contains("has no version") && c.contains("needs engine >=0.2.0") && c.contains("generator interface evani-procedural/2"), "{c}");
}

fn new(id: &str, parent: Option<&str>) -> NewVersion {
    NewVersion { id: id.into(), parent: parent.map(str::to_string), generator_version: "1.0.0".into(), content_hash: Some(format!("sha256:{id}")), engine_commit: None, schema_sha256: None }
}
fn check(passed: bool, n: u32) -> RecordRef {
    RecordRef { file: format!(".evani/commons/registry/x/validation-{n}.json"), sha256: "ab".repeat(32), passed, at: "t".into() }
}
const ITEM: &str = "trees-oak-trees@photoreal";
fn state(s: &Value, id: &str) -> String {
    version(s, ITEM, id).unwrap()["state"].as_str().unwrap().to_string()
}

#[test]
fn a_failed_candidate_leaves_the_published_version_safe_and_rollback_works() {
    let mut s = json!({ "format": "evani-commons-adopted/1", "adopted": {} });
    // v1: draft → candidate (packed) → a failed check keeps it a candidate → a passing one validates it → published.
    add(&mut s, ITEM, &new("aaaaaaaaaaa1", None), &act()).unwrap();
    assert_eq!(state(&s, "aaaaaaaaaaa1"), "candidate");
    assert!(promote(&mut s, ITEM, "aaaaaaaaaaa1", "validated", &act()).is_err(), "no passing check yet");
    assert_eq!(record_check(&mut s, ITEM, "aaaaaaaaaaa1", &check(false, 1), &act()).unwrap(), "candidate");
    assert!(promote(&mut s, ITEM, "aaaaaaaaaaa1", "published", &act()).is_err(), "only a validated version publishes");
    assert_eq!(record_check(&mut s, ITEM, "aaaaaaaaaaa1", &check(true, 2), &act()).unwrap(), "validated");
    promote(&mut s, ITEM, "aaaaaaaaaaa1", "published", &act()).unwrap();
    assert_eq!(current(&s, ITEM).as_deref(), Some("aaaaaaaaaaa1"));
    let published = s.clone();

    // v2 on v1 fails its check: v1 stays published and current, untouched.
    add(&mut s, ITEM, &new("bbbbbbbbbbb2", Some("aaaaaaaaaaa1")), &act()).unwrap();
    assert_eq!(record_check(&mut s, ITEM, "bbbbbbbbbbb2", &check(false, 1), &act()).unwrap(), "candidate");
    assert!(promote(&mut s, ITEM, "bbbbbbbbbbb2", "published", &act()).is_err());
    assert_eq!(current(&s, ITEM).as_deref(), Some("aaaaaaaaaaa1"));
    assert_eq!(version(&s, ITEM, "aaaaaaaaaaa1"), version(&published, ITEM, "aaaaaaaaaaa1"), "the published version's record is not changed at all");
    // Nothing replaces the current version by itself: a passing check only validates v2.
    assert_eq!(record_check(&mut s, ITEM, "bbbbbbbbbbb2", &check(true, 2), &act()).unwrap(), "validated");
    assert_eq!(current(&s, ITEM).as_deref(), Some("aaaaaaaaaaa1"));
    // A failing re-check of the published version never unpublishes it; it is flagged.
    assert_eq!(record_check(&mut s, ITEM, "aaaaaaaaaaa1", &check(false, 3), &act()).unwrap(), "published");
    assert_eq!(current(&s, ITEM).as_deref(), Some("aaaaaaaaaaa1"));
    assert!(version(&s, ITEM, "aaaaaaaaaaa1").unwrap()["recheck_failed"].is_string());
    // A visual evaluation (an AI estimate) never validates anything.
    add(&mut s, ITEM, &new("ccccccccccc3", Some("aaaaaaaaaaa1")), &act()).unwrap();
    record_visual(&mut s, ITEM, "ccccccccccc3", "v.json", &"cd".repeat(32)).unwrap();
    assert_eq!(state(&s, "ccccccccccc3"), "candidate");

    // The explicit publish of v2 moves the pointer; v1 stays published in the history.
    promote(&mut s, ITEM, "bbbbbbbbbbb2", "published", &act()).unwrap();
    assert_eq!((current(&s, ITEM).as_deref(), state(&s, "aaaaaaaaaaa1").as_str()), (Some("bbbbbbbbbbb2"), "published"));
    // A stale version built on v1 can't replace v2, even once validated.
    record_check(&mut s, ITEM, "ccccccccccc3", &check(true, 1), &act()).unwrap();
    let e = promote(&mut s, ITEM, "ccccccccccc3", "published", &act()).unwrap_err();
    assert!(e.contains("only replaces the one it was built on"), "{e}");
    assert!(promote(&mut s, ITEM, "bbbbbbbbbbb2", "deprecated", &act()).unwrap_err().contains("roll it back first"));

    // Rollback: v2 deprecated, v1 current again; then nothing earlier is left.
    assert_eq!(rollback(&mut s, ITEM, &act(), false).unwrap(), ("bbbbbbbbbbb2".to_string(), Some("aaaaaaaaaaa1".to_string())));
    assert_eq!((state(&s, "bbbbbbbbbbb2").as_str(), current(&s, ITEM).as_deref()), ("deprecated", Some("aaaaaaaaaaa1")));
    assert!(rollback(&mut s, ITEM, &act(), false).unwrap_err().contains("no earlier published version"));
    assert_eq!(rollback(&mut s, ITEM, &act(), true).unwrap().1, None, "--to-engine: back to the engine's own code");
    // Lineage is checked on the way in.
    assert!(add(&mut s, ITEM, &new("ddddddddddd4", Some("nope")), &act()).is_err());
    assert!(add(&mut s, ITEM, &new("aaaaaaaaaaa1", None), &act()).is_err(), "a version id is never reused");
    assert!(promote(&mut s, "bad item", "x", "published", &act()).is_err());
}

#[test]
fn an_import_publishes_with_its_lineage_and_a_rollback_puts_the_files_back() {
    let root = std::env::temp_dir().join(format!("evani-registry-restore-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let f = "crates/evani-procedural-lib/src/oak.rs";
    std::fs::create_dir_all(root.join("crates/evani-procedural-lib/src")).unwrap();
    let mut s = json!({ "format": "evani-commons-adopted/1", "adopted": {} });
    let sha = crate::commons::sha_hex;
    // Two imports: v1 over the engine's code, v2 (based on v1) over v1's.
    let (e0, a1, a2) = (b"engine".to_vec(), b"v1".to_vec(), b"v2".to_vec());
    for (id, based, before, after) in [("aaaaaaaaaaa1", None, &e0, &a1), ("bbbbbbbbbbb2", Some("aaaaaaaaaaa1"), &a1, &a2)] {
        let dir = crate::commons_registry_cli::record_dir(&root, ITEM, id).join("before");
        std::fs::create_dir_all(dir.join("crates/evani-procedural-lib/src")).unwrap();
        std::fs::write(dir.join(f), before).unwrap();
        std::fs::write(root.join(f), after).unwrap();
        let im = Imported { item: ITEM, id, based_on: based, generator_version: "1.0.0", content_hash: "sha256:x", engine_commit: None, adopted: json!({ "version_id": id }), files: vec![json!({ "path": f, "before_sha256": sha(before), "after_sha256": sha(after) })] };
        record_import(&mut s, &im, &act()).unwrap();
        s["adopted"][ITEM] = json!({ "version_id": id });
    }
    assert_eq!(version(&s, ITEM, "bbbbbbbbbbb2").unwrap()["parent"], "aaaaaaaaaaa1");
    assert_eq!(current(&s, ITEM).as_deref(), Some("bbbbbbbbbbb2"));
    // A file changed since the import: nothing is put back, nothing is recorded.
    std::fs::write(root.join(f), b"edited").unwrap();
    let before = s.clone();
    assert!(crate::commons_registry_cli::rollback_item(&root, &mut s, ITEM, &act(), true, false).unwrap_err().contains("changed since"));
    assert_eq!((s.clone(), std::fs::read(root.join(f)).unwrap()), (before, b"edited".to_vec()));
    // As imported: v2's files go back to v1's, the pointer and the adoption record follow.
    std::fs::write(root.join(f), &a2).unwrap();
    let (from, to, files) = crate::commons_registry_cli::rollback_item(&root, &mut s, ITEM, &act(), true, false).unwrap();
    assert_eq!((from.as_str(), to.as_deref(), files.len()), ("bbbbbbbbbbb2", Some("aaaaaaaaaaa1"), 1));
    assert_eq!(std::fs::read(root.join(f)).unwrap(), a1);
    assert_eq!(s["adopted"][ITEM]["version_id"], "aaaaaaaaaaa1");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn models_come_from_evani_apps_record_never_a_typed_name() {
    let rec = json!({ "src": "tab", "thread": "t-42", "spec": "opus", "model": "claude-opus-5-5" });
    assert_eq!(model_record_problem(&rec), None);
    assert!(model_record_problem(&json!("Claude Opus 5.5")).unwrap().contains("never a typed name"));
    assert!(model_record_problem(&json!({ "src": "helper", "thread": "t", "model": "m" })).is_some());
    assert!(model_record_problem(&json!({ "src": "tab", "model": "m" })).unwrap().contains("no helper thread"));
    let params = json!({ "seed": 1 });
    let p = provenance(&Provenance { item: ITEM, id: "aaaaaaaaaaa1", task: "round 3", params: &params, seed: Some(1), run_sha256: Some("ef"), reviewer: &rec, author: None, typed_reviewer: Some("gpt-6.1-sol"), at: "t" }).unwrap();
    assert_eq!(p["models"]["reviewer"]["model"], "claude-opus-5-5", "the record is kept");
    assert!(p["mismatch"].as_str().unwrap().contains("differs from Evani.App's record"));
    let typed = json!("opus");
    assert!(provenance(&Provenance { item: ITEM, id: "a", task: "t", params: &params, seed: None, run_sha256: None, reviewer: &typed, author: None, typed_reviewer: None, at: "t" }).is_err());
    // A visual evaluation is an estimate: views with camera, lighting and picture; scorers from the record; no verdict.
    let good = json!({ "format": VISUAL_FORMAT, "views": [{ "camera": { "yaw": 0 }, "lighting": { "sun": 58 }, "picture": { "sha256": "ab".repeat(32) } }], "render_settings": { "size": [1024, 683] }, "params": {}, "seed": 1, "scores": [{ "scorer": rec, "score": 3.5 }] });
    assert!(visual_problems(&good).is_empty(), "{:?}", visual_problems(&good));
    let mut bad = good.clone();
    bad["passed"] = json!(true);
    bad["scores"][0]["scorer"] = json!("Opus");
    let p = visual_problems(&bad).join("\n");
    assert!(p.contains("an estimate") && p.contains("never a typed name"), "{p}");
}

fn run_line(degenerate: u64, reproduced: bool) -> Value {
    let fp = json!({ "module": false, "triangles": 100, "vertices": 80, "area": 10.0, "centroid": [0.0, 1.0, 0.0], "bounds": [[-1.0, 0.0, -1.0], [1.0, 2.0, 1.0]],
        "parts": [{ "triangles": 100, "vertices": 80, "material": "", "surfaced": true, "uvs": 80, "area": 10.0, "bounds": [[-1.0, 0.0, -1.0], [1.0, 2.0, 1.0]] }] });
    json!({ "configured": true, "api": API, "values": { "seed": 1 }, "seed": 1, "style": "WK24", "fallback": false, "density": 1.0, "repeats": 2, "reproduced": reproduced, "differences": [], "generation_ms": 3.0,
        "objective": { "module": false, "parts": 1, "triangles": 100, "vertices": 80, "bad_indices": 0, "non_finite": 0, "degenerate": degenerate, "bad_normals": 0, "uv_mismatched_parts": 0, "uv_non_finite": 0, "surfaced_parts": 1, "glb_ok": true, "below_ground": false, "mesh_bytes": 2240 },
        "fingerprint": fp, "tolerance": { "name": TOLERANCE } })
}

#[test]
fn the_validation_record_holds_every_objective_check_and_reproduction_is_structural() {
    let m = oak();
    let r = validation_record(ITEM, "aaaaaaaaaaa1", &m, &run_line(5, true), &json!({ "passed": true }), "high", "t");
    assert_eq!(r["passed"], true, "{}", r["failed"]);
    for k in ["compile", "schema", "topology", "degenerate_triangles", "normals", "uvs", "ground", "triangle_budget", "rendering", "determinism"] {
        assert!(r["checks"][k]["passed"].is_boolean(), "{k}");
    }
    assert_eq!(r["measures"]["peak_memory"]["bytes"], 2240);
    let r = validation_record(ITEM, "x", &m, &run_line(50, false), &json!({ "passed": true }), "high", "t");
    assert_eq!(r["failed"], json!(["degenerate_triangles", "determinism"]));
    // Reproduction: the same structure within the tolerance, never exact bytes.
    let a = run_line(0, true)["fingerprint"].clone();
    let mut b = a.clone();
    b["area"] = json!(10.000_000_5);
    b["centroid"][1] = json!(1.000_000_1);
    assert!(fingerprint_differences(&a, &b).is_empty());
    b["parts"][0]["triangles"] = json!(99);
    assert!(fingerprint_differences(&a, &b)[0].contains("triangles"));
    let mut c = a.clone();
    c["bounds"][1][1] = json!(2.1);
    assert!(!fingerprint_differences(&a, &c).is_empty());
}
