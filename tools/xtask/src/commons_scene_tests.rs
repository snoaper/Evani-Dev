//! Community scenes (commons_scene.rs): the definition's checks, the block
//! states, the missing-block report, edits in place and what the build is
//! given, against this checkout's real catalogue.

use super::*;
use serde_json::json;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn cat() -> Catalogue {
    Catalogue::load(&root()).unwrap()
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("evani-scene-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Flat terrain (a built-in Evani scene) with two oaks and some pebbles.
fn good() -> Value {
    let c = cat();
    let mut d = new_scene(&c, "oak-meadow", "Oak meadow", "photoreal", Some("terrain-flat-terrain")).unwrap();
    let (next, _, _) = apply_ops(
        &d,
        &[
            json!({ "op": "add", "block": "trees-oak-trees", "ref": "oak-1", "at": [12, 0, -20], "turn": 30, "scale": 1, "settings": { "height": 15 } }),
            json!({ "op": "add", "block": "trees-oak-trees", "ref": "oak-2", "at": [-18, 0, -35], "settings": { "height": 15 } }),
            json!({ "op": "add", "block": "rocks-pebbles", "at": [3, 0, -6] }),
            json!({ "op": "camera", "eye": [0, 6, 30], "look": [0, 2, -20] }),
        ],
    )
    .unwrap();
    d = next;
    d
}

fn codes(p: &[Value]) -> Vec<String> {
    p.iter().map(|x| x["code"].as_str().unwrap_or("").to_string()).collect()
}

#[test]
fn a_good_scene_passes_and_its_blocks_are_drawable() {
    let c = cat();
    let d = good();
    assert_eq!(problems(&d, &c, &[]), Vec::<Value>::new());
    assert_eq!(d["certified"], json!(false));
    assert_eq!(d["origin"], json!("community"));
    assert_eq!(d["built_on"], json!("terrain-flat-terrain"));
    let blocks = block_report(&d, &c, &[]);
    assert_eq!(blocks.len(), 4);
    assert!(blocks.iter().all(|b| b["state"] != "missing"), "{blocks:?}");
    // The build gets each block with every block under it (Flat terrain's sky and fog).
    let f = features(&d, &c);
    for k in ["terrain-flat-terrain", "trees-oak-trees", "rocks-pebbles", "sky-dynamic-sky-dome", "sky-distance-fog"] {
        assert!(f.contains(&format!("evani-procedural-lib/{k}")), "{k} not in {f:?}");
    }
    // The run lines carry every block, the settings once by full name, and the camera.
    let run = run_lines(&d, &c);
    assert!(run.starts_with("evani-scene-run/1\nscene oak-meadow\n"), "{run}");
    assert!(run.contains("block base terrain-flat-terrain 0 0 0 0 1\n"), "{run}");
    assert!(run.contains("block oak-1 trees-oak-trees 12 0 -20 30 1\n"), "{run}");
    assert!(run.contains("block pebbles-1 rocks-pebbles 3 0 -6 0 1\n"), "auto ref: {run}");
    assert_eq!(run.matches("set procedural.trees.oak_trees.height 15\n").count(), 1, "{run}");
    assert!(run.contains("camera 0 6 30 0 2 -20\n"), "{run}");
}

#[test]
fn a_block_that_does_not_exist_yet_is_reported_never_stood_in_for() {
    let c = cat();
    let (d, _, added) = apply_ops(&good(), &[json!({ "op": "add", "block": "buildings-cottages", "at": [30, 0, -10], "why": "a cottage at the edge of the meadow" })]).unwrap();
    assert_eq!(added, vec!["cottages-1".to_string()]);
    assert_eq!(problems(&d, &c, &[]), Vec::<Value>::new(), "a staged block is a missing block, not a broken scene");
    let blocks = block_report(&d, &c, &[]);
    let cottage = blocks.iter().find(|b| b["block"] == "buildings-cottages").unwrap();
    assert_eq!(cottage["state"], "missing");
    assert_eq!(cottage["version"], Value::Null);
    let needs = needs_report(&d, &c, &[]);
    let m = needs["missing"].as_array().unwrap();
    assert_eq!(m.len(), 1, "{needs}");
    assert_eq!(m[0]["block"], "buildings-cottages");
    assert_eq!(m[0]["state"], "staged");
    assert_eq!(m[0]["why"], "a cottage at the edge of the meadow");
    assert_eq!(m[0]["order"], json!(["buildings-cottages"]), "materials are catalogue rows, not blocks to build");
    // Never in the build: no stand-in is compiled for it, and the kit is told it was asked for.
    assert!(!features(&d, &c).iter().any(|f| f.contains("cottages")));
    assert!(run_lines(&d, &c).contains("block cottages-1 buildings-cottages 30 0 -10 0 1\n"));
    // An own item is named, and reported as missing too.
    let own = vec![json!({ "key": "own-red-barn", "name": "Red barn", "style": "photoreal" })];
    let (d2, _, _) = apply_ops(&d, &[json!({ "op": "add", "block": "own-red-barn", "ref": "barn" })]).unwrap();
    assert_eq!(problems(&d2, &c, &own), Vec::<Value>::new());
    let n2 = needs_report(&d2, &c, &own);
    let barn = n2["missing"].as_array().unwrap().iter().find(|x| x["block"] == "own-red-barn").unwrap();
    assert_eq!((barn["name"].as_str(), barn["state"].as_str()), (Some("Red barn"), Some("own-no-version")));
    // Without the own list it is an unknown block: a broken definition.
    assert_eq!(codes(&problems(&d2, &c, &[])), vec!["unknown-block"]);
}

#[test]
fn an_edit_in_place_changes_what_the_build_draws() {
    let c = cat();
    let d = good();
    let before = run_lines(&d, &c);
    let (after_def, changed, _) = apply_ops(&d, &[json!({ "op": "move", "ref": "oak-1", "at": [40, 0, -60], "turn": 90 }), json!({ "op": "tune", "ref": "oak-1", "settings": { "height": 22 } }), json!({ "op": "tune", "ref": "oak-2", "settings": { "height": 22 } }), json!({ "op": "remove", "ref": "pebbles-1" })]).unwrap();
    assert_eq!(changed, vec!["moved oak-1", "re-tuned oak-1", "re-tuned oak-2", "removed pebbles-1"]);
    assert_eq!(problems(&after_def, &c, &[]), Vec::<Value>::new());
    let after = run_lines(&after_def, &c);
    assert_ne!(before, after);
    assert!(after.contains("block oak-1 trees-oak-trees 40 0 -60 90 1\n"), "{after}");
    assert!(after.contains("set procedural.trees.oak_trees.height 22\n") && !after.contains("height 15"), "{after}");
    assert!(!after.contains("pebbles"), "{after}");
    // The page holds one scene: the new one replaces the old.
    let page = "<html><body><canvas></canvas></body></html>";
    let once = with_scene(page, &before);
    let twice = with_scene(&once, &after);
    assert_eq!(twice.matches("id=\"evani-scene\"").count(), 1);
    assert!(twice.contains("40 0 -60 90 1") && !twice.contains("12 0 -20 30 1"));
    assert!(twice.find("evani-scene").unwrap() < twice.find("</body>").unwrap());
    // Removing a block's setting with null; an unknown ref or op is refused and changes nothing.
    let (untuned, _, _) = apply_ops(&after_def, &[json!({ "op": "tune", "ref": "oak-1", "settings": { "height": null } })]).unwrap();
    assert_eq!(untuned["needs"][1]["settings"], json!({}));
    assert!(apply_ops(&d, &[json!({ "op": "move", "ref": "no-such", "at": [0, 0, 0] })]).unwrap_err().contains("no block `no-such`"));
    assert!(apply_ops(&d, &[json!({ "op": "explode" })]).is_err());
}

#[test]
fn a_bad_definition_says_plainly_what_is_wrong() {
    let c = cat();
    let mut d = good();
    d["certified"] = json!(true);
    d["needs"][1]["at"] = json!([0, 0, 99999]);
    d["needs"][2]["ref"] = json!("oak-1");
    d["needs"][3]["scale"] = json!(0);
    d["needs"].as_array_mut().unwrap().push(json!({ "ref": "ghost", "block": "trees-ghost-trees" }));
    d["needs"].as_array_mut().unwrap().push(json!({ "ref": "soil", "block": "material:ground.soil.loam" }));
    let p = problems(&d, &c, &[]);
    let cs = codes(&p);
    for want in ["certified", "bad-placement", "duplicate-ref", "unknown-block", "not-placeable"] {
        assert!(cs.iter().any(|x| x == want), "{want} missing from {p:?}");
    }
    assert!(p.iter().all(|x| !x["words"].as_str().unwrap_or("").is_empty()));
    // Settings: out of the block's range, not one of its settings, and two copies that disagree.
    let mut s = good();
    s["needs"][1]["settings"] = json!({ "height": 100 });
    s["needs"][2]["settings"] = json!({ "height": 20 });
    let ps = problems(&s, &c, &[]);
    assert!(ps.iter().any(|x| x["code"] == "bad-setting" && x["words"].as_str().unwrap().contains("outside")), "{ps:?}");
    assert!(ps.iter().any(|x| x["code"] == "bad-setting" && x["words"].as_str().unwrap().contains("shares its settings")), "{ps:?}");
    let mut n = good();
    n["needs"][1]["settings"] = json!({ "no_such_knob": 1 });
    assert!(problems(&n, &c, &[]).iter().any(|x| x["code"] == "bad-setting"));
    // Not a scene at all.
    assert!(codes(&problems(&json!({ "format": "evani-commons-load/1" }), &c, &[])).iter().any(|x| x == "format"));
    // built_on names only an Evani scene.
    let mut b = good();
    b["built_on"] = json!("rocks-pebbles");
    assert_eq!(codes(&problems(&b, &c, &[])), vec!["format"]);
}

#[test]
fn the_commands_write_only_the_scene_file_and_never_the_catalogue() {
    let r = root();
    let dir = tmp("cmds");
    let file = dir.join("misty-lake.scene.json");
    let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let f = file.to_string_lossy().to_string();
    let (o, _) = run(&r, &a(&["new", "--out", &f, "--from", "water-lakes", "--name", "Misty lake", "--json"]));
    let p = o.proof().cloned().unwrap();
    assert_eq!(p["scene"]["id"], "misty-lake");
    assert_eq!(p["scene"]["needs"][0]["block"], "water-lakes");
    // Again without --force: refused, the file kept.
    let (again, _) = run(&r, &a(&["new", "--out", &f, "--json"]));
    assert_eq!(again.code(), Some("scene-exists"));
    let (ck, _) = run(&r, &a(&["check", &f, "--json"]));
    assert_eq!(ck.proof().unwrap()["drawable"], json!(true));
    let (ed, _) = run(&r, &a(&["edit", &f, "--op", r#"[{"op":"add","block":"trees-pine-trees","at":[20,0,-30]},{"op":"rename","name":"Misty pine lake"}]"#, "--json"]));
    let ep = ed.proof().cloned().unwrap();
    assert_eq!(ep["added"], json!(["trees-1"]));
    let on_disk: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(on_disk["name"], "Misty pine lake");
    assert_eq!(on_disk["needs"].as_array().unwrap().len(), 2);
    // A broken edit writes nothing.
    let (bad, probs) = run(&r, &a(&["edit", &f, "--op", r#"{"op":"move","ref":"trees-1","at":[0,0,1e9]}"#, "--json"]));
    assert_eq!(bad.code(), Some("invalid-scene"));
    assert!(probs.is_some_and(|p| p.as_array().is_some_and(|a| a.iter().any(|x| x["code"] == "bad-placement"))));
    let still: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(still, on_disk);
    let (unknown, _) = run(&r, &a(&["edit", &f, "--op", r#"{"op":"remove","ref":"nope"}"#, "--json"]));
    assert_eq!(unknown.code(), Some("bad-op"));
    // needs: nothing missing here.
    let (nd, _) = run(&r, &a(&["needs", &f, "--json"]));
    assert_eq!(nd.proof().unwrap()["missing"], json!([]));
    // The catalogue is read only.
    let cat_file = r.join("catalog/procedural/blocks.json").to_string_lossy().to_string();
    let (ro, _) = run(&r, &a(&["edit", &cat_file, "--op", r#"{"op":"rename","name":"x"}"#, "--json"]));
    assert_eq!(ro.code(), Some("built-in"));
    let cat_new = r.join("catalog/procedural/my.scene.json").to_string_lossy().to_string();
    let (rn, _) = run(&r, &a(&["new", "--out", &cat_new, "--json"]));
    assert_eq!(rn.code(), Some("built-in"));
    assert!(!r.join("catalog/procedural/my.scene.json").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_blocks_list_names_every_library_block_and_the_staged_ones_unplaceable() {
    let c = cat();
    let list = blocks_list(&c, "photoreal");
    let get = |k: &str| list.iter().find(|b| b["block"] == k).cloned().unwrap();
    assert_eq!(get("terrain-flat-terrain")["kind"], "scene");
    assert_eq!(get("trees-oak-trees")["placeable"], json!(true));
    let oak = get("trees-oak-trees");
    assert!(oak["params"].as_array().unwrap().iter().any(|p| p["name"] == "height" && p["type"] == "number"), "the catalogue's snapshot of the oak's settings: {oak}");
    let cottage = get("buildings-cottages");
    assert_eq!((cottage["state"].as_str(), cottage["placeable"].as_bool()), (Some("staged"), Some(false)));
    assert_eq!(get("sky-dynamic-sky-dome")["drawn_by_module"], json!(true));
}

#[test]
fn slugs_and_the_settings_line() {
    assert!(slug_ok("misty-lake") && slug_ok("a") && slug_ok("lake2"));
    assert!(!slug_ok("") && !slug_ok("-a") && !slug_ok("a-") && !slug_ok("Misty") && !slug_ok(&"a".repeat(49)));
    assert_eq!(slugify("Misty Lake at Dawn!"), "misty-lake-at-dawn");
    assert_eq!(slugify("***"), "scene");
    let m = params_map(&json!({ "blocks": [{ "feature": "x-y", "params": [{ "name": "a", "type": "number" }, { "name": "c", "type": "color" }] }] })).unwrap();
    assert_eq!(m["x-y"].len(), 1, "colours are not scene settings");
}

/// A tiny file with a picture's name (the engine checks names and hashes, not pixels).
fn picture(dir: &Path, name: &str, bytes: &[u8]) -> String {
    std::fs::write(dir.join(name), bytes).unwrap();
    name.to_string()
}

#[test]
fn reference_pictures_are_recorded_checked_and_never_required() {
    let r = root();
    let dir = tmp("refs");
    let a = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let pic = picture(&dir, "harbour.png", b"not really a png");
    let file = dir.join("harbour.scene.json");
    let f = file.to_string_lossy().to_string();
    // new records the picture with its hash and who supplied it.
    let (o, _) = run(&r, &a(&["new", "--out", &f, "--reference", &pic, "--json"]));
    let p = o.proof().cloned().unwrap_or_else(|| panic!("{:?}", o.words()));
    let refs = p["scene"]["references"].as_array().cloned().unwrap();
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0]["path"], "harbour.png");
    assert_eq!(refs[0]["source"], "owner upload");
    assert_eq!(refs[0]["sha256"].as_str().unwrap(), file_sha256(&dir.join("harbour.png")).unwrap());
    // check: there and unchanged.
    let (ck, _) = run(&r, &a(&["check", &f, "--json"]));
    let cp = ck.proof().cloned().unwrap();
    assert_eq!(cp["references"][0]["state"], "ok");
    assert_eq!(cp["reference_problems"], json!([]));
    // A changed picture, then a missing one: said plainly, the scene still valid.
    std::fs::write(dir.join("harbour.png"), b"another picture").unwrap();
    let (ck2, _) = run(&r, &a(&["check", &f, "--json"]));
    let c2 = ck2.proof().cloned().unwrap();
    assert_eq!(c2["references"][0]["state"], "changed");
    assert!(c2["reference_problems"][0].as_str().unwrap().contains("has changed since it was recorded"));
    std::fs::remove_file(dir.join("harbour.png")).unwrap();
    let (ck3, _) = run(&r, &a(&["check", &f, "--json"]));
    let c3 = ck3.proof().cloned().unwrap();
    assert_eq!(c3["references"][0]["state"], "missing");
    assert!(c3["reference_problems"][0].as_str().unwrap().contains("is not there"));
    // edit: add (hash computed; a wrong hash refused, nothing written), remove, set.
    let quay = picture(&dir, "quay.jpg", b"quay");
    let before = std::fs::read_to_string(&file).unwrap();
    let wrong = format!(r#"{{"op":"add-reference","path":"{quay}","source":"owner upload","sha256":"{}"}}"#, "0".repeat(64));
    let (bad, _) = run(&r, &a(&["edit", &f, "--op", &wrong, "--json"]));
    assert_eq!(bad.code(), Some("bad-op"));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
    let (no_file, _) = run(&r, &a(&["edit", &f, "--op", r#"{"op":"add-reference","path":"nowhere.png","source":"owner upload"}"#, "--json"]));
    assert_eq!(no_file.code(), Some("bad-op"));
    let (add, _) = run(&r, &a(&["edit", &f, "--op", r#"{"op":"add-reference","path":"quay.jpg","source":"chat helper","note":"the quay at dusk"}"#, "--json"]));
    let ap = add.proof().cloned().unwrap_or_else(|| panic!("{:?}", add.words()));
    assert_eq!(ap["scene"]["references"].as_array().unwrap().len(), 2);
    assert_eq!(ap["scene"]["references"][1]["note"], "the quay at dusk");
    let (rm, _) = run(&r, &a(&["edit", &f, "--op", r#"{"op":"remove-reference","path":"harbour.png"}"#, "--json"]));
    assert_eq!(rm.proof().unwrap()["scene"]["references"].as_array().unwrap().len(), 1);
    let (clear, _) = run(&r, &a(&["edit", &f, "--op", r#"{"op":"set-references","references":[]}"#, "--json"]));
    assert!(clear.proof().unwrap()["scene"].get("references").is_none(), "[] clears the field");
    // A scene without the field (every older file) stays valid.
    assert_eq!(problems(&good(), &cat(), &[]), Vec::<Value>::new());
    // A badly shaped entry is a broken scene.
    let mut d = good();
    d["references"] = json!([{ "path": "x.gif", "sha256": "abc", "source": "" }]);
    let ps = problems(&d, &cat(), &[]);
    assert_eq!(ps.iter().filter(|p| p["code"] == "bad-reference").count(), 3, "{ps:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_catalogue_style_is_listed_and_a_block_not_built_in_it_is_missing() {
    let c = cat();
    let list = styles_list(&c);
    let styles = list["styles"].as_array().unwrap();
    assert_eq!(styles.len(), 24, "{list}");
    assert_eq!(styles[0]["id"], "photoreal");
    assert_eq!(styles[0]["wk"], "WK24");
    assert!(styles[0]["native"].as_u64().unwrap() > 100);
    let id = |k: &str| styles.iter().find(|s| s["id"] == k).cloned().unwrap_or_else(|| panic!("{k} not listed"));
    for k in ["voxel", "gothic", "toon", "watercolour", "pixelhd"] {
        assert_eq!(id(k)["scene_ok"], json!(true));
    }
    assert_eq!(id("voxel")["wk"], "WK08");
    assert_eq!(list["custom"]["allowed"], json!(true));
    // A scene in Voxel: valid; the oaks (built only in Realism) are missing
    // and left out of the build; the sky dome, which its module draws, stays.
    let mut d = good();
    d["style"] = json!("voxel");
    assert_eq!(problems(&d, &c, &[]), Vec::<Value>::new());
    let blocks = block_report(&d, &c, &[]);
    let oak = blocks.iter().find(|b| b["ref"] == "oak-1").unwrap();
    assert_eq!(oak["state"], "missing");
    assert!(oak["why"].as_str().unwrap().contains("not built in the Voxel style yet"), "{oak}");
    let needs = needs_report(&d, &c, &[]);
    let m = needs["missing"].as_array().unwrap();
    assert!(m.iter().any(|x| x["block"] == "trees-oak-trees" && x["state"] == "no-style-version"), "{needs}");
    assert!(needs["words"].as_str().unwrap().contains("never drawn in another style"));
    let run = run_lines(&d, &c);
    assert!(run.contains("style WK08\n"), "{run}");
    assert!(!run.contains("trees-oak-trees"), "never drawn in Realism instead: {run}");
    assert!(!features(&d, &c).iter().any(|f| f.ends_with("trees-oak-trees")));
    let mut sky = good();
    sky["style"] = json!("voxel");
    let (sky, _, _) = apply_ops(&sky, &[json!({ "op": "add", "block": "sky-dynamic-sky-dome", "ref": "sky" })]).unwrap();
    let sb = block_report(&sky, &c, &[]);
    let dome = sb.iter().find(|b| b["ref"] == "sky").unwrap();
    assert_ne!(dome["state"], "missing", "{dome}");
    assert!(dome["why"].as_str().unwrap().contains("one look for every style"));
    // Photoreal: as before, every block drawable, and the run lines say WK24.
    assert!(run_lines(&good(), &c).contains("style WK24\n"));
    // A style that is neither the catalogue's nor the scene's own is refused.
    let mut u = good();
    u["style"] = json!("sparkly");
    assert_eq!(codes(&problems(&u, &c, &[])), vec!["unknown-style"]);
    // Old names are understood.
    assert_eq!(c.style("realism").map(|s| s.id.as_str()), Some("photoreal"));
    assert_eq!(c.style("WK08").map(|s| s.id.as_str()), Some("voxel"));
}

#[test]
fn a_scene_can_carry_its_own_style_and_every_block_waits_to_be_built_in_it() {
    let c = cat();
    let dir = tmp("custom");
    let pic = picture(&dir, "mood.webp", b"mood board");
    let op = json!({ "op": "custom-style", "id": "misty-ink", "name": "Misty ink", "description": "Grey ink washes, soft edges, one red accent", "references": [{ "path": pic, "source": "owner upload" }] });
    let (d, changed, _) = apply_ops_in(&good(), &[op], Some(&dir)).unwrap();
    assert_eq!(changed, vec!["own style Misty ink set"]);
    assert_eq!(d["style"], "misty-ink");
    assert_eq!(d["custom_style"]["references"][0]["sha256"].as_str().unwrap(), file_sha256(&dir.join("mood.webp")).unwrap());
    assert_eq!(problems(&d, &c, &[]), Vec::<Value>::new());
    let st = scene_style(&d, &c);
    assert_eq!((st["kind"].as_str(), st["name"].as_str()), (Some("custom"), Some("Misty ink")));
    let blocks = block_report(&d, &c, &[]);
    assert!(blocks.iter().all(|b| b["state"] == "missing"), "{blocks:?}");
    assert!(blocks[1]["why"].as_str().unwrap().contains("not built in your style yet"));
    let needs = needs_report(&d, &c, &[]);
    assert_eq!(needs["missing"].as_array().unwrap().len(), 3, "flat terrain, oak, pebbles: {needs}");
    assert!(needs["words"].as_str().unwrap().contains("counts as missing until it is built for that style"));
    let run = run_lines(&d, &c);
    assert!(!run.contains("\nblock ") && !run.contains("\nstyle "), "{run}");
    // Its id can't be a catalogue style's, and style must name it.
    let mut bad = d.clone();
    bad["custom_style"]["id"] = json!("voxel");
    bad["style"] = json!("voxel");
    assert!(codes(&problems(&bad, &c, &[])).contains(&"custom-style".to_string()));
    let mut off = d.clone();
    off["style"] = json!("photoreal");
    assert!(codes(&problems(&off, &c, &[])).contains(&"custom-style".to_string()));
    // Back to a catalogue style: the own style goes.
    let (back, _, _) = apply_ops(&d, &[json!({ "op": "style", "style": "gothic" })]).unwrap();
    assert!(back.get("custom_style").is_none());
    assert_eq!(problems(&back, &c, &[]), Vec::<Value>::new());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_scene_is_lit_by_day_unless_it_says_otherwise_and_the_time_changes_in_place() {
    let c = cat();
    let d = good();
    assert_eq!(light_of(&d), ("noon".to_string(), 55.0, 150.0));
    let run = run_lines(&d, &c);
    assert!(run.contains("light noon 55 150\n"), "{run}");
    let (dusk, changed, _) = apply_ops(&d, &[json!({ "op": "light", "time": "dusk" })]).unwrap();
    assert_eq!(changed, vec!["time of day set to dusk"]);
    assert_eq!(problems(&dusk, &c, &[]), Vec::<Value>::new());
    let after = run_lines(&dusk, &c);
    assert!(after.contains("light dusk 3 285\n"), "{after}");
    // Only the light line differs: the blocks are the same, so no rebuild.
    let strip = |s: &str| s.lines().filter(|l| !l.starts_with("light ")).collect::<Vec<_>>().join("\n");
    assert_eq!(strip(&run), strip(&after));
    assert_eq!(features(&d, &c), features(&dusk, &c));
    // The sun can be set by hand; a new time takes its own sun back.
    let (hand, _, _) = apply_ops(&dusk, &[json!({ "op": "light", "sun_elevation": 10, "sun_azimuth": 90 })]).unwrap();
    assert_eq!(light_of(&hand), ("dusk".to_string(), 10.0, 90.0));
    let (night, _, _) = apply_ops(&hand, &[json!({ "op": "light", "time": "night" })]).unwrap();
    assert_eq!(light_of(&night), ("night".to_string(), -14.0, 150.0));
    let mut bad = good();
    bad["light"] = json!({ "time": "teatime", "sun_elevation": 120, "colour": 1 });
    assert_eq!(codes(&problems(&bad, &c, &[])).iter().filter(|x| *x == "bad-light").count(), 3);
}

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn disk(f: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap()
}

#[test]
fn new_in_an_own_style_equals_new_then_the_custom_style_op() {
    let r = root();
    let dir = tmp("new-custom");
    let p = |n: &str| dir.join(n).to_string_lossy().to_string();
    let (one, two) = (p("one.scene.json"), p("two.scene.json"));
    // One step: the own style at `new`.
    let (o, _) = run(&r, &args(&["new", "--out", &one, "--id", "ink-hill", "--from", "terrain-flat-terrain", "--style", "custom-misty-ink", "--json"]));
    let direct = o.proof().cloned().unwrap_or_else(|| panic!("{o:?}"));
    // Two steps: new as photoreal, then the op Evani.App's tab used to send.
    let _ = run(&r, &args(&["new", "--out", &two, "--id", "ink-hill", "--from", "terrain-flat-terrain", "--json"]));
    let (e, _) = run(&r, &args(&["edit", &two, "--op", r#"{"op":"custom-style","id":"custom-misty-ink","name":"Misty ink"}"#, "--json"]));
    assert!(e.proof().is_some());
    assert_eq!(disk(&one), disk(&two));
    assert_eq!(direct["scene"], disk(&one));
    assert_eq!(direct["scene"]["style"], "custom-misty-ink");
    assert_eq!(direct["scene"]["custom_style"]["name"], "Misty ink");
    // Its blocks wait to be built in it: none stands in from Photoreal.
    let (ck, _) = run(&r, &args(&["check", &one, "--json"]));
    let blocks = ck.proof().unwrap()["blocks"].as_array().unwrap().clone();
    assert!(blocks.iter().all(|b| b["state"] == "missing"), "{blocks:?}");
    // The JSON form with the same id works; another id is a plain mistake.
    let (same, _) = run(&r, &args(&["new", "--out", &p("three.scene.json"), "--style", "custom-misty-ink", "--custom-style", r#"{"id":"custom-misty-ink","name":"Misty ink","description":"grey washes"}"#, "--json"]));
    assert_eq!(same.proof().unwrap()["scene"]["custom_style"]["description"], "grey washes");
    let (clash, _) = run(&r, &args(&["new", "--out", &p("four.scene.json"), "--style", "custom-a", "--custom-style", r#"{"id":"b","name":"B"}"#, "--json"]));
    assert_eq!(clash.code(), Some("bad-arguments"));
    // Not custom and not a catalogue style: still refused as before.
    let (unknown, probs) = run(&r, &args(&["new", "--out", &p("five.scene.json"), "--style", "sparkly", "--json"]));
    assert_eq!(unknown.code(), Some("invalid-scene"));
    assert_eq!(codes(probs.unwrap().as_array().unwrap()), vec!["unknown-style"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_bad_own_style_id_is_refused_the_same_way_at_new_and_by_the_op() {
    let r = root();
    let dir = tmp("new-custom-bad");
    let p = |n: &str| dir.join(n).to_string_lossy().to_string();
    let long = format!("custom-{}", "x".repeat(60));
    for bad in ["custom-Misty_Ink", "custom-", "custom--", long.as_str()] {
        let (n, np) = run(&r, &args(&["new", "--out", &p("n.scene.json"), "--style", bad, "--json"]));
        let two = p("o.scene.json");
        let _ = run(&r, &args(&["new", "--out", &two, "--force", "--json"]));
        let op = json!({ "op": "custom-style", "id": bad, "name": "Bad" }).to_string();
        let (e, ep) = run(&r, &args(&["edit", &two, "--op", &op, "--json"]));
        assert_eq!(n.code(), Some("invalid-scene"), "{bad}");
        assert_eq!(n.code(), e.code(), "{bad}");
        let (nc, ec) = (codes(np.unwrap().as_array().unwrap()), codes(ep.unwrap().as_array().unwrap()));
        assert!(nc.contains(&"custom-style".to_string()), "{bad}: {nc:?}");
        assert_eq!(nc, ec, "{bad}");
        assert!(!dir.join("n.scene.json").exists(), "nothing written for {bad}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The render app compiles for the web with only the features it is given
/// (2026-11-28, the Ocean Voyage scene: "the scene's web build failed (trunk
/// exit Some(1))"). The kit's fog staging imported `evani_render::game_pass`
/// under `commons`, which does not turn the render crate's `game-passes` on,
/// so an empty community scene (and any scene none of whose blocks brought
/// game passes in) could not be built at all. A build lists `community` plus
/// the scene's block features; this checks the two builds with no block: a
/// community scene alone, and the plain render app. It is the type check of
/// what Trunk compiles (same target, same features), not a build. Skipped
/// without cargo or the wasm target (the scene build needs both anyway).
#[test]
fn the_render_app_compiles_for_the_web_with_no_block_features() {
    let root = root();
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let Ok(installed) = Command::new("rustup").args(["target", "list", "--installed"]).output() else {
        eprintln!("rustup not found: the web build check was skipped");
        return;
    };
    if !String::from_utf8_lossy(&installed.stdout).lines().any(|l| l.trim() == "wasm32-unknown-unknown") {
        eprintln!("the wasm32-unknown-unknown target is not installed: the web build check was skipped");
        return;
    }
    for features in ["community", ""] {
        let out = Command::new(&cargo)
            .current_dir(root.join(SCENE_APP))
            .args(["check", "--target", "wasm32-unknown-unknown", "--no-default-features", "--features", features])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "the render app does not compile for the web with `--no-default-features --features {features}` alone (an empty scene): a module the `commons` or `community` feature compiles uses an optional engine feature those features do not turn on. Make the module's use of it conditional on the feature that brings it in.\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

/// The `ground` op turns the field's floor on and off, and null puts it back
/// to the default (on, unless a block lays a sea over it: the kit decides,
/// so the run lines then say nothing). A ground that isn't true or false is
/// a broken definition.
#[test]
fn the_ground_op_turns_the_floor_on_and_off_and_back_to_its_default() {
    let c = cat();
    let d = good();
    assert!(!run_lines(&d, &c).contains("ground"), "the default leaves it to the kit");
    let (off, changed, _) = apply_ops(&d, &[json!({ "op": "ground", "on": false })]).unwrap();
    assert_eq!(changed, vec!["the floor turned off"]);
    assert_eq!(off["ground"], json!(false));
    assert!(run_lines(&off, &c).ends_with("ground 0\n"), "{}", run_lines(&off, &c));
    let (on, changed, _) = apply_ops(&off, &[json!({ "op": "ground", "on": true })]).unwrap();
    assert_eq!(changed, vec!["the floor turned on"]);
    assert!(run_lines(&on, &c).ends_with("ground 1\n"), "kept on even over a sea: {}", run_lines(&on, &c));
    let (back, _, _) = apply_ops(&on, &[json!({ "op": "ground", "on": null })]).unwrap();
    assert!(back.get("ground").is_none() && !run_lines(&back, &c).contains("ground"));
    assert_eq!(problems(&on, &c, &[]), Vec::<Value>::new());
    assert!(apply_ops(&d, &[json!({ "op": "ground" })]).unwrap_err().contains("op ground needs on"));
    assert!(apply_ops(&d, &[json!({ "op": "ground", "on": "no" })]).is_err());
    let mut bad = d.clone();
    bad["ground"] = json!("off");
    assert_eq!(codes(&problems(&bad, &c, &[])), vec!["format"]);
}

/// A native run that names a block it placed but could hand to no module is
/// refused loudly by `compose --verify`, in plain words naming the block;
/// a run that draws every block is not.
#[test]
fn a_placed_block_that_draws_nothing_is_refused_by_verify() {
    assert_eq!(undrawn_words(&json!({ "placed": ["yacht"], "module": ["ocean"], "undrawn": [] })), None);
    assert_eq!(undrawn_words(&json!({ "placed": ["yacht"] })), None, "an older kit's line has no undrawn list");
    let w = undrawn_words(&json!({ "undrawn": [{ "ref": "lake", "block": "water-lakes", "why": "no hand-over" }] })).unwrap_or_default();
    assert!(w.contains("lake (water-lakes): no hand-over") && w.contains("nothing of them would show"), "{w}");
}

/// The blocks a scene's picture asked for (library entries with
/// `from_scenes`, and the two catalogue materials) as their `new:` records.
fn picture_blocks_as_new(c: &Catalogue) -> BTreeMap<String, String> {
    let mut m: BTreeMap<String, String> = BTreeMap::new();
    for cat in c.library["categories"].as_array().unwrap() {
        for a in cat["assets"].as_array().unwrap() {
            if a.get("from_scenes").is_some() {
                m.insert(a["feature"].as_str().unwrap().to_string(), format!("new:{}", a["id"].as_str().unwrap()));
            }
        }
    }
    m.insert("material:barnacle.crust".into(), "new:barnacles".into());
    m.insert("material:paving.tactile".into(), "new:tactile-paving".into());
    m
}

/// Protect approved work: with the not-started blocks scene pictures asked
/// for in the library and the block table, every recorded scene version
/// (folded or adopted) builds exactly the features it built while those
/// blocks were `new:` placeholders, so it draws as it was recorded; and the
/// held parts are still listed under it.
#[test]
fn recorded_scene_versions_build_as_before_the_picture_blocks_were_added() {
    let now = cat();
    let new_ids = picture_blocks_as_new(&now);
    assert_eq!(new_ids.len(), 17, "15 objects and 2 materials");
    // Before: the 15 not in the library, and every edge to one of the 17 a `new:` record.
    let mut before = cat();
    for c in before.library["categories"].as_array_mut().unwrap() {
        c["assets"].as_array_mut().unwrap().retain(|a| a.get("from_scenes").is_none());
    }
    let mut swapped = 0;
    for edges in before.blocks["needs"].as_object_mut().unwrap().values_mut() {
        for e in edges.as_array_mut().into_iter().flatten() {
            if let Some(n) = e["block"].as_str().and_then(|b| new_ids.get(b)) {
                e["block"] = json!(n);
                swapped += 1;
            }
        }
    }
    assert!(swapped > 0, "the block table lists the picture blocks under their scenes");
    let mut recorded: BTreeSet<String> = BTreeSet::new();
    for part in ["local", "adopted", "versions"] {
        for k in now.commons.get(part).and_then(Value::as_object).into_iter().flatten().map(|(k, _)| k) {
            if let Some((key, _)) = k.split_once('@')
                && now.kind(key) == "scene"
            {
                recorded.insert(k.clone());
            }
        }
    }
    assert!(recorded.contains("roads-concrete-roads@gothic"), "{recorded:?}");
    for item in &recorded {
        let (key, style) = item.split_once('@').unwrap();
        let def = json!({ "style": style, "needs": [{ "ref": "scene", "block": key }] });
        assert_eq!(features(&def, &now), features(&def, &before), "{item}: builds the same features as before");
    }
    // Concrete roads (36ab2e31fead, Gothic): its picture's cypresses, ruined
    // arches and wayside shrine are listed under it, none has a recorded
    // version, and none is compiled into its build.
    let edges: Vec<&str> = now.blocks["needs"]["roads-concrete-roads"].as_array().unwrap().iter().filter_map(|e| e["block"].as_str()).collect();
    let gothic = json!({ "style": "gothic", "needs": [{ "ref": "scene", "block": "roads-concrete-roads" }] });
    const PICTURE: [&str; 3] = ["trees-cypress-trees", "architecture-ruined-arches", "architecture-wayside-shrines"];
    for b in PICTURE {
        assert!(edges.contains(&b), "{b}: listed under Concrete roads");
        // The rule is about a part with no recorded version of its own. A part folded since
        // (Gothic cypress trees, 2026-12) is weighed as it was then: the catalogue with its own
        // Gothic record taken out, everything else (Concrete roads' record too) as it is now.
        let mut then = cat();
        for part in ["local", "adopted"] {
            if let Some(o) = then.commons.get_mut(part).and_then(Value::as_object_mut) {
                o.remove(&format!("{b}@gothic"));
            }
        }
        assert!(held_part(&then, b, "gothic"), "{b}: no recorded version of its own");
        let feats = features(&gothic, &then);
        assert!(!feats.iter().any(|f| f.ends_with(&format!("/{b}"))), "{b}: not compiled into the recorded version's build");
    }
    // The rule itself, where the scene block draws: under a recorded version
    // (here one recorded in Photoreal) the held parts stay out and every other
    // part stays in; with no recorded version the library's own scene draws
    // the starting shapes.
    let photoreal = json!({ "style": "photoreal", "needs": [{ "ref": "scene", "block": "roads-concrete-roads" }] });
    let mut open = cat();
    open.commons = json!({});
    let fresh = features(&photoreal, &open);
    let mut kept = cat();
    kept.commons = json!({ "local": { "roads-concrete-roads@photoreal": { "version": "000000000000", "source": "local" } } });
    assert!(matches!(state_of(&kept, &[], "roads-concrete-roads", "photoreal"), State::Ready(_)));
    let held = features(&photoreal, &kept);
    for b in PICTURE {
        let f = format!("{LIB_FEATURE}{b}");
        assert!(fresh.contains(&f) && !held.contains(&f), "{b}: drawn only where there is no recorded version");
    }
    let rest: Vec<&String> = fresh.iter().filter(|f| !PICTURE.iter().any(|b| f.ends_with(&format!("/{b}")))).collect();
    assert_eq!(held.iter().collect::<Vec<_>>(), rest, "every other part is compiled in as before");
}
