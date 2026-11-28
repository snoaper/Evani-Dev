//! The staged scene systems (catalog/procedural/scene_systems.json, docs/SCENE_SYSTEMS.md): whole scenes
//! and their new blocks, designed and prompted but not started, held outside the live catalogue. This is the
//! same merge as tools/procedural/scene_systems.mjs `mergeStaged`: the staged file laid over the live
//! library, trees and framing, so the decomposition rules (block_rules) judge the staged trees exactly as
//! they will be judged once a scene is promoted. `cargo xtask check` runs it; the staged file's own checks
//! (names, drafts, framing fields) and its prompt drafts are the Node tool's (`--check`).

use std::path::Path;

use serde_json::{Map, Value};

use crate::block_rules;

/// The staged file, relative to the project root.
pub const FILE: &str = "catalog/procedural/scene_systems.json";

fn obj(v: &Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}

fn object_mut<'a>(v: &'a mut Value, key: &str) -> Option<&'a mut Map<String, Value>> {
    let m = v.as_object_mut()?;
    if !m.get(key).is_some_and(Value::is_object) {
        m.insert(key.to_string(), Value::Object(Map::new()));
    }
    m.get_mut(key)?.as_object_mut()
}

/// Lay `extra` over `base[key]` (both objects), key by key: an existing key is replaced, or, when `deep`,
/// its fields are merged one level down (a live asset's framing gaining its staged one).
fn lay(base: &mut Value, key: &str, extra: &Value, deep: bool) {
    let Some(target) = object_mut(base, key) else { return };
    for (k, v) in obj(extra) {
        match (deep, target.get_mut(&k)) {
            (true, Some(Value::Object(have))) => {
                for (f, x) in obj(&v) {
                    have.insert(f, x);
                }
            }
            _ => {
                target.insert(k, v);
            }
        }
    }
}

/// The live (library, blocks, ref_classes) with the staged file laid over them.
pub fn merge(library: &Value, blocks: &Value, ref_classes: &Value, staged: &Value) -> (Value, Value, Value) {
    let (mut lib, mut bl, mut rc) = (library.clone(), blocks.clone(), ref_classes.clone());
    let sl = &staged["library"];
    // library: new categories, then the staged assets, then the subject-only staging of live assets
    if let Some(cats) = lib.get_mut("categories").and_then(Value::as_array_mut) {
        let mut n = cats.iter().filter_map(|c| c["number"].as_u64()).max().unwrap_or(0);
        for c in sl["categories"].as_array().cloned().unwrap_or_default() {
            if cats.iter().any(|x| x["id"] == c["id"]) {
                continue;
            }
            n += 1;
            cats.push(serde_json::json!({ "id": c["id"], "number": n, "name": c["name"], "feature": c["id"], "ref_class": c["ref_class"], "notes": c.get("notes").cloned().unwrap_or(Value::Array(Vec::new())), "assets": [] }));
        }
        let mut added = 0;
        for (cat, list) in obj(&sl["assets"]) {
            if let Some(assets) = cats.iter_mut().find(|c| c["id"] == cat.as_str()).and_then(|c| c.get_mut("assets")).and_then(Value::as_array_mut) {
                for a in list.as_array().cloned().unwrap_or_default() {
                    assets.push(a);
                    added += 1;
                }
            }
        }
        for (key, st) in obj(&sl["staging"]) {
            for c in cats.iter_mut() {
                let cid = c["id"].as_str().unwrap_or("").to_string();
                if let Some(assets) = c.get_mut("assets").and_then(Value::as_array_mut) {
                    for a in assets.iter_mut().filter(|a| format!("{cid}-{}", a["id"].as_str().unwrap_or("")) == key) {
                        if let Some(m) = a.as_object_mut() {
                            m.insert("staging".into(), st.clone());
                        }
                    }
                }
            }
        }
        if let Some(count) = lib["count"].as_u64() {
            lib["count"] = Value::from(count + added);
        }
    }
    // blocks: scene categories, trees, mixes and the words each block owns
    let sb = &staged["blocks"];
    if let Some(m) = bl.as_object_mut() {
        let mut cats: Vec<Value> = m.get("scene_categories").and_then(Value::as_array).cloned().unwrap_or_default();
        for c in sb["scene_categories"].as_array().cloned().unwrap_or_default() {
            if !cats.contains(&c) {
                cats.push(c);
            }
        }
        m.insert("scene_categories".into(), Value::Array(cats));
    }
    for f in ["landscapes", "needs", "planned"] {
        lay(&mut bl, f, &sb[f], false);
    }
    if let Some(terms) = object_mut(&mut bl, "words").and_then(|w| {
        if !w.get("terms").is_some_and(Value::is_object) {
            w.insert("terms".into(), Value::Object(Map::new()));
        }
        w.get_mut("terms").and_then(Value::as_object_mut)
    }) {
        for (k, list) in obj(&sb["terms"]) {
            let mut have: Vec<Value> = terms.get(&k).and_then(Value::as_array).cloned().unwrap_or_default();
            for t in list.as_array().cloned().unwrap_or_default() {
                if !have.contains(&t) {
                    have.push(t);
                }
            }
            terms.insert(k, Value::Array(have));
        }
    }
    // ref_classes: framing per category and asset, the subjects, the viewpoints, the confirmed view reasons
    let sr = &staged["ref_classes"];
    lay(&mut rc, "categories", &sr["categories"], false);
    lay(&mut rc, "viewpoints", &sr["viewpoints"], false);
    lay(&mut rc, "assets", &sr["assets"], true);
    if let Some(subjects) = rc.get_mut("subjects") {
        lay(subjects, "categories", &sr["subjects"]["categories"], false);
        lay(subjects, "assets", &sr["subjects"]["assets"], false);
    }
    if let Some(audit) = rc.get_mut("view_audit") {
        lay(audit, "confirmed", &sr["view_reasons"], false);
    }
    (lib, bl, rc)
}

/// Every rule the staged trees break once laid over the live catalogue, each line marked as staged. A
/// project without the staged file has nothing staged.
pub fn problems_at(root: &Path) -> Vec<String> {
    if !root.join(FILE).is_file() {
        return Vec::new();
    }
    let read = |f: &str| std::fs::read_to_string(root.join(f)).map_err(|e| e.to_string()).and_then(|s| serde_json::from_str::<Value>(&s).map_err(|e| e.to_string()));
    let [b, l, m, r] = block_rules::FILES;
    match (read(b), read(l), read(m), read(r), read(FILE)) {
        (Ok(blocks), Ok(library), Ok(materials), Ok(rc), Ok(staged)) => {
            let (lib, bl, rcm) = merge(&library, &blocks, &rc, &staged);
            block_rules::problems(&bl, &lib, &materials, &rcm).into_iter().map(|p| format!("staged scene systems: {p}")).collect()
        }
        (Err(e), ..) | (_, Err(e), ..) | (_, _, Err(e), ..) | (_, _, _, Err(e), _) | (.., Err(e)) => vec![format!("R8 the staged scene systems can't be read: {e}")],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn the_staged_scene_systems_keep_every_rule() {
        let p = problems_at(&root());
        assert!(p.is_empty(), "{p:#?}");
    }

    #[test]
    fn the_merge_adds_staged_assets_and_framing_without_losing_live_fields() {
        let lib = json!({ "count": 1, "categories": [{ "id": "roads", "number": 1, "ref_class": "scene", "assets": [{ "id": "dirt-roads", "name": "Dirt roads" }] }] });
        let blocks = json!({ "scene_categories": ["terrain"], "needs": { "a": [] }, "words": { "terms": { "roads-": ["road*"] } } });
        let rc = json!({ "assets": { "roads-dirt-roads": { "show": "live words" } }, "subjects": { "categories": {} }, "view_audit": { "confirmed": {} } });
        let staged = json!({
            "library": { "categories": [{ "id": "scenes", "name": "Scenes", "ref_class": "scene" }], "assets": { "scenes": [{ "id": "village", "name": "Village" }] }, "staging": { "roads-dirt-roads": "alone" } },
            "blocks": { "scene_categories": ["scenes"], "needs": { "scenes-village": [] }, "terms": { "roads-": ["dirt"] } },
            "ref_classes": { "assets": { "roads-dirt-roads": { "staged": { "kind": "cover" } } }, "view_reasons": { "scenes-village": "why" } }
        });
        let (l, b, r) = merge(&lib, &blocks, &rc, &staged);
        assert_eq!(l["count"], 2);
        assert_eq!(l["categories"][1]["id"], "scenes");
        assert_eq!(l["categories"][1]["number"], 2);
        assert_eq!(l["categories"][1]["assets"][0]["id"], "village");
        assert_eq!(l["categories"][0]["assets"][0]["staging"], "alone");
        assert_eq!(b["scene_categories"], json!(["terrain", "scenes"]));
        assert!(b["needs"]["a"].is_array() && b["needs"]["scenes-village"].is_array());
        assert_eq!(b["words"]["terms"]["roads-"], json!(["road*", "dirt"]));
        assert_eq!(r["assets"]["roads-dirt-roads"]["show"], "live words");
        assert_eq!(r["assets"]["roads-dirt-roads"]["staged"]["kind"], "cover");
        assert_eq!(r["view_audit"]["confirmed"]["scenes-village"], "why");
    }
}
