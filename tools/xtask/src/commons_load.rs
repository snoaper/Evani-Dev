//! Evani.commons load plans (`evani-commons-load/1`; docs/EVANI_COMMONS.md
//! "Load in Evani.dev"): how to open one item in the engine, with every
//! building block under it.
//!
//! A package (`commons export`) is what the website takes; its file list is
//! fixed and checked by the server, so the plan is written beside it, in the
//! same pack output folder: `<package folder>.load.json`. `export` writes it
//! with every package; `commons load-plan <package folder>` writes it for a
//! package made before plans existed (Evani.App runs it the first time the
//! owner presses Load in Evani.dev). A catalogue material is never packed
//! (the website takes library assets only): `commons load-plan --material
//! <id>` writes its plan into the pack output folder on its own.
//!
//! A plan is data, never code: the item's kind, its blocks (the typed graph
//! in catalog/procedural/blocks.json, mixes followed through), and the app
//! that shows it with the exact Cargo features and live params to use. A
//! plan that can't be made is still written, with `ok: false` and every
//! problem, so the reason is never lost; it never stops a package or a send.

use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};

pub const LOAD_FORMAT: &str = "evani-commons-load/1";
/// The app a library item opens in: the server check's own render app.
pub const RENDER_APP: &str = "examples/proc-field/apps/commons-render";
/// The game a catalogue material opens in, and its open-material param.
pub const MATERIAL_GAME: &str = "material-view";
pub const MATERIAL_OPEN: &str = "kit.material_view.cat.open";
const LIB_FEATURE: &str = "evani-procedural-lib/";
/// The app a starter mechanic opens in (docs/MECHANICS.md), the catalogue
/// that lists them, and the param that plays a starter's own script.
pub const MECHANICS_APP: &str = "examples/mechanics/apps/mechanics-zone";
pub const MECHANICS_CATALOGUE: &str = "catalog/mechanics/mechanics.json";
pub const MECHANICS_AUTOPLAY: &str = "kit.mechanics.autoplay";
/// A mechanic is a code item: it has no art style.
pub const MECHANIC_STYLE: &str = "code";
/// The most features a library plan may list (Evani.App's plan check takes 1 to this many).
pub const MAX_FEATURES: usize = 64;
/// The render app's feature a scene's plan lists: the scene opens in the
/// engine's free-fly camera (docs/SCENES.md "Free-fly").
pub const FLY_FEATURE: &str = "fly";

/// One `app.features` name, by the rule our writer, `commons load`,
/// `commons load-scan` and Evani.App's plan check share: a plain Cargo
/// feature name (`[A-Za-z0-9_][A-Za-z0-9_-]{0,79}`), or exactly one
/// `<plain>/<plain>` (Cargo's dependency/feature form, e.g.
/// `evani-procedural-lib/sky-sun-and-moon-discs`). Two slashes or an empty
/// half are refused.
pub fn feature_ok(f: &str) -> bool {
    let plain = |s: &str| {
        let b = s.as_bytes();
        b.len() <= 80 && b.first().is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_') && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_' || *c == b'-')
    };
    match f.split_once('/') {
        Some((a, b)) => plain(a) && plain(b),
        None => plain(f),
    }
}

/// Why a library plan's `app.features` can't be built (none: it can):
/// 1 to [`MAX_FEATURES`] names, each [`feature_ok`], none twice.
pub fn features_problem(features: Option<&Value>) -> Option<String> {
    let Some(list) = features.and_then(Value::as_array) else { return Some("app.features is not a list".into()) };
    if list.is_empty() || list.len() > MAX_FEATURES {
        return Some(format!("app.features lists {} features (it must list 1 to {MAX_FEATURES})", list.len()));
    }
    let mut seen: Vec<&str> = Vec::new();
    for f in list {
        let Some(s) = f.as_str() else { return Some(format!("app.features has a non-name entry {f}")) };
        if !feature_ok(s) {
            return Some(format!("app.features has `{s}`, not a plain feature name or one <crate>/<feature> pair"));
        }
        if seen.contains(&s) {
            return Some(format!("app.features lists `{s}` twice"));
        }
        seen.push(s);
    }
    None
}

/// What makes a plan unusable as a file, whatever the item: its format, its
/// app, and for a library item its features (the plan's own `ok` and
/// `problems` are separate: [`plan_file_problems`]).
pub fn plan_problems(plan: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if plan.get("format").and_then(Value::as_str) != Some(LOAD_FORMAT) {
        out.push(format!("its format is not {LOAD_FORMAT}"));
    }
    let Some(app) = plan.get("app").filter(|a| a.is_object()) else {
        out.push("it names no app".into());
        return out;
    };
    if let Some(g) = app.get("game") {
        if g.as_str() != Some(MATERIAL_GAME) || app.get("params").and_then(|p| p.get(MATERIAL_OPEN)).and_then(Value::as_str).is_none() {
            out.push(format!("a material plan opens {MATERIAL_GAME} with {MATERIAL_OPEN}"));
        }
    } else {
        if app.get("dir").and_then(Value::as_str).is_none_or(str::is_empty) {
            out.push("it names no app folder".into());
        }
        out.extend(features_problem(app.get("features")));
    }
    out
}

/// The catalogue texts a plan is made from (as they are at the package's
/// commit, else in the project).
pub struct Sources<'a> {
    pub library: &'a [u8],
    pub blocks: &'a [u8],
    pub ref_classes: Option<&'a [u8]>,
    pub materials: Option<&'a [u8]>,
}

fn json_of(b: &[u8], what: &str) -> Result<Value, String> {
    serde_json::from_slice(b).map_err(|e| format!("{what} is not valid JSON: {e}"))
}

/// A library asset's entry and its category's ref class.
fn library_entry(lib: &Value, key: &str) -> Option<(Value, Option<String>)> {
    for c in lib.get("categories")?.as_array()? {
        for a in c.get("assets")?.as_array()? {
            if a.get("feature").and_then(Value::as_str) == Some(key) {
                let rc = a.get("ref_class").or_else(|| c.get("ref_class")).and_then(Value::as_str).map(String::from);
                return Some((a.clone(), rc));
            }
        }
    }
    None
}

fn material_row<'a>(mats: &'a Value, id: &str) -> Option<&'a Value> {
    mats.get("rows")?.as_array()?.iter().find(|r| r.get("id").and_then(Value::as_str) == Some(id))
}

/// The item's kind as the Tree shows it: a landscape (a top of the block
/// graph), a scene, a behaviour or an asset.
pub fn kind_of(key: &str, ref_class: Option<&str>, blocks: &Value) -> &'static str {
    if blocks.get("landscapes").and_then(|l| l.get(key)).is_some() {
        "landscape"
    } else {
        match ref_class {
            Some("scene") => "scene",
            Some("behaviour") => "behaviour",
            _ => "asset",
        }
    }
}

/// The behaviour test scene number the render app's `test_scene` takes.
fn test_scene_no(name: &str) -> Option<u32> {
    match name {
        "wind-field" => Some(1),
        "current-channel" => Some(2),
        "pose-set" => Some(3),
        "expression-set" => Some(4),
        _ => None,
    }
}

/// Every block under `key` (depth first, each once): `(blocks, problems)`.
fn walk(key: &str, src: &Value, lib: &Value, mats: Option<&Value>) -> (Vec<Value>, Vec<String>) {
    let mut out: Vec<Value> = Vec::new();
    let mut problems = Vec::new();
    let mut seen: Vec<String> = vec![key.to_string()];
    let mut todo: Vec<(String, Value)> = Vec::new();
    let edges = |id: &str| -> Vec<Value> { src.get("needs").and_then(|n| n.get(id)).and_then(Value::as_array).cloned().unwrap_or_default() };
    for e in edges(key).into_iter().rev() {
        todo.push((key.to_string(), e));
    }
    while let Some((parent, e)) = todo.pop() {
        let Some(id) = e.get("block").and_then(Value::as_str).map(String::from) else { continue };
        if seen.contains(&id) {
            continue;
        }
        seen.push(id.clone());
        let link = e.get("kind").and_then(Value::as_str).unwrap_or("base");
        let mut b = Map::new();
        b.insert("id".into(), json!(id));
        b.insert("parent".into(), json!(parent));
        b.insert("use".into(), json!(link));
        // How a base block joins its parent (merge, part, surface): a grass
        // cover on a merged ground grows on its parent's (commons fly).
        if let Some(j) = e.pointer("/params/join").and_then(Value::as_str).filter(|_| link == "base") {
            b.insert("join".into(), json!(j));
        }
        if let Some(p) = id.strip_prefix("planned:") {
            let name = src.get("planned").and_then(|x| x.get(p)).and_then(|x| x.get("name")).and_then(Value::as_str).unwrap_or(p);
            b.insert("kind".into(), json!("mix"));
            b.insert("name".into(), json!(name));
        } else if let Some(m) = id.strip_prefix("material:") {
            b.insert("kind".into(), json!("material"));
            b.insert("material".into(), json!(m));
            match mats.map(|t| material_row(t, m)) {
                Some(Some(r)) => {
                    b.insert("name".into(), r.get("name").cloned().unwrap_or(json!(m)));
                }
                Some(None) => problems.push(format!("block {id}: the material catalogue has no row `{m}`")),
                None => {
                    b.insert("name".into(), json!(m));
                }
            }
        } else {
            match library_entry(lib, &id) {
                Some((a, _)) => {
                    b.insert("kind".into(), json!("asset"));
                    b.insert("name".into(), a.get("name").cloned().unwrap_or(json!(id)));
                    b.insert("feature".into(), json!(format!("{LIB_FEATURE}{id}")));
                }
                None => problems.push(format!("block {id}: the procedural library (catalog/procedural/library.json) has no asset `{id}`")),
            }
        }
        out.push(Value::Object(b));
        for c in edges(&id).into_iter().rev() {
            todo.push((id.clone(), c));
        }
    }
    (out, problems)
}

/// The plan of library asset `key` in `style`: `package` is the package
/// folder's name and content hash, `engine` its engine commit and whether
/// its patch carries code (a folded round's patch is empty).
pub fn library_plan(src: &Sources, key: &str, style: &str, package: Option<(&str, &str)>, engine: Option<(&str, bool)>) -> Value {
    // A catalogue-material item (`material-soil-dark-loam`) is no library asset: its plan is the material's own.
    if let Some(id) = src.materials.and_then(|m| material_of_item(m, key)) {
        let library_has = serde_json::from_slice::<Value>(src.library).ok().is_some_and(|l| library_entry(&l, key).is_some());
        if !library_has {
            return material_item_plan(src.materials.unwrap_or_default(), key, &id, style, package, engine);
        }
    }
    let mut problems: Vec<String> = Vec::new();
    let lib = json_of(src.library, "catalog/procedural/library.json").unwrap_or_else(|e| {
        problems.push(e);
        Value::Null
    });
    let blocks = json_of(src.blocks, "catalog/procedural/blocks.json").unwrap_or_else(|e| {
        problems.push(e);
        Value::Null
    });
    let mats = src.materials.and_then(|m| serde_json::from_slice::<Value>(m).ok());
    let refs = src.ref_classes.and_then(|r| serde_json::from_slice::<Value>(r).ok());
    let (entry, rc) = match library_entry(&lib, key) {
        Some((a, rc)) => (Some(a), rc),
        None => {
            if !lib.is_null() {
                problems.push(format!("the procedural library has no asset `{key}`"));
            }
            (None, None)
        }
    };
    let kind = kind_of(key, rc.as_deref(), &blocks);
    let name = entry.as_ref().and_then(|a| a.get("name")).and_then(Value::as_str).unwrap_or(key).to_string();
    let (list, more) = walk(key, &blocks, &lib, mats.as_ref());
    problems.extend(more);
    // `compose` always: the render app's load report needs it, and with no links it places the item alone.
    let mut features = vec!["compose".to_string()];
    features.push(format!("{LIB_FEATURE}{key}"));
    for b in &list {
        if let Some(f) = b.get("feature").and_then(Value::as_str)
            && !features.iter().any(|x| x == f)
        {
            features.push(f.to_string());
        }
    }
    // Every scene opens in the engine's free-fly camera, framed on its bounds
    // (docs/SCENES.md "Free-fly"): no camera params, which would take the view back.
    if matches!(kind, "landscape" | "scene") {
        features.push(FLY_FEATURE.to_string());
    }
    // The writer keeps the rule it shares with Evani.App's check: a plan it would refuse is never written as usable.
    problems.extend(features_problem(Some(&json!(features))));
    let mut params = Map::new();
    match kind {
        "landscape" | "scene" => {}
        "behaviour" => {
            let ts = refs.as_ref().and_then(|r| r.get("assets")).and_then(|a| a.get(key)).and_then(|a| a.get("test_scene")).and_then(Value::as_str);
            match ts.and_then(test_scene_no) {
                Some(n) => {
                    params.insert("kit.proc_field.test_scene".into(), json!(n));
                }
                None => problems.push(format!("behaviour `{key}` names no test scene the render app knows (catalog/procedural/ref_classes.json assets.{key}.test_scene)")),
            }
        }
        _ => {
            params.insert("kit.proc_field.cam_free".into(), json!(1));
        }
    }
    json!({
        "format": LOAD_FORMAT,
        "about": "How to open this item in the engine (Evani.dev tab): build `app.dir` for the web with exactly `app.features` (from the engine at `engine.commit` with the package's `engine.patch` applied, when there is one), show it, then set `app.params`. Written by cargo xtask commons export / load-plan; docs/EVANI_COMMONS.md \"Load in Evani.dev\".",
        "ok": problems.is_empty(),
        "problems": problems,
        "item": { "key": key, "style": style, "name": name, "kind": kind },
        "package": package.map(|(f, h)| json!({ "folder": f, "content_hash": h })),
        "engine": engine.map(|(c, code)| json!({ "commit": c, "patch": if code { Some("patch.diff") } else { None } })),
        "blocks": list,
        "app": { "dir": RENDER_APP, "features": features, "params": params },
    })
}

/// The plan of catalogue material `id` in `style` (the material viewer
/// opens it by id).
pub fn material_plan(materials: &[u8], id: &str, style: &str) -> Value {
    let mut problems = Vec::new();
    let mats = json_of(materials, "catalog/materials/materials.json").unwrap_or_else(|e| {
        problems.push(e);
        Value::Null
    });
    let name = match material_row(&mats, id) {
        Some(r) => r.get("name").and_then(Value::as_str).unwrap_or(id).to_string(),
        None => {
            if !mats.is_null() {
                problems.push(format!("the material catalogue (catalog/materials/materials.json) has no row `{id}`"));
            }
            id.to_string()
        }
    };
    json!({
        "format": LOAD_FORMAT,
        "about": "How to open this material in the engine (Evani.dev tab): load the engine game `app.game`, then set `app.params`. Written by cargo xtask commons load-plan --material; docs/EVANI_COMMONS.md \"Load in Evani.dev\".",
        "ok": problems.is_empty(),
        "problems": problems,
        "item": { "key": format!("material:{id}"), "style": style, "name": name, "kind": "material" },
        "package": Value::Null,
        "engine": Value::Null,
        "blocks": [],
        "app": { "game": MATERIAL_GAME, "features": [], "params": { MATERIAL_OPEN: id } },
    })
}

/// A catalogue name as a pack key's tail: lowercase letters and digits, runs
/// of anything else as one dash ("Soil, dark loam" -> "soil-dark-loam").
pub fn name_slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

/// The catalogue material a pack key (`material-<name slug>`) is the heap of
/// (`material-soil-dark-loam` -> `ground.soil.loam`); none: it names no row.
/// The long key form the tab also writes, `material-<category>-<subcategory>-<name>`
/// (`material-land-soil-soil-dark-loam`), is the same heap (`material_key_form`).
pub fn material_of_item(materials: &[u8], key: &str) -> Option<String> {
    material_key_form(materials, key).map(|(id, _)| id)
}

/// The one mapping of a pack's material key, in either spelling the tab writes: the
/// short `material-<name slug>` (`material-soil-dark-loam`) or the long
/// `material-<category>-<subcategory>-<name slug>` (`material-land-soil-soil-dark-loam`).
/// Gives the catalogue row's id and the short key both spellings count as; none:
/// it names no row. Load-plans and the export's triangle counter both go through here.
pub fn material_key_form(materials: &[u8], key: &str) -> Option<(String, String)> {
    let tail = key.strip_prefix("material-").filter(|t| !t.is_empty())?;
    let mats: Value = serde_json::from_slice(materials).ok()?;
    let rows = mats.get("rows")?.as_array()?;
    let field = |r: &Value, k: &str| r.get(k).and_then(Value::as_str).map(String::from);
    let found = |r: &Value| Some((field(r, "id")?, format!("material-{}", name_slug(&field(r, "name")?))));
    // The short form wins over a long one that happens to spell the same.
    if let Some(hit) = rows.iter().find(|r| field(r, "name").is_some_and(|n| name_slug(&n) == tail)) {
        return found(hit);
    }
    rows.iter()
        .find(|r| {
            let slug = field(r, "name").map(|n| name_slug(&n)).unwrap_or_default();
            let cat = field(r, "category").map(|c| name_slug(&c)).unwrap_or_default();
            let sub = field(r, "subcategory").map(|s| name_slug(&s)).unwrap_or_default();
            !slug.is_empty() && format!("{cat}-{sub}-{slug}") == tail
        })
        .and_then(found)
}

/// The plan of a packed material item: the material viewer opens the
/// catalogue material `id` (the same plan `load-plan --material` writes),
/// beside the package it belongs to: `item.asset` is the package's asset key,
/// so a plan that no longer matches its package is still found stale.
pub fn material_item_plan(materials: &[u8], asset: &str, id: &str, style: &str, package: Option<(&str, &str)>, engine: Option<(&str, bool)>) -> Value {
    let mut plan = material_plan(materials, id, style);
    plan["item"]["asset"] = json!(asset);
    plan["package"] = package.map_or(Value::Null, |(f, h)| json!({ "folder": f, "content_hash": h }));
    plan["engine"] = engine.map_or(Value::Null, |(c, code)| json!({ "commit": c, "patch": if code { Some("patch.diff") } else { None } }));
    plan
}

fn mechanic_row<'a>(cat: &'a Value, id: &str) -> Option<&'a Value> {
    cat.get("mechanics")?.as_array()?.iter().find(|m| m.get("id").and_then(Value::as_str) == Some(id))
}

/// Why starter `id` can't be planned or loaded: the catalogue lists it but the
/// crate has no feature for it (`built`: evani_guide::mechanics::built), so
/// there is nothing to build. Said in plain words with the starters there
/// are; `None`: it is built.
pub fn mechanic_not_built(built: &[String], id: &str) -> Option<String> {
    if built.iter().any(|b| b == id) {
        return None;
    }
    let have = if built.is_empty() { "none".to_string() } else { built.join(", ") };
    Some(format!("the starter mechanic `{id}` is in the catalogue but not built yet (crates/evani-mechanics has no `{id}` feature); the starters built: {have}"))
}

/// The plan of starter mechanic `id` (catalog/mechanics/mechanics.json): the
/// mechanics zone built with the starter's one feature. A mechanic is code
/// only: no package, no blocks, no art style. `built` is the starters the
/// crate has: a catalogue starter that is not built yet gets a plan that says
/// so (`ok: false`), never one that sends a load into a build that can't work.
pub fn mechanic_plan(catalogue: &[u8], built: &[String], id: &str) -> Value {
    let mut problems = Vec::new();
    let cat = json_of(catalogue, MECHANICS_CATALOGUE).unwrap_or_else(|e| {
        problems.push(e);
        Value::Null
    });
    let row = mechanic_row(&cat, id);
    if row.is_none() && !cat.is_null() {
        problems.push(format!("the mechanics catalogue ({MECHANICS_CATALOGUE}) has no mechanic `{id}`"));
    }
    if row.is_some() {
        problems.extend(mechanic_not_built(built, id));
    }
    let name = row.and_then(|r| r.get("name")).and_then(Value::as_str).unwrap_or(id).to_string();
    let feature = row.and_then(|r| r.get("feature")).and_then(Value::as_str).map_or_else(|| format!("evani-mechanics/{id}"), String::from);
    let features = json!([feature]);
    problems.extend(features_problem(Some(&features)));
    json!({
        "format": LOAD_FORMAT,
        "about": "How to open this starter mechanic in the engine (Evani.dev tab): build `app.dir` for the web with exactly `app.features`, show it, then set `app.params` (1 instead of 0 plays the starter's own script: the automatic run). Written by cargo xtask commons load-plan --mechanic; docs/MECHANICS.md.",
        "ok": problems.is_empty(),
        "problems": problems,
        "item": { "key": format!("mechanic:{id}"), "style": MECHANIC_STYLE, "name": name, "kind": "mechanic" },
        "package": Value::Null,
        "engine": Value::Null,
        "blocks": [],
        "app": { "dir": MECHANICS_APP, "features": features, "params": { MECHANICS_AUTOPLAY: 0 } },
    })
}

/// Where a mechanic's plan goes, in the pack output folder.
pub fn mechanic_plan_path(out: &Path, id: &str) -> PathBuf {
    out.join(format!("mechanic.{id}@{MECHANIC_STYLE}.load.json"))
}

/// What a mechanic's load check found wrong in the zone app's `evani-load`
/// line (none: it loaded and its automatic run met the catalogue's marks):
/// the starter compiled in, the script ended, the player moved as far, as
/// many boxes were knocked over and (where asked) it stood on a box, and no
/// error was logged.
pub fn mechanic_problems(plan: &Value, catalogue: &[u8], report: &Value) -> Vec<String> {
    let id = plan.pointer("/item/key").and_then(Value::as_str).and_then(|k| k.strip_prefix("mechanic:")).unwrap_or("");
    let cat: Value = serde_json::from_slice(catalogue).unwrap_or(Value::Null);
    let Some(row) = mechanic_row(&cat, id) else { return vec![format!("the mechanics catalogue has no mechanic `{id}`")] };
    let mut out = Vec::new();
    if !report.get("compiled").and_then(Value::as_array).is_some_and(|a| a.iter().any(|c| c.as_str() == Some(id))) {
        out.push(format!("the build has no `{id}` (its evani-mechanics feature didn't compile it in)"));
    }
    let run = report.get("run").cloned().unwrap_or(Value::Null);
    if run.get("mechanic").and_then(Value::as_str) != Some(id) || run.get("done").and_then(Value::as_bool) != Some(true) {
        out.push(format!("the automatic run of `{id}` did not play to its end"));
    } else {
        let num = |v: &Value, k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        let marks = row.get("run").cloned().unwrap_or(Value::Null);
        for (k, what) in [("moved_m", "the player moved"), ("boxes_knocked", "boxes were knocked over")] {
            if num(&run, k) < num(&marks, k) {
                out.push(format!("{what}: {} (the catalogue's mark is {})", num(&run, k), num(&marks, k)));
            }
        }
        if marks.get("landed_on_box").and_then(Value::as_bool) == Some(true) && run.get("landed_on_box").and_then(Value::as_bool) != Some(true) {
            out.push("the player never stood on a box".into());
        }
    }
    for e in report.get("errors").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
        out.push(format!("logged error: {e}"));
    }
    out
}

/// What a mechanic's automatic run did, beside the catalogue's marks, in one
/// line. `commons load` prints it before its verdict, so a load log shows the
/// run that was held to the marks (a quiet "loaded" proved nothing to a
/// reader).
pub fn mechanic_run_line(plan: &Value, catalogue: &[u8], report: &Value) -> String {
    let id = plan.pointer("/item/key").and_then(Value::as_str).and_then(|k| k.strip_prefix("mechanic:")).unwrap_or("");
    let cat: Value = serde_json::from_slice(catalogue).unwrap_or(Value::Null);
    let marks = mechanic_row(&cat, id).and_then(|r| r.get("run")).cloned().unwrap_or(Value::Null);
    let run = report.get("run").cloned().unwrap_or(Value::Null);
    let num = |v: &Value, k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    let mut s = format!(
        "automatic run: moved {} m (mark {}), boxes knocked over {} (mark {})",
        num(&run, "moved_m"),
        num(&marks, "moved_m"),
        num(&run, "boxes_knocked"),
        num(&marks, "boxes_knocked")
    );
    if marks.get("landed_on_box").and_then(Value::as_bool) == Some(true) {
        s.push_str(if run.get("landed_on_box").and_then(Value::as_bool) == Some(true) { ", stood on a box: yes (asked)" } else { ", stood on a box: no (asked)" });
    }
    if let Some(c) = run.get("checksum").and_then(Value::as_str) {
        s.push_str(&format!(", checksum {c}"));
    }
    if run.get("done").and_then(Value::as_bool) != Some(true) {
        s.push_str(", the script did not end");
    }
    s
}

/// A material's catalogue id from its id or its exact name (the Tree knows
/// some materials by name only); unknown: as given (its plan then says so).
pub fn material_id(materials: &[u8], id_or_name: &str) -> String {
    let mats: Value = serde_json::from_slice(materials).unwrap_or(Value::Null);
    if material_row(&mats, id_or_name).is_some() {
        return id_or_name.to_string();
    }
    let want = id_or_name.trim().to_lowercase();
    mats.get("rows")
        .and_then(Value::as_array)
        .and_then(|rows| rows.iter().find(|r| r.get("name").and_then(Value::as_str).is_some_and(|n| n.to_lowercase() == want)))
        .and_then(|r| r.get("id").and_then(Value::as_str))
        .map_or_else(|| id_or_name.to_string(), String::from)
}

/// Where a package's plan goes: beside its folder.
pub fn plan_path(pkg_dir: &Path) -> PathBuf {
    let name = pkg_dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    pkg_dir.with_file_name(format!("{name}.load.json"))
}

/// Where a material's plan goes, in the pack output folder.
pub fn material_plan_path(out: &Path, id: &str, style: &str) -> PathBuf {
    out.join(format!("material.{id}@{style}.load.json"))
}

pub fn write(path: &Path, plan: &Value) -> Result<(), String> {
    let text = format!("{}\n", serde_json::to_string_pretty(plan).map_err(|e| e.to_string())?);
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// One line for the export report and the command's output.
pub fn summary(path: &Path, plan: &Value) -> String {
    let n = plan.get("blocks").and_then(Value::as_array).map_or(0, Vec::len);
    let kind = plan.pointer("/item/kind").and_then(Value::as_str).unwrap_or("?");
    if plan.get("ok").and_then(Value::as_bool) == Some(true) {
        format!("load plan: {} ({kind}, {n} block{})", path.display(), if n == 1 { "" } else { "s" })
    } else {
        let p: Vec<&str> = plan.get("problems").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        format!("load plan NOT usable ({}): {}; the package and its sending are not affected", path.display(), p.join("; "))
    }
}

/// A catalogue file at `commit` (else as it is in the project).
pub fn source_at(root: &Path, commit: Option<&str>, rel: &str) -> Option<Vec<u8>> {
    commit.and_then(|c| crate::commons::git_show_pub(root, c, rel)).or_else(|| std::fs::read(root.join(rel)).ok())
}

/// The plan of a package folder, from its commons.json.
pub fn package_plan(root: &Path, dir: &Path) -> Result<Value, String> {
    let text = std::fs::read(dir.join("commons.json")).map_err(|e| format!("{}: no commons.json ({e}): not a package folder", dir.display()))?;
    let m: Value = serde_json::from_slice(&text).map_err(|e| format!("{}/commons.json: {e}", dir.display()))?;
    let key = m.pointer("/asset/key").and_then(Value::as_str).ok_or("commons.json has no asset.key")?;
    let style = m.pointer("/asset/style").and_then(Value::as_str).unwrap_or("photoreal");
    let round = m.pointer("/version/commit").and_then(Value::as_str);
    let engine = m.pointer("/engine/commit").and_then(Value::as_str);
    let code = m.pointer("/code/paths").and_then(Value::as_array).is_some_and(|p| !p.is_empty());
    let at = round.or(engine);
    let lib = source_at(root, at, "catalog/procedural/library.json").unwrap_or_default();
    let blocks = source_at(root, at, "catalog/procedural/blocks.json").unwrap_or_default();
    let refs = source_at(root, at, "catalog/procedural/ref_classes.json");
    let mats = source_at(root, at, "catalog/materials/materials.json");
    let src = Sources { library: &lib, blocks: &blocks, ref_classes: refs.as_deref(), materials: mats.as_deref() };
    let folder = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let hash = m.get("content_hash").and_then(Value::as_str).unwrap_or("");
    Ok(library_plan(&src, key, style, Some((&folder, hash)), engine.map(|e| (e, code))))
}

/// The package folder a plan sits beside (`<folder>.load.json` -> `<folder>`).
pub fn package_of_plan(plan: &Path) -> Option<PathBuf> {
    let name = plan.file_name()?.to_str()?;
    name.strip_suffix(".load.json").filter(|n| !n.starts_with("material.") && !n.starts_with("mechanic.")).map(|n| plan.with_file_name(n))
}

/// Why a package's plan no longer matches its package (none: it does):
/// another folder, content hash, asset or style than the package's own.
pub fn stale_problem(plan: &Value, pkg_dir: &Path) -> Option<String> {
    let m: Value = serde_json::from_slice(&std::fs::read(pkg_dir.join("commons.json")).ok()?).ok()?;
    let folder = pkg_dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let want = |p: &str| m.pointer(p).and_then(Value::as_str).unwrap_or("");
    let has = |p: &str| plan.pointer(p).and_then(Value::as_str).unwrap_or("");
    if has("/package/folder") != folder {
        return Some(format!("it is for package `{}`, not `{folder}`", has("/package/folder")));
    }
    if has("/package/content_hash") != want("/content_hash") {
        return Some("its package was packed again since it was written (another content hash)".into());
    }
    // A material item's plan keeps the material's own key and names the package's asset beside it.
    let item = if plan.pointer("/item/kind").and_then(Value::as_str) == Some("material") { has("/item/asset") } else { has("/item/key") };
    if item != want("/asset/key") || has("/item/style") != m.pointer("/asset/style").and_then(Value::as_str).unwrap_or("photoreal") {
        return Some(format!("it names `{item}@{}`, not the package's asset", has("/item/style")));
    }
    if let Some(p) = no_fly_problem(plan) {
        return Some(p);
    }
    None
}

/// A scene's plan that doesn't open it in free-fly (written before free-fly,
/// docs/SCENES.md "Free-fly"): `commons load-scan --repair` writes it anew.
pub fn no_fly_problem(plan: &Value) -> Option<String> {
    let scene = matches!(plan.pointer("/item/kind").and_then(Value::as_str), Some("landscape" | "scene"));
    let flies = plan.pointer("/app/features").and_then(Value::as_array).is_some_and(|a| a.iter().any(|f| f.as_str() == Some(FLY_FEATURE)));
    (scene && !flies).then(|| format!("it opens a scene without the free-fly camera (app.features lacks `{FLY_FEATURE}`): written before free-fly"))
}

/// Everything wrong with the plan file at `path` (none: it loads as far as
/// the plan goes): unreadable, the shape rules ([`plan_problems`]), the
/// plan's own `ok: false`, and for a package's plan, a stale one.
pub fn plan_file_problems(path: &Path) -> Vec<String> {
    let plan: Value = match std::fs::read(path).map_err(|e| e.to_string()).and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string())) {
        Ok(p) => p,
        Err(e) => return vec![format!("its load plan can't be read ({e})")],
    };
    let mut out = plan_problems(&plan);
    if plan.get("ok").and_then(Value::as_bool) != Some(true) {
        let p: Vec<&str> = plan.get("problems").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        out.push(format!("it says it can't be loaded: {}", if p.is_empty() { "no reason given".into() } else { p.join("; ") }));
    }
    if let Some(dir) = package_of_plan(path).filter(|d| d.join("commons.json").is_file()) {
        out.extend(stale_problem(&plan, &dir));
    }
    out
}

/// Write a plan anew from what it belongs to: a package's from the package
/// (`commons.json`), a material's from the material catalogue.
pub fn repair(root: &Path, path: &Path) -> Result<Value, String> {
    let plan = match package_of_plan(path) {
        Some(dir) => package_plan(root, &dir)?,
        None => {
            let old: Value = std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if let Some(id) = name.strip_prefix("mechanic.").and_then(|n| n.strip_suffix(".load.json")).map(|n| n.rsplit_once('@').map_or(n, |(id, _)| id)) {
                let cat = std::fs::read(root.join(MECHANICS_CATALOGUE)).map_err(|e| format!("{MECHANICS_CATALOGUE}: {e}"))?;
                let plan = mechanic_plan(&cat, &evani_guide::mechanics::built(root), id);
                write(path, &plan)?;
                return Ok(plan);
            }
            let id_style = name.strip_prefix("material.").and_then(|n| n.strip_suffix(".load.json")).ok_or_else(|| format!("{}: neither a package's plan nor a material's", path.display()))?;
            let (slug, style) = id_style.rsplit_once('@').unwrap_or((id_style, "photoreal"));
            let id = old.pointer("/app/params").and_then(|p| p.get(MATERIAL_OPEN)).and_then(Value::as_str).unwrap_or(slug).to_string();
            let mats = std::fs::read(root.join("catalog/materials/materials.json")).map_err(|e| format!("catalog/materials/materials.json: {e}"))?;
            material_plan(&mats, &material_id(&mats, &id), style)
        }
    };
    write(path, &plan)?;
    Ok(plan)
}

/// `cargo xtask commons load-scan [--repair] [<pack output folder>...]`
/// (default `evani/commons/out`): every package and material plan there,
/// checked by the same rules Evani.App's load uses. A package with no plan,
/// or a plan that is unreadable, breaks the shape or `app.features` rule,
/// says it can't be loaded or no longer matches its package, is listed;
/// `--repair` writes each anew (packages are never changed) and checks it
/// again. Fails while any plan is still bad. Last line: `{"checked", "bad",
/// "features_bad", "repaired", "still_bad"}`.
pub fn cmd_scan(root: &Path, args: &[String]) -> Result<(), String> {
    let repair_on = args.iter().any(|a| a == "--repair");
    let mut dirs: Vec<PathBuf> = args.iter().filter(|a| !a.starts_with("--")).map(|a| if Path::new(a).is_absolute() { PathBuf::from(a) } else { root.join(a) }).collect();
    if dirs.is_empty() {
        dirs.push(root.join("evani/commons/out"));
    }
    let (mut checked, mut bad, mut features_bad, mut repaired, mut still) = (0usize, 0usize, 0usize, 0usize, 0usize);
    for d in &dirs {
        let mut plans: Vec<PathBuf> = Vec::new();
        let rd = std::fs::read_dir(d).map_err(|e| format!("{}: {e}", d.display()))?;
        let mut entries: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
        entries.sort();
        for p in entries {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if p.is_dir() && p.join("commons.json").is_file() {
                plans.push(plan_path(&p));
            } else if (name.starts_with("material.") || name.starts_with("mechanic.")) && name.ends_with(".load.json") {
                plans.push(p);
            }
        }
        for path in plans {
            checked += 1;
            let shown = path.strip_prefix(root).unwrap_or(&path).display().to_string().replace('\\', "/");
            let probs = if path.is_file() { plan_file_problems(&path) } else { vec!["it has no load plan yet".into()] };
            if probs.is_empty() {
                continue;
            }
            bad += 1;
            if probs.iter().any(|p| p.contains("app.features")) {
                features_bad += 1;
            }
            println!("load-scan: {shown}: {}", probs.join("; "));
            if !repair_on {
                still += 1;
                continue;
            }
            let after = match repair(root, &path) {
                Ok(_) => plan_file_problems(&path),
                Err(e) => vec![e],
            };
            if after.is_empty() {
                repaired += 1;
                println!("load-scan: {shown}: written anew, usable");
            } else {
                still += 1;
                println!("load-scan: {shown}: STILL NOT usable: {}", after.join("; "));
            }
        }
    }
    println!("load-scan: {checked} plan(s) checked, {bad} bad ({features_bad} on app.features), {repaired} repaired, {still} still bad");
    println!("{}", json!({ "checked": checked, "bad": bad, "features_bad": features_bad, "repaired": repaired, "still_bad": still }));
    if still > 0 { Err(format!("commons load-scan: {still} load plan(s) not usable{}", if repair_on { "" } else { " (run it with --repair)" })) } else { Ok(()) }
}

/// What a load check found wrong in one native run's `evani-load` line
/// (none: the item loaded with its blocks).
pub fn load_problems(plan: &Value, report: &Value) -> Vec<String> {
    let list = |k: &str| -> Vec<String> { report.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect()).unwrap_or_default() };
    let (compiled, roots, placed, errors) = (list("compiled"), list("roots"), list("placed"), list("errors"));
    let key = plan.pointer("/item/key").and_then(Value::as_str).unwrap_or("");
    let mut out = Vec::new();
    if !compiled.iter().any(|c| c == key) {
        out.push(format!("the build has no `{key}` (its library feature didn't compile it in)"));
    }
    if roots != [key.to_string()] {
        out.push(format!("the top item is {roots:?}, not `{key}` alone"));
    }
    if !placed.iter().any(|p| p == key) {
        out.push(format!("the field never placed `{key}`"));
    }
    for b in plan.get("blocks").and_then(Value::as_array).into_iter().flatten() {
        if b.get("kind").and_then(Value::as_str) == Some("asset") {
            let id = b.get("id").and_then(Value::as_str).unwrap_or("");
            if !compiled.iter().any(|c| c == id) {
                out.push(format!("block `{id}` is not in the build"));
            }
        }
    }
    // A scene opens in free-fly with no character (docs/SCENES.md "Free-fly").
    let scene = matches!(plan.pointer("/item/kind").and_then(Value::as_str), Some("landscape" | "scene"));
    if scene && report.get("camera").and_then(Value::as_str) != Some("free-fly") {
        out.push(format!("the scene did not open in the free-fly camera (camera `{}`): its build lacks the `{FLY_FEATURE}` feature, or a camera param took the view", report.get("camera").and_then(Value::as_str).unwrap_or("none")));
    }
    for e in errors {
        out.push(format!("logged error: {e}"));
    }
    out
}

/// A material plan's check: its row is in the catalogue and the material
/// viewer compiles its recipe (`[materials] recipes` of its evani.toml).
pub fn material_problems(plan: &Value, materials: &[u8], viewer_toml: &str) -> Vec<String> {
    let id = plan.pointer("/app/params").and_then(|p| p.get(MATERIAL_OPEN)).and_then(Value::as_str).unwrap_or("");
    let mats: Value = serde_json::from_slice(materials).unwrap_or(Value::Null);
    let Some(row) = material_row(&mats, id) else { return vec![format!("the material catalogue has no row `{id}`")] };
    let recipe = row.get("recipe").and_then(Value::as_str).unwrap_or("");
    let listed = viewer_toml
        .parse::<toml::Table>()
        .ok()
        .and_then(|t| t.get("materials").and_then(|m| m.get("recipes")).and_then(|r| r.as_array()).map(|a| a.iter().any(|x| x.as_str() == Some(recipe))))
        .unwrap_or(false);
    if listed { Vec::new() } else { vec![format!("the material viewer doesn't compile recipe `{recipe}` (apps/{MATERIAL_GAME}/evani.toml [materials] recipes)")] }
}

/// `cargo xtask commons load <plan>...`: load each plan in the engine. A
/// library item: the render app built natively with exactly the plan's
/// features and run headless (60 frames); its `evani-load` line must show
/// the item as the one top item, placed, every asset block compiled in and
/// no error logged. A material: its catalogue row and the viewer's recipe.
pub fn cmd_load(root: &Path, args: &[String]) -> Result<(), String> {
    let plans: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    if plans.is_empty() {
        return Err("commons load <plan.load.json | package folder>... [--no-repair]".into());
    }
    let repair_on = !args.iter().any(|a| a == "--no-repair");
    let mut failed = 0;
    for p in plans {
        let given = if Path::new(p).is_absolute() { PathBuf::from(p) } else { root.join(p) };
        // A package folder loads through its plan beside it.
        let path = if given.join("commons.json").is_file() { plan_path(&given) } else { given };
        // A missing, stale or unusable plan is written anew from its package (or the material catalogue) first: never "pack it again".
        if repair_on {
            let why = if path.is_file() { plan_file_problems(&path) } else { vec!["it has no load plan yet".into()] };
            let can = package_of_plan(&path).is_some_and(|d| d.join("commons.json").is_file()) || path.file_name().is_some_and(|n| n.to_string_lossy().starts_with("material.") || n.to_string_lossy().starts_with("mechanic."));
            if !why.is_empty() && can {
                let after = repair(root, &path).map(|_| plan_file_problems(&path)).unwrap_or_else(|e| vec![e]);
                println!("commons load: {}: {}; written anew{}", path.display(), why.join("; "), if after.is_empty() { String::new() } else { format!(", still not usable: {}", after.join("; ")) });
            }
        }
        let plan: Value = serde_json::from_slice(&std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?).map_err(|e| format!("{}: {e}", path.display()))?;
        let key = plan.pointer("/item/key").and_then(Value::as_str).unwrap_or("?").to_string();
        let shape = plan_problems(&plan);
        // A mechanic's plan from before the starter left the crate (or from another engine) may still say ok: refused in plain words, never as a failed build.
        let not_built = if plan.pointer("/item/kind").and_then(Value::as_str) == Some("mechanic") { mechanic_not_built(&evani_guide::mechanics::built(root), key.strip_prefix("mechanic:").unwrap_or(&key)) } else { None };
        let problems: Vec<String> = if plan.get("ok").and_then(Value::as_bool) != Some(true) {
            plan.get("problems").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(|s| format!("plan: {s}")).collect()).unwrap_or_default()
        } else if !shape.is_empty() {
            shape.into_iter().map(|s| format!("plan: {s}")).collect()
        } else if plan.pointer("/app/game").and_then(Value::as_str) == Some(MATERIAL_GAME) {
            let mats = std::fs::read(root.join("catalog/materials/materials.json")).map_err(|e| e.to_string())?;
            let toml = std::fs::read_to_string(root.join(format!("apps/{MATERIAL_GAME}/evani.toml"))).map_err(|e| e.to_string())?;
            material_problems(&plan, &mats, &toml)
        } else if let Some(why) = not_built {
            vec![why]
        } else {
            let features: Vec<&str> = plan.pointer("/app/features").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
            let dir = plan.pointer("/app/dir").and_then(Value::as_str).unwrap_or(RENDER_APP);
            let ws = root.join(dir).join("../..");
            // The app's own package name (the render app, or the mechanics zone).
            let pkg = std::fs::read_to_string(root.join(dir).join("Cargo.toml")).ok().and_then(|t| t.parse::<toml::Table>().ok()).and_then(|t| t.get("package").and_then(|p| p.get("name")).and_then(|n| n.as_str()).map(String::from)).unwrap_or_else(|| "evani-commons-render".into());
            let mechanic = plan.pointer("/item/kind").and_then(Value::as_str) == Some("mechanic");
            let out = std::process::Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
                .current_dir(&ws)
                .args(["run", "-q", "-p", &pkg, "--features", &features.join(",")])
                .output()
                .map_err(|e| format!("cargo run: {e}"))?;
            let text = String::from_utf8_lossy(&out.stdout);
            match text.lines().rev().find_map(|l| l.strip_prefix("evani-load ")) {
                Some(line) => match serde_json::from_str::<Value>(line) {
                    Ok(r) if mechanic => {
                        let cat = std::fs::read(root.join(MECHANICS_CATALOGUE)).unwrap_or_default();
                        println!("commons load: {key}: {}", mechanic_run_line(&plan, &cat, &r));
                        mechanic_problems(&plan, &cat, &r)
                    }
                    Ok(r) => load_problems(&plan, &r),
                    Err(e) => vec![format!("its evani-load line is not JSON: {e}")],
                },
                None => {
                    let err = String::from_utf8_lossy(&out.stderr);
                    let tail: Vec<&str> = err.lines().rev().take(12).collect::<Vec<_>>().into_iter().rev().collect();
                    vec![format!("the render app gave no evani-load line (exit {:?}): {}", out.status.code(), tail.join(" | "))]
                }
            }
        };
        if problems.is_empty() {
            let n = plan.get("blocks").and_then(Value::as_array).map_or(0, Vec::len);
            println!("commons load: {key}: loaded ({} with {n} block{})", plan.pointer("/item/kind").and_then(Value::as_str).unwrap_or("?"), if n == 1 { "" } else { "s" });
        } else {
            failed += 1;
            println!("commons load: {key}: NOT loaded: {}", problems.join("; "));
        }
    }
    if failed > 0 { Err(format!("commons load: {failed} plan(s) did not load")) } else { Ok(()) }
}

/// Where a material's or mechanic's plan goes without `--out` or `--plan`:
/// the engine's `evani/commons/out`, or in an engine pack (read-only; Evani.App
/// sets `EVANI_STATE_DIR`) `<state>/commons/out`.
fn default_plan_out() -> PathBuf {
    plan_out_for(std::env::var_os("EVANI_STATE_DIR").filter(|v| !v.is_empty()).map(PathBuf::from))
}

fn plan_out_for(state: Option<PathBuf>) -> PathBuf {
    state.map_or_else(|| PathBuf::from("evani/commons/out"), |s| s.join("commons").join("out"))
}

/// `cargo xtask commons load-plan <package folder>` | `--material <id> [--style s] [--out <folder>]`.
/// The last line printed is `{"ok", "plan", "problems"}` (Evani.App reads it).
pub fn cmd(root: &Path, args: &[String]) -> Result<(), String> {
    let opt = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let at = |p: PathBuf| if p.is_absolute() { p } else { root.join(p) };
    let (path, plan) = if let Some(m) = opt("--material") {
        let style = opt("--style").unwrap_or_else(|| "photoreal".into());
        let out = at(opt("--out").map(PathBuf::from).unwrap_or_else(default_plan_out));
        let mats = std::fs::read(root.join("catalog/materials/materials.json")).map_err(|e| format!("catalog/materials/materials.json: {e}"))?;
        let id = material_id(&mats, &m);
        let path = opt("--plan").map(|p| at(PathBuf::from(p))).unwrap_or_else(|| material_plan_path(&out, &id, &style));
        (path, material_plan(&mats, &id, &style))
    } else if let Some(m) = opt("--mechanic") {
        let out = at(opt("--out").map(PathBuf::from).unwrap_or_else(default_plan_out));
        let cat = std::fs::read(root.join(MECHANICS_CATALOGUE)).map_err(|e| format!("{MECHANICS_CATALOGUE}: {e}"))?;
        let path = opt("--plan").map(|p| at(PathBuf::from(p))).unwrap_or_else(|| mechanic_plan_path(&out, &m));
        (path, mechanic_plan(&cat, &evani_guide::mechanics::built(root), &m))
    } else if let Some(p) = opt("--plan") {
        let dir = args.iter().find(|a| !a.starts_with("--") && **a != p).ok_or("commons load-plan <package folder> --plan <path>")?;
        let dir = at(PathBuf::from(dir));
        (at(PathBuf::from(p)), package_plan(root, &dir)?)
    } else {
        let dir = args.iter().find(|a| !a.starts_with("--")).ok_or("commons load-plan <package folder> | --material <id> [--style <s>] [--out <folder>]")?;
        let dir = PathBuf::from(dir);
        let dir = if dir.is_absolute() { dir } else { root.join(dir) };
        (plan_path(&dir), package_plan(root, &dir)?)
    };
    write(&path, &plan)?;
    println!("{}", summary(&path, &plan));
    println!("{}", json!({ "ok": plan.get("ok"), "plan": path.display().to_string(), "problems": plan.get("problems") }));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIB: &str = include_str!("../../../catalog/procedural/library.json");
    const BLOCKS: &str = include_str!("../../../catalog/procedural/blocks.json");
    const REFS: &str = include_str!("../../../catalog/procedural/ref_classes.json");
    const MATS: &str = include_str!("../../../catalog/materials/materials.json");
    // The material viewer's evani.toml is not in the engine pack, so a test never reads it (engine_pack's files_members_reach_outside_their_folder test):
    // a stand-in that lists the one recipe the material under test needs.
    fn viewer_listing(id: &str) -> String {
        let mats: Value = serde_json::from_slice(MATS.as_bytes()).unwrap();
        let recipe = material_row(&mats, id).and_then(|r| r.get("recipe")).and_then(Value::as_str).unwrap().to_string();
        format!("[materials]
recipes = [\"{recipe}\"]
")
    }

    fn src() -> Sources<'static> {
        Sources { library: LIB.as_bytes(), blocks: BLOCKS.as_bytes(), ref_classes: Some(REFS.as_bytes()), materials: Some(MATS.as_bytes()) }
    }
    fn plan(key: &str) -> Value {
        library_plan(&src(), key, "photoreal", Some(("x@photoreal-000000000000", "sha256:0")), Some(("0123456789abcdef0123456789abcdef01234567", false)))
    }
    fn features(p: &Value) -> Vec<String> {
        p.pointer("/app/features").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect()).unwrap_or_default()
    }

    /// A landscape (a top of the block graph): every block under it, mixes
    /// followed through, its asset blocks compiled in with composition on.
    #[test]
    fn a_landscape_plan_lists_its_whole_block_tree_and_builds_it_with_composition() {
        let blocks: Value = serde_json::from_str(BLOCKS).unwrap();
        let key = blocks["landscapes"].as_object().unwrap().keys().find(|k| blocks["needs"].get(k.as_str()).and_then(Value::as_array).is_some_and(|a| !a.is_empty())).unwrap().clone();
        let p = plan(&key);
        assert_eq!(p["ok"], json!(true), "{p:#}");
        assert_eq!(p["item"]["kind"], json!("landscape"));
        let f = features(&p);
        assert_eq!(f[0], "compose");
        assert_eq!(f[1], format!("{LIB_FEATURE}{key}"));
        let list = p["blocks"].as_array().unwrap();
        assert!(!list.is_empty());
        for b in list {
            match b["kind"].as_str().unwrap() {
                "asset" => assert!(f.contains(&format!("{LIB_FEATURE}{}", b["id"].as_str().unwrap())), "{b}"),
                "mix" | "material" => assert!(b.get("feature").is_none(), "{b}"),
                k => panic!("kind {k}"),
            }
        }
        // Every direct need is listed (once: a block shared in the tree sits under the first parent that reaches it).
        for e in blocks["needs"][&key].as_array().unwrap() {
            assert_eq!(list.iter().filter(|b| b["id"] == e["block"]).count(), 1, "{e}");
        }
        assert_eq!(p["app"]["dir"], json!(RENDER_APP));
        // A scene opens in free-fly: the `fly` feature and no camera param that would take the view back.
        assert_eq!(f.last().map(String::as_str), Some(FLY_FEATURE));
        assert_eq!(p["app"]["params"], json!({}), "{p:#}");
        assert_eq!(no_fly_problem(&p), None);
        let mut old = p.clone();
        old["app"]["features"] = json!(["compose", format!("{LIB_FEATURE}{key}")]);
        assert!(no_fly_problem(&old).is_some_and(|w| w.contains("free-fly")), "a plan written before free-fly is stale");
        assert_eq!(p["engine"]["patch"], Value::Null, "a folded round's plan builds the engine as it is");
    }

    #[test]
    fn an_asset_a_scene_and_a_behaviour_each_get_their_own_view() {
        let a = plan("rocks-pebbles");
        assert_eq!((a["ok"].clone(), a["item"]["kind"].clone()), (json!(true), json!("asset")), "{a:#}");
        assert_eq!(a["app"]["params"]["kit.proc_field.cam_free"], json!(1));
        assert_eq!(features(&a), vec!["compose".to_string(), format!("{LIB_FEATURE}rocks-pebbles")], "an item with no blocks: the one asset, placed alone");
        let s = plan("sky-distance-fog");
        assert_eq!((s["ok"].clone(), s["item"]["kind"].clone()), (json!(true), json!("scene")), "{s:#}");
        let b = plan("water-water-currents");
        assert_eq!((b["ok"].clone(), b["item"]["kind"].clone()), (json!(true), json!("behaviour")), "{b:#}");
        assert_eq!(b["app"]["params"]["kit.proc_field.test_scene"], json!(2), "the current channel");
        let w = plan("sky-wind-gust-effects");
        assert_eq!(w["app"]["params"]["kit.proc_field.test_scene"], json!(1), "the wind field");
    }

    #[test]
    fn a_material_plan_opens_it_in_the_material_viewer() {
        let p = material_plan(MATS.as_bytes(), "ground.snow.fresh", "photoreal");
        assert_eq!(p["ok"], json!(true), "{p:#}");
        assert_eq!(p["item"]["kind"], json!("material"));
        assert_eq!(p["app"]["game"], json!(MATERIAL_GAME));
        assert_eq!(p["app"]["params"][MATERIAL_OPEN], json!("ground.snow.fresh"));
        assert!(material_problems(&p, MATS.as_bytes(), &viewer_listing("ground.snow.fresh")).is_empty());
        assert!(!material_problems(&p, MATS.as_bytes(), "[materials]
recipes = []
").is_empty(), "a viewer that compiles no such recipe is reported");
        assert_eq!(material_id(MATS.as_bytes(), "Snow, fresh powder"), "ground.snow.fresh", "the Tree knows some materials by name only");
        assert_eq!(material_id(MATS.as_bytes(), "ground.snow.fresh"), "ground.snow.fresh");
        let bad = material_plan(MATS.as_bytes(), "ground.nothing.here", "photoreal");
        assert_eq!(bad["ok"], json!(false));
    }

    /// A plan that can't be made says why, in full, and is still a plan.
    #[test]
    fn a_plan_that_cannot_be_made_names_every_problem() {
        let p = plan("rocks-no-such-asset");
        assert_eq!(p["ok"], json!(false));
        let probs = p["problems"].as_array().unwrap();
        assert!(probs.iter().any(|x| x.as_str().unwrap().contains("rocks-no-such-asset")), "{probs:?}");
        let s = summary(Path::new("x.load.json"), &p);
        assert!(s.contains("NOT usable") && s.contains("not affected"), "{s}");
    }

    #[test]
    fn the_plan_sits_beside_its_package_never_inside_it() {
        let d = Path::new("evani/commons/out/rocks-pebbles@photoreal-17c22d54f2f9");
        assert_eq!(plan_path(d), Path::new("evani/commons/out/rocks-pebbles@photoreal-17c22d54f2f9.load.json"));
        assert_eq!(material_plan_path(Path::new("out"), "ground.snow.fresh", "photoreal"), Path::new("out/material.ground.snow.fresh@photoreal.load.json"));
    }

    /// Regression (2026-11-13, "Sun and moon discs" didn't load): its plan
    /// listed `evani-procedural-lib/sky-sun-and-moon-discs` and Evani.App's
    /// check took plain names only. The shared rule: plain, or exactly one
    /// `<plain>/<plain>`; 1 to 64 names, none twice.
    #[test]
    fn the_sun_and_moon_plan_passes_the_shared_feature_rule_and_bad_lists_are_refused() {
        let p = plan("sky-sun-and-moon-discs");
        assert_eq!(p["ok"], json!(true), "{p:#}");
        assert_eq!(features(&p), vec!["compose".to_string(), "evani-procedural-lib/sky-sun-and-moon-discs".to_string(), FLY_FEATURE.to_string()], "the item with no blocks: its own base feature, never an empty list; a scene flies free");
        assert!(plan_problems(&p).is_empty(), "{:?}", plan_problems(&p));
        assert!(feature_ok("compose") && feature_ok("evani-procedural-lib/sky-sun-and-moon-discs") && feature_ok("_x"));
        assert!(feature_ok(&format!("{}/{}", "a".repeat(80), "b".repeat(80))), "each half up to 80 characters (Evani.App's featureOk)");
        assert!(!feature_ok(&format!("x/{}", "y".repeat(81))), "a half of 81 characters");
        for bad in ["a/b/c", "/x", "x/", "", "-x", "a b", "x/-y", &"x".repeat(81)] {
            assert!(!feature_ok(bad), "{bad:?} must be refused");
        }
        let check = |f: Value| features_problem(Some(&f));
        assert!(check(json!(["compose", "evani-procedural-lib/sky-sun-and-moon-discs"])).is_none());
        assert!(check(json!([])).is_some(), "an empty list");
        assert!(check(json!((0..65).map(|i| format!("f{i}")).collect::<Vec<_>>())).is_some(), "65 entries");
        assert!(check(json!((0..64).map(|i| format!("f{i}")).collect::<Vec<_>>())).is_none(), "64 entries");
        assert!(check(json!(["a/b/c"])).is_some(), "two slashes");
        assert!(check(json!(["evani-procedural-lib/"])).is_some(), "an empty half");
        assert!(check(json!(["compose", "compose"])).is_some(), "twice");
        assert!(features_problem(None).is_some());
        // Every library asset's plan keeps the rule (an item with zero dependencies included).
        let lib: Value = serde_json::from_str(LIB).unwrap();
        for c in lib["categories"].as_array().unwrap() {
            for key in c["assets"].as_array().unwrap().iter().filter_map(|a| a["feature"].as_str()) {
                let f = plan(key)["app"]["features"].clone();
                assert!(features_problem(Some(&f)).is_none(), "{key}: {f}");
            }
        }
    }

    /// A stale or broken plan beside a package is found, and written anew
    /// from the package; the scan reports none left.
    #[test]
    fn a_stale_or_broken_plan_is_found_and_written_anew_from_its_package() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let tmp = std::env::temp_dir().join(format!("evani-load-scan-{}", std::process::id()));
        let out = tmp.join("out");
        let pkg = out.join("sky-sun-and-moon-discs@photoreal-000000000001");
        std::fs::create_dir_all(&pkg).unwrap();
        std::fs::write(pkg.join("commons.json"), json!({ "asset": { "key": "sky-sun-and-moon-discs", "style": "photoreal" }, "content_hash": "sha256:new" }).to_string()).unwrap();
        let path = plan_path(&pkg);
        assert_eq!(package_of_plan(&path).as_deref(), Some(pkg.as_path()));
        // The old fault: a plan the app refused, and one left from an earlier pack (another hash).
        let mut old = plan("sky-sun-and-moon-discs");
        old["package"] = json!({ "folder": "sky-sun-and-moon-discs@photoreal-000000000001", "content_hash": "sha256:old" });
        old["app"]["features"] = json!([]);
        write(&path, &old).unwrap();
        let probs = plan_file_problems(&path);
        assert!(probs.iter().any(|p| p.contains("app.features")) && probs.iter().any(|p| p.contains("packed again")), "{probs:?}");
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(cmd_scan(&root, &args(&[out.to_str().unwrap()])).is_err(), "without --repair the scan fails on it");
        cmd_scan(&root, &args(&["--repair", out.to_str().unwrap()])).unwrap();
        assert!(plan_file_problems(&path).is_empty(), "{:?}", plan_file_problems(&path));
        let p: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(p["package"]["content_hash"], json!("sha256:new"));
        // A package with no plan at all gets one; a material plan is checked and kept.
        let pkg2 = out.join("rocks-pebbles@photoreal-000000000002");
        std::fs::create_dir_all(&pkg2).unwrap();
        std::fs::write(pkg2.join("commons.json"), json!({ "asset": { "key": "rocks-pebbles", "style": "photoreal" }, "content_hash": "sha256:p" }).to_string()).unwrap();
        write(&material_plan_path(&out, "ground.snow.fresh", "photoreal"), &material_plan(MATS.as_bytes(), "ground.snow.fresh", "photoreal")).unwrap();
        cmd_scan(&root, &args(&["--repair", out.to_str().unwrap()])).unwrap();
        assert!(plan_path(&pkg2).is_file());
        cmd_scan(&root, &args(&[out.to_str().unwrap()])).unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// 2026-11-22: a packed material item (`material-soil-dark-loam`,
    /// `material-snow-fresh-powder`) is no library asset; its plan was written
    /// "the procedural library has no asset" and `load-scan --repair` wrote the
    /// same one again. Its plan is the catalogue material's own, beside its package.
    #[test]
    fn a_packed_material_item_gets_the_materials_own_working_plan() {
        for (key, id) in [("material-soil-dark-loam", "ground.soil.loam"), ("material-snow-fresh-powder", "ground.snow.fresh")] {
            assert_eq!(material_of_item(MATS.as_bytes(), key).as_deref(), Some(id));
            let p = plan(key);
            assert_eq!(p["ok"], json!(true), "{p:#}");
            assert_eq!((p["item"]["kind"].clone(), p["item"]["key"].clone(), p["item"]["asset"].clone()), (json!("material"), json!(format!("material:{id}")), json!(key)));
            assert_eq!(p["app"]["game"], json!(MATERIAL_GAME));
            assert_eq!(p["app"]["params"][MATERIAL_OPEN], json!(id));
            assert_eq!(p["package"]["folder"], json!("x@photoreal-000000000000"));
            assert!(plan_problems(&p).is_empty(), "{:?}", plan_problems(&p));
            assert!(material_problems(&p, MATS.as_bytes(), &viewer_listing(id)).is_empty());
            // The same plan the material's own load-plan writes, plus what ties it to its package.
            let own = material_plan(MATS.as_bytes(), id, "photoreal");
            assert_eq!(p["app"], own["app"]);
        }
        // Names that are no catalogue material stay unplanned, in plain words; a real library asset is untouched.
        assert!(material_of_item(MATS.as_bytes(), "material-no-such-heap").is_none());
        assert!(material_of_item(MATS.as_bytes(), "rocks-pebbles").is_none());
        assert_eq!(plan("material-no-such-heap")["ok"], json!(false));
        assert_eq!(plan("rocks-pebbles")["item"]["kind"], json!("asset"));
        assert_eq!(name_slug("Soil, dark loam"), "soil-dark-loam");
        assert_eq!(name_slug("  Snow -- fresh (powder)! "), "snow-fresh-powder");
    }

    /// 2026-11-22: the older packs key a material by the long form
    /// `material-<category>-<subcategory>-<name>` (`material-land-soil-soil-dark-loam`);
    /// `load-scan` found two of them bad. Both spellings are the same heap and one
    /// mapping (`material_key_form`) serves the plan and the export's counter.
    #[test]
    fn the_long_material_key_form_gets_the_same_working_plan() {
        for (long, short, id) in [
            ("material-land-soil-soil-dark-loam", "material-soil-dark-loam", "ground.soil.loam"),
            ("material-land-snow-ice-ground-snow-fresh-powder", "material-snow-fresh-powder", "ground.snow.fresh"),
        ] {
            assert_eq!(material_of_item(MATS.as_bytes(), long).as_deref(), Some(id));
            assert_eq!(material_key_form(MATS.as_bytes(), long), Some((id.to_string(), short.to_string())));
            assert_eq!(material_key_form(MATS.as_bytes(), short), Some((id.to_string(), short.to_string())));
            let p = plan(long);
            assert_eq!(p["ok"], json!(true), "{p:#}");
            // The plan stays beside its package: the item's asset is the pack's own (long) key.
            assert_eq!((p["item"]["kind"].clone(), p["item"]["asset"].clone()), (json!("material"), json!(long)));
            assert_eq!(p["app"], material_plan(MATS.as_bytes(), id, "photoreal")["app"]);
            assert!(plan_problems(&p).is_empty(), "{:?}", plan_problems(&p));
        }
        // A near miss is no material: wrong category, or the tail alone.
        for bad in ["material-sea-soil-soil-dark-loam", "material-land-soil", "material-land-soil-", "material-"] {
            assert!(material_key_form(MATS.as_bytes(), bad).is_none(), "{bad}");
        }
    }

    /// The scan finds a material pack's old unusable plan, `--repair` writes it
    /// anew, and a plan of another asset or pack beside the package is stale.
    #[test]
    fn load_scan_repairs_a_material_packs_plan_and_still_finds_a_stale_one() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let tmp = std::env::temp_dir().join(format!("evani-load-scan-material-{}", std::process::id()));
        let out = tmp.join("out");
        let pkg = out.join("material-soil-dark-loam@photoreal-000000000003");
        std::fs::create_dir_all(&pkg).unwrap();
        std::fs::write(pkg.join("commons.json"), json!({ "asset": { "key": "material-soil-dark-loam", "style": "photoreal" }, "content_hash": "sha256:m", "engine": { "commit": "0123456789abcdef0123456789abcdef01234567" } }).to_string()).unwrap();
        let path = plan_path(&pkg);
        // The fault as it was written: a library plan that says the library has no such asset.
        let lib_only = Sources { library: LIB.as_bytes(), blocks: BLOCKS.as_bytes(), ref_classes: Some(REFS.as_bytes()), materials: None };
        let old = library_plan(&lib_only, "material-soil-dark-loam", "photoreal", Some(("material-soil-dark-loam@photoreal-000000000003", "sha256:m")), None);
        assert_eq!(old["ok"], json!(false), "{old:#}");
        write(&path, &old).unwrap();
        assert!(plan_file_problems(&path).iter().any(|p| p.contains("has no asset")));
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(cmd_scan(&root, &args(&[out.to_str().unwrap()])).is_err(), "without --repair the scan fails on it");
        cmd_scan(&root, &args(&["--repair", out.to_str().unwrap()])).unwrap();
        assert!(plan_file_problems(&path).is_empty(), "{:?}", plan_file_problems(&path));
        let p: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!((p["item"]["kind"].clone(), p["app"]["params"][MATERIAL_OPEN].clone()), (json!("material"), json!("ground.soil.loam")));
        cmd_scan(&root, &args(&[out.to_str().unwrap()])).unwrap();
        // The pack was packed again: the plan beside it is stale, as any package's is.
        std::fs::write(pkg.join("commons.json"), json!({ "asset": { "key": "material-soil-dark-loam", "style": "photoreal" }, "content_hash": "sha256:other" }).to_string()).unwrap();
        assert!(plan_file_problems(&path).iter().any(|p| p.contains("packed again")), "{:?}", plan_file_problems(&path));
        // A plan for another asset's key is found too.
        std::fs::write(pkg.join("commons.json"), json!({ "asset": { "key": "material-snow-fresh-powder", "style": "photoreal" }, "content_hash": "sha256:m" }).to_string()).unwrap();
        assert!(plan_file_problems(&path).iter().any(|p| p.contains("not the package's asset")), "{:?}", plan_file_problems(&path));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// A starter mechanic: every one in the catalogue gets a usable plan that
    /// builds the mechanics zone with its one feature; the load check holds
    /// its automatic run to the catalogue's marks.
    #[test]
    fn plans_go_to_the_state_folder_in_a_pack_and_into_the_engine_otherwise() {
        assert_eq!(plan_out_for(None), PathBuf::from("evani/commons/out"));
        assert_eq!(plan_out_for(Some(PathBuf::from("s"))), Path::new("s").join("commons").join("out"));
    }

    #[test]
    fn every_mechanic_gets_a_plan_and_its_run_is_held_to_the_catalogues_marks() {
        const CAT: &str = include_str!("../../../catalog/mechanics/mechanics.json");
        let cat: Value = serde_json::from_str(CAT).unwrap();
        let list = cat["mechanics"].as_array().unwrap();
        assert!(list.len() >= 10);
        // Built: every one of them here (what the crate has built is read from its Cargo.toml at run time; below, the case of one that is not).
        let all: Vec<String> = list.iter().filter_map(|m| m["id"].as_str().map(String::from)).collect();
        for m in list {
            let id = m["id"].as_str().unwrap();
            let p = mechanic_plan(CAT.as_bytes(), &all, id);
            assert_eq!(p["ok"], json!(true), "{p:#}");
            assert!(plan_problems(&p).is_empty(), "{id}: {:?}", plan_problems(&p));
            assert_eq!((p["item"]["kind"].clone(), p["item"]["style"].clone(), p["app"]["dir"].clone()), (json!("mechanic"), json!("code"), json!(MECHANICS_APP)));
            assert_eq!(features(&p), vec![format!("evani-mechanics/{id}")]);
            assert_eq!(p["app"]["params"][MECHANICS_AUTOPLAY], json!(0));
        }
        assert_eq!(mechanic_plan(CAT.as_bytes(), &all, "no-such-mechanic")["ok"], json!(false));
        // In the catalogue, no feature in the crate (not built yet): its plan is not usable and says why in plain words, with the starters there are.
        let some = vec!["explore".to_string(), "driving".to_string()];
        let later = all.iter().find(|id| !some.contains(id)).unwrap();
        let p = mechanic_plan(CAT.as_bytes(), &some, later);
        assert_eq!(p["ok"], json!(false), "{p:#}");
        let why = p["problems"][0].as_str().unwrap();
        assert!(why.contains(&format!("`{later}` is in the catalogue but not built yet")) && why.ends_with("the starters built: explore, driving"), "{why}");
        assert_eq!(mechanic_not_built(&some, "explore"), None);
        assert!(mechanic_not_built(&[], "explore").unwrap().ends_with("the starters built: none"));
        let path = mechanic_plan_path(Path::new("out"), "explore");
        assert_eq!(path, Path::new("out/mechanic.explore@code.load.json"));
        assert_eq!(package_of_plan(&path), None, "a mechanic has no package");
        // The run: explore's marks are 8 m, one box knocked over, stood on a box.
        let p = mechanic_plan(CAT.as_bytes(), &all, "explore");
        let good = json!({ "compiled": ["explore"], "run": { "mechanic": "explore", "done": true, "moved_m": 20.5, "boxes_knocked": 1, "landed_on_box": true }, "errors": [] });
        assert!(mechanic_problems(&p, CAT.as_bytes(), &good).is_empty());
        let bad = json!({ "compiled": [], "run": { "mechanic": "explore", "done": true, "moved_m": 2.0, "boxes_knocked": 0, "landed_on_box": false }, "errors": ["boom"] });
        assert_eq!(mechanic_problems(&p, CAT.as_bytes(), &bad).len(), 5, "{:?}", mechanic_problems(&p, CAT.as_bytes(), &bad));
        let unfinished = json!({ "compiled": ["explore"], "run": { "mechanic": "explore", "done": false }, "errors": [] });
        assert_eq!(mechanic_problems(&p, CAT.as_bytes(), &unfinished).len(), 1);
        // The line `commons load` prints for the run it held: its numbers beside the catalogue's own marks.
        let marks = &cat["mechanics"].as_array().unwrap().iter().find(|m| m["id"] == "explore").unwrap()["run"];
        let line = mechanic_run_line(&p, CAT.as_bytes(), &good);
        assert!(line.starts_with(&format!("automatic run: moved 20.5 m (mark {}), boxes knocked over 1 (mark {})", marks["moved_m"], marks["boxes_knocked"])), "{line}");
        assert_eq!(line.contains("stood on a box: yes (asked)"), marks["landed_on_box"] == json!(true), "{line}");
        assert!(!line.contains("did not end"), "{line}");
        assert!(mechanic_run_line(&p, CAT.as_bytes(), &unfinished).ends_with("the script did not end"));
    }

    /// The load check reads the render app's `evani-load` line.
    #[test]
    fn the_load_check_wants_the_item_on_top_placed_with_its_blocks_and_no_error() {
        let p = json!({ "item": { "key": "land" }, "blocks": [{ "id": "rocks", "kind": "asset" }, { "id": "planned:mix", "kind": "mix" }] });
        let good = json!({ "compiled": ["land", "rocks"], "roots": ["land"], "placed": ["land", "rocks"], "errors": [] });
        assert!(load_problems(&p, &good).is_empty());
        let bad = json!({ "compiled": ["land"], "roots": ["land"], "placed": [], "errors": ["boom"] });
        let probs = load_problems(&p, &bad);
        assert_eq!(probs.len(), 3, "{probs:?}");
        // A scene must open in free-fly (docs/SCENES.md "Free-fly").
        let s = json!({ "item": { "key": "land", "kind": "landscape" }, "blocks": [] });
        let flying = json!({ "compiled": ["land"], "roots": ["land"], "placed": ["land"], "errors": [], "camera": "free-fly", "character": false });
        assert!(load_problems(&s, &flying).is_empty());
        let studio = json!({ "compiled": ["land"], "roots": ["land"], "placed": ["land"], "errors": [], "camera": "studio" });
        assert!(load_problems(&s, &studio).iter().any(|w| w.contains("free-fly")));
        let old = json!({ "compiled": ["land"], "roots": ["land"], "placed": ["land"], "errors": [] });
        assert_eq!(load_problems(&s, &old).len(), 1, "a render app from before free-fly says no camera");
    }
}
