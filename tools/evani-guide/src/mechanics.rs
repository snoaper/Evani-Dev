//! The starter mechanics of Evani.commons (docs/MECHANICS.md): the catalogue
//! `catalog/mechanics/mechanics.json`, the crate `crates/evani-mechanics`
//! (one Cargo feature and one module per starter) and the zone app the tab
//! loads them in must name the same starters.
//!
//! - [`catalogue`] reads the catalogue; [`built`] the starters the crate has;
//!   [`starter`] is one built starter, for `new-game <id> --mechanic <m>`.
//! - [`problems`] is the check: every way the three disagree, each with its
//!   fix. A catalogue entry with no feature yet is a starter still to build
//!   (a later stage), not a problem; a feature with no catalogue entry is.

use std::path::Path;

use serde_json::Value;
use sha2::{Digest, Sha256};

pub use crate::playground::Problem;

/// The catalogue, from the engine root.
pub const CATALOGUE: &str = "catalog/mechanics/mechanics.json";
/// The crate, from the engine root.
pub const CRATE: &str = "crates/evani-mechanics";
/// The app Evani.commons loads a starter in, from the engine root.
pub const ZONE_APP: &str = "examples/mechanics/apps/mechanics-zone";
/// The catalogue's format.
pub const FORMAT: &str = "evani-mechanics/1";
/// The Evani.commons tab's copy of the catalogue, from the engine root
/// (written by `tools/mechanics/gen-mechdata.mjs`).
pub const TAB_DATA: &str = "tools/evani-commons-tab/mechdata.js";
const TAB_DIR: &str = "tools/evani-commons-tab";
const TAB_FIX: &str = "Run `node tools/mechanics/gen-mechdata.mjs`: it writes the tab's copy from the catalogue and the crate's features.";
const DOC_FIX: &str = "docs/MECHANICS.md \"Adding a starter\" lists the five places a starter is named.";
/// The `status` of a catalogue row that has no code yet: listed, with its
/// spec and run marks, for its Evani.commons column to build in round 1.
pub const AWAITING: &str = "awaiting round 1";

/// One starter as the catalogue lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct Starter {
    pub id: String,
    pub name: String,
    pub group: String,
    pub stage: u32,
    pub summary: String,
    pub scene: String,
    pub placeholder: String,
    pub controls: Vec<String>,
    pub spec: Vec<String>,
}

/// A starter id: lowercase letters and digits, starting with a letter (it is
/// a Cargo feature and a Rust module name).
pub fn valid_id(id: &str) -> bool {
    let b = id.as_bytes();
    !b.is_empty() && b.len() <= 24 && b[0].is_ascii_lowercase() && b.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect()
}

/// The catalogue's starters in its order, or why it can't be read. Rows the
/// check would refuse are still listed (the check names what is wrong).
pub fn catalogue(root: &Path) -> Result<Vec<Starter>, String> {
    let text = std::fs::read_to_string(root.join(CATALOGUE)).map_err(|e| format!("{CATALOGUE}: {e}"))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("{CATALOGUE}: {e}"))?;
    Ok(rows(&v))
}

fn rows(v: &Value) -> Vec<Starter> {
    let s = |m: &Value, k: &str| m.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    v.get("mechanics")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|m| Starter {
            id: s(m, "id"),
            name: s(m, "name"),
            group: s(m, "group"),
            stage: m.get("stage").and_then(Value::as_u64).unwrap_or(0) as u32,
            summary: s(m, "summary"),
            scene: s(m, "scene"),
            placeholder: s(m, "placeholder"),
            controls: strings(&m["controls"]),
            spec: strings(&m["spec"]),
        })
        .collect()
}

/// The starters the crate has: the keys of its `[features]` but `default`
/// and `all`, in the file's order. Empty when the crate is not there.
pub fn built(root: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(root.join(CRATE).join("Cargo.toml")) else { return Vec::new() };
    feature_keys(&text).into_iter().filter(|f| f != "default" && f != "all").collect()
}

/// The keys of a Cargo.toml's `[features]` table, in the file's order.
fn feature_keys(cargo: &str) -> Vec<String> {
    let mut inside = false;
    let mut out = Vec::new();
    for line in cargo.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            inside = t == "[features]";
            continue;
        }
        if inside
            && let Some((k, _)) = t.split_once('=')
            && !t.starts_with('#')
        {
            out.push(k.trim().to_string());
        }
    }
    out
}

/// The starter `id`, built and in the catalogue; else a message naming the
/// starters there are (`new-game --mechanic`).
pub fn starter(root: &Path, id: &str) -> Result<Starter, String> {
    let all = catalogue(root)?;
    let have = built(root);
    let ready: Vec<&str> = all.iter().filter(|m| have.contains(&m.id)).map(|m| m.id.as_str()).collect();
    match all.iter().find(|m| m.id == id) {
        Some(m) if have.contains(&m.id) => Ok(m.clone()),
        Some(_) => Err(format!("the starter mechanic `{id}` is in the catalogue but not built yet (crates/evani-mechanics has no `{id}` feature); the starters to pick from: {}", ready.join(", "))),
        None => Err(format!("no starter mechanic `{id}` in {CATALOGUE}; the starters to pick from: {}", ready.join(", "))),
    }
}

/// The ids in `STARTERS` of the crate's `lib.rs`, in its order.
fn starters_const(lib: &str) -> Vec<String> {
    let Some(at) = lib.find("pub const STARTERS") else { return Vec::new() };
    let body = &lib[at..];
    let end = body.find("];").unwrap_or(body.len());
    let mut out = Vec::new();
    for (i, _) in body[..end].match_indices("(\"") {
        let id: String = body[i + 2..].chars().take_while(|c| *c != '"').collect();
        out.push(id);
    }
    out
}

fn problem(what: String, fix: impl Into<String>) -> Problem {
    Problem { what, fix: fix.into() }
}

/// Every way the catalogue, the crate and the zone app disagree. Nothing when
/// the project has neither a catalogue nor the crate (a game outside the
/// engine, or an engine without the mechanics).
pub fn problems(root: &Path) -> Vec<Problem> {
    let cat_file = root.join(CATALOGUE);
    let crate_dir = root.join(CRATE);
    match (cat_file.is_file(), crate_dir.join("Cargo.toml").is_file()) {
        (false, false) => return Vec::new(),
        (true, false) => return vec![problem(format!("{CATALOGUE} lists the starter mechanics but {CRATE} is missing"), format!("Restore {CRATE} (the crate the catalogue's `feature` fields name), or remove the catalogue."))],
        (false, true) => return vec![problem(format!("{CRATE} is there but {CATALOGUE} is missing"), format!("Restore {CATALOGUE}: the list Evani.commons and `new-game --mechanic` read."))],
        (true, true) => {}
    }
    let text = std::fs::read_to_string(&cat_file).unwrap_or_default();
    let v: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => return vec![problem(format!("{CATALOGUE} is not valid JSON: {e}"), "Fix the JSON.")],
    };
    let mut out = catalogue_problems(&v);
    let all = rows(&v);
    let ids: Vec<&str> = all.iter().map(|m| m.id.as_str()).collect();
    let cargo = std::fs::read_to_string(crate_dir.join("Cargo.toml")).unwrap_or_default();
    let have: Vec<String> = feature_keys(&cargo).into_iter().filter(|f| f != "default" && f != "all").collect();
    let lib = std::fs::read_to_string(crate_dir.join("src").join("lib.rs")).unwrap_or_default();
    for f in &have {
        if !ids.contains(&f.as_str()) {
            out.push(problem(format!("{CRATE} has the feature `{f}` but {CATALOGUE} has no starter `{f}`"), format!("Add `{f}` to the catalogue (id, name, group, stage, summary, feature, scene, placeholder, controls, spec, run), or remove the feature. {DOC_FIX}")));
            continue;
        }
        if !crate_dir.join("src").join(format!("{f}.rs")).is_file() {
            out.push(problem(format!("the starter `{f}` has a feature but no module {CRATE}/src/{f}.rs"), format!("Write the starter in {CRATE}/src/{f}.rs. {DOC_FIX}")));
        }
        if !lib.contains(&format!("#[cfg(feature = \"{f}\")]\npub mod {f};")) && !lib.contains(&format!("#[cfg(feature = \"{f}\")]\r\npub mod {f};")) {
            out.push(problem(format!("{CRATE}/src/lib.rs does not declare the starter `{f}` behind its feature"), format!("Add `#[cfg(feature = \"{f}\")]` and `pub mod {f};` to lib.rs, and its arm to `make`. {DOC_FIX}")));
        }
    }
    // A row with no code yet says so (`"status": "awaiting round 1"`), and a
    // built one no longer does: the marker is never left on a starter that
    // has its code, nor missing from one that has none.
    for m in v.get("mechanics").and_then(Value::as_array).into_iter().flatten() {
        let id = m.get("id").and_then(Value::as_str).unwrap_or_default();
        if !valid_id(id) {
            continue;
        }
        let status = m.get("status").and_then(Value::as_str);
        let is_built = have.iter().any(|f| f == id);
        match (status, is_built) {
            (Some(AWAITING), true) => out.push(problem(format!("{CATALOGUE}: `{id}` is built (it has its feature) but still says \"status\": \"{AWAITING}\""), format!("Remove `\"status\": \"{AWAITING}\"` from `{id}`'s row: its round 1 wrote the code. {DOC_FIX}"))),
            (None, false) => out.push(problem(format!("{CATALOGUE}: `{id}` has no feature in {CRATE} yet but its row does not say \"status\": \"{AWAITING}\""), format!("Add `\"status\": \"{AWAITING}\"` to `{id}`'s row (its column builds it in round 1), or build it. {DOC_FIX}"))),
            (Some(s), _) if s != AWAITING => out.push(problem(format!("{CATALOGUE}: `{id}` has \"status\": \"{s}\"; the only status is \"{AWAITING}\" (a row with no code yet)"), format!("Use \"{AWAITING}\" on a row with no code yet, and no status on a built one."))),
            _ => {}
        }
    }
    // `all` is every starter, so the crate's own tests cover each one.
    let all_feature = cargo.lines().map(str::trim).find(|l| l.starts_with("all") && l[3..].trim_start().starts_with('=')).unwrap_or_default();
    let in_all: Vec<String> = all_feature.split('"').skip(1).step_by(2).map(str::to_string).collect();
    for f in have.iter().filter(|f| !in_all.contains(f)) {
        out.push(problem(format!("the crate's `all` feature leaves out `{f}`, so its tests never build that starter"), format!("Add \"{f}\" to `all` in {CRATE}/Cargo.toml.")));
    }
    for f in in_all.iter().filter(|f| !have.contains(f)) {
        out.push(problem(format!("the crate's `all` feature lists `{f}`, which is not a feature"), format!("Remove \"{f}\" from `all` in {CRATE}/Cargo.toml, or add the feature.")));
    }
    // `STARTERS` is the built starters in the catalogue's order.
    let want: Vec<&str> = ids.iter().copied().filter(|id| have.iter().any(|f| f == id)).collect();
    let listed = starters_const(&lib);
    if listed.iter().map(String::as_str).collect::<Vec<_>>() != want {
        out.push(problem(
            format!("`STARTERS` in {CRATE}/src/lib.rs is [{}] but the built starters in the catalogue's order are [{}]", listed.join(", "), want.join(", ")),
            format!("Make `STARTERS` one `(\"<id>\", cfg!(feature = \"<id>\"))` per built starter, in the catalogue's order. {DOC_FIX}"),
        ));
    }
    // The app Evani.commons loads them in (a checkout has it; an engine pack has no examples).
    if root.join("examples").is_dir() && !root.join(ZONE_APP).join("Cargo.toml").is_file() {
        out.push(problem(format!("{ZONE_APP} is missing: the load plan of every starter points at it"), "Restore the mechanics zone app (examples/mechanics)."));
    }
    out.extend(tab_problems(root, &text, &want));
    out
}

/// The catalogue's text as the tab's copy hashes it: line ends as LF, so a
/// checkout with CRLF gives the same hash (tools/mechanics/gen-mechdata.mjs
/// `catalogueText`).
fn catalogue_hash(text: &str) -> String {
    Sha256::digest(text.replace("\r\n", "\n").as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

/// The Evani.commons tab's copy of the mechanics (`mechdata.js`) against the
/// catalogue and the built starters: a spec line, a run mark or a new starter
/// reaches the tab only when the generator ran. Nothing when the project has
/// no tab (an engine pack, a game outside the engine).
fn tab_problems(root: &Path, catalogue: &str, built_in_order: &[&str]) -> Vec<Problem> {
    // The public engine also carries the tab's catalogue without its desktop UI.
    if !root.join(TAB_DIR).is_dir() {
        return Vec::new();
    }
    let Ok(js) = std::fs::read_to_string(root.join(TAB_DATA)) else {
        return vec![problem(format!("{TAB_DATA} is missing: the Evani.commons tab reads the starter mechanics from it"), TAB_FIX)];
    };
    let mut out = Vec::new();
    if !js.contains(&format!("\"catalogue_sha256\":\"{}\"", catalogue_hash(catalogue))) {
        out.push(problem(format!("{TAB_DATA} was written from another {CATALOGUE}: the tab would show and review against old spec lines or run marks"), TAB_FIX));
    }
    let list = built_in_order.iter().map(|id| format!("\"{id}\"")).collect::<Vec<_>>().join(",");
    if !js.contains(&format!("\"built\":[{list}]")) {
        out.push(problem(format!("{TAB_DATA} does not list the built starters [{}]: the crate's features changed since it was written", built_in_order.join(", ")), TAB_FIX));
    }
    out
}

/// What is wrong inside the catalogue itself.
fn catalogue_problems(v: &Value) -> Vec<Problem> {
    let fix = format!("Fix the entry in {CATALOGUE} (the other entries show the shape).");
    let mut out = Vec::new();
    if v.get("format").and_then(Value::as_str) != Some(FORMAT) {
        out.push(problem(format!("{CATALOGUE}: `format` is not \"{FORMAT}\""), fix.clone()));
    }
    let checks = v.pointer("/review/checks").and_then(Value::as_array).map_or(0, Vec::len);
    if v.pointer("/review/kind").and_then(Value::as_str) != Some("code") || checks == 0 {
        out.push(problem(format!("{CATALOGUE}: `review` must be kind \"code\" with the checks a code review answers"), fix.clone()));
    }
    let scenes: Vec<&String> = v.get("scenes").and_then(Value::as_object).map(|o| o.keys().collect()).unwrap_or_default();
    let mut seen: Vec<String> = Vec::new();
    for (i, m) in v.get("mechanics").and_then(Value::as_array).into_iter().flatten().enumerate() {
        let id = m.get("id").and_then(Value::as_str).unwrap_or_default();
        let at = if id.is_empty() { format!("mechanic {}", i + 1) } else { format!("`{id}`") };
        let mut bad = |what: &str| out.push(problem(format!("{CATALOGUE}: {at} {what}"), fix.clone()));
        if !valid_id(id) {
            bad("has no valid id (lowercase letters and digits, starting with a letter: it is a Cargo feature and a module name)");
            continue;
        }
        if seen.iter().any(|s| s == id) {
            bad("is listed twice");
        }
        seen.push(id.to_string());
        let text = |k: &str| m.get(k).and_then(Value::as_str).is_some_and(|s| !s.trim().is_empty());
        for k in ["name", "group", "summary", "placeholder"] {
            if !text(k) {
                bad(&format!("has no `{k}`"));
            }
        }
        if m.get("feature").and_then(Value::as_str) != Some(format!("evani-mechanics/{id}").as_str()) {
            bad(&format!("must have `feature` \"evani-mechanics/{id}\""));
        }
        if !m.get("stage").and_then(Value::as_u64).is_some_and(|s| (1..=3).contains(&s)) {
            bad("must have `stage` 1, 2 or 3");
        }
        if !m.get("scene").and_then(Value::as_str).is_some_and(|s| scenes.iter().any(|k| *k == s)) {
            bad("names a `scene` that is not in `scenes`");
        }
        if strings(&m["controls"]).is_empty() {
            bad("has no `controls`");
        }
        if strings(&m["spec"]).len() < 2 {
            bad("needs at least two `spec` lines (what the code review holds the code to)");
        }
        let run = &m["run"];
        let ok = run.get("moved_m").and_then(Value::as_f64).is_some_and(|d| d > 0.0) && run.get("boxes_knocked").and_then(Value::as_u64).is_some_and(|n| n >= 1) && run.get("landed_on_box").is_some_and(Value::is_boolean);
        if !ok {
            bad("needs `run` marks: moved_m above 0, boxes_knocked at least 1 and landed_on_box true or false (the automatic run must move and knock a box over)");
        }
    }
    if seen.is_empty() {
        out.push(problem(format!("{CATALOGUE} lists no mechanics"), fix));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine(name: &str) -> std::path::PathBuf {
        let r = crate::testutil::fake_engine(name);
        let w = |p: &str, s: &str| crate::write_file(&r.join(p), s).unwrap();
        w(
            CATALOGUE,
            r#"{"format":"evani-mechanics/1","review":{"kind":"code","checks":[{"id":"run","what":"it runs"}]},"scenes":{"shared":"the zone"},"mechanics":[
              {"id":"explore","name":"Explore","group":"On foot","stage":1,"summary":"Walk.","feature":"evani-mechanics/explore","scene":"shared","placeholder":"biped","controls":["W: move"],"spec":["a","b"],"run":{"moved_m":8,"boxes_knocked":1,"landed_on_box":true}},
              {"id":"driving","name":"Driving","group":"Vehicles","stage":1,"summary":"Drive.","feature":"evani-mechanics/driving","scene":"shared","placeholder":"vehicle","controls":["W: go"],"spec":["a","b"],"run":{"moved_m":20,"boxes_knocked":2,"landed_on_box":false}},
              {"id":"flight","name":"Flight","group":"Air","stage":2,"status":"awaiting round 1","summary":"Fly.","feature":"evani-mechanics/flight","scene":"shared","placeholder":"plane","controls":["W: pitch"],"spec":["a","b"],"run":{"moved_m":60,"boxes_knocked":1,"landed_on_box":false}}]}"#,
        );
        w("crates/evani-mechanics/Cargo.toml", "[package]\nname = \"evani-mechanics\"\n[features]\ndefault = []\nexplore = []\ndriving = []\n# Every starter.\nall = [\"explore\", \"driving\"]\n[dependencies]\n");
        w(
            "crates/evani-mechanics/src/lib.rs",
            "#[cfg(feature = \"driving\")]\npub mod driving;\n#[cfg(feature = \"explore\")]\npub mod explore;\npub const STARTERS: &[(&str, bool)] = &[(\"explore\", cfg!(feature = \"explore\")), (\"driving\", cfg!(feature = \"driving\"))];\n",
        );
        w("crates/evani-mechanics/src/explore.rs", "");
        w("crates/evani-mechanics/src/driving.rs", "");
        w("examples/mechanics/apps/mechanics-zone/Cargo.toml", "[package]\n");
        r
    }

    #[test]
    fn a_sound_set_has_no_problems_and_names_its_starters() {
        let r = engine("mech-ok");
        assert_eq!(problems(&r), Vec::new());
        assert_eq!(built(&r), ["explore", "driving"]);
        assert_eq!(catalogue(&r).unwrap().iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), ["explore", "driving", "flight"]);
        let m = starter(&r, "driving").unwrap();
        assert_eq!((m.name.as_str(), m.stage, m.controls.len()), ("Driving", 1, 1));
        // In the catalogue, not built yet: named as such, with what there is.
        let e = starter(&r, "flight").unwrap_err();
        assert!(e.contains("not built yet") && e.contains("explore, driving"), "{e}");
        assert!(starter(&r, "nope").unwrap_err().contains("no starter mechanic `nope`"));
    }

    #[test]
    fn each_disagreement_is_named_with_its_fix() {
        let r = engine("mech-bad");
        let cargo = r.join("crates/evani-mechanics/Cargo.toml");
        // A feature the catalogue does not know, left out of `all`.
        std::fs::write(&cargo, "[features]\ndefault = []\nexplore = []\ndriving = []\nswimming = []\nall = [\"explore\", \"driving\"]\n").unwrap();
        let p = problems(&r);
        assert!(p.iter().any(|x| x.what.contains("feature `swimming`") && x.what.contains("no starter")), "{p:?}");
        assert!(p.iter().any(|x| x.what.contains("`all` feature leaves out `swimming`")), "{p:?}");
        // A built starter with no module, and STARTERS out of the catalogue's order.
        std::fs::write(&cargo, "[features]\nexplore = []\ndriving = []\nall = [\"explore\", \"driving\"]\n").unwrap();
        std::fs::remove_file(r.join("crates/evani-mechanics/src/driving.rs")).unwrap();
        let lib = r.join("crates/evani-mechanics/src/lib.rs");
        std::fs::write(&lib, "#[cfg(feature = \"explore\")]\npub mod explore;\npub const STARTERS: &[(&str, bool)] = &[(\"driving\", cfg!(feature = \"driving\")), (\"explore\", cfg!(feature = \"explore\"))];\n").unwrap();
        let p = problems(&r);
        assert!(p.iter().any(|x| x.what.contains("no module") && x.what.contains("driving.rs")), "{p:?}");
        assert!(p.iter().any(|x| x.what.contains("does not declare the starter `driving`")), "{p:?}");
        assert!(p.iter().any(|x| x.what.contains("`STARTERS`") && x.what.contains("[driving, explore]") && x.what.contains("[explore, driving]")), "{p:?}");
        // The zone app gone.
        std::fs::remove_file(r.join("examples/mechanics/apps/mechanics-zone/Cargo.toml")).unwrap();
        assert!(problems(&r).iter().any(|x| x.what.contains("mechanics-zone is missing")));
    }

    /// "awaiting round 1" is on every row with no code yet, and on no built one.
    #[test]
    fn the_awaiting_marker_says_which_rows_have_no_code_yet() {
        let r = engine("mech-await");
        let cat = r.join(CATALOGUE);
        let text = std::fs::read_to_string(&cat).unwrap();
        // Flight has no feature and says so: nothing to fix.
        assert_eq!(problems(&r), Vec::new());
        // Without the marker, a row with no code is named.
        std::fs::write(&cat, text.replace(",\"status\":\"awaiting round 1\"", "")).unwrap();
        let p = problems(&r);
        assert!(p.len() == 1 && p[0].what.contains("`flight` has no feature") && p[0].fix.contains("awaiting round 1"), "{p:?}");
        // A built starter that still carries it, and a status that is not the one there is.
        let built_marked = text.replace("{\"id\":\"explore\",\"name\":\"Explore\",", "{\"id\":\"explore\",\"name\":\"Explore\",\"status\":\"awaiting round 1\",");
        std::fs::write(&cat, built_marked.replace("\"status\":\"awaiting round 1\",\"summary\":\"Fly.\"", "\"status\":\"soon\",\"summary\":\"Fly.\"")).unwrap();
        let p = problems(&r);
        assert!(p.iter().any(|x| x.what.contains("`explore` is built") && x.fix.contains("Remove")), "{p:?}");
        assert!(p.iter().any(|x| x.what.contains("\"status\": \"soon\"")), "{p:?}");
    }

    #[test]
    fn a_catalogue_entry_is_held_to_its_shape() {
        let v: Value = serde_json::from_str(
            r#"{"format":"evani-mechanics/0","review":{"kind":"visual","checks":[]},"scenes":{"shared":"z"},"mechanics":[
              {"id":"Bad Id"},
              {"id":"swim","name":"Swim","group":"Water","stage":7,"summary":"","feature":"evani-mechanics/swimming","scene":"sea","placeholder":"biped","controls":[],"spec":["one"],"run":{"moved_m":0,"boxes_knocked":0}},
              {"id":"swim","name":"Swim","group":"Water","stage":1,"summary":"S","feature":"evani-mechanics/swim","scene":"shared","placeholder":"biped","controls":["W"],"spec":["a","b"],"run":{"moved_m":1,"boxes_knocked":1,"landed_on_box":false}}]}"#,
        )
        .unwrap();
        let p: Vec<String> = catalogue_problems(&v).into_iter().map(|x| x.what).collect();
        for want in ["`format` is not", "kind \"code\"", "no valid id", "has no `summary`", "must have `feature` \"evani-mechanics/swim\"", "`stage` 1, 2 or 3", "`scene` that is not in `scenes`", "has no `controls`", "at least two `spec` lines", "needs `run` marks", "is listed twice"] {
            assert!(p.iter().any(|x| x.contains(want)), "missing: {want}\n{p:#?}");
        }
    }

    #[test]
    fn nothing_to_check_without_the_mechanics_and_one_without_the_other_is_said() {
        let r = crate::testutil::fake_engine("mech-none");
        assert_eq!(problems(&r), Vec::new());
        crate::write_file(&r.join(CATALOGUE), "{}").unwrap();
        assert!(problems(&r)[0].what.contains("crates/evani-mechanics is missing"));
    }

    /// The tab's copy is held to the catalogue's text and the built starters.
    #[test]
    fn the_tabs_copy_must_come_from_this_catalogue_and_these_starters() {
        let r = engine("mech-tab");
        // No tab in the project: nothing to hold.
        assert_eq!(problems(&r), Vec::new());
        let w = |p: &str, s: &str| crate::write_file(&r.join(p), s).unwrap();
        std::fs::create_dir_all(r.join(TAB_DIR)).unwrap();
        let p = problems(&r);
        assert!(p.len() == 1 && p[0].what.contains("mechdata.js is missing") && p[0].fix.contains("gen-mechdata.mjs"), "{p:?}");
        let cat = std::fs::read_to_string(r.join(CATALOGUE)).unwrap();
        let good = format!("window.ASMECH = {{\"version\":1,\"catalogue_sha256\":\"{}\",\"built\":[\"explore\",\"driving\"],\"mechanics\":[{{\"id\":\"explore\",\"built\":true}}]}};\n", catalogue_hash(&cat));
        w(TAB_DATA, &good);
        assert_eq!(problems(&r), Vec::new());
        // The same catalogue checked out with CRLF line ends gives the same hash.
        assert_eq!(catalogue_hash(&cat.replace('\n', "\r\n")), catalogue_hash(&cat));
        // A spec line changed since the copy was written.
        w(CATALOGUE, &cat.replace("\"spec\":[\"a\",\"b\"]", "\"spec\":[\"a\",\"c\"]"));
        let p = problems(&r);
        assert!(p.len() == 1 && p[0].what.contains("written from another"), "{p:?}");
        w(CATALOGUE, &cat);
        // A starter built since (or listed out of the catalogue's order).
        w(TAB_DATA, &good.replace("[\"explore\",\"driving\"]", "[\"explore\"]"));
        let p = problems(&r);
        assert!(p.len() == 1 && p[0].what.contains("does not list the built starters [explore, driving]"), "{p:?}");
    }

    /// The real catalogue and crate of this checkout agree.
    #[test]
    fn this_engines_own_mechanics_agree() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let p = problems(&root);
        assert!(p.is_empty(), "{p:#?}");
        let have = built(&root);
        assert!(have.len() >= 3 && have.iter().all(|f| starter(&root, f).is_ok()), "{have:?}");
    }
}
