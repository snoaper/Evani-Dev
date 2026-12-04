//! `commons recipe apply|check` on throwaway engines (docs/EVANI_COMMONS.md "Pinned recipes").

use super::*;
use crate::commons_outcome::Outcome;
use std::path::{Path, PathBuf};

const H_FOG: &str = "aaaaaaaaaa01";
const H_DOME: &str = "aaaaaaaaaa02";
const H_PEB: &str = "aaaaaaaaaa03";
const H_LOAM: &str = "aaaaaaaaaa04";
const H_GRASS: &str = "aaaaaaaaaa05";
const H_FLAT: &str = "aaaaaaaaaa06";
const H_ROCK: &str = "aaaaaaaaaa07";
const SPEC: &str = "5555555555555555555555555555555555555555555555555555555555555555";

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("evani-recipe-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn rec(h: &str) -> serde_json::Value {
    serde_json::json!({ "version": h, "content_hash": format!("sha256:{h}{}", "0".repeat(52)), "source": "fold", "round": null })
}

/// A small engine: five library blocks, a catalogue material, a composite, a mechanic and the game `demo`.
fn engine(name: &str) -> PathBuf {
    let r = tmp(name);
    put(&r, "catalog/procedural/library.json", r#"{"categories":[
        {"id":"sky","assets":[{"feature":"sky-distance-fog","name":"Distance fog"},{"feature":"sky-dynamic-sky-dome","name":"Sky dome"}]},
        {"id":"rocks","assets":[{"feature":"rocks-pebbles","name":"Pebbles"},{"feature":"rocks-medium-rocks","name":"Medium rocks"}]},
        {"id":"vegetation","assets":[{"feature":"vegetation-short-grass","name":"Short grass"}]},
        {"id":"terrain","assets":[{"feature":"terrain-flat-terrain","name":"Flat terrain"}]}]}"#);
    put(&r, "catalog/procedural/blocks.json", r#"{"landscapes":{"terrain-flat-terrain":{}},"planned":{"turf":{"name":"Turf"}},"needs":{
        "terrain-flat-terrain":[{"block":"planned:turf","kind":"base","params":{"join":"merge"}},{"block":"sky-dynamic-sky-dome","kind":"base","params":{"join":"part"}}],
        "planned:turf":[{"block":"vegetation-short-grass","kind":"scatter"},{"block":"material:ground.soil.loam","kind":"base","params":{"join":"surface"}}]}}"#);
    put(&r, "catalog/materials/materials.json", r#"{"rows":[{"id":"ground.soil.loam","name":"Soil, dark loam","category":"land","subcategory":"soil","recipe":"ground"}]}"#);
    put(&r, "crates/evani-procedural-lib/Cargo.toml", "[package]\nname = \"evani-procedural-lib\"\n[features]\ndefault = []\ncompose = []\nrealism = []\nmaterial-soil-dark-loam = [\"realism\"]\nmix-turf = [\"material-soil-dark-loam\", \"vegetation-short-grass\", \"compose\"]\nsky = [\"sky-distance-fog\", \"sky-dynamic-sky-dome\"]\ncat-sky = []\nsky-distance-fog = [\"cat-sky\"]\nsky-dynamic-sky-dome = [\"cat-sky\"]\nrocks-pebbles = []\nrocks-medium-rocks = []\nvegetation-short-grass = []\nterrain-flat-terrain = []\n");
    let mut local = serde_json::Map::new();
    for (id, h) in [("sky-distance-fog@photoreal", H_FOG), ("sky-dynamic-sky-dome@photoreal", H_DOME), ("rocks-pebbles@photoreal", H_PEB), ("material-land-soil-soil-dark-loam@photoreal", H_LOAM), ("vegetation-short-grass@photoreal", H_GRASS), ("terrain-flat-terrain@photoreal", H_FLAT), ("rocks-medium-rocks@photoreal", H_ROCK)] {
        local.insert(id.into(), rec(h));
    }
    put(&r, "catalog/procedural/commons.json", &serde_json::to_string_pretty(&serde_json::json!({ "format": "evani-commons-adopted/1", "local": local, "adopted": {} })).unwrap());
    put(&r, "catalog/mechanics/mechanics.json", r#"{"format":"evani-mechanics/1","mechanics":[{"id":"explore","name":"Explore","group":"On foot","stage":1}]}"#);
    put(&r, "crates/evani-mechanics/Cargo.toml", "[package]\nname = \"evani-mechanics\"\n[features]\ndefault = []\nexplore = []\n");
    put(&r, "crates/evani-mechanics/src/explore.rs", "// the starter\n");
    put(&r, "tools/evani-commons-tab/mechdata.js", &format!("window.ASMECH = {{\"version\":1,\"mechanics\":[{{\"id\":\"explore\",\"spec_sha256\":\"{SPEC}\"}}]}};\n"));
    put(&r, "apps/demo/evani.toml", "name = \"demo\"\nkit = \"demo\"\nlook = \"photoreal\"\neffects = []\n\n[modules]\nphysics = \"none\"\nlive = true\n# the blocks\n\n[playground]\nfree_roam = true\n");
    put(&r, "apps/demo/Cargo.toml", "[package]\nname = \"evani-demo\"\n\n[features]\ndefault = [\n    \"live\",\n]\nprocedural = [\"dep:evani-procedural-lib\"]\nlive = [\"dep:evani-live\"]\n\n[dependencies]\nevani-kit-demo.workspace = true\nevani-look-photoreal.workspace = true\nevani-procedural-lib = { workspace = true, optional = true }\n");
    put(&r, "kits/evani-kit-demo/Cargo.toml", "[package]\nname = \"evani-kit-demo\"\n\n[dependencies]\nevani-core.workspace = true\n");
    r
}

fn recipe(root: &Path, blocks: &[(&str, &str, Option<&str>)]) -> PathBuf {
    let list: Vec<serde_json::Value> = blocks
        .iter()
        .map(|(id, kind, h)| {
            let approved = h.map(|h| serde_json::Value::String(format!("{id}#{h}"))).unwrap_or(serde_json::Value::Null);
            serde_json::json!({ "id": id, "name": id, "kind": kind, "category": "Test", "approved": approved, "engine": *kind == "mechanic" })
        })
        .collect();
    let p = root.join("apps/demo/.evani/recipes/current.json");
    put(root, "apps/demo/.evani/recipes/current.json", &serde_json::json!({ "format": "evani-recipe/1", "note": "", "name": "Island game", "saved_at": null, "updated_at": "2026-11-28T10:00:00Z", "blocks": list }).to_string());
    p
}

fn opts() -> ApplyOpts {
    ApplyOpts { now: "2026-11-28T12:00:00Z".into(), ..ApplyOpts::default() }
}

fn game(root: &Path) -> Target {
    target(root, Some("demo"), None).unwrap()
}

/// Every file apply may write, as bytes (to prove "nothing was written").
fn files(root: &Path) -> Vec<Option<Vec<u8>>> {
    ["apps/demo/evani.toml", "apps/demo/Cargo.toml", "kits/evani-kit-demo/Cargo.toml", "apps/demo/evani-commons.lock"].iter().map(|p| std::fs::read(root.join(p)).ok()).collect()
}

fn errors(root: &Path) -> Vec<String> {
    check_target(root, &game(root)).unwrap().into_iter().filter(|f| f.error).map(|f| f.what).collect()
}

fn code(o: &Outcome) -> &'static str {
    o.code().unwrap_or("ok")
}

const FIVE: [(&str, &str, Option<&str>); 5] = [
    ("sky-distance-fog@photoreal", "model", Some(H_FOG)),
    ("sky-dynamic-sky-dome@photoreal", "", Some(H_DOME)),
    ("rocks-pebbles@photoreal", "model", Some(H_PEB)),
    ("material-soil-dark-loam@photoreal", "material", Some(H_LOAM)),
    ("vegetation-short-grass@photoreal", "model", Some(H_GRASS)),
];

#[test]
fn a_five_block_recipe_applies_checks_clean_and_twice_is_already() {
    let r = engine("five");
    let p = recipe(&r, &FIVE);
    let o = apply(&r, &p, &game(&r), &opts());
    assert!(matches!(o, Outcome::Done(_)), "{o:?}");
    let toml = std::fs::read_to_string(r.join("apps/demo/evani.toml")).unwrap();
    assert!(toml.contains("procedural = [\"sky-distance-fog\", \"sky-dynamic-sky-dome\", \"rocks-pebbles\", \"material-soil-dark-loam\", \"vegetation-short-grass\"]"), "{toml}");
    assert!(toml.contains("# the blocks") && toml.contains("[playground]"), "the rest of the file is kept:\n{toml}");
    let cargo = std::fs::read_to_string(r.join("apps/demo/Cargo.toml")).unwrap();
    assert!(cargo.contains("procedural-material-soil-dark-loam = [\"procedural\", \"evani-procedural-lib/material-soil-dark-loam\"]"), "{cargo}");
    let m = evani_guide::manifest::Modules::parse(&toml).unwrap();
    assert_eq!(evani_guide::manifest::default_mismatch(&m.features(), &cargo), None, "default mirrors evani.toml:\n{cargo}");
    let lock = std::fs::read_to_string(r.join("apps/demo/evani-commons.lock")).unwrap();
    let l = rc::parse_lock(&lock).unwrap();
    assert!(rc::lock_shape(&l).is_empty());
    let ids: Vec<&str> = l.items.iter().map(|e| e["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["material-land-soil-soil-dark-loam@photoreal", "rocks-pebbles@photoreal", "sky-distance-fog@photoreal", "sky-dynamic-sky-dome@photoreal", "vegetation-short-grass@photoreal"], "sorted, the material under its one long name");
    let loam = &l.items[0];
    assert_eq!(loam["ref"], format!("material-land-soil-soil-dark-loam@photoreal#{H_LOAM}"));
    assert_eq!(loam["via"], "recipe");
    assert_eq!(loam["used_in"], serde_json::json!(["evani.toml"]));
    assert_eq!(loam["recipe"], "Island game");
    assert!(loam["content_hash"].as_str().unwrap().starts_with(&format!("sha256:{H_LOAM}")));
    assert_eq!(lock.lines().filter(|x| x.trim_start().starts_with("{\"id\"")).count(), 5, "one entry per line:\n{lock}");
    assert_eq!(errors(&r), Vec::<String>::new(), "check is clean after apply");
    // Twice is once: not one byte changes, even a day later.
    let before = files(&r);
    let o2 = apply(&r, &p, &game(&r), &ApplyOpts { now: "2026-11-29T12:00:00Z".into(), ..ApplyOpts::default() });
    assert!(matches!(o2, Outcome::Already(_)), "{o2:?}");
    assert_eq!(files(&r), before);
    // --dry-run on a fresh copy writes nothing.
    let r2 = engine("five-dry");
    let p2 = recipe(&r2, &FIVE);
    let before = files(&r2);
    let o3 = apply(&r2, &p2, &game(&r2), &ApplyOpts { dry_run: true, ..opts() });
    assert!(o3.proof().is_some_and(|p| p["would_write"].as_array().unwrap().len() == 3), "{o3:?}");
    assert_eq!(files(&r2), before);
}

#[test]
fn a_block_not_live_is_left_out_and_named_and_strict_refuses_it() {
    let r = engine("notlive");
    let p = recipe(&r, &[FIVE[0], ("rocks-pebbles@photoreal", "model", None)]);
    let o = apply(&r, &p, &game(&r), &opts());
    let proof = o.proof().unwrap_or_else(|| panic!("{o:?}"));
    assert_eq!(proof["not_used"], serde_json::json!([{ "id": "rocks-pebbles@photoreal", "name": "rocks-pebbles@photoreal", "why": "not live yet" }]));
    assert!(!std::fs::read_to_string(r.join("apps/demo/evani.toml")).unwrap().contains("rocks-pebbles"), "never a stand-in");
    let f = check_target(&r, &game(&r)).unwrap();
    assert!(f.iter().all(|x| !x.error) && f.iter().any(|x| x.what.contains("not live yet")), "{f:?}");
    // Switching it on anyway is an error.
    let t = std::fs::read_to_string(r.join("apps/demo/evani.toml")).unwrap().replace("\"sky-distance-fog\"]", "\"sky-distance-fog\", \"rocks-pebbles\"]");
    std::fs::write(r.join("apps/demo/evani.toml"), t).unwrap();
    assert!(errors(&r).iter().any(|e| e.contains("not live yet, but the game switches it on")), "{:?}", errors(&r));
    // --strict: the whole recipe, nothing written.
    let r = engine("notlive-strict");
    let p = recipe(&r, &[FIVE[0], ("rocks-pebbles@photoreal", "model", None)]);
    let before = files(&r);
    let o = apply(&r, &p, &game(&r), &ApplyOpts { strict: true, ..opts() });
    assert_eq!(code(&o), "recipe-not-live", "{o:?}");
    assert!(o.words().unwrap().contains("rocks-pebbles@photoreal"));
    assert_eq!(files(&r), before);
}

#[test]
fn every_refusal_writes_nothing_and_says_why() {
    type Case = (&'static str, &'static str, fn(&Path) -> PathBuf);
    let cases: [Case; 9] = [
        ("unknown", "recipe-unknown-block", |r| recipe(r, &[FIVE[0], ("trees-nothing-here@photoreal", "model", Some(H_FOG))])),
        ("badid", "recipe-unknown-block", |r| recipe(r, &[FIVE[0], ("Not An Id", "model", Some(H_FOG))])),
        ("differs", "recipe-engine-differs", |r| recipe(r, &[FIVE[0], ("rocks-pebbles@photoreal", "model", Some("bbbbbbbbbbbb"))])),
        ("kept", "recipe-engine-differs", |r| {
            let p = r.join("catalog/procedural/commons.json");
            let t = std::fs::read_to_string(&p).unwrap();
            let mut v: serde_json::Value = serde_json::from_str(&t).unwrap();
            v["local"]["rocks-pebbles@photoreal"]["kept_local"] = true.into();
            std::fs::write(&p, v.to_string()).unwrap();
            recipe(r, &[FIVE[0], FIVE[2]])
        }),
        ("hash", "recipe-hash-mismatch", |r| {
            let p = r.join("catalog/procedural/commons.json");
            let t = std::fs::read_to_string(&p).unwrap().replace(&format!("sha256:{H_PEB}"), "sha256:ffffffffffff");
            std::fs::write(&p, t).unwrap();
            recipe(r, &[FIVE[0], FIVE[2]])
        }),
        ("othername", "recipe-hash-mismatch", |r| {
            let p = recipe(r, &[FIVE[0]]);
            let t = std::fs::read_to_string(&p).unwrap().replace(&format!("sky-distance-fog@photoreal#{H_FOG}"), &format!("rocks-pebbles@photoreal#{H_FOG}"));
            std::fs::write(&p, t).unwrap();
            p
        }),
        ("unversioned", "recipe-unversioned-part", |r| {
            let p = r.join("catalog/procedural/commons.json");
            let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
            v["local"].as_object_mut().unwrap().remove("sky-dynamic-sky-dome@photoreal");
            std::fs::write(&p, v.to_string()).unwrap();
            recipe(r, &[("terrain-flat-terrain@photoreal", "model", Some(H_FLAT))])
        }),
        ("conflict", "recipe-part-conflict", |r| recipe(r, &[("terrain-flat-terrain@photoreal", "model", Some(H_FLAT)), ("vegetation-short-grass@photoreal", "model", Some("cccccccccccc"))])),
        ("builtwith", "recipe-engine-differs", |r| {
            // The composite's own round says it was built with another sky dome than the engine holds.
            let p = r.join("catalog/procedural/commons.json");
            let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
            v["local"]["terrain-flat-terrain@photoreal"]["round"] = "r_test".into();
            std::fs::write(&p, v.to_string()).unwrap();
            put(r, ".evani/commons/rounds/r_test/bundle.json", r#"{"v":1,"paths":{"stats":"stats.json"}}"#);
            put(r, ".evani/commons/rounds/r_test/stats.json", r#"{"linked":[{"block":"sky-dynamic-sky-dome","key":"sky-dynamic-sky-dome@photoreal","version":"abababababab"}]}"#);
            recipe(r, &[("terrain-flat-terrain@photoreal", "model", Some(H_FLAT))])
        }),
    ];
    for (name, want, make) in cases {
        let r = engine(&format!("refuse-{name}"));
        let p = make(&r);
        let before = files(&r);
        let o = apply(&r, &p, &game(&r), &opts());
        assert_eq!(code(&o), want, "{name}: {o:?}");
        assert!(o.words().unwrap().contains("nothing was written"), "{name}: {o:?}");
        assert_eq!(files(&r), before, "{name}: all or nothing");
        assert_eq!(o.exit_code(), 2);
    }
    // A kind word the engine doesn't know is refused, never guessed.
    let r = engine("refuse-kind");
    let p = recipe(&r, &[("sky-distance-fog@photoreal", "prop", Some(H_FOG))]);
    assert_eq!(code(&apply(&r, &p, &game(&r), &opts())), "recipe-bad-format");
}

#[test]
fn a_composite_brings_its_blocks_as_parts_at_the_versions_it_was_built_with() {
    let r = engine("composite");
    let p = recipe(&r, &[("terrain-flat-terrain@photoreal", "model", Some(H_FLAT))]);
    let o = apply(&r, &p, &game(&r), &opts());
    assert!(o.ok(), "{o:?}");
    let toml = std::fs::read_to_string(r.join("apps/demo/evani.toml")).unwrap();
    for part in ["terrain-flat-terrain", "vegetation-short-grass", "material-soil-dark-loam", "sky-dynamic-sky-dome", "compose"] {
        assert!(toml.contains(&format!("\"{part}\"")), "{part}:\n{toml}");
    }
    let l = rc::parse_lock(&std::fs::read_to_string(r.join("apps/demo/evani-commons.lock")).unwrap()).unwrap();
    let via: Vec<(String, String)> = l.items.iter().map(|e| (e["id"].as_str().unwrap().to_string(), e["via"].as_str().unwrap().to_string())).collect();
    assert_eq!(via.len(), 4);
    assert!(via.contains(&("terrain-flat-terrain@photoreal".into(), "recipe".into())));
    assert!(via.contains(&("sky-dynamic-sky-dome@photoreal".into(), "part-of:terrain-flat-terrain@photoreal".into())));
    assert!(via.contains(&("material-land-soil-soil-dark-loam@photoreal".into(), "part-of:terrain-flat-terrain@photoreal".into())));
    assert_eq!(errors(&r), Vec::<String>::new());
    // Pinning a part at the same version is fine: it is then its own entry.
    let r = engine("composite-same");
    let p = recipe(&r, &[("terrain-flat-terrain@photoreal", "model", Some(H_FLAT)), ("vegetation-short-grass@photoreal", "model", Some(H_GRASS))]);
    assert!(apply(&r, &p, &game(&r), &opts()).ok());
    assert_eq!(errors(&r), Vec::<String>::new());
}

#[test]
fn check_fails_on_an_unlisted_block_a_category_and_a_hand_edited_lock() {
    let r = engine("check");
    let p = recipe(&r, &FIVE);
    assert!(apply(&r, &p, &game(&r), &opts()).ok());
    let toml_p = r.join("apps/demo/evani.toml");
    let lock_p = r.join("apps/demo/evani-commons.lock");
    let (toml0, lock0) = (std::fs::read_to_string(&toml_p).unwrap(), std::fs::read_to_string(&lock_p).unwrap());
    // An unlisted block.
    std::fs::write(&toml_p, toml0.replace("\"vegetation-short-grass\"]", "\"vegetation-short-grass\", \"rocks-medium-rocks\"]")).unwrap();
    assert!(errors(&r).iter().any(|e| e.contains("an unlisted block is in the game: `rocks-medium-rocks`")), "{:?}", errors(&r));
    // A whole category.
    std::fs::write(&toml_p, toml0.replace("\"vegetation-short-grass\"]", "\"vegetation-short-grass\", \"sky\"]")).unwrap();
    assert!(errors(&r).iter().any(|e| e.contains("whole category `sky`")), "{:?}", errors(&r));
    // A locked block switched off.
    std::fs::write(&toml_p, toml0.replace(", \"vegetation-short-grass\"]", "]")).unwrap();
    assert!(errors(&r).iter().any(|e| e.contains("doesn't switch it on")), "{:?}", errors(&r));
    std::fs::write(&toml_p, &toml0).unwrap();
    // Hand edits of the lock: another version, a forged full hash, out of order, not JSON, a missing used_in file.
    for (what, edited, want) in [
        ("ref", lock0.replace(&format!("rocks-pebbles@photoreal#{H_PEB}"), "rocks-pebbles@photoreal#dddddddddddd"), "the engine holds version"),
        ("hash", lock0.replace(&format!("sha256:{H_PEB}"), "sha256:eeeeeeeeeeee"), "full content hash"),
        ("order", {
            let lines: Vec<&str> = lock0.lines().collect();
            let i = lines.iter().position(|l| l.contains("\"id\":\"rocks-pebbles")).unwrap();
            let mut v: Vec<String> = lines.iter().map(|s| s.to_string()).collect();
            v.swap(i, i + 1);
            let n = v.len();
            for x in v.iter_mut().take(n - 2) {
                if x.trim_start().starts_with("{\"id\"") && !x.ends_with(',') {
                    x.push(',');
                }
            }
            if let Some(last) = v.iter_mut().rev().find(|x| x.trim_start().starts_with("{\"id\"")) {
                *last = last.trim_end_matches(',').to_string();
            }
            v.join("\n")
        }, "not sorted"),
        ("json", "{ not json".to_string(), "does not parse"),
        ("used_in", lock0.replacen("[\"evani.toml\"]", "[\"evani.toml\",\"src/nowhere.rs\"]", 1), "isn't there"),
    ] {
        std::fs::write(&lock_p, &edited).unwrap();
        let e = errors(&r);
        assert!(e.iter().any(|x| x.contains(want)), "{what}: {e:?}");
    }
    std::fs::write(&lock_p, &lock0).unwrap();
    // The recipe changed after apply: a new pin, or a new version, until applied again.
    let p2 = recipe(&r, &[FIVE[0], FIVE[1], FIVE[2], FIVE[3], FIVE[4], ("rocks-medium-rocks@photoreal", "model", Some(H_ROCK))]);
    assert!(errors(&r).iter().any(|e| e.contains("pinned in the recipe but not in")), "{:?}", errors(&r));
    assert!(apply(&r, &p2, &game(&r), &opts()).ok());
    assert_eq!(errors(&r), Vec::<String>::new());
    // Unpinned: still locked until --prune takes it out of the lock and the game.
    let p3 = recipe(&r, &FIVE);
    assert!(errors(&r).iter().any(|e| e.contains("doesn't pin it any more")), "{:?}", errors(&r));
    let o = apply(&r, &p3, &game(&r), &opts());
    assert_eq!(o.proof().unwrap()["stale"], serde_json::json!(["rocks-medium-rocks@photoreal"]));
    let o = apply(&r, &p3, &game(&r), &ApplyOpts { prune: true, ..opts() });
    assert_eq!(o.proof().unwrap()["pruned"], serde_json::json!(["rocks-medium-rocks@photoreal"]));
    assert_eq!(errors(&r), Vec::<String>::new());
    assert!(!std::fs::read_to_string(&toml_p).unwrap().contains("rocks-medium-rocks"));
}

#[test]
fn a_game_with_neither_a_lock_nor_a_recipe_is_untouched() {
    let r = engine("none");
    assert!(check_target(&r, &game(&r)).unwrap().is_empty());
    assert!(!rc::active(&game(&r).lock_dir));
}

#[test]
fn apply_takes_out_what_no_pinned_block_needs_and_keeps_other_writers_entries() {
    let r = engine("writers");
    // The game had a whole category and an unlisted block; Evani.App's register had an entry of its own.
    let t = std::fs::read_to_string(r.join("apps/demo/evani.toml")).unwrap().replace("# the blocks", "procedural = [\"rocks\", \"rocks-medium-rocks\", \"sky-distance-fog\"]");
    std::fs::write(r.join("apps/demo/evani.toml"), t).unwrap();
    put(&r, "apps/demo/evani-commons.lock", &format!("{{\"format\":\"evani-commons-lock/1\",\"note\":\"theirs\",\"app_rev\":7,\"items\":[{{\"id\":\"rocks-medium-rocks@photoreal\",\"ref\":\"rocks-medium-rocks@photoreal#{H_ROCK}\",\"name\":\"Medium rocks\",\"kind\":\"model\",\"source\":\"official\",\"approved\":true,\"since\":\"2026-11-01T00:00:00Z\",\"via\":\"scene\",\"auto\":true,\"used_in\":[\"evani.toml\"],\"x_seen\":\"yes\"}}]}}"));
    let p = recipe(&r, &FIVE[..2]);
    let o = apply(&r, &p, &game(&r), &opts());
    let proof = o.proof().unwrap_or_else(|| panic!("{o:?}"));
    assert_eq!(proof["removed"], serde_json::json!(["rocks"]), "the category goes; the register's block stays");
    let lock = std::fs::read_to_string(r.join("apps/demo/evani-commons.lock")).unwrap();
    let l = rc::parse_lock(&lock).unwrap();
    assert_eq!(l.top["app_rev"], 7);
    assert_eq!(l.top["note"], "theirs");
    let theirs = l.items.iter().find(|e| e["id"] == "rocks-medium-rocks@photoreal").unwrap();
    assert_eq!(theirs["x_seen"], "yes");
    assert_eq!(theirs["auto"], true);
    assert_eq!(l.items.len(), 3);
    assert_eq!(errors(&r), Vec::<String>::new());
}

#[test]
fn a_mechanic_is_an_engine_block_tied_to_its_spec_and_code() {
    let r = engine("mechanic");
    let p = recipe(&r, &[FIVE[0], ("mechanic-explore@code", "mechanic", None)]);
    let o = apply(&r, &p, &game(&r), &opts());
    let proof = o.proof().unwrap_or_else(|| panic!("{o:?}"));
    assert!(proof["not_used"].as_array().unwrap().is_empty(), "a mechanic is never 'not live yet'");
    let kit = std::fs::read_to_string(r.join("kits/evani-kit-demo/Cargo.toml")).unwrap();
    assert!(kit.contains("evani-mechanics = { workspace = true, features = [\"explore\"] }"), "{kit}");
    let l = rc::parse_lock(&std::fs::read_to_string(r.join("apps/demo/evani-commons.lock")).unwrap()).unwrap();
    let m = l.items.iter().find(|e| e["id"] == "mechanic-explore@code").unwrap();
    assert_eq!(m["spec_hash"], format!("sha256:{SPEC}"));
    assert_eq!(m["kind"], "mechanic");
    assert_eq!(m["source"], "engine");
    assert_eq!(m["approved"], serde_json::Value::Null);
    assert!(m["content_hash"].as_str().unwrap().starts_with("sha256:"));
    assert_eq!(errors(&r), Vec::<String>::new());
    assert!(matches!(apply(&r, &p, &game(&r), &opts()), Outcome::Already(_)));
    // Its code or its spec changed since: the check says so.
    std::fs::write(r.join("crates/evani-mechanics/src/explore.rs"), "// changed\n").unwrap();
    assert!(errors(&r).iter().any(|e| e.contains("changed since it was locked")), "{:?}", errors(&r));
    // A kit mechanic nothing pins is an unlisted block.
    let r = engine("mechanic-unlisted");
    let p = recipe(&r, &[FIVE[0]]);
    put(&r, "kits/evani-kit-demo/Cargo.toml", "[package]\nname = \"evani-kit-demo\"\n\n[dependencies]\nevani-mechanics = { workspace = true, features = [\"explore\"] }\n");
    assert!(apply(&r, &p, &game(&r), &opts()).ok());
    assert!(errors(&r).iter().any(|e| e.contains("mechanic `explore`")), "{:?}", errors(&r));
}

#[test]
fn the_answer_has_the_one_shape() {
    let r = engine("answer");
    let p = recipe(&r, &FIVE);
    let args: Vec<String> = ["apply", p.to_str().unwrap(), "--json", "--unknown"].iter().map(|s| s.to_string()).collect();
    assert_eq!(code(&run(&r, &args).0), "unknown-flag");
    let args: Vec<String> = ["apply", p.to_str().unwrap(), "--json"].iter().map(|s| s.to_string()).collect();
    let (o, text) = run(&r, &args);
    assert!(o.ok(), "{o:?}");
    assert!(text.contains("Used: sky-distance-fog@photoreal at aaaaaaaaaa01 (recipe)"), "{text}");
    let args: Vec<String> = ["check", "--json"].iter().map(|s| s.to_string()).collect();
    let (o, _) = run(&r, &args);
    let pr = o.proof().unwrap();
    assert_eq!(pr["games"], serde_json::json!(["demo"]));
    let items = pr["listed"][0]["items"].as_array().unwrap();
    assert_eq!(items.len(), 5);
    assert!(items.iter().all(|i| i["on"] == true && i["source"] == "official" && i["via"] == "recipe"), "{items:?}");
    std::fs::write(r.join("apps/demo/evani-commons.lock"), "nope").unwrap();
    let (o, text) = run(&r, &args);
    assert_eq!(code(&o), "lock-mismatch", "{text}");
}

// ---------- this engine's own data, read only ----------

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn the_guide_reads_blocks_as_the_commons_tools_do() {
    let root = repo();
    for n in ["Soil, dark loam", "Bark, oak", "Snow, fresh powder", "  Odd -- name  "] {
        assert_eq!(rc::name_slug(n), crate::commons_load::name_slug(n));
    }
    let e = Engine::load(&root);
    let ids = crate::commons_ids::Ids::at(&root);
    let blocks: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root.join("catalog/procedural/blocks.json")).unwrap()).unwrap();
    // A composite's parts: the same blocks, in the same order, as `commons stats` links.
    for asset in blocks["needs"].as_object().unwrap().keys().filter(|k| !k.starts_with("planned:")) {
        let Ok(b) = e.resolve(&format!("{asset}@photoreal")) else { continue };
        let ours: Vec<String> = e.parts(&b).into_iter().filter_map(Result::ok).map(|p| p.id).collect();
        let stats: Vec<String> = crate::commons_stats::linked_blocks(&blocks, asset).iter().map(|l| ids.block(&format!("{}@photoreal", crate::commons_stats::block_key(l, std::fs::read(root.join("catalog/materials/materials.json")).ok().as_deref()).unwrap_or_else(|| l.clone())))).filter(|k| e.resolve(k).is_ok()).collect();
        assert_eq!(ours, stats, "{asset}");
    }
    // Every recorded block: the one name and the record are the ones `commons status` reads.
    let raw = crate::commons_registry_cli::load_store(&root).unwrap();
    let (store, _) = crate::commons_ids::canonical_store(&raw, &ids, "", crate::commons_ids::WHY);
    for (id, entry) in store["local"].as_object().unwrap() {
        let Ok(b) = e.resolve(id) else { continue };
        assert_eq!(&b.id, id, "one name");
        assert_eq!(rc::record_version(e.record(&b).unwrap()), rc::record_version(entry), "{id}");
    }
}

/// The five-block proof on a copy of this engine's real records (sky distance fog, pebbles, shrubs,
/// oak bark and the pine trees with their bark and needles), and the refusal a kept-local block gives.
#[test]
fn five_real_blocks_apply_on_a_copy_of_this_engine() {
    let root = repo();
    let r = tmp("real");
    for f in ["catalog/procedural/commons.json", "catalog/procedural/library.json", "catalog/procedural/blocks.json", "catalog/materials/materials.json", "crates/evani-procedural-lib/Cargo.toml", "catalog/mechanics/mechanics.json", "crates/evani-mechanics/Cargo.toml", "tools/evani-commons-tab/mechdata.js"] {
        put(&r, f, &std::fs::read_to_string(root.join(f)).unwrap());
    }
    for f in ["evani.toml", "Cargo.toml"] {
        put(&r, &format!("apps/recipe-proof/{f}"), &std::fs::read_to_string(root.join("apps/scene-sunmoon-meadow").join(f)).unwrap().replace("name = \"scene-sunmoon-meadow\"", "name = \"recipe-proof\""));
    }
    put(&r, "kits/evani-kit-scene-sunmoon-meadow/Cargo.toml", &std::fs::read_to_string(root.join("kits/evani-kit-scene-sunmoon-meadow/Cargo.toml")).unwrap());
    let store: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root.join("catalog/procedural/commons.json")).unwrap()).unwrap();
    let v = |id: &str| store["local"][id]["version"].as_str().unwrap().to_string();
    let five = ["sky-distance-fog@photoreal", "rocks-pebbles@photoreal", "vegetation-shrubs@photoreal", "material-plants-bark-bark-oak@photoreal", "trees-pine-trees@photoreal"];
    let blocks: Vec<serde_json::Value> = five.iter().map(|id| serde_json::json!({ "id": id, "name": id, "kind": if id.starts_with("material") { "material" } else { "model" }, "category": "", "approved": format!("{id}#{}", v(id)) })).collect();
    put(&r, "apps/recipe-proof/.evani/recipes/current.json", &serde_json::json!({ "format": "evani-recipe/1", "note": "", "name": "Proof", "updated_at": "2026-11-28T12:00:00Z", "blocks": blocks }).to_string());
    let t = target(&r, Some("recipe-proof"), None).unwrap();
    let p = r.join("apps/recipe-proof/.evani/recipes/current.json");
    let o = apply(&r, &p, &t, &opts());
    let proof = o.proof().unwrap_or_else(|| panic!("{o:?}")).clone();
    let used: Vec<(String, String)> = proof["used"].as_array().unwrap().iter().map(|u| (u["id"].as_str().unwrap().to_string(), u["via"].as_str().unwrap().to_string())).collect();
    assert_eq!(used.len(), 7, "five pinned and the pine trees' bark and needles: {used:?}");
    assert!(used.contains(&("material-plants-bark-bark-pine@photoreal".into(), "part-of:trees-pine-trees@photoreal".into())));
    assert_eq!(proof["removed"], serde_json::json!(["sky-dynamic-sky-dome", "sky-sun-and-moon-discs", "vegetation-long-grass"]), "the meadow's own blocks are not in the recipe");
    let f = check_target(&r, &t).unwrap();
    assert!(f.iter().all(|x| !x.error), "{f:?}");
    assert!(matches!(apply(&r, &p, &t, &opts()), Outcome::Already(_)));
    // The sky dome is this PC's kept-local copy: pinning it at any version is refused, nothing written.
    let dome = store["local"]["sky-dynamic-sky-dome@photoreal"]["version"].as_str().unwrap().to_string();
    let mut b2 = blocks.clone();
    b2.push(serde_json::json!({ "id": "sky-dynamic-sky-dome@photoreal", "kind": "model", "approved": format!("sky-dynamic-sky-dome@photoreal#{dome}") }));
    put(&r, "apps/recipe-proof/.evani/recipes/current.json", &serde_json::json!({ "format": "evani-recipe/1", "blocks": b2 }).to_string());
    let o = apply(&r, &p, &t, &opts());
    assert_eq!(code(&o), "recipe-engine-differs", "{o:?}");
    assert!(o.words().unwrap().contains("kept copy"));
    let _ = std::fs::remove_dir_all(&r);
}
